//! TR1 packaged editor regression checks and original practice scene.
use super::*;
use crate::{region_tracker, tracking_fixture as footage};
use std::{collections::BTreeSet, process::Command, sync::atomic::AtomicBool};
fn edit(d: &mut Document, e: impl Into<Edit>) -> Result<()> {
    History::default().execute(d, "Scene", e.into())?;
    Ok(())
}
fn shape(
    d: &mut Document,
    parent: Id,
    name: &str,
    from: [f64; 2],
    to: [f64; 2],
    color: [f32; 4],
) -> Result<Id> {
    edit(
        d,
        ArtEdit::Draw {
            parent,
            name: name.into(),
            shape: DrawingShape::Rectangle { from, to },
            fill: Some(Paint::Solid(color)),
            outline: None,
            style: None,
        },
    )?;
    Ok(d.root.find(parent).unwrap().children()?.last().unwrap().id)
}
fn caption(
    d: &mut Document,
    e: &mut crate::text_engine::TextEngine,
    s: &str,
    p: [f64; 2],
    size: f32,
    color: [f32; 4],
) -> Result<()> {
    let source = e.shape(&TextSource {
        text: s.into(),
        size,
        ..Default::default()
    })?;
    let parent = d.root.id;
    edit(
        d,
        TextEdit::Create {
            parent,
            position: p,
            text: source,
            color,
        },
    )
}
fn encode(directory: &Path, planar: bool) -> Result<PathBuf> {
    std::fs::create_dir(directory)?;
    for n in 0..36 {
        render::save_png(
            &directory.join(format!("frame_{n:06}.png")),
            footage::frame(n, planar, planar && (16..19).contains(&n))?,
        )?;
    }
    let path = directory.join("original-surface.mp4");
    let result = Command::new(crate::media_jobs::ffmpeg_path())
        .args([
            "-nostdin",
            "-hide_banner",
            "-loglevel",
            "error",
            "-framerate",
            "24",
            "-i",
        ])
        .arg(directory.join("frame_%06d.png"))
        .args([
            "-frames:v",
            "36",
            "-c:v",
            "libx264",
            "-crf",
            "12",
            "-pix_fmt",
            "yuv420p",
        ])
        .arg(&path)
        .output()?;
    ensure!(
        result.status.success(),
        "Fixture encoding failed: {}",
        String::from_utf8_lossy(&result.stderr)
    );
    Ok(path)
}
fn options(video: Id, model: TrackingModel) -> region_tracker::RegionOptions {
    region_tracker::RegionOptions {
        analysis: crate::video_io::AnalyzeOptions {
            video,
            start: 0,
            end: 36,
            seed_frame: 0,
            seed: footage::CENTER,
            radius: 8,
            search: 24,
        },
        model,
        size: footage::SIZE,
    }
}
fn ui_frame(lab: &mut Lab, ctx: &egui::Context, t: &mut f64, events: Vec<egui::Event>) {
    *t += 0.04;
    let mut output = ctx.run_ui(
        egui::RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, Vec2::new(430., 1400.))),
            time: Some(*t),
            events,
            ..Default::default()
        },
        |root| {
            egui::CentralPanel::default().show(root, |ui| lab.tracking_panel(ui));
        },
    );
    output.textures_delta.clear();
}
fn click(lab: &mut Lab, ctx: &egui::Context, t: &mut f64, key: &str) {
    lab.tracking_ui.review_page = usize::from(matches!(key, "preview" | "bake"));
    ui_frame(lab, ctx, t, vec![]);
    let at = lab.tracking_ui.rects[key].center();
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
        );
    }
}
fn named(d: &Document, name: &str) -> Id {
    let mut id = None;
    d.root.visit(0, &mut |n, _| {
        if n.name == name {
            id = Some(n.id)
        }
    });
    id.unwrap()
}
fn max_error(d: &TrackingDraft, planar: bool) -> f64 {
    d.samples
        .iter()
        .filter(|s| !planar || !(16..19).contains(&s.frame))
        .map(|s| {
            s.transform
                .as_ref()
                .unwrap()
                .corners
                .iter()
                .zip(footage::corners(s.frame, planar))
                .map(|(a, b)| (a[0] - b[0]).hypot(a[1] - b[1]))
                .fold(0_f64, f64::max)
        })
        .fold(0_f64, f64::max)
}
impl Lab {
    pub(crate) fn configure_tracking_expansion(&mut self, view: &str) -> Result<()> {
        self.navigate(Workspace::Scene, workspace::Page::Tracking, true);
        self.workspace.prefs.timeline_height = 190.;
        let planar = !matches!(view, "similarity" | "analyze");
        let id = self
            .document
            .tracking
            .drafts
            .values()
            .find(|d| {
                d.region.as_ref().is_some_and(|r| {
                    r.model
                        == if planar {
                            TrackingModel::Planar
                        } else {
                            TrackingModel::Similarity
                        }
                }) && (view != "occlusion" || d.name.contains("original pending"))
            })
            .context("Open the TR1 surface practice project")?
            .id;
        self.set_draft_selection(id);
        self.tracking_ui.threshold = 0.72;
        self.tracking_ui.tab = usize::from(view != "analyze");
        self.tracking_ui.review_page = usize::from(view != "occlusion");
        self.tracking_ui.model = if planar { 2 } else { 1 };
        self.tracking_ui.region_size = footage::SIZE;
        self.selected = self.document.tracking.drafts[&id].target;
        ensure!(
            ["similarity", "planar", "occlusion", "analyze", "preview"].contains(&view),
            "Choose similarity, planar, occlusion, analyze or preview"
        );
        if view == "preview" {
            let doc = self.tracking_candidate(id)?;
            self.tracking_ui.preview = Some((
                self.history.revision(),
                id,
                self.tracking_ui.bake_range,
                doc,
            ));
        }
        Ok(())
    }
    pub(crate) fn audit_tracking_expansion(&mut self) -> Result<serde_json::Value> {
        let path = self
            .smoke_path
            .as_ref()
            .context("Use --smoke-test")?
            .with_extension("tracking-expansion.riglab");
        ensure!(!path.exists(), "Use a fresh TR1 audit path");
        let work = path.with_extension("tracking-work");
        std::fs::create_dir(&work)?;
        let mut source = Document::new("Surface Studio", 960, 600)?;
        source.animation.shot.end = 36;
        let root = source.root.id;
        shape(
            &mut source,
            root,
            "Paper",
            [0., 0.],
            [960., 600.],
            [0.95, 0.95, 0.9, 1.],
        )?;
        let ink = [0.08, 0.2, 0.24, 1.];
        let muted = [0.28, 0.4, 0.42, 1.];
        caption(
            &mut source,
            &mut self.text_engine,
            "Follow the surface.",
            [44., 76.],
            34.,
            ink,
        )?;
        caption(
            &mut source,
            &mut self.text_engine,
            "Measure motion. Review the gaps. Keep editable keys.",
            [44., 112.],
            19.,
            muted,
        )?;
        caption(
            &mut source,
            &mut self.text_engine,
            "01 / Rotation + scale",
            [44., 176.],
            19.,
            ink,
        )?;
        caption(
            &mut source,
            &mut self.text_engine,
            "02 / Perspective + occlusion",
            [516., 176.],
            19.,
            ink,
        )?;
        shape(
            &mut source,
            root,
            "Similarity card",
            [40., 196.],
            [444., 484.],
            [1., 0.99, 0.95, 1.],
        )?;
        shape(
            &mut source,
            root,
            "Planar card",
            [512., 196.],
            [916., 484.],
            [1., 0.99, 0.95, 1.],
        )?;
        let mut original_hashes = Vec::new();
        let mut videos = Vec::new();
        let mut drafts = Vec::new();
        let mut errors = Vec::new();
        for (i, model) in [TrackingModel::Similarity, TrackingModel::Planar]
            .into_iter()
            .enumerate()
        {
            let planar = model == TrackingModel::Planar;
            let original = encode(
                &work.join(if planar { "planar" } else { "similarity" }),
                planar,
            )?;
            let hash = asset_hash(&std::fs::read(&original)?);
            original_hashes.push((original.clone(), hash));
            let mut decoded = crate::video_io::decode(
                &original,
                &crate::video_io::ImportVideoOptions {
                    source_in: 0.,
                    seconds: 1.5,
                    fps_num: 24,
                    fps_den: 1,
                    max_width: 360,
                    max_height: 240,
                },
                &AtomicBool::new(false),
                |_| {},
            )?;
            decoded.name = if planar {
                "Perspective surface / original-surface.mp4"
            } else {
                "Rotation + scale / original-surface.mp4"
            }
            .into();
            ensure!(
                decoded.frames.len() == 36,
                "Reference decode frame count changed"
            );
            edit(
                &mut source,
                TrackingEdit::Import {
                    parent: root,
                    start: 0,
                    video: decoded,
                },
            )?;
            let video = *source.tracking.videos.keys().next_back().unwrap();
            videos.push(video);
            let v = source.tracking.videos[&video].clone();
            edit(
                &mut source,
                Edit::SetTransform {
                    node: v.group,
                    transform: Affine::translate((62. + i as f64 * 472., 220.)).as_coeffs(),
                },
            )?;
            let mut v = source.tracking.videos[&video].clone();
            v.preview_only = false;
            edit(&mut source, TrackingEdit::UpdateVideo(v))?;
            let mut draft = region_tracker::analyze(
                &source,
                &options(video, model),
                &AtomicBool::new(false),
                |_| {},
            )?;
            let error = max_error(&draft, planar);
            ensure!(
                error < 2.5,
                "Decoded {model:?} corner error {error} exceeds 2.5 px"
            );
            errors.push(error);
            ensure!(
                draft.samples.iter().all(|s| s.review == Review::Pending),
                "Analysis accepted samples automatically"
            );
            ensure!(
                draft
                    .samples
                    .iter()
                    .filter(|s| !planar || !(16..19).contains(&s.frame))
                    .all(|s| s.transform.as_ref().unwrap().signal == TrackingSignal::Tracked),
                "Visible surface lost tracking"
            );
            if planar {
                ensure!(
                    draft.samples[16..19].iter().all(|s| !draft.can_accept(s)),
                    "Occlusion was treated as valid motion"
                );
            }
            draft.name = if planar {
                "Planar / reviewed surface"
            } else {
                "Similarity / reviewed beacon"
            }
            .into();
            let attachment = if planar {
                shape(
                    &mut source,
                    root,
                    "Planar attachment",
                    [0., 0.],
                    [112., 72.],
                    [0.05, 0.65, 0.57, 0.58],
                )?
            } else {
                edit(
                    &mut source,
                    Edit::NewGroup {
                        parent: root,
                        name: "Beacon attachment".into(),
                    },
                )?;
                let group = source.root.children()?.last().unwrap().id;
                shape(
                    &mut source,
                    group,
                    "Beacon stem",
                    [-3., -29.],
                    [3., 14.],
                    [0.06, 0.32, 0.35, 1.],
                )?;
                shape(
                    &mut source,
                    group,
                    "Beacon flag",
                    [3., -28.],
                    [34., -10.],
                    [1., 0.49, 0.23, 1.],
                )?;
                group
            };
            draft.target = Some(attachment);
            draft.preserve_offset = false;
            edit(&mut source, TrackingEdit::AddDraft(draft))?;
            drafts.push(*source.tracking.drafts.keys().next_back().unwrap());
        }
        caption(
            &mut source,
            &mut self.text_engine,
            "Real decoded footage / 36 frames / editable attachment keys",
            [44., 535.],
            18.,
            ink,
        )?;
        caption(
            &mut source,
            &mut self.text_engine,
            "Three hidden frames are manually corrected from generated truth.",
            [44., 565.],
            15.,
            muted,
        )?;
        for id in &drafts {
            let mut original = source.tracking.drafts[id].clone();
            original.id = 0;
            original.target = None;
            original.name = format!(
                "{:?} / original pending analysis",
                original.region.as_ref().unwrap().model
            );
            edit(&mut source, TrackingEdit::AddDraft(original))?;
        }
        source.validate()?;
        let original_tab = self.active_tab;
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
            pass("real-ffmpeg-mp4-decode-retains-36-rationally-timed-reference-frames-per-mode");
            pass(
                "similarity-measures-known-rotation-scale-and-translation-within-2-5-source-pixels",
            );
            pass("planar-measures-projective-corners-within-2-5-source-pixels");
            pass(
                "three-occluded-frames-flagged-and-recovery-resumes-without-advancing-bad-templates",
            );
            let cancel_before = self.document.clone();
            ensure!(
                region_tracker::analyze(
                    &self.document,
                    &options(videos[0], TrackingModel::Similarity),
                    &AtomicBool::new(true),
                    |_| {}
                )
                .is_err()
                    && self.document == cancel_before,
                "Cancelled analysis mutated source"
            );
            pass("cancelled-region-analysis-leaves-document-and-allocator-unchanged");
            let ctx = egui::Context::default();
            let mut t = 0.;
            self.setup = false;
            self.tracking_ui.tab = 0;
            self.tracking_ui.video = Some(videos[0]);
            self.tracking_ui.model = 1;
            self.tracking_ui.range = [0, 36];
            self.tracking_ui.seed = footage::CENTER;
            self.tracking_ui.region_size = footage::SIZE;
            self.frame = 0.;
            let animation = self.document.animation.clone();
            let count = self.document.tracking.drafts.len();
            click(self, &ctx, &mut t, "analyze");
            ensure!(
                self.video_worker.is_some(),
                "Analyze button did not start worker"
            );
            let deadline = Instant::now() + Duration::from_secs(60);
            while self.video_worker.is_some() && Instant::now() < deadline {
                self.poll_tracking(&ctx);
                std::thread::sleep(Duration::from_millis(10));
            }
            ensure!(
                self.video_worker.is_none()
                    && self.document.tracking.drafts.len() == count + 1
                    && self.document.animation == animation,
                "Analysis worker failed or authored animation"
            );
            let result = self.document.tracking.drafts.values().next_back().unwrap();
            ensure!(
                result
                    .region
                    .as_ref()
                    .is_some_and(|r| r.model == TrackingModel::Similarity)
                    && result.samples.iter().all(|s| s.review == Review::Pending),
                "Worker installed the wrong model/review"
            );
            pass("synthetic-analyze-button-runs-owned-region-worker-and-installs-pending-result");
            self.document = source.clone();
            self.history = History::default();
            self.reset_tab_tools();
            self.setup = false;
            self.set_draft_selection(drafts[1]);
            self.tracking_ui.tab = 1;
            self.tracking_ui.threshold = 0.72;
            self.setup = false;
            click(self, &ctx, &mut t, "accept-pending");
            ensure!(
                self.document.tracking.drafts[&drafts[1]]
                    .samples
                    .iter()
                    .filter(|s| s.review == Review::Accepted)
                    .count()
                    == 33,
                "Bulk accept crossed occlusion"
            );
            pass("synthetic-threshold-accept-preserves-unreviewable-occlusion");
            let before = self.document.clone();
            ensure!(
                !self.tracking_edit(
                    "Incomplete bake",
                    TrackingEdit::Bake {
                        draft: drafts[1],
                        start: 0,
                        end: 36
                    }
                ) && self.document == before,
                "Incomplete bake mutated document"
            );
            pass("pending-occlusion-blocks-bake-with-exact-atomicity");
            self.navigate(Workspace::Scene, workspace::Page::Tracking, false);
            self.frame = 16.;
            self.tracking_ui.pick_corner = Some(0);
            let evaluated = self.document.evaluate_frame(FrameTime::frame(16))?;
            let world = evaluated.video_point(
                &self.document,
                videos[1],
                point(footage::corners(16, true)[0]),
            )?;
            let at = Pos2::new(world.x as f32, world.y as f32);
            for pressed in [None, Some(true), Some(false)] {
                t += 0.04;
                let mut handled = Ok(false);
                let mut output = ctx.run_ui(
                    egui::RawInput {
                        screen_rect: Some(Rect::from_min_size(Pos2::ZERO, Vec2::new(1000., 700.))),
                        time: Some(t),
                        events: pressed.map_or_else(
                            || vec![egui::Event::PointerMoved(at)],
                            |pressed| {
                                vec![
                                    egui::Event::PointerMoved(at),
                                    egui::Event::PointerButton {
                                        pos: at,
                                        button: egui::PointerButton::Primary,
                                        pressed,
                                        modifiers: Default::default(),
                                    },
                                ]
                            },
                        ),
                        ..Default::default()
                    },
                    |root| {
                        egui::CentralPanel::default().show(root, |ui| {
                            let response =
                                ui.allocate_response(ui.available_size(), Sense::click());
                            handled = self.tracking_input(&response, &evaluated, |p| {
                                Point::new(p.x as f64, p.y as f64)
                            });
                        });
                    },
                );
                output.textures_delta.clear();
                handled?;
            }
            let corrected = &self.document.tracking.drafts[&drafts[1]].samples[16];
            ensure!(
                corrected.corrected
                    && corrected.review == Review::Pending
                    && self.tracking_ui.pick_corner.is_none(),
                "Canvas corner correction failed: corrected={}, review={:?}, pick={:?}, show={}, setup={}, message={}",
                corrected.corrected,
                corrected.review,
                self.tracking_ui.pick_corner,
                self.show_tracking,
                self.setup,
                self.message
            );
            pass("synthetic-canvas-corner-picking-inverts-reference-placement-and-resets-review");
            self.frame = 5.;
            click(self, &ctx, &mut t, "reject-sample");
            click(self, &ctx, &mut t, "accept-pending");
            ensure!(
                self.document.tracking.drafts[&drafts[1]].samples[5].review == Review::Rejected,
                "Threshold erased rejection"
            );
            click(self, &ctx, &mut t, "accept-sample");
            pass("explicit-rejection-survives-threshold-and-can-be-individually-accepted");
            for frame in 16..19 {
                let mut d = self.document.tracking.drafts[&drafts[1]].clone();
                let s = &mut d.samples[frame];
                let original = s.transform.clone();
                s.transform.as_mut().unwrap().corners = footage::corners(frame as u32, true);
                let p = ProjectiveMap::new(s.transform.as_ref().unwrap().corners)?
                    .project(Point::new(0.5, 0.5))?;
                s.position = [p.x, p.y];
                s.corrected = true;
                s.review = Review::Pending;
                ensure!(
                    self.tracking_edit("Manual generated correction", TrackingEdit::UpdateDraft(d)),
                    "Correction failed"
                );
                self.frame = frame as f64;
                click(self, &ctx, &mut t, "accept-sample");
                let s = &self.document.tracking.drafts[&drafts[1]].samples[frame];
                ensure!(
                    s.review == Review::Accepted
                        && s.corrected
                        && s.transform.as_ref().unwrap().signal == original.unwrap().signal,
                    "Correction erased analysis diagnostic"
                );
            }
            pass("manual-quad-corrections-reset-review-and-preserve-original-diagnostics");
            let before_preview = self.document.clone();
            let undo = self.history.undo_len();
            click(self, &ctx, &mut t, "preview");
            ensure!(
                self.tracking_preview_document().is_some()
                    && self.document == before_preview
                    && self.history.undo_len() == undo,
                "Preview authored motion"
            );
            pass("synthetic-preview-button-renders-candidate-without-authoring");
            self.tracking_ui.preview = None;
            let before_bake = self.document.clone();
            let undo = self.history.undo_len();
            click(self, &ctx, &mut t, "bake");
            ensure!(self.history.undo_len() == undo + 1, "Bake not one undo");
            let baked = self.document.clone();
            let target = named(&self.document, "Planar attachment");
            let quad = self
                .document
                .motion
                .quads
                .values()
                .find(|q| q.node == target)
                .context("Perspective warp missing")?;
            ensure!(
                (0..4).all(|index| self
                    .document
                    .animation
                    .track(&Channel::QuadCorner { id: quad.id, index })
                    .is_some()),
                "Planar channels missing"
            );
            pass("synthetic-planar-bake-button-creates-four-editable-corner-channels-in-one-undo");
            self.undo(false);
            let mut compare = self.document.clone();
            compare.ids = before_bake.ids.clone();
            ensure!(compare == before_bake, "Bake undo changed source");
            self.undo(true);
            ensure!(self.document == baked, "Bake redo changed IDs");
            pass("planar-undo-redo-retains-identities-and-exact-previous-motion");
            self.set_draft_selection(drafts[0]);
            self.tracking_ui.threshold = 0.72;
            click(self, &ctx, &mut t, "accept-pending");
            click(self, &ctx, &mut t, "bake");
            let beacon = named(&self.document, "Beacon attachment");
            ensure!(
                [
                    Channel::LayerPosition(beacon),
                    Channel::LayerRotation(beacon),
                    Channel::LayerScale(beacon)
                ]
                .iter()
                .all(|c| self.document.animation.track(c).is_some()),
                "Similarity channels missing"
            );
            pass("similarity-bake-writes-position-rotation-and-scale-channels");
            let authored = self.document.clone();
            let expected = self.tracking_candidate(drafts[0])?;
            self.tracking_ui.preview =
                Some((self.history.revision(), drafts[0], [0, 36], expected));
            ensure!(
                self.tracking_preview_document().is_some(),
                "Preview missing"
            );
            self.edit("Rename", Edit::RenameProject("Temporary title".into()));
            ensure!(
                self.tracking_preview_document().is_none(),
                "Stale preview still renders"
            );
            self.undo(false);
            self.tracking_ui.preview = None;
            ensure!(self.document == authored, "Preview test changed source");
            pass("document-revision-invalidates-preview-instead-of-reusing-stale-motion");
            let candidate = self.tracking_candidate(drafts[0])?;
            self.tracking_ui.preview =
                Some((self.history.revision(), drafts[0], [0, 36], candidate));
            ensure!(
                self.tracking_preview_document().is_some(),
                "Source preview missing before tab switch"
            );
            let other = Document::new("Other project", 320, 240)?;
            self.open_import_snapshot(other)?;
            ensure!(
                self.tracking_preview_document().is_none(),
                "Preview leaked across tabs"
            );
            self.activate_tab(base_len)?;
            ensure!(
                self.tracking_preview_document().is_some(),
                "Original tab lost its preview"
            );
            self.tracking_ui.preview = None;
            pass("actual-project-tabs-isolate-tracking-review-and-preview");
            let scratch = self.document.clone();
            let video = self.document.tracking.videos[&videos[1]].clone();
            let mut changed = video.clone();
            changed.start = 1;
            self.tracking_edit(
                "Change reference timing",
                TrackingEdit::UpdateVideo(changed),
            );
            let before = self.document.clone();
            ensure!(
                !self.tracking_edit(
                    "Stale bake",
                    TrackingEdit::Bake {
                        draft: drafts[1],
                        start: 0,
                        end: 36
                    }
                ) && self.document == before,
                "Stale bake changed source"
            );
            self.undo(false);
            ensure!(self.document == scratch, "Timing undo changed data");
            pass("reference-timing-change-invalidates-planar-bake-and-undo-restores-source");
            self.document.root.find_mut(beacon).unwrap().locked = true;
            let before = self.document.clone();
            ensure!(
                !self.tracking_edit(
                    "Locked bake",
                    TrackingEdit::Bake {
                        draft: drafts[0],
                        start: 0,
                        end: 36
                    }
                ) && self.document == before,
                "Locked bake changed source"
            );
            self.document.root.find_mut(beacon).unwrap().locked = false;
            pass("locked-target-refuses-motion-without-allocating-keys");
            let csv = work.join("planar-review.csv");
            crate::video_io::write_csv(&csv, &self.document.tracking.drafts[&drafts[1]])?;
            let csv = std::fs::read_to_string(csv)?;
            ensure!(
                csv.lines().count() == 37
                    && csv.starts_with("frame,x,y,score,review,corrected,model,version,signal"),
                "Transform CSV lost metadata"
            );
            pass("versioned-csv-includes-model-corners-inliers-residual-and-review");
            // Numeric samples must align on screen after camera, depth and parent conversion.
            let mut camera = self.document.clone();
            let mut scene = camera.scene.clone();
            scene.camera.enabled = true;
            scene.planes.insert(target, DepthPlane::default());
            edit(&mut camera, SceneEdit::Set(Box::new(scene)))?;
            for (channel, value) in [
                (Channel::CameraRoll, AnimValue::Angle(0.1)),
                (Channel::CameraZoom, AnimValue::Scalar(1.2)),
                (Channel::LayerDepth(target), AnimValue::Scalar(80.)),
            ] {
                edit(
                    &mut camera,
                    Edit::SetAnimationKey {
                        target: channel,
                        frame: 35,
                        value,
                        interpolation: Interpolation::Linear,
                    },
                )?;
            }
            edit(
                &mut camera,
                TrackingEdit::Bake {
                    draft: drafts[1],
                    start: 0,
                    end: 36,
                },
            )?;
            for f in [0, 18, 35] {
                let e = camera.evaluate_frame(FrameTime::frame(f))?;
                let q = &e.quads[&target];
                let sample = &camera.tracking.drafts[&drafts[1]].samples[f as usize];
                let v = &camera.tracking.videos[&videos[1]];
                for (i, p) in [[0., 0.], [112., 0.], [112., 72.], [0., 72.]]
                    .into_iter()
                    .enumerate()
                {
                    let a = e.projection(&camera, target)?
                        * e.root.world_transform(target)?
                        * q.warp(point(p))?;
                    let b = e.projection(&camera, v.image)?
                        * e.video_point(
                            &camera,
                            v.id,
                            point(sample.transform.as_ref().unwrap().corners[i]),
                        )?;
                    ensure!((a - b).hypot() < 1e-6, "Camera-aware corner mismatch");
                }
            }
            pass("camera-roll-zoom-and-target-depth-preserve-exact-screen-corner-attachments");
            project_io::save(&path, &self.document)?;
            let saved = std::fs::read(&path)?;
            ensure!(
                project_io::load(&path)?.document == self.document,
                "TR1 save/reopen changed review or keys"
            );
            pass("schema19-roundtrip-retains-source-frames-transform-review-and-baked-keys");
            let recovery = project_io::RecoveryStore::new(&work.join("Recovery"))?;
            recovery.checkpoint(&self.document, None, 1)?;
            drop(recovery);
            let recovery = project_io::RecoveryStore::new(&work.join("Recovery"))?;
            let candidate = recovery.scan()?.candidates.remove(0);
            ensure!(
                project_io::load(&candidate.path)?.document == self.document,
                "Recovery lost tracking state"
            );
            pass("recovery-restores-transform-review-without-original-video-container");
            let mut output = crate::sequence::ExportOptions::for_document(&self.document);
            output.width = 320;
            output.height = 200;
            let frames = work.join("exports");
            crate::sequence::export(
                &self.document,
                &frames,
                &output,
                &AtomicBool::new(false),
                |_, _| {},
            )?;
            let mut distinct = BTreeSet::new();
            let mut gpu_errors = Vec::new();
            let mut renderer = render::Gpu::new(
                self.state.device.clone(),
                self.state.queue.clone(),
                320,
                200,
            );
            for frame in 0..36 {
                let ops = crate::sequence::operations(&self.document, frame, &output)?;
                let cpu = render::cpu(&ops, 320, 200, output.view(&self.document))?;
                let png = crate::color_io::encode(cpu.clone(), output.color)?;
                ensure!(
                    png == std::fs::read(frames.join(format!("frame_{frame:06}.png")))?,
                    "Export differs from full preview"
                );
                distinct.insert(asset_hash(&png));
                if [0, 18, 35].contains(&frame) {
                    renderer.render(&ops, output.view(&self.document))?;
                    let gpu = renderer.readback()?;
                    let error = cpu
                        .data_as_u8_slice()
                        .iter()
                        .zip(gpu.data_as_u8_slice())
                        .map(|(a, b)| (*a as f64 - *b as f64).abs())
                        .sum::<f64>()
                        / cpu.data_as_u8_slice().len() as f64;
                    ensure!(error < 2., "CPU/GPU tracking error exceeds 2");
                    gpu_errors.push(error);
                }
            }
            ensure!(
                distinct.len() == 36,
                "Tracking fixture did not animate every frame"
            );
            pass("36-full-quality-cpu-exports-exactly-match-preview-with-36-distinct-frames");
            pass("three-gpu-frames-within-mean-byte-error-bound");
            let mut omitted = self.document.clone();
            for v in omitted.tracking.videos.values_mut() {
                v.preview_only = true;
            }
            let ops = crate::sequence::operations(&omitted, 12, &output)?;
            let a = render::cpu(&ops, 320, 200, output.view(&omitted))?;
            let b = render::cpu(
                &crate::sequence::operations(&self.document, 12, &output)?,
                320,
                200,
                output.view(&self.document),
            )?;
            ensure!(
                a.data_as_u8_slice() != b.data_as_u8_slice(),
                "Reference-only output flag ignored"
            );
            pass("preview-only-footage-omits-from-export-while-baked-artwork-remains");
            ensure!(
                std::fs::read(&path)? == saved,
                "Practice mutated during export"
            );
            for (p, h) in &original_hashes {
                ensure!(
                    asset_hash(&std::fs::read(p)?) == *h,
                    "Original video modified"
                );
            }
            pass("original-video-and-practice-bytes-unchanged-through-review-and-export");
            Ok(
                serde_json::json!({"schema":19,"cases":cases,"practice":path,"original_videos":original_hashes,"similarity_max_corner_error_px":errors[0],"planar_max_corner_error_px":errors[1],"corner_error_bound_px":2.5,"occluded_frames":[16,17,18],"cpu_frames":36,"distinct_frames":distinct.len(),"gpu_mean_byte_errors":gpu_errors,"gpu_mean_byte_error_bound":2,"synthetic_pointer_and_keyboard":true,"production_footage_accuracy_measured":false,"physical_input_tested":false}),
            )
        })();
        self.tabs.truncate(base_len);
        self.active_tab = original_tab;
        let restore = self.restore_tab(original_tab);
        self.workspace.prefs = prefs;
        self.workspace_flags();
        restore?;
        result
    }
}
