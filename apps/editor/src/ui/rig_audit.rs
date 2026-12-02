use super::*;
use workspace::{Page, Workspace};

impl Lab {
    pub(crate) fn audit_rigging(&mut self) -> Result<serde_json::Value> {
        let original = (
            self.document.clone(),
            std::mem::take(&mut self.history),
            self.selected,
            self.selected_bone,
            self.selected_point,
            self.setup,
            self.frame,
            self.tool,
            self.rig_tab,
            self.auto_key,
            self.overlays,
            self.weights,
            self.workspace.prefs.clone(),
            std::mem::take(&mut self.rigging_ui),
            self.allowed_bones.clone(),
            self.message.clone(),
        );
        let result = (|| -> Result<serde_json::Value> {
            self.document = Document::new("Rig workflow audit", 640, 480)?;
            self.history = History::default();
            self.setup = true;
            self.frame = 0.;
            self.auto_key = true;
            self.navigate(Workspace::Rig, Page::Rigging, true);
            let root = self.document.root.id;
            ensure!(
                self.edit(
                    "Draw arm",
                    Edit::Art(Box::new(ArtEdit::Draw {
                        parent: root,
                        name: "Arm".into(),
                        shape: DrawingShape::Rectangle {
                            from: [100., 100.],
                            to: [260., 140.]
                        },
                        fill: Some(Paint::Solid([0.2, 0.8, 0.7, 1.])),
                        outline: None,
                        style: None,
                    }))
                ),
                "Could not create audit artwork"
            );
            let shape = self.document.root.children()?[0].id;
            let upper = self.document.ids.next;
            ensure!(
                self.edit(
                    "Upper",
                    Edit::CreateBone {
                        parent: None,
                        head: [100., 120.],
                        tip: [180., 120.],
                        name: "Upper arm".into()
                    }
                ),
                "Root creation failed"
            );
            let lower = self.document.ids.next;
            ensure!(
                self.edit(
                    "Lower",
                    Edit::CreateBone {
                        parent: Some(upper),
                        head: [180., 120.],
                        tip: [260., 120.],
                        name: "Forearm".into()
                    }
                ),
                "Child creation failed"
            );
            let other = self.document.ids.next;
            ensure!(
                self.edit(
                    "Other",
                    Edit::CreateBone {
                        parent: None,
                        head: [350., 200.],
                        tip: [400., 200.],
                        name: "Unrelated".into()
                    }
                ),
                "Other bone failed"
            );
            ensure!(
                self.edit(
                    "Other shape",
                    Edit::Art(Box::new(ArtEdit::Draw {
                        parent: root,
                        name: "Other artwork".into(),
                        shape: DrawingShape::Rectangle {
                            from: [350., 180.],
                            to: [400., 220.]
                        },
                        fill: Some(Paint::Solid([0.6, 0.3, 0.2, 1.])),
                        outline: None,
                        style: None,
                    }))
                ),
                "Could not create second shape"
            );
            let other_shape = self.document.root.children()?.last().unwrap().id;
            ensure!(
                self.edit(
                    "Other binding",
                    Edit::SetSkinBinding {
                        node: other_shape,
                        binding: Some(Binding::Rigid(other))
                    }
                ),
                "Other binding failed"
            );
            self.history = History::default();
            self.selected = Some(shape);
            self.selected_bone = Some(upper);
            self.navigate(Workspace::Rig, Page::Properties, true);
            let mut cases = Vec::new();
            let mut passed =
                |name: &str| cases.push(serde_json::json!({"case":name,"passed":true}));

            self.sync_binding_choices(shape);
            ensure!(
                self.allowed_bones == std::collections::BTreeSet::from([upper]),
                "New shape inherited all skeleton bones"
            );
            self.allowed_bones.clear();
            let before = self.document.clone();
            ensure!(
                !self.apply_auto_binding(shape)
                    && self.document == before
                    && !self.history.is_dirty(),
                "Empty allowed set mutated document"
            );
            passed("empty-allowed-set-rejected-without-mutation");
            self.allowed_bones = crate::rigging::branch(&self.document, upper);
            ensure!(
                !self.allowed_bones.contains(&other),
                "Branch includes unrelated bone"
            );
            ensure!(
                self.apply_auto_binding(shape) && self.history.undo_len() == 1,
                "Binding was not one edit"
            );
            let bound = self.document.clone();
            self.undo(false);
            ensure!(
                self.document == before,
                "Binding undo did not restore source"
            );
            self.undo(true);
            ensure!(self.document == bound, "Binding redo mismatch");
            passed("branch-binding-one-undo-and-exact-redo");

            self.sync_binding_choices(shape);
            self.allowed_bones = std::collections::BTreeSet::from([lower]);
            self.sync_binding_choices(other_shape);
            ensure!(
                self.allowed_bones == std::collections::BTreeSet::from([other]),
                "A shape inherited another shape’s draft allowed bones"
            );
            self.sync_binding_choices(shape);
            ensure!(
                self.allowed_bones == std::collections::BTreeSet::from([upper, lower]),
                "Returning to a shape did not load its applied binding"
            );
            let before_inspection = self.document.clone();
            let undo = self.history.undo_len();
            egui::Context::default()
                .run_ui(
                    egui::RawInput {
                        screen_rect: Some(Rect::from_min_size(Pos2::ZERO, Vec2::new(340., 1100.))),
                        ..Default::default()
                    },
                    |ui| {
                        ui.set_max_width(320.);
                        self.rig_binding_panel(ui);
                    },
                )
                .drop_without_applying_deltas();
            ensure!(
                self.document == before_inspection && self.history.undo_len() == undo,
                "Inspecting binding changed authored content"
            );
            passed("binding-drafts-follow-shape-and-inspection-does-not-author-edits");

            self.sync_binding_choices(shape);
            ensure!(
                self.allowed_bones == std::collections::BTreeSet::from([upper, lower]),
                "Applied choices not restored"
            );
            let first_binding = self.document.skeleton.bindings[&shape].clone();
            self.allowed_bones = std::collections::BTreeSet::from([other]);
            self.rigging_ui.replace_weights = Some((shape, self.allowed_bones.clone()));
            ensure!(
                self.document.skeleton.bindings[&shape] == first_binding,
                "Preparing replacement changed weights"
            );
            self.rigging_ui.replace_weights = None;
            self.allowed_bones = std::collections::BTreeSet::from([upper, lower]);
            passed("weight-replacement-is-staged-before-applying");

            let Content::Path { geometry, .. } = self.document.root.find(shape).unwrap().content
            else {
                unreachable!()
            };
            let point = *self
                .document
                .geometry(geometry)?
                .points
                .keys()
                .next()
                .unwrap();
            self.selected_bone = Some(other);
            let before = self.document.clone();
            let undo = self.history.undo_len();
            ensure!(
                !self.assign_point_to_selected_bone(shape, point)
                    && self.document == before
                    && self.history.undo_len() == undo,
                "Disallowed bone changed a point"
            );
            self.selected_bone = Some(lower);
            ensure!(
                self.assign_point_to_selected_bone(shape, point),
                "Allowed assignment failed"
            );
            self.undo(false);
            ensure!(self.document == before, "Point assignment undo mismatch");
            passed("point-assignment-respects-applied-allowed-bones");

            self.document.root.locked = true;
            let before = self.document.clone();
            ensure!(
                !self.apply_auto_binding(shape) && self.document == before,
                "Locked ancestor allowed rebinding"
            );
            self.document.root.locked = false;
            passed("locked-ancestor-keeps-binding-unchanged");

            self.history = History::default();
            self.navigate(Workspace::Rig, Page::RigTest, true);
            let before = self.document.clone();
            let undo = self.history.undo_len();
            // Exercise the same egui pointer path used by the real canvas.
            for cancel in [false, true] {
                self.rigging_ui.test_pose.clear();
                self.rigging_ui.test_drag = None;
                let context = egui::Context::default();
                let mut time = 0.;
                let mut tick = |lab: &mut Lab, events: Vec<egui::Event>| -> Result<()> {
                    time += 0.02;
                    let mut result = Ok(());
                    context
                        .run_ui(
                            egui::RawInput {
                                screen_rect: Some(Rect::from_min_size(
                                    Pos2::ZERO,
                                    Vec2::new(640., 480.),
                                )),
                                time: Some(time),
                                events,
                                ..Default::default()
                            },
                            |root_ui| {
                                lab.shortcuts(root_ui.ctx());
                                egui::CentralPanel::default().show(root_ui, |ui| {
                                    let response = ui.allocate_rect(
                                        Rect::from_min_size(Pos2::ZERO, Vec2::new(640., 480.)),
                                        Sense::click_and_drag(),
                                    );
                                    result = lab.rig_test_input(
                                        ui,
                                        &response,
                                        |p| Pos2::new(p.x as f32, p.y as f32),
                                        |p| Point::new(p.x as f64, p.y as f64),
                                    );
                                });
                            },
                        )
                        .drop_without_applying_deltas();
                    result
                };
                let start = Pos2::new(260., 120.);
                let end = Pos2::new(180., 200.);
                tick(self, vec![])?;
                tick(
                    self,
                    vec![
                        egui::Event::PointerMoved(start),
                        egui::Event::PointerButton {
                            pos: start,
                            button: egui::PointerButton::Primary,
                            pressed: true,
                            modifiers: Default::default(),
                        },
                    ],
                )?;
                tick(self, vec![egui::Event::PointerMoved(Pos2::new(235., 160.))])?;
                tick(self, vec![egui::Event::PointerMoved(end)])?;
                if cancel {
                    tick(
                        self,
                        vec![egui::Event::Key {
                            key: egui::Key::Escape,
                            physical_key: None,
                            pressed: true,
                            repeat: false,
                            modifiers: Default::default(),
                        }],
                    )?;
                }
                tick(
                    self,
                    vec![egui::Event::PointerButton {
                        pos: end,
                        button: egui::PointerButton::Primary,
                        pressed: false,
                        modifiers: Default::default(),
                    }],
                )?;
                let angle = self.rigging_ui.test_pose.get(&lower).copied().unwrap_or(0.);
                ensure!(
                    (angle
                        - if cancel {
                            0.
                        } else {
                            std::f64::consts::FRAC_PI_2
                        })
                    .abs()
                        < 1e-8,
                    "Test drag/cancel angle mismatch: {angle}"
                );
                ensure!(
                    self.document == before
                        && self.history.undo_len() == undo
                        && !self.history.is_dirty(),
                    "Test drag changed project"
                );
                passed(if cancel {
                    "test-tip-drag-escape-restores-preview"
                } else {
                    "test-tip-drag-is-temporary"
                });
            }
            self.rigging_ui.test_pose.insert(lower, 0.8);
            ensure!(
                !self.edit("Blocked", Edit::RenameProject("Wrong".into()))
                    && self.document == before,
                "Authored edit leaked into test view"
            );
            let base =
                crate::rigging::test_frame(&self.document, FrameTime::frame(0), &BonePose::new())?;
            let bent = crate::rigging::test_frame(
                &self.document,
                FrameTime::frame(0),
                &self.rigging_ui.test_pose,
            )?;
            let a = render::cpu(
                &render::evaluate_evaluated(&self.document, &base, Pose::default(), false)?,
                640,
                480,
                Affine::IDENTITY,
            )?;
            let b = render::cpu(
                &render::evaluate_evaluated(&self.document, &bent, Pose::default(), false)?,
                640,
                480,
                Affine::IDENTITY,
            )?;
            ensure!(
                a.data_as_u8_slice() != b.data_as_u8_slice(),
                "Test bend did not change rendered pixels"
            );
            let package = self
                .smoke_path
                .as_ref()
                .context("Audit needs smoke path")?
                .with_extension("rig-test.riglab");
            project_io::save(&package, &self.document)?;
            ensure!(
                project_io::load(&package)?.document == before,
                "Saving during preview retained test pose"
            );
            let recovery =
                project_io::RecoveryStore::new(&package.with_extension("rig-test-recovery"))?;
            recovery.checkpoint(&self.document, None, self.history.revision())?;
            drop(recovery);
            let recovery =
                project_io::RecoveryStore::new(&package.with_extension("rig-test-recovery"))?;
            let candidate = recovery
                .scan()?
                .candidates
                .into_iter()
                .next()
                .context("Checkpoint was not recoverable after ending its session")?;
            ensure!(
                project_io::load(&candidate.path)?.document == before,
                "Recovery retained test pose"
            );
            passed("test-render-differs-but-package-and-recovery-stay-authored");
            self.setup = false; // The newly activated tab may have last been in Animate.
            self.reset_rigging_for_document();
            ensure!(
                self.setup && self.rigging_ui.test_pose.is_empty() && self.document == before,
                "Project activation retained a test angle or allowed playback in Test pose"
            );
            passed("project-change-clears-test-angles-and-keeps-preview-mode-consistent");
            self.navigate(Workspace::Rig, Page::Properties, true);
            ensure!(
                self.rigging_ui.test_pose.is_empty() && self.document == before,
                "Leaving test retained preview or modified project"
            );
            passed("leaving-test-discards-temporary-angles");

            self.navigate(Workspace::Animate, Page::Properties, true);
            self.frame = 8.;
            self.auto_key = true;
            ensure!(
                self.edit(
                    "Pose",
                    Edit::SetBonePose(BonePose::from([(upper, 0.4), (lower, -0.7)]))
                ),
                "Could not key pose"
            );
            let posed = self.document.clone();
            let undo = self.history.undo_len();
            self.reset_keyed_pose();
            let frame = self.document.evaluate_frame(FrameTime::frame(8))?;
            ensure!(
                frame.pose.values().all(|a| a.abs() < 1e-12) && self.history.undo_len() == undo + 1,
                "Reset did not zero keyed pose in one edit"
            );
            self.undo(false);
            ensure!(self.document == posed, "Reset undo did not restore keys");
            passed("reset-keyed-pose-writes-zero-values-and-undo-restores");
            self.frame = 9.;
            self.auto_key = false;
            let before = self.document.clone();
            let undo = self.history.undo_len();
            self.reset_keyed_pose();
            ensure!(
                self.document == before && self.history.undo_len() == undo,
                "Auto-key-off reset partially modified channels"
            );
            passed("reset-with-auto-key-off-is-atomic-on-missing-keys");
            Ok(
                serde_json::json!({"application_version":env!("CARGO_PKG_VERSION"),"cases":cases,"synthetic_pointer_and_keyboard":true,"physical_input_tested":false,"schema":self.document.version,"source_file_unchanged":true}),
            )
        })();
        (
            self.document,
            self.history,
            self.selected,
            self.selected_bone,
            self.selected_point,
            self.setup,
            self.frame,
            self.tool,
            self.rig_tab,
            self.auto_key,
            self.overlays,
            self.weights,
            self.workspace.prefs,
            self.rigging_ui,
            self.allowed_bones,
            self.message,
        ) = original;
        self.workspace_flags();
        self.refresh_pose();
        result
    }
}
