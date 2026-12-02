use super::*;

impl Lab {
    pub(super) fn bones_panel(&mut self, ui: &mut egui::Ui) {
        ui.heading("Skeleton");
        ui.horizontal_wrapped(|ui| {
            if ui
                .add_enabled(
                    self.setup,
                    egui::Button::new("+ Draw bone").selected(self.tool == Tool::Bone),
                )
                .clicked()
            {
                self.choose_tool(Tool::Bone);
                self.overlays = true;
            }
            if ui
                .add_enabled(self.setup, egui::Button::new("New root"))
                .clicked()
            {
                self.choose_tool(Tool::Bone);
                self.selected_bone = None;
                self.tool = Tool::Bone;
            }
            if ui
                .add_enabled(
                    self.setup && !self.rig_test_active() && self.selected_bone.is_some(),
                    egui::Button::new("Delete branch"),
                )
                .clicked()
            {
                self.delete_bone();
            }
        });
        ui.label(
            RichText::new(if self.tool == Tool::Bone {
                "Drag on the canvas. A selected parent's tip is the new head; Alt draws a root."
            } else {
                "Select a bone. Drag its tip in Pose, or edit its rest shape in Setup."
            })
            .small()
            .color(MUTED),
        );
        ui.separator();
        let bones: Vec<_> = self.document.skeleton.bones.values().cloned().collect();
        egui::ScrollArea::vertical()
            .id_salt("bones-list")
            .show(ui, |ui| {
                fn rows(
                    lab: &mut Lab,
                    ui: &mut egui::Ui,
                    bones: &[Bone],
                    parent: Option<Id>,
                    depth: usize,
                ) {
                    for bone in bones.iter().filter(|b| b.parent == parent) {
                        ui.horizontal(|ui| {
                            ui.add_space((depth.min(12) * 9) as f32);
                            if ui
                                .selectable_label(
                                    lab.selected_bone == Some(bone.id),
                                    lab.document
                                        .characters
                                        .bone_owner(bone.id)
                                        .map(|(r, set)| {
                                            format!(
                                                "{} / {} · {}",
                                                r.name, r.sets[&set].name, bone.name
                                            )
                                        })
                                        .unwrap_or_else(|| bone.name.clone()),
                                )
                                .clicked()
                            {
                                lab.history.commit();
                                lab.selected_bone = Some(bone.id);
                                lab.tool = Tool::Select;
                                lab.overlays = true;
                            }
                        });
                        rows(lab, ui, bones, Some(bone.id), depth + 1);
                    }
                }
                rows(self, ui, &bones, None, 0);
            });
    }
    pub(super) fn delete_bone(&mut self) {
        if let Some(id) = self.selected_bone {
            self.history.commit();
            if self.edit("Delete bone branch", Edit::DeleteBone(id)) {
                self.selected_bone = None;
                self.bone_pose = self.document.skeleton.pose.clone();
                self.allowed_bones
                    .retain(|id| self.document.skeleton.bones.contains_key(id));
                self.message =
                    "Deleted the bone and its descendants. Undo restores bindings and keys.".into();
            }
        }
    }
    pub(super) fn rig_inspector(&mut self, ui: &mut egui::Ui) {
        ui.label(RichText::new("BONE").small().color(MUTED));
        let Some(bone) = self
            .selected_bone
            .and_then(|id| self.document.skeleton.bones.get(&id))
            .cloned()
        else {
            ui.label(
                RichText::new("Select a bone on the canvas or in Skeleton.")
                    .small()
                    .color(MUTED),
            );
            return;
        };
        let id = bone.id;
        let mut name = bone.name.clone();
        self.text_edit(ui, "Rename bone", &mut name, |name| {
            let mut bone = bone.clone();
            bone.name = name;
            Edit::UpdateBone(bone)
        });
        if self.setup {
            let mut parent = bone.parent;
            let frames = self.document.skeleton.rest_frames().unwrap_or_default();
            // Descendants are excluded so the menu cannot offer a hierarchy cycle.
            let mut descendants = std::collections::BTreeSet::from([id]);
            loop {
                let before = descendants.len();
                for b in self.document.skeleton.bones.values() {
                    if b.parent.is_some_and(|p| descendants.contains(&p)) {
                        descendants.insert(b.id);
                    }
                }
                if before == descendants.len() {
                    break;
                }
            }
            egui::ComboBox::from_id_salt("bone-parent")
                .selected_text(
                    bone.parent
                        .and_then(|p| self.document.skeleton.bones.get(&p))
                        .map_or("Root bone", |b| b.name.as_str()),
                )
                .show_ui(ui, |ui| {
                    ui.selectable_value(&mut parent, None, "Root bone");
                    for b in self.document.skeleton.bones.values().filter(|b| {
                        !descendants.contains(&b.id)
                            && self.document.characters.bone_owner(b.id).map(|(_, s)| s)
                                == self.document.characters.bone_owner(id).map(|(_, s)| s)
                    }) {
                        ui.selectable_value(&mut parent, Some(b.id), &b.name);
                    }
                });
            if parent != bone.parent {
                self.history.commit();
                self.edit("Reparent bone", Edit::ReparentBone { bone: id, parent });
            }
            let mut b = bone.clone();
            ui.label(RichText::new("Head in parent space").small().color(MUTED));
            ui.horizontal(|ui| {
                let x = ui.add(
                    egui::DragValue::new(&mut b.origin[0])
                        .prefix("X ")
                        .speed(0.5),
                );
                let y = ui.add(
                    egui::DragValue::new(&mut b.origin[1])
                        .prefix("Y ")
                        .speed(0.5),
                );
                self.control_change(&[x, y], "Move bone head", Edit::UpdateBone(b.clone()));
            });
            let mut b = self.document.skeleton.bones[&id].clone();
            let length = ui.add(
                egui::DragValue::new(&mut b.length)
                    .prefix("Length ")
                    .range(0.01..=10000.)
                    .speed(0.5),
            );
            self.control_change(&[length], "Bone length", Edit::UpdateBone(b.clone()));
            let mut angle = b.angle.to_degrees();
            let r = ui.add(
                egui::DragValue::new(&mut angle)
                    .prefix("Rest ")
                    .suffix("°")
                    .speed(0.5),
            );
            b.angle = angle.to_radians();
            self.control_change(&[r], "Bone rest angle", Edit::UpdateBone(b));
            if let Some(parent) = bone.parent
                && ui.button("Snap head to parent tip").clicked()
            {
                let mut b = bone.clone();
                // Preserve its world orientation while attaching the joint.
                let m = (frames[&parent].inverse() * frames[&id]).as_coeffs();
                b.origin = [self.document.skeleton.bones[&parent].length, 0.];
                b.angle = m[1].atan2(m[0]);
                self.history.commit();
                self.edit("Attach bone joint", Edit::UpdateBone(b));
            }
        } else {
            if let Some(target) = self
                .document
                .controls
                .ik
                .values()
                .find(|t| {
                    t.enabled
                        && self
                            .document
                            .skeleton
                            .chain(t.root, t.tip)
                            .is_ok_and(|chain| chain.contains(&id))
                })
                .cloned()
            {
                ui.label(
                    RichText::new(format!(
                        "IK: {} solves this bone after its angle keys.",
                        target.name
                    ))
                    .small()
                    .color(ACCENT),
                );
                if ui.button("Edit IK target").clicked() {
                    self.navigate(
                        if self.setup {
                            super::workspace::Workspace::Rig
                        } else {
                            super::workspace::Workspace::Animate
                        },
                        super::workspace::Page::Controls,
                        false,
                    );
                    self.controls_tab = 3;
                    self.selected_ik = Some(target.id);
                }
            }
            let mut degrees = bone
                .clamped(*self.bone_pose.get(&id).unwrap_or(&0.))
                .to_degrees();
            let [min, max] = bone
                .limits
                .unwrap_or([-std::f64::consts::PI, std::f64::consts::PI]);
            let r = ui.add(
                egui::Slider::new(&mut degrees, min.to_degrees()..=max.to_degrees())
                    .text("FK")
                    .suffix("°"),
            );
            let mut pose = self.bone_pose.clone();
            pose.insert(id, degrees.to_radians());
            if r.changed() {
                self.playing = false;
                self.bone_pose = pose.clone();
            }
            self.control_change(&[r], "Pose bone", Edit::SetBonePose(pose));
            ui.horizontal(|ui| {
                ui.selectable_value(&mut self.ik, false, "FK tip");
                ui.selectable_value(&mut self.ik, true, "Two-bone IK");
            });
            ui.checkbox(&mut self.bend_positive, "Reverse IK bend");
            if ui.button("Reset skeleton pose").clicked() {
                self.history.commit();
                self.reset_keyed_pose();
            }
        }
        egui::CollapsingHeader::new("Angle limits").show(ui, |ui| {
            let mut limited = bone.limits.is_some();
            if ui.checkbox(&mut limited, "Limit pose rotation").changed() {
                let mut b = bone.clone();
                b.limits =
                    limited.then_some([-std::f64::consts::FRAC_PI_2, std::f64::consts::FRAC_PI_2]);
                self.history.commit();
                self.edit("Bone limits", Edit::UpdateBone(b));
            }
            if let Some([min, max]) = bone.limits {
                let (mut min, mut max) = (min.to_degrees(), max.to_degrees());
                let a = ui.add(
                    egui::DragValue::new(&mut min)
                        .prefix("Min ")
                        .suffix("°")
                        .range(-360. ..=0.),
                );
                let b = ui.add(
                    egui::DragValue::new(&mut max)
                        .prefix("Max ")
                        .suffix("°")
                        .range(0. ..=360.),
                );
                let mut value = bone.clone();
                value.limits = Some([min.to_radians(), max.to_radians()]);
                self.control_change(&[a, b], "Bone limits", Edit::UpdateBone(value));
            }
        });
    }
    pub(super) fn binding_inspector(&mut self, ui: &mut egui::Ui, node: Id, editable: bool) {
        self.sync_binding_choices(node);
        let binding = self.document.skeleton.bindings.get(&node).cloned();
        ui.label(
            RichText::new(match &binding {
                None => "Unbound · choose a binding below",
                Some(Binding::Rigid(_)) => "Rigid · follows one bone",
                Some(Binding::LegacySpatial { .. }) => {
                    "Legacy spatial · apply auto weights to edit points"
                }
                Some(Binding::Weighted { .. }) => "Weighted · editable point influences",
            })
            .color(ACCENT),
        );
        self.binding_bone_picker(ui);
        let enabled = editable && self.setup;
        ui.add_enabled_ui(enabled,|ui| {
            ui.horizontal_wrapped(|ui| {
                if ui.add_enabled(self.selected_bone.is_some(),egui::Button::new("Bind rigid to selected bone")).clicked() {
                    self.history.commit();
                    if self.edit("Rigid binding",Edit::SetSkinBinding{node,binding:self.selected_bone.map(Binding::Rigid)}) {
                        self.message="Rigid binding applied. Open Test pose to inspect how the piece follows its bone.".into();
                        self.weights=false;self.rigging_ui.replace_weights=None;
                    }
                }
                if ui.add_enabled(binding.is_some(),egui::Button::new("Unbind")).clicked() {
                    self.history.commit();
                    if self.edit("Unbind shape",Edit::SetSkinBinding{node,binding:None}) {
                        self.message="Removed this shape’s binding. Undo restores its previous weights.".into();
                        self.rigging_ui.replace_weights=None;
                    }
                }
            });
            design::hint(ui,"Rigid binding keeps a cutout part solid and replaces its existing weights. Flexible artwork needs automatic weights below.");
            ui.separator();
            self.allowed_bones_editor(ui);
            let pending=Some((node,self.allowed_bones.clone()));
            if self.rigging_ui.replace_weights==pending {
                ui.label(RichText::new("Replace this shape’s current binding and manual weights?").small().color(design::AMBER));
                ui.horizontal_wrapped(|ui| {
                    if design::button(ui,design::Icon::Weight,"Replace weights",false).clicked(){self.apply_auto_binding(node);}
                    if ui.button("Keep current").clicked(){self.rigging_ui.replace_weights=None;}
                });
                design::hint(ui,"This is one undoable change. Other shapes keep their bindings.");
            } else if ui.add_enabled(!self.allowed_bones.is_empty(),egui::Button::new("Apply automatic weights")).clicked() {
                if binding.is_some(){self.rigging_ui.replace_weights=pending;}else{self.apply_auto_binding(node);}
            }
        });
        if let Some(Binding::Weighted { allowed, weights }) = &binding {
            ui.separator();
            design::section(ui, "Inspect and correct weights");
            if let Some(bone) = self.selected_bone {
                if let Some((min, max, count)) =
                    crate::rigging::weight_range(binding.as_ref().unwrap(), bone)
                {
                    ui.label(
                        RichText::new(format!(
                            "{count}/{} points influenced · {:.0}–{:.0}%",
                            weights.len(),
                            min * 100.,
                            max * 100.
                        ))
                        .small()
                        .color(MUTED),
                    );
                }
                if !allowed.contains(&bone) {
                    design::hint(
                        ui,
                        "The selected bone is outside this shape’s applied allowed set. Choose an allowed bone to inspect or assign weights, or reapply automatic weights with a new set.",
                    );
                }
            }
            ui.horizontal(|ui| {
                let (a, _) = ui.allocate_exact_size(Vec2::splat(10.), Sense::hover());
                ui.painter()
                    .rect_filled(a, 2., Color32::from_rgb(240, 120, 100));
                ui.label(RichText::new("0%").small());
                let (b, _) = ui.allocate_exact_size(Vec2::splat(10.), Sense::hover());
                ui.painter()
                    .rect_filled(b, 2., Color32::from_rgb(0, 210, 210));
                ui.label(RichText::new("100% · selected point is amber").small());
            });
            if ui
                .selectable_label(self.tool == Tool::Weight, "Inspect point weights · W")
                .clicked()
            {
                self.tool = Tool::Weight;
                self.weights = true;
                self.overlays = true;
            }
            design::hint(
                ui,
                "Square points are anchors; round points are handles. Click a point on the canvas to edit its normalized influences.",
            );
            ui.checkbox(&mut self.follow_weight_handles, "Include adjacent handles");
            if let Some((selected_node, point)) = self.selected_point
                && selected_node == node
                && let Some(current) = weights.get(&point)
            {
                ui.label(
                    RichText::new(format!(
                        "Point {point} · total {:.0}%",
                        current.iter().map(|i| i.weight).sum::<f64>() * 100.
                    ))
                    .small(),
                );
                ui.add_enabled_ui(enabled, |ui| {
                    for id in allowed {
                        let Some(bone) = self.document.skeleton.bones.get(id) else {
                            continue;
                        };
                        let mut percent = current
                            .iter()
                            .find(|i| i.bone == *id)
                            .map_or(0., |i| i.weight)
                            * 100.;
                        let r = ui.add(
                            egui::Slider::new(&mut percent, 0. ..=100.)
                                .text(&bone.name)
                                .suffix("%"),
                        );
                        let value = percent / 100.;
                        let mut next = current.clone();
                        let other: f64 = next
                            .iter()
                            .filter(|i| i.bone != *id)
                            .map(|i| i.weight)
                            .sum();
                        next.retain(|i| i.bone != *id);
                        if other > 1e-12 {
                            for influence in &mut next {
                                influence.weight *= (1. - value) / other;
                            }
                            next.push(Influence {
                                bone: *id,
                                weight: value,
                            });
                        } else if value < 1.
                            && let Some(other) = allowed.iter().find(|other| **other != *id)
                        {
                            next.push(Influence {
                                bone: *other,
                                weight: 1. - value,
                            });
                            next.push(Influence {
                                bone: *id,
                                weight: value,
                            });
                        } else {
                            next.push(Influence {
                                bone: *id,
                                weight: 1.,
                            });
                        }
                        self.control_change(
                            &[r],
                            "Correct point weights",
                            Edit::SetPointWeights {
                                node,
                                point,
                                weights: next,
                                follow_handles: self.follow_weight_handles,
                            },
                        );
                    }
                    if ui
                        .add_enabled(
                            self.selected_bone.is_some_and(|id| allowed.contains(&id)),
                            egui::Button::new("Assign 100% to selected bone"),
                        )
                        .clicked()
                    {
                        self.assign_point_to_selected_bone(node, point);
                    }
                });
            }
        }
    }
}
