use super::*;
use crate::media_jobs::{self, OutputKind};
use std::sync::{Arc, atomic::AtomicBool};
pub(super) enum MediaEvent {
    Update(Box<crate::delivery::Record>),
    Done(Result<()>),
}
pub(super) struct MediaWorker {
    pub cancel: Arc<AtomicBool>,
    pub(super) rx: Receiver<MediaEvent>,
    pub(super) ids: Vec<String>,
    pub(super) message: String,
}
pub(super) struct MediaUi {
    pub browser: media_browser_ui::BrowserUi,
    pub tab: usize,
    pub selected_clip: Option<Id>,
    pub group: Option<Id>,
    pub children: Option<(Id, Id)>,
    pub sound: bool,
    cue_child: Option<Id>,
    cue_length: u32,
    threshold: f64,
    step: u32,
    pub queue: Vec<crate::delivery::Queued>,
    pub(super) kind: OutputKind,
    pub(super) options: crate::sequence::ExportOptions,
    pub worker: Option<MediaWorker>,
    pub close_after: bool,
    pub(super) library: Vec<PathBuf>,
}
impl MediaUi {
    pub fn new(doc: &Document, tab: usize) -> Self {
        let (library, library_error) = match media_jobs::library_entries() {
            Ok(entries) => (entries, None),
            Err(error) => (Vec::new(), Some(format!("Library unavailable: {error}"))),
        };
        Self {
            browser: media_browser_ui::BrowserUi::with_library_error(library_error),
            tab,
            selected_clip: doc.media.clips.keys().next().copied(),
            group: doc.controls.switches.keys().next().copied(),
            children: None,
            sound: true,
            cue_child: None,
            cue_length: 4,
            threshold: 0.08,
            step: 2,
            queue: Vec::new(),
            kind: OutputKind::Mp4,
            options: crate::sequence::ExportOptions::for_document(doc),
            worker: None,
            close_after: false,
            library,
        }
    }
}
impl Lab {
    pub(super) fn media_edit(&mut self, label: &str, e: MediaEdit) -> bool {
        self.history.commit();
        self.edit(label, e.into())
    }
    pub(super) fn sync_audio(&mut self) -> Result<()> {
        if !self.media_ui.sound {
            self.audio_player.stop();
            return Ok(());
        }
        match self.audio_player.sync(
            &self.document,
            self.history.revision(),
            self.playing,
            self.frame as u32,
        ) {
            Ok(true) => self.play_clock = Some((Instant::now(), self.frame as u32)),
            Ok(false) => {}
            Err(e) => {
                self.audio_player.stop();
                self.media_ui.sound = false;
                return Err(e);
            }
        }
        Ok(())
    }
    pub(super) fn production_media(&mut self, ui: &mut egui::Ui) {
        let previous = self.media_ui.tab;
        if self.workspace.prefs.page == super::workspace::Page::Audio
            || (self.desktop.enabled && matches!(self.media_ui.tab, 0 | 1 | 4))
        {
            ui.horizontal_wrapped(|ui| {
                ui.selectable_value(&mut self.media_ui.tab, 0, "Audio clips");
                ui.selectable_value(&mut self.media_ui.tab, 1, "Lip sync");
                ui.selectable_value(&mut self.media_ui.tab, 4, "Record");
            });
        }
        if previous != self.media_ui.tab {
            self.history.commit();
        }
        ui.separator();
        ui.push_id(
            (
                "media-properties",
                self.media_ui.tab,
                self.media_ui.selected_clip,
            ),
            |ui| match self.media_ui.tab {
                0 => self.audio_panel(ui),
                1 => self.cues_panel(ui),
                2 => self.artwork_panel(ui),
                4 => self.recording_panel(ui),
                _ => self.queue_panel(ui),
            },
        );
    }
    fn audio_panel(&mut self, ui: &mut egui::Ui) {
        self.audio_browser_panel(ui);
    }
    fn cues_panel(&mut self, ui: &mut egui::Ui) {
        let audio_name = self
            .media_ui
            .selected_clip
            .and_then(|id| self.document.media.clips.get(&id))
            .map_or("Choose audio", |c| c.name.as_str());
        let mouth_name = self
            .media_ui
            .group
            .and_then(|id| self.document.root.find(id))
            .map_or("Choose mouth switch", |n| n.name.as_str());
        egui::CollapsingHeader::new(format!("Targets · {audio_name} / {mouth_name}"))
            .id_salt("lip-targets")
            .default_open(self.media_ui.selected_clip.is_none() || self.media_ui.group.is_none())
            .show(ui, |ui| {
                egui::ComboBox::from_id_salt("cue-audio")
                    .selected_text(
                        self.media_ui
                            .selected_clip
                            .and_then(|id| self.document.media.clips.get(&id))
                            .map_or("Choose audio clip", |c| c.name.as_str()),
                    )
                    .show_ui(ui, |ui| {
                        for c in self.document.media.clips.values() {
                            ui.selectable_value(
                                &mut self.media_ui.selected_clip,
                                Some(c.id),
                                &c.name,
                            );
                        }
                    });
                egui::ComboBox::from_id_salt("cue-group")
                    .selected_text(
                        self.media_ui
                            .group
                            .and_then(|id| self.document.root.find(id))
                            .map_or("Choose mouth switch", |n| n.name.as_str()),
                    )
                    .show_ui(ui, |ui| {
                        for id in self.document.controls.switches.keys() {
                            let n = self.document.root.find(*id).unwrap();
                            if ui
                                .selectable_value(&mut self.media_ui.group, Some(*id), &n.name)
                                .changed()
                            {
                                self.media_ui.children = None;
                            }
                        }
                    });
            });
        let Some(group) = self
            .media_ui
            .group
            .filter(|id| self.document.controls.switches.contains_key(id))
        else {
            ui.label("Create a switch group containing mouth drawings in Controls.");
            return;
        };
        let children = self
            .document
            .root
            .find(group)
            .unwrap()
            .children()
            .unwrap()
            .to_vec();
        let Some(clip) = self
            .media_ui
            .selected_clip
            .filter(|id| self.document.media.clips.contains_key(id))
        else {
            return;
        };
        ui.horizontal_wrapped(|ui| {
            ui.selectable_value(&mut self.art.media.manual, false, "Phonetic draft");
            ui.selectable_value(&mut self.art.media.manual, true, "Manual / amplitude");
        });
        if !self.art.media.manual {
            self.phonetic_panel(ui, clip, group, &children);
            return;
        }
        egui::ComboBox::from_id_salt("cue-child")
            .selected_text(
                self.media_ui
                    .cue_child
                    .and_then(|id| self.document.root.find(id))
                    .map_or("No mouth drawing", |n| n.name.as_str()),
            )
            .show_ui(ui, |ui| {
                ui.selectable_value(&mut self.media_ui.cue_child, None, "None");
                for n in &children {
                    ui.selectable_value(&mut self.media_ui.cue_child, Some(n.id), &n.name);
                }
            });
        design::number(
            ui,
            "Duration",
            &mut self.media_ui.cue_length,
            " f",
            1..=1200,
            1.,
        );
        if ui.button("Add cue at current frame").clicked() {
            self.media_edit(
                "Mouth cue",
                MediaEdit::Cue(MouthCue {
                    viseme: None,
                    id: 0,
                    clip,
                    start: self.frame as u32,
                    end: (self.frame as u32).saturating_add(self.media_ui.cue_length),
                    group,
                    child: self.media_ui.cue_child,
                }),
            );
        }
        ui.separator();
        ui.label("Amplitude draft · review the timing afterward");
        let mut pair = self.media_ui.children.unwrap_or((
            children.first().map_or(0, |c| c.id),
            children.last().map_or(0, |c| c.id),
        ));
        for (label, choice) in [("Open", &mut pair.0), ("Closed", &mut pair.1)] {
            egui::ComboBox::from_id_salt(("amplitude-mouth", label))
                .selected_text(format!(
                    "{}: {}",
                    label,
                    self.document
                        .root
                        .find(*choice)
                        .map_or("Choose", |n| n.name.as_str())
                ))
                .show_ui(ui, |ui| {
                    for c in &children {
                        ui.selectable_value(choice, c.id, &c.name);
                    }
                });
        }
        self.media_ui.children = Some(pair);
        design::advanced(
            ui,
            "audio-auto-cues",
            "Automatic cue sampling",
            format!(
                "RMS {:.3} · every {} f",
                self.media_ui.threshold, self.media_ui.step
            ),
            |ui| {
                design::slider(
                    ui,
                    "RMS threshold",
                    &mut self.media_ui.threshold,
                    0.001..=0.5,
                    " (0–1)",
                );
                design::number(
                    ui,
                    "Sample every",
                    &mut self.media_ui.step,
                    " f",
                    1..=24,
                    1.,
                );
                if ui.button("Draft open / closed cues").clicked() {
                    self.media_edit(
                        "Draft lip timing",
                        MediaEdit::DraftLip {
                            clip,
                            group,
                            open: pair.0,
                            closed: pair.1,
                            threshold: self.media_ui.threshold,
                            step: self.media_ui.step,
                        },
                    );
                }
            },
        );
        ui.horizontal_wrapped(|ui| {
            if ui.button("Import cue CSV").clicked()
                && let Some(path) = rfd::FileDialog::new()
                    .add_filter("Mouth cues", &["csv"])
                    .pick_file()
            {
                match import_cues(&path, clip, group, &children) {
                    Ok(edits) => {
                        self.history.commit();
                        self.edit("Import mouth cues", Edit::Batch(edits));
                    }
                    Err(e) => self.message = format!("{e:#}"),
                }
            }
            if ui.button("Clear clip cues").clicked() {
                let edits = self
                    .document
                    .media
                    .cues
                    .values()
                    .filter(|c| c.clip == clip && c.group == group)
                    .map(|c| MediaEdit::DeleteCue(c.id).into())
                    .collect();
                self.history.commit();
                self.edit("Clear mouth cues", Edit::Batch(edits));
            }
        });
        ui.label(RichText::new("CSV columns: start,end,mouth. Frame ranges are [start,end); mouth matches a child name. The amplitude draft is an editable timing aid, without phoneme recognition.").small().color(MUTED));
        self.editable_cues(ui, clip, group, &children);
    }
    fn artwork_panel(&mut self, ui: &mut egui::Ui) {
        self.asset_browser_panel(ui);
    }
    pub(super) fn insert_library(&mut self, source: Document) -> bool {
        if self.media_edit(
            "Insert artwork",
            MediaEdit::InsertArtwork {
                parent: self.document.root.id,
                source: Box::new(source),
            },
        ) {
            self.selected = self
                .document
                .root
                .children()
                .ok()
                .and_then(|c| c.last())
                .map(|n| n.id);
            self.rig_tab = false;
            true
        } else {
            false
        }
    }
    fn queue_panel(&mut self, ui: &mut egui::Ui) {
        self.delivery_panel(ui);
    }
}
pub(super) fn import_cues(
    path: &Path,
    clip: Id,
    group: Id,
    children: &[Node],
) -> Result<Vec<Edit>> {
    ensure!(
        std::fs::metadata(path)?.len() <= 1024 * 1024,
        "Cue CSV exceeds 1 MB"
    );
    let text = std::fs::read_to_string(path)?;
    let mut out = Vec::new();
    for (i, line) in text.lines().enumerate() {
        let line = line.trim();
        if line.is_empty() || i == 0 && line == "start,end,mouth" {
            continue;
        }
        let p: Vec<_> = line.splitn(3, ',').map(str::trim).collect();
        ensure!(p.len() == 3, "CSV row {} needs start,end,mouth", i + 1);
        let child = if p[2] == "None" {
            None
        } else {
            Some(
                children
                    .iter()
                    .find(|n| n.name == p[2])
                    .with_context(|| format!("Unknown mouth '{}' on CSV row {}", p[2], i + 1))?
                    .id,
            )
        };
        out.push(
            MediaEdit::Cue(MouthCue {
                viseme: None,
                id: 0,
                clip,
                start: p[0].parse()?,
                end: p[1].parse()?,
                group,
                child,
            })
            .into(),
        );
        ensure!(out.len() <= 10000, "Cue CSV exceeds 10,000 entries");
    }
    ensure!(!out.is_empty(), "Cue CSV is empty");
    Ok(out)
}
