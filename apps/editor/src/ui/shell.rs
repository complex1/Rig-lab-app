use super::*;
use design::Icon;
use workspace::{Page, Workspace};

impl Lab {
    pub(super) fn status_bar(&mut self, ui: &mut egui::Ui) {
        egui::Panel::bottom("workspace-status")
            .exact_size(26.)
            .frame(
                egui::Frame::new()
                    .fill(design::BACKGROUND)
                    .inner_margin(egui::Margin::symmetric(12, 3)),
            )
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    let error = self.message.to_lowercase().contains("error")
                        || self.message.to_lowercase().contains("failed")
                        || self.message.to_lowercase().contains("cannot ");
                    let r = ui.allocate_space(Vec2::splat(16.)).1;
                    design::paint_icon(
                        ui.painter(),
                        r,
                        if error { Icon::Info } else { Icon::Check },
                        if error { design::ERROR } else { MUTED },
                    );
                    let width = (ui.available_width() - 160.).max(20.);
                    ui.add_sized(
                        [width, 18.],
                        egui::Label::new(RichText::new(&self.message).small().color(if error {
                            design::ERROR
                        } else {
                            MUTED
                        }))
                        .truncate()
                        .halign(egui::Align::Min),
                    )
                    .on_hover_text(&self.message);
                    ui.label(
                        RichText::new(format!(
                            "{} · {:.1} ms",
                            if self.backend == Backend::Gpu {
                                "GPU"
                            } else {
                                "CPU"
                            },
                            self.render_ms
                        ))
                        .monospace()
                        .size(10.)
                        .color(MUTED),
                    );
                });
            });
    }
    pub(super) fn timeline_header(&mut self, ui: &mut egui::Ui, shot: &Shot) {
        if self.action_open() {
            ui.horizontal(|ui| {
                ui.label(
                    RichText::new(format!(
                        "Action · {} · local frames",
                        self.art.character.draft.as_ref().unwrap().name
                    ))
                    .color(ACCENT),
                );
                if ui.small_button("Apply action").clicked()
                    && let Err(e) = self.end_action(true)
                {
                    self.message = format!("{e:#}");
                }
                if ui.small_button("Cancel draft").clicked()
                    && let Err(e) = self.end_action(false)
                {
                    self.message = format!("{e:#}");
                }
            });
        }
        let compact = ui.available_width() < 1150.;
        ui.horizontal(|ui|{
            ui.label(RichText::new(if self.action_open(){"ACTION"}else{"TIMELINE"}).size(10.).strong().color(MUTED));ui.add_space(8.);
            if ui.selectable_label(!self.show_graph&&!self.art.sheet.open&&!self.art.character.clips,"Keyframes").clicked(){self.history.commit();self.clear_timeline_gestures();self.show_graph=false;self.art.character.clips=false;self.art.sheet.open=false;self.art.sheet.focused=false;}
            if ui.selectable_label(self.show_graph&&!self.art.sheet.open&&!self.art.character.clips,"Curves").clicked(){self.history.commit();self.clear_timeline_gestures();self.show_graph=true;self.art.character.clips=false;self.art.sheet.open=false;self.art.sheet.focused=false;}
            if ui.add_enabled(!self.action_open(),egui::Button::selectable(self.art.sheet.open,"Exposures")).clicked(){self.art.character.clips=false;self.open_sheet();}
            if ui.add_enabled(!self.action_open(),egui::Button::selectable(self.art.character.clips,"Actions")).clicked(){self.art.character.clips=true;self.art.sheet.open=false;self.show_graph=false;self.navigate(Workspace::Animate,Page::Controls,false);}
            ui.separator();
            if design::icon_button(ui,Icon::First,"First frame · Home",false).clicked(){self.seek(shot.start);}
            if design::icon_button(ui,Icon::Previous,"Previous frame · Left",false).clicked(){self.seek((self.frame as u32).saturating_sub(1).max(shot.start));}
            if ui.add_enabled_ui((!self.setup||self.art.sheet.open)&&!self.pending_cell_edit(),|ui|design::icon_button(ui,if self.playing{Icon::Pause}else{Icon::Play},"Play / pause · Space",self.playing)).inner.clicked(){self.history.commit();if self.art.sheet.open {self.setup=false;self.art.trace.mode=super::onion_ui::TraceMode::Off;}self.playing= !self.playing;self.play_clock=None;}
            if design::icon_button(ui,Icon::Next,"Next frame · Right",false).clicked(){self.seek((self.frame as u32+1).min(shot.end-1));}
            if design::icon_button(ui,Icon::Last,"Last frame · End",false).clicked(){self.seek(shot.end-1);}
            let mut frame=self.frame as u32;
            if ui.add(egui::DragValue::new(&mut frame).prefix("Frame ").range(shot.start..=shot.end-1)).changed(){self.seek(frame);}
            if design::icon_button(ui,Icon::Loop,"Loop playback",self.looping).clicked(){self.looping= !self.looping;}
            ui.separator();
            if ui.selectable_label(self.auto_key,RichText::new(if self.auto_key{"Auto-key on"}else{"Auto-key off"}).color(if self.auto_key{design::AMBER}else{MUTED})).on_hover_text("When enabled, pose/property edits create keys. Selection and seeking never create keys.").clicked(){self.auto_key= !self.auto_key;}
            if ui.add_enabled_ui(!self.setup,|ui|design::button(ui,Icon::Key,"Key pose",false)).inner.on_hover_text("Insert complete pose keys · K").clicked(){self.key();}
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center),|ui|{
                if !self.action_open()&&design::icon_button(ui,Icon::Settings,"Shot range, frame rate and resolution",false).clicked(){self.shot_draft=shot.clone();self.canvas_draft=[self.document.width,self.document.height];self.show_shot=true;}
                ui.label(RichText::new(if compact {format!("{:.2} fps",shot.fps())}else{format!("{}–{} · {:.2} fps · {:.1}s",shot.start,shot.end-1,shot.fps(),shot.count() as f64/shot.fps())}).small().color(MUTED));
            });
        });
        ui.separator();
    }
    pub(super) fn toolbar(&mut self, ui: &mut egui::Ui) {
        let ctx = ui.ctx().clone();
        egui::Panel::top("app-header")
            .exact_size(42.)
            .frame(
                egui::Frame::new()
                    .fill(design::BACKGROUND)
                    .inner_margin(egui::Margin::symmetric(12, 5)),
            )
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    let mark = ui.allocate_space(Vec2::splat(25.)).1;
                    design::paint_icon(ui.painter(), mark, Icon::Bone, ACCENT);
                    ui.label(RichText::new("RIG LAB").size(13.).strong());
                    ui.add_space(12.);
                    ui.allocate_ui_with_layout(
                        Vec2::new(260., 28.),
                        egui::Layout::left_to_right(egui::Align::Center),
                        |ui| {
                            egui::MenuBar::new().ui(ui, |ui| {
                                ui.menu_button("File", |ui| {
                                    if ui.button("New project     Cmd+N").clicked() {
                                        self.request(Intent::New, &ctx);
                                        ui.close();
                                    }
                                    if ui.button("Open…               Cmd+O").clicked() {
                                        self.open_dialog(&ctx);
                                        ui.close();
                                    }
                                    ui.separator();
                                    if ui.button("Save                    Cmd+S").clicked() {
                                        if let Err(e) = self.save(false) {
                                            self.message = format!("{e:#}");
                                        }
                                        ui.close();
                                    }
                                    if ui.button("Save as…        Shift+Cmd+S").clicked() {
                                        if let Err(e) = self.save(true) {
                                            self.message = format!("{e:#}");
                                        }
                                        ui.close();
                                    }
                                    ui.separator();
                                    if ui.button("Project information").clicked() {
                                        self.workspace.guide = true;
                                        self.workspace.guide_tab = 3;
                                        ui.close();
                                    }
                                    if ui.button("Close project tab").clicked() {
                                        self.request(Intent::CloseTab, &ctx);
                                        ui.close();
                                    }
                                });
                                ui.menu_button("Edit", |ui| {
                                    if ui
                                        .add_enabled(
                                            self.history.undo_label().is_some(),
                                            egui::Button::new(format!(
                                                "Undo {}    Cmd+Z",
                                                self.history.undo_label().unwrap_or("")
                                            )),
                                        )
                                        .clicked()
                                    {
                                        self.undo(false);
                                        ui.close();
                                    }
                                    if ui
                                        .add_enabled(
                                            self.history.redo_label().is_some(),
                                            egui::Button::new("Redo    Shift+Cmd+Z"),
                                        )
                                        .clicked()
                                    {
                                        self.undo(true);
                                        ui.close();
                                    }
                                    ui.separator();
                                    if ui
                                        .add_enabled(
                                            self.selected
                                                .is_some_and(|n| n != self.document.root.id),
                                            egui::Button::new("Duplicate layer"),
                                        )
                                        .clicked()
                                    {
                                        self.duplicate_selected(false);
                                        ui.close();
                                    }
                                });
                                ui.menu_button("View", |ui| {
                                    if ui.button("Fit canvas    F").clicked() {
                                        self.zoom = 1.;
                                        self.pan = Vec2::ZERO;
                                        ui.close();
                                    }
                                    ui.checkbox(&mut self.overlays, "Bones and controls");
                                    ui.checkbox(&mut self.weights, "Binding weights");
                                    ui.checkbox(&mut self.show_cages, "Deformer handles");
                                    ui.separator();
                                    ui.selectable_value(
                                        &mut self.backend,
                                        Backend::Gpu,
                                        "GPU renderer",
                                    );
                                    ui.selectable_value(
                                        &mut self.backend,
                                        Backend::Cpu,
                                        "CPU renderer",
                                    );
                                    ui.separator();
                                    if ui.button("Reset workspace layout").clicked() {
                                        self.workspace.prefs.left_width = 220.;
                                        self.workspace.prefs.right_width = 340.;
                                        self.workspace.prefs.timeline_height = 220.;
                                        self.workspace.layout_epoch += 1;
                                        ui.close();
                                    }
                                });
                                ui.menu_button("Help", |ui| {
                                    for (tab, label) in [
                                        (0, "Workflow guide"),
                                        (1, "UI components & icons"),
                                        (2, "Keyboard shortcuts"),
                                    ] {
                                        if ui.button(label).clicked() {
                                            self.workspace.guide = true;
                                            self.workspace.guide_tab = tab;
                                            ui.close();
                                        }
                                    }
                                    if ui.button("Recovery files").clicked() {
                                        if let Some(store) = &self.recovery {
                                            match store.scan() {
                                                Ok(scan) => {
                                                    self.recovery_candidates = scan.candidates;
                                                    self.recovery_problems = scan.problems;
                                                    self.show_recovery = true;
                                                }
                                                Err(e) => self.message = format!("{e:#}"),
                                            }
                                        }
                                        ui.close();
                                    }
                                });
                            });
                        },
                    );
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui
                            .add_enabled_ui(
                                self.export_job.is_none() && self.media_ui.worker.is_none(),
                                |ui| design::button(ui, Icon::Export, "Export", true),
                            )
                            .inner
                            .clicked()
                        {
                            self.export_options =
                                crate::sequence::ExportOptions::for_document(&self.document);
                            self.show_export = true;
                        }
                        if design::icon_button(ui, Icon::Save, "Save project · Cmd+S", false)
                            .clicked()
                            && let Err(e) = self.save(false)
                        {
                            self.message = format!("{e:#}");
                        }
                        ui.separator();
                        ui.label(
                            RichText::new(if self.history.is_dirty() {
                                "Unsaved changes"
                            } else {
                                "Saved"
                            })
                            .small()
                            .color(if self.history.is_dirty() {
                                design::AMBER
                            } else {
                                MUTED
                            }),
                        );
                    });
                });
            });
    }
    pub(super) fn workspace_bar(&mut self, ui: &mut egui::Ui) {
        egui::Panel::top("workspaces")
            .exact_size(42.)
            .frame(
                egui::Frame::new()
                    .fill(design::PANEL)
                    .inner_margin(egui::Margin::symmetric(12, 5)),
            )
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    for (index, workspace) in Workspace::ALL.into_iter().enumerate() {
                        let active = self.workspace.prefs.workspace == workspace;
                        let r = ui.add(
                            egui::Button::new(format!("       {}", workspace.label()))
                                .frame(false)
                                .selected(active)
                                .min_size(Vec2::new(86., 30.)),
                        );
                        design::paint_icon(
                            ui.painter(),
                            Rect::from_center_size(
                                Pos2::new(r.rect.left() + 14., r.rect.center().y),
                                Vec2::splat(18.),
                            ),
                            workspace.icon(),
                            if active { ACCENT } else { MUTED },
                        );
                        if active {
                            ui.painter().line_segment(
                                [
                                    r.rect.left_bottom() + Vec2::new(5., 2.),
                                    r.rect.right_bottom() + Vec2::new(-5., 2.),
                                ],
                                Stroke::new(2., ACCENT),
                            );
                        }
                        if r.on_hover_text(format!(
                            "{} · Cmd+{}\n{}",
                            workspace.label(),
                            index + 1,
                            workspace.hint()
                        ))
                        .clicked()
                        {
                            self.navigate(workspace, workspace.pages()[0].0, true);
                        }
                    }
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui
                            .selectable_label(!self.setup, "Animate")
                            .on_hover_text("Edit poses and keys at the current frame")
                            .clicked()
                        {
                            self.cancel_point_gesture();
                            self.finish_transform();
                            self.history.commit();
                            if self.rig_test_active() {
                                self.navigate(Workspace::Animate, Page::Properties, true);
                            }
                            self.setup = false;
                            if matches!(self.tool, Tool::Bone | Tool::Points) {
                                self.tool = Tool::Select;
                            }
                        }
                        if ui
                            .selectable_label(self.setup, "Setup")
                            .on_hover_text("Edit rest artwork, skeleton and binding")
                            .clicked()
                        {
                            self.cancel_point_gesture();
                            self.finish_transform();
                            self.history.commit();
                            if self.rig_test_active() {
                                self.navigate(Workspace::Rig, Page::Rigging, true);
                            }
                            self.setup = !self.action_open();
                            self.playing = false;
                        }
                        ui.label(RichText::new("MODE").size(9.).color(MUTED));
                    });
                });
            });
    }
    pub(super) fn tool_rail(&mut self, ui: &mut egui::Ui) {
        egui::Panel::left("tool-rail")
            .exact_size(52.)
            .frame(egui::Frame::new().fill(design::BACKGROUND).inner_margin(6))
            .show(ui, |ui| {
                egui::ScrollArea::vertical()
                    .id_salt("tool-rail-scroll")
                    .show(ui, |ui| {
                        for (tool, icon, name, hint) in [
                            (
                                Tool::Select,
                                Icon::Pointer,
                                "Select",
                                "Select artwork or pose controls · V",
                            ),
                            (Tool::Move, Icon::Move, "Move", "Move a layer or group · G"),
                            (
                                Tool::Rotate,
                                Icon::Rotate,
                                "Rotate",
                                "Rotate a layer around its pivot · R",
                            ),
                            (
                                Tool::Scale,
                                Icon::Scale,
                                "Scale",
                                "Scale a layer around its pivot · S",
                            ),
                            (
                                Tool::Points,
                                Icon::Points,
                                "Points",
                                "Edit vector points in Setup · A",
                            ),
                            (Tool::Drawing, Icon::Pen, "Draw", "Draw vector artwork · P"),
                            (
                                Tool::Bone,
                                Icon::Bone,
                                "Bone",
                                "Draw rest bones in Setup · B",
                            ),
                            (
                                Tool::Weight,
                                Icon::Weight,
                                "Weight",
                                "Inspect binding weights in Setup · W",
                            ),
                            (
                                Tool::Corrective,
                                Icon::Curve,
                                "Sculpt",
                                "Choose a corrective first in Rig / Controls",
                            ),
                        ] {
                            let enabled = (tool != Tool::Corrective
                                || self.selected_corrective.is_some())
                                && (tool != Tool::Points || self.setup);
                            ui.vertical_centered(|ui| {
                                if ui
                                    .add_enabled_ui(enabled, |ui| {
                                        design::icon_button(ui, icon, hint, self.tool == tool)
                                    })
                                    .inner
                                    .clicked()
                                {
                                    self.choose_tool(tool);
                                }
                                ui.label(
                                    RichText::new(name).size(8.5).color(if self.tool == tool {
                                        ACCENT
                                    } else {
                                        MUTED
                                    }),
                                );
                            });
                            ui.add_space(3.);
                        }
                        ui.separator();
                        ui.vertical_centered(|ui| {
                            if design::icon_button(ui, Icon::Fit, "Fit canvas · F", false).clicked()
                            {
                                self.zoom = 1.;
                                self.pan = Vec2::ZERO;
                            }
                            if design::icon_button(ui, Icon::Help, "Workflow guide", false)
                                .clicked()
                            {
                                self.workspace.guide = true;
                                self.workspace.guide_tab = 0;
                            }
                        });
                    });
            });
    }
    pub(super) fn choose_tool(&mut self, tool: Tool) {
        self.cancel_mesh_gesture();
        self.art.mesh.focused = false;
        self.art.sheet.focused = false;
        if tool == Tool::Points && !self.setup {
            self.message = "Switch to Setup to edit vector points.".into();
            return;
        }
        self.timeline_ui.focused = false;
        self.cancel_point_gesture();
        self.finish_transform();
        self.history.commit();
        if matches!(tool, Tool::Move | Tool::Rotate | Tool::Scale) {
            self.choose_transform_tool(tool);
            let w = if self.setup {
                Workspace::Draw
            } else {
                Workspace::Animate
            };
            self.workspace.prefs.workspace = w;
            self.workspace.prefs.page = Page::Properties;
            self.workspace_flags();
            return;
        }
        match tool {
            Tool::Drawing => self.navigate(Workspace::Draw, Page::Drawing, false),
            Tool::Bone => {
                self.navigate(Workspace::Rig, Page::Rigging, true);
                self.overlays = true;
            }
            Tool::Weight => {
                self.navigate(Workspace::Rig, Page::Properties, true);
                self.weights = true;
            }
            Tool::Corrective => {
                self.navigate(Workspace::Rig, Page::Controls, false);
                self.controls_tab = 1;
            }
            Tool::Points => {
                self.navigate(Workspace::Draw, Page::Properties, false);
                self.weights = false;
            }
            Tool::Select => {
                self.weights = false;
            }
            Tool::Move | Tool::Rotate | Tool::Scale => unreachable!(),
        }
        self.tool = tool;
    }
    pub(super) fn workspace_shortcuts(&mut self, ctx: &egui::Context) {
        if ctx.text_edit_focused() {
            return;
        }
        let (command, alt) = ctx.input(|i| (i.modifiers.command, i.modifiers.alt));
        if command {
            for (key, w) in [
                egui::Key::Num1,
                egui::Key::Num2,
                egui::Key::Num3,
                egui::Key::Num4,
                egui::Key::Num5,
            ]
            .into_iter()
            .zip(Workspace::ALL)
            {
                if ctx.input(|i| i.key_pressed(key)) {
                    self.navigate(w, w.pages()[0].0, true);
                }
            }
        } else if !alt {
            for (key, tool) in [
                (egui::Key::V, Tool::Select),
                (egui::Key::P, Tool::Drawing),
                (egui::Key::B, Tool::Bone),
                (egui::Key::W, Tool::Weight),
                (egui::Key::G, Tool::Move),
                (egui::Key::R, Tool::Rotate),
                (egui::Key::S, Tool::Scale),
                (egui::Key::A, Tool::Points),
            ] {
                if ctx.input(|i| i.key_pressed(key)) {
                    self.choose_tool(tool);
                }
            }
        }
    }
    pub(super) fn canvas_header(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            let (name, hint) = if self.show_tracking && self.tracking_ui.picking_seed() {
                (
                    "Pick tracking point",
                    "Click a detail on the reference / Escape cancels",
                )
            } else if self.rig_test_active() {
                (
                    "Test pose",
                    "Drag bone tips / Escape cancels / preview angles are not saved",
                )
            } else {
                match self.tool {
                    Tool::Select => ("Select", "Click artwork / G move / A edit points"),
                    Tool::Move => ("Move", "Drag artwork or X/Y handles / Shift constrains"),
                    Tool::Rotate => ("Rotate", "Drag around the pivot / Shift snaps 15 degrees"),
                    Tool::Scale => ("Scale", "Drag corner handles / Shift keeps proportions"),
                    Tool::Points => (
                        "Points",
                        "Square anchors / round handles / Shift constrains",
                    ),
                    Tool::Drawing => ("Draw", "Click or drag on the canvas"),
                    Tool::Bone => ("Bone", "Drag head to tip · Alt creates a root"),
                    Tool::Weight => ("Weights", "Choose an artwork point"),
                    Tool::Corrective => ("Sculpt", "Drag points to shape the corrective"),
                }
            };
            ui.label(RichText::new(name).strong());
            ui.add_sized(
                [(ui.available_width() - 205.).max(20.), 22.],
                egui::Label::new(RichText::new(hint).small().color(MUTED)).truncate(),
            )
            .on_hover_text(hint);
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if design::icon_button(ui, Icon::Fit, "Fit canvas · F", false).clicked() {
                    self.zoom = 1.;
                    self.pan = Vec2::ZERO;
                }
                if self.rig_test_active() {
                    ui.label(
                        RichText::new("TEST POSE · not saved")
                            .small()
                            .color(design::AMBER),
                    );
                } else if self.setup {
                    ui.label(RichText::new("World / Setup").small().color(MUTED));
                } else {
                    ui.selectable_value(&mut self.scene_ui.camera_view, false, "World");
                    ui.selectable_value(&mut self.scene_ui.camera_view, true, "Camera");
                }
            });
        });
        if !self.art.draft.is_empty() && self.tool != Tool::Drawing {
            ui.horizontal_wrapped(|ui| {
                ui.label(
                    RichText::new("Pending drawing path · not saved")
                        .small()
                        .color(design::AMBER),
                );
                if ui.button("Resume").clicked() {
                    self.choose_tool(Tool::Drawing);
                }
                if ui.button("Discard").clicked() {
                    self.cancel_drawing();
                }
            });
        }
        if self.tool == Tool::Points {
            self.point_options(ui);
        }
        if self.tool == Tool::Drawing {
            self.drawing_options(ui);
        }
        ui.separator();
    }
    pub(super) fn sync_tree_selection(&mut self) {
        self.sync_layer_selection();
        if self.workspace.last_selection != self.selected {
            self.workspace.last_selection = self.selected;
            self.workspace.reveal_selection = true;
            if let Some(mut node) = self.selected {
                while let Some((parent, _)) = self.document.parent_of(node) {
                    self.workspace.collapsed.remove(&parent);
                    node = parent;
                }
            }
        }
    }
    pub(super) fn initialize_tree(&mut self) {
        self.workspace.collapsed.clear();
        let selection = self.selected;
        self.document.root.visit(0, &mut |node, depth| {
            if depth > 0
                && matches!(node.content, Content::Group { .. })
                && selection.is_none_or(|id| node.find(id).is_none())
            {
                self.workspace.collapsed.insert(node.id);
            }
        });
    }
    pub(super) fn interface_guide(&mut self, ctx: &egui::Context) {
        if self.desktop.enabled {
            self.command_picker(ctx);
            if self.workspace.guide {
                self.desktop_help(ctx);
            }
            return;
        }
        if !self.workspace.guide {
            return;
        }
        let mut open = true;
        egui::Window::new("Rig Lab · Interface guide").open(&mut open).default_width(760.).max_width(800.).default_height(740.).anchor(egui::Align2::CENTER_CENTER,Vec2::ZERO).show(ctx,|ui|{
            ui.horizontal(|ui|{for (tab,label) in [(0,"Workflow"),(1,"Components"),(2,"Shortcuts"),(3,"Project")]{ui.selectable_value(&mut self.workspace.guide_tab,tab,label);}});ui.separator();
            egui::ScrollArea::vertical().id_salt("interface-guide-scroll").show(ui,|ui|{match self.workspace.guide_tab{
                0=>{ui.heading("One workspace for each part of the shot");ui.label("Keep the canvas clear. Choose a workspace, then a focused tool tab on the right. Setup edits rest artwork; Animate edits poses and keys.");for (i,w) in Workspace::ALL.into_iter().enumerate(){egui::Frame::new().fill(design::BACKGROUND).corner_radius(5).inner_margin(12).show(ui,|ui|{ui.horizontal(|ui|{ui.label(RichText::new(format!("0{}",i+1)).color(ACCENT).monospace());if design::button(ui,w.icon(),w.label(),false).clicked(){self.navigate(w,w.pages()[0].0,true);}ui.label(w.hint());});});}design::hint(ui,"Choose a layer in Layers or on the canvas. Properties follow the selection. Numeric drags undo as one action; Escape cancels the active edit. Export renders a snapshot and leaves your project editable.");},
                1=>{ui.heading("Graphite · interface components");ui.label("Shared tokens, original outline icons, explicit states, and compact controls.");design::section(ui,"Color roles");egui::Grid::new("palette-catalog").num_columns(5).spacing(Vec2::new(16.,10.)).show(ui,|ui|{for (index,(name,color)) in [("Viewport",design::BACKGROUND),("Panel",design::PANEL),("Raised",design::RAISED),("Border",design::BORDER),("Paper",Color32::WHITE),("Text",design::TEXT),("Muted",design::SUBTLE),("Selected",design::TEAL),("Keyframe",design::AMBER),("Error",design::ERROR)].into_iter().enumerate(){ui.allocate_ui_with_layout(Vec2::new(118.,50.),egui::Layout::top_down(egui::Align::Min),|ui|{let r=ui.allocate_space(Vec2::new(110.,26.)).1;ui.painter().rect_filled(r,4.,color);ui.label(RichText::new(name).small());});if index%5==4{ui.end_row();}}});design::section(ui,"Actions and states");ui.horizontal_wrapped(|ui|{design::button(ui,Icon::Export,"Primary action",true);design::button(ui,Icon::Save,"Secondary",false);design::icon_button(ui,Icon::Key,"Selected keyframe action",true);ui.add_enabled_ui(false,|ui|{design::button(ui,Icon::Trash,"Unavailable",false);});});design::section(ui,"Live property controls");design::slider(ui,"Opacity",&mut self.workspace.sample,0. ..=1.," (0–1)");design::advanced(ui,"catalog-properties","Advanced · sample settings","UI-only preview controls",|ui|{design::number(ui,"Amount",&mut self.workspace.sample," (0–1)",0. ..=1.,0.01);ui.checkbox(&mut self.workspace.sample_toggle,"Preview");});ui.add(egui::ProgressBar::new(self.workspace.sample).text("Sample render progress"));design::section(ui,"24-unit outline icons");egui::Grid::new("icon-catalog").num_columns(8).spacing(Vec2::new(16.,8.)).show(ui,|ui|{for (index,&(icon,label)) in design::ICONS.iter().enumerate(){ui.allocate_ui_with_layout(Vec2::new(68.,54.),egui::Layout::top_down(egui::Align::Center),|ui|{design::icon_button(ui,icon,label,false);ui.label(RichText::new(label).size(9.));});if index%8==7{ui.end_row();}}});},
                2=>{ui.heading("Keyboard reference");egui::Grid::new("shortcuts").spacing(Vec2::new(32.,12.)).show(ui,|ui|{for (key,label) in [("Cmd + 1…5","Draw · Rig · Animate · Scene · Deliver"),("V / G / R / S","Select / Move / Rotate / Scale"),("A / P / B / W","Points / Draw / Bone / Weights"),("F","Fit the canvas"),("Space","Play / pause"),("Left / Right","Step one frame; Shift steps ten"),("K","Insert pose keys"),("Cmd + Z / Shift + Cmd + Z","Undo / redo"),("Escape","Cancel active edit"),("Cmd + S / Shift + Cmd + S","Save / save as"),("Cmd + O / Cmd + N","Open / new project")]{ui.label(RichText::new(key).monospace().color(ACCENT));ui.label(label);ui.end_row();}});design::hint(ui,"Typing fields keep their keyboard input. Workspace and tool shortcuts are suspended while a dialog is open. Existing Auto-key behavior is unchanged and always shown beside transport.");},
                _=>{ui.heading("Project information");let mut name=self.document.name.clone();self.text_edit(ui,"Rename project",&mut name,Edit::RenameProject);ui.label(format!("{} × {} px · {:.3} fps · {} bones",self.document.width,self.document.height,self.document.animation.shot.fps(),self.document.skeleton.bones.len()));ui.label(self.file.as_ref().map_or("Not saved to a project file".into(),|p|p.display().to_string()));design::section(ui,"Import diagnostics");if self.document.diagnostics.is_empty(){ui.label("No import diagnostics.");}for note in &self.document.diagnostics{ui.label(note);}ui.separator();ui.label("Rig Lab 0.12.0 · macOS development build · private source");}
            }});
        });
        self.workspace.guide = open;
    }
}

type LayerRow = (Id, String, usize, bool, bool, bool);
pub(super) fn hierarchy_rows(
    root: &Node,
    collapsed: &std::collections::BTreeSet<Id>,
    query: &str,
) -> Vec<LayerRow> {
    fn matches(n: &Node, q: &str) -> bool {
        n.name.to_lowercase().contains(q)
            || n.children().is_ok_and(|c| c.iter().any(|n| matches(n, q)))
    }
    fn visit(
        n: &Node,
        depth: usize,
        collapsed: &std::collections::BTreeSet<Id>,
        q: &str,
        ancestor: bool,
        out: &mut Vec<LayerRow>,
    ) {
        if !q.is_empty() && !ancestor && !matches(n, q) {
            return;
        }
        let group = matches!(n.content, Content::Group { .. });
        out.push((n.id, n.name.clone(), depth, group, n.visible, n.locked));
        if (q.is_empty() && collapsed.contains(&n.id)) || !group {
            return;
        }
        if let Ok(children) = n.children() {
            for c in children {
                visit(
                    c,
                    depth + 1,
                    collapsed,
                    q,
                    ancestor || (!q.is_empty() && n.name.to_lowercase().contains(q)),
                    out,
                );
            }
        }
    }
    let mut out = Vec::new();
    visit(
        root,
        0,
        collapsed,
        &query.trim().to_lowercase(),
        false,
        &mut out,
    );
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn filtering_reveals_matching_descendants_without_changing_disclosure_state() {
        let mut d = Document::new("Tree", 32, 32).unwrap();
        let mut h = History::default();
        let root = d.root.id;
        h.execute(
            &mut d,
            "Group",
            Edit::NewGroup {
                parent: root,
                name: "Character".into(),
            },
        )
        .unwrap();
        let group = d.root.children().unwrap()[0].id;
        h.execute(
            &mut d,
            "Child",
            Edit::NewGroup {
                parent: group,
                name: "Left hand".into(),
            },
        )
        .unwrap();
        let collapsed = std::collections::BTreeSet::from([group]);
        assert_eq!(hierarchy_rows(&d.root, &collapsed, "").len(), 2);
        assert_eq!(hierarchy_rows(&d.root, &collapsed, "HAND").len(), 3);
        assert_eq!(collapsed.len(), 1);
        assert!(hierarchy_rows(&d.root, &collapsed, "missing").is_empty());
    }
}
