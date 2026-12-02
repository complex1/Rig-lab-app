use super::*;

use crate::sequence::{self, ExportSummary};

use std::{
    collections::BTreeSet,
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
};

pub(super) struct ExportJob {
    pub cancel: Arc<AtomicBool>,
    pub receiver: Receiver<ExportEvent>,
    pub completed: u32,
    pub total: u32,
    pub record: crate::delivery::Record,
}

pub(super) enum ExportEvent {
    Progress(u32, u32),
    Done(Result<ExportSummary>),
}

#[derive(Clone, Copy)]
pub(super) struct KeyDrag {
    pub origin: f32,
    pub delta: i64,
    pub duplicate: bool,
}

impl Lab {
    pub(super) fn refresh_pose(&mut self) {
        let shot = &self.document.animation.shot;

        self.frame = self
            .frame
            .round()
            .clamp(shot.start as f64, (shot.end - 1) as f64);

        match self
            .document
            .evaluate_frame(FrameTime::frame(self.frame as u32))
        {
            Ok(frame) => self.bone_pose = frame.pose,
            Err(e) => self.message = format!("{e:#}"),
        }
    }

    pub(super) fn frame_shortcuts(&mut self, ctx: &egui::Context) {
        if self.setup || ctx.text_edit_focused() {
            return;
        }
        let (left, right, home, end, shift) = ctx.input(|i| {
            (
                i.key_pressed(egui::Key::ArrowLeft),
                i.key_pressed(egui::Key::ArrowRight),
                i.key_pressed(egui::Key::Home),
                i.key_pressed(egui::Key::End),
                i.modifiers.shift,
            )
        });
        let shot = self.document.animation.shot.clone();
        let step = if shift { 10 } else { 1 };
        if left {
            self.seek((self.frame as u32).saturating_sub(step).max(shot.start));
        }
        if right {
            self.seek((self.frame as u32 + step).min(shot.end - 1));
        }
        if home {
            self.seek(shot.start);
        }
        if end {
            self.seek(shot.end - 1);
        }
    }
    pub(super) fn seek(&mut self, frame: u32) {
        self.cancel_mesh_gesture();
        self.finish_transform();
        self.history.commit();

        self.playing = false;

        self.play_clock = None;

        self.frame = frame as f64;

        self.refresh_pose();
        self.sync_exposure_destination();
        if self.art.sheet.open {
            self.art.sheet.scroll_frame = Some(frame);
        }
    }

    pub(super) fn animation_timeline(&mut self, ui: &mut egui::Ui) {
        let shot = self.document.animation.shot.clone();
        let available = ui.available_height();
        let maximum = (available - 180.).clamp(210., 480.);
        let preferred = if self.show_graph {
            420_f32.min(available * 0.55)
        } else {
            self.workspace.prefs.timeline_height
        };
        let panel = egui::Panel::bottom((
            "timeline",
            self.workspace.layout_epoch,
            self.show_graph,
            self.art.sheet.open,
        ))
        .default_size(preferred.clamp(210., maximum))
        .size_range(210. ..=maximum)
        .resizable(true)
        .frame(egui::Frame::new().inner_margin(10).fill(design::PANEL))
        .show(ui, |ui| {
            self.timeline_header(ui, &shot);
            if self.art.character.clips && !self.action_open() {
                self.action_clips_timeline(ui, &shot);
                return;
            }
            if self.art.sheet.open {
                self.sheet_actions(ui);
                ui.separator();
                self.exposure_sheet(ui);
            } else {
                self.timeline_actions(ui);
                if self.show_graph {
                    self.graph_editor(ui);
                } else {
                    self.grouped_keyframes(ui);
                }
            }
        });
        if !self.show_graph {
            self.workspace.prefs.timeline_height = panel.response.rect.height().clamp(210., 480.);
        }
        if let Some(pos) = ui
            .input(|i| i.pointer.press_origin())
            .filter(|_| ui.input(|i| i.pointer.any_pressed()))
        {
            self.timeline_ui.focused = !self.art.sheet.open && panel.response.rect.contains(pos);
            if self.art.sheet.open {
                self.art.sheet.focused = panel.response.rect.contains(pos);
            }
        }
    }

    pub(super) fn change_keys(&mut self, operation: KeyOperation) -> bool {
        if self.selected_keys.is_empty() || matches!(operation, KeyOperation::Move(0)) {
            return false;
        }
        if let KeyOperation::Move(delta) | KeyOperation::Duplicate(delta) = operation
            && let Some(problem) = crate::timeline::retime_problem(
                &self.document,
                &self.selected_keys,
                delta,
                matches!(operation, KeyOperation::Duplicate(_)),
            )
        {
            self.message = format!("Key edit failed: {problem}");
            return false;
        }
        for track in self
            .document
            .animation
            .tracks
            .values()
            .filter(|t| t.keys.iter().any(|k| self.selected_keys.contains(&k.id)))
        {
            if let Some(problem) = crate::timeline::track_problem(&self.document, track) {
                self.message = format!("Key edit failed: {problem}");
                return false;
            }
        }
        self.history.commit();
        let duplicate = matches!(operation, KeyOperation::Duplicate(_));
        let before: BTreeSet<_> = self
            .document
            .animation
            .tracks
            .values()
            .flat_map(|t| t.keys.iter().map(|k| k.id))
            .collect();
        let changed = self.edit(
            "Edit keyframes",
            Edit::EditAnimationKeys {
                ids: self.selected_keys.clone(),
                operation,
            },
        );
        let present: BTreeSet<_> = self
            .document
            .animation
            .tracks
            .values()
            .flat_map(|t| t.keys.iter().map(|k| k.id))
            .collect();
        if changed && duplicate {
            self.selected_keys = present.difference(&before).copied().collect();
        } else {
            self.selected_keys.retain(|id| present.contains(id));
        }
        if self
            .active_track
            .is_some_and(|id| !self.document.animation.tracks.contains_key(&id))
        {
            self.active_track = None;
            self.timeline_ui.graph_segment = None;
        }
        if changed {
            self.playing = false;
            self.play_clock = None;
            self.message = format!(
                "Updated keyframes · {} selected. Undo restores the previous timing.",
                self.selected_keys.len()
            );
        }
        self.refresh_pose();
        changed
    }

    pub(super) fn animation_inspector(&mut self, ui: &mut egui::Ui) {
        ui.label(RichText::new("TIMELINE CHANNEL").small().color(ACCENT));

        if let Some(node) = self
            .selected
            .and_then(|id| self.document.root.find(id))
            .cloned()
        {
            egui::CollapsingHeader::new("Add layer channel").show(ui, |ui| {
                let mut targets = vec![
                    Channel::LayerPosition(node.id),
                    Channel::LayerRotation(node.id),
                    Channel::LayerScale(node.id),
                    Channel::LayerVisible(node.id),
                ];

                if matches!(node.content, Content::Group { .. }) {
                    targets.push(Channel::GroupOpacity(node.id));
                }

                if matches!(
                    node.content,
                    Content::Path {
                        fill: Some(Paint::Solid(_)),
                        ..
                    }
                ) {
                    targets.push(Channel::FillColor(node.id));
                }

                if self.document.controls.switches.contains_key(&node.id) {
                    targets.push(Channel::SwitchChild(node.id));
                }
                if let Some((selected, point)) = self.selected_point
                    && selected == node.id
                {
                    targets.push(Channel::PointOffset {
                        node: node.id,
                        point,
                    });
                }
                for target in targets {
                    if ui.button(target.label(&self.document)).clicked() {
                        if let Some(track) = self.document.animation.track(&target) {
                            self.active_track = Some(track.id);
                            continue;
                        }

                        let value = self.document.base_value(&target).unwrap();

                        self.history.commit();

                        self.edit(
                            "Add animation channel",
                            Edit::SetAnimationKey {
                                target: target.clone(),
                                frame: self.frame as u32,
                                value,
                                interpolation: Interpolation::Smooth,
                            },
                        );

                        self.active_track = self.document.animation.track(&target).map(|t| t.id);
                    }
                }
            });
        }

        let Some(track) = self
            .active_track
            .and_then(|id| self.document.animation.tracks.get(&id))
            .cloned()
        else {
            ui.label(
                RichText::new("Select a timeline row to edit its animated value.")
                    .small()
                    .color(MUTED),
            );

            return;
        };

        ui.label(track.target.label(&self.document));
        if self.document.controls.clips.values().any(|clip| {
            clip.enabled
                && self.frame >= clip.start as f64
                && self.frame < clip.end as f64
                && self
                    .document
                    .controls
                    .actions
                    .get(&clip.action)
                    .is_some_and(|a| a.tracks.values().any(|t| t.target == track.target))
        }) {
            ui.label(
                RichText::new("An active action clip also drives this channel.")
                    .small()
                    .color(ACCENT),
            );
        }

        let mut value = track.sample(FrameTime::frame(self.frame as u32)).unwrap();

        if ui.button("+ Key channel here").clicked() {
            self.history.commit();

            self.edit(
                "Insert key",
                Edit::SetAnimationKey {
                    target: track.target.clone(),
                    frame: self.frame as u32,
                    value: value.clone(),
                    interpolation: self.key_interpolation,
                },
            );
        }

        let can_edit = self.auto_key || track.keys.iter().any(|k| k.frame == self.frame as u32);

        ui.add_enabled_ui(can_edit, |ui| {
            let mut responses = Vec::new();

            match &mut value {
                AnimValue::Angle(a) => {
                    let mut degrees = a.to_degrees();

                    responses
                        .push(ui.add(egui::DragValue::new(&mut degrees).suffix("°").speed(0.5)));

                    *a = degrees.to_radians();
                }

                AnimValue::Vector(v) => {
                    ui.horizontal(|ui| {
                        responses
                            .push(ui.add(egui::DragValue::new(&mut v[0]).prefix("X ").speed(0.5)));

                        responses
                            .push(ui.add(egui::DragValue::new(&mut v[1]).prefix("Y ").speed(0.5)));
                    });
                }

                AnimValue::Scalar(v) => {
                    let (low, high) = track.target.scalar_limits().unwrap_or((0., 1.));
                    responses.push(ui.add(egui::Slider::new(v, low..=high)));
                }
                AnimValue::Bool(v) => responses.push(ui.checkbox(v, "Visible")),
                AnimValue::Color(v) => responses.push(ui.color_edit_button_rgba_unmultiplied(v)),
                AnimValue::Choice(choice) => {
                    if let Some(group) = track
                        .target
                        .node()
                        .and_then(|id| self.document.root.find(id))
                    {
                        let old = *choice;
                        egui::ComboBox::from_id_salt("switch-channel-choice")
                            .selected_text(
                                choice
                                    .and_then(|id| self.document.root.find(id))
                                    .map_or("None", |n| n.name.as_str()),
                            )
                            .show_ui(ui, |ui| {
                                ui.selectable_value(choice, None, "None");
                                if let Ok(children) = group.children() {
                                    for child in children {
                                        ui.selectable_value(choice, Some(child.id), &child.name);
                                    }
                                }
                            });
                        if old != *choice {
                            self.edit(
                                "Switch key",
                                Edit::SetAnimationKey {
                                    target: track.target.clone(),
                                    frame: self.frame as u32,
                                    value: AnimValue::Choice(*choice),
                                    interpolation: Interpolation::Step,
                                },
                            );
                        }
                    }
                }
            }

            self.control_change(
                &responses,
                "Animate channel",
                Edit::SetAnimationKey {
                    target: track.target.clone(),
                    frame: self.frame as u32,
                    value,
                    interpolation: self.key_interpolation,
                },
            );
        });

        if !can_edit {
            ui.label(
                RichText::new("Insert a key here or turn Auto-key on.")
                    .small()
                    .color(MUTED),
            );
        }

        if matches!(
            track.target,
            Channel::BoneAngle(_) | Channel::LayerRotation(_)
        ) {
            let mut path = track.rotation;

            egui::ComboBox::from_id_salt("rotation-path")
                .selected_text(format!("{path:?} angles"))
                .show_ui(ui, |ui| {
                    ui.selectable_value(&mut path, RotationPath::Unwrapped, "Unwrapped angles");

                    ui.selectable_value(&mut path, RotationPath::Shortest, "Shortest rotation");
                });

            if path != track.rotation {
                self.history.commit();

                self.edit(
                    "Angle interpolation",
                    Edit::SetRotationPath {
                        track: track.id,
                        path,
                    },
                );
            }
        }
    }

    pub(super) fn animation_dialogs(&mut self, ctx: &egui::Context) {
        if self.show_shot {
            egui::Window::new("Shot settings")
                .collapsible(false)
                .resizable(false)
                .anchor(egui::Align2::CENTER_CENTER, Vec2::ZERO)
                .show(ctx, |ui| {
                    ui.horizontal(|ui| {
                        ui.add(
                            egui::DragValue::new(&mut self.shot_draft.start)
                                .prefix("In ")
                                .range(0..=MAX_FRAME - 1),
                        );

                        ui.add(
                            egui::DragValue::new(&mut self.shot_draft.end)
                                .prefix("Out ")
                                .range(1..=MAX_FRAME),
                        );
                    });

                    ui.label(
                        RichText::new("Out is exclusive: 0..120 exports frames 0–119.")
                            .small()
                            .color(MUTED),
                    );

                    ui.horizontal(|ui| {
                        ui.label("FPS");

                        ui.add(
                            egui::DragValue::new(&mut self.shot_draft.fps_num).range(1..=240000),
                        );

                        ui.label("/");

                        ui.add(
                            egui::DragValue::new(&mut self.shot_draft.fps_den).range(1..=100000),
                        );
                    });

                    ui.horizontal(|ui| {
                        ui.add(
                            egui::DragValue::new(&mut self.canvas_draft[0])
                                .prefix("Width ")
                                .range(1..=4096),
                        );

                        ui.add(
                            egui::DragValue::new(&mut self.canvas_draft[1])
                                .prefix("Height ")
                                .range(1..=4096),
                        );
                    });

                    ui.horizontal(|ui| {
                        if ui.button("Apply").clicked() {
                            self.history.commit();

                            self.edit(
                                "Shot settings",
                                Edit::Batch(vec![
                                    Edit::SetShot(self.shot_draft.clone()),
                                    Edit::ResizeCanvas {
                                        width: self.canvas_draft[0],
                                        height: self.canvas_draft[1],
                                    },
                                ]),
                            );

                            if self.document.animation.shot == self.shot_draft
                                && [self.document.width, self.document.height] == self.canvas_draft
                            {
                                self.show_shot = false;

                                self.seek(self.frame as u32);
                            }
                        }

                        if ui.button("Cancel").clicked() {
                            self.show_shot = false;
                        }
                    });
                });
        }

        if self.show_export {
            egui::Window::new("Export image sequence").collapsible(false).resizable(false).anchor(egui::Align2::CENTER_CENTER,Vec2::ZERO).show(ctx,|ui| {

                ui.horizontal(|ui| {
ui.add(egui::DragValue::new(&mut self.export_options.start).prefix("In ").range(0..=MAX_FRAME-1));
ui.add(egui::DragValue::new(&mut self.export_options.end).prefix("Out (exclusive) ").range(1..=MAX_FRAME));
}
);

                ui.horizontal(|ui| {
ui.add(egui::DragValue::new(&mut self.export_options.width).prefix("Width ").range(1..=4096));
ui.add(egui::DragValue::new(&mut self.export_options.height).prefix("Height ").range(1..=4096));
}
);

                super::color_ui::settings(ui, &mut self.export_options.color, "sequence-output");
                ui.checkbox(&mut self.export_options.opaque,"Opaque white background");
ui.checkbox(&mut self.export_options.gpu,"Use GPU renderer");

                ui.label(RichText::new("Artwork fits the output without stretching. A new folder contains the frames and sequence metadata.").small().color(MUTED));

                ui.horizontal(|ui| {
if ui.button("Choose folder and export").clicked() {

                    if let Err(e)=self.export_options.validate() {
self.message=format!("{e:#}");
}

                    else if let Some(parent)=rfd::FileDialog::new().pick_folder() {
if let Err(e)=self.start_export(parent) {self.message=format!("{e:#}");}
self.show_export=false;
}

                }

if ui.button("Cancel").clicked() {
self.show_export=false;
}
}
);

            }
);
        }

        if let Some(job) = &self.export_job {
            egui::Window::new("Rendering image sequence")
                .collapsible(false)
                .resizable(false)
                .show(ctx, |ui| {
                    ui.add(
                        egui::ProgressBar::new(job.completed as f32 / job.total.max(1) as f32)
                            .text(format!("{} / {} frames", job.completed, job.total)),
                    );

                    if ui.button("Cancel export").clicked() {
                        job.cancel.store(true, Ordering::Relaxed);
                    }
                });
        }
    }

    pub(super) fn start_export(&mut self, parent: PathBuf) -> Result<()> {
        ensure!(
            self.export_job.is_none() && self.media_ui.worker.is_none(),
            "A delivery is already rendering"
        );
        self.export_options.validate()?;
        self.history.commit();

        let doc = self.document.clone();

        let options = self.export_options.clone();

        let cancel = Arc::new(AtomicBool::new(false));

        let worker_cancel = cancel.clone();

        let (sender, receiver) = mpsc::channel();

        let directory =
            super::delivery_ui::absolute(&parent)?.join(format!("RigLab-{}", uuid_string()));
        let mut record = self.capture_delivery(options.clone(), crate::delivery::Kind::Images);
        record.output = directory.clone();
        record.start();
        self.delivery.update(record.clone());
        record = self
            .delivery
            .records
            .iter()
            .find(|r| r.id == record.id)
            .unwrap()
            .clone();
        self.delivery.selected = Some(record.id.clone());

        std::thread::spawn(move || {
            let result =
                sequence::export(&doc, &directory, &options, &worker_cancel, |done, total| {
                    let _ = sender.send(ExportEvent::Progress(done, total));
                });

            let _ = sender.send(ExportEvent::Done(result));
        });

        self.export_job = Some(ExportJob {
            cancel,
            receiver,
            completed: 0,
            total: self.export_options.end - self.export_options.start,
            record,
        });
        Ok(())
    }

    pub(super) fn poll_export(&mut self, ctx: &egui::Context) {
        let mut finished = None;

        if let Some(job) = &mut self.export_job {
            loop {
                match job.receiver.try_recv() {
                    Ok(ExportEvent::Progress(done, total)) => {
                        job.completed = done;

                        job.total = total;
                        job.record.completed = done;
                        job.record.message = format!("Rendering {done} / {total} frames");
                    }

                    Ok(ExportEvent::Done(result)) => {
                        finished = Some(result);

                        break;
                    }

                    Err(mpsc::TryRecvError::Disconnected) => {
                        finished = Some(Err(anyhow::anyhow!("Export worker stopped")));

                        break;
                    }

                    Err(mpsc::TryRecvError::Empty) => break,
                }
            }

            ctx.request_repaint_after(Duration::from_millis(50));
        }

        if let Some(job) = &self.export_job {
            self.delivery.update(job.record.clone());
        }
        if let Some(result) = finished {
            let mut job = self.export_job.take().unwrap();
            let outcome = result
                .as_ref()
                .map(|_| ())
                .map_err(|e| anyhow::anyhow!("{e:#}"));
            job.record
                .finish(&outcome, job.cancel.load(Ordering::Relaxed));
            self.delivery.update(job.record);

            self.message = match result {
                Ok(summary) => format!(
                    "Exported {} frames to {}",
                    summary.frames,
                    summary.directory.display()
                ),
                Err(e) => format!("{e:#}"),
            };

            if self.close_after_export {
                self.close_after_export = false;

                self.request(Intent::Close, ctx);
            }
        }
    }
}

fn uuid_string() -> String {
    format!(
        "{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap_or_default()
            .as_nanos()
    )
}
