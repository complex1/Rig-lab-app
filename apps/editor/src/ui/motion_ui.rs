use super::*;
#[derive(Clone)]
pub(super) struct MotionUi {
    pub tab: usize,
    pub(super) selection: Option<(MotionKind, Id)>,
    source_a: Option<Id>,
    source_b: Option<Id>,
    group: Option<Id>,
    child: Option<Id>,
    operation: CombineOp,
    range: [u32; 2],
}
impl MotionUi {
    pub fn new(doc: &Document, tab: usize) -> Self {
        let mut state = Self {
            tab,
            selection: None,
            source_a: None,
            source_b: None,
            group: Some(doc.root.id),
            child: None,
            operation: CombineOp::Union,
            range: [doc.animation.shot.start, doc.animation.shot.end],
        };
        state.selection = entries(doc, tab).first().map(|e| (e.0, e.1));
        state
    }
}
fn entries(doc: &Document, tab: usize) -> Vec<(MotionKind, Id, String)> {
    let mut out = Vec::new();
    let m = &doc.motion;
    let name = |id| {
        doc.root
            .find(id)
            .map_or("Missing", |n| n.name.as_str())
            .to_owned()
    };
    macro_rules! rows {
        ($field:ident,$kind:ident,$owner:ident,$label:literal) => {
            for c in m.$field.values() {
                out.push((
                    MotionKind::$kind,
                    c.id,
                    format!("{} · {}", $label, name(c.$owner)),
                ));
            }
        };
    }
    match tab {
        0 => {
            rows!(curvers, Curver, node, "Curve");
            rows!(quads, Quad, node, "Quad");
        }
        1 => {
            rows!(rigs, Rig, group, "Rig");
            rows!(combinations, Combination, output, "Shape");
        }
        2 => {
            rows!(followers, Path, node, "Path");
            for c in m.dynamics.values() {
                out.push((
                    MotionKind::Dynamics,
                    c.id,
                    format!("Spring · {}", doc.skeleton.bones[&c.bone].name),
                ));
            }
            rows!(bodies, Body, node, "Physics");
            rows!(boils, Boil, node, "Boil");
        }
        _ => {
            rows!(emitters, Particles, group, "Emitter");
        }
    }
    out
}
fn pick(ui: &mut egui::Ui, label: &str, selected: &mut Option<Id>, choices: &[(Id, String)]) {
    design::property(ui, label, |ui| {
        egui::ComboBox::from_id_salt(label)
            .width(ui.available_width())
            .selected_text(
                choices
                    .iter()
                    .find(|c| Some(c.0) == *selected)
                    .map_or("Choose", |c| c.1.as_str()),
            )
            .show_ui(ui, |ui| {
                for (id, name) in choices {
                    ui.selectable_value(selected, Some(*id), name);
                }
            })
            .response
    });
}
fn number(
    ui: &mut egui::Ui,
    label: &str,
    unit: &str,
    value: &mut f64,
    range: std::ops::RangeInclusive<f64>,
    changed: &mut bool,
) {
    *changed |= design::number(ui, label, value, unit, range, 0.5).changed();
}
fn pair(ui: &mut egui::Ui, label: &str, unit: &str, value: &mut [f64; 2], changed: &mut bool) {
    *changed |= design::xy(ui, label, value, unit, 0.5)
        .iter()
        .any(egui::Response::changed);
}
fn angle(
    ui: &mut egui::Ui,
    label: &str,
    value: &mut f64,
    range: std::ops::RangeInclusive<f64>,
    changed: &mut bool,
) {
    let mut degrees = value.to_degrees();
    if design::number(
        ui,
        label,
        &mut degrees,
        "°",
        range.start().to_degrees()..=range.end().to_degrees(),
        0.5,
    )
    .changed()
    {
        *value = degrees.to_radians();
        *changed = true;
    }
}
impl Lab {
    fn motion_key(&mut self, target: Channel, value: AnimValue, explicit: bool) -> bool {
        if explicit {
            self.history.commit();
        } else if !self.history.in_transaction() {
            self.begin("Motion keys");
        }
        let result = self.control_key(target, value, explicit);
        if explicit {
            self.history.commit();
        }
        result
    }
    fn new_motion(&mut self, request: NewMotion) {
        self.history.commit();
        let old = self.document.motion.clone();
        if self.edit("Create motion control", MotionEdit::New(request).into()) {
            self.motion_ui.selection = entries(&self.document, self.motion_ui.tab)
                .into_iter()
                .find(|(k, id, _)| match k {
                    MotionKind::Curver => !old.curvers.contains_key(id),
                    MotionKind::Quad => !old.quads.contains_key(id),
                    MotionKind::Rig => !old.rigs.contains_key(id),
                    MotionKind::Combination => !old.combinations.contains_key(id),
                    MotionKind::Path => !old.followers.contains_key(id),
                    MotionKind::Dynamics => !old.dynamics.contains_key(id),
                    MotionKind::Body => !old.bodies.contains_key(id),
                    MotionKind::Particles => !old.emitters.contains_key(id),
                    MotionKind::Boil => !old.boils.contains_key(id),
                })
                .map(|(k, id, _)| (k, id))
                .or(self.motion_ui.selection);
        }
    }
    fn motion_setting(&mut self, motion: Motion) {
        if !self.history.in_transaction() {
            self.begin("Motion settings");
        }
        self.edit("Motion settings", MotionEdit::Set(Box::new(motion)).into());
    }
    pub(super) fn procedural_motion(&mut self, ui: &mut egui::Ui) {
        let ctx = ui.ctx().clone();

        let previous = self.motion_ui.tab;
        ui.horizontal_wrapped(|ui| {
            for (i, label) in ["Deform", "Rigs / shapes", "Motion", "Particles"]
                .into_iter()
                .enumerate()
            {
                ui.selectable_value(&mut self.motion_ui.tab, i, label);
            }
        });
        if previous != self.motion_ui.tab {
            self.history.commit();
            self.motion_ui.selection = entries(&self.document, self.motion_ui.tab)
                .first()
                .map(|e| (e.0, e.1));
        }
        ui.separator();
        ui.scope(|ui| {
            let count = entries(&self.document, self.motion_ui.tab).len();
            if count == 0 {
                self.motion_creation(ui);
            } else {
                design::advanced(
                    ui,
                    ("add-motion", self.motion_ui.tab),
                    "Add control",
                    format!("{count} controls · select one to edit"),
                    |ui| self.motion_creation(ui),
                );
            }
            ui.separator();
            let list = entries(&self.document, self.motion_ui.tab);
            for (kind, id, name) in &list {
                if ui
                    .selectable_label(self.motion_ui.selection == Some((*kind, *id)), name)
                    .clicked()
                {
                    self.history.commit();
                    self.motion_ui.selection = Some((*kind, *id));
                }
            }
            if let Some((kind, id)) = self
                .motion_ui
                .selection
                .filter(|s| list.iter().any(|e| (e.0, e.1) == *s))
            {
                ui.separator();
                ui.push_id(("motion-properties", id), |ui| {
                    self.motion_properties(ui, kind, id)
                });
            }
        });
        if !ctx.input(|i| i.pointer.any_down())
            && !ctx.egui_wants_keyboard_input()
            && matches!(
                self.history.transaction_label(),
                Some("Motion settings" | "Motion keys")
            )
        {
            self.history.commit();
        }
    }
    fn motion_creation(&mut self, ui: &mut egui::Ui) {
        let mut groups = Vec::new();
        let mut paths = Vec::new();
        self.document.root.visit(0, &mut |n, _| {
            if matches!(n.content, Content::Group { .. }) {
                groups.push((n.id, n.name.clone()));
            }
            if matches!(n.content, Content::Path { .. }) {
                paths.push((n.id, n.name.clone()));
            }
        });
        ui.label(
            self.selected
                .and_then(|id| self.document.root.find(id))
                .map_or("Select a layer in Layers".into(), |n| {
                    format!("Layer: {}", n.name)
                }),
        );
        match self.motion_ui.tab {
            0 => {
                ui.label("Setup edits defaults. Animate keys the four curve knots or quad corners; drag the handles on canvas.");
                ui.horizontal_wrapped(|ui| {
                    if ui.button("Add curve deformer").clicked()
                        && let Some(node) = self.selected
                    {
                        self.new_motion(NewMotion::Curver { node });
                    }
                    if ui.button("Add perspective quad").clicked()
                        && let Some(node) = self.selected
                    {
                        self.new_motion(NewMotion::Quad { node });
                    }
                });
            }
            1 => {
                ui.strong("Pose and binding variants");
                pick(ui, "Rig group", &mut self.motion_ui.group, &groups);
                let children = self
                    .motion_ui
                    .group
                    .and_then(|id| self.document.root.find(id))
                    .and_then(|n| n.children().ok())
                    .unwrap_or(&[])
                    .iter()
                    .map(|n| (n.id, n.name.clone()))
                    .collect::<Vec<_>>();
                pick(ui, "Branch", &mut self.motion_ui.child, &children);
                ui.label("Stores poses and bindings against shared bones. Use Rig → Characters for independent skeleton sets. Shot bone keys apply afterward.");
                ui.horizontal_wrapped(|ui| {
                    if ui.button("New pose/binding variants").clicked()
                        && let (Some(group), Some(child)) =
                            (self.motion_ui.group, self.motion_ui.child)
                    {
                        self.new_motion(NewMotion::Rig {
                            group,
                            child,
                            pose: Some(self.bone_pose.clone()),
                        });
                    }
                    if ui.button("Capture / update branch").clicked()
                        && let (Some((MotionKind::Rig, rig)), Some(child)) =
                            (self.motion_ui.selection, self.motion_ui.child)
                    {
                        self.new_motion(NewMotion::Variant {
                            rig,
                            child,
                            pose: Some(self.bone_pose.clone()),
                        });
                    }
                });
                ui.separator();
                ui.strong("Boolean vector shapes");
                pick(ui, "Shape A", &mut self.motion_ui.source_a, &paths);
                pick(ui, "Shape B", &mut self.motion_ui.source_b, &paths);
                egui::ComboBox::from_id_salt("combine-op")
                    .selected_text(format!("{:?}", self.motion_ui.operation))
                    .show_ui(ui, |ui| {
                        for op in [
                            CombineOp::Union,
                            CombineOp::Intersection,
                            CombineOp::Difference,
                            CombineOp::Xor,
                        ] {
                            ui.selectable_value(
                                &mut self.motion_ui.operation,
                                op,
                                format!("{op:?}"),
                            );
                        }
                    });
                ui.label("Closed sibling shapes. Difference subtracts B from A. Sources remain editable.");
                if ui.button("Create combined result").clicked()
                    && let (Some(a), Some(b)) = (self.motion_ui.source_a, self.motion_ui.source_b)
                {
                    self.new_motion(NewMotion::Combination {
                        sources: vec![a, b],
                        operation: self.motion_ui.operation,
                    });
                }
            }
            2 => {
                pick(ui, "Path guide", &mut self.motion_ui.source_a, &paths);
                ui.horizontal_wrapped(|ui| {
                    if ui.button("Follow path").clicked()
                        && let (Some(node), Some(path)) = (self.selected, self.motion_ui.source_a)
                    {
                        self.new_motion(NewMotion::Path { node, path });
                    }
                    if ui.button("Point-mass physics").clicked()
                        && let Some(node) = self.selected
                    {
                        self.new_motion(NewMotion::Body { node });
                    }
                    if ui.button("Line boil").clicked()
                        && let Some(node) = self.selected
                    {
                        self.new_motion(NewMotion::Boil { node });
                    }
                });
                let bones = self
                    .document
                    .skeleton
                    .bones
                    .values()
                    .map(|b| (b.id, b.name.clone()))
                    .collect::<Vec<_>>();
                pick(ui, "Spring bone", &mut self.selected_bone, &bones);
                if ui.button("Add angular dynamics").clicked()
                    && let Some(bone) = self.selected_bone
                {
                    self.new_motion(NewMotion::Dynamics { bone });
                }
            }
            _ => {
                pick(ui, "Emitter parent", &mut self.motion_ui.group, &groups);
                if ui.button("Create seeded emitter").clicked()
                    && let Some(parent) = self.motion_ui.group
                {
                    self.new_motion(NewMotion::Particles { parent });
                }
                ui.label("Circle particles in the emitter group's local space. Move or key that group with the layer tools.");
            }
        }
    }
    fn motion_properties(&mut self, ui: &mut egui::Ui, kind: MotionKind, id: Id) {
        let mut motion = self.document.motion.clone();
        let mut changed = false;
        let sampled = self
            .document
            .sample_channel_values(FrameTime::frame(self.frame as u32))
            .unwrap_or_default();
        match kind {
            MotionKind::Curver => {
                let c = motion.curvers.get_mut(&id).unwrap();
                changed |= ui.checkbox(&mut c.enabled, "Enabled").changed();
                changed |= ui
                    .checkbox(
                        &mut c.stretch,
                        "Fit curve length (disable to preserve distance)",
                    )
                    .changed();
                number(
                    ui,
                    "Normal width",
                    "×",
                    &mut c.width,
                    0.01..=10.,
                    &mut changed,
                );
                design::advanced(
                    ui,
                    ("coordinates", id),
                    "Advanced · coordinates",
                    "Four canvas handles · numeric values in shape-local pixels",
                    |ui| {
                        for i in 0..4 {
                            let target = Channel::CurverPoint { id, index: i };
                            let mut p = match sampled.get(&target) {
                                Some(AnimValue::Vector(p)) if !self.setup => *p,
                                _ => c.curve[i as usize],
                            };
                            let mut moved = false;
                            ui.push_id(i, |ui| {
                                pair(ui, &format!("Knot {}", i + 1), " px", &mut p, &mut moved);
                                if !self.setup && ui.small_button("Key knot").clicked() {
                                    self.motion_key(target.clone(), AnimValue::Vector(p), true);
                                }
                            });
                            if moved {
                                if self.setup {
                                    c.curve[i as usize] = p;
                                    changed = true;
                                } else {
                                    self.motion_key(target, AnimValue::Vector(p), false);
                                }
                            }
                        }
                    },
                );
            }
            MotionKind::Quad => {
                let q = motion.quads.get_mut(&id).unwrap();
                changed |= ui.checkbox(&mut q.enabled, "Enabled").changed();
                ui.label("Convex corner order: top left, top right, bottom right, bottom left.");
                design::advanced(
                    ui,
                    ("coordinates", id),
                    "Advanced · coordinates",
                    "Four canvas handles · numeric values in shape-local pixels",
                    |ui| {
                        for i in 0..4 {
                            let target = Channel::QuadCorner { id, index: i };
                            let mut p = match sampled.get(&target) {
                                Some(AnimValue::Vector(p)) if !self.setup => *p,
                                _ => q.corners[i as usize],
                            };
                            let mut moved = false;
                            ui.push_id(i, |ui| {
                                pair(ui, &format!("Corner {}", i + 1), " px", &mut p, &mut moved);
                                if !self.setup && ui.small_button("Key corner").clicked() {
                                    self.motion_key(target.clone(), AnimValue::Vector(p), true);
                                }
                            });
                            if moved {
                                if self.setup {
                                    q.corners[i as usize] = p;
                                    changed = true;
                                } else {
                                    self.motion_key(target, AnimValue::Vector(p), false);
                                }
                            }
                        }
                    },
                );
            }
            MotionKind::Rig => {
                let r = motion.rigs.get_mut(&id).unwrap();
                changed |= ui.checkbox(&mut r.enabled, "Enabled").changed();
                let choices = r
                    .variants
                    .iter()
                    .map(|v| {
                        (
                            v.child,
                            self.document.root.find(v.child).unwrap().name.clone(),
                        )
                    })
                    .collect::<Vec<_>>();
                let mut selected = match sampled.get(&Channel::RigVariant(id)) {
                    Some(AnimValue::Choice(c)) if !self.setup => *c,
                    _ => r.selected,
                };
                let previous = selected;
                pick(ui, "Active branch", &mut selected, &choices);
                if selected != previous {
                    if self.setup {
                        r.selected = selected;
                        changed = true;
                    } else {
                        self.motion_key(Channel::RigVariant(id), AnimValue::Choice(selected), true);
                    }
                }
                if !self.setup && design::key_button(ui, !self.setup, "Key active branch").clicked()
                {
                    self.motion_key(Channel::RigVariant(id), AnimValue::Choice(selected), true);
                }
                if ui.button("Remove captured branch").clicked()
                    && let Some(child) = selected
                {
                    r.variants.retain(|v| v.child != child);
                    r.selected = r.variants.first().map(|v| v.child);
                    changed = true;
                }
            }
            MotionKind::Combination => {
                let c = motion.combinations.get_mut(&id).unwrap();
                changed |= ui.checkbox(&mut c.enabled, "Enabled").changed();
                changed |= ui
                    .checkbox(&mut c.hide_sources, "Hide source layers in Animate")
                    .changed();
                let old = c.operation;
                egui::ComboBox::from_id_salt("result-op")
                    .selected_text(format!("{:?}", c.operation))
                    .show_ui(ui, |ui| {
                        for op in [
                            CombineOp::Union,
                            CombineOp::Intersection,
                            CombineOp::Difference,
                            CombineOp::Xor,
                        ] {
                            ui.selectable_value(&mut c.operation, op, format!("{op:?}"));
                        }
                    });
                changed |= old != c.operation;
                if ui
                    .button("Convert current result to editable path")
                    .clicked()
                {
                    self.history.commit();
                    self.edit(
                        "Convert combined shape",
                        MotionEdit::Bake {
                            kind,
                            id,
                            start: self.frame as u32,
                            end: self.frame as u32 + 1,
                        }
                        .into(),
                    );
                    return;
                }
            }
            MotionKind::Path => {
                let f = motion.followers.get_mut(&id).unwrap();
                changed |= ui.checkbox(&mut f.enabled, "Enabled").changed();
                changed |= ui.checkbox(&mut f.align, "Align to tangent").changed();
                changed |= ui.checkbox(&mut f.looping, "Wrap progress at 1").changed();
                design::advanced(
                    ui,
                    ("path-alignment", id),
                    "Advanced · alignment",
                    format!(
                        "Offset {:.1}, {:.1} px · {:.1}°",
                        f.offset[0],
                        f.offset[1],
                        f.angle.to_degrees()
                    ),
                    |ui| {
                        pair(ui, "Offset", " px", &mut f.offset, &mut changed);
                        angle(ui, "Angle", &mut f.angle, -1000.0..=1000., &mut changed);
                    },
                );
                let mut progress = match sampled.get(&Channel::PathProgress(id)) {
                    Some(AnimValue::Scalar(p)) if !self.setup => *p,
                    _ => f.progress,
                };
                if design::slider(ui, "Progress", &mut progress, 0. ..=1., " (0–1)").changed() {
                    if self.setup {
                        f.progress = progress;
                        changed = true;
                    } else {
                        self.motion_key(
                            Channel::PathProgress(id),
                            AnimValue::Scalar(progress),
                            false,
                        );
                    }
                }
                if !self.setup && design::key_button(ui, !self.setup, "Key progress").clicked() {
                    self.motion_key(Channel::PathProgress(id), AnimValue::Scalar(progress), true);
                }
                ui.label("Target and guide must be siblings. Offset and velocity use parent coordinates.");
            }
            MotionKind::Dynamics => {
                let d = motion.dynamics.get_mut(&id).unwrap();
                changed |= ui.checkbox(&mut d.enabled, "Enabled").changed();
                number(
                    ui,
                    "Stiffness",
                    " /s²",
                    &mut d.stiffness,
                    0.0..=400.,
                    &mut changed,
                );
                number(
                    ui,
                    "Damping",
                    " /s",
                    &mut d.damping,
                    0.0..=80.,
                    &mut changed,
                );
                design::advanced(
                    ui,
                    ("spring-forces", id),
                    "Advanced · spring forces",
                    format!(
                        "Inertia {:.2}× · gravity {:.2} rad/s²",
                        d.inertia, d.gravity
                    ),
                    |ui| {
                        number(
                            ui,
                            "Parent inertia",
                            "×",
                            &mut d.inertia,
                            0.0..=2.,
                            &mut changed,
                        );
                        number(
                            ui,
                            "Angular gravity",
                            " rad/s²",
                            &mut d.gravity,
                            -20.0..=20.,
                            &mut changed,
                        );
                    },
                );
                ui.label(
                    "Replayed angular spring. IK chains and their ancestors cannot own dynamics.",
                );
            }
            MotionKind::Body => {
                let b = motion.bodies.get_mut(&id).unwrap();
                changed |= ui.checkbox(&mut b.enabled, "Enabled").changed();
                pair(
                    ui,
                    "Initial velocity",
                    " px/s",
                    &mut b.velocity,
                    &mut changed,
                );
                pair(ui, "Gravity", " px/s²", &mut b.gravity, &mut changed);
                design::advanced(
                    ui,
                    ("body-forces", id),
                    "Advanced · forces & collision",
                    if b.floor.is_some() {
                        "Floor collision on"
                    } else {
                        "Floor collision off"
                    },
                    |ui| {
                        pair(ui, "Wind force", " px/s²", &mut b.wind, &mut changed);
                        number(ui, "Drag", " /s", &mut b.drag, 0.0..=20., &mut changed);
                        number(
                            ui,
                            "Bounce",
                            " (0–1)",
                            &mut b.bounce,
                            0.0..=1.,
                            &mut changed,
                        );
                        number(
                            ui,
                            "Floor radius",
                            " px",
                            &mut b.radius,
                            0.0..=500.,
                            &mut changed,
                        );
                        let mut floor = b.floor.is_some();
                        if ui.checkbox(&mut floor, "Floor collision").changed() {
                            b.floor = if floor {
                                Some(self.document.height as f64 - 20.)
                            } else {
                                None
                            };
                            changed = true;
                        }
                        if let Some(f) = &mut b.floor {
                            number(ui, "Floor Y", " px", f, -1e6..=1e6, &mut changed);
                        }
                    },
                );
                ui.label("Layer origin is the mass center, in parent space. Center artwork around its origin. Floor only; no body-to-body collisions.");
            }
            MotionKind::Boil => {
                let b = motion.boils.get_mut(&id).unwrap();
                changed |= ui.checkbox(&mut b.enabled, "Enabled").changed();
                number(
                    ui,
                    "Amplitude",
                    " px",
                    &mut b.amplitude,
                    0.0..=50.,
                    &mut changed,
                );
                changed |= design::number(ui, "Hold", &mut b.hold, " f", 1..=120, 1.).changed();
                design::advanced(
                    ui,
                    ("seed", id),
                    "Advanced · randomness",
                    format!("Seed {} · repeatable on every seek", b.seed),
                    |ui| {
                        changed |=
                            design::number(ui, "Seed", &mut b.seed, "", 0..=u64::MAX, 1.).changed();
                    },
                );
                let mut amount = match sampled.get(&Channel::BoilAmount(id)) {
                    Some(AnimValue::Scalar(p)) => *p,
                    _ => 1.,
                };
                if ui
                    .add_enabled_ui(!self.setup, |ui| {
                        design::slider(ui, "Amount", &mut amount, 0. ..=1., " (0–1)")
                    })
                    .inner
                    .changed()
                {
                    self.motion_key(Channel::BoilAmount(id), AnimValue::Scalar(amount), false);
                }
                if !self.setup && design::key_button(ui, !self.setup, "Key amount").clicked() {
                    self.motion_key(Channel::BoilAmount(id), AnimValue::Scalar(amount), true);
                }
            }
            MotionKind::Particles => {
                let e = motion.emitters.get_mut(&id).unwrap();
                changed |= ui.checkbox(&mut e.enabled, "Enabled").changed();
                pair(ui, "Origin", " px", &mut e.origin, &mut changed);
                pair(ui, "Velocity", " px/s", &mut e.velocity, &mut changed);
                changed |= design::number(ui, "Birth start", &mut e.start, " f", 0..=MAX_FRAME, 1.)
                    .changed();
                changed |=
                    design::number(ui, "Birth end (excl.)", &mut e.end, " f", 1..=MAX_FRAME, 1.)
                        .changed();
                changed |=
                    design::number(ui, "Birth rate", &mut e.rate, " /s", 1..=120, 1.).changed();
                number(ui, "Lifetime", " s", &mut e.life, 0.05..=10., &mut changed);
                design::advanced(
                    ui,
                    ("emitter-forces", id),
                    "Advanced · forces & variation",
                    "Spread, gravity and wind use the emitter group's coordinates",
                    |ui| {
                        pair(ui, "Spread", " px", &mut e.spread, &mut changed);
                        pair(ui, "Gravity", " px/s²", &mut e.gravity, &mut changed);
                        pair(ui, "Wind", " px/s²", &mut e.wind, &mut changed);
                        angle(
                            ui,
                            "Cone",
                            &mut e.cone,
                            0.0..=std::f64::consts::TAU,
                            &mut changed,
                        );
                        number(ui, "Drag", " /s", &mut e.drag, 0.0..=20., &mut changed);
                    },
                );
                number(ui, "Radius", " px", &mut e.radius, 0.1..=200., &mut changed);
                design::advanced(
                    ui,
                    ("seed", id),
                    "Advanced · randomness",
                    format!("Seed {} · repeatable on every seek", e.seed),
                    |ui| {
                        changed |=
                            design::number(ui, "Seed", &mut e.seed, "", 0..=u64::MAX, 1.).changed();
                    },
                );
                changed |= ui
                    .color_edit_button_rgba_unmultiplied(&mut e.color)
                    .changed();
                ui.label(
                    "At most 512 live particles per emitter; fixed seed reproduces every seek.",
                );
            }
        }
        if changed {
            self.motion_setting(motion);
        }
        ui.separator();
        if matches!(
            kind,
            MotionKind::Dynamics
                | MotionKind::Body
                | MotionKind::Path
                | MotionKind::Particles
                | MotionKind::Boil
        ) {
            design::frame_range(ui, "Bake range", &mut self.motion_ui.range);
            ui.label("Bake samples integer frames, writes editable keys, and disables the driver. Undo restores it. Maximum 600 frames.");
            if ui.button("Bake motion to editable keys").clicked() {
                self.history.commit();
                self.edit(
                    "Bake procedural motion",
                    MotionEdit::Bake {
                        kind,
                        id,
                        start: self.motion_ui.range[0],
                        end: self.motion_ui.range[1],
                    }
                    .into(),
                );
            }
        }
        if ui
            .button(if kind == MotionKind::Combination {
                "Delete generated result"
            } else {
                "Delete control"
            })
            .clicked()
        {
            self.history.commit();
            self.edit(
                "Delete motion control",
                MotionEdit::Delete { kind, id }.into(),
            );
        }
    }
    pub(super) fn motion_hit(
        &self,
        frame: &EvaluatedFrame,
        to_screen: impl Fn(Point) -> Pos2,
        p: Pos2,
    ) -> Option<Drag> {
        if !self.show_motion {
            return None;
        }
        let (kind, id) = self.motion_ui.selection?;
        let mut handles = Vec::new();
        match kind {
            MotionKind::Curver => {
                let c = self.document.motion.curvers.get(&id)?;
                let w = frame.root.world_transform(c.node).ok()?;
                for i in 0..4 {
                    let v = if self.setup {
                        c.curve[i]
                    } else {
                        match frame
                            .values
                            .get(&Channel::CurverPoint { id, index: i as u8 })
                        {
                            Some(AnimValue::Vector(p)) => *p,
                            _ => c.curve[i],
                        }
                    };
                    handles.push((w * point(v), Drag::CurveKnot(id, i as u8)));
                }
            }
            MotionKind::Quad => {
                let c = self.document.motion.quads.get(&id)?;
                let w = frame.root.world_transform(c.node).ok()?;
                for i in 0..4 {
                    let v = if self.setup {
                        c.corners[i]
                    } else {
                        match frame
                            .values
                            .get(&Channel::QuadCorner { id, index: i as u8 })
                        {
                            Some(AnimValue::Vector(p)) => *p,
                            _ => c.corners[i],
                        }
                    };
                    handles.push((w * point(v), Drag::QuadCorner(id, i as u8)));
                }
            }
            MotionKind::Particles => {
                let c = self.document.motion.emitters.get(&id)?;
                handles.push((
                    frame.root.world_transform(c.group).ok()? * point(c.origin),
                    Drag::EmitterCenter(id),
                ));
            }
            _ => {}
        }
        handles
            .into_iter()
            .find(|(a, _)| to_screen(*a).distance(p) < 10.)
            .map(|(_, d)| d)
    }
    pub(super) fn drag_motion(&mut self, frame: &EvaluatedFrame, drag: Drag, p: Point) -> bool {
        let mut m = self.document.motion.clone();
        match drag {
            Drag::CurveKnot(id, index) => {
                let Some(c) = m.curvers.get_mut(&id) else {
                    return true;
                };
                let w = frame.root.world_transform(c.node).unwrap();
                let p = w.inverse() * p;
                if self.setup {
                    c.curve[index as usize] = [p.x, p.y];
                    self.edit("Curve deformer", MotionEdit::Set(Box::new(m)).into());
                } else {
                    self.motion_key(
                        Channel::CurverPoint { id, index },
                        AnimValue::Vector([p.x, p.y]),
                        false,
                    );
                }
            }
            Drag::QuadCorner(id, index) => {
                let Some(c) = m.quads.get_mut(&id) else {
                    return true;
                };
                let p = frame.root.world_transform(c.node).unwrap().inverse() * p;
                if self.setup {
                    c.corners[index as usize] = [p.x, p.y];
                    self.edit("Perspective quad", MotionEdit::Set(Box::new(m)).into());
                } else {
                    self.motion_key(
                        Channel::QuadCorner { id, index },
                        AnimValue::Vector([p.x, p.y]),
                        false,
                    );
                }
            }
            Drag::EmitterCenter(id) => {
                let Some(c) = m.emitters.get_mut(&id) else {
                    return true;
                };
                let p = frame.root.world_transform(c.group).unwrap().inverse() * p;
                c.origin = [p.x, p.y];
                self.edit("Emitter origin", MotionEdit::Set(Box::new(m)).into());
            }
            _ => return false,
        }
        true
    }
    pub(super) fn draw_motion(
        &self,
        painter: &egui::Painter,
        frame: &EvaluatedFrame,
        to_screen: impl Fn(Point) -> Pos2,
    ) {
        if !self.show_motion {
            return;
        }
        let Some((kind, id)) = self.motion_ui.selection else {
            return;
        };
        let mut points = Vec::new();
        let mut curve = false;
        match kind {
            MotionKind::Curver => {
                if let Some(c) = self.document.motion.curvers.get(&id) {
                    let w = frame.root.world_transform(c.node).unwrap();
                    for i in 0..4 {
                        let p = if self.setup {
                            c.curve[i]
                        } else {
                            match frame
                                .values
                                .get(&Channel::CurverPoint { id, index: i as u8 })
                            {
                                Some(AnimValue::Vector(p)) => *p,
                                _ => c.curve[i],
                            }
                        };
                        points.push(w * point(p));
                    }
                    curve = true;
                }
            }
            MotionKind::Quad => {
                if let Some(q) = self.document.motion.quads.get(&id) {
                    let w = frame.root.world_transform(q.node).unwrap();
                    for i in 0..4 {
                        let p = if self.setup {
                            q.corners[i]
                        } else {
                            match frame
                                .values
                                .get(&Channel::QuadCorner { id, index: i as u8 })
                            {
                                Some(AnimValue::Vector(p)) => *p,
                                _ => q.corners[i],
                            }
                        };
                        points.push(w * point(p));
                    }
                }
            }
            MotionKind::Particles => {
                if let Some(e) = self.document.motion.emitters.get(&id) {
                    points.push(frame.root.world_transform(e.group).unwrap() * point(e.origin));
                }
            }
            _ => {}
        }
        if points.len() == 4 {
            let mut line: Vec<_> = points.iter().map(|p| to_screen(*p)).collect();
            if !curve {
                line.push(line[0]);
            }
            painter.add(egui::Shape::line(line, Stroke::new(1., ACCENT)));
            if curve {
                let c = points.iter().map(|p| [p.x, p.y]).collect::<Vec<_>>();
                let c: [_; 4] = c.try_into().unwrap();
                let line = (0..=48)
                    .filter_map(|i| {
                        curve_sample(&c, i as f64 / 48.)
                            .ok()
                            .map(|(p, _, _)| to_screen(p))
                    })
                    .collect();
                painter.add(egui::Shape::line(line, Stroke::new(2., ACCENT)));
            }
        }
        for p in points {
            painter.circle_filled(to_screen(p), 5., ACCENT);
            painter.circle_stroke(to_screen(p), 6., Stroke::new(1., Color32::BLACK));
        }
    }
}
