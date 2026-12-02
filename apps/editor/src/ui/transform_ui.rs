use super::*;
use crate::transform::{self, Pivot, Snapshot, Space};

#[derive(Clone, Copy, PartialEq)]
enum Handle {
    Free,
    X,
    Y,
    Corner(usize),
    Turn,
    Pivot,
}
#[derive(Clone)]
struct Gesture {
    snapshot: Snapshot,
    handle: Handle,
    start: Point,
    pivot: Point,
    last_angle: f64,
    angle: f64,
}
pub(super) struct TransformUi {
    space: Space,
    pivot: Pivot,
    node: Option<Id>,
    snap: bool,
    grid: f64,
    aspect: bool,
    gesture: Option<Gesture>,
    numeric: bool,
    numeric_start: Option<Snapshot>,
    epoch: u32,
}
impl Default for TransformUi {
    fn default() -> Self {
        Self {
            space: Space::Local,
            pivot: Pivot::Center,
            node: None,
            snap: false,
            grid: 10.,
            aspect: true,
            gesture: None,
            numeric: false,
            numeric_start: None,
            epoch: 0,
        }
    }
}
fn is_transform(tool: Tool) -> bool {
    matches!(tool, Tool::Move | Tool::Rotate | Tool::Scale)
}
fn corners(bounds: scene_core::kurbo::Rect) -> [Point; 4] {
    [
        Point::new(bounds.x0, bounds.y0),
        Point::new(bounds.x1, bounds.y0),
        Point::new(bounds.x1, bounds.y1),
        Point::new(bounds.x0, bounds.y1),
    ]
}
fn frame_basis(snapshot: &Snapshot, space: Space) -> Affine {
    if space == Space::World {
        Affine::IDENTITY
    } else {
        snapshot.world()
    }
}
fn frame_bounds(snapshot: &Snapshot, space: Space) -> scene_core::kurbo::Rect {
    if space == Space::Local {
        snapshot.bounds
    } else {
        (snapshot.world() * snapshot.bounds.to_path(0.1)).bounding_box()
    }
}
impl Lab {
    pub(crate) fn audit_transforms(&mut self) -> Result<serde_json::Value> {
        let original = (
            self.document.clone(),
            std::mem::take(&mut self.history),
            self.selected,
            self.setup,
            self.frame,
            self.tool,
            self.rig_tab,
            self.auto_key,
            std::mem::take(&mut self.transform_ui),
            self.message.clone(),
        );
        let result = (|| -> Result<serde_json::Value> {
            let source = import::parse(
                r##"<svg xmlns="http://www.w3.org/2000/svg" width="640" height="480"><path id="box" d="M100 100H260V200H100Z" fill="#63d0b9"/></svg>"##,
                "Pointer audit",
            )?;
            let mut id = 0;
            source.root.visit(0, &mut |n, _| {
                if n.source_id == "box" {
                    id = n.id;
                }
            });
            ensure!(id != 0, "Missing audit shape");
            let mut cases = Vec::new();
            for (name, setup, auto_key, shift, cancel, return_start, click) in [
                (
                    "setup-move-one-undo",
                    true,
                    true,
                    false,
                    false,
                    false,
                    false,
                ),
                (
                    "setup-shift-constrains",
                    true,
                    true,
                    true,
                    false,
                    false,
                    false,
                ),
                (
                    "setup-escape-cancels",
                    true,
                    true,
                    false,
                    true,
                    false,
                    false,
                ),
                (
                    "animate-creates-keys-one-undo",
                    false,
                    true,
                    false,
                    false,
                    false,
                    false,
                ),
                (
                    "animate-auto-key-off-blocks",
                    false,
                    false,
                    false,
                    false,
                    false,
                    false,
                ),
                (
                    "animate-escape-cancels",
                    false,
                    true,
                    false,
                    true,
                    false,
                    false,
                ),
                (
                    "animate-return-to-start-no-op",
                    false,
                    true,
                    false,
                    false,
                    true,
                    false,
                ),
                (
                    "click-selects-without-edit",
                    true,
                    true,
                    false,
                    false,
                    false,
                    true,
                ),
                (
                    "setup-rotate-handle",
                    true,
                    true,
                    false,
                    false,
                    false,
                    false,
                ),
                (
                    "animate-rotate-handle",
                    false,
                    true,
                    false,
                    false,
                    false,
                    false,
                ),
                ("setup-scale-corner", true, true, false, false, false, false),
                (
                    "animate-scale-corner",
                    false,
                    true,
                    false,
                    false,
                    false,
                    false,
                ),
                (
                    "pivot-placement-ui-only",
                    false,
                    true,
                    false,
                    false,
                    false,
                    false,
                ),
            ] {
                self.document = source.clone();
                self.history = History::default();
                self.selected = Some(id);
                self.setup = setup;
                self.frame = 24.;
                let rotate = name.contains("rotate");
                let scale = name.contains("scale-corner");
                let pivot = name.starts_with("pivot-");
                self.tool = if rotate {
                    Tool::Rotate
                } else if scale || pivot {
                    Tool::Scale
                } else {
                    Tool::Move
                };
                self.rig_tab = false;
                self.auto_key = auto_key;
                self.transform_ui = TransformUi::default();
                let context = egui::Context::default();
                let modifiers = egui::Modifiers {
                    shift,
                    ..Default::default()
                };
                let mut time = 0.;
                let mut tick = |lab: &mut Lab, mut events: Vec<egui::Event>| -> Result<()> {
                    time += 0.02;
                    events.insert(0, egui::Event::ModifiersChanged(modifiers));
                    let input = egui::RawInput {
                        screen_rect: Some(Rect::from_min_size(Pos2::ZERO, Vec2::new(800., 600.))),
                        time: Some(time),
                        events,
                        ..Default::default()
                    };
                    let mut result = Ok(());
                    context
                        .run_ui(input, |root_ui| {
                            lab.shortcuts(root_ui.ctx());
                            egui::CentralPanel::default().show(root_ui, |ui| {
                                let response = ui.allocate_rect(
                                    Rect::from_min_size(Pos2::ZERO, Vec2::new(800., 600.)),
                                    Sense::click_and_drag(),
                                );
                                let frame = lab.transform_preview().unwrap();
                                result = lab
                                    .transform_input(
                                        ui,
                                        &response,
                                        &frame,
                                        |p| Point::new(p.x as f64, p.y as f64),
                                        |p| Pos2::new(p.x as f32, p.y as f32),
                                        1.,
                                    )
                                    .map(|_| ());
                            });
                        })
                        .drop_without_applying_deltas();
                    result
                };
                let start = if rotate {
                    Pos2::new(180., 74.)
                } else if scale {
                    Pos2::new(260., 200.)
                } else if pivot {
                    Pos2::new(180., 150.)
                } else {
                    Pos2::new(130., 120.)
                };
                let end = if click {
                    start
                } else if rotate {
                    Pos2::new(256., 150.)
                } else if scale {
                    Pos2::new(300., 225.)
                } else if pivot {
                    Pos2::new(210., 170.)
                } else {
                    Pos2::new(195., 145.)
                };
                tick(self, vec![])?;
                tick(
                    self,
                    vec![
                        egui::Event::PointerMoved(start),
                        egui::Event::PointerButton {
                            pos: start,
                            button: egui::PointerButton::Primary,
                            pressed: true,
                            modifiers,
                        },
                    ],
                )?;
                if !click {
                    tick(
                        self,
                        vec![egui::Event::PointerMoved(start + (end - start) * 0.4)],
                    )?;
                    tick(self, vec![egui::Event::PointerMoved(end)])?;
                }
                if return_start {
                    tick(self, vec![egui::Event::PointerMoved(start)])?;
                }
                if cancel {
                    tick(
                        self,
                        vec![egui::Event::Key {
                            key: egui::Key::Escape,
                            physical_key: None,
                            pressed: true,
                            repeat: false,
                            modifiers,
                        }],
                    )?;
                }
                tick(
                    self,
                    vec![egui::Event::PointerButton {
                        pos: if return_start { start } else { end },
                        button: egui::PointerButton::Primary,
                        pressed: false,
                        modifiers,
                    }],
                )?;
                let changed = !pivot && !cancel && !return_start && !click && (setup || auto_key);
                ensure!(
                    self.history.is_dirty() == changed,
                    "{name}: dirty state mismatch"
                );
                ensure!(
                    self.history.undo_len() == usize::from(changed),
                    "{name}: gesture undo mismatch"
                );
                let frame = self.transform_preview()?;
                let actual = Affine::new(frame.root.find(id).unwrap().transform);
                let expected = if changed && rotate {
                    Affine::translate((180., 150.))
                        * Affine::rotate(std::f64::consts::FRAC_PI_2)
                        * Affine::translate((-180., -150.))
                } else if changed && scale {
                    Affine::translate((180., 150.))
                        * Affine::scale(1.5)
                        * Affine::translate((-180., -150.))
                } else if changed {
                    Affine::translate((65., if shift { 0. } else { 25. }))
                } else {
                    Affine::IDENTITY
                };
                ensure!(
                    transform::near(actual, expected),
                    "{name}: unexpected transform {:?}",
                    actual.as_coeffs()
                );
                if !setup {
                    ensure!(
                        self.document.root == source.root,
                        "Animated edit changed rest artwork"
                    );
                }
                if !changed {
                    ensure!(
                        self.document.animation.tracks.is_empty(),
                        "{name}: no-op left keys"
                    );
                }
                if pivot {
                    ensure!(
                        matches!(self.transform_ui.pivot,Pivot::Custom(p) if (p-Point::new(210.,170.)).hypot()<1e-8),
                        "Pivot did not follow pointer"
                    );
                }
                if changed {
                    self.history.undo(&mut self.document)?;
                    ensure!(
                        self.document.root == source.root
                            && self.document.animation.tracks.is_empty(),
                        "{name}: undo mismatch"
                    );
                }
                cases.push(serde_json::json!({"case":name,"passed":true}));
            }
            self.document = source.clone();
            self.document.root.find_mut(id).unwrap().transform = [0.0001, 0., 0., 0.0001, 0., 0.];
            self.selected = Some(id);
            self.setup = true;
            self.tool = Tool::Select;
            self.history = History::default();
            self.transform_ui = TransformUi::default();
            let before = self.document.clone();
            let context = egui::Context::default();
            context
                .run_ui(
                    egui::RawInput {
                        screen_rect: Some(Rect::from_min_size(Pos2::ZERO, Vec2::new(400., 900.))),
                        ..Default::default()
                    },
                    |ui| {
                        ui.set_max_width(320.);
                        self.transform_properties(ui, id);
                    },
                )
                .drop_without_applying_deltas();
            ensure!(
                self.document == before && !self.history.is_dirty(),
                "Inspecting small imported scale changed authored data"
            );
            cases.push(serde_json::json!({"case":"inspector-small-import-scale-does-not-edit","passed":true}));
            Ok(
                serde_json::json!({"cases":cases,"synthetic_egui_pointer_and_keyboard_events":true,"physical_input_tested":false,"source_preserved":true}),
            )
        })();
        (
            self.document,
            self.history,
            self.selected,
            self.setup,
            self.frame,
            self.tool,
            self.rig_tab,
            self.auto_key,
            self.transform_ui,
            self.message,
        ) = original;
        self.refresh_pose();
        result
    }
    pub(super) fn finish_transform(&mut self) {
        let start = self
            .transform_ui
            .gesture
            .take()
            .map(|g| g.snapshot)
            .or(self.transform_ui.numeric_start.take());
        if let Some(start) = start {
            if start.unchanged(&self.document) {
                if let Err(e) = self.history.cancel(&mut self.document) {
                    self.message = format!("{e:#}");
                }
            } else {
                self.history.commit();
            }
            self.transform_ui.numeric = false;
        }
    }
    pub(super) fn reset_transform_selection(&mut self) {
        if self.transform_ui.node != self.selected {
            self.finish_transform();
            self.transform_ui.node = self.selected;
            self.transform_ui.pivot = Pivot::Center;
            self.transform_ui.epoch += 1;
        }
    }
    fn transform_preview(&self) -> Result<EvaluatedFrame> {
        if !self.setup {
            return self
                .document
                .evaluate_frame(FrameTime::frame(self.frame as u32));
        }
        let mut f = EvaluatedFrame::base(
            &self.document,
            self.document.root.clone(),
            self.document.skeleton.pose.clone(),
        );
        self.document.artwork.apply_styles(&mut f.root);
        self.document
            .artwork
            .expose(&mut f.root, FrameTime::frame(self.frame as u32))?;
        Ok(f)
    }
    fn apply_transform(&mut self, snapshot: &Snapshot, next: Affine, rotation_hint: Option<f64>) {
        match snapshot.plan(&self.document, next, self.auto_key, rotation_hint) {
            Ok(Some(edit)) => {
                self.edit("Transform layer", edit);
            }
            Ok(None) => {}
            Err(e) => {
                self.message = format!("{e:#}");
            }
        }
    }
    fn numeric_transform(
        &mut self,
        responses: &[egui::Response],
        snapshot: &Snapshot,
        next: Affine,
        hint: Option<f64>,
    ) {
        if responses
            .iter()
            .any(|r| r.drag_started() || r.gained_focus())
        {
            self.begin("Transform layer");
            self.transform_ui.numeric = true;
            self.transform_ui.numeric_start = Some(snapshot.clone());
            self.playing = false;
        }
        if responses.iter().any(|r| r.changed()) {
            if !self.history.in_transaction() {
                self.begin("Transform layer");
                self.transform_ui.numeric = true;
                self.transform_ui.numeric_start = Some(snapshot.clone());
            }
            self.playing = false;
            self.apply_transform(snapshot, next, hint);
        }
        if responses.iter().any(|r| r.drag_stopped() || r.lost_focus()) {
            self.finish_transform();
        }
    }
    pub(super) fn transform_properties(&mut self, ui: &mut egui::Ui, id: Id) {
        self.reset_transform_selection();
        design::section(ui, "Layer transform");
        if ui.input(|i| i.key_pressed(egui::Key::Escape)) && self.transform_ui.numeric {
            let _ = self.history.cancel(&mut self.document);
            self.transform_ui.numeric = false;
            self.transform_ui.numeric_start = None;
            self.transform_ui.epoch += 1;
            self.refresh_pose();
            return;
        }
        let snapshot = self
            .transform_preview()
            .and_then(|f| Snapshot::new(&self.document, &f, id, self.setup, self.frame as u32));
        let Ok(snapshot) = snapshot else {
            design::hint(ui, "Choose a visible artwork layer or group to transform.");
            return;
        };
        if !self.desktop.enabled || !is_transform(self.tool) {
            ui.horizontal(|ui| {
                for (tool, icon, label) in [
                    (Tool::Move, design::Icon::Move, "Move"),
                    (Tool::Rotate, design::Icon::Rotate, "Rotate"),
                    (Tool::Scale, design::Icon::Scale, "Scale"),
                ] {
                    if design::button(ui, icon, label, self.tool == tool).clicked() {
                        self.choose_transform_tool(tool);
                    }
                }
            });
        }
        let reason = snapshot.edit_reason(&self.document);
        if let Some(reason) = &reason {
            design::hint(ui, reason);
        }
        ui.add_enabled_ui(reason.is_none(), |ui| {
            ui.push_id(
                ("layer-transform-fields", id, self.transform_ui.epoch),
                |ui| {
                    let world = self.transform_ui.space == Space::World;
                    let p = if world {
                        snapshot.world() * Point::ZERO
                    } else {
                        snapshot.local * Point::ZERO
                    };
                    ui.label(
                        RichText::new(if world {
                            "Position · world px"
                        } else {
                            "Position · parent px"
                        })
                        .small()
                        .color(MUTED),
                    );
                    let mut position = [p.x, p.y];
                    ui.horizontal(|ui| {
                        let x = ui.add(
                            egui::DragValue::new(&mut position[0])
                                .prefix("X ")
                                .speed(0.5)
                                .max_decimals(2),
                        );
                        let y = ui.add(
                            egui::DragValue::new(&mut position[1])
                                .prefix("Y ")
                                .speed(0.5)
                                .max_decimals(2),
                        );
                        let delta = Point::new(position[0], position[1]) - p;
                        let delta = if world {
                            delta
                        } else {
                            transform::vector(snapshot.parent, delta)
                        };
                        self.numeric_transform(&[x, y], &snapshot, snapshot.moved(delta), None);
                    });
                    let local = snapshot.local.as_coeffs();
                    let rotation = if self.setup {
                        local[1].atan2(local[0])
                    } else {
                        snapshot.rotation
                    };
                    ui.label(
                        RichText::new(if self.setup {
                            "Rotation · parent"
                        } else {
                            "Rotation · offset from rest"
                        })
                        .small()
                        .color(MUTED),
                    );
                    let mut degrees = rotation.to_degrees();
                    let r = ui.add(
                        egui::DragValue::new(&mut degrees)
                            .suffix("°")
                            .speed(0.5)
                            .max_decimals(2),
                    );
                    let delta = degrees.to_radians() - rotation;
                    self.numeric_transform(
                        &[r],
                        &snapshot,
                        snapshot.rotated(
                            delta,
                            snapshot.pivot(self.transform_ui.pivot),
                            Space::Local,
                        ),
                        Some(degrees.to_radians()),
                    );
                    let scale = if self.setup {
                        [
                            local[0].hypot(local[1]),
                            snapshot.local.determinant().abs() / local[0].hypot(local[1]),
                        ]
                    } else {
                        snapshot.scale
                    };
                    ui.label(
                        RichText::new(if self.setup {
                            "Scale · local axes"
                        } else {
                            "Scale · relative to rest"
                        })
                        .small()
                        .color(MUTED),
                    );
                    let mut percent = scale.map(|v| v * 100.);
                    ui.horizontal(|ui| {
                        let x = ui.add(
                            egui::DragValue::new(&mut percent[0])
                                .prefix("X ")
                                .suffix("%")
                                .range(0.1..=100000.)
                                .clamp_existing_to_range(false)
                                .speed(0.5)
                                .max_decimals(2),
                        );
                        let y = ui.add(
                            egui::DragValue::new(&mut percent[1])
                                .prefix("Y ")
                                .suffix("%")
                                .range(0.1..=100000.)
                                .clamp_existing_to_range(false)
                                .speed(0.5)
                                .max_decimals(2),
                        );
                        let mut factors =
                            [percent[0] / 100. / scale[0], percent[1] / 100. / scale[1]];
                        if self.transform_ui.aspect {
                            let f = if x.changed() { factors[0] } else { factors[1] };
                            factors = [f, f];
                        }
                        self.numeric_transform(
                            &[x, y],
                            &snapshot,
                            snapshot.scaled(
                                factors,
                                snapshot.pivot(self.transform_ui.pivot),
                                Space::Local,
                            ),
                            None,
                        );
                    });
                },
            );
            if !self.setup
                && design::button(ui, design::Icon::Key, "Key transforms here", false).clicked()
            {
                self.finish_transform();
                if let Ok(values) = snapshot.key_values(snapshot.local, snapshot.rotation) {
                    let edits = values
                        .into_iter()
                        .map(|(target, value)| Edit::SetAnimationKey {
                            target: target.clone(),
                            frame: self.frame as u32,
                            value,
                            interpolation: self
                                .document
                                .animation
                                .track(&target)
                                .and_then(|t| t.keys.iter().find(|k| k.frame == self.frame as u32))
                                .map_or(Interpolation::Smooth, |k| k.interpolation),
                        })
                        .collect();
                    self.edit("Key layer transforms", Edit::Batch(edits));
                }
            }
        });
        ui.collapsing("Transform options", |ui| {
            ui.horizontal(|ui| {
                ui.label("Axes");
                let before = self.transform_ui.space;
                ui.selectable_value(&mut self.transform_ui.space, Space::Local, "Local");
                ui.selectable_value(&mut self.transform_ui.space, Space::World, "World");
                if before != self.transform_ui.space {
                    self.finish_transform();
                }
            });
            ui.horizontal_wrapped(|ui| {
                ui.label("Pivot");
                for (value, label) in [(Pivot::Center, "Center"), (Pivot::Origin, "Origin")] {
                    if ui
                        .selectable_label(self.transform_ui.pivot == value, label)
                        .clicked()
                    {
                        self.finish_transform();
                        self.transform_ui.pivot = value;
                    }
                }
                if matches!(self.transform_ui.pivot, Pivot::Custom(_)) {
                    ui.label(RichText::new("Custom").color(ACCENT));
                }
            });
            ui.checkbox(&mut self.transform_ui.aspect, "Uniform scale / Shift");
            ui.horizontal(|ui| {
                ui.checkbox(&mut self.transform_ui.snap, "Snap");
                ui.add_enabled(
                    self.transform_ui.snap,
                    egui::DragValue::new(&mut self.transform_ui.grid)
                        .prefix("Grid ")
                        .suffix(" px")
                        .range(0.1..=1000.)
                        .speed(1.),
                );
            });
        });
        design::hint(
            ui,
            if self.setup {
                "Setup edits the rest artwork. Drag the pivot to place it; pivot placement creates no keys."
            } else if self.auto_key {
                "Auto-key creates keys for changed properties. Pivot placement creates no keys."
            } else {
                "Auto-key is off. Insert transform keys here before editing this frame."
            },
        );
        ui.separator();
    }
    pub(super) fn choose_transform_tool(&mut self, tool: Tool) {
        self.finish_transform();
        self.history.commit();
        self.tool = tool;
        self.rig_tab = false;
        self.weights = false;
        self.overlays = false;
        self.show_cages = false;
    }
    fn transform_handles(
        &self,
        snapshot: &Snapshot,
        to_screen: &impl Fn(Point) -> Pos2,
    ) -> Vec<(Handle, Pos2)> {
        let pivot = snapshot.pivot(self.transform_ui.pivot);
        let screen = |p| to_screen(snapshot.projection * p);
        let center = screen(snapshot.world() * pivot);
        let mut result = Vec::new();
        if self.tool == Tool::Move {
            let basis = frame_basis(snapshot, self.transform_ui.space);
            for (handle, axis) in [
                (Handle::X, Point::new(1., 0.)),
                (Handle::Y, Point::new(0., 1.)),
            ] {
                let direction =
                    (screen(snapshot.world() * pivot + transform::vector(basis, axis.to_vec2()))
                        - center)
                        .normalized();
                result.push((handle, center + direction * 62.));
            }
        } else if self.tool == Tool::Scale {
            let basis = frame_basis(snapshot, self.transform_ui.space);
            for (index, p) in corners(frame_bounds(snapshot, self.transform_ui.space))
                .into_iter()
                .enumerate()
            {
                result.push((Handle::Corner(index), screen(basis * p)));
            }
        } else if self.tool == Tool::Rotate {
            let top = screen(
                snapshot.world() * Point::new(snapshot.bounds.center().x, snapshot.bounds.y0),
            );
            let direction = (top - center).normalized();
            result.push((
                Handle::Turn,
                center
                    + if direction.is_finite() {
                        direction
                    } else {
                        Vec2::new(0., -1.)
                    } * 76.,
            ));
        }
        result.push((Handle::Pivot, center));
        result
    }
    pub(super) fn transform_input(
        &mut self,
        ui: &egui::Ui,
        response: &egui::Response,
        frame: &EvaluatedFrame,
        from_screen: impl Fn(Pos2) -> Point,
        to_screen: impl Fn(Point) -> Pos2,
        scale: f32,
    ) -> Result<bool> {
        if !is_transform(self.tool) {
            return Ok(false);
        }
        self.reset_transform_selection();
        if self.transform_ui.gesture.as_ref().is_some_and(|g| {
            g.snapshot.node != self.selected.unwrap_or(0)
                || g.snapshot.setup != self.setup
                || g.snapshot.frame != self.frame as u32
        }) {
            self.finish_transform();
        }
        let pan = ui.input(|i| {
            i.pointer.button_down(egui::PointerButton::Middle) || i.key_down(egui::Key::Space)
        });
        if response.drag_started() {
            self.playing = false;
            if pan {
                self.drag = Some(Drag::Pan);
            } else {
                let pointer = ui
                    .input(|i| i.pointer.press_origin())
                    .or(response.interact_pointer_pos())
                    .unwrap();
                let old = self.selected.and_then(|id| {
                    Snapshot::new(&self.document, frame, id, self.setup, self.frame as u32).ok()
                });
                let hit = old.as_ref().and_then(|s| {
                    self.transform_handles(s, &to_screen)
                        .into_iter()
                        .rev()
                        .find(|(_, p)| p.distance(pointer) < 11.)
                        .map(|(h, _)| h)
                });
                let in_bounds = old.as_ref().is_some_and(|s| {
                    s.bounds
                        .contains((s.projection * s.world()).inverse() * from_screen(pointer))
                });
                let handle = hit.or(in_bounds.then_some(if self.tool == Tool::Rotate {
                    Handle::Turn
                } else {
                    Handle::Free
                }));
                if handle.is_none() {
                    self.history.commit();
                    self.selected = picking::hit_scene(
                        &self.document,
                        frame,
                        from_screen(pointer),
                        3. / scale as f64,
                        self.setup,
                    )?;
                    self.selected_point = None;
                    self.reset_transform_selection();
                }
                if let Some(snapshot) = self.selected.and_then(|id| {
                    Snapshot::new(&self.document, frame, id, self.setup, self.frame as u32).ok()
                }) {
                    if let Some(reason) = snapshot.edit_reason(&self.document) {
                        self.message = reason;
                    } else {
                        let handle = handle.unwrap_or(if self.tool == Tool::Rotate {
                            Handle::Turn
                        } else {
                            Handle::Free
                        });
                        let start = snapshot.projection.inverse() * from_screen(pointer);
                        let pivot = snapshot.pivot(self.transform_ui.pivot);
                        let vector = start - snapshot.world() * pivot;
                        let last_angle = vector.y.atan2(vector.x);
                        if handle != Handle::Pivot {
                            self.begin("Transform layer");
                        }
                        self.transform_ui.gesture = Some(Gesture {
                            snapshot,
                            handle,
                            start,
                            pivot,
                            last_angle,
                            angle: 0.,
                        });
                    }
                }
            }
        }
        if response.dragged() {
            if matches!(self.drag, Some(Drag::Pan)) {
                self.pan += ui.input(|i| i.pointer.delta());
            } else if let Some(mut gesture) = self.transform_ui.gesture.take()
                && let Some(pointer) = response.interact_pointer_pos()
            {
                let s = &gesture.snapshot;
                let current = s.projection.inverse() * from_screen(pointer);
                let shift = ui.input(|i| i.modifiers.shift);
                let snapping = self.transform_ui.snap || ui.input(|i| i.modifiers.ctrl);
                let pivot_world = s.world() * gesture.pivot;
                let mut hint = None;
                let next = if gesture.handle == Handle::Pivot {
                    let mut p = s.world().inverse() * current;
                    if snapping {
                        p.x = transform::snap(p.x, self.transform_ui.grid);
                        p.y = transform::snap(p.y, self.transform_ui.grid);
                    }
                    self.transform_ui.pivot = Pivot::Custom(p);
                    None
                } else if self.tool == Tool::Move {
                    let basis = transform::linear(frame_basis(s, self.transform_ui.space));
                    let mut d = transform::vector(basis.inverse(), current - gesture.start);
                    if gesture.handle == Handle::X
                        || (shift && gesture.handle == Handle::Free && d.x.abs() >= d.y.abs())
                    {
                        d.y = 0.;
                    } else if gesture.handle == Handle::Y
                        || (shift && gesture.handle == Handle::Free)
                    {
                        d.x = 0.;
                    }
                    if snapping {
                        d.x = transform::snap(d.x, self.transform_ui.grid);
                        d.y = transform::snap(d.y, self.transform_ui.grid);
                    }
                    Some(s.moved(transform::vector(basis, d)))
                } else if self.tool == Tool::Rotate {
                    let basis = if self.transform_ui.space == Space::Local {
                        if s.setup {
                            transform::linear(s.parent)
                        } else {
                            transform::linear(s.parent * s.rest)
                        }
                    } else {
                        Affine::IDENTITY
                    };
                    let current = transform::vector(basis.inverse(), current - pivot_world);
                    let initial = transform::vector(basis.inverse(), gesture.start - pivot_world);
                    let angle = current.y.atan2(current.x);
                    if gesture.angle == 0. {
                        gesture.last_angle = initial.y.atan2(initial.x);
                    }
                    gesture.angle += (angle - gesture.last_angle + std::f64::consts::PI)
                        .rem_euclid(std::f64::consts::TAU)
                        - std::f64::consts::PI;
                    gesture.last_angle = angle;
                    let angle = if snapping || shift {
                        transform::snap(gesture.angle, 15_f64.to_radians())
                    } else {
                        gesture.angle
                    };
                    hint = Some(
                        s.rotation
                            + angle
                                * if self.transform_ui.space == Space::World {
                                    (s.parent * s.rest).determinant().signum()
                                } else {
                                    1.
                                },
                    );
                    Some(s.rotated(angle, gesture.pivot, self.transform_ui.space))
                } else {
                    let basis = frame_basis(s, self.transform_ui.space);
                    let p = basis.inverse() * pivot_world;
                    let a = basis.inverse() * gesture.start - p;
                    let b = basis.inverse() * current - p;
                    let mut factors = if matches!(gesture.handle, Handle::Corner(_)) {
                        [
                            if a.x.abs() > 1e-6 { b.x / a.x } else { 1. },
                            if a.y.abs() > 1e-6 { b.y / a.y } else { 1. },
                        ]
                    } else {
                        let f = if a.hypot() > 1e-6 {
                            b.hypot() / a.hypot()
                        } else {
                            1.
                        };
                        [f, f]
                    };
                    if self.transform_ui.aspect || shift {
                        let f = if (factors[0] - 1.).abs() > (factors[1] - 1.).abs() {
                            factors[0]
                        } else {
                            factors[1]
                        };
                        factors = [f, f];
                    }
                    factors = factors.map(|f| {
                        if snapping {
                            transform::snap(f, 0.1).max(0.001)
                        } else {
                            f.max(0.001)
                        }
                    });
                    Some(s.scaled(factors, gesture.pivot, self.transform_ui.space))
                };
                if let Some(next) = next {
                    self.apply_transform(s, next, hint);
                }
                self.transform_ui.gesture = Some(gesture);
            }
        }
        if response.drag_stopped() {
            self.finish_transform();
            self.drag = None;
        }
        if response.clicked()
            && let Some(pointer) = response.interact_pointer_pos()
        {
            self.finish_transform();
            self.history.commit();
            let handle_hit = self
                .selected
                .and_then(|id| {
                    Snapshot::new(&self.document, frame, id, self.setup, self.frame as u32).ok()
                })
                .is_some_and(|s| {
                    self.transform_handles(&s, &to_screen)
                        .iter()
                        .any(|(_, p)| p.distance(pointer) < 11.)
                });
            if !handle_hit {
                self.selected = picking::hit_scene(
                    &self.document,
                    frame,
                    from_screen(pointer),
                    3. / scale as f64,
                    self.setup,
                )?;
                self.selected_point = None;
            }
        }
        if response.hovered() {
            ui.ctx()
                .set_cursor_icon(if self.transform_ui.gesture.is_some() {
                    egui::CursorIcon::Grabbing
                } else {
                    egui::CursorIcon::Crosshair
                });
        }
        Ok(true)
    }
    pub(super) fn draw_layer_selection(
        &self,
        painter: &egui::Painter,
        frame: &EvaluatedFrame,
        to_screen: impl Fn(Point) -> Pos2,
    ) {
        if !matches!(
            self.tool,
            Tool::Select | Tool::Move | Tool::Rotate | Tool::Scale
        ) || self.rig_tab
        {
            return;
        }
        let Some(id) = self.selected else {
            return;
        };
        if !self.document.effective_visible(id) {
            return;
        }
        let Ok(s) = Snapshot::new(&self.document, frame, id, self.setup, self.frame as u32) else {
            return;
        };
        let color = if s.edit_reason(&self.document).is_some() {
            MUTED
        } else {
            ACCENT
        };
        let screen = |p| to_screen(s.projection * p);
        let points = corners(s.bounds).map(|p| screen(s.world() * p));
        for i in 0..4 {
            painter.line_segment([points[i], points[(i + 1) % 4]], Stroke::new(1.3, color));
        }
        if is_transform(self.tool) && s.edit_reason(&self.document).is_none() {
            let center = screen(s.world() * s.pivot(self.transform_ui.pivot));
            for (handle, p) in self.transform_handles(&s, &to_screen) {
                match handle {
                    Handle::Pivot => {
                        painter.circle_filled(p, 6., design::BACKGROUND);
                        painter.circle_stroke(p, 6., Stroke::new(1.5, design::AMBER));
                        painter.line_segment(
                            [p - Vec2::new(10., 0.), p + Vec2::new(10., 0.)],
                            Stroke::new(1., design::AMBER),
                        );
                        painter.line_segment(
                            [p - Vec2::new(0., 10.), p + Vec2::new(0., 10.)],
                            Stroke::new(1., design::AMBER),
                        );
                    }
                    Handle::X | Handle::Y => {
                        let color = if handle == Handle::X {
                            design::ERROR
                        } else {
                            ACCENT
                        };
                        painter.arrow(center, p - center, Stroke::new(2., color));
                        painter.text(
                            p + Vec2::new(9., -8.),
                            egui::Align2::LEFT_CENTER,
                            if handle == Handle::X { "X" } else { "Y" },
                            FontId::monospace(10.),
                            color,
                        );
                    }
                    Handle::Corner(_) => {
                        let r = Rect::from_center_size(p, Vec2::splat(9.));
                        painter.rect_filled(r, 1., design::BACKGROUND);
                        painter.rect_stroke(
                            r,
                            1.,
                            Stroke::new(1.5, ACCENT),
                            egui::StrokeKind::Middle,
                        );
                    }
                    Handle::Turn => {
                        painter.circle_stroke(
                            center,
                            76.,
                            Stroke::new(1., ACCENT.gamma_multiply(0.6)),
                        );
                        painter.line_segment([center, p], Stroke::new(1., ACCENT));
                        painter.circle_filled(p, 6., design::BACKGROUND);
                        painter.circle_stroke(p, 6., Stroke::new(2., ACCENT));
                    }
                    Handle::Free => {}
                }
            }
        }
    }
}
