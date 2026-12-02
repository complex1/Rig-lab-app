use super::*;

pub(super) const PLACED_CLIPS_TAB: usize = 5;

impl Lab {
    fn apply_controls(&mut self, label: &str, controls: CharacterControls) {
        self.history.commit();
        self.edit(label, Edit::SetControls(Box::new(controls)));
    }
    fn new_control(&mut self, request: NewControl) -> bool {
        self.history.commit();
        self.edit("Create character control", Edit::NewControl(request))
    }
    fn delete_control(&mut self, kind: ControlKind, id: Id) {
        self.history.commit();
        self.edit("Delete character control", Edit::DeleteControl { kind, id });
    }
    pub(super) fn control_key(
        &mut self,
        target: Channel,
        value: AnimValue,
        explicit: bool,
    ) -> bool {
        if self.setup {
            self.message = "Switch to Animate to key control motion.".into();
            return false;
        }
        if !explicit
            && !self.auto_key
            && !self
                .document
                .animation
                .track(&target)
                .is_some_and(|t| t.keys.iter().any(|k| k.frame == self.frame as u32))
        {
            self.message = "Insert a control key here or enable Auto-key.".into();
            return false;
        }
        self.edit(
            "Animate control",
            Edit::SetAnimationKey {
                target,
                frame: self.frame as u32,
                value,
                interpolation: Interpolation::Smooth,
            },
        )
    }
    pub(super) fn character_controls(&mut self, ui: &mut egui::Ui) {
        if self.action_draft_controls(ui) {
            return;
        }

        let labels = [
            "Actions",
            "Correctives",
            "Mesh / pins",
            "IK targets",
            "Switches",
            "Placed clips",
        ];
        let previous = self.controls_tab;
        egui::ComboBox::from_id_salt("character-control-view")
            .selected_text(labels.get(previous).copied().unwrap_or(labels[0]))
            .width(ui.available_width())
            .show_ui(ui, |ui| {
                for index in [0, PLACED_CLIPS_TAB, 1, 2, 3, 4] {
                    ui.selectable_value(&mut self.controls_tab, index, labels[index]);
                }
            });
        if previous != self.controls_tab {
            self.history.commit();
        }

        match self.controls_tab {
            0 => self.action_controls(ui),
            PLACED_CLIPS_TAB => self.placed_clip_controls(ui),
            tab => {
                design::summary(
                    ui,
                    if self.setup {
                        "Setup · edit defaults"
                    } else {
                        "Animate · edit keys"
                    },
                );
                let owner = (
                    self.selected_corrective,
                    self.selected_mesh,
                    self.selected_pin,
                    self.selected_ik,
                );
                ui.push_id((tab, owner), |ui| match tab {
                    1 => self.corrective_controls(ui),
                    2 => self.mesh_controls(ui),
                    3 => self.ik_controls(ui),
                    _ => self.switch_controls(ui),
                });
            }
        }
    }

    fn action_controls(&mut self, ui: &mut egui::Ui) {
        ui.horizontal_wrapped(|ui| {
            self.new_scoped_action(ui);
            if !self.action_open() {
                ui.menu_button("Capture…", |ui| self.capture_action_controls(ui));
            }
        });
        if self.action_open() {
            return;
        }
        ui.separator();

        let mut open_action = None;
        egui::ScrollArea::vertical()
            .id_salt("reusable-action-list")
            .max_height(110.)
            .auto_shrink([false, true])
            .show(ui, |ui| {
                for action in self.document.controls.actions.values() {
                    let label = format!("{} · {} f", action.name, action.duration);
                    let response = ui
                        .add_sized(
                            [ui.available_width(), 26.],
                            egui::Button::selectable(
                                self.selected_action == Some(action.id),
                                &label,
                            )
                            .truncate(),
                        )
                        .on_hover_text(format!("{label}\nDouble-click to edit keys"));
                    if response.clicked() {
                        self.selected_action = Some(action.id);
                    }
                    if response.double_clicked() {
                        open_action = Some(action.id);
                    }
                }
            });

        let selected = self
            .selected_action
            .and_then(|id| self.document.controls.actions.get(&id));
        let Some(action) = selected.or_else(|| self.document.controls.actions.values().next())
        else {
            design::summary(ui, "Create an action to animate reusable motion.");
            return;
        };
        let (id, duration) = (action.id, action.duration);
        let name = action.name.clone();
        let owner = action
            .owner
            .and_then(|owner| self.document.characters.set(owner))
            .map(|(rig, set)| format!("{} / {}", rig.name, set.name));
        self.selected_action = Some(id);
        if let Some(owner) = owner {
            design::summary(ui, owner);
        }

        let frame = self.frame as u32;
        ui.horizontal_wrapped(|ui| {
            if design::button(ui, design::Icon::Key, "Edit keys", true).clicked() {
                open_action = Some(id);
            }
            if ui
                .add_enabled(
                    frame.saturating_add(duration) <= MAX_FRAME,
                    egui::Button::new(format!("Place at {frame}")),
                )
                .on_hover_text("Add a clip at the playhead")
                .on_disabled_hover_text("This clip would exceed the frame limit")
                .clicked()
                && self.new_control(NewControl::Clip {
                    action: id,
                    start: frame,
                })
                && let Some(clip) = self.document.controls.clips.keys().next_back().copied()
            {
                self.select_action_clip(id, clip);
                self.invoke_command(super::commands::Command::ActionClips, ui.ctx());
            }
            ui.menu_button("More", |ui| {
                let pending = &mut self.art.character.action_rename;
                if pending.as_ref().is_none_or(|(action, _)| *action != id) {
                    *pending = Some((id, name.clone()));
                }
                let (_, draft) = pending.as_mut().unwrap();
                let edit = ui.add(egui::TextEdit::singleline(draft).hint_text("Action name"));
                let renamed = draft.trim();
                let valid = !renamed.is_empty() && renamed != name;
                if (ui
                    .add_enabled(valid, egui::Button::new("Rename action"))
                    .clicked()
                    || (edit.lost_focus() && ui.input(|input| input.key_pressed(egui::Key::Enter))))
                    && valid
                {
                    let mut controls = self.document.controls.clone();
                    controls.actions.get_mut(&id).unwrap().name = renamed.to_string();
                    self.art.character.action_rename = None;
                    self.apply_controls("Rename action", controls);
                    ui.close();
                }
                if ui
                    .button("Delete action")
                    .on_hover_text(
                        "Delete the action and all of its placed clips. Undo restores them.",
                    )
                    .clicked()
                {
                    self.delete_control(ControlKind::Action, id);
                    self.art.character.action_rename = None;
                    ui.close();
                }
            });
        });
        if let Some(action) = open_action
            && let Err(error) = self.begin_action(action)
        {
            self.message = format!("{error:#}");
        }
    }

    fn capture_action_controls(&mut self, ui: &mut egui::Ui) {
        let tracks = self.document.animation.tracks.values().filter(|track| {
            !track.keys.is_empty() && !matches!(track.target, Channel::ActionWeight(_))
        });
        let all: Vec<_> = tracks.clone().map(|track| track.id).collect();
        let mut selected: Vec<_> = tracks
            .filter(|track| {
                track
                    .keys
                    .iter()
                    .any(|key| self.selected_keys.contains(&key.id))
            })
            .map(|track| track.id)
            .collect();
        if selected.is_empty()
            && let Some(active) = self.active_track.filter(|track| all.contains(track))
        {
            selected.push(active);
        }
        ui.add(
            egui::TextEdit::singleline(&mut self.art.character.capture_name)
                .hint_text("Captured action"),
        );
        let duration = self.document.animation.shot.count();
        for (label, tracks) in [
            ("Capture selected tracks", selected),
            ("Capture all shot tracks", all),
        ] {
            let enabled = !tracks.is_empty()
                && duration <= 10000
                && tracks.len().saturating_mul(duration as usize) <= 100000;
            if ui
                .add_enabled(enabled, egui::Button::new(label))
                .on_hover_text(format!("{} tracks across {duration} frames", tracks.len()))
                .on_disabled_hover_text(
                    "Capture requires keyed tracks within the shot sampling limit",
                )
                .clicked()
            {
                let name = self.art.character.capture_name.trim();
                if self.new_control(NewControl::Action {
                    name: if name.is_empty() {
                        "Captured action".into()
                    } else {
                        name.into()
                    },
                    tracks,
                }) {
                    self.selected_action =
                        self.document.controls.actions.keys().next_back().copied();
                    self.art.character.capture_name.clear();
                    ui.close();
                }
            }
        }
        design::summary(ui, "Capture samples motion across the shot.");
    }

    pub(super) fn select_action_clip(&mut self, action: Id, clip: Id) {
        self.selected_action = Some(action);
        self.selected_clip = Some(clip);
        if self.controls_tab == 0 {
            self.controls_tab = PLACED_CLIPS_TAB;
        }
    }

    fn placed_clip_controls(&mut self, ui: &mut egui::Ui) {
        let Some(clip) = self
            .selected_clip
            .and_then(|id| self.document.controls.clips.get(&id))
            .or_else(|| self.document.controls.clips.values().next())
        else {
            design::summary(ui, "Place an action at the playhead to create a clip.");
            if ui.button("Show actions").clicked() {
                self.controls_tab = 0;
            }
            return;
        };
        let mut c = clip.clone();
        let clip_label = |clip: &ActionClip| {
            let name = self
                .document
                .controls
                .actions
                .get(&clip.action)
                .map_or("Action", |action| action.name.as_str());
            format!("{name} · {}–{}", clip.start, clip.end - 1)
        };
        self.selected_clip = Some(c.id);
        let mut selected = c.id;
        egui::ComboBox::from_id_salt("placed-clip")
            .selected_text(clip_label(&c))
            .width(ui.available_width())
            .show_ui(ui, |ui| {
                for clip in self.document.controls.clips.values() {
                    ui.selectable_value(&mut selected, clip.id, clip_label(clip));
                }
            });
        if selected != c.id {
            self.history.commit();
            c = self.document.controls.clips[&selected].clone();
            self.select_action_clip(c.action, c.id);
        }

        ui.push_id(c.id, |ui| {
            let mut remove = false;
            ui.horizontal_wrapped(|ui| {
                if ui.button("Show on timeline").clicked() {
                    self.invoke_command(super::commands::Command::ActionClips, ui.ctx());
                }
                ui.menu_button("More", |ui| {
                    if ui.button("Remove clip").clicked() {
                        remove = true;
                        ui.close();
                    }
                });
            });
            if remove {
                self.delete_control(ControlKind::Clip, c.id);
                return;
            }

            self.action_clip_weight(ui, &mut c);
            let mut changed = ui.checkbox(&mut c.enabled, "Enabled").changed();
            changed |= design::number(ui, "Repeats", &mut c.repeats, "×", 1..=100, 1.).changed();
            design::advanced(
                ui,
                "clip-timing-and-mixing",
                "Timing and mixing",
                format!("{:?} · priority {}", c.blend, c.priority),
                |ui| {
                    changed |= design::number(ui, "Start", &mut c.start, " f", 0..=c.end - 1, 1.)
                        .changed();
                    changed |= design::number(
                        ui,
                        "End (exclusive)",
                        &mut c.end,
                        " f",
                        c.start + 1..=MAX_FRAME,
                        1.,
                    )
                    .changed();
                    changed |= design::number(
                        ui,
                        "Priority",
                        &mut c.priority,
                        "",
                        i32::MIN..=i32::MAX,
                        1.,
                    )
                    .changed();
                    let before = c.blend;
                    design::property(ui, "Blend", |ui| {
                        egui::ComboBox::from_id_salt("clip-blend")
                            .width(ui.available_width())
                            .selected_text(format!("{:?}", c.blend))
                            .show_ui(ui, |ui| {
                                ui.selectable_value(&mut c.blend, ActionBlend::Replace, "Replace");
                                ui.selectable_value(
                                    &mut c.blend,
                                    ActionBlend::Additive,
                                    "Additive",
                                );
                            })
                            .response
                    })
                    .on_hover_text("Higher priority clips mix later when clips overlap.");
                    changed |= c.blend != before;
                },
            );
            if changed {
                let mut controls = self.document.controls.clone();
                controls.clips.insert(c.id, c);
                self.apply_controls("Action clip settings", controls);
            }
        });
    }

    fn action_clip_weight(&mut self, ui: &mut egui::Ui, clip: &mut ActionClip) {
        let target = Channel::ActionWeight(clip.id);
        let mut weight = clip.weight;
        if !self.setup
            && let Some(AnimValue::Scalar(value)) = self
                .document
                .animation
                .track(&target)
                .and_then(|track| track.sample(FrameTime::frame(self.frame as u32)))
        {
            weight = value;
        }
        let response = design::slider(ui, "Weight", &mut weight, 0. ..=1., "");
        if response.drag_started() {
            self.begin("Action weight");
        }
        if response.changed() {
            if self.setup {
                let mut controls = self.document.controls.clone();
                controls.clips.get_mut(&clip.id).unwrap().weight = weight;
                if self.edit("Action weight", Edit::SetControls(Box::new(controls))) {
                    clip.weight = weight;
                }
            } else {
                self.control_key(target.clone(), AnimValue::Scalar(weight), false);
            }
        }
        if response.drag_stopped() {
            self.history.commit();
        }
        if !self.setup && design::key_button(ui, true, "Key weight").clicked() {
            self.history.commit();
            self.control_key(target, AnimValue::Scalar(weight), true);
        }
    }
    fn corrective_controls(&mut self, ui: &mut egui::Ui) {
        design::section(ui, "Bone-driven corrections");
        let can_create = self
            .selected
            .is_some_and(|id| node_geometry(&self.document, id).is_ok())
            && self.selected_bone.is_some();
        if ui
            .add_enabled(
                can_create,
                egui::Button::new("Add corrective for shape + bone"),
            )
            .clicked()
        {
            let bone = self.selected_bone.unwrap();
            let angle = self.bone_pose.get(&bone).copied().unwrap_or(0.);
            self.new_control(NewControl::Corrective {
                name: "Joint correction".into(),
                node: self.selected.unwrap(),
                bone,
                rest_angle: 0.,
                full_angle: if angle.abs() > 0.01 {
                    angle
                } else {
                    -std::f64::consts::FRAC_PI_2
                },
            });
            self.selected_corrective = self
                .document
                .controls
                .correctives
                .keys()
                .next_back()
                .copied();
        }
        let items: Vec<_> = self
            .document
            .controls
            .correctives
            .values()
            .cloned()
            .collect();
        for corrective in items {
            if ui
                .selectable_label(
                    self.selected_corrective == Some(corrective.id),
                    &corrective.name,
                )
                .clicked()
            {
                self.selected_corrective = Some(corrective.id);
                self.selected = Some(corrective.node);
                self.selected_bone = Some(corrective.bone);
            }
        }
        let Some(mut c) = self
            .selected_corrective
            .and_then(|id| self.document.controls.correctives.get(&id))
            .cloned()
        else {
            ui.label(
                RichText::new("Select vector artwork and a driving bone.")
                    .small()
                    .color(MUTED),
            );
            return;
        };
        let mut changed =
            design::property(ui, "Name", |ui| ui.text_edit_singleline(&mut c.name)).changed();
        changed |= ui.checkbox(&mut c.enabled, "Enabled").changed();
        let (mut rest, mut full) = (c.rest_angle.to_degrees(), c.full_angle.to_degrees());
        if design::number(ui, "Rest angle", &mut rest, "°", -36000. ..=36000., 0.5).changed() {
            c.rest_angle = rest.to_radians();
            changed = true;
        }
        if design::number(ui, "Full angle", &mut full, "°", -36000. ..=36000., 0.5).changed() {
            c.full_angle = full.to_radians();
            changed = true;
        }
        if changed {
            let mut controls = self.document.controls.clone();
            controls.correctives.insert(c.id, c.clone());
            self.apply_controls("Corrective settings", controls);
        }
        ui.label(format!(
            "Current influence: {:.1}%",
            c.weight(&self.bone_pose) * 100.
        ));
        if ui
            .add_enabled(
                !self.setup,
                egui::Button::new("Sculpt points in posed view")
                    .selected(self.tool == Tool::Corrective),
            )
            .clicked()
        {
            self.selected = Some(c.node);
            self.tool = Tool::Corrective;
            self.weights = true;
            self.overlays = true;
        }
        ui.label(RichText::new("Pose near the full angle, then drag anchors or handles. Corrections remain separate from the source curve.").small().color(MUTED));
        if let Some((node, point)) = self.selected_point
            && node == c.node
        {
            let mut delta = c.deltas.get(&point).copied().unwrap_or([0., 0.]);
            ui.label(format!("Point {point} · local delta"));
            let [x, y] = design::xy(ui, "Delta", &mut delta, " px", 0.25);
            if x.drag_started() || y.drag_started() || x.gained_focus() || y.gained_focus() {
                self.begin("Sculpt corrective");
            }
            if x.changed() || y.changed() {
                let mut controls = self.document.controls.clone();
                controls
                    .correctives
                    .get_mut(&c.id)
                    .unwrap()
                    .deltas
                    .insert(point, delta);
                self.edit("Sculpt corrective", Edit::SetControls(Box::new(controls)));
            }
            if x.drag_stopped() || y.drag_stopped() || x.lost_focus() || y.lost_focus() {
                self.history.commit();
            }
            if ui.button("Clear point correction").clicked() {
                let mut controls = self.document.controls.clone();
                controls
                    .correctives
                    .get_mut(&c.id)
                    .unwrap()
                    .deltas
                    .remove(&point);
                self.apply_controls("Clear correction", controls);
            }
        }
        if ui.button("Delete corrective").clicked() {
            self.delete_control(ControlKind::Corrective, c.id);
        }
    }
    fn mesh_controls(&mut self, ui: &mut egui::Ui) {
        if self.raster_mesh_owner().is_some() {
            self.raster_mesh_panel(ui);
            return;
        }

        design::section(ui, "Vector cages and pins");
        let can_create = self
            .selected
            .is_some_and(|id| node_geometry(&self.document, id).is_ok());
        ui.horizontal_wrapped(|ui| {
            if ui
                .add_enabled(can_create, egui::Button::new("Add 3 × 3 cage"))
                .clicked()
            {
                self.new_control(NewControl::Mesh {
                    node: self.selected.unwrap(),
                    columns: 3,
                    rows: 3,
                });
                self.selected_mesh = self.document.controls.meshes.keys().next_back().copied();
                self.show_cages = true;
            }
            if ui
                .add_enabled(can_create, egui::Button::new("Add pin"))
                .clicked()
            {
                let node = self.selected.unwrap();
                let p = node_geometry(&self.document, node)
                    .unwrap()
                    .path()
                    .unwrap()
                    .bounding_box()
                    .center();
                let world = self.document.world_transform(node).unwrap() * p;
                self.new_control(NewControl::Pin {
                    name: "Pin".into(),
                    node,
                    rest: [world.x, world.y],
                    radius: 70.,
                });
                self.selected_pin = self.document.controls.pins.keys().next_back().copied();
            }
        });
        ui.checkbox(&mut self.show_cages, "Show cage vertices");
        let frame = self
            .document
            .evaluate_frame(FrameTime::frame(self.frame as u32))
            .ok();
        for mesh in self
            .document
            .controls
            .meshes
            .values()
            .cloned()
            .collect::<Vec<_>>()
        {
            if ui
                .selectable_label(
                    self.selected_mesh == Some(mesh.id),
                    format!("{} · {} vertices", mesh.name, mesh.vertices.len()),
                )
                .clicked()
            {
                self.selected_mesh = Some(mesh.id);
                self.selected = Some(mesh.node);
                self.selected_vertex = mesh.vertices.keys().next().copied();
                self.show_cages = true;
            }
        }
        if let Some(mut mesh) = self
            .selected_mesh
            .and_then(|id| self.document.controls.meshes.get(&id))
            .cloned()
        {
            if ui.checkbox(&mut mesh.enabled, "Cage enabled").changed() {
                let mut c = self.document.controls.clone();
                c.meshes.insert(mesh.id, mesh.clone());
                self.apply_controls("Cage enabled", c);
            }
            egui::ComboBox::from_id_salt("cage-vertex")
                .selected_text(
                    self.selected_vertex
                        .map_or("Select vertex".into(), |id| format!("Vertex {id}")),
                )
                .show_ui(ui, |ui| {
                    for id in mesh.vertices.keys() {
                        ui.selectable_value(
                            &mut self.selected_vertex,
                            Some(*id),
                            format!("Vertex {id}"),
                        );
                    }
                });
            if let Some(vertex) = self
                .selected_vertex
                .filter(|id| mesh.vertices.contains_key(id))
            {
                let mut offset = frame
                    .as_ref()
                    .and_then(|f| f.meshes.get(&mesh.node))
                    .map_or(mesh.vertices[&vertex].offset, |m| {
                        m.vertices[&vertex].offset
                    });
                let [x, y] = design::xy(ui, "Offset", &mut offset, " px", 0.25);
                if x.drag_started() || y.drag_started() || x.gained_focus() || y.gained_focus() {
                    self.begin("Move cage vertex");
                }
                if x.changed() || y.changed() {
                    self.control_key(
                        Channel::MeshVertex {
                            mesh: mesh.id,
                            vertex,
                        },
                        AnimValue::Vector(offset),
                        false,
                    );
                }
                if x.drag_stopped() || y.drag_stopped() || x.lost_focus() || y.lost_focus() {
                    self.history.commit();
                }
                if design::key_button(ui, !self.setup, "Key selected vertex").clicked() {
                    self.history.commit();
                    self.control_key(
                        Channel::MeshVertex {
                            mesh: mesh.id,
                            vertex,
                        },
                        AnimValue::Vector(offset),
                        true,
                    );
                }
            }
            ui.label(RichText::new("In Animate, drag cage vertices to key deformation. Folded or collapsed triangles are rejected.").small().color(MUTED));
            if ui.button("Delete cage").clicked() {
                self.delete_control(ControlKind::Mesh, mesh.id);
            }
        }
        self.pin_controls(ui);
    }
    pub(super) fn pin_controls(&mut self, ui: &mut egui::Ui) {
        let owner = self.raster_mesh_owner();
        let frame = self
            .document
            .evaluate_frame(FrameTime::frame(self.frame as u32))
            .ok();
        ui.separator();
        for pin in self
            .document
            .controls
            .pins
            .values()
            .filter(|p| owner.is_none_or(|id| p.nodes.contains(&id)))
            .cloned()
            .collect::<Vec<_>>()
        {
            if ui
                .selectable_label(self.selected_pin == Some(pin.id), &pin.name)
                .clicked()
            {
                self.selected_pin = Some(pin.id);
            }
        }
        if let Some(mut pin) = self
            .selected_pin
            .and_then(|id| self.document.controls.pins.get(&id))
            .filter(|p| owner.is_none_or(|id| p.nodes.contains(&id)))
            .cloned()
        {
            let mut changed =
                design::property(ui, "Name", |ui| ui.text_edit_singleline(&mut pin.name)).changed();
            changed |= ui.checkbox(&mut pin.enabled, "Pin enabled").changed();
            changed |=
                design::number(ui, "Radius", &mut pin.radius, " px", 0.01..=1e6, 0.5).changed();
            if changed {
                let mut c = self.document.controls.clone();
                c.pins.insert(pin.id, pin.clone());
                self.apply_controls("Pin settings", c);
            }
            let mut position = frame
                .as_ref()
                .and_then(|f| f.pins.iter().find(|p| p.id == pin.id))
                .map_or(pin.position, |p| p.position);
            let [x, y] = design::xy(ui, "Position", &mut position, " px", 0.25);
            if x.drag_started() || y.drag_started() || x.gained_focus() || y.gained_focus() {
                self.begin("Move pin");
            }
            if x.changed() || y.changed() {
                self.control_key(
                    Channel::PinPosition(pin.id),
                    AnimValue::Vector(position),
                    false,
                );
            }
            if x.drag_stopped() || y.drag_stopped() || x.lost_focus() || y.lost_focus() {
                self.history.commit();
            }
            ui.horizontal_wrapped(|ui| {
                if design::key_button(ui, !self.setup, "Key pin").clicked() {
                    self.history.commit();
                    self.control_key(
                        Channel::PinPosition(pin.id),
                        AnimValue::Vector(position),
                        true,
                    );
                }
                if ui.button("Delete pin").clicked() {
                    self.delete_control(ControlKind::Pin, pin.id);
                }
            });
        }
    }
    fn ik_controls(&mut self, ui: &mut egui::Ui) {
        design::section(ui, "Persistent IK targets");
        ui.label(RichText::new("Select a tip bone. The target can solve 2–32 connected bones and allows bounded stretch.").small().color(MUTED));
        if let Some(tip) = self
            .selected_bone
            .and_then(|id| self.document.skeleton.bones.get(&id))
            .cloned()
        {
            let mut ancestors = Vec::new();
            let mut current = tip.parent;
            while let Some(id) = current {
                ancestors.push(id);
                current = self.document.skeleton.bones[&id].parent;
            }
            egui::ComboBox::from_id_salt("ik-root")
                .selected_text(
                    self.ik_root
                        .and_then(|id| self.document.skeleton.bones.get(&id))
                        .map_or("Choose chain root", |b| b.name.as_str()),
                )
                .show_ui(ui, |ui| {
                    for id in &ancestors {
                        ui.selectable_value(
                            &mut self.ik_root,
                            Some(*id),
                            &self.document.skeleton.bones[id].name,
                        );
                    }
                });
            if ui
                .add_enabled(
                    self.ik_root.is_some_and(|id| ancestors.contains(&id)),
                    egui::Button::new("Pin chain tip here"),
                )
                .clicked()
            {
                let root = self.ik_root.unwrap();
                let f = self.document.skeleton.frames(&self.bone_pose).unwrap();
                let p = f[&tip.id] * Point::new(tip.length, 0.);
                self.new_control(NewControl::Ik {
                    name: format!("{} target", tip.name),
                    root,
                    tip: tip.id,
                    position: [p.x, p.y],
                });
                self.selected_ik = self.document.controls.ik.keys().next_back().copied();
            }
        }
        for target in self
            .document
            .controls
            .ik
            .values()
            .cloned()
            .collect::<Vec<_>>()
        {
            if ui
                .selectable_label(self.selected_ik == Some(target.id), &target.name)
                .clicked()
            {
                self.selected_ik = Some(target.id);
            }
        }
        if let Some(mut target) = self
            .selected_ik
            .and_then(|id| self.document.controls.ik.get(&id))
            .cloned()
        {
            let mut changed =
                design::property(ui, "Name", |ui| ui.text_edit_singleline(&mut target.name))
                    .changed();
            changed |= ui.checkbox(&mut target.enabled, "Enabled").changed();
            changed |= ui
                .checkbox(&mut target.bend_positive, "Reverse bend preference")
                .changed();
            changed |= design::slider(ui, "Max. stretch", &mut target.max_stretch, 1. ..=3., "×")
                .changed();
            design::advanced(
                ui,
                ("ik-solver", target.id),
                "Advanced · solver",
                format!("{} iterations", target.iterations),
                |ui| {
                    changed |=
                        design::number(ui, "Iterations", &mut target.iterations, "", 1..=128, 1.)
                            .changed();
                    design::summary(
                        ui,
                        "More iterations can improve convergence on longer chains.",
                    );
                },
            );
            if changed {
                let mut c = self.document.controls.clone();
                c.ik.insert(target.id, target.clone());
                self.apply_controls("IK settings", c);
            }
            let frame = self
                .document
                .evaluate_frame(FrameTime::frame(self.frame as u32))
                .ok();
            let mut position = frame
                .as_ref()
                .and_then(|f| f.values.get(&Channel::IkPosition(target.id)))
                .and_then(|v| {
                    if let AnimValue::Vector(p) = v {
                        Some(*p)
                    } else {
                        None
                    }
                })
                .unwrap_or(target.position);
            let [x, y] = design::xy(ui, "Position", &mut position, " px", 0.25);
            if x.drag_started() || y.drag_started() || x.gained_focus() || y.gained_focus() {
                self.begin("Move IK target");
            }
            if x.changed() || y.changed() {
                self.control_key(
                    Channel::IkPosition(target.id),
                    AnimValue::Vector(position),
                    false,
                );
            }
            if x.drag_stopped() || y.drag_stopped() || x.lost_focus() || y.lost_focus() {
                self.history.commit();
            }
            if let Some(f) = frame {
                for message in f.diagnostics {
                    ui.label(RichText::new(message).color(MUTED));
                }
            }
            ui.horizontal_wrapped(|ui| {
                if design::key_button(ui, !self.setup, "Key target").clicked() {
                    self.history.commit();
                    self.control_key(
                        Channel::IkPosition(target.id),
                        AnimValue::Vector(position),
                        true,
                    );
                }
                if ui.button("Delete target").clicked() {
                    self.delete_control(ControlKind::Ik, target.id);
                }
            });
        }
    }
    fn switch_controls(&mut self, ui: &mut egui::Ui) {
        design::section(ui, "Switch layers");
        let group = self.selected.filter(|id| {
            self.document
                .root
                .find(*id)
                .is_some_and(|n| matches!(n.content, Content::Group { .. }))
        });
        if ui
            .add_enabled(
                group.is_some(),
                egui::Button::new("Make selected group a switch"),
            )
            .clicked()
        {
            self.new_control(NewControl::Switch {
                group: group.unwrap(),
            });
        }
        let switches: Vec<_> = self
            .document
            .controls
            .switches
            .iter()
            .map(|(id, s)| (*id, s.clone()))
            .collect();
        for (group, switch) in switches {
            let Some(node) = self.document.root.find(group).cloned() else {
                continue;
            };
            ui.group(|ui| {
                ui.label(&node.name);
                let frame = self
                    .document
                    .evaluate_frame(FrameTime::frame(self.frame as u32))
                    .ok();
                let mut choice = frame
                    .as_ref()
                    .and_then(|f| f.values.get(&Channel::SwitchChild(group)))
                    .and_then(|v| {
                        if let AnimValue::Choice(c) = v {
                            Some(*c)
                        } else {
                            None
                        }
                    })
                    .unwrap_or(switch.selected);
                let old = choice;
                egui::ComboBox::from_id_salt(("switch", group))
                    .selected_text(
                        choice
                            .and_then(|id| self.document.root.find(id))
                            .map_or("None", |n| n.name.as_str()),
                    )
                    .show_ui(ui, |ui| {
                        ui.selectable_value(&mut choice, None, "None");
                        for child in node.children().unwrap() {
                            ui.selectable_value(&mut choice, Some(child.id), &child.name);
                        }
                    });
                if choice != old {
                    self.history.commit();
                    if self.setup {
                        let mut c = self.document.controls.clone();
                        c.switches.get_mut(&group).unwrap().selected = choice;
                        self.apply_controls("Switch default", c);
                    } else {
                        self.control_key(
                            Channel::SwitchChild(group),
                            AnimValue::Choice(choice),
                            true,
                        );
                    }
                }
                if ui.button("Remove switch behavior").clicked() {
                    self.delete_control(ControlKind::Switch, group);
                }
            });
        }
    }
    pub(super) fn sculpt_corrective(
        &mut self,
        frame: &EvaluatedFrame,
        id: Id,
        point_id: PointId,
        target: Point,
    ) {
        let Some(corrective) = self.document.controls.correctives.get(&id).cloned() else {
            return;
        };
        let weight = corrective.weight(&frame.pose);
        if weight < 0.001 {
            self.message =
                "Pose the driving bone toward the corrective's full angle before sculpting.".into();
            return;
        }
        if frame.has_post_deformation(corrective.node) {
            self.message =
                "Use numeric correction deltas, or disable this shape's cage/pins while sculpting."
                    .into();
            return;
        }
        let result = (|| -> Result<CharacterControls> {
            let geometry = frame.geometry(&self.document, corrective.node)?;
            let world = frame.root.world_transform(corrective.node)?;
            let transform = if let Some(binding) = frame.bindings.get(&corrective.node) {
                ensure!(
                    !matches!(binding, Binding::LegacySpatial { .. }),
                    "Convert legacy spatial binding to point weights before canvas sculpting"
                );
                Skin {
                    geometry,
                    binding,
                    world,
                    matrices: &frame.matrices(&self.document)?,
                }
                .point_matrix(point_id)?
            } else {
                world
            };
            ensure!(
                transform.determinant().abs() > 1e-10,
                "Collapsed joint: edit numeric correction deltas instead"
            );
            let local = transform.inverse() * target;
            let mut controls = self.document.controls.clone();
            let c = controls.correctives.get_mut(&id).unwrap();
            for (point, new_position) in
                geometry.move_targets(point_id, [local.x, local.y], self.follow_weight_handles)?
            {
                let current = geometry.points[&point].position;
                let delta = c.deltas.entry(point).or_insert([0., 0.]);
                delta[0] += (new_position[0] - current[0]) / weight;
                delta[1] += (new_position[1] - current[1]) / weight;
            }
            Ok(controls)
        })();
        match result {
            Ok(c) => {
                self.edit("Sculpt corrective", Edit::SetControls(Box::new(c)));
            }
            Err(e) => self.message = format!("{e:#}"),
        }
    }
}

impl Lab {
    pub(super) fn control_hit(
        &mut self,
        frame: &EvaluatedFrame,
        to_screen: impl Fn(Point) -> Pos2,
        pointer: Pos2,
    ) -> Option<Drag> {
        if self.show_cages && !self.setup {
            for mesh in frame.meshes.values().filter(|m| m.texture.is_none()) {
                if self.selected_mesh.is_some_and(|id| id != mesh.id) {
                    continue;
                }
                let world = frame.root.world_transform(mesh.node).ok()?;
                for (id, v) in &mesh.vertices {
                    let p = world
                        * (point(v.rest) + scene_core::kurbo::Vec2::new(v.offset[0], v.offset[1]));
                    if to_screen(p).distance(pointer) < 11. {
                        self.selected_mesh = Some(mesh.id);
                        self.selected_vertex = Some(*id);
                        self.selected = Some(mesh.node);
                        return Some(Drag::MeshVertex(mesh.id, *id));
                    }
                }
            }
        }
        if self.overlays {
            for pin in self.document.controls.pins.values().filter(|p| p.enabled) {
                if !frame.node_set_visible(&self.document, pin.nodes[0]) {
                    continue;
                }
                let motion = frame.node_view(&self.document, pin.nodes[0]).ok()?;
                let position = if self.setup {
                    pin.rest
                } else {
                    frame
                        .pins
                        .iter()
                        .find(|p| p.id == pin.id)
                        .map_or(pin.position, |p| p.position)
                };
                if to_screen(motion * point(position)).distance(pointer) < 12. {
                    self.selected_pin = Some(pin.id);
                    return Some(Drag::Pin(pin.id));
                }
            }
            for target in self.document.controls.ik.values().filter(|t| t.enabled) {
                if !frame.bone_visible(&self.document, target.root) {
                    continue;
                }
                let motion = frame.bone_view(&self.document, target.root).ok()?;
                let position = if !self.setup
                    && let Some(AnimValue::Vector(p)) =
                        frame.values.get(&Channel::IkPosition(target.id))
                {
                    *p
                } else {
                    target.position
                };
                if to_screen(motion * point(position)).distance(pointer) < 14. {
                    self.selected_ik = Some(target.id);
                    return Some(Drag::IkGoal(target.id));
                }
            }
        }
        None
    }
    pub(super) fn drag_control(
        &mut self,
        frame: &EvaluatedFrame,
        drag: Drag,
        target: Point,
    ) -> bool {
        match drag {
            Drag::MeshVertex(mesh, vertex) => {
                let Some(m) = self.document.controls.meshes.get(&mesh) else {
                    return true;
                };
                if let Ok(world) = frame.root.world_transform(m.node) {
                    let p = world.inverse() * target;
                    let rest = m.vertices[&vertex].rest;
                    self.control_key(
                        Channel::MeshVertex { mesh, vertex },
                        AnimValue::Vector([p.x - rest[0], p.y - rest[1]]),
                        false,
                    );
                }
                true
            }
            Drag::Pin(id) => {
                let Some(pin) = self.document.controls.pins.get(&id) else {
                    return true;
                };
                let Ok(view) = frame.node_view(&self.document, pin.nodes[0]) else {
                    return true;
                };
                let p = view.inverse() * target;
                if self.setup {
                    let mut c = self.document.controls.clone();
                    if let Some(pin) = c.pins.get_mut(&id) {
                        pin.rest = [p.x, p.y];
                        pin.position = pin.rest;
                        self.edit("Place pin", Edit::SetControls(Box::new(c)));
                    }
                } else {
                    self.control_key(
                        Channel::PinPosition(id),
                        AnimValue::Vector([p.x, p.y]),
                        false,
                    );
                }
                true
            }
            Drag::IkGoal(id) => {
                let Some(goal) = self.document.controls.ik.get(&id) else {
                    return true;
                };
                let Ok(view) = frame.bone_view(&self.document, goal.root) else {
                    return true;
                };
                let p = view.inverse() * target;
                if self.setup {
                    let mut c = self.document.controls.clone();
                    if let Some(t) = c.ik.get_mut(&id) {
                        t.position = [p.x, p.y];
                        self.edit("Place IK target", Edit::SetControls(Box::new(c)));
                    }
                } else {
                    self.control_key(
                        Channel::IkPosition(id),
                        AnimValue::Vector([p.x, p.y]),
                        false,
                    );
                }
                true
            }
            Drag::CorrectivePoint(id, point) => {
                self.sculpt_corrective(frame, id, point, target);
                true
            }
            _ => false,
        }
    }
    pub(super) fn draw_controls(
        &self,
        painter: &egui::Painter,
        frame: &EvaluatedFrame,
        to_screen: impl Fn(Point) -> Pos2,
    ) {
        if self.show_cages {
            for source in self
                .document
                .controls
                .meshes
                .values()
                .filter(|m| m.texture.is_none())
            {
                if self.selected_mesh.is_some_and(|id| id != source.id) {
                    continue;
                }
                let mesh = if self.setup {
                    source
                } else {
                    frame.meshes.get(&source.node).unwrap_or(source)
                };
                let Ok(world) = frame.root.world_transform(mesh.node) else {
                    continue;
                };
                let p = |id: Id| {
                    let v = &mesh.vertices[&id];
                    let offset = if self.setup { [0., 0.] } else { v.offset };
                    to_screen(
                        world
                            * (point(v.rest) + scene_core::kurbo::Vec2::new(offset[0], offset[1])),
                    )
                };
                let mut edges = std::collections::BTreeSet::new();
                for triangle in &mesh.triangles {
                    for (a, b) in [
                        (triangle[0], triangle[1]),
                        (triangle[1], triangle[2]),
                        (triangle[2], triangle[0]),
                    ] {
                        edges.insert((a.min(b), a.max(b)));
                    }
                }
                for (a, b) in edges {
                    painter.line_segment(
                        [p(a), p(b)],
                        Stroke::new(1., Color32::from_rgba_unmultiplied(118, 155, 221, 180)),
                    );
                }
                for id in mesh.vertices.keys() {
                    let selected = self.selected_vertex == Some(*id);
                    painter.rect_filled(
                        Rect::from_center_size(p(*id), Vec2::splat(if selected { 9. } else { 6. })),
                        1.,
                        if selected {
                            Color32::from_rgb(245, 188, 100)
                        } else {
                            Color32::from_rgb(137, 176, 237)
                        },
                    );
                }
            }
        }
        if self.overlays {
            for source in self.document.controls.pins.values().filter(|p| p.enabled) {
                if !frame.node_set_visible(&self.document, source.nodes[0]) {
                    continue;
                }
                let Ok(motion) = frame.node_view(&self.document, source.nodes[0]) else {
                    continue;
                };
                let pin = if self.setup {
                    source
                } else {
                    frame
                        .pins
                        .iter()
                        .find(|p| p.id == source.id)
                        .unwrap_or(source)
                };
                let center =
                    to_screen(motion * point(if self.setup { pin.rest } else { pin.position }));
                let color = Color32::from_rgb(218, 161, 224);
                painter.circle_stroke(center, 8., Stroke::new(2., color));
                painter.line_segment(
                    [center - Vec2::new(12., 0.), center + Vec2::new(12., 0.)],
                    Stroke::new(1., color),
                );
                painter.line_segment(
                    [center - Vec2::new(0., 12.), center + Vec2::new(0., 12.)],
                    Stroke::new(1., color),
                );
                if self.selected_pin == Some(pin.id) {
                    let radius = to_screen(
                        motion * (point(pin.rest) + scene_core::kurbo::Vec2::new(pin.radius, 0.)),
                    )
                    .distance(to_screen(motion * point(pin.rest)));
                    painter.circle_stroke(
                        to_screen(motion * point(pin.rest)),
                        radius,
                        Stroke::new(0.7, Color32::from_rgba_unmultiplied(218, 161, 224, 110)),
                    );
                }
            }
            for target in self.document.controls.ik.values().filter(|t| t.enabled) {
                if !frame.bone_visible(&self.document, target.root) {
                    continue;
                }
                let Ok(motion) = frame.bone_view(&self.document, target.root) else {
                    continue;
                };
                let position = if !self.setup
                    && let Some(AnimValue::Vector(p)) =
                        frame.values.get(&Channel::IkPosition(target.id))
                {
                    *p
                } else {
                    target.position
                };
                let center = to_screen(motion * point(position));
                let color = Color32::from_rgb(125, 194, 238);
                painter.rect_stroke(
                    Rect::from_center_size(center, Vec2::splat(18.)),
                    2.,
                    Stroke::new(1.5, color),
                    egui::StrokeKind::Middle,
                );
                painter.line_segment(
                    [center - Vec2::new(13., 0.), center + Vec2::new(13., 0.)],
                    Stroke::new(1., color),
                );
                painter.line_segment(
                    [center - Vec2::new(0., 13.), center + Vec2::new(0., 13.)],
                    Stroke::new(1., color),
                );
            }
        }
    }
}
