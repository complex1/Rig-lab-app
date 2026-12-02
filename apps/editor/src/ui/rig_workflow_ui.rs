use super::*;
use crate::rigging;
use workspace::{Page, Workspace};

#[derive(Default)]
pub(super) struct RiggingUi {
    pub allowed_node: Option<Id>,
    pub source_binding: Option<Binding>,
    pub replace_weights: Option<(Id, std::collections::BTreeSet<Id>)>,
    pub bone_filter: String,
    pub test_pose: BonePose,
    pub test_drag: Option<(Id, BonePose)>,
}

impl Lab {
    pub(super) fn reset_rigging_for_document(&mut self) {
        self.rigging_ui = Default::default();
        if self.rig_test_active() {
            self.setup = true;
            self.playing = false;
            self.play_clock = None;
        }
    }

    pub(super) fn rig_test_active(&self) -> bool {
        self.workspace.prefs.workspace == Workspace::Rig
            && self.workspace.prefs.page == Page::RigTest
    }

    pub(super) fn rig_setup_summary(&mut self, ui: &mut egui::Ui) {
        let bones = self.document.skeleton.bones.len();
        let bound = self.document.skeleton.bindings.len();
        ui.label(
            RichText::new(format!("{bones} bones · {bound} bound shapes"))
                .small()
                .color(MUTED),
        );
        ui.add_space(6.);
        match self.workspace.prefs.page {
            Page::Rigging => {
                design::section(ui, "Build the rest skeleton");
                design::hint(
                    ui,
                    "Draw a root from head to tip. Keep it selected, then draw a child from its tip. Name each bone before binding artwork.",
                );
                ui.horizontal_wrapped(|ui| {
                    if design::button(
                        ui,
                        design::Icon::Bone,
                        "Draw a bone",
                        self.tool == Tool::Bone,
                    )
                    .clicked()
                    {
                        self.choose_tool(Tool::Bone);
                    }
                    if ui
                        .add_enabled(bones > 0, egui::Button::new("Next: Bind artwork"))
                        .clicked()
                    {
                        self.navigate(Workspace::Rig, Page::Properties, true);
                        self.rig_tab = false;
                    }
                });
                if bones == 0 {
                    design::hint(
                        ui,
                        "The first bone is a root. Select it to create a connected child; hold Alt to start another root.",
                    );
                }
            }
            Page::Properties => {
                design::section(ui, "Attach the artwork");
                design::hint(
                    ui,
                    "Choose one vector shape in Layers. Use rigid binding for a cutout part, or weighted binding for a flexible shape.",
                );
                if ui
                    .add_enabled(bound > 0, egui::Button::new("Next: Test the bend"))
                    .clicked()
                {
                    self.navigate(Workspace::Rig, Page::RigTest, true);
                }
            }
            _ => {}
        }
        ui.separator();
    }

    pub(super) fn rig_binding_panel(&mut self, ui: &mut egui::Ui) {
        self.rig_setup_summary(ui);
        let Some(node) = self
            .selected
            .and_then(|id| self.document.root.find(id))
            .cloned()
        else {
            design::hint(
                ui,
                "Select the artwork to bind in Layers. Bone selection and artwork selection are independent.",
            );
            return;
        };
        ui.label(RichText::new(&node.name).strong())
            .on_hover_text(&node.name);
        if let Some(problem) = rigging::binding_problem(&self.document, Some(node.id)) {
            design::hint(ui, &problem);
            if self.document.skeleton.bones.is_empty() && ui.button("Go to Skeleton").clicked() {
                self.navigate(Workspace::Rig, Page::Rigging, true);
            }
            if !matches!(node.content, Content::Path { .. })
                || self.document.skeleton.bones.is_empty()
            {
                return;
            }
        }
        if !self.document.effective_visible(node.id) {
            ui.label(
                RichText::new(
                    "Hidden artwork: enable its eye and its parents’ eyes to inspect the result.",
                )
                .small()
                .color(design::AMBER),
            );
        }
        if !self.setup {
            design::hint(
                ui,
                "Binding changes the rest setup. Switch to Setup before attaching or correcting artwork.",
            );
            if ui.button("Switch to Setup").clicked() {
                self.setup = true;
                self.playing = false;
            }
        }
        self.binding_inspector(ui, node.id, !self.document.effective_locked(node.id));
    }

    pub(super) fn sync_binding_choices(&mut self, node: Id) {
        let binding = self.document.skeleton.bindings.get(&node).cloned();
        if self.rigging_ui.allowed_node != Some(node) || self.rigging_ui.source_binding != binding {
            self.allowed_bones = rigging::binding_bones(binding.as_ref());
            if binding.is_none()
                && let Some(bone) = self
                    .selected_bone
                    .filter(|id| self.document.skeleton.bones.contains_key(id))
            {
                self.allowed_bones.insert(bone);
            }
            self.rigging_ui.allowed_node = Some(node);
            self.rigging_ui.source_binding = binding;
            self.rigging_ui.replace_weights = None;
            self.rigging_ui.bone_filter.clear();
        }
        self.allowed_bones
            .retain(|id| self.document.skeleton.bones.contains_key(id));
    }

    pub(super) fn binding_bone_picker(&mut self, ui: &mut egui::Ui) {
        ui.label(
            RichText::new("Selected bone / weight display")
                .small()
                .color(MUTED),
        );
        egui::ComboBox::from_id_salt("binding-selected-bone")
            .width(ui.available_width().min(280.))
            .selected_text(
                self.selected_bone
                    .and_then(|id| self.document.skeleton.bones.get(&id))
                    .map_or("Choose a bone", |b| b.name.as_str()),
            )
            .show_ui(ui, |ui| {
                for bone in self.document.skeleton.bones.values() {
                    ui.selectable_value(&mut self.selected_bone, Some(bone.id), &bone.name);
                }
            });
        self.overlays = true;
    }

    pub(super) fn allowed_bones_editor(&mut self, ui: &mut egui::Ui) {
        design::section(ui, "Bones for automatic weights");
        ui.label(
            RichText::new(format!(
                "{} selected · only these bones can influence the shape",
                self.allowed_bones.len()
            ))
            .small()
            .color(MUTED),
        );
        let before = self.allowed_bones.clone();
        ui.horizontal_wrapped(|ui| {
            if ui
                .add_enabled(
                    self.selected_bone.is_some(),
                    egui::Button::new("Selected only"),
                )
                .clicked()
            {
                self.allowed_bones = self.selected_bone.into_iter().collect();
            }
            if ui
                .add_enabled(
                    self.selected_bone.is_some(),
                    egui::Button::new("Selected branch"),
                )
                .clicked()
            {
                self.allowed_bones = rigging::branch(&self.document, self.selected_bone.unwrap());
            }
            if ui.button("All").clicked() {
                self.allowed_bones = self.document.skeleton.bones.keys().copied().collect();
            }
            if ui.button("Clear").clicked() {
                self.allowed_bones.clear();
            }
        });
        ui.add(
            egui::TextEdit::singleline(&mut self.rigging_ui.bone_filter)
                .hint_text("Filter bones…")
                .desired_width(f32::INFINITY),
        );
        let filter = self.rigging_ui.bone_filter.to_lowercase();
        let bones: Vec<_> = self
            .document
            .skeleton
            .bones
            .values()
            .filter(|b| b.name.to_lowercase().contains(&filter))
            .cloned()
            .collect();
        egui::ScrollArea::vertical()
            .id_salt("allowed-bones-list")
            .max_height(140.)
            .show(ui, |ui| {
                if bones.is_empty() {
                    design::hint(ui, "No bone names match this filter.");
                }
                for bone in bones {
                    let mut checked = self.allowed_bones.contains(&bone.id);
                    if ui.checkbox(&mut checked, &bone.name).changed() {
                        if checked {
                            self.allowed_bones.insert(bone.id);
                        } else {
                            self.allowed_bones.remove(&bone.id);
                        }
                    }
                }
            });
        if before != self.allowed_bones {
            self.rigging_ui.replace_weights = None;
        }
        if self.allowed_bones.is_empty() {
            design::hint(
                ui,
                "Choose at least one bone. For an arm, select its upper bone and choose Selected branch.",
            );
        }
    }

    pub(super) fn apply_auto_binding(&mut self, node: Id) -> bool {
        if !self.setup || self.rig_test_active() {
            self.message = "Return to Binding in Setup before applying weights.".into();
            return false;
        }
        if let Some(problem) = rigging::binding_problem(&self.document, Some(node)) {
            self.message = problem;
            return false;
        }
        match self
            .document
            .auto_binding(node, self.allowed_bones.iter().copied().collect())
        {
            Ok(binding) => {
                self.history.commit();
                if self.edit(
                    "Auto weights",
                    Edit::SetSkinBinding {
                        node,
                        binding: Some(binding),
                    },
                ) {
                    self.weights = true;
                    self.tool = Tool::Weight;
                    self.overlays = true;
                    self.rigging_ui.replace_weights = None;
                    self.message="Applied weights. Choose a bone to inspect its colors, or open Test pose to check the bend.".into();
                    true
                } else {
                    false
                }
            }
            Err(e) => {
                self.message = format!("Could not bind artwork: {e:#}");
                false
            }
        }
    }

    pub(super) fn rig_test_panel(&mut self, ui: &mut egui::Ui) {
        design::section(ui, "Test the binding");
        ui.label(
            RichText::new("TEMPORARY PREVIEW · NO KEYS")
                .small()
                .color(design::AMBER),
        );
        design::hint(
            ui,
            "Drag a bone tip or change its angle below. This checks direct FK skinning on rest artwork. Your animation and project remain unchanged.",
        );
        if self.document.skeleton.bones.is_empty() {
            design::hint(ui, "Create a skeleton before testing a bend.");
            if ui.button("Build the skeleton").clicked() {
                self.navigate(Workspace::Rig, Page::Rigging, true);
            }
            return;
        }
        if self.document.skeleton.bindings.is_empty() {
            design::hint(
                ui,
                "No artwork is bound yet. Bones can move in this preview, but artwork will stay in place.",
            );
        }
        self.binding_bone_picker(ui);
        if let Some(bone) = self
            .selected_bone
            .and_then(|id| self.document.skeleton.bones.get(&id))
            .cloned()
        {
            let mut degrees = self
                .rigging_ui
                .test_pose
                .get(&bone.id)
                .copied()
                .unwrap_or(0.)
                .to_degrees();
            let [min, max] = bone
                .limits
                .unwrap_or([-std::f64::consts::PI, std::f64::consts::PI]);
            if ui
                .add(
                    egui::Slider::new(&mut degrees, min.to_degrees()..=max.to_degrees())
                        .text("Test angle")
                        .suffix("°"),
                )
                .changed()
            {
                self.rigging_ui
                    .test_pose
                    .insert(bone.id, degrees.to_radians());
            }
            ui.horizontal_wrapped(|ui| {
                for (label, angle) in [("−30°", -30_f64), ("Rest", 0.), ("+30°", 30.)] {
                    if ui.button(label).clicked() {
                        self.rigging_ui
                            .test_pose
                            .insert(bone.id, bone.clamped(angle.to_radians()));
                    }
                }
            });
            let mut count = 0;
            for binding in self.document.skeleton.bindings.values() {
                count += usize::from(rigging::binding_bones(Some(binding)).contains(&bone.id));
            }
            design::hint(
                ui,
                &format!(
                    "{} directly influences {count} bound shapes. Parent rotation also moves child bones.",
                    bone.name
                ),
            );
        }
        if ui.button("Reset all test angles").clicked() {
            self.rigging_ui.test_pose.clear();
            self.rigging_ui.test_drag = None;
        }
        ui.separator();
        design::section(ui, "Inspect the joint");
        for text in [
            "Bend both ways and check the elbow or knee silhouette.",
            "Rigid parts should follow one bone. Flexible shapes should bend without a sharp pinch.",
            "Return to Binding to adjust allowed bones or individual point weights.",
        ] {
            design::hint(ui, text);
        }
        ui.horizontal_wrapped(|ui| {
            if ui.button("Adjust binding").clicked() {
                self.navigate(Workspace::Rig, Page::Properties, true);
                self.rig_tab = false;
                self.tool = Tool::Weight;
                self.weights = true;
            }
            if design::button(ui, design::Icon::Key, "Continue to Animate", false).clicked() {
                self.navigate(Workspace::Animate, Page::Properties, true);
            }
        });
        egui::CollapsingHeader::new("What this preview includes").show(ui,|ui| {
            design::hint(ui,"Uses rest artwork, its current drawing exposure, authored bindings and bone angle limits. Camera, shot animation, IK targets, actions, correctives and procedural controls are excluded. Review those in Animate after the direct binding is correct.");
            design::hint(ui,"Leaving Test pose discards these angles. Saving, recovery and export use the authored document, never this preview.");
        });
    }

    pub(super) fn rig_test_input(
        &mut self,
        ui: &egui::Ui,
        response: &egui::Response,
        to_screen: impl Fn(Point) -> Pos2,
        from_screen: impl Fn(Pos2) -> Point,
    ) -> Result<()> {
        let frames = self.document.skeleton.frames(&self.rigging_ui.test_pose)?;
        let pan = ui.input(|i| {
            i.pointer.button_down(egui::PointerButton::Middle) || i.key_down(egui::Key::Space)
        });
        if response.drag_started()
            && !pan
            && let Some(pointer) = response.interact_pointer_pos()
        {
            let pointer = ui.input(|i| i.pointer.press_origin()).unwrap_or(pointer);
            let hit = frames
                .iter()
                .filter_map(|(id, m)| {
                    let distance =
                        to_screen(*m * Point::new(self.document.skeleton.bones[id].length, 0.))
                            .distance(pointer);
                    (distance < 18.).then_some((*id, distance))
                })
                .min_by(|a, b| a.1.total_cmp(&b.1));
            if let Some((id, _)) = hit {
                self.selected_bone = Some(id);
                self.rigging_ui.test_drag = Some((id, self.rigging_ui.test_pose.clone()));
            }
        }
        if response.dragged() {
            if pan {
                self.pan += ui.input(|i| i.pointer.delta());
            } else if let Some((id, _)) = &self.rigging_ui.test_drag
                && let Some(pointer) = response.interact_pointer_pos()
            {
                let bone = &self.document.skeleton.bones[id];
                let local = frames[id].inverse() * from_screen(pointer);
                let old = self.rigging_ui.test_pose.get(id).copied().unwrap_or(0.);
                self.rigging_ui
                    .test_pose
                    .insert(*id, bone.clamped(old + local.y.atan2(local.x)));
            }
        }
        if response.drag_stopped() {
            self.rigging_ui.test_drag = None;
        }
        if response.clicked()
            && let Some(pointer) = response.interact_pointer_pos()
            && let Some((id, _)) = frames
                .iter()
                .filter_map(|(id, m)| {
                    let a = to_screen(*m * Point::ZERO);
                    let b = to_screen(*m * Point::new(self.document.skeleton.bones[id].length, 0.));
                    let ab = b - a;
                    let t = ((pointer - a).dot(ab) / ab.length_sq().max(1.)).clamp(0., 1.);
                    let distance = (a + ab * t).distance(pointer);
                    (distance < 12.).then_some((*id, distance))
                })
                .min_by(|a, b| a.1.total_cmp(&b.1))
        {
            self.selected_bone = Some(id);
        }
        Ok(())
    }

    pub(super) fn reset_keyed_pose(&mut self) {
        self.history.commit();
        self.playing = false;
        self.play_clock = None;
        let changed = self.edit(
            "Reset pose",
            Edit::SetBonePose(rigging::zero_pose(&self.document)),
        );
        if changed {
            self.message="Reset bone angle keys at this frame. Enabled IK, actions or other drivers may still affect the solved pose.".into();
        }
    }

    pub(super) fn assign_point_to_selected_bone(&mut self, node: Id, point: Id) -> bool {
        let Some(bone) = self.selected_bone else {
            return false;
        };
        if !self.setup
            || self.rig_test_active()
            || rigging::binding_problem(&self.document, Some(node)).is_some()
            || !matches!(self.document.skeleton.bindings.get(&node), Some(Binding::Weighted{allowed,..}) if allowed.contains(&bone))
        {
            self.message = "Choose a bone in this shape’s applied allowed set, in Setup, before assigning a point.".into();
            return false;
        }
        self.history.commit();
        self.edit(
            "Point binding",
            Edit::SetPointWeights {
                node,
                point,
                weights: vec![Influence { bone, weight: 1. }],
                follow_handles: self.follow_weight_handles,
            },
        )
    }

    pub(crate) fn configure_rig_step(&mut self, step: &str, angle: Option<f64>) -> Result<()> {
        let page = match step {
            "skeleton" => Page::Rigging,
            "binding" => Page::Properties,
            "test" => Page::RigTest,
            _ => anyhow::bail!("Rig step must be skeleton, binding, or test"),
        };
        self.navigate(Workspace::Rig, page, true);
        if page == Page::Properties {
            self.rig_tab = false;
        }
        if let Some(angle) = angle {
            ensure!(
                page == Page::RigTest && angle.is_finite() && (-180. ..=180.).contains(&angle),
                "Test angle needs --rig-step test and −180…180 degrees"
            );
            let bone = self
                .selected_bone
                .and_then(|id| self.document.skeleton.bones.get(&id))
                .context("Create a bone before setting a test angle")?;
            self.rigging_ui
                .test_pose
                .insert(bone.id, bone.clamped(angle.to_radians()));
        }
        Ok(())
    }
}
