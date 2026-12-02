use crate::{
    import,
    model::{Content, Document, Pose, point},
    render, verify,
};
use anyhow::{Context, Result};
use eframe::{
    egui::{self, Color32, FontId, Pos2, Rect, RichText, Sense, Stroke, Vec2},
    egui_wgpu,
};
use std::{
    path::{Path, PathBuf},
    time::Instant,
};
use vello_cpu::kurbo::{Affine, Point, Shape};

const ACCENT: Color32 = Color32::from_rgb(128, 218, 186);
const MUTED: Color32 = Color32::from_rgb(146, 159, 167);

#[derive(Clone, Copy, PartialEq)]
enum Backend {
    Gpu,
    Cpu,
}

#[derive(Clone, Copy)]
enum Drag {
    Tip,
    Point(u64, usize),
    Pan,
}

pub struct Lab {
    document: Document,
    state: egui_wgpu::RenderState,
    gpu: Option<render::Gpu>,
    gpu_id: Option<egui::TextureId>,
    cpu_image: Option<egui::TextureHandle>,
    backend: Backend,
    selected: Option<u64>,
    setup: bool,
    overlays: bool,
    weights: bool,
    playing: bool,
    frame: f64,
    zoom: f32,
    pan: Vec2,
    bend_positive: bool,
    drag: Option<Drag>,
    before_drag: Option<Document>,
    before_rename: Option<Document>,
    undo: Vec<Document>,
    redo: Vec<Document>,
    file: Option<PathBuf>,
    message: String,
    render_ms: f64,
    last_tick: Instant,
    smoke_path: Option<PathBuf>,
    smoke_requested: bool,
    paint_count: usize,
}

impl Lab {
    pub fn new(
        cc: &eframe::CreationContext<'_>,
        path: Option<PathBuf>,
        smoke_path: Option<PathBuf>,
    ) -> Result<Self> {
        let mut visuals = egui::Visuals::dark();
        visuals.panel_fill = Color32::from_rgb(29, 34, 39);
        visuals.window_fill = visuals.panel_fill;
        visuals.faint_bg_color = Color32::from_rgb(37, 44, 49);
        visuals.extreme_bg_color = Color32::from_rgb(22, 27, 31);
        visuals.override_text_color = Some(Color32::from_rgb(212, 219, 221));
        visuals.selection.bg_fill = Color32::from_rgb(44, 81, 72);
        visuals.selection.stroke = Stroke::new(1., ACCENT);
        cc.egui_ctx.set_theme(egui::Theme::Dark);
        cc.egui_ctx.set_visuals_of(egui::Theme::Dark, visuals);
        let mut style = (*cc.egui_ctx.style_of(egui::Theme::Dark)).clone();
        style.spacing.item_spacing = Vec2::new(8., 4.);
        style.spacing.button_padding = Vec2::new(10., 5.);
        cc.egui_ctx.set_style_of(egui::Theme::Dark, style);
        let document = if let Some(path) = &path {
            read_document(path)?
        } else {
            import::parse(import::DEMO, "Courier")?
        };
        let mut selected = None;
        document.root.visit(0, &mut |node, _| {
            if node.source_id == "arm-sleeve" {
                selected = Some(node.id);
            }
        });
        let state = cc
            .wgpu_render_state
            .clone()
            .context("This prototype requires the wgpu renderer")?;
        Ok(Self {
            document,
            state,
            gpu: None,
            gpu_id: None,
            cpu_image: None,
            backend: Backend::Gpu,
            selected,
            setup: false,
            overlays: true,
            weights: false,
            playing: false,
            frame: 0.,
            zoom: 1.,
            pan: Vec2::ZERO,
            bend_positive: false,
            drag: None,
            before_drag: None,
            before_rename: None,
            undo: Vec::new(),
            redo: Vec::new(),
            file: path,
            message: "Drag the hand control to pose the arm. Switch to Setup to edit its curves."
                .into(),
            render_ms: 0.,
            last_tick: Instant::now(),
            smoke_path,
            smoke_requested: false,
            paint_count: 0,
        })
    }

    fn remember(&mut self, before: Document) {
        if before != self.document {
            self.undo.push(before);
            if self.undo.len() > 60 {
                self.undo.remove(0);
            }
            self.redo.clear();
        }
    }

    fn undo(&mut self, redo: bool) {
        let (source, dest) = if redo {
            (&mut self.redo, &mut self.undo)
        } else {
            (&mut self.undo, &mut self.redo)
        };
        if let Some(previous) = source.pop() {
            dest.push(std::mem::replace(&mut self.document, previous));
            self.playing = false;
        }
    }

    fn result(&mut self, result: Result<String>) {
        self.message = match result {
            Ok(message) => message,
            Err(error) => format!("{error:#}"),
        };
    }

    fn open(&mut self) {
        if let Some(path) = rfd::FileDialog::new()
            .add_filter("SVG or Rig Lab project", &["svg", "json"])
            .pick_file()
        {
            match read_document(&path) {
                Ok(document) => {
                    let before = std::mem::replace(&mut self.document, document);
                    self.remember(before);
                    self.file = if path.extension().is_some_and(|e| e == "json") {
                        Some(path)
                    } else {
                        None
                    };
                    self.frame = 0.;
                    self.selected = None;
                    self.pan = Vec2::ZERO;
                    self.zoom = 1.;
                    self.playing = false;
                    self.message =
                        "Imported editable artwork. See Import notes for the supported subset."
                            .into();
                }
                Err(error) => self.message = format!("Import failed: {error:#}"),
            }
        }
    }

    fn save(&mut self) {
        let path = self.file.clone().or_else(|| {
            rfd::FileDialog::new()
                .set_file_name("courier.riglab.json")
                .save_file()
        });
        if let Some(path) = path {
            let result = (|| -> Result<String> {
                self.document.validate()?;
                let bytes = serde_json::to_vec_pretty(&self.document)?;
                let temporary = path.with_extension("json.tmp");
                std::fs::write(&temporary, bytes)?;
                std::fs::rename(temporary, &path)?;
                self.file = Some(path.clone());
                Ok(format!("Saved {}", path.display()))
            })();
            self.result(result);
        }
    }

    fn export(&mut self) {
        if let Some(path) = rfd::FileDialog::new()
            .add_filter("PNG", &["png"])
            .set_file_name("courier-frame.png")
            .save_file()
        {
            let result = (|| -> Result<String> {
                let ops = render::evaluate(
                    &self.document,
                    if self.setup {
                        Pose::default()
                    } else {
                        self.document.pose
                    },
                    self.setup,
                )?;
                let image = if self.backend == Backend::Gpu {
                    let mut renderer = render::Gpu::new(
                        self.state.device.clone(),
                        self.state.queue.clone(),
                        self.document.width,
                        self.document.height,
                    );
                    renderer.render(&ops, Affine::IDENTITY)?;
                    renderer.readback()?
                } else {
                    render::cpu(
                        &ops,
                        self.document.width,
                        self.document.height,
                        Affine::IDENTITY,
                    )?
                };
                render::save_png(&path, image)?;
                Ok(format!(
                    "Exported {} × {} PNG",
                    self.document.width, self.document.height
                ))
            })();
            self.result(result);
        }
    }

    fn insert_key(&mut self) {
        let before = self.document.clone();
        self.document.insert_key(self.frame.round() as u32);
        self.remember(before);
        self.message = format!("Pose keyed at frame {}", self.frame.round());
    }

    fn shortcuts(&mut self, ctx: &egui::Context) {
        let (open, save, undo, redo, play, key, fit, escape) = ctx.input(|input| {
            (
                input.modifiers.command && input.key_pressed(egui::Key::O),
                input.modifiers.command && input.key_pressed(egui::Key::S),
                input.modifiers.command
                    && !input.modifiers.shift
                    && input.key_pressed(egui::Key::Z),
                input.modifiers.command && input.modifiers.shift && input.key_pressed(egui::Key::Z),
                !input.modifiers.command && input.key_pressed(egui::Key::Space),
                !input.modifiers.command && input.key_pressed(egui::Key::K),
                input.key_pressed(egui::Key::F),
                input.key_pressed(egui::Key::Escape),
            )
        });
        if open {
            self.open();
        }
        if save {
            self.save();
        }
        if ctx.text_edit_focused() {
            return;
        }
        if undo {
            self.undo(false);
        }
        if redo {
            self.undo(true);
        }
        if play && !self.setup {
            self.playing = !self.playing;
        }
        if key && !self.setup {
            self.insert_key();
        }
        if fit {
            self.zoom = 1.;
            self.pan = Vec2::ZERO;
        }
        if escape {
            if let Some(before) = self.before_drag.take() {
                self.document = before;
            }
            self.drag = None;
            self.playing = false;
        }
    }

    fn toolbar(&mut self, ui: &mut egui::Ui) {
        egui::Panel::top("header")
            .exact_size(65.)
            .frame(
                egui::Frame::new()
                    .fill(Color32::from_rgb(24, 29, 33))
                    .inner_margin(14),
            )
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.label(RichText::new("RIG LAB").strong().size(18.).color(ACCENT));
                    ui.separator();
                    ui.label(RichText::new(&self.document.name).strong());
                    ui.label(RichText::new("/ SVG motion study").color(MUTED));
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui.button("Export PNG").clicked() {
                            self.export();
                        }
                        if ui.button("Save").clicked() {
                            self.save();
                        }
                        if ui.button("Open SVG").clicked() {
                            self.open();
                        }
                        ui.separator();
                        if ui.selectable_label(!self.setup, "Animate").clicked() {
                            self.setup = false;
                        }
                        if ui.selectable_label(self.setup, "Setup").clicked() {
                            self.setup = true;
                            self.playing = false;
                        }
                    });
                });
            });
    }

    fn timeline(&mut self, ui: &mut egui::Ui) {
        egui::Panel::bottom("timeline")
            .default_size(154.)
            .min_size(140.)
            .resizable(true)
            .frame(
                egui::Frame::new()
                    .inner_margin(14)
                    .fill(Color32::from_rgb(25, 30, 35)),
            )
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    if ui
                        .add_enabled(
                            !self.setup,
                            egui::Button::new(if self.playing { "Pause" } else { "Play" }),
                        )
                        .clicked()
                    {
                        self.playing = !self.playing;
                    }
                    if ui.button("Start").clicked() {
                        self.frame = 0.;
                        self.document.pose = self.document.sample(0.);
                    }
                    ui.label(
                        RichText::new(format!("{:03}", self.frame.round() as u32))
                            .monospace()
                            .color(ACCENT),
                    );
                    ui.label(RichText::new("/ 072     24 fps").color(MUTED));
                    ui.separator();
                    if ui
                        .add_enabled(!self.setup, egui::Button::new("+ Set key   K"))
                        .clicked()
                    {
                        self.insert_key();
                    }
                    if ui.button("Remove key").clicked() {
                        let before = self.document.clone();
                        let frame = self.frame.round() as u32;
                        self.document.keys.retain(|key| key.frame != frame);
                        self.remember(before);
                    }
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        ui.label(RichText::new("KEYFRAMES").small().color(MUTED));
                    });
                });
                ui.add_space(6.);
                let (rect, response) = ui.allocate_exact_size(
                    Vec2::new(ui.available_width(), 72.),
                    Sense::click_and_drag(),
                );
                let painter = ui.painter_at(rect);
                let left = rect.left() + 130.;
                let right = rect.right() - 18.;
                let width = (right - left).max(1.);
                painter.text(
                    Pos2::new(rect.left(), rect.top() + 39.),
                    egui::Align2::LEFT_CENTER,
                    "Arm controls",
                    FontId::proportional(12.),
                    MUTED,
                );
                painter.rect_filled(
                    Rect::from_min_max(
                        Pos2::new(left, rect.top() + 28.),
                        Pos2::new(right, rect.bottom() - 6.),
                    ),
                    4.,
                    Color32::from_rgb(35, 43, 48),
                );
                for frame in (0..=72).step_by(6) {
                    let x = left + width * frame as f32 / 72.;
                    painter.line_segment(
                        [
                            Pos2::new(x, rect.top() + 19.),
                            Pos2::new(x, rect.bottom() - 6.),
                        ],
                        Stroke::new(1., Color32::from_rgb(49, 58, 64)),
                    );
                    painter.text(
                        Pos2::new(x, rect.top()),
                        egui::Align2::CENTER_TOP,
                        frame.to_string(),
                        FontId::monospace(10.),
                        MUTED,
                    );
                }
                for key in &self.document.keys {
                    let center = Pos2::new(left + width * key.frame as f32 / 72., rect.top() + 44.);
                    painter.add(egui::Shape::convex_polygon(
                        vec![
                            center + Vec2::new(0., -5.),
                            center + Vec2::new(5., 0.),
                            center + Vec2::new(0., 5.),
                            center + Vec2::new(-5., 0.),
                        ],
                        ACCENT,
                        Stroke::NONE,
                    ));
                }
                let x = left + width * self.frame as f32 / 72.;
                painter.line_segment(
                    [Pos2::new(x, rect.top() + 15.), Pos2::new(x, rect.bottom())],
                    Stroke::new(1.5, Color32::WHITE),
                );
                if (response.clicked() || response.dragged())
                    && let Some(pointer) = response.interact_pointer_pos()
                {
                    self.playing = false;
                    self.frame = (((pointer.x - left) / width).clamp(0., 1.) * 72.).round() as f64;
                    self.document.pose = self.document.sample(self.frame);
                }
            });
    }

    fn inspector(&mut self, ui: &mut egui::Ui) {
        egui::Panel::right("inspector").default_size(265.).min_size(225.).resizable(true).frame(egui::Frame::new().inner_margin(18).fill(Color32::from_rgb(29,34,39))).show(ui,|ui| {
            egui::ScrollArea::vertical().auto_shrink([false,false]).show(ui,|ui| {
            ui.label(RichText::new("PROJECT NAME").small().color(MUTED));
            let before_name=self.document.clone();
            let name=ui.text_edit_singleline(&mut self.document.name);
            if name.gained_focus() { self.before_rename=Some(before_name); }
            if name.lost_focus() && let Some(before)=self.before_rename.take() { self.remember(before); }
            ui.add_space(8.);
            ui.label(RichText::new("CHARACTER CONTROLS").small().color(MUTED));
            ui.add_space(9.);
            ui.heading(if self.setup { "Rest artwork" } else { "Arm pose" });
            ui.label(RichText::new(if self.setup { "Source curves remain editable." } else { "Two bones · weighted vector binding" }).small().color(MUTED));
            ui.add_space(15.);
            let before=self.document.clone();
            if !self.setup {
                let (mut shoulder,mut elbow)=(self.document.pose.shoulder.to_degrees(),self.document.pose.elbow.to_degrees());
                ui.label("Shoulder");
                let s=ui.add(egui::Slider::new(&mut shoulder,-100. ..=100.).suffix("°"));
                ui.label("Elbow");
                let e=ui.add(egui::Slider::new(&mut elbow,-160. ..=160.).suffix("°"));
                if s.drag_started() || e.drag_started() { self.before_drag=Some(before.clone()); }
                if s.changed() || e.changed() { self.playing=false; self.document.pose=Pose { shoulder:shoulder.to_radians(),elbow:elbow.to_radians() }; }
                if (s.drag_stopped() || e.drag_stopped()) && let Some(before)=self.before_drag.take() { self.remember(before); }
                if (s.changed() || e.changed()) && !s.dragged() && !e.dragged() { self.remember(before.clone()); }
                ui.checkbox(&mut self.bend_positive,"Reverse IK bend");
                ui.add_space(8.);
                if ui.button("Reset to rest pose").clicked() { self.document.pose=Pose::default(); self.remember(before.clone()); }
                ui.label(RichText::new("Pose edits are previews until you set a key. Scrubbing samples saved keys.").small().color(MUTED));
            } else {
                ui.label("Bone origin");
                let mut changed=false;
                ui.horizontal(|ui| {
                    changed |= ui.add(egui::DragValue::new(&mut self.document.rig.origin[0]).prefix("X ").speed(1.)).changed();
                    changed |= ui.add(egui::DragValue::new(&mut self.document.rig.origin[1]).prefix("Y ").speed(1.)).changed();
                });
                changed |= ui.add(egui::Slider::new(&mut self.document.rig.upper,20. ..=500.).text("Upper")).changed();
                changed |= ui.add(egui::Slider::new(&mut self.document.rig.lower,20. ..=500.).text("Lower")).changed();
                changed |= ui.add(egui::Slider::new(&mut self.document.rig.blend,5. ..=100.).text("Blend")).changed();
                if changed { self.remember(before.clone()); }
            }
            ui.add_space(15.);ui.separator();ui.add_space(9.);
            if let Some(node)=self.selected.and_then(|id| self.document.root.find_mut(id)) {
                ui.label(RichText::new("SELECTION").small().color(MUTED));
                ui.label(RichText::new(&node.name).strong());
                if let Content::Path { curve,bound,.. }=&mut node.content {
                    ui.label(RichText::new(format!("{} editable control points",curve.points().len())).small().color(MUTED));
                    if ui.checkbox(bound,"Bind to arm").changed() { self.remember(before.clone()); }
                }
            }
            ui.add_space(12.);ui.separator();ui.add_space(9.);
            ui.label(RichText::new("DISPLAY").small().color(MUTED));
            ui.checkbox(&mut self.overlays,"Show bones and controls");
            ui.checkbox(&mut self.weights,"Show binding weights");
            ui.horizontal(|ui| { ui.selectable_value(&mut self.backend,Backend::Gpu,"GPU");ui.selectable_value(&mut self.backend,Backend::Cpu,"CPU"); });
            ui.label(RichText::new(format!("Scene render  {:.2} ms",self.render_ms)).small().color(MUTED));
            egui::CollapsingHeader::new("Import notes").show(ui,|ui| { for note in &self.document.diagnostics { ui.label(RichText::new(note).small().color(MUTED)); } });
            ui.add_space(12.);
            ui.label(RichText::new("M0  ·  ENGINE PROTOTYPE").small().color(MUTED));
            });
        });
    }

    fn layers(&mut self, ui: &mut egui::Ui) {
        egui::Panel::left("layers")
            .default_size(222.)
            .min_size(175.)
            .resizable(true)
            .frame(
                egui::Frame::new()
                    .inner_margin(14)
                    .fill(Color32::from_rgb(26, 31, 35)),
            )
            .show(ui, |ui| {
                ui.label(RichText::new("SCENE").small().color(MUTED));
                ui.add_space(8.);
                ui.heading("Layers");
                ui.add_space(10.);
                let mut rows = Vec::new();
                self.document.root.visit(0, &mut |node, depth| {
                    rows.push((
                        node.id,
                        node.name.clone(),
                        depth,
                        matches!(node.content, Content::Group { .. }),
                    ))
                });
                egui::ScrollArea::vertical().show(ui, |ui| {
                    for (id, name, depth, group) in rows {
                        ui.horizontal(|ui| {
                            ui.add_space((depth.min(3) * 9) as f32);
                            let text = if group {
                                RichText::new(format!("v  {name}")).color(MUTED)
                            } else {
                                RichText::new(format!("·  {name}"))
                            };
                            if ui
                                .selectable_label(self.selected == Some(id), text)
                                .clicked()
                            {
                                self.selected = Some(id);
                            }
                        });
                    }
                });
            });
    }

    fn canvas(&mut self, ui: &mut egui::Ui) -> Result<()> {
        let area = ui.available_rect_before_wrap();
        let response = ui.allocate_rect(area, Sense::click_and_drag());
        let ppp = ui.ctx().pixels_per_point();
        let fit = ((area.width() - 70.) / self.document.width as f32)
            .min((area.height() - 55.) / self.document.height as f32)
            .max(0.05);
        if response.hovered() {
            let (scroll, pinch, command) =
                ui.input(|i| (i.smooth_scroll_delta, i.zoom_delta(), i.modifiers.command));
            if command || (pinch - 1.).abs() > 0.0001 {
                self.zoom = (self.zoom * pinch * (scroll.y * 0.002).exp()).clamp(0.2, 5.);
            } else {
                self.pan += scroll;
            }
        }
        let scale = fit * self.zoom;
        let size = Vec2::new(self.document.width as f32, self.document.height as f32) * scale;
        let stage = Rect::from_center_size(area.center() + self.pan, size);
        let to_screen = |p: Point| stage.min + Vec2::new(p.x as f32, p.y as f32) * scale;
        let from_screen = |p: Pos2| {
            Point::new(
                ((p.x - stage.min.x) / scale) as f64,
                ((p.y - stage.min.y) / scale) as f64,
            )
        };
        let pose = if self.setup {
            Pose::default()
        } else {
            self.document.pose
        };
        let joints = self.document.rig.joints(pose);
        if response.drag_started() {
            self.playing = false;
            let pointer = response.interact_pointer_pos().unwrap();
            let pan = ui.input(|i| {
                i.pointer.button_down(egui::PointerButton::Middle) || i.key_down(egui::Key::Space)
            });
            self.drag = if pan {
                Some(Drag::Pan)
            } else if !self.setup && to_screen(joints[2]).distance(pointer) < 28. {
                Some(Drag::Tip)
            } else {
                None
            };
            if self.setup
                && !pan
                && let Some(node) = self.selected.and_then(|id| self.document.root.find(id))
                && let Content::Path {
                    curve, transform, ..
                } = &node.content
            {
                let transform = Affine::new(*transform);
                for (index, p) in curve.points().iter().enumerate() {
                    if to_screen(transform * point(*p)).distance(pointer) < 12. {
                        self.drag = Some(Drag::Point(node.id, index));
                        break;
                    }
                }
            }
            self.before_drag = Some(self.document.clone());
        }
        if response.dragged()
            && let Some(pointer) = response.interact_pointer_pos()
        {
            match self.drag {
                Some(Drag::Pan) => self.pan += ui.input(|i| i.pointer.delta()),
                Some(Drag::Tip) => {
                    self.document.pose = self
                        .document
                        .rig
                        .solve_ik(from_screen(pointer), self.bend_positive)
                }
                Some(Drag::Point(id, index)) => {
                    if let Some(node) = self.document.root.find_mut(id)
                        && let Content::Path {
                            curve, transform, ..
                        } = &mut node.content
                    {
                        let p = Affine::new(*transform).inverse() * from_screen(pointer);
                        curve.set_point(index, [p.x, p.y]);
                    }
                }
                None => {}
            }
        }
        if response.drag_stopped() {
            if let Some(before) = self.before_drag.take() {
                self.remember(before);
            }
            self.drag = None;
        }
        if response.clicked()
            && let Some(pointer) = response.interact_pointer_pos()
        {
            let p = from_screen(pointer);
            let mut selected = None;
            self.document.root.visit(0, &mut |node, _| {
                if let Content::Path {
                    curve,
                    transform,
                    bound,
                    ..
                } = &node.content
                {
                    let path = if *bound && !self.setup {
                        self.document
                            .rig
                            .evaluated_path(curve, Affine::new(*transform), pose)
                    } else {
                        Affine::new(*transform) * curve.path()
                    };
                    if node.visible && path.winding(p) != 0 {
                        selected = Some(node.id);
                    }
                }
            });
            if selected.is_some() {
                self.selected = selected;
            }
        }
        let painter = ui.painter_at(area);
        painter.rect_filled(area, 0., Color32::from_rgb(38, 44, 49));
        painter.rect_filled(
            stage.translate(Vec2::new(0., 5.)).expand(2.),
            3.,
            Color32::from_black_alpha(40),
        );
        painter.rect_filled(stage, 1., Color32::from_rgb(243, 241, 232));
        let width = (area.width() * ppp).round().clamp(1., 4096.) as u16;
        let height = (area.height() * ppp).round().clamp(1., 4096.) as u16;
        let view = Affine::translate((
            ((stage.left() - area.left()) * ppp) as f64,
            ((stage.top() - area.top()) * ppp) as f64,
        )) * Affine::scale((scale * ppp) as f64);
        let start = Instant::now();
        let operations = render::evaluate(&self.document, pose, self.setup)?;
        let texture = if self.backend == Backend::Gpu {
            if self
                .gpu
                .as_ref()
                .is_none_or(|gpu| gpu.width != width || gpu.height != height)
            {
                if let Some(id) = self.gpu_id.take() {
                    self.state.renderer.write().free_texture(&id);
                }
                let gpu = render::Gpu::new(
                    self.state.device.clone(),
                    self.state.queue.clone(),
                    width,
                    height,
                );
                self.gpu_id = Some(self.state.renderer.write().register_native_texture(
                    &self.state.device,
                    &gpu.view,
                    eframe::wgpu::FilterMode::Linear,
                ));
                self.gpu = Some(gpu);
            }
            self.gpu.as_mut().unwrap().render(&operations, view)?;
            self.gpu_id.unwrap()
        } else {
            let image = render::cpu(&operations, width, height, view)?;
            let image = egui::ColorImage::from_rgba_premultiplied(
                [width as usize, height as usize],
                image.data_as_u8_slice(),
            );
            if let Some(texture) = &mut self.cpu_image {
                texture.set(image, egui::TextureOptions::LINEAR);
            } else {
                self.cpu_image = Some(ui.ctx().load_texture(
                    "cpu-canvas",
                    image,
                    egui::TextureOptions::LINEAR,
                ));
            }
            self.cpu_image.as_ref().unwrap().id()
        };
        self.render_ms = start.elapsed().as_secs_f64() * 1000.;
        painter.image(
            texture,
            area,
            Rect::from_min_max(Pos2::ZERO, Pos2::new(1., 1.)),
            Color32::WHITE,
        );
        if self.overlays {
            for (index, pair) in joints.windows(2).enumerate() {
                let a = to_screen(pair[0]);
                let b = to_screen(pair[1]);
                let delta = b - a;
                let normal = Vec2::new(-delta.y, delta.x).normalized() * 6.;
                painter.add(egui::Shape::convex_polygon(
                    vec![a, a + delta * 0.18 + normal, b, a + delta * 0.18 - normal],
                    Color32::from_rgba_unmultiplied(61, 154, 143, 100),
                    Stroke::new(1.5, ACCENT),
                ));
                painter.text(
                    a + Vec2::new(10., -20.),
                    egui::Align2::LEFT_CENTER,
                    if index == 0 { "upper_arm" } else { "forearm" },
                    FontId::monospace(10.),
                    Color32::from_rgb(32, 83, 78),
                );
            }
            for p in joints {
                painter.circle_filled(to_screen(p), 4., ACCENT);
                painter.circle_stroke(
                    to_screen(p),
                    4.,
                    Stroke::new(1., Color32::from_rgb(30, 83, 77)),
                );
            }
            painter.circle_stroke(
                to_screen(joints[2]),
                13.,
                Stroke::new(1.5, Color32::from_rgb(32, 107, 99)),
            );
        }
        if let Some(node) = self.selected.and_then(|id| self.document.root.find(id))
            && let Content::Path {
                curve,
                transform,
                bound,
                ..
            } = &node.content
            && (self.setup || self.weights)
        {
            for p in curve.points() {
                let rest = Affine::new(*transform) * point(p);
                let shown = if *bound && !self.setup {
                    self.document.rig.deform(rest, pose)
                } else {
                    rest
                };
                let weight = self.document.rig.weight(rest) as f32;
                let color = if self.weights {
                    Color32::from_rgb(
                        (240. * (1. - weight)) as u8,
                        (120. + 90. * weight) as u8,
                        (100. + 110. * weight) as u8,
                    )
                } else {
                    Color32::WHITE
                };
                painter.circle_filled(to_screen(shown), 3.5, color);
                painter.circle_stroke(
                    to_screen(shown),
                    3.5,
                    Stroke::new(1., Color32::from_rgb(36, 90, 86)),
                );
            }
        }
        painter.text(
            area.left_top() + Vec2::new(18., 15.),
            egui::Align2::LEFT_TOP,
            format!(
                "{}  /  {} × {}",
                if self.setup { "SETUP" } else { "CAMERA VIEW" },
                self.document.width,
                self.document.height
            ),
            FontId::monospace(10.),
            MUTED,
        );
        painter.text(
            area.right_top() + Vec2::new(-18., 15.),
            egui::Align2::RIGHT_TOP,
            format!("{:.0}%", scale * 100.),
            FontId::monospace(10.),
            MUTED,
        );
        Ok(())
    }
}

impl eframe::App for Lab {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        ui.set_style(ctx.style_of(egui::Theme::Dark));
        self.shortcuts(&ctx);
        let now = Instant::now();
        let delta = now.duration_since(self.last_tick).as_secs_f64();
        self.last_tick = now;
        if self.playing {
            self.frame = (self.frame + delta.min(0.1) * 24.) % 72.;
            self.document.pose = self.document.sample(self.frame);
            ctx.request_repaint();
        }
        self.toolbar(ui);
        egui::Panel::bottom("status")
            .exact_size(28.)
            .frame(egui::Frame::new().inner_margin(6))
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.label(RichText::new(&self.message).size(11.).color(MUTED));
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        ui.label(
                            RichText::new("F  fit     K  key     Space  play")
                                .size(10.)
                                .color(MUTED),
                        );
                    });
                });
            });
        self.timeline(ui);
        self.inspector(ui);
        self.layers(ui);
        egui::CentralPanel::no_frame().show(ui, |ui| {
            if let Err(error) = self.canvas(ui) {
                self.message = format!("Canvas error: {error:#}");
            }
        });
        self.paint_count += 1;
        if let Some(path) = self.smoke_path.clone() {
            ctx.request_repaint();
            if self.paint_count >= 8 && !self.smoke_requested {
                self.smoke_requested = true;
                let ctx = ctx.clone();
                ui.ctx().request_screenshot(move |image| {
                    if let Err(error) = verify::screenshot(&path, &image) {
                        eprintln!("Screenshot failed: {error:#}");
                    } else {
                        println!(
                            "Native GPU viewport captured: {} ({} × {})",
                            path.display(),
                            image.size[0],
                            image.size[1]
                        );
                    }
                    ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                });
            }
            if self.paint_count > 120 {
                ctx.send_viewport_cmd(egui::ViewportCommand::Close);
            }
        }
    }
}

fn read_document(path: &Path) -> Result<Document> {
    anyhow::ensure!(
        std::fs::metadata(path)?.len() <= 16 * 1024 * 1024,
        "File exceeds the 16 MB prototype limit"
    );
    let text = std::fs::read_to_string(path)?;
    let doc = if path.extension().is_some_and(|extension| extension == "svg") {
        import::parse(
            &text,
            path.file_stem()
                .and_then(|s| s.to_str())
                .unwrap_or("Imported artwork"),
        )?
    } else {
        serde_json::from_str(&text).context("Invalid Rig Lab project JSON")?
    };
    doc.validate()?;
    Ok(doc)
}
