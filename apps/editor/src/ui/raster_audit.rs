use super::*;
use art_ui::DrawMode;

fn surface(doc: &Document, node: Id) -> &RasterSurface {
    let Content::Raster { surface } = &doc.root.find(node).unwrap().content else {
        panic!("Not raster")
    };
    surface
}
fn paint(doc: &mut Document, node: Id, brush: RasterBrush, y: f64, pressure: bool) -> Result<()> {
    let sample = |i: usize| {
        let t = i as f64 / 40.;
        InkSample {
            position: [80. + 640. * t, y + (t * std::f64::consts::TAU).sin() * 25.],
            pressure: if pressure {
                0.1 + 0.9 * (t * std::f64::consts::PI).sin().powi(2)
            } else {
                1.
            },
        }
    };
    let mut stroke = RasterStroke::begin(surface(doc, node), brush, sample(0))?;
    for i in 1..=40 {
        stroke.push(sample(i))?;
    }
    stroke.finish_tip()?;
    History::default().execute(
        doc,
        "Paint study",
        RasterEdit::Paint {
            node,
            change: stroke.change(),
        }
        .into(),
    )?;
    Ok(())
}
fn fixture() -> Result<(Document, Id)> {
    let mut d = Document::new("Paint Studio", 800, 600)?;
    d.animation.shot.end = 48;
    let parent = d.root.id;
    History::default().execute(
        &mut d,
        "Paint layer",
        RasterEdit::New {
            parent,
            name: "Paint study".into(),
            width: 800,
            height: 600,
        }
        .into(),
    )?;
    let node = d.root.children()?[0].id;
    paint(
        &mut d,
        node,
        RasterBrush {
            diameter: 64.,
            hardness: 0.6,
            ..Default::default()
        },
        140.,
        true,
    )?;
    paint(
        &mut d,
        node,
        RasterBrush {
            diameter: 72.,
            flow: 0.2,
            texture: RasterTexture::Grain,
            color: [0.94, 0.52, 0.31, 1.],
            ..Default::default()
        },
        280.,
        false,
    )?;
    paint(
        &mut d,
        node,
        RasterBrush {
            diameter: 70.,
            flow: 0.16,
            texture: RasterTexture::Canvas,
            color: [0.31, 0.65, 0.75, 1.],
            ..Default::default()
        },
        420.,
        false,
    )?;
    let mut eraser = RasterStroke::begin(
        surface(&d, node),
        RasterBrush {
            diameter: 34.,
            hardness: 1.,
            erase: true,
            ..Default::default()
        },
        InkSample {
            position: [400., 250.],
            pressure: 1.,
        },
    )?;
    eraser.push(InkSample {
        position: [400., 470.],
        pressure: 1.,
    })?;
    eraser.finish_tip()?;
    History::default().execute(
        &mut d,
        "Erase study",
        RasterEdit::Paint {
            node,
            change: eraser.change(),
        }
        .into(),
    )?;
    d.validate()?;
    Ok((d, node))
}
fn reset(lab: &mut Lab, doc: &Document, node: Id) {
    lab.document = doc.clone();
    lab.history = History::default();
    lab.art = Default::default();
    lab.art.mode = DrawMode::RasterPaint;
    lab.art.raster.target = Some(node);
    lab.art.target = Some(doc.root.id);
    lab.art.raster.width = doc.width;
    lab.art.raster.height = doc.height;
    lab.art.raster.brush.diameter = 40.;
    lab.art.raster.brush.hardness = 1.;
    lab.setup = true;
    lab.frame = 0.;
    lab.playing = false;
    lab.tool = Tool::Drawing;
    lab.selected = Some(node);
    lab.workspace.prefs.workspace = Workspace::Draw;
    lab.workspace.prefs.page = workspace::Page::Drawing;
    lab.workspace_flags();
}
fn tick(lab: &mut Lab, ctx: &egui::Context, time: &mut f64, events: Vec<egui::Event>) {
    *time += 0.05;
    let mut out = ctx.run_ui(
        egui::RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, Vec2::new(800., 600.))),
            time: Some(*time),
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
    time: &mut f64,
    p: Pos2,
    pressure: Option<f32>,
    button: Option<bool>,
) {
    let mut events = vec![egui::Event::PointerMoved(p)];
    if let Some(force) = pressure {
        events.push(egui::Event::Touch {
            device_id: egui::TouchDeviceId(1),
            id: egui::TouchId(1),
            phase: if button == Some(true) {
                egui::TouchPhase::Start
            } else if button == Some(false) {
                egui::TouchPhase::End
            } else {
                egui::TouchPhase::Move
            },
            pos: p,
            force: Some(force),
        });
    }
    if let Some(pressed) = button {
        events.push(egui::Event::PointerButton {
            pos: p,
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: egui::Modifiers::NONE,
        });
    }
    tick(lab, ctx, time, events);
}
fn stroke(lab: &mut Lab, ctx: &egui::Context, time: &mut f64, pressure: bool) {
    tick(lab, ctx, time, vec![]);
    input(
        lab,
        ctx,
        time,
        Pos2::new(100., 60.),
        pressure.then_some(0.1),
        Some(true),
    );
    for (x, p) in [(180., 0.5), (260., 1.), (340., 0.5), (420., 0.1)] {
        input(
            lab,
            ctx,
            time,
            Pos2::new(x, 60.),
            pressure.then_some(p),
            None,
        );
    }
    input(
        lab,
        ctx,
        time,
        Pos2::new(420., 60.),
        pressure.then_some(0.1),
        Some(false),
    );
}
impl Lab {
    pub(crate) fn configure_raster_preview(&mut self) -> Result<()> {
        ensure!(
            self.smoke_path.is_some(),
            "Raster preview requires smoke-test"
        );
        let mut target = None;
        self.document.root.visit(0, &mut |n, _| {
            if target.is_none() && matches!(n.content, Content::Raster { .. }) {
                target = Some(n.id);
            }
        });
        self.art.raster.target = target;
        self.selected = target;
        self.choose_tool(Tool::Drawing);
        if !self.art.mode.raster() {
            self.art.mode = DrawMode::RasterPaint;
        }
        self.setup = true;
        self.art.raster.brush.diameter = 96.;
        self.art.raster.brush.hardness = 0.8;
        self.art.force = Some(1.);
        ensure!(self.start_raster([220., 280.]), "{}", self.message);
        for p in [[300., 300.], [400., 280.], [500., 260.], [600., 280.]] {
            let d = self.art.raster.draft.as_mut().unwrap();
            let local = d.world.inverse() * point(p);
            d.stroke.push(InkSample {
                position: [local.x, local.y],
                pressure: 1.,
            })?;
            self.art.draft.push(p);
        }
        Ok(())
    }
    pub(crate) fn audit_raster(&mut self) -> Result<serde_json::Value> {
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
            let (source, node) = fixture()?;
            let package = self
                .smoke_path
                .as_ref()
                .context("Raster audit requires smoke-test")?
                .with_extension("raster.riglab");
            ensure!(!package.exists(), "Use a new owned raster audit path");
            project_io::save(&package, &source)?;
            let before_file = std::fs::read(&package)?;
            let ctx = egui::Context::default();
            let mut time = 0.;
            let mut cases = Vec::new();
            let mut pass = |name: &str| cases.push(serde_json::json!({"case":name,"passed":true}));
            reset(self, &source, node);
            stroke(self, &ctx, &mut time, true);
            ensure!(
                self.history.undo_len() == 1 && self.art.draft.is_empty(),
                "Raster stroke did not commit exactly once: {}",
                self.message
            );
            let painted = self.document.clone();
            ensure!(
                surface(&painted, node).pixel(260, 73)[3] > 200
                    && surface(&painted, node).pixel(100, 73)[3] == 0,
                "Pressure did not change painted width"
            );
            pass("pointer-pressure-paints-variable-width-pixels-as-one-edit");
            self.history.undo(&mut self.document)?;
            ensure!(self.document == source, "Raster undo lost source pixels");
            self.history.redo(&mut self.document)?;
            ensure!(self.document == painted, "Raster redo differs");
            pass("stroke-undo-redo-restores-exact-tiles-and-layer-identity");

            reset(self, &source, node);
            self.art.pressure = false;
            stroke(self, &ctx, &mut time, false);
            ensure!(
                surface(&self.document, node).pixel(100, 73)[3] > 0,
                "Mouse did not use full width"
            );
            pass("mouse-fallback-paints-full-width-without-fabricated-pressure");
            reset(self, &source, node);
            tick(self, &ctx, &mut time, vec![]);
            input(self, &ctx, &mut time, Pos2::new(80., 60.), None, Some(true));
            input(
                self,
                &ctx,
                &mut time,
                Pos2::new(80., 60.),
                None,
                Some(false),
            );
            ensure!(
                self.history.undo_len() == 1 && surface(&self.document, node).pixel(80, 60)[3] > 0,
                "Paint dot failed"
            );
            pass("click-dot-is-one-undoable-pixel-edit");

            reset(self, &source, node);
            self.art.mode = DrawMode::RasterErase;
            self.art.pressure = false;
            tick(self, &ctx, &mut time, vec![]);
            input(
                self,
                &ctx,
                &mut time,
                Pos2::new(200., 300.),
                None,
                Some(true),
            );
            input(self, &ctx, &mut time, Pos2::new(200., 240.), None, None);
            ensure!(
                self.document == source && self.history.undo_len() == 0,
                "Pending eraser modified authored pixels"
            );
            let mut frame = EvaluatedFrame::base(
                &self.document,
                self.document.root.clone(),
                Default::default(),
            );
            self.apply_raster_preview(&mut frame);
            let Content::Raster { surface: preview } = &frame.root.find(node).unwrap().content
            else {
                unreachable!()
            };
            ensure!(
                preview.pixel(200, 280)[3] < surface(&source, node).pixel(200, 280)[3],
                "Eraser preview did not remove pixels"
            );
            pass("eraser-preview-replaces-layer-alpha-without-authoring");
            let saved = package.with_extension("pending.riglab");
            project_io::save(&saved, &self.document)?;
            ensure!(
                project_io::load(&saved)?.document == source,
                "Pending pixels leaked into a save"
            );
            pass("pending-paint-is-excluded-from-project-save");
            let original_ops = render::at_frame(&source, FrameTime::frame(0))?;
            let pending_ops = render::at_frame(&self.document, FrameTime::frame(0))?;
            ensure!(
                render::cpu(&original_ops, 80, 60, Affine::scale(0.1))?.data_as_u8_slice()
                    == render::cpu(&pending_ops, 80, 60, Affine::scale(0.1))?.data_as_u8_slice(),
                "Draft leaked to export evaluation"
            );
            pass("pending-paint-is-excluded-from-export-evaluation");
            input(
                self,
                &ctx,
                &mut time,
                Pos2::new(200., 240.),
                None,
                Some(false),
            );
            ensure!(
                self.history.undo_len() == 1
                    && surface(&self.document, node).pixel(200, 280)[3] == 0,
                "Eraser did not commit transparent pixels"
            );
            pass("eraser-commits-destination-out-alpha-on-target-layer");
            self.history.undo(&mut self.document)?;
            ensure!(
                self.document == source,
                "Eraser undo did not restore exact pixels"
            );
            pass("eraser-undo-restores-exact-color-and-alpha");

            reset(self, &source, node);
            tick(self, &ctx, &mut time, vec![]);
            input(
                self,
                &ctx,
                &mut time,
                Pos2::new(100., 60.),
                Some(1.),
                Some(true),
            );
            let captured = self.art.raster.draft.as_ref().unwrap().stroke.brush;
            self.art.raster.brush.diameter = 200.;
            self.art.raster.brush.color = [1., 0., 0., 1.];
            self.art.pressure = false;
            ensure!(
                self.art.raster.draft.as_ref().unwrap().stroke.brush == captured
                    && self.art.raster.draft.as_ref().unwrap().pressure,
                "Draft did not freeze settings"
            );
            pass("pending-stroke-captures-brush-color-pressure-and-destination");
            tick(
                self,
                &ctx,
                &mut time,
                vec![egui::Event::Key {
                    key: egui::Key::Escape,
                    physical_key: None,
                    pressed: true,
                    repeat: false,
                    modifiers: egui::Modifiers::NONE,
                }],
            );
            ensure!(
                self.art.draft.is_empty()
                    && self.document == source
                    && self.history.undo_len() == 0,
                "Escape authored paint"
            );
            pass("escape-cancels-all-pending-tiles-without-history");
            input(
                self,
                &ctx,
                &mut time,
                Pos2::new(100., 60.),
                None,
                Some(false),
            );
            input(
                self,
                &ctx,
                &mut time,
                Pos2::new(100., 60.),
                Some(0.7),
                Some(true),
            );
            tick(
                self,
                &ctx,
                &mut time,
                vec![egui::Event::Touch {
                    device_id: egui::TouchDeviceId(1),
                    id: egui::TouchId(1),
                    phase: egui::TouchPhase::Cancel,
                    pos: Pos2::new(100., 60.),
                    force: Some(0.),
                }],
            );
            ensure!(
                self.art.draft.is_empty() && self.document == source,
                "Touch cancel retained/authored paint"
            );
            pass("touch-cancel-discards-pixel-preview");
            input(
                self,
                &ctx,
                &mut time,
                Pos2::new(100., 60.),
                None,
                Some(false),
            );

            reset(self, &source, node);
            self.document.root.find_mut(node).unwrap().locked = true;
            let locked = self.document.clone();
            ensure!(
                !self.start_raster([100., 60.]) && self.document == locked,
                "Locked layer accepted a stroke"
            );
            pass("locked-layer-rejects-paint-before-any-pixel-mutation");
            reset(self, &source, node);
            self.setup = false;
            ensure!(
                !self.start_raster([100., 60.]),
                "Animated/deformed space accepted source painting"
            );
            pass("animate-mode-requires-explicit-setup-for-source-painting");
            reset(self, &source, node);
            self.start_raster([100., 60.]);
            self.document.root.find_mut(node).unwrap().transform[4] = 5.;
            ensure!(
                !self.finish_raster()
                    && self.art.raster.draft.is_some()
                    && self.history.undo_len() == 0,
                "Changed transform discarded/committed pending paint"
            );
            self.document.root.find_mut(node).unwrap().transform[4] = 0.;
            ensure!(self.finish_raster(), "Restored target could not finish");
            pass("failed-finish-retains-draft-for-restored-transform");

            reset(self, &source, node);
            self.art.raster.brush.flow = 0.;
            self.start_raster([100., 60.]);
            ensure!(
                self.finish_raster() && self.history.undo_len() == 0,
                "No-op stroke dirtied history"
            );
            pass("zero-flow-and-empty-edits-do-not-dirty-history");
            reset(self, &source, node);
            self.start_raster([100., 60.]);
            {
                let d = self.art.raster.draft.as_mut().unwrap();
                for _ in 1..1024 {
                    d.stroke.push(InkSample {
                        position: [100., 60.],
                        pressure: 1.,
                    })?;
                }
                let err = d
                    .stroke
                    .push(InkSample {
                        position: [101., 60.],
                        pressure: 1.,
                    })
                    .unwrap_err();
                d.limit = Some(err.to_string());
            }
            ensure!(
                self.finish_raster() && self.message.contains("limit"),
                "Stroke limit feedback lost after finish"
            );
            pass("stroke-budget-is-bounded-and-reported-after-commit");

            reset(self, &source, node);
            self.file = Some(package.clone());
            self.saved_fingerprint = Some(project_io::fingerprint(&package)?);
            self.tabs = vec![None];
            self.active_tab = 0;
            self.start_raster([100., 60.]);
            let draft = self
                .art
                .raster
                .draft
                .as_ref()
                .unwrap()
                .stroke
                .surface
                .clone();
            self.open_intent_tab(Intent::New)?;
            ensure!(
                self.art.raster.draft.is_none(),
                "New tab inherited paint draft"
            );
            self.activate_tab(0)?;
            ensure!(
                self.art
                    .raster
                    .draft
                    .as_ref()
                    .is_some_and(|d| d.stroke.surface == draft),
                "Paint draft lost across tabs"
            );
            self.tool = Tool::Drawing;
            ensure!(
                self.finish_raster(),
                "Restored paint draft could not finish"
            );
            pass("pending-pixels-follow-project-tabs-and-finish-after-return");

            reset(self, &source, node);
            let before = self.document.clone();
            let controls = egui::Context::default();
            let mut out = controls.run_ui(
                egui::RawInput {
                    screen_rect: Some(Rect::from_min_size(Pos2::ZERO, Vec2::new(320., 600.))),
                    ..Default::default()
                },
                |root| {
                    egui::CentralPanel::default().show(root, |ui| self.raster_controls(ui, false));
                },
            );
            out.textures_delta.clear();
            ensure!(
                self.document == before && self.history.undo_len() == 0,
                "Inspector inspection modified paint"
            );
            pass("compact-raster-forms-are-read-only-during-inspection");

            reset(self, &source, node);
            self.document.root.find_mut(node).unwrap().transform = [2., 0., 0., 2., 40., 20.];
            ensure!(
                self.start_raster([100., 60.]) && self.finish_raster(),
                "Transformed paint target failed: {}",
                self.message
            );
            ensure!(
                surface(&self.document, node).pixel(30, 20)[3] > 0
                    && surface(&self.document, node).pixel(100, 60)[3] == 0,
                "Pointer did not map to setup-local pixels"
            );
            pass("transformed-layer-painting-uses-inverse-setup-placement");
            reset(self, &source, node);
            let frame = self.document.evaluate_frame(FrameTime::frame(0))?;
            ensure!(
                picking::hit_frame(&self.document, &frame, Point::new(200., 300.), 0.)?
                    == Some(node)
                    && picking::hit_frame(&self.document, &frame, Point::new(400., 280.), 0.)?
                        .is_none(),
                "Raster alpha picking hit erased/empty pixels"
            );
            pass("canvas-picking-respects-committed-painted-and-erased-alpha");
            self.history.execute(
                &mut self.document,
                "Group",
                Edit::NewGroup {
                    parent: source.root.id,
                    name: "Paint group".into(),
                },
            )?;
            let group = self.document.root.children()?.last().unwrap().id;
            self.selected = Some(group);
            let before = self.document.clone();
            let undo = self.history.undo_len();
            ensure!(
                self.create_raster_layer(),
                "New paint layer UI command failed"
            );
            let created = self.selected.unwrap();
            ensure!(
                self.document.parent_of(created).unwrap().0 == group
                    && self.art.raster.target == Some(created)
                    && self.history.undo_len() == undo + 1,
                "New layer ignored selected group or selection"
            );
            self.history.undo(&mut self.document)?;
            let mut actual = self.document.clone();
            actual.ids = before.ids.clone();
            ensure!(
                actual == before,
                "Undo new paint layer changed existing artwork"
            );
            pass("new-paint-layer-follows-selected-group-and-one-step-undo");

            reset(self, &source, node);
            self.history.execute(
                &mut self.document,
                "Copy paint",
                Edit::DuplicateLayer {
                    node,
                    linked_geometry: false,
                },
            )?;
            let copy = self.document.root.children()?.last().unwrap().id;
            self.history.execute(
                &mut self.document,
                "Clear copy",
                RasterEdit::Clear { node: copy }.into(),
            )?;
            ensure!(
                surface(&self.document, copy).tiles.is_empty()
                    && surface(&self.document, node) == surface(&source, node),
                "Clearing a copy affected its source"
            );
            self.history.undo(&mut self.document)?;
            ensure!(
                surface(&self.document, copy) == surface(&source, node),
                "Clear undo lost copied pixels"
            );
            pass("duplicate-paint-layers-edit-independently-and-clear-is-reversible");

            reset(self, &source, node);
            let before = render::cpu(
                &render::at_frame(&self.document, FrameTime::frame(0))?,
                160,
                120,
                Affine::scale(0.2),
            )?;
            self.history.execute(
                &mut self.document,
                "Raster quad",
                MotionEdit::New(NewMotion::Quad { node }).into(),
            )?;
            let identity = render::cpu(
                &render::at_frame(&self.document, FrameTime::frame(0))?,
                160,
                120,
                Affine::scale(0.2),
            )?;
            ensure!(
                before.data_as_u8_slice() == identity.data_as_u8_slice(),
                "Identity raster quad changed pixels"
            );
            let mut motion = self.document.motion.clone();
            motion.quads.values_mut().next().unwrap().corners[1][0] -= 100.;
            self.history.execute(
                &mut self.document,
                "Warp raster",
                MotionEdit::Set(Box::new(motion)).into(),
            )?;
            let warped = render::cpu(
                &render::at_frame(&self.document, FrameTime::frame(0))?,
                160,
                120,
                Affine::scale(0.2),
            )?;
            ensure!(
                before.data_as_u8_slice() != warped.data_as_u8_slice(),
                "Raster quad did not affect render"
            );
            pass("existing-perspective-quad-preserves-identity-and-warps-painted-pixels");

            reset(self, &source, node);
            self.history.execute(
                &mut self.document,
                "Mask group",
                Edit::NewGroup {
                    parent: source.root.id,
                    name: "Masked paint".into(),
                },
            )?;
            let group = self.document.root.children()?.last().unwrap().id;
            self.history.execute(
                &mut self.document,
                "Move paint",
                Edit::ReparentLayer {
                    node,
                    parent: group,
                    index: 0,
                },
            )?;
            self.history.execute(
                &mut self.document,
                "Mask",
                ArtEdit::Draw {
                    parent: group,
                    name: "Mask".into(),
                    shape: DrawingShape::Rectangle {
                        from: [0., 0.],
                        to: [400., 600.],
                    },
                    fill: Some(Paint::Solid([1.; 4])),
                    outline: None,
                    style: None,
                }
                .into(),
            )?;
            let mask = self
                .document
                .root
                .find(group)
                .unwrap()
                .children()?
                .last()
                .unwrap()
                .id;
            self.history.execute(
                &mut self.document,
                "Apply mask",
                ArtEdit::Effect {
                    group,
                    effect: Some(GroupEffect {
                        blend: LayerBlend::Normal,
                        mask: Some(AlphaMask {
                            mode: scene_core::MaskMode::Alpha,
                            source: mask,
                            inverted: false,
                        }),
                    }),
                }
                .into(),
            )?;
            let masked = render::cpu(
                &render::at_frame(&self.document, FrameTime::frame(0))?,
                160,
                120,
                Affine::scale(0.2),
            )?;
            ensure!(
                masked.data_as_u8_slice()[(32 * 160 + 40) * 4 + 3] > 0
                    && masked.data_as_u8_slice()[(24 * 160 + 120) * 4 + 3] == 0,
                "Group mask failed on raster alpha"
            );
            pass("existing-group-alpha-mask-composites-painted-content");

            reset(self, &source, node);
            self.history.execute(
                &mut self.document,
                "Drawing",
                ArtEdit::NewDrawing {
                    parent: source.root.id,
                    name: "Paint exposures".into(),
                }
                .into(),
            )?;
            let drawing = self.document.root.children()?.last().unwrap().id;
            self.history.execute(
                &mut self.document,
                "Cell",
                ArtEdit::NewCell {
                    drawing,
                    frame: 0,
                    copy: None,
                }
                .into(),
            )?;
            let cell = self.document.artwork.drawings[&drawing]
                .sample(FrameTime::frame(0))
                .unwrap();
            self.selected = Some(drawing);
            ensure!(
                self.create_raster_layer(),
                "Paint layer could not use held cell"
            );
            let created = self.selected.unwrap();
            ensure!(
                self.document.parent_of(created).unwrap().0 == cell,
                "New paint layer skipped held cell"
            );
            self.history.execute(
                &mut self.document,
                "Blank",
                ArtEdit::SetExposure {
                    drawing,
                    frame: 12,
                    cell: None,
                }
                .into(),
            )?;
            self.frame = 12.;
            ensure!(
                !self.start_raster([100., 60.]),
                "Unexposed cell accepted source painting"
            );
            pass("paint-layers-use-held-cells-and-reject-unexposed-targets");

            reset(self, &painted, node);
            let roundtrip = package.with_extension("roundtrip.riglab");
            project_io::save(&roundtrip, &self.document)?;
            ensure!(
                project_io::load(&roundtrip)?.document == self.document,
                "Raster package changed tiles"
            );
            pass("schema14-package-roundtrip-preserves-tiles-and-layer-ids");
            for (frame, position) in [(0, [0., 0.]), (2, [20., 0.])] {
                self.history.execute(
                    &mut self.document,
                    "Move paint",
                    Edit::SetAnimationKey {
                        target: Channel::LayerPosition(node),
                        frame,
                        value: AnimValue::Vector(position),
                        interpolation: Interpolation::Linear,
                    },
                )?;
            }
            let mut options = crate::sequence::ExportOptions::for_document(&self.document);
            options.start = 0;
            options.end = 3;
            options.width = 160;
            options.height = 120;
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
                let cpu = render::cpu(&ops, 160, 120, options.view(&self.document))?;
                ensure!(
                    std::fs::read(frames.join(format!("frame_{frame:06}.png")))?
                        == crate::color_io::encode(cpu, options.color)?,
                    "Raster preview/export differ at frame {frame}"
                );
            }
            pass("animated-raster-exports-three-frames-matching-cpu-preview");
            let ops = crate::sequence::operations(&self.document, 1, &options)?;
            let cpu = render::cpu(&ops, 160, 120, options.view(&self.document))?;
            let mut gpu = render::Gpu::new(
                self.state.device.clone(),
                self.state.queue.clone(),
                160,
                120,
            );
            gpu.render(&ops, options.view(&self.document))?;
            let gpu = gpu.readback()?;
            let error = cpu
                .data_as_u8_slice()
                .iter()
                .zip(gpu.data_as_u8_slice())
                .map(|(a, b)| a.abs_diff(*b) as f64)
                .sum::<f64>()
                / (160. * 120. * 4.);
            ensure!(error < 2., "Raster GPU mean byte error: {error}");
            pass("gpu-preview-renders-the-same-painted-layer-and-alpha");
            ensure!(
                std::fs::read(&package)? == before_file,
                "Raster audit changed practice source"
            );
            pass("practice-source-is-preserved");
            Ok(
                serde_json::json!({"version":env!("CARGO_PKG_VERSION"),"schema":17,"cases":cases,"practice_project":package,"cpu_export_frames":3,"gpu_mean_byte_error":error,"physical_tablet_tested":false,"synthetic_pointer_and_pressure":true,"source_file_unchanged":true}),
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
