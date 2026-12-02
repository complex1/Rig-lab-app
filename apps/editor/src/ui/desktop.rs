//! Persistent desktop shell. Existing feature controllers remain the command boundary.
use super::*;
use commands::Command;
use panels::{PanelId, Placement};
use tools::{Group, ToolId};
#[derive(Clone, Copy)]
pub(super) struct Navigation {
    last: Pos2,
    zoom: bool,
    secondary: bool,
}
pub(super) struct DesktopUi {
    pub enabled: bool,
    pub active: ToolId,
    pub navigation: Option<Navigation>,
    pub audio_tab: usize,
    pub space_armed: bool,
    pub space_panned: bool,
    pub command_query: Option<String>,
    pub focus_command_query: bool,
    pub tools: std::collections::BTreeMap<ToolId, Rect>,
    pub commands: std::collections::BTreeMap<String, Rect>,
    pub canvas: Option<Rect>,
    pub context_rect: Option<Rect>,
    pub fit_scale: Option<f32>,
    pub fit_frames: u8,
    pub splitters: std::collections::BTreeMap<&'static str, Rect>,
    pub dock_rects: std::collections::BTreeMap<panels::DockSlot, Rect>,
    pub tab_rects: std::collections::BTreeMap<PanelId, Rect>,
    pub floating_viewport: Option<Vec2>,
    pub floating_epoch: u32,
    pub floating_rects: std::collections::BTreeMap<PanelId, Rect>,
    pub floating_gestures: std::collections::BTreeMap<PanelId, bool>,
    pub save_layout: bool,
    pub layout_name: String,
}
impl Default for DesktopUi {
    fn default() -> Self {
        Self {
            enabled: true,
            active: ToolId::SelectShape,
            navigation: None,
            audio_tab: 0,
            space_armed: false,
            space_panned: false,
            command_query: None,
            focus_command_query: false,
            tools: Default::default(),
            commands: Default::default(),
            canvas: None,
            context_rect: None,
            fit_scale: None,
            fit_frames: 0,
            splitters: Default::default(),
            dock_rects: Default::default(),
            tab_rects: Default::default(),
            floating_viewport: None,
            floating_epoch: 0,
            floating_rects: Default::default(),
            floating_gestures: Default::default(),
            save_layout: false,
            layout_name: String::new(),
        }
    }
}
fn paint_swatch(
    ui: &mut egui::Ui,
    paint: Option<&Paint>,
    fallback: [f32; 4],
    label: &str,
) -> Option<[f32; 4]> {
    let mut color = match paint {
        Some(Paint::Solid(color)) => *color,
        Some(Paint::Linear { .. } | Paint::Radial { .. }) => {
            ui.label("Gradient");
            fallback
        }
        None => fallback,
    };
    let hint = if matches!(paint, Some(Paint::Linear { .. } | Paint::Radial { .. })) {
        "Replace gradient with a solid color"
    } else {
        label
    };
    ui.color_edit_button_rgba_unmultiplied(&mut color)
        .on_hover_text(hint)
        .changed()
        .then_some(color)
}
impl Lab {
    pub(super) fn desktop_help(&mut self, ctx: &egui::Context) {
        let mut open = self.workspace.guide;
        egui::Window::new("Rig Lab Help").open(&mut open).default_size([650.,500.]).resizable(true).show(ctx,|ui|{
            ui.horizontal(|ui|{ui.selectable_value(&mut self.workspace.guide_tab,0,"Workflow");ui.selectable_value(&mut self.workspace.guide_tab,2,"Shortcuts");ui.selectable_value(&mut self.workspace.guide_tab,1,"Components");ui.selectable_value(&mut self.workspace.guide_tab,3,"Project");});ui.separator();
            egui::ScrollArea::vertical().show(ui,|ui|{match self.workspace.guide_tab{
                2=>{egui::Grid::new("desktop-shortcut-reference").striped(true).show(ui,|ui|{
                    for c in commands::SHORTCUTS{if let Some(shortcut)=c.shortcut(){ui.label(ctx.format_shortcut(&shortcut));ui.label(c.label());ui.end_row();}}
                    for d in tools::TOOLS{if let Some(key)=d.key{ui.label(format!("{key:?}"));ui.label(d.name);ui.end_row();}}
                    for (key,label) in [("Q","Select Shape (alternate)"),("Right drag","Pan workspace"),("Shift + right drag","Zoom workspace"),("Space + drag","Pan without starting playback"),("Escape","Cancel active gesture"),("Left / Right","Previous / next animation frame")]{ui.label(key);ui.label(label);ui.end_row();}
                });},
                1=>{egui::Grid::new("desktop-icon-reference").num_columns(4).show(ui,|ui|{for (i,(icon,label)) in design::ICONS.iter().enumerate(){design::icon_button(ui,*icon,label,false);ui.label(*label);if i%2==1{ui.end_row();}}});ui.separator();design::slider(ui,"Preview",&mut self.workspace.sample,0. ..=1.,"");ui.checkbox(&mut self.workspace.sample_toggle,"Sample state");},
                3=>{let mut name=self.document.name.clone();self.text_edit(ui,"Rename project",&mut name,Edit::RenameProject);ui.label(format!("{} × {} px · {:.3} fps · {} bones",self.document.width,self.document.height,self.document.animation.shot.fps(),self.document.skeleton.bones.len()));ui.label(self.file.as_ref().map_or("Not saved to a project file".into(),|p|p.display().to_string()));ui.separator();ui.strong("Import diagnostics");if self.document.diagnostics.is_empty(){ui.label("No import diagnostics.");}for note in &self.document.diagnostics{ui.label(note);}ui.separator();ui.label(format!("Rig Lab {} · private development application",env!("CARGO_PKG_VERSION")));},
                _=>{for (title,body) in [
                    ("Draw","Press B for the brush, V to select, or F1 to see all shortcuts. Set color and size above the canvas. Press [ or ] to resize a brush or stroke. Pen Path finishes with Enter. Escape cancels a draft."),
                    ("Rig","Use Setup to create the rest skeleton. Add Bone draws head to tip. Pose Bones selects existing bones. Test Bones previews a temporary deformation and restores it when you switch tools. Point Weights exposes binding for a selected vector shape."),
                    ("Animate","Switch to Animate, choose a frame and pose or transform your selection. Auto-key controls new keys. Use Channels or Motion Graph for timing and curves. Exposures edits drawing cells; Action Clips arranges reusable actions."),
                    ("Panels","Open panels from Window. Drag a tab to move it or use its Panel menu. Drag a resize handle to change the dock size. Window → Workspace layouts has presets and saved layouts."),
                    ("Properties","Properties follows your tool and selection. Select artwork to edit its appearance. Layer Settings contains visibility, parenting and compositing. Actions has separate views for reusable actions and placed clips."),
                ]{ui.strong(title);ui.label(body);ui.add_space(8.);}}
            }});
        });
        self.workspace.guide = open;
    }
    pub(super) fn desktop_status(&mut self, ui: &mut egui::Ui) {
        egui::Panel::bottom("desktop-status")
            .exact_size(20.)
            .frame(
                egui::Frame::new()
                    .fill(design::BACKGROUND)
                    .inner_margin(egui::Margin::symmetric(8, 2)),
            )
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.add_sized(
                        [(ui.available_width() - 170.).max(10.), 16.],
                        egui::Label::new(RichText::new(&self.message).small().color(MUTED))
                            .truncate(),
                    )
                    .on_hover_text(&self.message);
                    ui.label(
                        RichText::new(format!(
                            "{} × {}  ·  {:.2} fps",
                            self.document.width,
                            self.document.height,
                            self.document.animation.shot.fps()
                        ))
                        .small()
                        .color(MUTED),
                    );
                });
            });
    }
    pub(super) fn desktop_menu(&mut self, ui: &mut egui::Ui) {
        egui::Panel::top("desktop-menu")
            .exact_size(29.)
            .frame(
                egui::Frame::new()
                    .fill(design::BACKGROUND)
                    .inner_margin(egui::Margin::symmetric(6, 1)),
            )
            .show(ui, |ui| {
                self.desktop.commands.clear();
                egui::MenuBar::new().ui(ui, |ui| {
                    for &(label, items) in commands::MENUS {
                        ui.menu_button(label, |ui| {
                            for (i, c) in items.iter().copied().enumerate() {
                                if matches!(
                                    c,
                                    Command::Save
                                        | Command::Import
                                        | Command::Setup
                                        | Command::Channels
                                ) || (label == "Edit" && i == 2)
                                {
                                    ui.separator();
                                }
                                self.command_item(ui, c);
                            }
                        });
                    }
                    ui.menu_button("Window", |ui| {
                        self.layout_menu(ui);
                        ui.separator();
                        for id in PanelId::ALL {
                            self.command_item(ui, Command::Panel(id));
                        }
                        ui.separator();
                        self.command_item(ui, Command::ResetLayout);
                    });
                    ui.menu_button("Help", |ui| {
                        for &c in commands::HELP {
                            self.command_item(ui, c);
                        }
                    });
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if design::icon_button(ui, design::Icon::Save, "Save", false).clicked() {
                            self.invoke_command(Command::Save, ui.ctx());
                        }
                        let find_hint = format!(
                            "Find a Command · {}",
                            ui.ctx()
                                .format_shortcut(&Command::SearchCommands.shortcut().unwrap())
                        );
                        if design::icon_button(ui, design::Icon::Search, &find_hint, false)
                            .clicked()
                        {
                            self.invoke_command(Command::SearchCommands, ui.ctx());
                        }
                        ui.label(
                            RichText::new(if self.history.is_dirty() {
                                "Modified"
                            } else {
                                "Saved"
                            })
                            .small()
                            .color(MUTED),
                        );
                    });
                });
            });
    }
    pub(super) fn desktop_context_bar(&mut self, ui: &mut egui::Ui) {
        let response = egui::Panel::top("contextual-options")
            .frame(
                egui::Frame::new()
                    .fill(design::PANEL)
                    .inner_margin(egui::Margin::symmetric(6, 2)),
            )
            .show(ui, |ui| {
                ui.horizontal_wrapped(|ui| {
                    let id = self.current_desktop_tool();
                    let d = tools::definition(id);
                    design::icon_button(ui, d.icon, &format!("{}\n{}", d.name, d.hint), true);
                    ui.label(d.name).on_hover_text(d.hint);
                    if let Some(key) = d.key {
                        design::summary(ui, format!("{key:?}"));
                    }
                    ui.separator();
                    if ui
                        .small_button("Fit")
                        .on_hover_text("Fit Canvas · Home")
                        .clicked()
                    {
                        self.invoke_command(Command::Fit, ui.ctx());
                    }
                    ui.separator();
                    if self.tool == Tool::Drawing {
                        if self.pending_cell_edit() {
                            if ui.small_button("Finish").on_hover_text("Enter").clicked() {
                                self.finish_drawing();
                            }
                            if ui.small_button("Cancel").on_hover_text("Escape").clicked() {
                                self.cancel_drawing();
                            }
                        } else {
                            self.desktop_drawing_options(ui);
                        }
                        if !self.workspace.prefs.desktop.visible(PanelId::Style)
                            && ui.small_button("Tool settings").clicked()
                        {
                            self.workspace.prefs.desktop.open(PanelId::Style);
                        }
                    } else if self.tool == Tool::Points {
                        ui.checkbox(&mut self.points_ui.show_handles, "Handles");
                        ui.checkbox(&mut self.points_ui.topology.snap_anchors, "Auto snap");
                        ui.menu_button("Options", |ui| {
                            self.point_options(ui);
                            ui.checkbox(&mut self.points_ui.show_ids, "Point IDs");
                        });
                    } else if self.rig_tab || matches!(self.tool, Tool::Bone | Tool::Weight) {
                        egui::ComboBox::from_id_salt("desktop-bone")
                            .width(135.)
                            .selected_text(
                                self.selected_bone
                                    .and_then(|id| self.document.skeleton.bones.get(&id))
                                    .map_or("Select bone", |b| b.name.as_str()),
                            )
                            .show_ui(ui, |ui| {
                                for b in self.document.skeleton.bones.values() {
                                    ui.selectable_value(
                                        &mut self.selected_bone,
                                        Some(b.id),
                                        &b.name,
                                    );
                                }
                            });
                        if !self.setup {
                            ui.checkbox(&mut self.ik, "IK");
                        }
                    } else if matches!(self.tool, Tool::Move | Tool::Rotate | Tool::Scale) {
                        for (id, icon) in [
                            (ToolId::MoveLayer, design::Icon::Move),
                            (ToolId::RotateLayer, design::Icon::Rotate),
                            (ToolId::ScaleLayer, design::Icon::Scale),
                        ] {
                            if design::icon_button(
                                ui,
                                icon,
                                tools::definition(id).name,
                                self.current_desktop_tool() == id,
                            )
                            .clicked()
                            {
                                self.activate_desktop_tool(id);
                            }
                        }
                    }
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if !self.setup && self.document.scene.camera.enabled {
                            ui.selectable_value(&mut self.scene_ui.camera_view, true, "Camera");
                            if ui
                                .selectable_value(&mut self.scene_ui.camera_view, false, "World")
                                .clicked()
                                && self.current_desktop_tool() == ToolId::CameraPan
                            {
                                self.activate_desktop_tool(ToolId::SelectShape);
                            }
                            ui.separator();
                        }
                        if ui
                            .selectable_label(!self.setup, "Animate")
                            .on_hover_text("Edit current-frame animation values")
                            .clicked()
                        {
                            self.invoke_command(Command::Animate, ui.ctx());
                        }
                        if ui
                            .add_enabled(
                                !self.action_open(),
                                egui::Button::selectable(self.setup, "Setup"),
                            )
                            .on_hover_text("Edit rest artwork and skeleton")
                            .clicked()
                        {
                            self.invoke_command(Command::Setup, ui.ctx());
                        }
                    });
                });
            });
        self.desktop.context_rect = Some(response.response.rect);
    }
    fn desktop_drawing_options(&mut self, ui: &mut egui::Ui) {
        use art_ui::DrawMode;
        match self.art.mode {
            DrawMode::RasterPaint | DrawMode::RasterErase => {
                if self.art.mode == DrawMode::RasterPaint {
                    ui.color_edit_button_rgba_unmultiplied(&mut self.art.raster.brush.color)
                        .on_hover_text("Paint color");
                }
                ui.add(
                    egui::DragValue::new(&mut self.art.raster.brush.diameter)
                        .prefix("Size ")
                        .suffix(" px")
                        .range(1. ..=512.),
                );
                ui.checkbox(&mut self.art.pressure, "Pressure");
                let has_paint_layer = self
                    .selected
                    .and_then(|id| self.document.root.find(id))
                    .is_some_and(|node| matches!(node.content, Content::Raster { .. }));
                if !has_paint_layer {
                    let reason = self.command_reason(Command::NewRaster);
                    let mut button =
                        ui.add_enabled(reason.is_none(), egui::Button::new("New paint layer"));
                    if let Some(reason) = reason {
                        button = button.on_disabled_hover_text(reason);
                    }
                    if button.clicked() {
                        self.invoke_command(Command::NewRaster, ui.ctx());
                    }
                }
            }
            DrawMode::Brush => {
                ui.color_edit_button_rgba_unmultiplied(&mut self.art.stroke_rgba)
                    .on_hover_text("Ink color");
                ui.add(
                    egui::DragValue::new(&mut self.art.brush.diameter)
                        .prefix("Size ")
                        .suffix(" px")
                        .range(0.1..=200.),
                );
                ui.checkbox(&mut self.art.pressure, "Pressure");
            }
            DrawMode::Pen | DrawMode::Pencil | DrawMode::Rectangle | DrawMode::Ellipse => {
                ui.checkbox(&mut self.art.fill, "Fill")
                    .on_hover_text("Fill new shapes");
                ui.add_enabled_ui(self.art.fill, |ui| {
                    ui.color_edit_button_rgba_unmultiplied(&mut self.art.fill_rgba)
                        .on_hover_text("Fill color");
                });
                ui.checkbox(&mut self.art.stroke, "Stroke")
                    .on_hover_text("Outline new shapes");
                ui.add_enabled_ui(self.art.stroke, |ui| {
                    ui.color_edit_button_rgba_unmultiplied(&mut self.art.stroke_rgba)
                        .on_hover_text("Stroke color");
                    ui.add(
                        egui::DragValue::new(&mut self.art.width)
                            .suffix(" px")
                            .range(0.1..=200.),
                    );
                });
            }
            DrawMode::Text | DrawMode::VectorFill | DrawMode::RasterBucket => {}
        }
    }
    pub(super) fn desktop_panel_header(&mut self, ui: &mut egui::Ui, id: PanelId) -> bool {
        let state = self.workspace.prefs.desktop.state(id).clone();
        let response = ui
            .horizontal(|ui| {
                let icon = ui.allocate_space(Vec2::splat(12.)).1;
                design::paint_icon(
                    ui.painter(),
                    icon,
                    if state.collapsed {
                        design::Icon::Next
                    } else {
                        design::Icon::Down
                    },
                    MUTED,
                );
                let r = ui.selectable_label(false, id.label());
                if r.clicked() {
                    self.workspace
                        .prefs
                        .desktop
                        .panels
                        .get_mut(&id)
                        .unwrap()
                        .collapsed = !state.collapsed;
                }
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui
                        .small_button("×")
                        .on_hover_text("Hide panel · Window menu restores it")
                        .clicked()
                    {
                        self.workspace.prefs.desktop.place(id, Placement::Hidden);
                    }
                    if state.placement == Placement::Docked {
                        let r = ui.add_sized([18., 18.], egui::Button::new(""));
                        design::paint_icon(
                            ui.painter(),
                            r.rect.shrink(2.),
                            design::Icon::Export,
                            MUTED,
                        );
                        if r.on_hover_text("Float panel").clicked() {
                            self.workspace.prefs.desktop.place(id, Placement::Floating);
                        }
                    }
                });
            })
            .response;
        response.context_menu(|ui| {
            for (p, label) in [
                (Placement::Docked, "Dock"),
                (Placement::Floating, "Float"),
                (Placement::Hidden, "Hide"),
            ] {
                if ui.selectable_label(state.placement == p, label).clicked() {
                    self.workspace.prefs.desktop.place(id, p);
                    ui.close();
                }
            }
        });
        !self.workspace.prefs.desktop.state(id).collapsed
    }
    pub(super) fn desktop_tools(&mut self, ui: &mut egui::Ui) {
        self.desktop.tools.clear();
        ui.spacing_mut().item_spacing = Vec2::new(2., 2.);
        egui::ScrollArea::vertical()
            .id_salt("desktop-palette-scroll")
            .show(ui, |ui| {
                for group in Group::ALL {
                    ui.label(RichText::new(group.label()).size(10.).color(MUTED));
                    egui::Grid::new(("tool-group", group.label()))
                        .spacing(Vec2::new(2., 2.))
                        .show(ui, |ui| {
                            for (i, d) in
                                tools::TOOLS.iter().filter(|d| d.group == group).enumerate()
                            {
                                let reason = self.desktop_tool_reason(d.id);
                                let hint = format!(
                                    "{}{}\n{}{}",
                                    d.name,
                                    d.key.map(|k| format!(" ({k:?})")).unwrap_or_default(),
                                    d.hint,
                                    reason
                                        .as_ref()
                                        .map(|r| format!("\n{r}"))
                                        .unwrap_or_default()
                                );
                                let r = ui
                                    .add_enabled_ui(reason.is_none(), |ui| {
                                        design::icon_button(
                                            ui,
                                            d.icon,
                                            &hint,
                                            self.current_desktop_tool() == d.id,
                                        )
                                    })
                                    .inner;
                                self.desktop.tools.insert(d.id, r.rect);
                                if r.clicked() {
                                    self.activate_desktop_tool(d.id);
                                }
                                if i % 3 == 2 {
                                    ui.end_row();
                                }
                            }
                        });
                    ui.add_space(4.);
                }
            });
    }
    fn desktop_style(&mut self, ui: &mut egui::Ui) {
        match self.tool {
            Tool::Drawing => {
                self.desktop_tool_properties(ui);
                return;
            }
            Tool::Points => {
                design::section(ui, "Points");
                self.point_inspector(ui);
                return;
            }
            Tool::Weight => {
                if let Some(node) = self.selected {
                    self.binding_inspector(ui, node, !self.document.effective_locked(node));
                } else {
                    design::hint(ui, "Select a bound vector shape.");
                }
                return;
            }
            _ if self.rig_tab || self.tool == Tool::Bone => {
                self.rig_inspector(ui);
                return;
            }
            _ => {}
        }
        let Some(node) = self.selected.and_then(|id| {
            if self.setup {
                self.document.root.find(id).cloned()
            } else {
                self.document
                    .evaluate_frame(FrameTime::frame(self.frame as u32))
                    .ok()
                    .and_then(|f| f.root.find(id).cloned())
            }
        }) else {
            design::hint(ui, "Select artwork to edit its properties.");
            return;
        };
        let locked = self.document.effective_locked(node.id);
        let is_text = self.document.artwork.texts.contains_key(&node.id);
        let kind = match &node.content {
            Content::Path { .. } if is_text => "Text",
            Content::Path { .. } => "Vector shape",
            Content::Group { .. } => "Group",
            Content::Raster { .. } => "Paint layer",
            Content::Image { .. } => "Image",
        };
        design::section(ui, if locked { "Locked layer" } else { kind });
        ui.add_enabled_ui(!locked, |ui| {
            let mut name = node.name.clone();
            ui.scope(|ui| {
                ui.set_width(ui.available_width());
                self.text_edit(ui, "Rename layer", &mut name, |name| Edit::RenameLayer {
                    node: node.id,
                    name,
                });
            });
        });
        if self.layers_ui.selection.len() > 1 {
            design::summary(ui, "Editing the active layer in the selection");
        }
        if locked {
            design::summary(ui, "Use Layers to unlock the layer or its parent.");
        }
        let transform_tool = matches!(self.tool, Tool::Move | Tool::Rotate | Tool::Scale);
        if transform_tool {
            self.transform_properties(ui, node.id);
        }
        ui.add_enabled_ui(!locked, |ui| {
            if is_text {
                ui.horizontal_wrapped(|ui| {
                    if ui
                        .add_enabled(self.setup, egui::Button::new("Edit text"))
                        .clicked()
                    {
                        self.begin_text_edit(node.id);
                    }
                    if let Some(text) = self.document.artwork.texts.get(&node.id) {
                        design::summary(
                            ui,
                            format!("{} · {:.0} px", text.source.family, text.source.size),
                        );
                    }
                });
            } else {
                match &node.content {
                    Content::Path { fill, outline, .. } => {
                        if let Some(style) = self
                            .document
                            .artwork
                            .links
                            .get(&node.id)
                            .and_then(|id| self.document.artwork.styles.get(id))
                        {
                            design::summary(ui, format!("Linked style · {}", style.name));
                            ui.collapsing("Saved styles", |ui| self.style_panel(ui));
                        } else {
                            self.desktop_appearance(ui, node.id, fill, outline);
                        }
                    }
                    Content::Group { opacity, .. } => {
                        let mut percent = opacity * 100.;
                        let r = design::slider(ui, "Opacity", &mut percent, 0. ..=100., "%");
                        self.control_change(
                            &[r],
                            "Group opacity",
                            Edit::SetOpacity {
                                node: node.id,
                                opacity: percent / 100.,
                            },
                        );
                    }
                    Content::Image { width, height, .. } => {
                        design::summary(ui, format!("{width} × {height} px"));
                        if ui.small_button("Edit mesh…").clicked() {
                            self.open_raster_mesh(node.id);
                        }
                    }
                    Content::Raster { surface } => {
                        design::summary(ui, format!("{} × {} px", surface.width, surface.height));
                        if ui.small_button("Edit mesh…").clicked() {
                            self.open_raster_mesh(node.id);
                        }
                    }
                }
            }
        });
        if !transform_tool {
            ui.collapsing("Transform", |ui| self.transform_properties(ui, node.id));
        }
        if ui.small_button("Layer settings…").clicked() {
            self.workspace.prefs.desktop.open(PanelId::LayerSettings);
        }
    }
    fn desktop_tool_properties(&mut self, ui: &mut egui::Ui) {
        use art_ui::DrawMode;
        let pending = self.pending_cell_edit();
        match self.art.mode {
            DrawMode::Text => self.text_panel(ui),
            mode if mode.raster() => self.raster_controls(ui, pending),
            DrawMode::Brush => self.brush_controls(ui, pending),
            DrawMode::VectorFill => self.vector_fill_controls(ui, pending),
            _ => {
                design::section(ui, "Path options");
                ui.add_enabled_ui(!pending, |ui| {
                    ui.horizontal_wrapped(|ui| {
                        if matches!(self.art.mode, DrawMode::Pencil | DrawMode::Pen) {
                            ui.checkbox(&mut self.art.closed, "Close path");
                        }
                        if self.art.mode == DrawMode::Pencil {
                            ui.checkbox(&mut self.art.smooth, "Smooth freehand");
                        }
                    });
                    if matches!(self.art.mode, DrawMode::Rectangle | DrawMode::Ellipse) {
                        design::hint(
                            ui,
                            "Hold Shift for equal sides or Alt to draw from the center.",
                        );
                    }
                    if let Ok((parent, _)) = self.drawing_destination()
                        && let Some(node) = self.document.root.find(parent)
                    {
                        design::summary(ui, format!("Drawing into {}", node.name));
                    }
                    ui.collapsing("Saved styles", |ui| self.style_panel(ui));
                });
            }
        }
    }
    fn desktop_appearance(
        &mut self,
        ui: &mut egui::Ui,
        node: Id,
        fill: &Option<Paint>,
        outline: &Option<Box<Outline>>,
    ) {
        let mut fill_on = fill.is_some();
        let (fill_toggle, fill_color) = ui
            .horizontal(|ui| {
                let toggle = ui.checkbox(&mut fill_on, "Fill");
                let color = fill_on
                    .then(|| paint_swatch(ui, fill.as_ref(), self.art.fill_rgba, "Fill color"));
                (toggle, color.flatten())
            })
            .inner;
        if fill_toggle.changed() || fill_color.is_some() {
            let paint = fill_color
                .map(Paint::Solid)
                .or_else(|| fill.clone())
                .unwrap_or(Paint::Solid(self.art.fill_rgba));
            self.history.commit();
            self.edit(
                "Shape fill",
                Edit::SetFill {
                    node,
                    fill: fill_on.then_some(paint),
                },
            );
        }
        let mut stroke_on = outline.is_some();
        let mut stroke = outline.clone().unwrap_or_else(|| {
            Box::new(Outline {
                paint: Paint::Solid(self.art.stroke_rgba),
                width: self.art.width,
                cap: 1,
                join: 1,
                miter_limit: 4.,
                dash: vec![],
                dash_offset: 0.,
            })
        });
        let (toggle, color, width) = ui
            .horizontal_wrapped(|ui| {
                let toggle = ui.checkbox(&mut stroke_on, "Stroke");
                let mut color = None;
                let mut width = None;
                if stroke_on {
                    color = paint_swatch(
                        ui,
                        Some(&stroke.paint),
                        self.art.stroke_rgba,
                        "Stroke color",
                    );
                    width = Some(
                        ui.add(
                            egui::DragValue::new(&mut stroke.width)
                                .suffix(" px")
                                .range(0.1..=200.)
                                .clamp_existing_to_range(false),
                        )
                        .on_hover_text("Stroke width"),
                    );
                }
                (toggle, color, width)
            })
            .inner;
        if let Some(color) = color {
            stroke.paint = Paint::Solid(color);
        }
        let edit = ArtEdit::SetOutline {
            node,
            outline: stroke_on.then_some(stroke),
        }
        .into();
        if toggle.changed() || color.is_some() {
            self.history.commit();
            self.edit("Shape stroke", edit);
        } else if let Some(width) = width {
            self.control_change(&[width], "Stroke width", edit);
        }
    }
    pub(super) fn desktop_panel_content(&mut self, ui: &mut egui::Ui, id: PanelId) {
        ui.push_id(
            ("desktop-content", id, self.document.document_id.clone()),
            |ui| match id {
                PanelId::Tools => self.desktop_tools(ui),
                PanelId::Layers => self.layer_panel(ui),
                PanelId::Style => {
                    egui::ScrollArea::vertical()
                        .id_salt(("desktop-style-scroll", self.current_desktop_tool()))
                        .show(ui, |ui| self.desktop_style(ui));
                }
                PanelId::Timeline => self.desktop_timeline_content(ui),
                _ => {
                    egui::ScrollArea::vertical()
                        .id_salt(id)
                        .show(ui, |ui| match id {
                            PanelId::Actions => self.character_controls(ui),
                            PanelId::Library => {
                                self.media_ui.tab = 2;
                                self.production_media(ui);
                            }
                            PanelId::Audio => {
                                let old = self.media_ui.tab;
                                self.media_ui.tab = self.desktop.audio_tab;
                                self.production_media(ui);
                                self.desktop.audio_tab = self.media_ui.tab;
                                self.media_ui.tab = old;
                            }
                            PanelId::Effects => self.effects_panel(ui),
                            PanelId::Camera => self.scene_panel(ui),
                            PanelId::Tracking => self.tracking_panel(ui),
                            PanelId::Deformation => self.procedural_motion(ui),
                            PanelId::Characters => self.character_panel(ui),
                            PanelId::Delivery => {
                                self.media_ui.tab = 3;
                                self.production_media(ui);
                            }
                            PanelId::Output => self.color_panel(ui),
                            PanelId::Skeleton => self.bones_panel(ui),
                            PanelId::LayerSettings => {
                                self.properties(ui);
                                if self
                                    .selected
                                    .and_then(|id| self.document.root.find(id))
                                    .is_some_and(|node| {
                                        matches!(node.content, Content::Group { .. })
                                    })
                                {
                                    ui.collapsing("Group compositing", |ui| {
                                        self.composite_panel(ui)
                                    });
                                }
                            }
                            _ => unreachable!(),
                        });
                }
            },
        );
    }
    fn desktop_timeline_content(&mut self, ui: &mut egui::Ui) {
        let shot = self.document.animation.shot.clone();
        if self.action_open() {
            ui.horizontal(|ui| {
                ui.label(format!(
                    "Action: {}",
                    self.art.character.draft.as_ref().unwrap().name
                ));
                for (apply, label) in [(true, "Apply"), (false, "Cancel")] {
                    if ui.small_button(label).clicked()
                        && let Err(e) = self.end_action(apply)
                    {
                        self.message = format!("{e:#}");
                    }
                }
            });
        }
        ui.horizontal_wrapped(|ui| {
            for c in [
                Command::Channels,
                Command::Graph,
                Command::Exposures,
                Command::ActionClips,
            ] {
                if ui
                    .add_enabled(
                        self.command_reason(c).is_none(),
                        egui::Button::selectable(self.command_checked(c), c.label()),
                    )
                    .clicked()
                {
                    self.invoke_command(c, ui.ctx());
                }
            }
            ui.separator();
            for (icon, tip, frame) in [
                (design::Icon::First, "Rewind", shot.start),
                (
                    design::Icon::Previous,
                    "Previous frame",
                    (self.frame as u32).saturating_sub(1).max(shot.start),
                ),
            ] {
                if design::icon_button(ui, icon, tip, false).clicked() {
                    self.seek(frame);
                }
            }
            if ui
                .add_enabled_ui(self.command_reason(Command::Play).is_none(), |ui| {
                    design::icon_button(
                        ui,
                        if self.playing {
                            design::Icon::Pause
                        } else {
                            design::Icon::Play
                        },
                        "Play / Stop · Space",
                        self.playing,
                    )
                })
                .inner
                .clicked()
            {
                self.invoke_command(Command::Play, ui.ctx());
            }
            for (icon, tip, frame) in [
                (
                    design::Icon::Next,
                    "Next frame",
                    (self.frame as u32 + 1).min(shot.end - 1),
                ),
                (design::Icon::Last, "Last frame", shot.end - 1),
            ] {
                if design::icon_button(ui, icon, tip, false).clicked() {
                    self.seek(frame);
                }
            }
            let mut frame = self.frame as u32;
            if ui
                .add(
                    egui::DragValue::new(&mut frame)
                        .prefix("Frame ")
                        .range(shot.start..=shot.end - 1),
                )
                .changed()
            {
                self.seek(frame);
            }
            if design::icon_button(ui, design::Icon::Loop, "Loop playback", self.looping).clicked()
            {
                self.looping = !self.looping;
            }
            ui.checkbox(&mut self.auto_key, "Auto-key")
                .on_hover_text("Create keys when changing animated values");
            if ui
                .add_enabled_ui(self.command_reason(Command::KeyPose).is_none(), |ui| {
                    design::icon_button(ui, design::Icon::Key, "Insert pose keys", false)
                })
                .inner
                .clicked()
            {
                self.invoke_command(Command::KeyPose, ui.ctx());
            }
            ui.menu_button("Options", |ui| {
                ui.set_max_width(520.);
                self.timeline_actions(ui);
                ui.separator();
                if ui.button("Project settings…").clicked() {
                    self.invoke_command(Command::Shot, ui.ctx());
                    ui.close();
                }
            });
        });
        ui.separator();
        if self.art.character.clips && !self.action_open() {
            self.action_clips_timeline(ui, &shot);
        } else if self.art.sheet.open {
            self.sheet_actions(ui);
            self.exposure_sheet(ui);
        } else if self.show_graph {
            self.graph_editor(ui);
        } else {
            self.grouped_keyframes(ui);
        }
    }
    pub(super) fn desktop_sync_flags(&mut self) {
        let visible = |id| self.workspace.prefs.desktop.visible(id);
        self.show_controls = visible(PanelId::Actions);
        self.show_motion = visible(PanelId::Deformation);
        self.show_tracking = visible(PanelId::Tracking);
        self.show_scene = visible(PanelId::Camera);
        self.show_media =
            visible(PanelId::Library) || visible(PanelId::Audio) || visible(PanelId::Delivery);
        self.show_color = visible(PanelId::Output);
        self.show_art = self.tool == Tool::Drawing;
        if !self.show_tracking {
            self.tracking_ui.cancel_seed();
        }
        if !self.show_scene {
            self.scene_ui.focus_pick = false;
        }
    }
    pub(super) fn desktop_panel_focus(&mut self, ui: &egui::Ui, rect: Rect, id: PanelId) {
        if ui.input(|i| {
            i.pointer.any_pressed() && i.pointer.interact_pos().is_some_and(|p| rect.contains(p))
        }) {
            if id == PanelId::Timeline {
                self.timeline_ui.focused = !self.art.sheet.open;
                self.art.sheet.focused = self.art.sheet.open;
                self.layers_ui.focused = false;
            } else if id != PanelId::Layers {
                self.timeline_ui.focused = false;
                self.layers_ui.focused = false;
            }
        }
    }
    pub(super) fn desktop_navigation_input(
        &mut self,
        ui: &egui::Ui,
        response: &egui::Response,
    ) -> bool {
        if !self.desktop.enabled {
            return false;
        }
        let id = self.current_desktop_tool();
        let secondary = ui.input(|i| i.pointer.button_pressed(egui::PointerButton::Secondary));
        let space_pan = ui.input(|i| i.key_down(egui::Key::Space));
        if response.hovered()
            && (secondary
                || (response.drag_started()
                    && (matches!(id, ToolId::PanView | ToolId::ZoomView) || space_pan)))
            && let Some(p) = ui.input(|i| i.pointer.interact_pos())
        {
            if space_pan {
                self.desktop.space_panned = true;
            }
            self.playing = false;
            self.play_clock = None;
            self.desktop.navigation = Some(Navigation {
                last: if secondary {
                    p
                } else {
                    ui.input(|i| i.pointer.press_origin()).unwrap_or(p)
                },
                zoom: if secondary {
                    ui.input(|i| i.modifiers.shift)
                } else {
                    id == ToolId::ZoomView
                },
                secondary,
            });
        }
        if let Some(mut nav) = self.desktop.navigation {
            let button = if nav.secondary {
                egui::PointerButton::Secondary
            } else {
                egui::PointerButton::Primary
            };
            if let Some(p) = ui.input(|i| i.pointer.interact_pos()) {
                let delta = p - nav.last;
                if nav.zoom {
                    self.zoom = (self.zoom * (delta.x * 0.01).exp()).clamp(0.2, 5.);
                } else {
                    self.pan += delta;
                }
                nav.last = p;
                self.desktop.navigation = Some(nav);
            }
            if !ui.input(|i| i.pointer.button_down(button)) {
                self.desktop.navigation = None;
            }
            ui.ctx().set_cursor_icon(if nav.zoom {
                egui::CursorIcon::ZoomIn
            } else {
                egui::CursorIcon::Grabbing
            });
            return true;
        }
        matches!(id, ToolId::PanView | ToolId::ZoomView)
    }
    pub(super) fn desktop_shortcuts(&mut self, ctx: &egui::Context) {
        if self.cancel_dock_drag(ctx) {
            return;
        }
        if self.pending.is_some()
            || self.show_recovery
            || self.show_shot
            || self.show_export
            || self.workspace.guide
            || self.desktop.save_layout
            || self.desktop.command_query.is_some()
            || egui::Popup::is_any_open(ctx)
        {
            self.desktop.space_armed = false;
            return;
        }
        let typing = ctx.text_edit_focused();
        for c in commands::SHORTCUTS {
            if *c == Command::Play
                || (typing
                    && !matches!(
                        c,
                        Command::New
                            | Command::Open
                            | Command::Save
                            | Command::SaveAs
                            | Command::CloseTab
                    ))
            {
                continue;
            }
            if let Some(shortcut) = c.shortcut()
                && commands::consume_binding(ctx, shortcut, c.repeats())
            {
                self.invoke_command(*c, ctx);
                return;
            }
        }
        if typing {
            self.desktop.space_armed = false;
            return;
        }
        if commands::consume_binding(ctx, Command::Play.shortcut().unwrap(), false) {
            self.desktop.space_armed = true;
            self.desktop.space_panned = false;
            if !ctx.input(|i| i.key_released(egui::Key::Space)) {
                return;
            }
        }
        if ctx.input(|i| i.key_released(egui::Key::Space)) && self.desktop.space_armed {
            self.desktop.space_armed = false;
            if !self.desktop.space_panned {
                self.invoke_command(Command::Play, ctx);
            }
            self.desktop.space_panned = false;
            return;
        }
        // Held Space remains available for canvas navigation, but the exposure sheet must not
        // also toggle playback from a repeated key-down event.
        if ctx.input(|i| i.key_down(egui::Key::Space)) {
            return;
        }
        if self.raster_mesh_shortcuts(ctx)
            || self.sheet_shortcuts(ctx)
            || self.layer_shortcuts(ctx)
            || self.timeline_shortcuts(ctx)
            || self.drawing_shortcuts(ctx)
        {
            return;
        }
        if ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
            self.scene_ui.focus_pick = false;
            self.scene_ui.tilt_drag = None;
            self.tracking_ui.cancel_seed();
            self.desktop.navigation = None;
            self.cancel_point_gesture();
            self.cancel_mesh_gesture();
            if let Err(e) = self.history.cancel(&mut self.document) {
                self.message = format!("{e:#}");
            }
            self.rigging_ui.test_drag = None;
            self.rigging_ui.test_pose.clear();
            self.transform_ui = Default::default();
            self.drag = None;
            self.clear_timeline_gestures();
            self.playing = false;
            self.refresh_pose();
            return;
        }
        if ctx.input(|i| i.key_pressed(egui::Key::Delete) || i.key_pressed(egui::Key::Backspace)) {
            self.invoke_command(Command::Delete, ctx);
            return;
        }
        self.frame_shortcuts(ctx);
        let unmodified = |key| {
            commands::consume_binding(
                ctx,
                egui::KeyboardShortcut::new(egui::Modifiers::NONE, key),
                false,
            )
        };
        if unmodified(egui::Key::Q) {
            self.activate_desktop_tool(ToolId::SelectShape);
            return;
        }
        for d in tools::TOOLS {
            if d.key.is_some_and(unmodified) {
                self.activate_desktop_tool(d.id);
                return;
            }
        }
    }
}
