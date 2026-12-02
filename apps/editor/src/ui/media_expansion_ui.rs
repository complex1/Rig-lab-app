use super::*;
use crate::{
    recording,
    speech::{self, Recognizer},
};
use std::{
    collections::BTreeMap,
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
};
pub(super) struct Cancel(pub Arc<AtomicBool>, pub Option<std::thread::JoinHandle<()>>);
impl Drop for Cancel {
    fn drop(&mut self) {
        self.0.store(true, Ordering::Relaxed);
        if let Some(handle) = self.1.take() {
            let _ = handle.join();
        }
    }
}
pub(super) struct SpeechWorker {
    pub _cancel: Cancel,
    pub rx: Receiver<Result<Vec<VisemeSpan>>>,
}
pub(super) struct LipReview {
    pub owner: String,
    pub revision: u64,
    pub clip: Id,
    pub group: Id,
    pub spans: Vec<VisemeSpan>,
    pub cues: Vec<MouthCue>,
}
#[derive(Default)]
pub(super) struct SpeechUi {
    pub tool: Option<PathBuf>,
    pub recognizer: Recognizer,
    pub dialog: String,
    pub mapping: BTreeMap<Viseme, Option<Id>>,
    pub worker: Option<SpeechWorker>,
    pub review: Option<LipReview>,
    pub context: Option<(String, u64, Id, Id)>,
    pub status: String,
    pub replace: bool,
    pub preview: bool,
    pub page: usize,
    pub rectangles: BTreeMap<String, Rect>,
}
#[derive(Default)]
pub(super) struct RecordingUi {
    pub recorder: Option<recording::Recorder>,
    pub take: Option<recording::Take>,
    pub owner: String,
    pub start: u32,
    pub limit: u32,
    pub name: String,
    pub status: String,
}
#[derive(Default)]
pub(super) struct ExpansionUi {
    pub speech: SpeechUi,
    pub recording: RecordingUi,
    pub manual: bool,
}
impl Lab {
    pub(super) fn start_recording(&mut self) -> Result<()> {
        ensure!(
            self.art.media.recording.recorder.is_none() && self.art.media.recording.take.is_none(),
            "Insert or discard the current take first"
        );
        ensure!(
            !self.action_open(),
            "Return to the shot before recording audio"
        );
        self.playing = false;
        self.audio_player.stop();
        let r = &mut self.art.media.recording;
        r.limit = r.limit.clamp(1, 120);
        r.owner = self.document.document_id.clone();
        r.start = self.frame as u32;
        r.recorder = Some(recording::Recorder::start(r.limit)?);
        r.status = "Waiting for microphone permission / input…".into();
        Ok(())
    }
    pub(super) fn recording_panel(&mut self, ui: &mut egui::Ui) {
        design::section(ui, "Voice recording");
        let active = self.art.media.recording.recorder.is_some();
        if !active && self.art.media.recording.take.is_none() {
            if self.art.media.recording.limit == 0 {
                self.art.media.recording.limit = 30;
            }
            design::number(
                ui,
                "Maximum take",
                &mut self.art.media.recording.limit,
                " s",
                1..=120,
                1.,
            );
            design::summary(
                ui,
                "System default microphone · 48 kHz mono · Stop creates a reviewable take",
            );
            let start = design::button(ui, design::Icon::Plus, "Start recording", true);
            self.art
                .media
                .speech
                .rectangles
                .insert("record-start".into(), start.rect);
            if start.clicked()
                && let Err(e) = self.start_recording()
            {
                self.art.media.recording.status = e.to_string();
            }
        }
        if active {
            let result = self.art.media.recording.recorder.as_mut().unwrap().status();
            match result {
                Ok((s, done)) => {
                    self.art.media.recording.status = format!(
                        "{} · {:.1} s · peak {:.0} dBFS",
                        s.phase, s.elapsed, s.peak_db
                    );
                    if done {
                        let recorder = self.art.media.recording.recorder.take().unwrap();
                        match recorder.finish() {
                            Ok(take) => {
                                self.art.media.recording.name = "Voice take".into();
                                self.art.media.recording.take = Some(take);
                                self.art.media.recording.status =
                                    "Take ready · not inserted".into();
                            }
                            Err(e) => self.art.media.recording.status = e.to_string(),
                        }
                    }
                }
                Err(e) => {
                    self.art.media.recording.recorder = None;
                    self.art.media.recording.status = e.to_string();
                }
            }
            ui.ctx().request_repaint_after(Duration::from_millis(50));
            ui.horizontal(|ui| {
                let button = ui.button("Stop & review");
                self.art
                    .media
                    .speech
                    .rectangles
                    .insert("record-stop".into(), button.rect);
                if button.clicked()
                    && let Some(r) = &mut self.art.media.recording.recorder
                    && let Err(e) = r.stop()
                {
                    self.art.media.recording.status = e.to_string();
                }
                let button = ui.button("Cancel recording");
                self.art
                    .media
                    .speech
                    .rectangles
                    .insert("record-cancel".into(), button.rect);
                if button.clicked() {
                    self.art.media.recording.recorder = None;
                    self.art.media.recording.status =
                        "Recording cancelled · no project changes".into();
                }
            });
        }
        if self.art.media.recording.take.is_some() {
            ui.text_edit_singleline(&mut self.art.media.recording.name);
            let info = wav_info(&self.art.media.recording.take.as_ref().unwrap().audio.bytes).ok();
            if let Some(info) = info {
                design::summary(
                    ui,
                    format!(
                        "{:.2} s · {} Hz · mono · insert at frame {}",
                        info.frames as f64 / info.rate as f64,
                        info.rate,
                        self.art.media.recording.start
                    ),
                );
            }
            ui.horizontal_wrapped(|ui| {
                if ui.button("Audition take").clicked()
                    && let Err(e) = self.art.media.recording.take.as_mut().unwrap().audition()
                {
                    self.art.media.recording.status = e.to_string();
                }
                let button = ui.button("Insert take");
                self.art
                    .media
                    .speech
                    .rectangles
                    .insert("record-insert".into(), button.rect);
                if button.clicked()
                    && let Err(e) = self.insert_recording()
                {
                    self.art.media.recording.status = e.to_string();
                }
                let button = ui.button("Discard take");
                self.art
                    .media
                    .speech
                    .rectangles
                    .insert("record-discard".into(), button.rect);
                if button.clicked() {
                    self.art.media.recording.take = None;
                    self.art.media.recording.status = "Take discarded · no project changes".into();
                }
            });
        }
        if !self.art.media.recording.status.is_empty() {
            design::summary(ui, &self.art.media.recording.status);
        }
    }
    pub(super) fn insert_recording(&mut self) -> Result<()> {
        let r = &self.art.media.recording;
        ensure!(
            r.owner == self.document.document_id,
            "Take belongs to another project"
        );
        let a = &r.take.as_ref().context("Record a take first")?.audio;
        let edit = MediaEdit::ImportDecodedAudio {
            name: r.name.clone(),
            bytes: a.bytes.clone(),
            original: a.original.clone(),
            format: a.format.clone(),
            adapter: a.adapter.clone(),
            start: r.start,
        };
        ensure!(
            self.media_edit("Insert voice take", edit),
            "Voice take could not be inserted: {}",
            self.message
        );
        self.history.commit();
        self.media_ui.selected_clip = self.document.media.clips.keys().next_back().copied();
        self.art.media.recording.take = None;
        self.art.media.recording.status =
            "Voice take inserted · Undo removes the clip and original".into();
        Ok(())
    }
    pub(super) fn begin_phonetic(&mut self, clip: Id, group: Id) -> Result<()> {
        ensure!(
            !self.action_open(),
            "Return to the shot before analyzing lip sync"
        );
        let wav = self.document.media.clip_wav(clip)?;
        let s = &mut self.art.media.speech;
        s.worker = None;
        s.review = None;
        s.preview = false;
        s.context = Some((
            self.document.document_id.clone(),
            self.history.revision(),
            clip,
            group,
        ));
        let cancel = Arc::new(AtomicBool::new(false));
        let flag = cancel.clone();
        let (rec, dialog) = (s.recognizer, s.dialog.clone());
        let tool = s.tool.clone().unwrap_or_else(crate::speech::tool_path);
        let (tx, rx) = mpsc::channel();
        let handle = std::thread::spawn(move || {
            let _ = tx.send(speech::analyze_with(&tool, &wav, rec, &dialog, &flag));
        });
        s.worker = Some(SpeechWorker {
            _cancel: Cancel(cancel, Some(handle)),
            rx,
        });
        s.status = "Analyzing the trimmed source locally…".into();
        Ok(())
    }
    pub(super) fn rebuild_lip_review(&mut self) -> Result<()> {
        let s = &mut self.art.media.speech;
        let r = s
            .review
            .as_mut()
            .context("Analyze or import a phonetic result first")?;
        ensure!(
            r.owner == self.document.document_id && r.revision == self.history.revision(),
            "Project changed after analysis; analyze again before applying"
        );
        r.cues = self.document.media.lip_sync_draft(
            &self.document,
            r.clip,
            r.group,
            &r.spans,
            &s.mapping,
        )?;
        Ok(())
    }
    pub(super) fn match_mouth_names(&mut self, group: Id) -> Result<()> {
        let children = self
            .document
            .root
            .find(group)
            .context("Choose a mouth switch")?
            .children()?;
        let mapping = &mut self.art.media.speech.mapping;
        for shape in Viseme::ALL {
            let exact = format!("{shape:?}");
            let found = children
                .iter()
                .filter(|n| n.name.eq_ignore_ascii_case(&exact))
                .collect::<Vec<_>>();
            if found.len() == 1 {
                mapping.insert(shape, Some(found[0].id));
            }
        }
        Ok(())
    }
    pub(super) fn lip_candidate(&self) -> Result<Document> {
        let s = &self.art.media.speech;
        let r = s.review.as_ref().context("Analyze first")?;
        ensure!(
            r.owner == self.document.document_id && r.revision == self.history.revision(),
            "Project changed after analysis; analyze again"
        );
        ensure!(
            self.media_ui.selected_clip == Some(r.clip) && self.media_ui.group == Some(r.group),
            "Audio clip or mouth target changed; analyze again"
        );
        let mut d = self.document.clone();
        History::default().execute(
            &mut d,
            "Review lip sync",
            MediaEdit::ApplyLipSync {
                clip: r.clip,
                group: r.group,
                cues: r.cues.clone(),
                replace: s.replace,
            }
            .into(),
        )?;
        Ok(d)
    }
    pub(super) fn lip_preview_document(&self) -> Option<Document> {
        if self.art.media.speech.preview && !self.setup {
            self.lip_candidate().ok()
        } else {
            None
        }
    }
    pub(super) fn apply_lip_review(&mut self) -> Result<()> {
        self.lip_candidate()?;
        let s = &self.art.media.speech;
        let r = s.review.as_ref().unwrap();
        let e = MediaEdit::ApplyLipSync {
            clip: r.clip,
            group: r.group,
            cues: r.cues.clone(),
            replace: s.replace,
        };
        ensure!(
            self.media_edit("Apply phonetic lip sync", e),
            "Could not apply lip sync: {}",
            self.message
        );
        self.history.commit();
        let s = &mut self.art.media.speech;
        s.review = None;
        s.preview = false;
        s.status = "Phonetic timing applied · one Undo".into();
        Ok(())
    }
    pub(super) fn phonetic_panel(
        &mut self,
        ui: &mut egui::Ui,
        clip: Id,
        group: Id,
        children: &[Node],
    ) {
        design::section(ui, "Phonetic lip sync");
        if let Some(worker) = &self.art.media.speech.worker {
            match worker.rx.try_recv() {
                Ok(result) => {
                    self.art.media.speech.worker = None;
                    match result {
                        Ok(spans) => {
                            if let Some((owner, revision, clip, group)) =
                                self.art.media.speech.context.clone()
                            {
                                self.art.media.speech.review = Some(LipReview {
                                    owner,
                                    revision,
                                    clip,
                                    group,
                                    spans,
                                    cues: Vec::new(),
                                });
                            }
                            self.art.media.speech.status =
                                "Analysis ready · map mouth shapes, review timing, then apply"
                                    .into();
                            let _ = self.rebuild_lip_review();
                        }
                        Err(e) => self.art.media.speech.status = format!("{e:#}"),
                    }
                }
                Err(mpsc::TryRecvError::Disconnected) => {
                    self.art.media.speech.worker = None;
                    self.art.media.speech.status = "Analysis stopped".into();
                }
                Err(mpsc::TryRecvError::Empty) => {
                    ui.ctx().request_repaint_after(Duration::from_millis(40))
                }
            }
        }
        if self.art.media.speech.review.is_some() {
            self.lip_review_controls(ui, clip, group, children);
            let missing = self
                .art
                .media
                .speech
                .review
                .as_ref()
                .is_some_and(|r| r.cues.is_empty());
            egui::CollapsingHeader::new("Mouth mapping · A–H and rest X")
                .id_salt(("mouth-map", true))
                .default_open(missing)
                .show(ui, |ui| self.lip_mapping(ui, group, children));
            ui.collapsing("Analyze again / settings", |ui| {
                self.lip_analysis(ui, clip, group)
            });
        } else {
            self.lip_analysis(ui, clip, group);
            ui.collapsing("Mouth mapping · A–H and rest X", |ui| {
                self.lip_mapping(ui, group, children)
            });
        }
        if !self.art.media.speech.status.is_empty() {
            design::summary(ui, &self.art.media.speech.status);
        }
        ui.collapsing("Speech tool setup",|ui|{
            design::summary(ui,format!("Rhubarb: {}",self.art.media.speech.tool.clone().unwrap_or_else(crate::speech::tool_path).display()));
            if ui.button("Choose Rhubarb executable…").clicked() && let Some(path)=rfd::FileDialog::new().pick_file() {self.art.media.speech.tool=Some(path);}
            if self.art.media.speech.tool.is_some() && ui.button("Use detected tool").clicked() {self.art.media.speech.tool=None;}
            ui.hyperlink_to("Get the offline speech tool","https://github.com/DanielSWolf/rhubarb-lip-sync/releases/tag/v1.14.0");
            design::hint(ui,"Audio analysis stays local. The optional Rhubarb tool and models must remain together. The official Intel macOS build may need Rosetta on Apple Silicon. Import JSON is also available for results prepared on another computer.");
        });
    }
    fn lip_analysis(&mut self, ui: &mut egui::Ui, clip: Id, group: Id) {
        let busy = self.art.media.speech.worker.is_some();
        design::property(ui, "Recognition", |ui| {
            egui::ComboBox::from_id_salt("phonetic-mode")
                .width(ui.available_width())
                .truncate()
                .selected_text(self.art.media.speech.recognizer.label())
                .show_ui(ui, |ui| {
                    for r in [Recognizer::Phonetic, Recognizer::English] {
                        ui.selectable_value(&mut self.art.media.speech.recognizer, r, r.label());
                    }
                })
                .response
        });
        ui.collapsing("Dialog text (optional)", |ui| {
            ui.add(
                egui::TextEdit::multiline(&mut self.art.media.speech.dialog)
                    .desired_rows(3)
                    .char_limit(64000)
                    .hint_text("Words spoken in the recording; helps English recognition"),
            );
        });
        ui.horizontal_wrapped(|ui| {
            let analyze = ui.add_enabled(!busy, egui::Button::new("Analyze speech"));
            self.art
                .media
                .speech
                .rectangles
                .insert("analyze".into(), analyze.rect);
            if analyze.clicked()
                && let Err(e) = self.begin_phonetic(clip, group)
            {
                self.art.media.speech.status = e.to_string();
            }
            if busy && ui.button("Cancel analysis").clicked() {
                self.art.media.speech.worker = None;
                self.art.media.speech.status = "Analysis cancelled · project unchanged".into();
            }
            if !busy
                && ui.button("Import Rhubarb JSON").clicked()
                && let Some(path) = rfd::FileDialog::new()
                    .add_filter("Phonetic mouth spans", &["json"])
                    .pick_file()
            {
                let result = (|| -> Result<Vec<VisemeSpan>> {
                    ensure!(
                        std::fs::metadata(&path)?.len() <= 8 * 1024 * 1024,
                        "JSON exceeds 8 MiB"
                    );
                    let wav = self.document.media.clip_wav(clip)?;
                    let info = wav_info(&wav)?;
                    speech::parse(&std::fs::read(path)?, info.frames as f64 / info.rate as f64)
                })();
                match result {
                    Ok(spans) => {
                        self.art.media.speech.review = Some(LipReview {
                            owner: self.document.document_id.clone(),
                            revision: self.history.revision(),
                            clip,
                            group,
                            spans,
                            cues: Vec::new(),
                        });
                        let _ = self.rebuild_lip_review();
                    }
                    Err(e) => self.art.media.speech.status = e.to_string(),
                }
            }
        });
        design::summary(
            ui,
            "Local Rhubarb analysis · no upload · timing is a draft, not a speech transcript",
        );
    }
    fn lip_mapping(&mut self, ui: &mut egui::Ui, group: Id, children: &[Node]) {
        if ui.button("Match exact A–X drawing names").clicked() {
            let _ = self.match_mouth_names(group);
            if let Err(e) = self.rebuild_lip_review() {
                self.art.media.speech.status = e.to_string();
            }
        }
        let mut mapped = false;
        ui.vertical(|ui| {
            for shape in Viseme::ALL {
                let mut selected = self.art.media.speech.mapping.get(&shape).copied();
                let label = match selected {
                    None => "Choose drawing",
                    Some(None) => "Blank",
                    Some(Some(id)) => children
                        .iter()
                        .find(|n| n.id == id)
                        .map_or("Missing drawing", |n| n.name.as_str()),
                };
                design::property(ui, shape.label(), |ui| {
                    egui::ComboBox::from_id_salt(("phoneme-map", shape))
                        .width(ui.available_width())
                        .truncate()
                        .selected_text(label)
                        .show_ui(ui, |ui| {
                            mapped |= ui
                                .selectable_value(&mut selected, Some(None), "Blank")
                                .changed();
                            for n in children {
                                mapped |= ui
                                    .selectable_value(&mut selected, Some(Some(n.id)), &n.name)
                                    .changed();
                            }
                        })
                        .response
                });
                if let Some(selected) = selected {
                    self.art.media.speech.mapping.insert(shape, selected);
                }
            }
        });
        if mapped && let Err(e) = self.rebuild_lip_review() {
            self.art.media.speech.status = e.to_string();
        }
        design::summary(
            ui,
            "Map drawings first; changing a mapping rebuilds generated timing. Edit individual rows afterward.",
        );
    }
    fn lip_review_controls(&mut self, ui: &mut egui::Ui, clip: Id, group: Id, children: &[Node]) {
        let r = self.art.media.speech.review.as_ref().unwrap();
        let stale = r.owner != self.document.document_id
            || r.revision != self.history.revision()
            || r.clip != clip
            || r.group != group;
        let spans = r.spans.len();
        let cue_count = r.cues.len();
        design::summary(
            ui,
            format!(
                "{spans} detected spans / {cue_count} frame cues{}",
                if stale {
                    " · stale: analyze again"
                } else {
                    ""
                }
            ),
        );
        ui.checkbox(
            &mut self.art.media.speech.replace,
            "Replace this clip's existing mouth cues",
        );
        ui.add_enabled(
            !stale && !self.setup,
            egui::Checkbox::new(&mut self.art.media.speech.preview, "Preview draft on stage"),
        );
        let plan = self.lip_candidate();
        if let Err(e) = &plan {
            design::summary(ui, e.to_string());
        }
        let mut apply = false;
        let mut discard = false;
        ui.horizontal_wrapped(|ui| {
            let button = ui.add_enabled(
                !stale && plan.is_ok(),
                egui::Button::new("Apply reviewed cues"),
            );
            self.art
                .media
                .speech
                .rectangles
                .insert("apply".into(), button.rect);
            apply = button.clicked();
            discard = ui.button("Discard draft").clicked();
        });
        if discard {
            self.art.media.speech.review = None;
            self.art.media.speech.preview = false;
            return;
        }
        if apply {
            if let Err(e) = self.apply_lip_review() {
                self.art.media.speech.status = e.to_string();
            }
            return;
        }
        let shot = self.document.animation.shot.clone();
        let (strip, response) =
            ui.allocate_exact_size(Vec2::new(ui.available_width(), 32.), Sense::click());
        self.art
            .media
            .speech
            .rectangles
            .insert("cue-strip".into(), strip);
        ui.painter().rect_filled(strip, 3., design::BACKGROUND);
        let to_x = |f: u32| {
            strip.left()
                + (f as f32 - shot.start as f32) / (shot.end - shot.start).max(1) as f32
                    * strip.width()
        };
        for cue in &self.art.media.speech.review.as_ref().unwrap().cues {
            let r = Rect::from_min_max(
                Pos2::new(to_x(cue.start), strip.top() + 3.),
                Pos2::new(to_x(cue.end), strip.bottom() - 3.),
            )
            .intersect(strip);
            if r.width() > 0. {
                ui.painter().rect_filled(
                    r.shrink2(Vec2::new(0.5, 0.)),
                    2.,
                    if cue.viseme.is_some_and(|v| (v as u8).is_multiple_of(2)) {
                        ACCENT
                    } else {
                        Color32::from_rgb(73, 127, 128)
                    },
                );
                if r.width() > 12. {
                    ui.painter().text(
                        r.center(),
                        egui::Align2::CENTER_CENTER,
                        cue.viseme.map_or("?".into(), |v| format!("{v:?}")),
                        FontId::proportional(10.),
                        design::BACKGROUND,
                    );
                }
            }
        }
        let x = to_x(self.frame as u32);
        ui.painter().line_segment(
            [Pos2::new(x, strip.top()), Pos2::new(x, strip.bottom())],
            Stroke::new(1.5, Color32::WHITE),
        );
        if response.clicked()
            && let Some(p) = response.interact_pointer_pos()
        {
            self.seek(
                (shot.start as f32
                    + ((p.x - strip.left()) / strip.width()).clamp(0., 1.)
                        * (shot.end - shot.start - 1) as f32)
                    .round() as u32,
            );
        }
        response.on_hover_text("Click to seek · edit timing and mouth drawings in the rows below");
        let s = &mut self.art.media.speech;
        let pages = cue_count.div_ceil(4).max(1);
        s.page = s.page.min(pages - 1);
        ui.horizontal(|ui| {
            if ui
                .add_enabled(s.page > 0, egui::Button::new("Previous"))
                .clicked()
            {
                s.page -= 1;
            }
            ui.label(format!("{} / {pages}", s.page + 1));
            if ui
                .add_enabled(s.page + 1 < pages, egui::Button::new("Next"))
                .clicked()
            {
                s.page += 1;
            }
        });
        let mut remove = None;
        let begin = s.page * 4;
        if let Some(r) = &mut s.review {
            for (i, c) in r.cues.iter_mut().enumerate().skip(begin).take(4) {
                ui.push_id(i, |ui| {
                    ui.horizontal(|ui| {
                        ui.label(c.viseme.map_or("Manual", Viseme::label));
                        if ui.small_button("Seek").clicked() {
                            self.frame = c.start as f64;
                            self.playing = false;
                        }
                        if ui.small_button("Remove").clicked() {
                            remove = Some(i);
                        }
                    });
                    ui.horizontal(|ui| {
                        ui.add(
                            egui::DragValue::new(&mut c.start)
                                .prefix("In ")
                                .suffix(" f")
                                .range(0..=MAX_FRAME - 1),
                        );
                        ui.add(
                            egui::DragValue::new(&mut c.end)
                                .prefix("Out ")
                                .suffix(" f")
                                .range(1..=MAX_FRAME),
                        );
                    });
                    egui::ComboBox::from_id_salt(("review-mouth", i))
                        .width(ui.available_width())
                        .truncate()
                        .selected_text(
                            c.child
                                .and_then(|id| children.iter().find(|n| n.id == id))
                                .map_or("Blank", |n| n.name.as_str()),
                        )
                        .show_ui(ui, |ui| {
                            ui.selectable_value(&mut c.child, None, "Blank");
                            for n in children {
                                ui.selectable_value(&mut c.child, Some(n.id), &n.name);
                            }
                        });
                });
            }
            if let Some(i) = remove {
                r.cues.remove(i);
            }
        }
    }
}

impl Lab {
    pub(super) fn original_media_panel(&mut self, ui: &mut egui::Ui, mut owner: Id) {
        let mut source = self.document.media.sources.get(&owner);
        while source.is_none() {
            let Some((parent, _)) = self.document.parent_of(owner) else {
                break;
            };
            owner = parent;
            source = self.document.media.sources.get(&owner);
        }
        let Some(source) = source.cloned() else {
            return;
        };
        let Some(asset) = self.document.media.originals.get(&source.original) else {
            return;
        };
        ui.collapsing("Original source", |ui| {
            design::summary(
                ui,
                format!(
                    "{} · {} · {}",
                    asset.name,
                    source.format,
                    crate::media_catalog::size(asset.bytes.len())
                ),
            );
            design::summary(ui, &source.adapter);
            design::summary(
                ui,
                "Original bytes are embedded alongside editable artwork / normalized audio.",
            );
            if ui.button("Save original copy…").clicked()
                && let Some(path) = rfd::FileDialog::new()
                    .set_file_name(&asset.name)
                    .save_file()
            {
                let result = (|| -> Result<()> {
                    use std::io::Write;
                    let mut file = std::fs::OpenOptions::new()
                        .write(true)
                        .create_new(true)
                        .open(path)
                        .context("Choose a new filename for the original copy")?;
                    file.write_all(&asset.bytes)?;
                    Ok(())
                })();
                self.message = match result {
                    Ok(()) => "Original media copied byte for byte".into(),
                    Err(e) => e.to_string(),
                };
            }
        });
    }
    pub(super) fn editable_cues(
        &mut self,
        ui: &mut egui::Ui,
        clip: Id,
        group: Id,
        children: &[Node],
    ) {
        let cues = self
            .document
            .media
            .cues
            .values()
            .filter(|c| c.clip == clip && c.group == group)
            .cloned()
            .collect::<Vec<_>>();
        let pages = cues.len().div_ceil(8).max(1);
        self.art.media.speech.page = self.art.media.speech.page.min(pages - 1);
        let mut page = self.art.media.speech.page;
        ui.horizontal(|ui| {
            if ui
                .add_enabled(page > 0, egui::Button::new("Previous cues"))
                .clicked()
            {
                page -= 1;
            }
            ui.label(format!("{} / {pages}", page + 1));
            if ui
                .add_enabled(page + 1 < pages, egui::Button::new("Next cues"))
                .clicked()
            {
                page += 1;
            }
        });
        self.art.media.speech.page = page;
        for mut cue in cues.into_iter().skip(page * 8).take(8) {
            ui.push_id(cue.id, |ui| {
                let before = cue.clone();
                let enabled = !self.document.effective_locked(group);
                ui.add_enabled_ui(enabled, |ui| {
                    ui.horizontal_wrapped(|ui| {
                        if ui
                            .small_button(format!("{}–{}", cue.start, cue.end))
                            .clicked()
                        {
                            self.seek(cue.start);
                        }
                        if let Some(shape) = cue.viseme {
                            ui.label(shape.label());
                        }
                        if ui.small_button("Remove").clicked() {
                            self.media_edit("Remove mouth cue", MediaEdit::DeleteCue(cue.id));
                        }
                    });
                    let a =
                        design::number(ui, "Start", &mut cue.start, " f", 0..=MAX_FRAME - 1, 1.);
                    let b = design::number(
                        ui,
                        "End (exclusive)",
                        &mut cue.end,
                        " f",
                        1..=MAX_FRAME,
                        1.,
                    );
                    egui::ComboBox::from_id_salt("applied-mouth")
                        .selected_text(
                            cue.child
                                .and_then(|id| children.iter().find(|n| n.id == id))
                                .map_or("Blank", |n| n.name.as_str()),
                        )
                        .show_ui(ui, |ui| {
                            ui.selectable_value(&mut cue.child, None, "Blank");
                            for n in children {
                                ui.selectable_value(&mut cue.child, Some(n.id), &n.name);
                            }
                        });
                    if cue != before {
                        if !self.history.in_transaction() {
                            self.begin("Edit mouth timing");
                        }
                        self.edit("Edit mouth timing", MediaEdit::Cue(cue).into());
                    }
                    if a.drag_stopped()
                        || b.drag_stopped()
                        || a.lost_focus()
                        || b.lost_focus()
                        || ui.input(|i| i.pointer.any_released())
                    {
                        self.history.commit();
                    }
                });
            });
        }
    }
}
