//! Packaged native MD1 workflow checks. Microphone checks use an owned simulated helper.
use super::media_expansion_ui::LipReview;
use super::*;
use std::collections::{BTreeMap, BTreeSet};
fn named(d: &Document, name: &str) -> Id {
    let mut found = None;
    d.root.visit(0, &mut |n, _| {
        if n.name == name {
            found = Some(n.id)
        }
    });
    found.unwrap()
}
fn rect(
    d: &mut Document,
    parent: Id,
    name: &str,
    at: [f64; 4],
    color: [f32; 4],
    ellipse: bool,
) -> Result<Id> {
    let [x, y, w, h] = at;
    History::default().execute(
        d,
        "Artwork",
        ArtEdit::Draw {
            parent,
            name: name.into(),
            shape: if ellipse {
                DrawingShape::Ellipse {
                    from: [x, y],
                    to: [x + w, y + h],
                }
            } else {
                DrawingShape::Rectangle {
                    from: [x, y],
                    to: [x + w, y + h],
                }
            },
            fill: Some(Paint::Solid(color)),
            outline: None,
            style: None,
        }
        .into(),
    )?;
    Ok(d.root.find(parent).unwrap().children()?.last().unwrap().id)
}
fn text(
    d: &mut Document,
    e: &mut crate::text_engine::TextEngine,
    value: &str,
    at: [f64; 2],
    size: f32,
    color: [f32; 4],
) -> Result<()> {
    let source = e.shape(&TextSource {
        text: value.into(),
        size,
        ..Default::default()
    })?;
    let parent = d.root.id;
    History::default().execute(
        d,
        "Caption",
        TextEdit::Create {
            parent,
            position: at,
            text: source,
            color,
        }
        .into(),
    )?;
    Ok(())
}
fn imported(a: crate::audio_import::DecodedAudio, start: u32) -> MediaEdit {
    MediaEdit::ImportDecodedAudio {
        name: a.name,
        bytes: a.bytes,
        original: a.original,
        format: a.format,
        adapter: a.adapter,
        start,
    }
}
fn fixture(
    e: &mut crate::text_engine::TextEngine,
    folder: &Path,
) -> Result<(Document, Vec<VisemeSpan>)> {
    let mut d = Document::new("Dialogue Studio", 960, 600)?;
    d.animation.shot.end = 96;
    let root = d.root.id;
    let mut h = History::default();
    let ink = [0.12, 0.24, 0.27, 1.];
    let muted = [0.37, 0.45, 0.46, 1.];
    rect(
        &mut d,
        root,
        "Paper",
        [0., 0., 960., 600.],
        [0.94, 0.94, 0.9, 1.],
        false,
    )?;
    text(
        &mut d,
        e,
        "The voice becomes a performance.",
        [42., 30.],
        36.,
        ink,
    )?;
    text(
        &mut d,
        e,
        "Hear the take. Review the timing. Keep the original.",
        [45., 80.],
        20.,
        muted,
    )?;
    rect(
        &mut d,
        root,
        "Character card",
        [45., 137., 360., 365.],
        [0.99, 0.986, 0.96, 1.],
        false,
    )?;
    rect(
        &mut d,
        root,
        "Artwork card",
        [440., 137., 475., 365.],
        [0.99, 0.986, 0.96, 1.],
        false,
    )?;
    text(&mut d, e, "01  /  Nori's dialogue", [66., 155.], 20., ink)?;
    text(
        &mut d,
        e,
        "02  /  Layered source artwork",
        [460., 155.],
        20.,
        ink,
    )?;
    rect(
        &mut d,
        root,
        "Coat",
        [140., 384., 165., 90.],
        [0.15, 0.49, 0.48, 1.],
        true,
    )?;
    rect(
        &mut d,
        root,
        "Nori",
        [125., 222., 196., 196.],
        [0.99, 0.71, 0.38, 1.],
        true,
    )?;
    for x in [174., 264.] {
        rect(&mut d, root, "Eye", [x, 291., 13., 18.], ink, true)?;
    }
    h.execute(
        &mut d,
        "Mouth",
        Edit::NewGroup {
            parent: root,
            name: "Mouth shapes".into(),
        },
    )?;
    let group = d.root.children()?.last().unwrap().id;
    for (shape, box_, tooth, tongue) in [
        (Viseme::A, [184., 355., 80., 7.], false, false),
        (Viseme::B, [184., 349., 80., 19.], true, false),
        (Viseme::C, [188., 344., 72., 32.], false, true),
        (Viseme::D, [192., 330., 64., 58.], false, true),
        (Viseme::E, [200., 337., 48., 46.], false, false),
        (Viseme::F, [210., 344., 28., 29.], false, false),
        (Viseme::G, [188., 349., 72., 17.], true, true),
        (Viseme::H, [190., 342., 68., 38.], false, true),
        (Viseme::X, [190., 356., 68., 3.], false, false),
    ] {
        h.execute(
            &mut d,
            "Drawing",
            Edit::NewGroup {
                parent: group,
                name: format!("{shape:?}"),
            },
        )?;
        let child = d.root.find(group).unwrap().children()?.last().unwrap().id;
        rect(&mut d, child, "Mouth", box_, ink, true)?;
        if tooth {
            rect(
                &mut d,
                child,
                "Teeth",
                [box_[0] + 8., box_[1] + 2., box_[2] - 16., 5.],
                [0.98, 0.97, 0.91, 1.],
                false,
            )?;
        }
        if tongue {
            rect(
                &mut d,
                child,
                "Tongue",
                [
                    box_[0] + 14.,
                    box_[1] + box_[3] * 0.6,
                    box_[2] - 28.,
                    box_[3] * 0.28,
                ],
                [0.88, 0.36, 0.36, 1.],
                true,
            )?;
        }
    }
    h.execute(
        &mut d,
        "Switch",
        Edit::NewControl(NewControl::Switch { group }),
    )?;
    let psd = crate::psd::parse(
        include_bytes!("../../../../fixtures/media/grouped-mask-zip.psd"),
        "Studio props",
    )?;
    h.execute(
        &mut d,
        "PSD",
        MediaEdit::InsertArtwork {
            parent: root,
            source: Box::new(psd),
        }
        .into(),
    )?;
    let inserted = d.root.children()?.last().unwrap().id;
    d.root.find_mut(inserted).unwrap().transform = [2.2, 0., 0., 2.2, 495., 202.];
    h.execute(
        &mut d,
        "Shadow",
        EffectEdit::Add {
            node: inserted,
            kind: EffectKind::Shadow {
                radius: 3.,
                offset: [3., 5.],
                color: [0.08, 0.2, 0.22, 1.],
                opacity: 0.2,
            },
        }
        .into(),
    )?;
    text(
        &mut d,
        e,
        "Groups + ZIP + baked pixel masks",
        [460., 461.],
        17.,
        muted,
    )?;
    text(
        &mut d,
        e,
        "Hello, little moon. Meet me by the blue bridge.",
        [47., 531.],
        23.,
        ink,
    )?;
    text(
        &mut d,
        e,
        "Local speech analysis  /  editable mouth cues  /  packaged original media",
        [47., 568.],
        15.,
        muted,
    )?;
    let audio = folder.join("dialogue.aiff");
    std::fs::write(
        &audio,
        include_bytes!("../../../../fixtures/media/md1-dialogue.aiff"),
    )?;
    let a = crate::audio_import::decode(&audio, &Default::default())?;
    h.execute(&mut d, "Voice", imported(a, 0).into())?;
    let clip = *d.media.clips.keys().next().unwrap();
    let spans = crate::speech::analyze(
        &d.media.clip_wav(clip)?,
        crate::speech::Recognizer::Phonetic,
        "",
        &Default::default(),
    )?;
    let mapping = Viseme::ALL
        .into_iter()
        .map(|v| (v, Some(named(&d, &format!("{v:?}")))))
        .collect();
    let cues = d.media.lip_sync_draft(&d, clip, group, &spans, &mapping)?;
    h.execute(
        &mut d,
        "Speech",
        MediaEdit::ApplyLipSync {
            clip,
            group,
            cues,
            replace: false,
        }
        .into(),
    )?;
    d.validate()?;
    Ok((d, spans))
}
fn ui_frame(
    lab: &mut Lab,
    ctx: &egui::Context,
    t: &mut f64,
    events: Vec<egui::Event>,
    record: bool,
) {
    *t += 0.04;
    let _ = ctx.run_ui(
        egui::RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, Vec2::new(440., 1600.))),
            time: Some(*t),
            events,
            ..Default::default()
        },
        |root| {
            egui::CentralPanel::default().show(root, |ui| {
                if record {
                    lab.recording_panel(ui)
                } else {
                    let clip = lab.media_ui.selected_clip.unwrap();
                    let group = lab.media_ui.group.unwrap();
                    let children = lab
                        .document
                        .root
                        .find(group)
                        .unwrap()
                        .children()
                        .unwrap()
                        .to_vec();
                    lab.phonetic_panel(ui, clip, group, &children);
                }
            });
        },
    );
}
fn click(lab: &mut Lab, ctx: &egui::Context, t: &mut f64, key: &str, record: bool) {
    ui_frame(lab, ctx, t, vec![], record);
    let at = lab.art.media.speech.rectangles[key].center();
    for pressed in [true, false] {
        ui_frame(
            lab,
            ctx,
            t,
            vec![
                egui::Event::PointerMoved(at),
                egui::Event::PointerButton {
                    pos: at,
                    button: egui::PointerButton::Primary,
                    pressed,
                    modifiers: Default::default(),
                },
            ],
            record,
        );
    }
}
impl Lab {
    pub(crate) fn configure_media_expansion(&mut self, view: &str) -> Result<()> {
        self.navigate(Workspace::Animate, workspace::Page::Audio, true);
        self.workspace.prefs.timeline_height = 200.;
        let clip = *self
            .document
            .media
            .clips
            .keys()
            .next()
            .context("Open Dialogue Studio")?;
        let group = named(&self.document, "Mouth shapes");
        self.media_ui.selected_clip = Some(clip);
        self.media_ui.group = Some(group);
        self.selected = Some(group);
        match view {
            "audio" => {
                self.media_ui.tab = 0;
            }
            "record" => {
                self.media_ui.tab = 4;
            }
            "take" => {
                self.media_ui.tab = 4;
                let bytes = self.document.media.clip_wav(clip)?;
                let temp = crate::audio_import::Temp::new("take-preview")?;
                std::fs::write(temp.0.join("take.wav"), bytes)?;
                let a = crate::audio_import::decode(&temp.0.join("take.wav"), &Default::default())?;
                self.art.media.recording.take = Some(crate::recording::Take {
                    player: None,
                    temp,
                    audio: a,
                });
                self.art.media.recording.owner = self.document.document_id.clone();
                self.art.media.recording.start = 0;
                self.art.media.recording.name = "Example voice take".into();
                self.art.media.recording.status = "Example take · review before inserting".into();
            }
            "speech" | "review" => {
                self.media_ui.tab = 1;
                self.art.media.manual = false;
                self.match_mouth_names(group)?;
                let c = &self.document.media.clips[&clip];
                let info = wav_info(&self.document.media.audio[&c.asset].bytes)?;
                let duration = (c.source_out - c.source_in) as f64 / info.rate as f64;
                let spans = self
                    .document
                    .media
                    .cues
                    .values()
                    .filter(|c| c.clip == clip && c.group == group)
                    .filter_map(|c| {
                        c.viseme.map(|shape| VisemeSpan {
                            start: (c.start as f64 / self.document.animation.shot.fps()).max(0.),
                            end: (c.end as f64 / self.document.animation.shot.fps()).min(duration),
                            shape,
                        })
                    })
                    .filter(|s| s.end > s.start)
                    .collect();
                self.art.media.speech.review = Some(LipReview {
                    owner: self.document.document_id.clone(),
                    revision: self.history.revision(),
                    clip,
                    group,
                    spans,
                    cues: Vec::new(),
                });
                self.art.media.speech.replace = true;
                self.rebuild_lip_review()?;
                self.art.media.speech.status =
                    "Review timing and mouth choices before Apply".into();
                self.art.media.speech.preview = view == "review";
            }
            "psd" => {
                self.navigate(Workspace::Draw, workspace::Page::Assets, true);
                let psd = crate::psd::parse(
                    include_bytes!("../../../../fixtures/media/grouped-mask-zip.psd"),
                    "Studio props",
                )?;
                self.media_ui.browser.ready = Some(super::media_browser_ui::prepared_artwork(
                    psd,
                    self.document.document_id.clone(),
                    "grouped-mask-zip.psd".into(),
                    None,
                    0,
                )?);
            }
            _ => anyhow::bail!("Choose audio, record, take, speech, review or psd"),
        }
        Ok(())
    }
    pub(crate) fn audit_media_expansion(&mut self) -> Result<serde_json::Value> {
        let path = self
            .smoke_path
            .as_ref()
            .context("Use --smoke-test")?
            .with_extension("media-expansion.riglab");
        ensure!(!path.exists(), "Use a fresh audit path");
        let folder = path.with_extension("media-work");
        std::fs::create_dir(&folder)?;
        let (source, spans) = fixture(&mut self.text_engine, &folder)?;
        project_io::save(&path, &source)?;
        let bytes = std::fs::read(&path)?;
        let original = self.active_tab;
        let prefs = self.workspace.prefs.clone();
        self.stash_tab()?;
        let base_len = self.tabs.len();
        self.tabs.push(None);
        self.active_tab = base_len;
        self.document = source.clone();
        self.history = History::default();
        self.reset_tab_tools();
        let result = (|| -> Result<serde_json::Value> {
            let mut cases = Vec::new();
            let mut pass = |case: &str| cases.push(serde_json::json!({"case":case,"passed":true}));
            let clip = *source.media.clips.keys().next().unwrap();
            let group = named(&source, "Mouth shapes");
            self.media_ui.selected_clip = Some(clip);
            self.media_ui.group = Some(group);
            self.setup = false;
            ensure!(
                source
                    .media
                    .originals
                    .values()
                    .any(|a| a.bytes
                        == include_bytes!("../../../../fixtures/media/md1-dialogue.aiff")),
                "Missing original AIFF"
            );
            pass("imported-aiff-keeps-exact-original-and-normalized-pcm");
            ensure!(
                source.media.originals.values().any(|a| a.bytes
                    == include_bytes!("../../../../fixtures/media/grouped-mask-zip.psd")),
                "Missing original PSD"
            );
            pass("nested-zip-masked-psd-keeps-original-and-editable-layer-tree");
            let shapes: BTreeSet<_> = source
                .media
                .cues
                .values()
                .filter_map(|c| c.viseme)
                .collect();
            ensure!(shapes.len() >= 4, "Live recognizer produced too few shapes");
            pass("real-offline-phonetic-recognition-produces-varied-labeled-mouth-cues");
            let pcm = folder.join("test.wav");
            std::fs::write(
                &pcm,
                pcm16_wav(
                    &(0..8000)
                        .map(|i| ((i as f64 * 0.1).sin() * 12000.) as i16)
                        .collect::<Vec<_>>(),
                    16000,
                    1,
                )?,
            )?;
            let mut decoded_formats = Vec::new();
            let mut fixture_encoders = BTreeMap::new();
            let encoder_list = std::process::Command::new(crate::media_jobs::ffmpeg_path())
                .args(["-hide_banner", "-encoders"])
                .output()?;
            ensure!(
                encoder_list.status.success(),
                "Cannot list fixture encoders"
            );
            let has_libvorbis = String::from_utf8_lossy(&encoder_list.stdout)
                .lines()
                .any(|line| line.split_whitespace().nth(1) == Some("libvorbis"));
            for (label, extension, codec) in [
                ("AIFF", "aiff", "pcm_s16be"),
                ("FLAC", "flac", "flac"),
                ("MP3", "mp3", "libmp3lame"),
                ("AAC", "m4a", "aac"),
                ("Vorbis", "ogg", "libvorbis"),
                ("Opus", "opus", "libopus"),
                ("PCM24", "wav", "pcm_s24le"),
                ("Float32", "wav", "pcm_f32le"),
                ("CAF", "caf", "pcm_s16le"),
            ] {
                let target = folder.join(format!("{label}.{extension}"));
                let codec = if codec == "libvorbis" && !has_libvorbis {
                    "vorbis"
                } else {
                    codec
                };
                let mut encoder = std::process::Command::new(crate::media_jobs::ffmpeg_path());
                encoder
                    .args(["-nostdin", "-hide_banner", "-loglevel", "error", "-i"])
                    .arg(&pcm)
                    .args(["-c:a", codec, "-n"]);
                if codec == "vorbis" {
                    // FFmpeg's built-in Vorbis encoder requires stereo and explicit opt-in.
                    encoder.args(["-strict", "experimental", "-ac", "2"]);
                }
                let status = encoder.arg(&target).status()?;
                ensure!(status.success(), "Fixture encoder failed for {label}");
                fixture_encoders.insert(label, codec);
                let a = crate::audio_import::decode(&target, &Default::default())?;
                let w = wav_info(&a.bytes)?;
                ensure!(
                    w.rate == 48000
                        && w.channels == 2
                        && (0.45..0.65).contains(&(w.frames as f64 / w.rate as f64))
                        && a.original.bytes == std::fs::read(&target)?,
                    "Decode/original mismatch for {label}"
                );
                decoded_formats.push(label);
                pass(&format!(
                    "real-{label}-decoder-retains-original-and-bounded-pcm"
                ));
            }
            self.document.media.cues.clear();
            let authored = self.document.clone();
            self.history = History::default();
            self.match_mouth_names(group)?;
            let ctx = egui::Context::default();
            let mut t = 0.;
            click(self, &ctx, &mut t, "analyze", false);
            ensure!(
                self.art.media.speech.worker.is_some(),
                "Analyze button did not launch a worker"
            );
            let deadline = Instant::now();
            while self.art.media.speech.worker.is_some() {
                ensure!(
                    deadline.elapsed() < Duration::from_secs(30),
                    "Speech worker timed out"
                );
                ui_frame(self, &ctx, &mut t, vec![], false);
                std::thread::sleep(Duration::from_millis(20));
            }
            ensure!(
                self.art
                    .media
                    .speech
                    .review
                    .as_ref()
                    .is_some_and(|r| !r.cues.is_empty())
                    && self.document == authored,
                "Analysis authored source or has no review"
            );
            pass("synthetic-analyze-button-produces-review-without-authoring");
            let tab_count = self.tabs.len();
            self.request(Intent::CloseTab, &ctx);
            ensure!(
                self.tabs.len() == tab_count && self.art.media.speech.review.is_some(),
                "Close lost phonetic review"
            );
            pass("pending-phonetic-review-protects-project-close");
            self.art.media.speech.preview = true;
            let candidate = self.lip_candidate()?;
            ensure!(
                self.document == authored && !candidate.media.cues.is_empty(),
                "Stage candidate leaked into shot"
            );
            pass("stage-preview-evaluates-candidate-and-preserves-authored-shot");
            let earlier = self.frame;
            click(self, &ctx, &mut t, "cue-strip", false);
            ensure!(
                self.frame != earlier && self.document == authored,
                "Timing strip did not seek or authored data"
            );
            pass("synthetic-phonetic-timing-strip-click-seeks-without-authoring");
            self.art.media.speech.review.as_mut().unwrap().cues[0].end = 0;
            ensure!(
                self.lip_candidate().is_err() && self.document == authored,
                "Invalid draft accepted"
            );
            self.rebuild_lip_review()?;
            pass("invalid-edited-row-rejects-before-apply-without-id-or-history-changes");
            click(self, &ctx, &mut t, "apply", false);
            ensure!(
                self.art.media.speech.review.is_none()
                    && self.history.undo_len() == 1
                    && !self.document.media.cues.is_empty(),
                "Apply button failed or committed multiple edits"
            );
            pass("synthetic-apply-button-commits-reviewed-cues-in-one-undo");
            let changed = self.document.clone();
            self.history.undo(&mut self.document)?;
            ensure!(self.document.media == authored.media, "Speech undo failed");
            self.history.redo(&mut self.document)?;
            ensure!(self.document == changed, "Speech redo failed");
            pass("applied-cue-undo-redo-restores-labels-identities-and-originals");
            self.art.media.speech.review = Some(LipReview {
                owner: self.document.document_id.clone(),
                revision: self.history.revision(),
                clip,
                group,
                spans: spans.clone(),
                cues: Vec::new(),
            });
            self.rebuild_lip_review()?;
            self.art.media.speech.replace = false;
            ensure!(
                self.lip_candidate().is_err(),
                "Implicit replacement accepted"
            );
            self.art.media.speech.replace = true;
            self.lip_candidate()?;
            pass("replacing-existing-cues-requires-explicit-review-choice");
            self.edit(
                "Revision",
                Edit::RenameProject("Changed after analysis".into()),
            );
            ensure!(self.apply_lip_review().is_err(), "Stale analysis applied");
            pass("authored-revision-invalidates-analysis-before-apply");
            self.document = source.clone();
            self.history = History::default();
            self.art = Default::default();
            self.media_ui.selected_clip = Some(clip);
            self.media_ui.group = Some(group);
            self.match_mouth_names(group)?;
            self.art.media.speech.review = Some(LipReview {
                owner: self.document.document_id.clone(),
                revision: self.history.revision(),
                clip,
                group,
                spans: spans.clone(),
                cues: Vec::new(),
            });
            self.rebuild_lip_review()?;
            self.art.media.speech.replace = true;
            self.begin_phonetic(clip, group)?;
            let cancel = self
                .art
                .media
                .speech
                .worker
                .as_ref()
                .unwrap()
                ._cancel
                .0
                .clone();
            self.art.media.speech.worker = None;
            ensure!(
                cancel.load(std::sync::atomic::Ordering::Relaxed) && self.document == source,
                "Cancel did not signal worker or changed source"
            );
            pass("analysis-cancellation-drops-result-and-leaves-project-unchanged");
            self.art.media.speech.review = Some(LipReview {
                owner: self.document.document_id.clone(),
                revision: self.history.revision(),
                clip,
                group,
                spans: spans.clone(),
                cues: Vec::new(),
            });
            self.rebuild_lip_review()?;
            let tab = self.active_tab;
            self.open_import_snapshot(Document::new("Other media tab", 100, 100)?)?;
            ensure!(
                self.art.media.speech.review.is_none(),
                "Draft leaked to another tab"
            );
            self.activate_tab(tab)?;
            ensure!(
                self.art.media.speech.review.is_some(),
                "Tab lost analysis review"
            );
            pass("actual-tabs-isolate-and-restore-phonetic-drafts");
            self.document.root.find_mut(group).unwrap().locked = true;
            ensure!(
                self.lip_candidate().is_err(),
                "Locked switch accepted speech plan"
            );
            self.document.root.find_mut(group).unwrap().locked = false;
            pass("locked-mouth-switch-rejects-reviewed-plan");
            let template = folder.join("take-template.wav");
            std::fs::write(&template, source.media.clip_wav(clip)?)?;
            let helper = folder.join("simulated-recorder.sh");
            std::fs::write(
                &helper,
                r##"#!/bin/sh
set -eu
script_dir=$(CDPATH= cd -- "$(dirname -- "$0")" && pwd)
cp "$script_dir/take-template.wav" "$1/take.wav"
printf '%s' '{"phase":"recording","elapsed":0.5,"peak_db":-12}' > "$1/status.next"
mv "$1/status.next" "$1/status.json"
while test ! -f "$1/control"; do sleep 0.05; done
printf '%s' '{"phase":"stopped","elapsed":1,"peak_db":-160}' > "$1/status.next"
mv "$1/status.next" "$1/status.json"
"##,
            )?;
            #[cfg(unix)]
            {
                use std::os::unix::fs::PermissionsExt;
                std::fs::set_permissions(&helper, std::fs::Permissions::from_mode(0o700))?;
            }
            self.art.media.recording.owner = self.document.document_id.clone();
            self.art.media.recording.start = 7;
            self.art.media.recording.recorder =
                Some(crate::recording::Recorder::start_with(&helper, 5)?);
            ensure!(
                self.stash_tab().is_err(),
                "Tab switch allowed active capture"
            );
            pass("active-capture-blocks-tab-switch-without-reassigning-its-destination");
            let before = self.document.clone();
            click(self, &ctx, &mut t, "record-stop", true);
            let deadline = Instant::now();
            while self.art.media.recording.recorder.is_some() {
                ensure!(
                    deadline.elapsed() < Duration::from_secs(5),
                    "Simulated recorder did not stop"
                );
                ui_frame(self, &ctx, &mut t, vec![], true);
                std::thread::sleep(Duration::from_millis(20));
            }
            ensure!(
                self.art.media.recording.take.is_some() && self.document == before,
                "Stopped take authored a clip"
            );
            pass("simulated-microphone-stop-finalizes-a-reviewable-take-without-project-edits");
            let tab_count = self.tabs.len();
            self.request(Intent::CloseTab, &ctx);
            ensure!(
                self.tabs.len() == tab_count && self.art.media.recording.take.is_some(),
                "Close lost pending take"
            );
            pass("pending-voice-take-protects-project-close");
            self.history = History::default();
            click(self, &ctx, &mut t, "record-insert", true);
            ensure!(
                self.document.media.clips.len() == before.media.clips.len() + 1
                    && self.history.undo_len() == 1,
                "Take insert did not commit once"
            );
            pass("synthetic-insert-take-button-commits-source-and-clip-once");
            self.history.undo(&mut self.document)?;
            ensure!(self.document.media == before.media, "Take undo failed");
            pass("take-insertion-undo-restores-clip-and-original-inventories");
            self.art.media.recording.recorder =
                Some(crate::recording::Recorder::start_with(&helper, 5)?);
            ui_frame(self, &ctx, &mut t, vec![], true);
            click(self, &ctx, &mut t, "record-cancel", true);
            ensure!(
                self.art.media.recording.recorder.is_none() && self.document.media == before.media,
                "Cancel recorded a clip"
            );
            pass("synthetic-recording-cancel-retires-session-without-clip-or-source-changes");
            self.art.media.recording.recorder =
                Some(crate::recording::Recorder::start_with(&helper, 5)?);
            self.art.media.recording.recorder.as_mut().unwrap().stop()?;
            let deadline = Instant::now();
            while self.art.media.recording.recorder.is_some() {
                ensure!(deadline.elapsed() < Duration::from_secs(5), "Take deadline");
                ui_frame(self, &ctx, &mut t, vec![], true);
                std::thread::sleep(Duration::from_millis(20));
            }
            click(self, &ctx, &mut t, "record-discard", true);
            ensure!(
                self.art.media.recording.take.is_none() && self.document.media == before.media,
                "Discard inserted media"
            );
            pass("synthetic-discard-take-retires-review-without-project-edits");
            let mut rig = super::character_audit::fixture(&mut self.text_engine)?;
            let r = rig.characters.rigs.values().next().unwrap().clone();
            let parent = *r.sets.keys().next().unwrap();
            History::default().execute(
                &mut rig,
                "PSD rig art",
                MediaEdit::InsertArtwork {
                    parent,
                    source: Box::new(crate::psd::parse(
                        include_bytes!("../../../../fixtures/media/grouped-mask-zip.psd"),
                        "Rig props",
                    )?),
                }
                .into(),
            )?;
            let package = rig.character_package(r.id)?;
            let mut destination = Document::new("Rig destination", 960, 600)?;
            let parent = destination.root.id;
            History::default().execute(
                &mut destination,
                "Rig import",
                CharacterEdit::Import {
                    parent,
                    package: Box::new(package),
                    offset: [0., 0.],
                }
                .into(),
            )?;
            destination.validate()?;
            ensure!(
                !destination.media.sources.is_empty() && !destination.media.originals.is_empty(),
                "Rig package lost source provenance"
            );
            pass("complete-rig-package-remaps-original-media-owners-and-retains-source-bytes");
            let save = path.with_extension("saved.riglab");
            project_io::save(&save, &source)?;
            ensure!(
                project_io::load(&save)?.document == source,
                "Media roundtrip changed labels or originals"
            );
            pass("schema18-roundtrip-preserves-originals-normalized-audio-and-phonetic-labels");
            let mut options = crate::sequence::ExportOptions::for_document(&source);
            options.end = 48;
            options.width = 240;
            options.height = 150;
            let frames = path.with_extension("frames");
            crate::sequence::export(&source, &frames, &options, &Default::default(), |_, _| {})?;
            let mut distinct = BTreeSet::new();
            let mut errors = Vec::new();
            let mut gpu = render::Gpu::new(
                self.state.device.clone(),
                self.state.queue.clone(),
                240,
                150,
            );
            for f in 0..48 {
                let ops = crate::sequence::operations(&source, f, &options)?;
                let cpu = render::cpu(&ops, 240, 150, options.view(&source))?;
                let encoded = crate::color_io::encode(cpu.clone(), options.color)?;
                ensure!(
                    encoded == std::fs::read(frames.join(format!("frame_{f:06}.png")))?,
                    "Mouth export differs from preview"
                );
                distinct.insert(asset_hash(&encoded));
                if [0, 12, 36].contains(&f) {
                    gpu.render(&ops, options.view(&source))?;
                    let actual = gpu.readback()?;
                    let error = cpu
                        .data_as_u8_slice()
                        .iter()
                        .zip(actual.data_as_u8_slice())
                        .map(|(a, b)| (*a as f64 - *b as f64).abs())
                        .sum::<f64>()
                        / cpu.data_as_u8_slice().len() as f64;
                    ensure!(error < 2., "CPU/GPU MD1 error exceeds 2");
                    errors.push(error);
                }
            }
            ensure!(distinct.len() >= 4, "Practice mouth did not animate");
            pass("48-labeled-mouth-animation-exports-match-full-preview-bytes");
            pass("three-gpu-mouth-and-psd-frames-meet-declared-cpu-error-bound");
            let mix = source.media.mix(&source.animation.shot, 0, 48)?;
            let info = wav_info(&mix)?;
            ensure!(
                info.frames == 96000 && info.channels == 2 && info.rate == 48000,
                "Audio sample count drifted"
            );
            pass("48-frame-mix-retains-exact-48khz-sample-count");
            ensure!(
                std::fs::read(&path)? == bytes,
                "Practice file changed during audit"
            );
            pass("practice-source-stays-byte-identical-through-editing-analysis-and-output");
            Ok(
                serde_json::json!({"schema":18,"cases":cases,"practice":path,"formats_decoded":decoded_formats,"fixture_encoders":fixture_encoders,"recognizer":"Rhubarb Lip Sync 1.14.0 phonetic, official Intel macOS build","recognized_spans":spans.len(),"recognized_shapes":shapes,"cpu_frames":48,"distinct_frames":distinct.len(),"cpu_gpu_mean_byte_errors":errors,"cpu_gpu_mean_byte_error_bound":2,"audio_mix_frames":96000,"microphone_checks":"simulated helper; device not activated","physical_input_tested":false}),
            )
        })();
        self.art.media.recording.recorder = None;
        self.art.media.recording.take = None;
        self.art.media.speech.worker = None;
        self.tabs.truncate(base_len);
        self.active_tab = original;
        let restore = self.restore_tab(original);
        self.workspace.prefs = prefs;
        self.workspace_flags();
        restore?;
        result
    }
}
