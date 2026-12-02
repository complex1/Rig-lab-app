use super::*;
use crate::video_io::{self, AnalyzeOptions, ImportVideoOptions};
use std::sync::{
    Arc,
    atomic::{AtomicBool, Ordering},
};
pub(super) struct TrackingUi {
    pub tab: usize,
    pub video: Option<Id>,
    pub draft: Option<Id>,
    pub import: ImportVideoOptions,
    pub(super) range: [u32; 2],
    pub(super) seed: [f64; 2],
    pub(super) radius: u8,
    pub(super) search: u8,
    pub(super) threshold: f64,
    pick_seed: bool,
    pub(super) pick_corner: Option<usize>,
    pub(super) bake_range: [u32; 2],
    pub(super) model: usize,
    pub(super) review_page: usize,
    pub(super) region_size: [f64; 2],
    pub(super) preview: Option<(u64, Id, [u32; 2], Document)>,
    pub(super) rects: std::collections::BTreeMap<String, egui::Rect>,
}
impl TrackingUi {
    pub(super) fn picking_seed(&self) -> bool {
        self.pick_seed || self.pick_corner.is_some()
    }
    pub(super) fn cancel_seed(&mut self) {
        self.pick_seed = false;
        self.pick_corner = None;
    }
    pub fn new(doc: &Document, tab: usize) -> Self {
        let draft = doc.tracking.drafts.keys().next().copied();
        let video = draft
            .map(|id| doc.tracking.drafts[&id].video)
            .or_else(|| doc.tracking.videos.keys().next().copied());
        let (range, seed) = video.map_or(
            ([doc.animation.shot.start, doc.animation.shot.end], [0., 0.]),
            |id| {
                let v = &doc.tracking.videos[&id];
                (
                    [
                        v.start,
                        v.end_frame(&doc.animation.shot).unwrap_or(v.start + 1),
                    ],
                    [v.width as f64 / 2., v.height as f64 / 2.],
                )
            },
        );
        let bake_range = draft.map_or(range, |id| {
            let d = &doc.tracking.drafts[&id];
            [d.samples[0].frame, d.samples.last().unwrap().frame + 1]
        });
        Self {
            tab,
            video,
            draft,
            import: ImportVideoOptions::for_document(doc),
            range,
            seed: draft.map_or(seed, |id| doc.tracking.drafts[&id].seed),
            radius: 8,
            search: 24,
            threshold: 0.85,
            pick_seed: false,
            pick_corner: None,
            bake_range,
            model: 0,
            review_page: 0,
            region_size: [112., 72.],
            preview: None,
            rects: Default::default(),
        }
    }
}
enum VideoResult {
    Import {
        parent: Id,
        start: u32,
        video: DecodedVideo,
    },
    Draft(TrackingDraft),
}
enum VideoEvent {
    Progress(String),
    Done(Result<VideoResult>),
}
pub(super) struct VideoWorker {
    pub cancel: Arc<AtomicBool>,
    origin: String,
    rx: Receiver<VideoEvent>,
    message: String,
    pending: Option<Result<VideoResult>>,
    thread: Option<std::thread::JoinHandle<()>>,
}
impl Drop for VideoWorker {
    fn drop(&mut self) {
        self.cancel.store(true, Ordering::Relaxed);
        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
    }
}
impl Lab {
    pub(super) fn tracking_candidate(&self, draft: Id) -> Result<Document> {
        let mut candidate = self.document.clone();
        History::default().execute(
            &mut candidate,
            "Preview attachment",
            TrackingEdit::Bake {
                draft,
                start: self.tracking_ui.bake_range[0],
                end: self.tracking_ui.bake_range[1],
            }
            .into(),
        )?;
        Ok(candidate)
    }
    pub(super) fn tracking_preview_document(&self) -> Option<Document> {
        let (revision, id, range, doc) = self.tracking_ui.preview.as_ref()?;
        (!self.setup
            && self.tracking_ui.tab == 1
            && self.tracking_ui.review_page == 1
            && self.show_tracking
            && *revision == self.history.revision()
            && self.tracking_ui.draft == Some(*id)
            && *range == self.tracking_ui.bake_range
            && doc.document_id == self.document.document_id)
            .then(|| doc.clone())
    }

    pub(super) fn tracking_edit(&mut self, label: &str, e: TrackingEdit) -> bool {
        self.history.commit();
        self.edit(label, e.into())
    }
    fn tracking_drag(&mut self, label: &str, e: TrackingEdit) {
        if !self.history.in_transaction() {
            self.begin(label);
        }
        self.edit(label, e.into());
    }
    fn set_video_selection(&mut self, id: Id) {
        self.tracking_ui.preview = None;
        self.tracking_ui.pick_corner = None;
        self.history.commit();
        let v = &self.document.tracking.videos[&id];
        self.tracking_ui.video = Some(id);
        self.tracking_ui.range = [
            v.start,
            v.end_frame(&self.document.animation.shot)
                .unwrap_or(v.start + 1),
        ];
        self.tracking_ui.seed = [v.width as f64 / 2., v.height as f64 / 2.];
        self.tracking_ui.pick_seed = false;
    }
    pub(super) fn set_draft_selection(&mut self, id: Id) {
        self.tracking_ui.preview = None;
        self.tracking_ui.pick_corner = None;
        self.history.commit();
        let d = &self.document.tracking.drafts[&id];
        self.tracking_ui.video = Some(d.video);
        self.tracking_ui.draft = Some(id);
        self.tracking_ui.seed = d.seed;
        self.tracking_ui.range = [d.samples[0].frame, d.samples.last().unwrap().frame + 1];
        self.tracking_ui.bake_range = [d.samples[0].frame, d.samples.last().unwrap().frame + 1];
    }
    pub(super) fn tracking_panel(&mut self, ui: &mut egui::Ui) {
        let ctx = ui.ctx().clone();
        self.tracking_ui.rects.clear();

        let old_tab = self.tracking_ui.tab;
        ui.horizontal_wrapped(|ui| {
            ui.selectable_value(&mut self.tracking_ui.tab, 0, "Reference / analyze");
            ui.selectable_value(&mut self.tracking_ui.tab, 1, "Review / bake");
        });
        if old_tab != self.tracking_ui.tab {
            self.tracking_ui.cancel_seed();
        }
        if let Some(worker) = &self.video_worker {
            ui.label(&worker.message);
            if worker.pending.is_some() {
                ui.label("Result ready. Return to its source project to apply it.");
                if ui.button("Discard ready result").clicked() {
                    self.video_worker = None;
                }
            } else if ui.button("Cancel job").clicked() {
                worker.cancel.store(true, Ordering::Relaxed);
            }
        }
        ui.separator();
        ui.scope(|ui| {
            if self.tracking_ui.tab == 0 {
                self.reference_panel(ui);
            } else {
                self.track_review_panel(ui);
            }
        });
        if !ctx.input(|i| i.pointer.any_down())
            && !ctx.egui_wants_keyboard_input()
            && matches!(
                self.history.transaction_label(),
                Some("Reference timing" | "Review point" | "Track settings")
            )
        {
            self.history.commit();
        }
    }
    fn reference_panel(&mut self, ui: &mut egui::Ui) {
        egui::CollapsingHeader::new("Import local reference").id_salt("tracking-import").default_open(self.document.tracking.videos.is_empty()).show(ui, |ui| {
        design::section(ui, "Local video reference");
        ui.label("Import a silent reference segment. Frames are packaged with the project; the original video stays unchanged. Decode up to 240 frames / 64 MB.");
        design::number(
            ui,
            "Source start",
            &mut self.tracking_ui.import.source_in,
            " s",
            0. ..=86400.,
            0.1,
        );
        design::number(
            ui,
            "Duration",
            &mut self.tracking_ui.import.seconds,
            " s",
            0.05..=10.,
            0.1,
        );
        design::advanced(
            ui,
            "reference-decode",
            "Advanced · decode size",
            format!(
                "{}/{} fps · fit {} × {} px",
                self.tracking_ui.import.fps_num,
                self.tracking_ui.import.fps_den,
                self.tracking_ui.import.max_width,
                self.tracking_ui.import.max_height
            ),
            |ui| {
                design::number(
                    ui,
                    "Max. width",
                    &mut self.tracking_ui.import.max_width,
                    " px",
                    32..=1280,
                    1.,
                );
                design::number(
                    ui,
                    "Max. height",
                    &mut self.tracking_ui.import.max_height,
                    " px",
                    32..=720,
                    1.,
                );
            },
        );
        if ui
            .add_enabled(
                self.video_worker.is_none(),
                egui::Button::new("Import video at current frame"),
            )
            .clicked()
            && let Some(path) = rfd::FileDialog::new()
                .add_filter("Video", &["mp4", "mov", "m4v", "mkv", "webm", "avi"])
                .pick_file()
        {
            self.start_video_import(path);
        }
        });
        let videos = self
            .document
            .tracking
            .videos
            .values()
            .map(|v| (v.id, v.name.clone()))
            .collect::<Vec<_>>();
        let previous = self.tracking_ui.video;
        egui::ComboBox::from_id_salt("reference-video")
            .selected_text(
                videos
                    .iter()
                    .find(|v| Some(v.0) == previous)
                    .map_or("Choose reference", |v| v.1.as_str()),
            )
            .show_ui(ui, |ui| {
                for (id, name) in &videos {
                    ui.selectable_value(&mut self.tracking_ui.video, Some(*id), name);
                }
            });
        if self.tracking_ui.video != previous
            && let Some(id) = self.tracking_ui.video
        {
            self.set_video_selection(id);
        }
        let Some(mut v) = self
            .tracking_ui
            .video
            .and_then(|id| self.document.tracking.videos.get(&id))
            .cloned()
        else {
            return;
        };
        ui.label(format!(
            "{} × {} · {} frames · {}/{} fps",
            v.width,
            v.height,
            v.frames.len(),
            v.fps_num,
            v.fps_den
        ));
        let mut changed = false;
        changed |= design::number(
            ui,
            "Timeline start",
            &mut v.start,
            " f",
            0..=MAX_FRAME - 1,
            1.,
        )
        .changed();
        design::advanced(
            ui,
            ("reference-trim", v.id),
            "Advanced · source trim",
            format!("Source frames [{}, {})", v.source_in, v.source_out),
            |ui| {
                changed |= design::number(
                    ui,
                    "Source start",
                    &mut v.source_in,
                    " f",
                    0..=v.frames.len() as u32 - 1,
                    1.,
                )
                .changed();
                changed |= design::number(
                    ui,
                    "Source end (excl.)",
                    &mut v.source_out,
                    " f",
                    1..=v.frames.len() as u32,
                    1.,
                )
                .changed();
            },
        );
        changed |= ui
            .checkbox(&mut v.preview_only, "Reference only (omit in exports)")
            .changed();
        if changed {
            self.tracking_drag("Reference timing", TrackingEdit::UpdateVideo(v.clone()));
        }
        ui.horizontal_wrapped(|ui| {
            if ui.button("Go to start").clicked() {
                self.frame = v.start as f64;
                self.playing = false;
            }
            if ui.button("Select reference layer").clicked() {
                self.selected = Some(v.group);
            }
            if ui.button("Delete reference").clicked() {
                self.history.commit();
                self.edit(
                    "Delete video reference",
                    Edit::DeleteLayer { node: v.group },
                );
            }
        });
        ui.separator();
        design::section(ui, "Motion tracking");
        egui::ComboBox::from_id_salt("tracking-model")
            .selected_text(
                [
                    "Point / translation",
                    "Position / rotation / scale",
                    "Planar surface",
                ][self.tracking_ui.model],
            )
            .show_ui(ui, |ui| {
                for (index, label) in [
                    "Point / translation",
                    "Position / rotation / scale",
                    "Planar surface",
                ]
                .iter()
                .enumerate()
                {
                    ui.selectable_value(&mut self.tracking_ui.model, index, *label);
                }
            });
        ui.label("Choose textured detail in Animate. Analysis runs both ways from the current frame; every sample begins pending review.");
        design::frame_range(ui, "Analysis range", &mut self.tracking_ui.range);
        design::number(
            ui,
            "Seed X",
            &mut self.tracking_ui.seed[0],
            " px",
            0. ..=v.width as f64 - 1.,
            0.25,
        );
        design::number(
            ui,
            "Seed Y",
            &mut self.tracking_ui.seed[1],
            " px",
            0. ..=v.height as f64 - 1.,
            0.25,
        );
        if self.tracking_ui.model > 0 {
            design::number(
                ui,
                "Region width",
                &mut self.tracking_ui.region_size[0],
                " px",
                32. ..=1024.,
                1.,
            );
            design::number(
                ui,
                "Region height",
                &mut self.tracking_ui.region_size[1],
                " px",
                32. ..=1024.,
                1.,
            );
            design::summary(
                ui,
                "Keep the region 20 px inside the image. Track one rigid surface; foreground objects need separate tracks.",
            );
        }
        if let Some(sample) = self
            .tracking_ui
            .draft
            .and_then(|id| self.document.tracking.drafts.get(&id))
            .filter(|d| d.video == v.id)
            .and_then(|d| d.samples.iter().find(|s| s.frame == self.frame as u32))
            && ui
                .button("Use review point at current frame as seed")
                .clicked()
        {
            self.tracking_ui.seed = sample.position;
        }
        ui.add_enabled_ui(!self.setup, |ui| {
            ui.checkbox(
                &mut self.tracking_ui.pick_seed,
                "Pick seed on reference in canvas",
            );
        });
        design::advanced(
            ui,
            "tracking-search",
            "Advanced · search",
            if self.tracking_ui.model == 0 {
                format!(
                    "Patch {} px · search {} px",
                    self.tracking_ui.radius, self.tracking_ui.search
                )
            } else {
                format!(
                    "Pyramidal region · maximum {} px displacement",
                    self.tracking_ui.search
                )
            },
            |ui| {
                if self.tracking_ui.model == 0 {
                    design::number(
                        ui,
                        "Patch radius",
                        &mut self.tracking_ui.radius,
                        " px",
                        4..=16,
                        1.,
                    );
                }
                design::number(
                    ui,
                    "Search radius",
                    &mut self.tracking_ui.search,
                    " px",
                    2..=64,
                    1.,
                );
                design::summary(
                    ui,
                    "Larger search areas allow more motion and increase analysis time.",
                );
            },
        );
        let analyze = ui.add_enabled(
            !self.setup && self.video_worker.is_none(),
            egui::Button::new("Analyze from current frame"),
        );
        self.tracking_ui
            .rects
            .insert("analyze".into(), analyze.rect);
        if analyze.clicked() {
            self.start_tracking_analysis();
        }
        ui.label(if self.tracking_ui.model == 0 { "Point mode measures translation only. Choose a region mode to measure rotation/scale or perspective." } else { "Region modes use pyramidal features and robust fitting. Correlation and inlier counts are diagnostics, not recognition confidence. Occlusion needs correction and explicit acceptance." });
    }
    fn track_review_panel(&mut self, ui: &mut egui::Ui) {
        design::section(ui, "Reviewed motion tracks");
        let tracks = self
            .document
            .tracking
            .drafts
            .values()
            .map(|d| (d.id, d.name.clone()))
            .collect::<Vec<_>>();
        let previous = self.tracking_ui.draft;
        egui::ComboBox::from_id_salt("review-track")
            .selected_text(
                tracks
                    .iter()
                    .find(|t| Some(t.0) == previous)
                    .map_or("Choose track", |t| t.1.as_str()),
            )
            .show_ui(ui, |ui| {
                for (id, name) in &tracks {
                    ui.selectable_value(&mut self.tracking_ui.draft, Some(*id), name);
                }
            });
        if previous != self.tracking_ui.draft
            && let Some(id) = self.tracking_ui.draft
        {
            self.set_draft_selection(id);
        }
        let Some(mut d) = self
            .tracking_ui
            .draft
            .and_then(|id| self.document.tracking.drafts.get(&id))
            .cloned()
        else {
            ui.label("Analyze a reference first. Nothing is baked automatically.");
            return;
        };
        let v = self.document.tracking.videos[&d.video].clone();
        ui.label(match d.region.as_ref().map(|r| r.model) {
            None => "Point / translation",
            Some(TrackingModel::Similarity) => "Position / rotation / scale · v1",
            Some(TrackingModel::Planar) => "Planar surface · v1",
        });
        let current = d.is_current(&self.document);
        if !current {
            ui.colored_label(
                Color32::from_rgb(244, 173, 98),
                "Reference timing/rate changed. Analyze again before baking this track.",
            );
        }
        let old_page = self.tracking_ui.review_page;
        ui.horizontal_wrapped(|ui| {
            ui.selectable_value(&mut self.tracking_ui.review_page, 0, "1 / Review samples");
            ui.selectable_value(&mut self.tracking_ui.review_page, 1, "2 / Attach / bake");
        });
        if old_page != self.tracking_ui.review_page {
            self.tracking_ui.cancel_seed();
        }
        if self.tracking_ui.review_page == 0 {
            self.confidence_plot(ui, &d);
        }
        let accepted = d
            .samples
            .iter()
            .filter(|s| s.review == Review::Accepted)
            .count();
        ui.label(format!(
            "{} accepted / {} samples",
            accepted,
            d.samples.len()
        ));
        if self.tracking_ui.review_page == 0 {
            ui.add(
                egui::Slider::new(&mut self.tracking_ui.threshold, 0.6..=1.)
                    .clamping(egui::SliderClamping::Edits)
                    .text("Acceptance threshold"),
            );
            ui.horizontal_wrapped(|ui| {
                let accept = ui.button("Accept pending above threshold");
                self.tracking_ui
                    .rects
                    .insert("accept-pending".into(), accept.rect);
                if accept.clicked() {
                    for s in &mut d.samples {
                        if s.review == Review::Pending
                            && s.score >= self.tracking_ui.threshold
                            && (s.corrected
                                || s.transform
                                    .as_ref()
                                    .is_none_or(|t| t.signal == TrackingSignal::Tracked))
                        {
                            s.review = Review::Accepted;
                        }
                    }
                    self.tracking_edit(
                        "Review confident samples",
                        TrackingEdit::UpdateDraft(d.clone()),
                    );
                }
                if ui.button("Reset all to pending").clicked() {
                    for s in &mut d.samples {
                        s.review = Review::Pending;
                    }
                    self.tracking_edit(
                        "Reset tracking review",
                        TrackingEdit::UpdateDraft(d.clone()),
                    );
                }
            });
            let index = d
                .samples
                .iter()
                .position(|s| s.frame == self.frame as u32)
                .unwrap_or(0);
            let mut s = d.samples[index].clone();
            ui.horizontal_wrapped(|ui| {
                if ui.button("Previous sample").clicked() {
                    self.frame = d.samples[index.saturating_sub(1)].frame as f64;
                    self.playing = false;
                }
                ui.label(format!("Frame {}", s.frame));
                if ui.button("Next sample").clicked() {
                    self.frame = d.samples[(index + 1).min(d.samples.len() - 1)].frame as f64;
                    self.playing = false;
                }
            });
            ui.label(format!(
                "Match score {:.3} · {:?}{}",
                s.score,
                s.review,
                if s.corrected {
                    " · manually corrected"
                } else {
                    ""
                }
            ));
            if let Some(t) = &s.transform {
                ui.label(format!(
                    "{:?} · {} / {} features · {:.2} px fit RMS",
                    t.signal, t.inliers, t.features, t.residual
                ));
                if !d.can_accept(&s) {
                    ui.colored_label(design::AMBER, "Correct this uncertain/occluded surface before accepting it. Narrow the bake range to leave gaps out.");
                    if t.signal == TrackingSignal::Occluded {
                        ui.label(
                            "No reliable solve. The last good footprint is shown for correction.",
                        );
                    }
                }
            }
            let old_position = s.position;
            let mut moved = false;
            egui::CollapsingHeader::new("Correct current sample")
                .id_salt(("tracking-correction", d.id))
                .show(ui, |ui| {
                    if !self.setup {
                        let center = ui.selectable_label(
                            self.tracking_ui.pick_corner == Some(4),
                            "Pick corrected center on canvas",
                        );
                        if center.clicked() {
                            self.tracking_ui.pick_corner = Some(4);
                            self.tracking_ui.pick_seed = false;
                        }
                        if d.region
                            .as_ref()
                            .is_some_and(|r| r.model == TrackingModel::Planar)
                        {
                            ui.horizontal_wrapped(|ui| {
                                for index in 0..4 {
                                    if ui
                                        .selectable_label(
                                            self.tracking_ui.pick_corner == Some(index),
                                            format!("Pick corner {}", index + 1),
                                        )
                                        .clicked()
                                    {
                                        self.tracking_ui.pick_corner = Some(index);
                                        self.tracking_ui.pick_seed = false;
                                    }
                                }
                            });
                        }
                        if self.tracking_ui.pick_corner.is_some() {
                            ui.label("Click the chosen reference at this frame. Esc cancels.");
                        }
                    }
                    moved |= design::number(
                        ui,
                        "Review X",
                        &mut s.position[0],
                        " px",
                        0. ..=v.width as f64 - 1.,
                        0.25,
                    )
                    .changed();
                    moved |= design::number(
                        ui,
                        "Review Y",
                        &mut s.position[1],
                        " px",
                        0. ..=v.height as f64 - 1.,
                        0.25,
                    )
                    .changed();
                    if moved && let Some(t) = &mut s.transform {
                        for p in &mut t.corners {
                            p[0] += s.position[0] - old_position[0];
                            p[1] += s.position[1] - old_position[1];
                        }
                    }
                    if let (Some(region), Some(transform)) = (&d.region, &mut s.transform) {
                        design::advanced(
                            ui,
                            ("track-transform", d.id),
                            "Transform correction",
                            "Corrections reset review to Pending",
                            |ui| {
                                if region.model == TrackingModel::Similarity {
                                    let a =
                                        point(transform.corners[1]) - point(transform.corners[0]);
                                    let source = (point(region.corners[1])
                                        - point(region.corners[0]))
                                    .hypot();
                                    let mut degrees = a.y.atan2(a.x).to_degrees();
                                    let mut scale = a.hypot() / source;
                                    let changed = design::number(
                                        ui,
                                        "Rotation",
                                        &mut degrees,
                                        " deg",
                                        -3600. ..=3600.,
                                        0.25,
                                    )
                                    .changed()
                                        | design::number(
                                            ui,
                                            "Uniform scale",
                                            &mut scale,
                                            " x",
                                            0.05..=10.,
                                            0.01,
                                        )
                                        .changed();
                                    if changed {
                                        let center = point(d.seed);
                                        let affine =
                                            Affine::translate((s.position[0], s.position[1]))
                                                * Affine::rotate(degrees.to_radians())
                                                * Affine::scale(scale)
                                                * Affine::translate((-center.x, -center.y));
                                        transform.corners = region.corners.map(|p| {
                                            let p = affine * point(p);
                                            [p.x, p.y]
                                        });
                                        moved = true;
                                    }
                                } else {
                                    for (index, p) in transform.corners.iter_mut().enumerate() {
                                        ui.push_id(index, |ui| {
                                            ui.label(
                                                [
                                                    "Upper left",
                                                    "Upper right",
                                                    "Lower right",
                                                    "Lower left",
                                                ][index],
                                            );
                                            moved |= design::number(
                                                ui,
                                                "X",
                                                &mut p[0],
                                                " px",
                                                0. ..=v.width as f64 - 1.,
                                                0.25,
                                            )
                                            .changed();
                                            moved |= design::number(
                                                ui,
                                                "Y",
                                                &mut p[1],
                                                " px",
                                                0. ..=v.height as f64 - 1.,
                                                0.25,
                                            )
                                            .changed();
                                        });
                                    }
                                    if moved
                                        && let Ok(map) = ProjectiveMap::new(transform.corners)
                                        && let Ok(p) = map.project(Point::new(0.5, 0.5))
                                    {
                                        s.position = [p.x, p.y];
                                    }
                                }
                            },
                        );
                    }
                });
            if moved {
                s.corrected = true;
                s.review = Review::Pending;
                d.samples[index] = s.clone();
                self.tracking_drag("Review point", TrackingEdit::UpdateDraft(d.clone()));
            }
            ui.horizontal_wrapped(|ui| {
                let accept = ui.add_enabled(d.can_accept(&s), egui::Button::new("Accept sample"));
                self.tracking_ui
                    .rects
                    .insert("accept-sample".into(), accept.rect);
                if accept.clicked() {
                    d.samples[index].review = Review::Accepted;
                    self.tracking_edit(
                        "Accept tracking sample",
                        TrackingEdit::UpdateDraft(d.clone()),
                    );
                }
                let reject = ui.button("Reject sample");
                self.tracking_ui
                    .rects
                    .insert("reject-sample".into(), reject.rect);
                if reject.clicked() {
                    d.samples[index].review = Review::Rejected;
                    self.tracking_edit(
                        "Reject tracking sample",
                        TrackingEdit::UpdateDraft(d.clone()),
                    );
                }
                if ui.button("Go to sample").clicked() {
                    self.frame = s.frame as f64;
                    self.playing = false;
                }
            });
            if ui.button("Continue to attachment").clicked() {
                self.tracking_ui.review_page = 1;
                self.tracking_ui.cancel_seed();
            }
            self.tracking_review_actions(ui, &d);
            return;
        }
        ui.separator();
        design::section(ui, "Attach reviewed motion");
        ui.label(if d.region.as_ref().is_some_and(|r|r.model==TrackingModel::Planar) { "Choose an unbound image, paint layer or vector shape outside the reference. Planar attachment creates/keys its perspective corners." } else { "Choose an unbound layer/group outside the reference. Disable conflicting drivers/action clips before baking." });
        let mut targets = Vec::new();
        self.document.root.visit(0, &mut |n, _| {
            if n.id != self.document.root.id
                && n.find(v.image).is_none()
                && self
                    .document
                    .root
                    .find(v.group)
                    .unwrap()
                    .find(n.id)
                    .is_none()
            {
                targets.push((n.id, n.name.clone()));
            }
        });
        let old_target = d.target;
        egui::ComboBox::from_id_salt("tracking-target")
            .selected_text(
                targets
                    .iter()
                    .find(|t| Some(t.0) == d.target)
                    .map_or("Choose target layer", |t| t.1.as_str()),
            )
            .show_ui(ui, |ui| {
                for (id, name) in &targets {
                    ui.selectable_value(&mut d.target, Some(*id), name);
                }
            });
        ui.label(format!(
            "Bake range [{}, {}) f",
            self.tracking_ui.bake_range[0], self.tracking_ui.bake_range[1]
        ));
        let preview_current =
            self.tracking_ui
                .preview
                .as_ref()
                .is_some_and(|(rev, id, range, doc)| {
                    *rev == self.history.revision()
                        && *id == d.id
                        && *range == self.tracking_ui.bake_range
                        && doc.document_id == self.document.document_id
                });
        ui.horizontal_wrapped(|ui| {
            let preview = ui.add_enabled(
                current && d.target.is_some(),
                egui::Button::new("Preview accepted attachment"),
            );
            self.tracking_ui
                .rects
                .insert("preview".into(), preview.rect);
            if preview.clicked() {
                match self.tracking_candidate(d.id) {
                    Ok(doc) => {
                        self.tracking_ui.preview = Some((
                            self.history.revision(),
                            d.id,
                            self.tracking_ui.bake_range,
                            doc,
                        ))
                    }
                    Err(e) => self.message = format!("{e:#}"),
                }
            }
            if self.tracking_ui.preview.is_some() && ui.button("Stop preview").clicked() {
                self.tracking_ui.preview = None;
            }
        });
        if preview_current {
            ui.colored_label(ACCENT, "Previewing candidate on stage · project unchanged");
        }
        let bake = ui.add_enabled(
            current && d.target.is_some(),
            egui::Button::new(if d.region.is_some() {
                "Bake accepted motion to keys"
            } else {
                "Bake accepted range to position keys"
            }),
        );
        self.tracking_ui.rects.insert("bake".into(), bake.rect);
        if bake.clicked() {
            self.tracking_edit(
                "Bake reviewed tracking",
                TrackingEdit::Bake {
                    draft: d.id,
                    start: self.tracking_ui.bake_range[0],
                    end: self.tracking_ui.bake_range[1],
                },
            );
        }
        let mut settings = old_target != d.target;
        settings |= ui
            .checkbox(&mut d.preserve_offset, "Preserve target offset at bake In")
            .changed();
        design::advanced(
            ui,
            ("tracking-offset", d.id),
            "Advanced · target offset",
            format!("X {:.2} · Y {:.2} parent px", d.offset[0], d.offset[1]),
            |ui| {
                settings |= design::xy(ui, "Offset", &mut d.offset, " px", 0.5)
                    .iter()
                    .any(egui::Response::changed);
            },
        );
        if settings {
            self.tracking_drag("Track settings", TrackingEdit::UpdateDraft(d.clone()));
        }
        design::frame_range(ui, "Bake range", &mut self.tracking_ui.bake_range);
        ui.label("Every bake frame must be accepted. Gaps stop the bake. Keys in the requested range are replaced as one Undo step; outside keys remain.");
        self.tracking_review_actions(ui, &d);
    }
    fn tracking_review_actions(&mut self, ui: &mut egui::Ui, d: &TrackingDraft) {
        ui.horizontal_wrapped(|ui| {
            if ui.button("Export review CSV").clicked()
                && let Some(path) = rfd::FileDialog::new()
                    .add_filter("CSV", &["csv"])
                    .set_file_name("tracking-review.csv")
                    .save_file()
            {
                match video_io::write_csv(&path, d) {
                    Ok(()) => self.message = format!("Exported {}", path.display()),
                    Err(e) => self.message = format!("{e:#}"),
                }
            }
            if ui.button("Delete track").clicked() {
                self.tracking_edit("Delete tracking draft", TrackingEdit::DeleteDraft(d.id));
            }
        });
    }
    fn confidence_plot(&mut self, ui: &mut egui::Ui, d: &TrackingDraft) {
        let (rect, response) = ui.allocate_exact_size(
            Vec2::new(
                ui.available_width(),
                if self.tracking_ui.review_page == 0 {
                    90.
                } else {
                    52.
                },
            ),
            Sense::click(),
        );
        self.tracking_ui.rects.insert("confidence".into(), rect);
        let painter = ui.painter_at(rect);
        painter.rect_filled(rect, 4., Color32::from_rgb(22, 28, 32));
        let first = d.samples[0].frame;
        let span = (d.samples.last().unwrap().frame - first).max(1) as f32;
        let at = |s: &TrackingSample| {
            Pos2::new(
                rect.left() + 8. + (rect.width() - 16.) * (s.frame - first) as f32 / span,
                rect.bottom() - 8. - (rect.height() - 16.) * ((s.score as f32 + 1.) / 2.),
            )
        };
        let points = d.samples.iter().map(at).collect::<Vec<_>>();
        painter.add(egui::Shape::line(points, Stroke::new(1., MUTED)));
        for s in &d.samples {
            painter.circle_filled(at(s), 3., review_color(s.review));
        }
        let y = rect.bottom()
            - 8.
            - (rect.height() - 16.) * ((self.tracking_ui.threshold as f32 + 1.) / 2.);
        painter.line_segment(
            [Pos2::new(rect.left(), y), Pos2::new(rect.right(), y)],
            Stroke::new(1., Color32::from_rgb(190, 147, 82)),
        );
        if response.clicked()
            && let Some(p) = response.interact_pointer_pos()
        {
            let n = d
                .samples
                .iter()
                .min_by(|a, b| (at(a).x - p.x).abs().total_cmp(&(at(b).x - p.x).abs()))
                .unwrap();
            self.frame = n.frame as f64;
            self.playing = false;
        }
    }
    fn start_video_import(&mut self, path: PathBuf) {
        if self.video_worker.is_some() {
            return;
        }
        self.history.commit();
        self.playing = false;
        let options = self.tracking_ui.import.clone();
        let parent = self.document.root.id;
        let start = self.frame as u32;
        let origin = self.document.document_id.clone();
        let cancel = Arc::new(AtomicBool::new(false));
        let thread_cancel = cancel.clone();
        let (tx, rx) = mpsc::channel();
        let thread = std::thread::spawn(move || {
            let result = video_io::decode(&path, &options, &thread_cancel, |s| {
                let _ = tx.send(VideoEvent::Progress(s));
            })
            .map(|video| VideoResult::Import {
                parent,
                start,
                video,
            });
            let _ = tx.send(VideoEvent::Done(result));
        });
        self.video_worker = Some(VideoWorker {
            cancel,
            origin,
            rx,
            message: "Decoding reference".into(),
            pending: None,
            thread: Some(thread),
        });
    }
    fn start_tracking_analysis(&mut self) {
        let Some(video) = self.tracking_ui.video else {
            return;
        };
        if self.video_worker.is_some() {
            return;
        }
        self.history.commit();
        self.playing = false;
        self.tracking_ui.pick_seed = false;
        let options = AnalyzeOptions {
            video,
            start: self.tracking_ui.range[0],
            end: self.tracking_ui.range[1],
            seed_frame: self.frame as u32,
            seed: self.tracking_ui.seed,
            radius: self.tracking_ui.radius,
            search: self.tracking_ui.search,
        };
        let model = self.tracking_ui.model;
        let size = self.tracking_ui.region_size;
        let doc = self.document.clone();
        let origin = doc.document_id.clone();
        let cancel = Arc::new(AtomicBool::new(false));
        let thread_cancel = cancel.clone();
        let (tx, rx) = mpsc::channel();
        let thread = std::thread::spawn(move || {
            let progress = |s| {
                let _ = tx.send(VideoEvent::Progress(s));
            };
            let result = if model == 0 {
                video_io::analyze(&doc, &options, &thread_cancel, progress)
            } else {
                crate::region_tracker::analyze(
                    &doc,
                    &crate::region_tracker::RegionOptions {
                        analysis: options,
                        model: if model == 1 {
                            TrackingModel::Similarity
                        } else {
                            TrackingModel::Planar
                        },
                        size,
                    },
                    &thread_cancel,
                    progress,
                )
            }
            .map(VideoResult::Draft);
            let _ = tx.send(VideoEvent::Done(result));
        });
        self.video_worker = Some(VideoWorker {
            cancel,
            origin,
            rx,
            message: "Analyzing patch".into(),
            pending: None,
            thread: Some(thread),
        });
    }
    pub(super) fn poll_tracking(&mut self, ctx: &egui::Context) {
        let Some(worker) = self.video_worker.as_mut() else {
            return;
        };
        if worker.pending.is_none() {
            loop {
                match worker.rx.try_recv() {
                    Ok(VideoEvent::Progress(s)) => worker.message = s,
                    Ok(VideoEvent::Done(result)) => {
                        worker.pending = Some(result);
                        break;
                    }
                    Err(mpsc::TryRecvError::Empty) => break,
                    Err(mpsc::TryRecvError::Disconnected) => {
                        worker.pending = Some(Err(anyhow::anyhow!("Video worker stopped")));
                        break;
                    }
                }
            }
        }
        ctx.request_repaint_after(Duration::from_millis(50));
        let origin = worker.origin.clone();
        let current = self.document.document_id == origin;
        let exists = current
            || self
                .tabs
                .iter()
                .filter_map(Option::as_ref)
                .any(|t| t.document.document_id == origin);
        let failed = worker.pending.as_ref().is_some_and(|r| r.is_err());
        if worker.pending.is_none() || (!current && exists && !self.close_after_tracking && !failed)
        {
            return;
        }
        let result = self.video_worker.take().unwrap().pending.take().unwrap();
        if self.close_after_tracking {
            self.close_after_tracking = false;
            self.request(Intent::Close, ctx);
            return;
        }
        if !exists {
            self.message = "Source project closed; video job result discarded.".into();
            return;
        }
        match result {
            Err(e) => self.message = format!("Video / tracking: {e:#}"),
            Ok(VideoResult::Import {
                parent,
                start,
                video,
            }) => {
                let imported = self.tracking_edit(
                    "Import video reference",
                    TrackingEdit::Import {
                        parent,
                        start,
                        video,
                    },
                );
                if imported
                    && let Some(id) = self.document.tracking.videos.keys().next_back().copied()
                {
                    self.set_video_selection(id);
                    self.selected = Some(self.document.tracking.videos[&id].group);
                    self.tracking_ui.tab = 0;
                }
            }
            Ok(VideoResult::Draft(d)) => {
                let next = self.document.ids.next;
                self.tracking_edit("Add tracking draft", TrackingEdit::AddDraft(d));
                if self.document.tracking.drafts.contains_key(&next) {
                    self.set_draft_selection(next);
                    self.tracking_ui.tab = 1;
                    self.message =
                        "Tracking draft ready. Review and accept samples before baking.".into();
                }
            }
        }
    }
    pub(super) fn tracking_input(
        &mut self,
        response: &egui::Response,
        frame: &EvaluatedFrame,
        from_screen: impl Fn(Pos2) -> Point,
    ) -> Result<bool> {
        if !self.show_tracking || !self.tracking_ui.picking_seed() || self.setup {
            return Ok(false);
        }
        if response.clicked()
            && let Some(pointer) = response.interact_pointer_pos()
            && let Some(id) = self.tracking_ui.video
        {
            let v = self
                .document
                .tracking
                .videos
                .get(&id)
                .context("Reference missing")?;
            ensure!(
                v.frame_at(
                    &self.document.animation.shot,
                    FrameTime::frame(self.frame as u32)
                )
                .is_some(),
                "Seek inside the reference before picking a seed"
            );
            let p = frame.unprojected_point(&self.document, v.image, from_screen(pointer))?;
            let pixel = frame.video_pixel(&self.document, id, p)?;
            ensure!(
                pixel.x >= 0.
                    && pixel.y >= 0.
                    && pixel.x < v.width as f64
                    && pixel.y < v.height as f64,
                "Click inside the chosen reference"
            );
            if let Some(corner) = self.tracking_ui.pick_corner {
                let mut draft = self
                    .tracking_ui
                    .draft
                    .and_then(|id| self.document.tracking.drafts.get(&id))
                    .context("Choose a review track")?
                    .clone();
                let sample = draft
                    .samples
                    .iter_mut()
                    .find(|s| s.frame == self.frame as u32)
                    .context("Seek to a review sample before correcting it")?;
                if corner == 4 {
                    let delta = [pixel.x - sample.position[0], pixel.y - sample.position[1]];
                    sample.position = [pixel.x, pixel.y];
                    if let Some(t) = &mut sample.transform {
                        for p in &mut t.corners {
                            p[0] += delta[0];
                            p[1] += delta[1];
                        }
                    }
                } else {
                    let transform = sample
                        .transform
                        .as_mut()
                        .context("This track has no surface corners")?;
                    transform.corners[corner] = [pixel.x, pixel.y];
                    let center =
                        ProjectiveMap::new(transform.corners)?.project(Point::new(0.5, 0.5))?;
                    sample.position = [center.x, center.y];
                }
                sample.corrected = true;
                sample.review = Review::Pending;
                if self.tracking_edit(
                    "Correct tracking on canvas",
                    TrackingEdit::UpdateDraft(draft),
                ) {
                    self.tracking_ui.pick_corner = None;
                    self.message =
                        "Correction saved as Pending. Inspect and accept the sample.".into();
                }
            } else {
                self.tracking_ui.seed = [pixel.x, pixel.y];
                self.tracking_ui.pick_seed = false;
                self.message = "Seed chosen. Analyze this range, then review the result.".into();
            }
        }
        Ok(true)
    }
    pub(super) fn draw_tracking(
        &self,
        painter: &egui::Painter,
        frame: &EvaluatedFrame,
        to_screen: impl Fn(Point) -> Pos2,
    ) {
        if !self.show_tracking {
            return;
        }
        let Some(video) = self.tracking_ui.video else {
            return;
        };
        let Some(v) = self.document.tracking.videos.get(&video) else {
            return;
        };
        if v.frame_at(
            &self.document.animation.shot,
            FrameTime::frame(self.frame as u32),
        )
        .is_none()
        {
            return;
        }
        let project = |p: [f64; 2]| -> Result<Pos2> {
            Ok(to_screen(frame.projected_point(
                &self.document,
                v.image,
                frame.video_point(&self.document, video, point(p))?,
            )?))
        };
        if let Some(d) = self
            .tracking_ui
            .draft
            .and_then(|id| self.document.tracking.drafts.get(&id))
            .filter(|d| d.video == video)
        {
            let points = d
                .samples
                .iter()
                .filter_map(|s| project(s.position).ok())
                .collect();
            painter.add(egui::Shape::line(
                points,
                Stroke::new(1., Color32::from_rgba_unmultiplied(238, 198, 93, 160)),
            ));
            if let Some(s) = d.samples.iter().find(|s| s.frame == self.frame as u32)
                && let Ok(p) = project(s.position)
            {
                let color = review_color(s.review);
                if let Some(t) = &s.transform {
                    let points = t
                        .corners
                        .iter()
                        .chain(t.corners.first())
                        .filter_map(|p| project(*p).ok())
                        .collect();
                    painter.add(egui::Shape::line(points, Stroke::new(2., color)));
                    for (i, p) in t.corners.iter().enumerate() {
                        if let Ok(p) = project(*p) {
                            painter.circle_filled(p, 4., color);
                            painter.text(
                                p + Vec2::new(6., -6.),
                                egui::Align2::LEFT_BOTTOM,
                                format!("{}", i + 1),
                                FontId::proportional(11.),
                                color,
                            );
                        }
                    }
                }
                painter.circle_stroke(p, 9., Stroke::new(2., color));
                painter.line_segment(
                    [p - Vec2::new(13., 0.), p + Vec2::new(13., 0.)],
                    Stroke::new(1., color),
                );
                painter.line_segment(
                    [p - Vec2::new(0., 13.), p + Vec2::new(0., 13.)],
                    Stroke::new(1., color),
                );
            }
        }
        if self.tracking_ui.tab == 0 {
            let [x, y] = self.tracking_ui.seed;
            let [rx, ry] = if self.tracking_ui.model == 0 {
                [self.tracking_ui.radius as f64; 2]
            } else {
                self.tracking_ui.region_size.map(|v| v / 2.)
            };
            let points = [
                [x - rx, y - ry],
                [x + rx, y - ry],
                [x + rx, y + ry],
                [x - rx, y + ry],
                [x - rx, y - ry],
            ]
            .into_iter()
            .filter_map(|p| project(p).ok())
            .collect();
            painter.add(egui::Shape::line(
                points,
                Stroke::new(1.5, Color32::from_rgb(248, 207, 97)),
            ));
        }
    }
}
fn review_color(review: Review) -> Color32 {
    match review {
        Review::Pending => Color32::from_rgb(238, 196, 91),
        Review::Accepted => ACCENT,
        Review::Rejected => Color32::from_rgb(235, 112, 105),
    }
}
