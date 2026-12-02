//! W2 uses the real dock widgets with synthetic pointer events and isolated preferences.
use super::*;
use panels::{DockSlot, LayoutPreset, PanelId, Placement};
fn tick(lab: &mut Lab, ctx: &egui::Context, time: &mut f64, size: Vec2, events: Vec<egui::Event>) {
    *time += 0.08;
    let mut output = ctx.run_ui(
        egui::RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, size)),
            time: Some(*time),
            events,
            ..Default::default()
        },
        |root| {
            lab.desktop_shortcuts(ctx);
            lab.desktop_menu(root);
            lab.desktop_context_bar(root);
            lab.desktop_status(root);
            lab.desktop_docks(root);
            lab.desktop_sync_flags();
            egui::CentralPanel::default().show(root, |ui| {
                let r = ui.allocate_rect(ui.available_rect_before_wrap(), Sense::click_and_drag());
                lab.desktop.canvas = Some(r.rect);
                lab.canvas_stage(r.rect);
                lab.desktop_navigation_input(ui, &r);
            });
            lab.desktop_floating(ctx);
            lab.desktop_drop_targets(ctx);
        },
    );
    output.textures_delta.clear();
}
fn event(at: Pos2, pressed: Option<bool>) -> Vec<egui::Event> {
    let mut e = vec![egui::Event::PointerMoved(at)];
    if let Some(pressed) = pressed {
        e.push(egui::Event::PointerButton {
            pos: at,
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: egui::Modifiers::NONE,
        });
    }
    e
}
fn drag(lab: &mut Lab, ctx: &egui::Context, t: &mut f64, size: Vec2, start: Pos2, end: Pos2) {
    tick(lab, ctx, t, size, event(start, Some(true)));
    for step in 1..=4 {
        tick(
            lab,
            ctx,
            t,
            size,
            event(start + (end - start) * (step as f32 / 4.), None),
        );
    }
    tick(lab, ctx, t, size, event(end, Some(false)));
    tick(lab, ctx, t, size, vec![]);
}
impl Lab {
    pub(crate) fn configure_layout(&mut self, view: &str) -> Result<()> {
        let preset = match view {
            "standard" | "float" | "compact" => LayoutPreset::Standard,
            "drawing" => LayoutPreset::Drawing,
            "rigging" => LayoutPreset::Rigging,
            "animation" => LayoutPreset::Animation,
            "delivery" => LayoutPreset::Delivery,
            _ => anyhow::bail!(
                "Choose standard, drawing, rigging, animation, delivery, float or compact"
            ),
        };
        self.apply_layout_preset(preset);
        self.desktop.fit_scale = None;
        if view == "float" {
            self.workspace
                .prefs
                .desktop
                .place(PanelId::Camera, Placement::Floating);
            self.workspace
                .prefs
                .desktop
                .panels
                .get_mut(&PanelId::Camera)
                .unwrap()
                .position = [3000., 2000.];
        }
        self.message = "W2 · stable canvas view · drag panel tabs or resize handles".into();
        Ok(())
    }
    pub(crate) fn audit_layout(&mut self) -> Result<serde_json::Value> {
        let prefs = self.workspace.prefs.clone();
        let persist = self.workspace.persist;
        self.workspace.persist = false;
        let old_desktop = std::mem::take(&mut self.desktop);
        let original = self.active_tab;
        self.stash_tab()?;
        let base = self.tabs.len();
        let index = base;
        self.tabs.push(None);
        self.active_tab = index;
        self.document = crate::drawing::learning_document()?;
        self.history = History::default();
        self.setup = true;
        self.frame = 0.;
        self.selected = None;
        self.reset_tab_tools();
        self.selected = self.document.root.children()?.first().map(|n| n.id);
        let source = self.document.clone();
        let result = (|| -> Result<serde_json::Value> {
            let ctx = egui::Context::default();
            let mut t = 0.;
            let size = Vec2::new(1440., 1000.);
            let mut cases = Vec::new();
            let mut pass = |name: &str| cases.push(serde_json::json!({"case":name,"passed":true}));
            for preset in LayoutPreset::ALL {
                let mode = self.setup;
                let frame = self.frame;
                self.apply_layout_preset(preset);
                for _ in 0..3 {
                    tick(self, &ctx, &mut t, size, vec![]);
                }
                ensure!(
                    self.setup == mode
                        && self.frame == frame
                        && self.document == source
                        && !self.history.is_dirty(),
                    "Preset altered authored data or mode"
                );
                ensure!(self.workspace.prefs.valid(), "Preset invalid");
                pass(&format!(
                    "{}-preset-preserves-source-mode-frame-history",
                    preset.label()
                ));
            }
            self.apply_layout_preset(LayoutPreset::Standard);
            self.desktop.fit_scale = None;
            tick(self, &ctx, &mut t, size, vec![]);
            tick(self, &ctx, &mut t, size, vec![]);
            let upper = self.desktop.dock_rects[&DockSlot::Inspector];
            let lower = self.desktop.dock_rects[&DockSlot::Hierarchy];
            ensure!(
                lower.top() >= upper.bottom(),
                "Stacked dock hit areas overlap: {upper:?}, {lower:?}"
            );
            pass("stacked-dock-hit-areas-follow-visible-boundaries");
            self.zoom = 1.35;
            self.pan = Vec2::new(27., -18.);
            let fit = self.desktop.fit_scale.unwrap();
            let shape_before = self.canvas_stage(self.desktop.canvas.unwrap());
            for ppp in [1., 2.] {
                ctx.set_pixels_per_point(ppp);
                for dims in [[800., 600.], [1280., 800.], [1440., 900.], [1920., 1080.]] {
                    let v = Vec2::from(dims);
                    for _ in 0..3 {
                        tick(self, &ctx, &mut t, v, vec![]);
                    }
                    let area = self.desktop.canvas.unwrap();
                    let (_, scale) = self.canvas_stage(area);
                    ensure!(
                        (scale - shape_before.1).abs() < 1e-5
                            && self.desktop.fit_scale == Some(fit),
                        "Resizing zoomed canvas"
                    );
                    ensure!(
                        area.width() >= 350. && area.height() >= 210.,
                        "Canvas lost minimum area: {area:?}"
                    );
                    ensure!(
                        self.workspace.prefs.desktop.dock_width == 310.
                            && self.workspace.prefs.timeline_height == 220.,
                        "Viewport clamping overwrote saved sizes"
                    );
                    pass(&format!(
                        "{}x{}-at-{}x-preserves-view-and-requested-sizes",
                        dims[0], dims[1], ppp
                    ));
                }
            }
            ctx.set_pixels_per_point(1.);
            for _ in 0..3 {
                tick(self, &ctx, &mut t, size, vec![]);
            }
            for name in ["right", "upper", "bottom"] {
                let start = self.desktop.splitters[name].center();
                let direction = if name == "right" {
                    Vec2::new(-35., 0.)
                } else if name == "bottom" {
                    Vec2::new(0., -35.)
                } else {
                    Vec2::new(0., 35.)
                };
                let before = [
                    self.workspace.prefs.desktop.dock_width,
                    self.workspace.prefs.desktop.style_height,
                    self.workspace.prefs.timeline_height,
                ];
                drag(self, &ctx, &mut t, size, start, start + direction);
                let after = [
                    self.workspace.prefs.desktop.dock_width,
                    self.workspace.prefs.desktop.style_height,
                    self.workspace.prefs.timeline_height,
                ];
                ensure!(
                    before != after,
                    "{name} splitter missed: start={start:?}, before={before:?}, after={after:?}"
                );
                ensure!(
                    self.desktop.fit_scale == Some(fit)
                        && self.pan == Vec2::new(27., -18.)
                        && self.zoom == 1.35,
                    "Splitter changed view"
                );
                pass(&format!("{name}-splitter-drags-without-zoom-or-pan-change"));
            }
            let wanted = (
                self.workspace.prefs.desktop.dock_width,
                self.workspace.prefs.desktop.style_height,
                self.workspace.prefs.timeline_height,
            );
            for tool in [
                tools::ToolId::Freehand,
                tools::ToolId::Ink,
                tools::ToolId::SelectShape,
            ] {
                self.activate_desktop_tool(tool);
                for _ in 0..3 {
                    tick(self, &ctx, &mut t, size, vec![]);
                }
                ensure!(
                    wanted
                        == (
                            self.workspace.prefs.desktop.dock_width,
                            self.workspace.prefs.desktop.style_height,
                            self.workspace.prefs.timeline_height
                        ),
                    "Tool resized dock"
                );
                pass(&format!("{tool:?}-keeps-dock-sizes"));
            }
            self.setup = false;
            self.invoke_command(commands::Command::Graph, &ctx);
            for _ in 0..3 {
                tick(self, &ctx, &mut t, size, vec![]);
            }
            ensure!(
                self.workspace.prefs.timeline_height == wanted.2,
                "Graph changed bottom height"
            );
            pass("motion-graph-keeps-bottom-size");
            self.invoke_command(commands::Command::Panel(PanelId::Camera), &ctx);
            for _ in 0..3 {
                tick(self, &ctx, &mut t, size, vec![]);
            }
            ensure!(
                self.workspace
                    .prefs
                    .desktop
                    .state(PanelId::Camera)
                    .placement
                    == Placement::Docked,
                "Window did not dock camera"
            );
            pass("window-menu-opens-auxiliary-panel-as-tab");
            let start = self.desktop.tab_rects[&PanelId::Camera].center();
            let dest = self.desktop.dock_rects[&DockSlot::Hierarchy].center();
            drag(self, &ctx, &mut t, size, start, dest);
            ensure!(
                self.workspace.prefs.desktop.state(PanelId::Camera).slot == DockSlot::Hierarchy,
                "Tab drag did not move group"
            );
            pass("tab-drag-moves-between-groups");
            self.workspace
                .prefs
                .desktop
                .place(PanelId::Camera, Placement::Floating);
            self.workspace
                .prefs
                .desktop
                .panels
                .get_mut(&PanelId::Camera)
                .unwrap()
                .position = [3000., 2000.];
            for _ in 0..4 {
                tick(self, &ctx, &mut t, Vec2::new(800., 600.), vec![]);
            }
            let r = self.desktop.floating_rects[&PanelId::Camera];
            ensure!(
                r.left() >= 0. && r.top() >= 0. && r.right() <= 802. && r.bottom() <= 602.,
                "Float offscreen: {r:?}"
            );
            ensure!(
                self.workspace.prefs.desktop.state(PanelId::Camera).position == [3000., 2000.],
                "Read-only clamp overwrote float preferences"
            );
            pass("offscreen-float-recovers-without-overwriting-preferred-position");
            let encoded = serde_json::to_vec(&self.workspace.prefs)?;
            let read: workspace::Preferences = serde_json::from_slice(&encoded)?;
            ensure!(read.valid(), "Preference roundtrip invalid");
            pass("layout-preferences-roundtrip");
            self.desktop.fit_scale = Some(0.75);
            self.desktop.fit_frames = 3;
            self.zoom = 1.4;
            self.pan = Vec2::new(20., 30.);
            let own = self.active_tab;
            let mut other = source.clone();
            other.document_id = uuid::Uuid::new_v4().to_string();
            let path = self
                .smoke_path
                .as_ref()
                .unwrap()
                .with_extension("other-layout.riglab");
            ensure!(!path.exists(), "Use fresh audit path");
            project_io::save(&path, &other)?;
            self.open_tab_path(path)?;
            tick(self, &ctx, &mut t, size, vec![]);
            self.activate_tab(own)?;
            ensure!(
                self.desktop.fit_scale == Some(0.75)
                    && self.zoom == 1.4
                    && self.pan == Vec2::new(20., 30.),
                "Document tab lost its view"
            );
            pass("document-tabs-restore-independent-scale-zoom-pan");
            self.invoke_command(commands::Command::Fit, &ctx);
            ensure!(
                self.desktop.fit_scale.is_none() && self.zoom == 1. && self.pan == Vec2::ZERO,
                "Explicit fit failed"
            );
            pass("fit-canvas-explicitly-resets-view");
            ensure!(
                self.document == source && !self.history.is_dirty(),
                "Layout audit authored project"
            );
            pass("entire-layout-session-leaves-document-unchanged");
            Ok(
                serde_json::json!({"version":env!("CARGO_PKG_VERSION"),"cases":cases,"layoutVersion":2}),
            )
        })();
        self.tabs.truncate(base);
        self.restore_tab(original)?;
        self.desktop = old_desktop;
        self.workspace.prefs = prefs;
        self.workspace.persist = persist;
        result
    }
}
