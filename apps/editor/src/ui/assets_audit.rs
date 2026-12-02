use super::*;
use crate::media_catalog::{self, AudioView, Peaks};
use media_browser_ui::{Payload, prepare, prepared_artwork};

fn run(d: &mut Document, h: &mut History, e: impl Into<Edit>) -> Result<()> {
    h.execute(d, "Media Studio", e.into())?;
    Ok(())
}
fn fixture() -> Result<(Document, Vec<u8>, Vec<u8>)> {
    let mut d = crate::drawing::learning_document()?;
    d.name = "Media Studio".into();
    let mut h = History::default();
    let wav = pcm16_wav(
        &(0..24000)
            .map(|i| {
                let pulse = (i / 2400) % 2 == 0;
                if pulse {
                    ((i as f64 * 0.17).sin() * 12000.) as i16
                } else {
                    0
                }
            })
            .collect::<Vec<_>>(),
        8000,
        1,
    )?;
    run(
        &mut d,
        &mut h,
        MediaEdit::ImportAudio {
            name: "Beat.wav".into(),
            bytes: wav.clone(),
            start: 0,
        },
    )?;
    let clip = *d.media.clips.keys().next().unwrap();
    run(
        &mut d,
        &mut h,
        MediaEdit::ImportAudio {
            name: "Echo.wav".into(),
            bytes: pcm16_wav(
                &(0..8000)
                    .map(|i| ((i as f64 * 0.09).sin() * 6000.) as i16)
                    .collect::<Vec<_>>(),
                8000,
                1,
            )?,
            start: 36,
        },
    )?;
    let group = d.ids.next;
    let root = d.root.id;
    run(
        &mut d,
        &mut h,
        Edit::NewGroup {
            parent: root,
            name: "Mouth drawings".into(),
        },
    )?;
    let mut children = Vec::new();
    for (name, height) in [("Open", 24.), ("Closed", 5.)] {
        run(
            &mut d,
            &mut h,
            ArtEdit::Draw {
                parent: group,
                name: name.into(),
                shape: DrawingShape::Ellipse {
                    from: [665., 470.],
                    to: [715., 470. + height],
                },
                fill: Some(Paint::Solid([0.13, 0.35, 0.32, 1.])),
                outline: None,
                style: None,
            },
        )?;
        children.push(d.root.find(group).unwrap().children()?.last().unwrap().id);
    }
    run(
        &mut d,
        &mut h,
        Edit::NewControl(NewControl::Switch { group }),
    )?;
    for (start, end, child) in [
        (0, 12, children[0]),
        (12, 24, children[1]),
        (24, 36, children[0]),
    ] {
        run(
            &mut d,
            &mut h,
            MediaEdit::Cue(MouthCue {
                viseme: None,
                id: 0,
                clip,
                start,
                end,
                group,
                child: Some(child),
            }),
        )?;
    }
    let mut png = Vec::new();
    {
        let mut encoder = png::Encoder::new(&mut png, 48, 48);
        encoder.set_color(png::ColorType::Rgba);
        encoder.set_depth(png::BitDepth::Eight);
        encoder.write_header()?.write_image_data(
            &(0..48 * 48)
                .flat_map(|i| {
                    if (i / 48 / 8 + i % 48 / 8) % 2 == 0 {
                        [239, 185, 101, 255]
                    } else {
                        [99, 208, 185, 255]
                    }
                })
                .collect::<Vec<u8>>(),
        )?;
    }
    let key = d.add_png("Patch texture.png", png.clone())?;
    let id = d.ids.allocate()?;
    d.root.children_mut()?.push(Node {
        id,
        source_id: String::new(),
        name: "Patch texture".into(),
        visible: true,
        locked: false,
        transform: Affine::translate((650., 70.)).as_coeffs(),
        content: Content::Image {
            asset: key,
            width: 48,
            height: 48,
        },
    });
    d.validate()?;
    Ok((d, wav, png))
}
fn equal_artwork(mut actual: Document, expected: &Document) -> bool {
    actual.ids = expected.ids.clone();
    actual == *expected
}
fn wave_tick(
    lab: &mut Lab,
    ctx: &egui::Context,
    time: &mut f64,
    events: Vec<egui::Event>,
    view: AudioView,
) {
    *time += 0.1;
    let mut output = ctx.run_ui(
        egui::RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, Vec2::new(800., 300.))),
            time: Some(*time),
            events,
            ..Default::default()
        },
        |root| {
            egui::CentralPanel::default().show(root, |ui| {
                let rect = Rect::from_min_max(Pos2::new(100., 80.), Pos2::new(700., 180.));
                let response = ui.allocate_rect(rect, Sense::click_and_drag());
                lab.audio_waveform_input(&response, rect, view);
            });
        },
    );
    output.textures_delta.clear();
}
fn button(pos: Pos2, pressed: bool) -> egui::Event {
    egui::Event::PointerButton {
        pos,
        button: egui::PointerButton::Primary,
        pressed,
        modifiers: egui::Modifiers::NONE,
    }
}
impl Lab {
    pub(crate) fn audit_assets(&mut self) -> Result<serde_json::Value> {
        let original = (
            self.document.clone(),
            std::mem::take(&mut self.history),
            std::mem::replace(
                &mut self.media_ui,
                media_ui::MediaUi::new(&self.document, 2),
            ),
            self.workspace.prefs.clone(),
            self.selected,
            self.selected_point,
            self.rig_tab,
            self.setup,
            self.frame,
            self.playing,
            self.message.clone(),
        );
        let result = (|| -> Result<serde_json::Value> {
            let (source, wav, png) = fixture()?;
            let package = self
                .smoke_path
                .as_ref()
                .context("Asset audit requires --smoke-test")?
                .with_extension("assets.riglab");
            ensure!(!package.exists(), "Use a new audit output path");
            project_io::save(&package, &source)?;
            let directory = package.with_extension("media");
            std::fs::create_dir(&directory)?;
            let image_path = directory.join("Patch.png");
            let audio_path = directory.join("Beat.wav");
            let library_path = directory.join("Spark.riglab");
            let bad_path = directory.join("Unsupported.psd");
            std::fs::write(&image_path, &png)?;
            std::fs::write(&audio_path, &wav)?;
            std::fs::write(&bad_path, b"8BPSunsupported")?;
            project_io::save(
                &library_path,
                &import::parse(media_catalog::STARTERS[0].1, "Spark")?,
            )?;
            let before_file = std::fs::read(&package)?;
            self.document = source.clone();
            self.history = History::default();
            self.media_ui = media_ui::MediaUi::new(&source, 2);
            self.setup = true;
            self.frame = 0.;
            self.selected = None;
            self.playing = false;
            let mut cases = Vec::new();
            let mut passed =
                |name: &str| cases.push(serde_json::json!({"case":name,"passed":true}));
            self.media_ui.browser.ready =
                Some(prepare(&image_path, source.document_id.clone(), 0)?);
            ensure!(
                self.document == source && !self.history.is_dirty(),
                "Preparing PNG authored edits"
            );
            passed("png-preparation-is-read-only");
            self.cancel_media_preview();
            ensure!(
                self.media_ui.browser.ready.is_none() && self.document == source,
                "Cancel changed artwork"
            );
            passed("cancel-review-preserves-project");
            self.media_ui.browser.ready =
                Some(prepare(&image_path, source.document_id.clone(), 0)?);
            ensure!(
                self.apply_media_preview(false) && self.history.undo_len() == 1,
                "Artwork insertion was not one edit"
            );
            let inserted = self.document.clone();
            self.history.undo(&mut self.document)?;
            ensure!(
                equal_artwork(self.document.clone(), &source),
                "Artwork undo mismatch"
            );
            self.history.redo(&mut self.document)?;
            ensure!(self.document == inserted, "Artwork redo changed IDs");
            passed("artwork-import-one-undo-and-exact-redo");
            self.document = source.clone();
            self.history = History::default();
            self.media_ui.browser.ready = Some(prepare(&image_path, "another-project".into(), 0)?);
            ensure!(
                !self.apply_media_preview(false)
                    && self.document == source
                    && self.media_ui.browser.ready.is_some(),
                "Review crossed project ownership"
            );
            passed("review-owner-guard-prevents-cross-project-import");
            self.media_ui.browser.ready =
                Some(prepare(&image_path, source.document_id.clone(), 0)?);
            self.document.root.locked = true;
            let locked = self.document.clone();
            ensure!(
                !self.apply_media_preview(false)
                    && self.document == locked
                    && self.media_ui.browser.ready.is_some(),
                "Locked destination lost review or edited"
            );
            passed("locked-artwork-destination-retains-review");
            self.document = source.clone();
            self.history = History::default();
            self.media_ui.browser.error = None;
            self.media_ui.browser.ready =
                Some(prepare(&audio_path, source.document_id.clone(), 12)?);
            self.frame = 24.;
            ensure!(
                self.apply_media_preview(false) && self.history.undo_len() == 1,
                "Audio import failed"
            );
            let audio = self.document.media.clips[&self.media_ui.selected_clip.unwrap()].clone();
            ensure!(
                audio.start == 12 && self.document.media.audio.len() == source.media.audio.len(),
                "Audio review changed start or duplicated samples"
            );
            passed("audio-review-captures-start-and-deduplicates-source");
            let imported = self.document.clone();
            self.history.undo(&mut self.document)?;
            ensure!(
                equal_artwork(self.document.clone(), &source),
                "Audio undo mismatch"
            );
            self.history.redo(&mut self.document)?;
            ensure!(self.document == imported, "Audio redo changed identity");
            passed("audio-import-one-undo-and-exact-redo");
            let missing = directory.join("Disposable.wav");
            std::fs::write(&missing, &wav)?;
            self.media_ui.browser.ready = Some(prepare(&missing, source.document_id.clone(), 0)?);
            std::fs::remove_file(&missing)?;
            ensure!(
                self.apply_media_preview(false),
                "Prepared source depended on disk"
            );
            passed("prepared-audio-snapshot-survives-source-removal");
            for path in [&bad_path, &directory.join("Missing.riglab")] {
                let before = self.document.clone();
                ensure!(
                    prepare(path, source.document_id.clone(), 0).is_err()
                        && self.document == before,
                    "Bad source mutated destination"
                );
            }
            passed("unsupported-or-missing-source-fails-without-edit");
            let source_library = std::fs::read(&library_path)?;
            self.media_ui.browser.ready =
                Some(prepare(&library_path, source.document_id.clone(), 0)?);
            ensure!(
                self.apply_media_preview(false) && std::fs::read(&library_path)? == source_library,
                "Library insertion rewrote source"
            );
            passed("library-insertion-keeps-source-independent");
            self.document = source.clone();
            self.history = History::default();
            self.media_ui = media_ui::MediaUi::new(&source, 0);
            self.frame = 0.;
            let first = *source.media.clips.keys().next().unwrap();
            self.media_ui.selected_clip = Some(first);
            ensure!(
                self.navigate_audio_cue(true) && self.frame == 12.,
                "First cue navigation failed"
            );
            ensure!(
                self.navigate_audio_cue(true) && self.frame == 24.,
                "Next cue navigation failed"
            );
            ensure!(
                self.navigate_audio_cue(false) && self.frame == 12. && self.document == source,
                "Previous cue navigation edited timing"
            );
            passed("cue-navigation-seeks-without-authoring");
            let ctx = egui::Context::default();
            let mut time = 0.;
            let view = AudioView::shot(&source.animation.shot);
            let p = Pos2::new(400., 130.);
            wave_tick(self, &ctx, &mut time, vec![], view);
            wave_tick(
                self,
                &ctx,
                &mut time,
                vec![egui::Event::PointerMoved(p), button(p, true)],
                view,
            );
            wave_tick(self, &ctx, &mut time, vec![button(p, false)], view);
            ensure!(
                self.frame == 36. && self.document == source && !self.history.is_dirty(),
                "Waveform click changed project or sought wrong frame"
            );
            passed("waveform-click-seeks-shot-frame-without-edit");
            wave_tick(
                self,
                &ctx,
                &mut time,
                vec![egui::Event::PointerMoved(p), button(p, true)],
                view,
            );
            let outside = Pos2::new(900., 130.);
            wave_tick(
                self,
                &ctx,
                &mut time,
                vec![egui::Event::PointerMoved(outside)],
                view,
            );
            wave_tick(self, &ctx, &mut time, vec![button(outside, false)], view);
            ensure!(
                self.frame == 71. && self.document == source,
                "Waveform drag escaped shot"
            );
            passed("waveform-drag-clamps-to-shot");
            self.media_ui.browser.clip_view = true;
            self.media_ui.browser.audio_search = "Echo".into();
            self.media_ui.browser.collection = 1;
            ensure!(
                self.document == source && !self.history.is_dirty(),
                "Search or fit authored data"
            );
            passed("search-filter-fit-and-selection-are-ui-only");
            let clip = &source.media.clips[&first];
            let peaks = Peaks::new(&source.media.audio[&clip.asset].bytes)?;
            let muted = AudioClip {
                gain: 0.,
                muted: true,
                ..clip.clone()
            };
            ensure!(
                peaks.at_timeline(&muted, &source.animation.shot, 0., 1.) > 0.,
                "Source waveform vanished for muted clip"
            );
            passed("source-waveform-remains-visible-with-gain-zero-and-mute");
            self.document = project_io::load(&package)?.document;
            ensure!(
                self.document.media.audio == source.media.audio,
                "Embedded sources did not reopen"
            );
            passed("embedded-source-details-survive-package-roundtrip");
            let spark = import::parse(media_catalog::STARTERS[0].1, "Spark")?;
            let snapshot = spark.clone();
            let ready =
                prepared_artwork(spark, source.document_id.clone(), "Spark".into(), None, 0)?;
            let Payload::Artwork(art) = ready.payload else {
                unreachable!()
            };
            ensure!(
                *art == snapshot && self.document == source,
                "Thumbnail preparation altered model"
            );
            passed("artwork-thumbnails-preserve-geometry-and-source");
            ensure!(
                std::fs::read(&package)? == before_file
                    && std::fs::read(&image_path)? == png
                    && std::fs::read(&audio_path)? == wav,
                "Audit rewrote original source files"
            );
            Ok(
                serde_json::json!({"version":env!("CARGO_PKG_VERSION"),"schema":source.version,"cases":cases,"practice_project":package,"media_directory":directory,"source_file_unchanged":true,"synthetic_pointer_and_keyboard":true,"physical_audio_device_tested":false}),
            )
        })();
        (
            self.document,
            self.history,
            self.media_ui,
            self.workspace.prefs,
            self.selected,
            self.selected_point,
            self.rig_tab,
            self.setup,
            self.frame,
            self.playing,
            self.message,
        ) = original;
        self.workspace_flags();
        self.refresh_pose();
        result
    }
}
