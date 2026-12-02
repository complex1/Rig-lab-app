use super::*;
use art_ui::DrawMode;
fn add(
    doc: &mut Document,
    name: &str,
    samples: Vec<InkSample>,
    style: InkStyle,
    color: [f32; 4],
) -> Result<Id> {
    let root = doc.root.id;
    History::default().execute(
        doc,
        "Ink study",
        ArtEdit::Draw {
            parent: root,
            name: name.into(),
            shape: DrawingShape::Brush { samples, style },
            fill: Some(Paint::Solid(color)),
            outline: None,
            style: None,
        }
        .into(),
    )?;
    Ok(doc.root.children()?.last().unwrap().id)
}
fn fixture() -> Result<Document> {
    let mut d = Document::new("Brush Studio", 800, 600)?;
    d.animation.shot.end = 48;
    for (name, y, style, color, pressure) in [
        (
            "Pressure ribbon",
            140.,
            InkStyle {
                diameter: 36.,
                minimum: 0.05,
                ..Default::default()
            },
            [0.13, 0.35, 0.32, 1.],
            true,
        ),
        (
            "Tapered sweep",
            280.,
            InkStyle {
                diameter: 28.,
                taper_start: 0.35,
                taper_end: 0.35,
                ..Default::default()
            },
            [0.94, 0.52, 0.31, 1.],
            false,
        ),
        (
            "Round marker",
            420.,
            InkStyle {
                diameter: 36.,
                minimum: 0.55,
                smoothing: 0.6,
                ..Default::default()
            },
            [0.39, 0.82, 0.73, 0.7],
            true,
        ),
    ] {
        let samples = (0..49)
            .map(|i| {
                let t = i as f64 / 48.;
                InkSample {
                    position: [100. + 600. * t, y + (t * std::f64::consts::TAU).sin() * 34.],
                    pressure: if pressure {
                        0.05 + 0.95 * (t * std::f64::consts::PI).sin().powi(2)
                    } else {
                        1.
                    },
                }
            })
            .collect();
        add(&mut d, name, samples, style, color)?;
    }
    for (i, p) in [0.1, 0.5, 1.].into_iter().enumerate() {
        add(
            &mut d,
            &format!("Pressure dot {}", i + 1),
            vec![InkSample {
                position: [300. + i as f64 * 100., 530.],
                pressure: p,
            }],
            InkStyle {
                diameter: 40.,
                ..Default::default()
            },
            [0.94, 0.73, 0.4, 1.],
        )?;
    }
    d.validate()?;
    Ok(d)
}
fn tick(lab: &mut Lab, ctx: &egui::Context, t: &mut f64, events: Vec<egui::Event>) {
    *t += 0.05;
    let mut out = ctx.run_ui(
        egui::RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, Vec2::new(800., 600.))),
            time: Some(*t),
            events,
            ..Default::default()
        },
        |root| {
            lab.shortcuts(root.ctx());
            egui::CentralPanel::default().show(root, |ui| {
                let r = ui.allocate_rect(
                    Rect::from_min_size(Pos2::ZERO, Vec2::new(800., 600.)),
                    Sense::click_and_drag(),
                );
                lab.drawing_input(ui, &r, |p| Point::new(p.x as f64, p.y as f64));
            });
        },
    );
    out.textures_delta.clear();
}
fn input(
    lab: &mut Lab,
    ctx: &egui::Context,
    t: &mut f64,
    pos: Pos2,
    force: Option<f32>,
    phase: egui::TouchPhase,
    button: Option<bool>,
) {
    let mut events = vec![egui::Event::PointerMoved(pos)];
    if let Some(force) = force {
        events.push(egui::Event::Touch {
            device_id: egui::TouchDeviceId(1),
            id: egui::TouchId(1),
            phase,
            pos,
            force: Some(force),
        });
    }
    if let Some(pressed) = button {
        events.push(egui::Event::PointerButton {
            pos,
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: egui::Modifiers::NONE,
        });
    }
    tick(lab, ctx, t, events);
}
fn stroke(lab: &mut Lab, ctx: &egui::Context, t: &mut f64, pressure: bool) {
    tick(lab, ctx, t, vec![]);
    input(
        lab,
        ctx,
        t,
        Pos2::new(100., 80.),
        pressure.then_some(0.15),
        egui::TouchPhase::Start,
        Some(true),
    );
    for (x, p) in [(160., 0.4), (240., 1.), (320., 0.4), (400., 0.15)] {
        input(
            lab,
            ctx,
            t,
            Pos2::new(x, 80.),
            pressure.then_some(p),
            egui::TouchPhase::Move,
            None,
        );
    }
    input(
        lab,
        ctx,
        t,
        Pos2::new(400., 80.),
        pressure.then_some(0.15),
        egui::TouchPhase::End,
        Some(false),
    );
}
fn reset(lab: &mut Lab, source: &Document) {
    lab.document = source.clone();
    lab.history = History::default();
    lab.art = art_ui::DrawingUi::default();
    lab.art.mode = DrawMode::Brush;
    lab.art.target = Some(source.root.id);
    lab.setup = true;
    lab.frame = 12.;
    lab.tool = Tool::Drawing;
    lab.playing = false;
    lab.workspace.prefs.workspace = Workspace::Draw;
    lab.workspace.prefs.page = workspace::Page::Drawing;
    lab.workspace_flags();
}
fn authored_equal(mut actual: Document, expected: &Document) -> bool {
    actual.ids = expected.ids.clone();
    actual == *expected
}
impl Lab {
    pub(crate) fn audit_brush(&mut self) -> Result<serde_json::Value> {
        let original = (
            self.document.clone(),
            std::mem::take(&mut self.history),
            std::mem::take(&mut self.art),
            self.selected,
            self.setup,
            self.frame,
            self.playing,
            self.tool,
            self.workspace.prefs.clone(),
            self.message.clone(),
            self.file.clone(),
            self.saved_fingerprint.clone(),
            std::mem::replace(&mut self.tabs, vec![None]),
            self.active_tab,
        );
        let result = (|| -> Result<serde_json::Value> {
            let source = fixture()?;
            let package = self
                .smoke_path
                .as_ref()
                .context("Brush audit requires smoke-test")?
                .with_extension("brush.riglab");
            ensure!(!package.exists(), "Use a new audit path");
            project_io::save(&package, &source)?;
            let before_file = std::fs::read(&package)?;
            let ctx = egui::Context::default();
            let mut t = 0.;
            let mut cases = Vec::new();
            let mut pass = |name: &str| cases.push(serde_json::json!({"case":name,"passed":true}));
            ensure!(
                self.tablet.installed(),
                "Native tablet monitor did not install: {:?}",
                self.tablet.error
            );
            pass("macos-local-tablet-monitor-installs-for-editor-window");
            reset(self, &source);
            stroke(self, &ctx, &mut t, true);
            ensure!(
                self.history.undo_len() == 1 && self.art.draft.is_empty(),
                "Pressure stroke was not one committed edit: undo={}, draft={}, message={}",
                self.history.undo_len(),
                self.art.draft.len(),
                self.message
            );
            let created = self.document.root.children()?.last().unwrap().id;
            let Content::Path {
                geometry,
                ref fill,
                ref outline,
                ..
            } = self.document.root.find(created).unwrap().content
            else {
                anyhow::bail!("Ink is not editable vector geometry")
            };
            ensure!(
                fill.is_some() && outline.is_none(),
                "Brush did not create a filled contour"
            );
            let path = self.document.geometries[&geometry].path()?;
            use kurbo::Shape;
            ensure!(
                path.winding(Point::new(240., 85.)) != 0
                    && path.winding(Point::new(100., 85.)) == 0,
                "Pressure did not alter the visible width"
            );
            pass("pointer-pressure-changes-width-and-commits-editable-vector-ink");
            let after = self.document.clone();
            self.history.undo(&mut self.document)?;
            ensure!(
                authored_equal(self.document.clone(), &source),
                "Stroke undo changed existing artwork"
            );
            self.history.redo(&mut self.document)?;
            ensure!(self.document == after, "Stroke redo changed geometry IDs");
            pass("stroke-undo-is-atomic-and-redo-keeps-point-identities");
            let roundtrip = package.with_extension("roundtrip.riglab");
            project_io::save(&roundtrip, &self.document)?;
            ensure!(
                project_io::load(&roundtrip)?.document == self.document,
                "Brush package lost vector geometry"
            );
            pass("current-schema-package-roundtrip-keeps-committed-ink");
            let mut rig = self.document.clone();
            let mut h = History::default();
            let bone = rig.ids.next;
            h.execute(
                &mut rig,
                "Ink bone",
                Edit::CreateBone {
                    parent: None,
                    head: [100., 80.],
                    tip: [400., 80.],
                    name: "Ink bend".into(),
                },
            )?;
            h.execute(
                &mut rig,
                "Bind ink",
                Edit::SetSkinBinding {
                    node: created,
                    binding: Some(Binding::Rigid(bone)),
                },
            )?;
            let view = Affine::scale(0.12);
            let a = render::cpu(&render::at_frame(&rig, FrameTime::frame(0))?, 96, 72, view)?;
            h.execute(
                &mut rig,
                "Bend",
                Edit::SetBonePose(std::collections::BTreeMap::from([(bone, 0.4)])),
            )?;
            let b = render::cpu(&render::at_frame(&rig, FrameTime::frame(0))?, 96, 72, view)?;
            ensure!(
                a.data_as_u8_slice() != b.data_as_u8_slice(),
                "Rigid binding did not deform ink artwork"
            );
            pass("committed-ink-participates-in-existing-bone-evaluation");
            let mut options = crate::sequence::ExportOptions::for_document(&self.document);
            options.start = 0;
            options.end = 3;
            options.width = 96;
            options.height = 72;
            let frames = package.with_extension("frames");
            crate::sequence::export(
                &self.document,
                &frames,
                &options,
                &std::sync::atomic::AtomicBool::new(false),
                |_, _| {},
            )?;
            for frame in 0..3 {
                let ops = crate::sequence::operations(&self.document, frame, &options)?;
                let image = render::cpu(&ops, 96, 72, options.view(&self.document))?;
                ensure!(
                    std::fs::read(frames.join(format!("frame_{frame:06}.png")))?
                        == crate::color_io::encode(image, options.color)?,
                    "Brush preview/export diverged"
                );
            }
            pass("exported-frames-match-committed-cpu-preview-byte-for-byte");
            let ops = crate::sequence::operations(&self.document, 0, &options)?;
            let cpu = render::cpu(&ops, 96, 72, options.view(&self.document))?;
            let mut gpu =
                render::Gpu::new(self.state.device.clone(), self.state.queue.clone(), 96, 72);
            gpu.render(&ops, options.view(&self.document))?;
            let gpu = gpu.readback()?;
            let error = cpu
                .data_as_u8_slice()
                .iter()
                .zip(gpu.data_as_u8_slice())
                .map(|(a, b)| a.abs_diff(*b) as f64)
                .sum::<f64>()
                / (96. * 72. * 4.);
            ensure!(error < 2., "Brush CPU/GPU mean byte error is {error}");
            pass("gpu-preview-renders-the-same-committed-ink-display-list");
            reset(self, &source);
            self.art.pressure = false;
            stroke(self, &ctx, &mut t, false);
            let Content::Path { geometry, .. } =
                self.document.root.children()?.last().unwrap().content
            else {
                unreachable!()
            };
            ensure!(
                self.document.geometries[&geometry]
                    .path()?
                    .winding(Point::new(100., 85.))
                    != 0,
                "Uniform mouse width was lost"
            );
            pass("uniform-input-has-declared-full-width-fallback");
            reset(self, &source);
            self.art.pressure = false;
            self.art.brush.taper_start = 0.3;
            self.art.brush.taper_end = 0.3;
            stroke(self, &ctx, &mut t, false);
            let Content::Path { geometry, .. } =
                self.document.root.children()?.last().unwrap().content
            else {
                unreachable!()
            };
            let p = self.document.geometries[&geometry].path()?;
            ensure!(
                p.winding(Point::new(100., 82.)) == 0 && p.winding(Point::new(240., 85.)) != 0,
                "Independent tapers were not applied"
            );
            pass("mouse-strokes-support-explicit-start-and-end-tapers");
            reset(self, &source);
            let pos = Pos2::new(80., 80.);
            input(
                self,
                &ctx,
                &mut t,
                pos,
                Some(0.5),
                egui::TouchPhase::Start,
                Some(true),
            );
            input(
                self,
                &ctx,
                &mut t,
                pos,
                Some(0.5),
                egui::TouchPhase::End,
                Some(false),
            );
            ensure!(
                self.history.undo_len() == 1,
                "A single-click brush dot did not commit"
            );
            pass("single-click-pressure-dot-is-one-undoable-shape");
            reset(self, &source);
            input(
                self,
                &ctx,
                &mut t,
                Pos2::new(100., 80.),
                Some(0.4),
                egui::TouchPhase::Start,
                Some(true),
            );
            let original_brush = self.art.brush;
            self.art.brush.diameter = 100.;
            self.art.stroke_rgba = [1., 0., 0., 1.];
            input(
                self,
                &ctx,
                &mut t,
                Pos2::new(200., 80.),
                Some(0.8),
                egui::TouchPhase::Move,
                None,
            );
            input(
                self,
                &ctx,
                &mut t,
                Pos2::new(300., 80.),
                Some(0.8),
                egui::TouchPhase::End,
                Some(false),
            );
            let Content::Path {
                geometry,
                fill: Some(Paint::Solid(c)),
                ..
            } = self.document.root.children()?.last().unwrap().content
            else {
                unreachable!()
            };
            ensure!(
                self.document.geometries[&geometry]
                    .path()?
                    .bounding_box()
                    .height()
                    <= original_brush.diameter + 0.1
                    && c != [1., 0., 0., 1.],
                "Mid-stroke settings replaced captured settings"
            );
            pass("draft-captures-brush-size-color-and-pressure-policy");
            reset(self, &source);
            input(
                self,
                &ctx,
                &mut t,
                Pos2::new(100., 80.),
                Some(0.5),
                egui::TouchPhase::Start,
                Some(true),
            );
            tick(
                self,
                &ctx,
                &mut t,
                vec![egui::Event::Key {
                    key: egui::Key::Escape,
                    physical_key: None,
                    pressed: true,
                    repeat: false,
                    modifiers: egui::Modifiers::NONE,
                }],
            );
            input(
                self,
                &ctx,
                &mut t,
                Pos2::new(200., 80.),
                Some(0.8),
                egui::TouchPhase::End,
                Some(false),
            );
            ensure!(
                self.document == source
                    && self.history.undo_len() == 0
                    && self.art.forces.is_empty(),
                "Escape committed or retained pressure data"
            );
            pass("escape-cancels-stroke-without-authoring");
            reset(self, &source);
            input(
                self,
                &ctx,
                &mut t,
                Pos2::new(100., 80.),
                Some(0.5),
                egui::TouchPhase::Start,
                Some(true),
            );
            input(
                self,
                &ctx,
                &mut t,
                Pos2::new(160., 80.),
                Some(0.5),
                egui::TouchPhase::Cancel,
                Some(false),
            );
            ensure!(
                self.document == source && self.art.draft.is_empty(),
                "Touch cancellation committed a stroke"
            );
            pass("touch-cancel-clears-draft-without-editing");
            reset(self, &source);
            self.document.root.locked = true;
            let locked = self.document.clone();
            stroke(self, &ctx, &mut t, true);
            ensure!(
                self.document == locked && self.history.undo_len() == 0,
                "Locked destination accepted ink"
            );
            pass("locked-destination-rejects-brush-without-partial-edit");
            reset(self, &source);
            input(
                self,
                &ctx,
                &mut t,
                Pos2::new(100., 80.),
                Some(0.4),
                egui::TouchPhase::Start,
                Some(true),
            );
            input(
                self,
                &ctx,
                &mut t,
                Pos2::new(150., 80.),
                Some(0.6),
                egui::TouchPhase::Move,
                None,
            );
            self.document.root.locked = true;
            input(
                self,
                &ctx,
                &mut t,
                Pos2::new(200., 80.),
                Some(0.8),
                egui::TouchPhase::End,
                Some(false),
            );
            ensure!(
                !self.art.draft.is_empty() && self.history.undo_len() == 0,
                "Failed finish lost draft or partially committed"
            );
            pass("failed-finish-retains-samples-and-settings-for-retry");
            reset(self, &source);
            input(
                self,
                &ctx,
                &mut t,
                Pos2::new(100., 80.),
                Some(0.5),
                egui::TouchPhase::Start,
                Some(true),
            );
            self.art.draft = (0..1024).map(|i| [100. + i as f64 * 0.2, 80.]).collect();
            self.art.forces = vec![0.5; 1024];
            input(
                self,
                &ctx,
                &mut t,
                Pos2::new(500., 80.),
                Some(0.7),
                egui::TouchPhase::Move,
                None,
            );
            ensure!(
                self.art.draft.len() == 1024 && self.art.limit_hit,
                "Brush sample bound was not enforced"
            );
            input(
                self,
                &ctx,
                &mut t,
                Pos2::new(500., 80.),
                Some(0.7),
                egui::TouchPhase::End,
                Some(false),
            );
            ensure!(
                self.history.undo_len() == 1 && self.message.contains("limit reached"),
                "Sample truncation was not reported after commit"
            );
            pass("sample-budget-is-bounded-and-reported-after-commit");

            reset(self, &source);
            let before = self.document.clone();
            let controls = egui::Context::default();
            let mut controls_output = controls.run_ui(
                egui::RawInput {
                    screen_rect: Some(Rect::from_min_size(Pos2::ZERO, Vec2::new(290., 1800.))),
                    ..Default::default()
                },
                |ui| self.drawing_panel(ui),
            );
            controls_output.textures_delta.clear();
            ensure!(
                self.document == before && self.history.undo_len() == 0,
                "Brush controls authored an edit during inspection"
            );
            pass("compact-brush-controls-are-read-only-during-inspection");
            reset(self, &source);
            self.file = Some(package.clone());
            self.saved_fingerprint = Some(project_io::fingerprint(&package)?);
            self.active_tab = 0;
            input(
                self,
                &ctx,
                &mut t,
                Pos2::new(100., 80.),
                Some(0.3),
                egui::TouchPhase::Start,
                Some(true),
            );
            input(
                self,
                &ctx,
                &mut t,
                Pos2::new(150., 80.),
                Some(0.7),
                egui::TouchPhase::Move,
                None,
            );
            let forces = self.art.forces.clone();
            self.open_intent_tab(Intent::New)?;
            ensure!(
                self.art.forces.is_empty() && self.art.draft.is_empty(),
                "New tab inherited ink draft"
            );
            self.activate_tab(0)?;
            ensure!(
                self.art.forces == forces && self.art.context.is_some(),
                "Returning tab lost pressure draft"
            );
            self.tool = Tool::Drawing;
            input(
                self,
                &ctx,
                &mut t,
                Pos2::new(220., 80.),
                Some(0.5),
                egui::TouchPhase::End,
                Some(false),
            );
            ensure!(
                self.history.undo_len() == 1,
                "Restored pressure draft could not finish"
            );
            pass("pressure-draft-follows-project-tab-and-finishes-after-return");
            ensure!(
                std::fs::read(&package)? == before_file,
                "Audit changed practice source"
            );
            pass("practice-source-is-preserved");
            Ok(
                serde_json::json!({"version":env!("CARGO_PKG_VERSION"),"schema":17,"cases":cases,"practice_project":package,"cpu_export_frames":3,"gpu_mean_byte_error":error,"native_tablet_monitor_installed":self.tablet.installed(),"physical_tablet_tested":false,"synthetic_pointer_and_pressure":true,"source_file_unchanged":true}),
            )
        })();
        (
            self.document,
            self.history,
            self.art,
            self.selected,
            self.setup,
            self.frame,
            self.playing,
            self.tool,
            self.workspace.prefs,
            self.message,
            self.file,
            self.saved_fingerprint,
            self.tabs,
            self.active_tab,
        ) = original;
        self.refresh_pose();
        result
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn translucent_ink_joins_do_not_accumulate_alpha_inside_one_stroke() {
        let mut d = Document::new("Alpha ink", 128, 64).unwrap();
        add(
            &mut d,
            "Ink",
            [20., 64., 108.]
                .into_iter()
                .map(|x| InkSample {
                    position: [x, 32.],
                    pressure: 1.,
                })
                .collect(),
            InkStyle {
                diameter: 20.,
                smoothing: 0.,
                ..Default::default()
            },
            [0.2, 0.6, 0.4, 0.5],
        )
        .unwrap();
        let pix = render::cpu(
            &render::at_frame(&d, FrameTime::frame(0)).unwrap(),
            128,
            64,
            Affine::IDENTITY,
        )
        .unwrap();
        let bytes = pix.data_as_u8_slice();
        let alpha = |x: usize| bytes[(32 * 128 + x) * 4 + 3];
        assert!((126..=129).contains(&alpha(64)));
        assert!(alpha(64).abs_diff(alpha(40)) <= 1);
    }
}
