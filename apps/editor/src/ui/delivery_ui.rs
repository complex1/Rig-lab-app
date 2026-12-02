use super::*;
use crate::{
    delivery::{self, Kind, Queued, Record, State, Store},
    media_jobs::{OutputKind, SnapshotJob},
};
use media_ui::{MediaEvent, MediaWorker};
use std::{
    collections::BTreeMap,
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
};

pub(super) struct DeliveryUi {
    pub store: Option<Store>,
    pub records: Vec<Record>,
    pub tab: usize,
    pub selected: Option<String>,
    pub search: String,
    pub filter: usize,
    pub error: Option<String>,
    pub warnings: Vec<String>,
    saved: BTreeMap<String, (State, Instant)>,
    review: Option<(String, Result<delivery::Review>)>,
    review_worker: Option<(String, Receiver<Result<delivery::Review>>)>,
    texture: Option<egui::TextureHandle>,
    pub action_error: Option<String>,
}
impl DeliveryUi {
    pub fn new(persist: bool) -> Self {
        let mut ui = Self {
            store: None,
            records: Vec::new(),
            tab: 0,
            selected: None,
            search: String::new(),
            filter: 0,
            error: None,
            warnings: Vec::new(),
            saved: BTreeMap::new(),
            review: None,
            review_worker: None,
            texture: None,
            action_error: None,
        };
        if persist || std::env::var_os("RIG_LAB_DELIVERY_HISTORY").is_some() {
            match Store::open(delivery::history_directory()) {
                Ok(s) => {
                    ui.store = Some(s);
                    ui.refresh();
                }
                Err(e) => {
                    ui.error = Some(format!("History is available only in this window: {e:#}"))
                }
            }
        }
        ui
    }
    pub fn refresh(&mut self) {
        if let Some(store) = &self.store {
            match store.load() {
                Ok((mut records, warnings)) => {
                    for r in self.records.iter().filter(|r| r.session == store.session) {
                        records.retain(|other| other.id != r.id);
                        records.push(r.clone());
                    }
                    records.sort_by_key(|r| std::cmp::Reverse(r.captured));
                    self.records = records;
                    self.warnings = warnings;
                }
                Err(e) => self.error = Some(format!("Could not refresh history: {e:#}")),
            }
        }
    }
    pub fn update(&mut self, mut record: Record) {
        if record.session.is_empty() {
            record.session = self
                .store
                .as_ref()
                .map_or_else(|| "temporary".into(), |s| s.session.clone());
        }
        let save = self.saved.get(&record.id).is_none_or(|(state, t)| {
            *state != record.state || t.elapsed() >= Duration::from_secs(1)
        });
        if save && let Some(store) = &self.store {
            match store.save(&record) {
                Ok(()) => {
                    self.saved
                        .insert(record.id.clone(), (record.state, Instant::now()));
                }
                Err(e) => {
                    self.error = Some(format!(
                        "This job is visible in this window, but history could not be saved: {e:#}"
                    ))
                }
            }
        }
        if let Some(previous) = self.records.iter_mut().find(|r| r.id == record.id) {
            *previous = record;
        } else {
            self.records.insert(0, record);
        }
    }
    fn select(&mut self, id: String) {
        if self.selected.as_ref() != Some(&id) {
            self.selected = Some(id);
            self.review = None;
            self.review_worker = None;
            self.texture = None;
            self.action_error = None;
        }
    }
    fn start_review(&mut self, record: &Record) {
        let (tx, rx) = mpsc::channel();
        let r = record.clone();
        std::thread::spawn(move || {
            let _ = tx.send(delivery::review(&r));
        });
        self.review = None;
        self.texture = None;
        self.review_worker = Some((record.id.clone(), rx));
    }
    pub fn poll_review(&mut self, ctx: &egui::Context) {
        if let Some((id, rx)) = &self.review_worker {
            let result = match rx.try_recv() {
                Ok(r) => Some(r),
                Err(mpsc::TryRecvError::Empty) => None,
                Err(mpsc::TryRecvError::Disconnected) => {
                    Some(Err(anyhow::anyhow!("Output review worker stopped")))
                }
            };
            if let Some(result) = result {
                self.review = Some((id.clone(), result));
                self.review_worker = None;
            } else {
                ctx.request_repaint_after(Duration::from_millis(50));
            }
        }
    }
}
fn state_color(state: State) -> Color32 {
    match state {
        State::Completed => design::TEAL,
        State::Failed => design::ERROR,
        State::Running | State::Queued => design::AMBER,
        _ => MUTED,
    }
}
fn settings_summary(ui: &mut egui::Ui, r: &Record) {
    design::summary(
        ui,
        format!(
            "{} · {} × {} px · {}",
            r.format(),
            r.options.width,
            r.options.height,
            if r.options.gpu { "GPU" } else { "CPU" }
        ),
    );
    design::summary(
        ui,
        format!(
            "{}–{} f (Out exclusive) · {} frames · {:.2} fps · {:.2} s",
            r.options.start,
            r.options.end,
            r.total(),
            r.fps[0] as f64 / r.fps[1].max(1) as f64,
            r.duration()
        ),
    );
    design::summary(
        ui,
        format!(
            "{} · {}",
            r.profile(),
            if r.kind == Kind::Mp4 {
                if r.audio {
                    "Opaque white · AAC mix"
                } else {
                    "Opaque white · no audio"
                }
            } else if r.options.opaque {
                "Opaque white · no audio"
            } else {
                "RGBA transparency · no audio"
            }
        ),
    );
}
fn source_summary(ui: &mut egui::Ui, r: &Record) {
    design::summary(
        ui,
        format!(
            "Snapshot {} · revision {}{}",
            &r.id[..8.min(r.id.len())],
            r.revision,
            if r.unsaved {
                " · unsaved changes"
            } else {
                " · saved state"
            }
        ),
    );
    design::summary(ui, format!("Captured {}", delivery::timestamp(r.captured)));
    if let Some(p) = &r.source {
        ui.add(egui::Label::new(p.display().to_string()).truncate())
            .on_hover_text(p.display().to_string());
    } else {
        design::summary(ui, "Unsaved project · snapshot captured in this window");
    }
}
impl Lab {
    pub(crate) fn configure_delivery(
        &mut self,
        view: Option<&str>,
        job: Option<&str>,
    ) -> Result<()> {
        if let Some(view) = view {
            self.delivery.tab = match view {
                "queue" => 0,
                "history" => 1,
                _ => anyhow::bail!("Delivery view must be queue or history"),
            };
            self.navigate(Workspace::Deliver, workspace::Page::Queue, false);
        }
        if let Some(name) = job {
            let id = self
                .delivery
                .records
                .iter()
                .find(|r| r.project == name || r.id == name)
                .context("Delivery job not found")?
                .id
                .clone();
            self.delivery.select(id);
        }
        Ok(())
    }
    pub(super) fn capture_delivery(
        &self,
        options: crate::sequence::ExportOptions,
        kind: Kind,
    ) -> Record {
        Record::capture(
            &self.document,
            options,
            kind,
            self.file.clone(),
            self.history.revision(),
            self.history.is_dirty() || self.file.is_none(),
        )
    }
    pub(super) fn add_delivery_snapshot(&mut self) -> Result<()> {
        ensure!(
            self.media_ui.queue.len() < 32,
            "The queue holds at most 32 snapshots"
        );
        self.media_ui.options.validate()?;
        ensure!(
            self.media_ui.kind != OutputKind::Mp4
                || (self.media_ui.options.width.is_multiple_of(2)
                    && self.media_ui.options.height.is_multiple_of(2)),
            "MP4 needs even pixel dimensions"
        );
        self.history.commit();
        self.document.validate()?;
        let record = self.capture_delivery(
            self.media_ui.options.clone(),
            if self.media_ui.kind == OutputKind::Mp4 {
                Kind::Mp4
            } else {
                Kind::Images
            },
        );
        self.delivery.action_error = None;
        self.media_ui.queue.push(Queued {
            record,
            snapshot: SnapshotJob {
                name: self.document.name.clone(),
                document: self.document.clone(),
                options: self.media_ui.options.clone(),
                kind: self.media_ui.kind,
            },
        });
        Ok(())
    }
    pub(super) fn delivery_panel(&mut self, ui: &mut egui::Ui) {
        self.delivery.poll_review(ui.ctx());
        ui.horizontal_wrapped(|ui| {
            ui.selectable_value(
                &mut self.delivery.tab,
                0,
                format!("Queue · {}", self.media_ui.queue.len()),
            );
            ui.selectable_value(&mut self.delivery.tab, 1, "History & output");
        });
        if let Some(error) = &self.delivery.error {
            design::hint(ui, error);
        }
        if self.delivery.error.is_some()
            && let Some(store) = self.delivery.store.as_ref()
            && ui.button("Retry saving history").clicked()
        {
            let result = self
                .delivery
                .records
                .iter()
                .filter(|r| r.session == store.session)
                .try_for_each(|r| store.save(r));
            self.delivery.error = result
                .err()
                .map(|e| format!("History could not be saved: {e:#}"));
        }
        if let Some(worker) = &self.media_ui.worker {
            ui.group(|ui| {
                design::summary(ui, &worker.message);
                if ui
                    .add_enabled(
                        !worker.cancel.load(Ordering::Relaxed),
                        egui::Button::new("Cancel running queue"),
                    )
                    .clicked()
                {
                    worker.cancel.store(true, Ordering::Relaxed);
                }
                if worker.cancel.load(Ordering::Relaxed) {
                    design::summary(ui, "Cancellation requested · finishing cleanup");
                }
            });
        }
        if self.delivery.tab == 0 {
            self.delivery_queue(ui);
        } else {
            self.delivery_history(ui);
        }
    }
    fn delivery_queue(&mut self, ui: &mut egui::Ui) {
        design::section(ui, "Prepare delivery");
        design::summary(
            ui,
            "Add a frozen snapshot, review its settings, then render.",
        );
        ui.horizontal_wrapped(|ui| {
            ui.selectable_value(&mut self.media_ui.kind, OutputKind::Mp4, "MP4 + audio");
            ui.selectable_value(&mut self.media_ui.kind, OutputKind::Png, "Image sequence");
        });
        if ui.button("Use current shot range and size").clicked() {
            self.media_ui.options = crate::sequence::ExportOptions::for_document(&self.document);
        }
        let mut range = [self.media_ui.options.start, self.media_ui.options.end];
        design::frame_range(ui, "Output range", &mut range);
        [self.media_ui.options.start, self.media_ui.options.end] = range;
        design::number(
            ui,
            "Width",
            &mut self.media_ui.options.width,
            " px",
            1..=4096,
            1.,
        );
        design::number(
            ui,
            "Height",
            &mut self.media_ui.options.height,
            " px",
            1..=4096,
            1.,
        );
        if self.media_ui.kind == OutputKind::Png {
            color_ui::settings(ui, &mut self.media_ui.options.color, "batch-output");
            ui.checkbox(&mut self.media_ui.options.opaque, "Opaque white background");
        } else {
            design::summary(
                ui,
                "H.264 / AAC · opaque white · sRGB / BT.709 · even dimensions",
            );
        }
        design::advanced(
            ui,
            "queue-renderer",
            "Advanced · renderer",
            if self.media_ui.options.gpu {
                "GPU rendering"
            } else {
                "CPU rendering"
            },
            |ui| {
                ui.checkbox(&mut self.media_ui.options.gpu, "GPU rendering");
            },
        );
        if ui
            .add_enabled(
                self.media_ui.queue.len() < 32,
                egui::Button::new("Add current project snapshot"),
            )
            .clicked()
            && let Err(e) = self.add_delivery_snapshot()
        {
            self.delivery.action_error = Some(format!("{e:#}"));
        }
        if let Some(e) = &self.delivery.action_error {
            design::hint(ui, e);
        }
        if self.media_ui.queue.is_empty() {
            design::hint(
                ui,
                "No snapshots queued. Settings above apply to the next snapshot you add.",
            );
        }
        let mut remove = None;
        for (i, j) in self.media_ui.queue.iter().enumerate() {
            ui.push_id(&j.record.id, |ui| {
                ui.group(|ui| {
                    ui.add(
                        egui::Label::new(
                            RichText::new(format!("{}. {}", i + 1, j.record.project)).strong(),
                        )
                        .truncate(),
                    )
                    .on_hover_text(&j.record.project);
                    settings_summary(ui, &j.record);
                    design::advanced(
                        ui,
                        "queued-snapshot",
                        "Snapshot details",
                        format!("Frozen snapshot {}", &j.record.id[..8]),
                        |ui| source_summary(ui, &j.record),
                    );
                    if ui.small_button("Remove snapshot").clicked() {
                        remove = Some(i);
                    }
                });
            });
        }
        if let Some(i) = remove {
            self.media_ui.queue.remove(i);
        }
        if ui
            .add_enabled_ui(
                !self.media_ui.queue.is_empty()
                    && self.media_ui.worker.is_none()
                    && self.export_job.is_none(),
                |ui| design::button(ui, design::Icon::Export, "Choose folder & render", true),
            )
            .inner
            .clicked()
            && let Some(parent) = rfd::FileDialog::new().pick_folder()
            && let Err(e) = self.start_media_batch(parent)
        {
            self.delivery.action_error = Some(format!("{e:#}"));
        }
        design::summary(
            ui,
            "Pending snapshots live in this window. Started job history survives relaunch; snapshots cannot be resumed from history.",
        );
        design::advanced(
            ui,
            "queue-encoder",
            "Encoder",
            format!("FFmpeg: {}", crate::media_jobs::ffmpeg_path().display()),
            |ui| {
                design::summary(
                    ui,
                    "MP4 requires installed FFmpeg. Image sequences use the native renderer. Completed jobs survive queue cancellation.",
                );
            },
        );
    }
    fn delivery_history(&mut self, ui: &mut egui::Ui) {
        design::section(ui, "Delivery history");
        ui.horizontal_wrapped(|ui| {
            if ui.button("Refresh history").clicked() {
                self.delivery.refresh();
            }
            ui.label(format!("{} recent jobs", self.delivery.records.len()));
        });
        egui::CollapsingHeader::new("Find & filter jobs")
            .id_salt("delivery-filter")
            .show(ui, |ui| {
                ui.add(
                    egui::TextEdit::singleline(&mut self.delivery.search)
                        .hint_text("Find project or snapshot…")
                        .desired_width(ui.available_width()),
                );
                ui.horizontal_wrapped(|ui| {
                    for (i, label) in ["All", "This project", "Completed", "Needs attention"]
                        .iter()
                        .enumerate()
                    {
                        ui.selectable_value(&mut self.delivery.filter, i, *label);
                    }
                });
            });
        if !self.delivery.warnings.is_empty() {
            design::advanced(
                ui,
                "history-warnings",
                "Unreadable history records",
                format!("{} records could not be read", self.delivery.warnings.len()),
                |ui| {
                    for warning in &self.delivery.warnings {
                        design::summary(ui, warning);
                    }
                },
            );
        }
        let query = self.delivery.search.to_lowercase();
        let rows = self
            .delivery
            .records
            .iter()
            .filter(|r| {
                (r.project.to_lowercase().contains(&query) || r.id.contains(&query))
                    && match self.delivery.filter {
                        1 => r.project_id == self.document.document_id,
                        2 => r.state == State::Completed,
                        3 => matches!(
                            r.state,
                            State::Failed | State::Cancelled | State::Skipped | State::Interrupted
                        ),
                        _ => true,
                    }
            })
            .cloned()
            .collect::<Vec<_>>();
        if rows.is_empty() {
            design::hint(
                ui,
                "No matching jobs. Render a snapshot or change the history filters.",
            );
            return;
        }
        if self
            .delivery
            .selected
            .as_ref()
            .is_none_or(|id| !rows.iter().any(|r| &r.id == id))
        {
            self.delivery.select(rows[0].id.clone());
        }
        let selected = rows
            .iter()
            .find(|r| Some(&r.id) == self.delivery.selected.as_ref())
            .unwrap();
        let mut select = None;
        egui::ComboBox::from_id_salt("delivery-job-picker")
            .width(ui.available_width())
            .truncate()
            .selected_text(format!(
                "{} · {} · {}",
                selected.state.label(),
                selected.project,
                &selected.id[..8]
            ))
            .show_ui(ui, |ui| {
                for r in &rows {
                    let label = format!("{} · {} · {}", r.state.label(), r.project, &r.id[..8]);
                    if ui
                        .selectable_label(
                            self.delivery.selected.as_ref() == Some(&r.id),
                            RichText::new(label).color(state_color(r.state)),
                        )
                        .on_hover_text(format!(
                            "{} · {} × {} px · {}",
                            r.format(),
                            r.options.width,
                            r.options.height,
                            delivery::timestamp(r.captured)
                        ))
                        .clicked()
                    {
                        select = Some(r.id.clone());
                    }
                }
            });
        if let Some(id) = select {
            self.delivery.select(id);
        }
        if let Some(record) = rows
            .into_iter()
            .find(|r| Some(&r.id) == self.delivery.selected.as_ref())
        {
            self.delivery_details(ui, &record);
        }
    }
    fn delivery_details(&mut self, ui: &mut egui::Ui, r: &Record) {
        ui.separator();
        ui.add(egui::Label::new(RichText::new(&r.project).strong()).truncate())
            .on_hover_text(&r.project);
        ui.label(RichText::new(r.state.label()).color(state_color(r.state)));
        settings_summary(ui, r);
        if r.state.active() {
            ui.add(
                egui::ProgressBar::new(r.completed as f32 / r.total().max(1) as f32).text(format!(
                    "{} / {} frames",
                    r.completed,
                    r.total()
                )),
            );
        }
        design::summary(ui, &r.message);
        design::section(ui, "Output review");
        ui.add(egui::Label::new(r.output.display().to_string()).truncate())
            .on_hover_text(r.output.display().to_string());
        if r.state == State::Completed {
            if self
                .delivery
                .review
                .as_ref()
                .is_none_or(|(id, _)| id != &r.id)
                && self.delivery.review_worker.is_none()
            {
                self.delivery.start_review(r);
            }
            if self.delivery.review_worker.is_some() {
                ui.spinner();
                design::summary(ui, "Checking saved output…");
            }
            if let Some((id, result)) = &self.delivery.review
                && id == &r.id
            {
                match result {
                    Ok(review) => {
                        if self.delivery.texture.is_none()
                            && let Some(image) = &review.image
                        {
                            self.delivery.texture = Some(ui.ctx().load_texture(
                                "delivery-output",
                                image.clone(),
                                egui::TextureOptions::LINEAR,
                            ));
                        }
                        if let Some(texture) = &self.delivery.texture {
                            let width = ui.available_width().min(160.);
                            let (rect, _) = ui.allocate_exact_size(
                                Vec2::new(width, width * 0.75),
                                Sense::hover(),
                            );
                            media_browser_ui::checker(ui.painter(), rect);
                            ui.painter().image(
                                texture.id(),
                                rect,
                                Rect::from_min_max(Pos2::ZERO, Pos2::new(1., 1.)),
                                Color32::WHITE,
                            );
                        }
                        design::summary(ui, &review.message);
                        if review.primary.is_file()
                            && ui
                                .button(if r.kind == Kind::Mp4 {
                                    "Open movie"
                                } else {
                                    "Open exported frame"
                                })
                                .clicked()
                        {
                            self.delivery.action_error = open_output(&review.primary, false)
                                .err()
                                .map(|e| format!("{e:#}"));
                        }
                        if let Some(path) = &review.manifest
                            && path.is_file()
                            && ui.button("Open output manifest").clicked()
                        {
                            self.delivery.action_error =
                                open_output(path, false).err().map(|e| format!("{e:#}"));
                        }
                    }
                    Err(e) => design::hint(ui, &format!("Output unavailable: {e:#}")),
                }
            }
            if ui.button("Check output again").clicked() {
                self.delivery.start_review(r);
            }
        } else {
            design::summary(
                ui,
                "Output is reviewed after successful completion. Failed/cancelled jobs remove their own partial render files.",
            );
        }
        let folder = r.folder();
        if ui
            .add_enabled(folder.is_dir(), egui::Button::new("Reveal output folder"))
            .clicked()
        {
            self.delivery.action_error = open_output(&folder, true).err().map(|e| format!("{e:#}"));
        }
        design::advanced(
            ui,
            ("delivery-details", &r.id),
            "Snapshot & timing",
            format!("Snapshot {} · revision {}", &r.id[..8], r.revision),
            |ui| {
                source_summary(ui, r);
                design::summary(ui, format!("Project ID: {}", r.project_id));
                if let Some(start) = r.started {
                    design::summary(ui, format!("Started {}", delivery::timestamp(start)));
                }
                if let Some(end) = r.finished {
                    design::summary(
                        ui,
                        format!(
                            "Finished {} · {:.2} s elapsed",
                            delivery::timestamp(end),
                            end.saturating_sub(r.started.unwrap_or(end)) as f64 / 1000.
                        ),
                    );
                }
                if r.kind == Kind::Frame {
                    design::summary(
                        ui,
                        if r.setup {
                            "Setup view"
                        } else {
                            "Animated frame"
                        },
                    );
                }
            },
        );
        if let Some(e) = &self.delivery.action_error {
            design::hint(ui, e);
        }
    }
    pub(super) fn start_media_batch(&mut self, parent: PathBuf) -> Result<()> {
        ensure!(
            self.media_ui.worker.is_none() && self.export_job.is_none(),
            "A delivery is already rendering"
        );
        ensure!(!self.media_ui.queue.is_empty(), "Add a snapshot first");
        self.delivery.action_error = None;
        let batch = uuid::Uuid::new_v4().to_string();
        let destination = absolute(&parent)?.join(format!("RigLab-media-{batch}"));
        let mut jobs = std::mem::take(&mut self.media_ui.queue);
        for (i, j) in jobs.iter_mut().enumerate() {
            j.record.batch = Some(batch.clone());
            j.record.output = destination.join(format!("job-{:03}", i + 1));
            self.delivery.update(j.record.clone());
            j.record = self
                .delivery
                .records
                .iter()
                .find(|r| r.id == j.record.id)
                .unwrap()
                .clone();
        }
        let ids = jobs.iter().map(|j| j.record.id.clone()).collect::<Vec<_>>();
        self.delivery.select(ids[0].clone());
        self.delivery.tab = 1;
        let cancel = Arc::new(AtomicBool::new(false));
        let flag = cancel.clone();
        let (tx, rx) = mpsc::channel();
        std::thread::spawn(move || {
            let result = delivery::render_batch(&mut jobs, &destination, &flag, |record| {
                let _ = tx.send(MediaEvent::Update(Box::new(record)));
            });
            let _ = tx.send(MediaEvent::Done(result));
        });
        self.media_ui.worker = Some(MediaWorker {
            cancel,
            rx,
            ids,
            message: "Starting render queue".into(),
        });
        Ok(())
    }
    pub(super) fn poll_media(&mut self, ctx: &egui::Context) {
        let mut updates = Vec::new();
        let mut done = None;
        if let Some(w) = &mut self.media_ui.worker {
            loop {
                match w.rx.try_recv() {
                    Ok(MediaEvent::Update(record)) => {
                        w.message = format!(
                            "{} · {} · {}",
                            record.project,
                            record.state.label(),
                            record.message
                        );
                        updates.push(*record);
                    }
                    Ok(MediaEvent::Done(result)) => {
                        done = Some(result);
                        break;
                    }
                    Err(mpsc::TryRecvError::Empty) => break,
                    Err(mpsc::TryRecvError::Disconnected) => {
                        done = Some(Err(anyhow::anyhow!("Render worker stopped")));
                        break;
                    }
                }
            }
            ctx.request_repaint_after(Duration::from_millis(50));
        }
        for r in updates {
            self.delivery.update(r);
        }
        if let Some(result) = done {
            let worker = self.media_ui.worker.take().unwrap();
            if let Err(e) = &result {
                let remaining = self
                    .delivery
                    .records
                    .iter()
                    .filter(|r| worker.ids.contains(&r.id) && r.state.active())
                    .cloned()
                    .collect::<Vec<_>>();
                for mut r in remaining {
                    r.finish(
                        &Err(anyhow::anyhow!("{e:#}")),
                        worker.cancel.load(Ordering::Relaxed),
                    );
                    self.delivery.update(r);
                }
                self.delivery.action_error = Some(format!("Delivery report: {e:#}"));
            }
            let count = |state| {
                self.delivery
                    .records
                    .iter()
                    .filter(|r| worker.ids.contains(&r.id) && r.state == state)
                    .count()
            };
            self.message = format!(
                "Delivery: {} completed · {} failed · {} cancelled · {} skipped",
                count(State::Completed),
                count(State::Failed),
                count(State::Cancelled),
                count(State::Skipped)
            );
            if self.media_ui.close_after {
                self.media_ui.close_after = false;
                self.request(Intent::Close, ctx);
            }
        }
        self.delivery.poll_review(ctx);
    }
}
pub(super) fn absolute(path: &Path) -> Result<PathBuf> {
    Ok(if path.is_absolute() {
        path.into()
    } else {
        std::env::current_dir()?.join(path)
    })
}
fn open_output(path: &Path, reveal: bool) -> Result<()> {
    ensure!(path.exists(), "Output no longer exists");
    let path = absolute(path)?;
    let mut command = std::process::Command::new("/usr/bin/open");
    if reveal {
        command.arg("-R");
    }
    let status = command
        .arg(path)
        .status()
        .context("Could not open output in macOS")?;
    ensure!(status.success(), "macOS could not open this output");
    Ok(())
}
