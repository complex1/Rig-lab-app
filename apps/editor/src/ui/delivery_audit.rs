use super::*;
use crate::{
    delivery::{self, Kind, Record, State, Store},
    media_jobs::OutputKind,
};
use std::sync::atomic::{AtomicBool, Ordering};
fn drain(lab: &mut Lab, ctx: &egui::Context) -> Result<()> {
    let start = Instant::now();
    while lab.media_ui.worker.is_some() || lab.export_job.is_some() {
        lab.poll_media(ctx);
        lab.poll_export(ctx);
        ensure!(
            start.elapsed() < Duration::from_secs(25),
            "Delivery audit timed out"
        );
        std::thread::sleep(Duration::from_millis(2));
    }
    Ok(())
}
impl Lab {
    pub(crate) fn audit_delivery(&mut self, ctx: &egui::Context) -> Result<serde_json::Value> {
        ensure!(
            self.media_ui.worker.is_none() && self.export_job.is_none(),
            "Audit requires idle delivery"
        );
        let original = self.document.clone();
        let history = std::mem::take(&mut self.history);
        let file = self.file.clone();
        let options = self.export_options.clone();
        let backend = self.backend;
        let old_delivery =
            std::mem::replace(&mut self.delivery, delivery_ui::DeliveryUi::new(false));
        let old_media = std::mem::replace(&mut self.media_ui, media_ui::MediaUi::new(&original, 3));
        let prefs = self.workspace.prefs.clone();
        let setup = self.setup;
        let frame = self.frame;
        let message = self.message.clone();
        let result = (|| -> Result<serde_json::Value> {
            let package = self
                .smoke_path
                .as_ref()
                .context("Delivery audit requires smoke-test")?
                .with_extension("delivery.riglab");
            ensure!(!package.exists(), "Use a new audit path");
            let dir = package.with_extension("delivery");
            std::fs::create_dir(&dir)?;
            let mut d = crate::drawing::learning_document()?;
            d.name = "Delivery Studio".into();
            let wav = pcm16_wav(
                &(0..8000)
                    .map(|i| ((i as f64 * 0.13).sin() * 3000.) as i16)
                    .collect::<Vec<_>>(),
                8000,
                1,
            )?;
            History::default().execute(
                &mut d,
                "Timing audio",
                MediaEdit::ImportAudio {
                    name: "Timing.wav".into(),
                    bytes: wav,
                    start: 0,
                }
                .into(),
            )?;
            project_io::save(&package, &d)?;
            let source = std::fs::read(&package)?;
            self.document = d.clone();
            self.file = Some(package.clone());
            self.history = History::default();
            self.setup = false;
            self.frame = 0.;
            self.backend = Backend::Cpu;
            self.delivery.store = Some(Store::open(dir.join("history"))?);
            self.delivery.records.clear();
            let mut cases = Vec::new();
            let mut pass = |name: &str| cases.push(serde_json::json!({"case":name,"passed":true}));
            self.media_ui.kind = OutputKind::Png;
            self.media_ui.options = crate::sequence::ExportOptions::for_document(&d);
            self.media_ui.options.end = 3;
            self.media_ui.options.width = 96;
            self.media_ui.options.height = 72;
            self.add_delivery_snapshot()?;
            let first = self.media_ui.queue[0].record.clone();
            self.document.name = "Edited after capture".into();
            self.media_ui.options.width = 128;
            ensure!(
                self.media_ui.queue[0].snapshot.document == d
                    && self.media_ui.queue[0].record.options.width == 96
                    && first.project == "Delivery Studio",
                "Queue did not freeze project/settings"
            );
            pass("snapshot-captures-project-settings-and-identity");
            self.document = d.clone();
            self.media_ui.options.width = 96;
            self.media_ui.options.color = ColorOutput {
                profile: OutputProfile::DisplayP3,
                format: ImageFormat::Png16,
            };
            self.add_delivery_snapshot()?;
            ensure!(
                self.media_ui.queue[0].record.id != self.media_ui.queue[1].record.id,
                "Snapshot IDs collide"
            );
            pass("each-snapshot-has-independent-identity");
            self.start_media_batch(dir.clone())?;
            self.document = Document::new("Other active project", 96, 72)?;
            let other = self.document.clone();
            drain(self, ctx)?;
            ensure!(
                self.document == other && self.history.undo_len() == 0,
                "Rendering changed active project"
            );
            pass("background-batch-preserves-active-project-and-history");
            let completed = self
                .delivery
                .records
                .iter()
                .filter(|r| r.state == State::Completed)
                .cloned()
                .collect::<Vec<_>>();
            ensure!(completed.len() == 2, "Image batch did not finish");
            pass("image-jobs-retain-individual-completed-outcomes");
            ensure!(
                completed
                    .iter()
                    .all(|r| r.project_id == d.document_id && r.project == "Delivery Studio"),
                "Results followed active project instead of snapshot"
            );
            pass("results-retain-origin-project-after-context-change");
            for r in &completed {
                let review = delivery::review(r)?;
                ensure!(
                    review.image.is_some() && review.manifest.is_some(),
                    "PNG review missing actual output"
                );
            }
            pass("png8-and-png16-output-review-reads-exported-images");
            let persisted = Store::open(self.delivery.store.as_ref().unwrap().directory.clone())?
                .load()?
                .0;
            ensure!(
                persisted.len() == 2 && persisted.iter().all(|r| r.state == State::Completed),
                "History round trip lost outcomes"
            );
            pass("completed-history-survives-store-reopen");
            let first_record = self
                .delivery
                .records
                .iter()
                .find(|r| r.id == first.id)
                .unwrap()
                .clone();
            let expected = first_record.output.join("frame_000002.png");
            let bytes = std::fs::read(&expected)?;
            std::fs::remove_file(&expected)?;
            ensure!(
                delivery::review(&first_record).is_err(),
                "Missing final frame was accepted"
            );
            std::fs::write(&expected, bytes)?;
            pass("missing-output-is-visible-without-changing-completed-status");
            let manifest = first_record.manifest().unwrap();
            let bytes = std::fs::read(&manifest)?;
            std::fs::write(&manifest, b"{\"document_id\":\"different\"}")?;
            ensure!(
                delivery::review(&first_record).is_err(),
                "Wrong manifest was accepted"
            );
            std::fs::write(&manifest, bytes)?;
            pass("output-review-rejects-mismatched-manifest");
            self.document = d.clone();
            self.export_options = self.media_ui.options.clone();
            self.export_options.color = ColorOutput {
                profile: OutputProfile::Srgb,
                format: ImageFormat::Exr32,
            };
            self.start_export(dir.clone())?;
            drain(self, ctx)?;
            let exr = self
                .delivery
                .records
                .iter()
                .find(|r| r.options.color.format == ImageFormat::Exr32)
                .unwrap();
            ensure!(
                exr.state == State::Completed && delivery::review(exr)?.image.is_none(),
                "EXR delivery history is wrong"
            );
            pass("direct-sequence-export-records-history-and-exr-review");
            self.document.name = "Still frame study".into();
            self.document.color_output = ColorOutput::default();
            self.export_frame_to(dir.join("still.png"))?;
            let still = self
                .delivery
                .records
                .iter()
                .find(|r| r.kind == Kind::Frame)
                .unwrap();
            ensure!(
                still.state == State::Completed
                    && still.total() == 1
                    && delivery::review(still)?.image.is_some(),
                "Still output was not recorded"
            );
            pass("direct-frame-export-records-saved-image-and-view");
            self.media_ui.options.color = ColorOutput::default();
            self.media_ui.kind = OutputKind::Png;
            for _ in 0..3 {
                self.add_delivery_snapshot()?;
            }
            let mut jobs = std::mem::take(&mut self.media_ui.queue);
            let cancel = AtomicBool::new(false);
            let second = jobs[1].record.id.clone();
            let cancel_dir = dir.join("cancelled-batch");
            for (i, j) in jobs.iter_mut().enumerate() {
                j.record.output = cancel_dir.join(format!("job-{i}"));
                j.record.session = self.delivery.store.as_ref().unwrap().session.clone();
            }
            delivery::render_batch(&mut jobs, &cancel_dir, &cancel, |r| {
                if r.id == second && r.completed == 1 {
                    cancel.store(true, Ordering::Relaxed);
                }
                self.delivery.update(r);
            })?;
            ensure!(
                jobs.iter().map(|j| j.record.state).collect::<Vec<_>>()
                    == vec![State::Completed, State::Cancelled, State::Skipped],
                "Cancellation lost individual outcomes"
            );
            pass("cancel-records-completed-active-cancelled-and-skipped-jobs");
            ensure!(
                jobs[0].record.primary().is_file()
                    && !jobs[1].record.output.exists()
                    && !jobs[2].record.output.exists(),
                "Cancel cleanup changed completed output"
            );
            pass("cancellation-retains-completed-output-and-cleans-partials");
            self.add_delivery_snapshot()?;
            let blocked = dir.join("not-a-folder");
            std::fs::write(&blocked, b"owned failure fixture")?;
            self.start_media_batch(blocked)?;
            drain(self, ctx)?;
            ensure!(
                self.delivery
                    .records
                    .iter()
                    .any(|r| r.state == State::Failed),
                "Worker failure not recorded"
            );
            pass("batch-start-failure-records-failed-job");
            let store = self.delivery.store.as_ref().unwrap();
            let second_store = Store::open(store.directory.clone())?;
            let mut interrupted = Record::capture(
                &d,
                crate::sequence::ExportOptions::for_document(&d),
                Kind::Images,
                None,
                0,
                true,
            );
            interrupted.output = dir.join("interrupted");
            interrupted.session = second_store.session.clone();
            interrupted.start();
            second_store.save(&interrupted)?;
            ensure!(
                store
                    .load()?
                    .0
                    .iter()
                    .find(|r| r.id == interrupted.id)
                    .unwrap()
                    .state
                    == State::Running,
                "Live session marked interrupted"
            );
            pass("independent-live-window-history-is-not-marked-interrupted");
            drop(second_store);
            ensure!(
                store
                    .load()?
                    .0
                    .iter()
                    .find(|r| r.id == interrupted.id)
                    .unwrap()
                    .state
                    == State::Interrupted,
                "Ended session still appears running"
            );
            pass("ended-session-loads-as-interrupted-without-resuming");
            std::fs::write(store.directory.join("job-corrupt.json"), b"invalid")?;
            ensure!(
                !store.load()?.1.is_empty(),
                "Corrupt record silently ignored"
            );
            pass("corrupt-history-record-surfaces-warning");
            self.media_ui.kind = OutputKind::Mp4;
            self.media_ui.options.width = 95;
            ensure!(
                self.add_delivery_snapshot().is_err() && self.media_ui.queue.is_empty(),
                "Odd MP4 dimensions queued"
            );
            pass("mp4-even-size-preflight-preserves-queue");
            self.media_ui.options.width = 96;
            self.document.name = "Video delivery study".into();
            self.add_delivery_snapshot()?;
            self.start_media_batch(dir.clone())?;
            drain(self, ctx)?;
            let video = self
                .delivery
                .records
                .iter()
                .find(|r| r.kind == Kind::Mp4)
                .unwrap();
            ensure!(
                video.state == State::Completed
                    && video.audio
                    && delivery::review(video)?.primary.is_file(),
                "MP4 output did not complete with audio"
            );
            pass("mp4-history-and-output-review-use-effective-encoding-settings");
            self.delivery.refresh();
            self.delivery.tab = 1;
            self.delivery.filter = 0;
            self.delivery.search.clear();
            let before = self.document.clone();
            let rev = self.history.revision();
            let undo = self.history.undo_len();
            let testctx = egui::Context::default();
            for width in [290., 400.] {
                let _ = testctx.run_ui(
                    egui::RawInput {
                        screen_rect: Some(Rect::from_min_size(Pos2::ZERO, Vec2::new(width, 900.))),
                        ..Default::default()
                    },
                    |ui| self.delivery_panel(ui),
                );
            }
            ensure!(
                self.document == before
                    && self.history.revision() == rev
                    && self.history.undo_len() == undo,
                "History inspection authored edits"
            );
            pass("history-filter-selection-and-compact-inspection-are-ui-only");
            ensure!(
                std::fs::read(&package)? == source,
                "Practice source changed"
            );
            pass("delivery-preserves-source-project-file");
            Ok(
                serde_json::json!({"version":env!("CARGO_PKG_VERSION"),"schema":17,"cases":cases,"practice_project":package,"history_directory":self.delivery.store.as_ref().unwrap().directory,"source_file_unchanged":true,"physical_audio_device_tested":false,"actual_cpu_exports":true,"actual_ffmpeg_video":true}),
            )
        })();
        // Audit uses only its owned workers and files; restore the user's live state.
        self.media_ui = old_media;
        self.delivery = old_delivery;
        self.document = original;
        self.history = history;
        self.file = file;
        self.export_options = options;
        self.backend = backend;
        self.workspace.prefs = prefs;
        self.setup = setup;
        self.frame = frame;
        self.message = message;
        self.refresh_pose();
        result
    }
}
