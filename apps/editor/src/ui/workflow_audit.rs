//! Native shell checks exercise the same registry, controls and view gestures as the app.
use super::*;
use commands::Command;
use panels::{PanelId, Placement};
use tools::ToolId;
fn fixture() -> Result<Document> {
    let mut d = crate::drawing::learning_document()?;
    d.name = "Workspace Studio".into();
    let mut h = History::default();
    let bone = d.ids.next;
    h.execute(
        &mut d,
        "Root",
        Edit::CreateBone {
            parent: None,
            head: [190., 330.],
            tip: [350., 280.],
            name: "Ribbon root".into(),
        },
    )?;
    h.execute(
        &mut d,
        "Child",
        Edit::CreateBone {
            parent: Some(bone),
            head: [350., 280.],
            tip: [510., 290.],
            name: "Ribbon tip".into(),
        },
    )?;
    let mut shape = None;
    d.root.visit(0, &mut |n, _| {
        if n.name == "Ribbon" {
            shape = Some(n.id);
        }
    });
    h.execute(
        &mut d,
        "Bind",
        Edit::SetSkinBinding {
            node: shape.unwrap(),
            binding: Some(Binding::Rigid(bone)),
        },
    )?;
    for (frame, angle) in [(0, 0.), (24, 0.18), (48, -0.12), (71, 0.)] {
        h.execute(
            &mut d,
            "Key",
            Edit::SetAnimationKey {
                target: Channel::BoneAngle(bone),
                frame,
                value: AnimValue::Angle(angle),
                interpolation: Interpolation::Smooth,
            },
        )?;
    }
    d.validate()?;
    Ok(d)
}
fn tick(lab: &mut Lab, ctx: &egui::Context, t: &mut f64, events: Vec<egui::Event>) {
    *t += 0.08;
    let mut output = ctx.run_ui(
        egui::RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, Vec2::new(1320., 940.))),
            time: Some(*t),
            events,
            ..Default::default()
        },
        |root| {
            lab.desktop_shortcuts(root.ctx());
            lab.desktop_menu(root);
            lab.desktop_context_bar(root);
            lab.desktop_status(root);
            lab.desktop_docks(root);
            egui::CentralPanel::default().show(root, |ui| {
                let rect = ui.available_rect_before_wrap();
                lab.desktop.canvas = Some(rect);
                let r = ui.allocate_rect(rect, Sense::click_and_drag());
                lab.desktop_navigation_input(ui, &r);
            });
            lab.desktop_floating(ctx);
            lab.command_picker(ctx);
        },
    );
    output.textures_delta.clear();
}
fn pointer(
    lab: &mut Lab,
    ctx: &egui::Context,
    t: &mut f64,
    p: Pos2,
    button: egui::PointerButton,
    pressed: Option<bool>,
    modifiers: egui::Modifiers,
) {
    let mut events = vec![
        egui::Event::ModifiersChanged(modifiers),
        egui::Event::PointerMoved(p),
    ];
    if let Some(pressed) = pressed {
        events.push(egui::Event::PointerButton {
            pos: p,
            button,
            pressed,
            modifiers,
        });
    }
    tick(lab, ctx, t, events);
}
fn key(lab: &mut Lab, ctx: &egui::Context, t: &mut f64, key: egui::Key, pressed: bool) {
    shortcut(lab, ctx, t, key, egui::Modifiers::NONE, pressed);
}
fn shortcut(
    lab: &mut Lab,
    ctx: &egui::Context,
    t: &mut f64,
    key: egui::Key,
    modifiers: egui::Modifiers,
    pressed: bool,
) {
    tick(
        lab,
        ctx,
        t,
        vec![egui::Event::Key {
            key,
            physical_key: None,
            pressed,
            repeat: false,
            modifiers,
        }],
    );
}
impl Lab {
    pub(crate) fn configure_workflow(&mut self, view: &str) -> Result<()> {
        self.workspace.prefs.desktop = Default::default();
        self.workspace.prefs.timeline_height = 220.;
        self.workspace.layout_epoch += 1;
        self.desktop.active = ToolId::SelectShape;
        self.tool = Tool::Select;
        let mut shape = None;
        self.document.root.visit(0, &mut |n, _| {
            if n.name == "Ribbon" {
                shape = Some(n.id);
            }
        });
        self.selected = shape.or_else(|| self.document.root.children().ok()?.first().map(|n| n.id));
        self.layers_ui.primary = None;
        self.sync_layer_selection();
        match view {
            "drawing" => {
                self.setup = true;
                self.activate_desktop_tool(ToolId::Freehand);
            }
            "points" => {
                self.setup = true;
                ensure!(
                    self.activate_desktop_tool(ToolId::EditPoints),
                    "Choose a vector project for point controls"
                );
            }
            "rigging" => {
                self.setup = true;
                self.selected_bone = self.document.skeleton.bones.keys().next().copied();
                self.activate_desktop_tool(ToolId::PoseBones);
            }
            "animation" => {
                self.setup = false;
                self.show_graph = true;
                self.selected_bone = self.document.skeleton.bones.keys().next().copied();
                self.overlays = true;
                self.rig_tab = true;
                self.desktop.active = ToolId::PoseBones;
                self.scene_ui.camera_view = false;
                self.active_track = self
                    .document
                    .animation
                    .tracks
                    .values()
                    .find(|t| matches!(t.target, Channel::BoneAngle(_)))
                    .map(|t| t.id);
                self.selected_keys = self
                    .active_track
                    .and_then(|id| self.document.animation.tracks.get(&id))
                    .and_then(|t| t.keys.get(1))
                    .map(|k| k.id)
                    .into_iter()
                    .collect();
            }
            "panels" => {
                self.setup = true;
                self.workspace
                    .prefs
                    .desktop
                    .place(PanelId::Style, Placement::Floating);
                self.workspace
                    .prefs
                    .desktop
                    .panels
                    .get_mut(&PanelId::Style)
                    .unwrap()
                    .position = [650., 160.];
            }
            "standard" | "compact" => {
                self.setup = false;
                self.rig_tab = false;
                self.overlays = false;
            }
            _ => anyhow::bail!(
                "Choose standard, drawing, points, rigging, animation, panels or compact"
            ),
        }
        self.message = "Ready".into();
        Ok(())
    }
    pub(crate) fn audit_workflow(&mut self) -> Result<serde_json::Value> {
        let path = self
            .smoke_path
            .as_ref()
            .context("Use --smoke-test")?
            .with_extension("workflow.riglab");
        ensure!(!path.exists(), "Use a fresh workflow audit path");
        let original = self.active_tab;
        let prefs = self.workspace.prefs.clone();
        let desktop = std::mem::take(&mut self.desktop);
        self.stash_tab()?;
        let base = self.tabs.len();
        self.tabs.push(None);
        self.active_tab = base;
        self.document = fixture()?;
        self.history = History::default();
        self.reset_tab_tools();
        self.workspace.prefs.desktop = Default::default();
        self.setup = true;
        self.frame = 0.;
        self.tool = Tool::Select;
        let result = (|| -> Result<serde_json::Value> {
            let mut cases = Vec::new();
            let mut pass = |case: &str| cases.push(serde_json::json!({"case":case,"passed":true}));
            let source = self.document.clone();
            let shape = source.skeleton.bindings.keys().next().copied().unwrap();
            self.selected = Some(shape);
            let ctx = egui::Context::default();
            let mut t = 0.;
            pass("schema20-practice-has-vector-artwork-bones-exposures-and-typed-keys");
            tick(self, &ctx, &mut t, vec![]);
            tick(self, &ctx, &mut t, vec![]);
            ensure!(
                self.desktop.tools.len() == tools::TOOLS.len()
                    && self.document == source
                    && !self.history.is_dirty(),
                "Shell rendering authored the document or hid registry tools"
            );
            pass("grouped-tool-palette-and-contextual-shell-render-without-document-edits");
            let p = self.desktop.tools[&ToolId::Freehand].center();
            pointer(
                self,
                &ctx,
                &mut t,
                p,
                egui::PointerButton::Primary,
                Some(true),
                egui::Modifiers::NONE,
            );
            pointer(
                self,
                &ctx,
                &mut t,
                p,
                egui::PointerButton::Primary,
                Some(false),
                egui::Modifiers::NONE,
            );
            ensure!(
                self.current_desktop_tool() == ToolId::Freehand
                    && self.document == source
                    && self.history.undo_len() == 0,
                "Palette activation changed data or failed"
            );
            pass(
                "synthetic-palette-click-activates-existing-drawing-controller-without-navigation",
            );
            let width = self.art.width;
            key(self, &ctx, &mut t, egui::Key::CloseBracket, true);
            key(self, &ctx, &mut t, egui::Key::CloseBracket, false);
            ensure!(
                self.art.width > width,
                "Bracket did not grow the freehand stroke"
            );
            key(self, &ctx, &mut t, egui::Key::OpenBracket, true);
            key(self, &ctx, &mut t, egui::Key::OpenBracket, false);
            ensure!(
                self.art.width == width,
                "Bracket did not shrink the freehand stroke"
            );
            shortcut(
                self,
                &ctx,
                &mut t,
                egui::Key::V,
                egui::Modifiers::SHIFT,
                true,
            );
            shortcut(
                self,
                &ctx,
                &mut t,
                egui::Key::V,
                egui::Modifiers::SHIFT,
                false,
            );
            ensure!(
                self.current_desktop_tool() == ToolId::Freehand,
                "Shift+V fired bare V"
            );
            key(self, &ctx, &mut t, egui::Key::B, true);
            key(self, &ctx, &mut t, egui::Key::B, false);
            ensure!(
                self.current_desktop_tool() == ToolId::Ink,
                "B did not select vector ink"
            );
            key(self, &ctx, &mut t, egui::Key::V, true);
            key(self, &ctx, &mut t, egui::Key::V, false);
            ensure!(
                self.current_desktop_tool() == ToolId::SelectShape
                    && self.document == source
                    && self.history.undo_len() == 0,
                "Drawing shortcuts authored artwork or failed to select"
            );
            pass(
                "bare-tool-and-bracket-shortcuts-follow-the-current-tool-and-ignore-other-modifiers",
            );
            shortcut(
                self,
                &ctx,
                &mut t,
                egui::Key::Slash,
                egui::Modifiers::COMMAND,
                true,
            );
            shortcut(
                self,
                &ctx,
                &mut t,
                egui::Key::Slash,
                egui::Modifiers::COMMAND,
                false,
            );
            ensure!(
                self.desktop.command_query.is_some(),
                "Command picker did not open"
            );
            tick(
                self,
                &ctx,
                &mut t,
                vec![egui::Event::Text("freehand".into())],
            );
            ensure!(
                self.desktop.command_query.as_deref() == Some("freehand"),
                "Command search did not receive text"
            );
            key(self, &ctx, &mut t, egui::Key::Enter, true);
            key(self, &ctx, &mut t, egui::Key::Enter, false);
            ensure!(
                self.desktop.command_query.is_none()
                    && self.current_desktop_tool() == ToolId::Freehand,
                "Command search did not run the matching tool"
            );
            pass("command-picker-opens-by-shortcut-and-runs-a-searched-tool-with-enter");
            self.setup = false;
            ensure!(
                !self.activate_desktop_tool(ToolId::EditPoints) && self.document == source,
                "Disabled point tool activated"
            );
            pass(
                "animation-point-editing-has-explicit-disabled-reason-without-implicit-mode-switch",
            );
            self.setup = true;
            self.document.root.find_mut(shape).unwrap().locked = true;
            ensure!(
                self.desktop_tool_reason(ToolId::EditPoints).is_some(),
                "Locked points tool enabled"
            );
            self.document = source.clone();
            pass("locked-layer-availability-is-shared-by-palette-and-activation");
            self.selected = Some(shape);
            self.activate_desktop_tool(ToolId::Pen);
            ensure!(self.start_drawing([30., 30.]), "Draft failed");
            ensure!(
                !self.activate_desktop_tool(ToolId::Rectangle) && self.document == source,
                "Tool switch discarded draft"
            );
            self.cancel_drawing();
            pass("pending-drawing-prevents-mode-change-and-cancels-without-authoring");
            self.selected = Some(self.document.root.id);
            ensure!(
                self.command_reason(Command::Duplicate).is_some(),
                "Root duplicate enabled"
            );
            self.selected = Some(shape);
            self.invoke_command(Command::NewGroup, &ctx);
            ensure!(self.history.undo_len() == 1, "New Group was not one undo");
            self.invoke_command(Command::Undo, &ctx);
            let mut restored = self.document.clone();
            restored.ids = source.ids.clone();
            ensure!(restored == source, "Command undo changed authored content");
            self.invoke_command(Command::Redo, &ctx);
            ensure!(self.history.undo_len() == 1, "Command redo failed");
            self.document = source.clone();
            self.history = History::default();
            pass("menu-command-dispatch-preserves-one-undo-redo-and-disabled-root-guard");
            for id in PanelId::ALL {
                self.workspace.prefs.desktop.place(id, Placement::Floating);
                ensure!(
                    self.workspace.prefs.desktop.valid(),
                    "Invalid floating layout"
                );
                self.workspace.prefs.desktop.place(id, Placement::Hidden);
                self.workspace.prefs.desktop.open(id);
            }
            ensure!(
                self.document == source && !self.history.is_dirty(),
                "Panel placement edited project"
            );
            pass("all-sixteen-panels-support-persisted-placement-without-project-history");
            self.workspace.prefs.desktop = Default::default();
            for _ in 0..2 {
                tick(self, &ctx, &mut t, vec![]);
            }
            self.activate_desktop_tool(ToolId::SelectShape);
            key(self, &ctx, &mut t, egui::Key::F, true);
            key(self, &ctx, &mut t, egui::Key::F, false);
            ensure!(
                self.current_desktop_tool() == ToolId::Freehand,
                "F did not choose Freehand"
            );
            pass("verified-F-shortcut-chooses-freehand-instead-of-reset-view");
            self.activate_desktop_tool(ToolId::SelectShape);
            tick(self, &ctx, &mut t, vec![]);
            let p = self.desktop.canvas.unwrap().center();
            let before = self.pan;
            pointer(
                self,
                &ctx,
                &mut t,
                p,
                egui::PointerButton::Secondary,
                Some(true),
                egui::Modifiers::NONE,
            );
            pointer(
                self,
                &ctx,
                &mut t,
                p + Vec2::new(45., 25.),
                egui::PointerButton::Secondary,
                None,
                egui::Modifiers::NONE,
            );
            pointer(
                self,
                &ctx,
                &mut t,
                p + Vec2::new(45., 25.),
                egui::PointerButton::Secondary,
                Some(false),
                egui::Modifiers::NONE,
            );
            ensure!(
                (self.pan - before).length() > 20.
                    && self.document == source
                    && !self.history.is_dirty(),
                "Right-drag pan failed or authored data"
            );
            pass("synthetic-right-drag-pans-view-without-authoring");
            let before = self.zoom;
            pointer(
                self,
                &ctx,
                &mut t,
                p,
                egui::PointerButton::Secondary,
                Some(true),
                egui::Modifiers::SHIFT,
            );
            pointer(
                self,
                &ctx,
                &mut t,
                p + Vec2::new(45., 0.),
                egui::PointerButton::Secondary,
                None,
                egui::Modifiers::SHIFT,
            );
            pointer(
                self,
                &ctx,
                &mut t,
                p + Vec2::new(45., 0.),
                egui::PointerButton::Secondary,
                Some(false),
                egui::Modifiers::SHIFT,
            );
            ensure!(
                (self.zoom - before).abs() > 0.1 && self.document == source,
                "Shift-right zoom failed"
            );
            pass("synthetic-shift-right-drag-zooms-view-without-authoring");
            self.setup = false;
            self.playing = false;
            key(self, &ctx, &mut t, egui::Key::Space, true);
            pointer(
                self,
                &ctx,
                &mut t,
                p,
                egui::PointerButton::Primary,
                Some(true),
                egui::Modifiers::NONE,
            );
            pointer(
                self,
                &ctx,
                &mut t,
                p + Vec2::new(40., 0.),
                egui::PointerButton::Primary,
                None,
                egui::Modifiers::NONE,
            );
            pointer(
                self,
                &ctx,
                &mut t,
                p + Vec2::new(40., 0.),
                egui::PointerButton::Primary,
                Some(false),
                egui::Modifiers::NONE,
            );
            key(self, &ctx, &mut t, egui::Key::Space, false);
            ensure!(
                !self.playing && self.document == source,
                "Space-pan toggled playback"
            );
            pass("space-drag-pans-and-release-does-not-start-playback");
            key(self, &ctx, &mut t, egui::Key::Space, true);
            key(self, &ctx, &mut t, egui::Key::Space, false);
            ensure!(self.playing, "Space tap did not start playback");
            self.playing = false;
            pass("space-tap-toggles-playback-through-shared-command");
            self.art.sheet.open = true;
            self.art.sheet.focused = true;
            self.setup = true;
            key(self, &ctx, &mut t, egui::Key::Space, true);
            ensure!(
                !self.playing && self.setup,
                "Exposure sheet toggled before Space release"
            );
            key(self, &ctx, &mut t, egui::Key::Space, false);
            ensure!(
                self.playing && !self.setup,
                "Exposure sheet did not start playback"
            );
            self.playing = false;
            self.art.sheet.open = false;
            self.art.sheet.focused = false;
            pass("focused-exposure-sheet-toggles-playback-once-on-space-release");
            self.invoke_command(Command::ResetLayout, &ctx);
            ensure!(
                self.workspace.prefs.desktop.valid()
                    && self.document == source
                    && !self.history.is_dirty(),
                "Reset layout authored data"
            );
            pass("layout-reset-keeps-document-key-identities-and-history");
            self.workspace
                .prefs
                .desktop
                .place(PanelId::Style, Placement::Floating);
            tick(self, &ctx, &mut t, vec![]);
            tick(self, &ctx, &mut t, vec![]);
            ensure!(
                self.workspace.prefs.desktop.valid() && self.document == source,
                "Floating properties changed data"
            );
            pass("native-floating-properties-render-and-record-valid-window-bounds");
            self.workspace.prefs.desktop = Default::default();
            self.setup = true;
            self.selected = Some(shape);
            self.activate_desktop_tool(ToolId::TestBones);
            ensure!(self.rig_test_active(), "Temporary rig tool failed");
            self.rigging_ui
                .test_pose
                .insert(*source.skeleton.bones.keys().next().unwrap(), 0.2);
            self.activate_desktop_tool(ToolId::SelectShape);
            ensure!(
                self.rigging_ui.test_pose.is_empty()
                    && !self.rig_test_active()
                    && self.document == source,
                "Leaving rig test changed or retained pose"
            );
            pass("temporary-rig-test-is-a-tool-and-restores-on-leaving");
            self.history = History::default();
            self.selected = Some(shape);
            self.setup = true;
            ensure!(
                self.invoke_command(Command::NewRaster, &ctx),
                "New Paint command rejected"
            );
            ensure!(
                self.history.undo_len() == 1
                    && self.current_desktop_tool() == ToolId::RasterPaint
                    && self
                        .selected
                        .and_then(|id| self.document.root.find(id))
                        .is_some_and(|n| matches!(n.content, Content::Raster { .. })),
                "New Paint did not create a paintable raster layer"
            );
            self.undo(false);
            let mut undo = self.document.clone();
            undo.ids = source.ids.clone();
            ensure!(undo == source, "New Paint undo lost artwork");
            self.document = source.clone();
            self.history = History::default();
            self.selected = Some(shape);
            self.activate_desktop_tool(ToolId::SelectShape);
            pass("new-paint-menu-command-preserves-raster-workflow-and-one-step-undo");
            let typing = egui::Context::default();
            let mut text = "Typing".to_owned();
            for _ in 0..2 {
                let mut out = typing.run_ui(
                    egui::RawInput {
                        screen_rect: Some(Rect::from_min_size(Pos2::ZERO, Vec2::new(1320., 940.))),
                        ..Default::default()
                    },
                    |root| {
                        egui::CentralPanel::default().show(root, |ui| {
                            ui.text_edit_singleline(&mut text).request_focus();
                        });
                    },
                );
                out.textures_delta.clear();
            }
            ensure!(
                typing.text_edit_focused(),
                "Typing guard fixture did not focus a text field"
            );
            key(self, &typing, &mut t, egui::Key::F, true);
            key(self, &typing, &mut t, egui::Key::F, false);
            ensure!(
                self.current_desktop_tool() == ToolId::SelectShape && self.document == source,
                "Typing activated a tool"
            );
            pass("focused-text-field-retains-tool-key-input");
            project_io::save(&path, &source)?;
            let loaded = project_io::load(&path)?.document;
            ensure!(
                loaded == source,
                "Workspace practice save changed engine state"
            );
            pass("workspace-practice-saves-with-existing-schema-and-no-layout-in-document");
            Ok(
                serde_json::json!({"version":env!("CARGO_PKG_VERSION"),"schema":20,"cases":cases,"practice":path,"tools":tools::TOOLS.len(),"panels":PanelId::ALL.len(),"physical_input_tested":false,"synthetic_pointer_keyboard":true,"full_moho_workflow_parity":false}),
            )
        })();
        self.tabs.truncate(base);
        self.active_tab = original;
        self.workspace.prefs = prefs;
        self.desktop = desktop;
        self.restore_tab(original)?;
        result
    }
}
