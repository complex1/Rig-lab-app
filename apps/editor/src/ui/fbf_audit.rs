use super::onion_ui::TraceMode;
use super::sheet_ui::SheetRange;
use super::*;

fn draw(
    d: &mut Document,
    parent: Id,
    name: &str,
    shape: DrawingShape,
    color: [f32; 4],
) -> Result<()> {
    History::default().execute(
        d,
        name,
        ArtEdit::Draw {
            parent,
            name: name.into(),
            shape,
            fill: Some(Paint::Solid(color)),
            outline: None,
            style: None,
        }
        .into(),
    )?;
    Ok(())
}
fn fixture(engine: &mut crate::text_engine::TextEngine) -> Result<(Document, Id, Id, Id)> {
    let mut d = Document::new("Timing Studio", 800, 500)?;
    d.animation.shot.end = 48;
    let root = d.root.id;
    let text = engine.shape(&TextSource {
        text: "A little bounce".into(),
        size: 42.,
        ..Default::default()
    })?;
    History::default().execute(
        &mut d,
        "Title",
        TextEdit::Create {
            parent: root,
            position: [55., 38.],
            text,
            color: [0.12, 0.32, 0.30, 1.],
        }
        .into(),
    )?;
    draw(
        &mut d,
        root,
        "Ground",
        DrawingShape::Rectangle {
            from: [50., 409.],
            to: [750., 412.],
        },
        [0.65, 0.71, 0.70, 1.],
    )?;
    let mut h = History::default();
    h.execute(
        &mut d,
        "Ball",
        ArtEdit::NewDrawing {
            parent: root,
            name: "Ball · bounce".into(),
        }
        .into(),
    )?;
    let ball = *d.artwork.drawings.keys().next().unwrap();
    for (frame, x, y, rx, ry) in [
        (0, 130., 330., 38., 38.),
        (4, 250., 220., 33., 43.),
        (8, 380., 170., 38., 38.),
        (12, 510., 240., 33., 43.),
        (16, 650., 389., 50., 20.),
    ] {
        h.execute(
            &mut d,
            "Cell",
            ArtEdit::NewCell {
                drawing: ball,
                frame,
                copy: None,
            }
            .into(),
        )?;
        let cell = sample(&d, ball, frame).unwrap();
        d.root.find_mut(cell).unwrap().name = format!("Bounce {:02}", frame / 4 + 1);
        draw(
            &mut d,
            cell,
            "Ball",
            DrawingShape::Ellipse {
                from: [x - rx, y - ry],
                to: [x + rx, y + ry],
            },
            [0.93, 0.40, 0.23, 1.],
        )?;
        draw(
            &mut d,
            cell,
            "Highlight",
            DrawingShape::Ellipse {
                from: [x - rx * 0.5, y - ry * 0.6],
                to: [x - rx * 0.05, y - ry * 0.05],
            },
            [1., 0.77, 0.50, 1.],
        )?;
    }
    h.execute(
        &mut d,
        "Blank",
        ArtEdit::SetExposure {
            drawing: ball,
            frame: 20,
            cell: None,
        }
        .into(),
    )?;
    h.execute(
        &mut d,
        "Accents",
        ArtEdit::NewDrawing {
            parent: root,
            name: "Contact · paint".into(),
        }
        .into(),
    )?;
    let accent = *d.artwork.drawings.keys().find(|id| **id != ball).unwrap();
    h.execute(
        &mut d,
        "Contact cell",
        ArtEdit::NewCell {
            drawing: accent,
            frame: 16,
            copy: None,
        }
        .into(),
    )?;
    let cell = sample(&d, accent, 16).unwrap();
    d.root.find_mut(cell).unwrap().name = "Contact marks".into();
    h.execute(
        &mut d,
        "Paint",
        RasterEdit::New {
            parent: cell,
            name: "Soft contact".into(),
            width: 800,
            height: 500,
        }
        .into(),
    )?;
    let raster = d.root.find(cell).unwrap().children()?.last().unwrap().id;
    let Content::Raster { surface } = &d.root.find(raster).unwrap().content else {
        unreachable!()
    };
    let mut stroke = RasterStroke::begin(
        surface,
        RasterBrush {
            diameter: 8.,
            minimum: 1.,
            color: [0.12, 0.45, 0.39, 1.],
            ..Default::default()
        },
        InkSample {
            position: [575., 395.],
            pressure: 1.,
        },
    )?;
    stroke.push(InkSample {
        position: [560., 377.],
        pressure: 1.,
    })?;
    stroke.finish_tip()?;
    h.execute(
        &mut d,
        "Paint",
        RasterEdit::Paint {
            node: raster,
            change: stroke.change(),
        }
        .into(),
    )?;
    let text = engine.shape(&TextSource {
        text: "tap!".into(),
        size: 20.,
        ..Default::default()
    })?;
    h.execute(
        &mut d,
        "Contact label",
        TextEdit::Create {
            parent: cell,
            position: [690., 358.],
            text,
            color: [0.12, 0.45, 0.39, 1.],
        }
        .into(),
    )?;
    h.execute(
        &mut d,
        "Blank",
        ArtEdit::SetExposure {
            drawing: accent,
            frame: 20,
            cell: None,
        }
        .into(),
    )?;
    d.validate()?;
    Ok((d, ball, accent, raster))
}
fn sample(d: &Document, id: Id, f: u32) -> Option<Id> {
    d.artwork.drawings[&id].sample(FrameTime::frame(f))
}
fn reset(lab: &mut Lab, d: &Document, id: Id) {
    lab.document = d.clone();
    lab.history = History::default();
    lab.art = Default::default();
    lab.setup = true;
    lab.frame = 0.;
    lab.playing = false;
    lab.selected = None;
    lab.selected_point = None;
    lab.workspace.prefs.workspace = Workspace::Draw;
    lab.workspace.prefs.page = workspace::Page::Drawing;
    lab.workspace_flags();
    lab.tool = Tool::Drawing;
    lab.art.tab = 1;
    lab.art.drawing = Some(id);
    lab.open_sheet();
    lab.art.sheet.scroll_frame = None;
    lab.sheet_select(id, 0, false);
}
fn range(lab: &mut Lab, ids: &[Id], start: u32, end: u32) {
    lab.art.sheet.selection = Some(SheetRange {
        layers: ids.to_vec(),
        start,
        end,
    });
}
fn tick(
    lab: &mut Lab,
    ctx: &egui::Context,
    t: &mut f64,
    mut events: Vec<egui::Event>,
    mods: egui::Modifiers,
    canvas: bool,
) {
    *t += 0.03;
    events.insert(0, egui::Event::ModifiersChanged(mods));
    let mut output = ctx.run_ui(
        egui::RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, Vec2::new(800., 720.))),
            time: Some(*t),
            events,
            ..Default::default()
        },
        |root| {
            lab.shortcuts(root.ctx());
            egui::CentralPanel::default().show(root, |ui| {
                if canvas {
                    let r = ui.allocate_rect(
                        Rect::from_min_size(Pos2::ZERO, Vec2::new(800., 500.)),
                        Sense::click_and_drag(),
                    );
                    lab.drawing_input(ui, &r, |p| Point::new(p.x as f64, p.y as f64));
                } else {
                    lab.exposure_sheet(ui);
                }
            });
        },
    );
    output.textures_delta.clear();
}
fn pointer(
    lab: &mut Lab,
    ctx: &egui::Context,
    t: &mut f64,
    at: Pos2,
    pressed: Option<bool>,
    mods: egui::Modifiers,
    canvas: bool,
) {
    let mut events = vec![egui::Event::PointerMoved(at)];
    if let Some(pressed) = pressed {
        events.push(egui::Event::PointerButton {
            pos: at,
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: mods,
        });
    }
    tick(lab, ctx, t, events, mods, canvas);
}
fn click(
    lab: &mut Lab,
    ctx: &egui::Context,
    t: &mut f64,
    at: Pos2,
    mods: egui::Modifiers,
    canvas: bool,
) {
    for pressed in [true, false] {
        pointer(lab, ctx, t, at, Some(pressed), mods, canvas);
    }
}
fn key(key: egui::Key, modifiers: egui::Modifiers) -> egui::Event {
    egui::Event::Key {
        key,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers,
    }
}
fn full_canvas_tick(
    lab: &mut Lab,
    ctx: &egui::Context,
    t: &mut f64,
    events: Vec<egui::Event>,
) -> Result<()> {
    *t += 0.03;
    let mut result = Ok(());
    let mut output = ctx.run_ui(
        egui::RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, Vec2::new(800., 720.))),
            time: Some(*t),
            events,
            ..Default::default()
        },
        |root| {
            egui::CentralPanel::default().show(root, |ui| {
                result = lab.canvas(ui);
            });
        },
    );
    output.textures_delta.clear();
    result
}
impl Lab {
    pub(crate) fn configure_fbf(&mut self, trace: bool) -> Result<()> {
        let id = self
            .art
            .drawing
            .filter(|id| self.document.artwork.drawings.contains_key(id))
            .or_else(|| self.sheet_columns().first().copied())
            .context("Open a project with drawing cells")?;
        self.choose_tool(Tool::Drawing);
        self.setup = true;
        self.art.tab = 1;
        self.art.drawing = Some(id);
        self.open_sheet();
        self.sync_exposure_destination();
        self.art.onion = true;
        for p in &mut self.art.trace.display.placements {
            p.pivot = [
                self.document.width as f64 / 2.,
                self.document.height as f64 / 2.,
            ];
        }
        if trace {
            ensure!(
                self.smoke_path.is_some(),
                "Trace preview requires smoke-test"
            );
            self.art.trace.display.placements[0].offset = [30., -20.];
            self.art.trace.display.placements[0].rotation = -10.;
            self.art.trace.mode = TraceMode::Move;
            self.art.trace.reveal = 3;
        }
        Ok(())
    }
    pub(crate) fn audit_fbf(&mut self) -> Result<serde_json::Value> {
        let original = (
            self.document.clone(),
            std::mem::take(&mut self.history),
            std::mem::take(&mut self.art),
            self.selected,
            self.selected_point,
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
            let (source, ball, accent, raster) = fixture(&mut self.text_engine)?;
            let path = self
                .smoke_path
                .as_ref()
                .context("Audit requires smoke-test")?
                .with_extension("fbf.riglab");
            ensure!(!path.exists(), "Use a fresh audit path");
            project_io::save(&path, &source)?;
            let bytes = std::fs::read(&path)?;
            let mut cases = Vec::new();
            let mut pass = |name: &str| cases.push(serde_json::json!({"case":name,"passed":true}));
            let ctx = egui::Context::default();
            let mut t = 0.;
            reset(self, &source, ball);
            tick(self, &ctx, &mut t, vec![], Default::default(), false);
            tick(self, &ctx, &mut t, vec![], Default::default(), false);
            let rect = self.art.sheet.grid.as_ref().context("Grid not rendered")?.0;
            let at = |column: f32, frame: f32| {
                rect.min + Vec2::new(68. + column * 160. + 80., (frame + 1.) * 24. + 12.)
            };
            click(self, &ctx, &mut t, at(0., 2.), Default::default(), false);
            ensure!(
                self.frame == 2.
                    && self.art.target == sample(&source, ball, 2)
                    && self.document == source,
                "Cell click changed artwork or missed target"
            );
            pass("grid-click-seeks-and-targets-held-cell-without-authoring");
            let shift = egui::Modifiers {
                shift: true,
                ..Default::default()
            };
            click(self, &ctx, &mut t, at(1., 6.), shift, false);
            ensure!(
                self.art.sheet.selection
                    == Some(SheetRange {
                        layers: vec![ball, accent],
                        start: 2,
                        end: 7
                    }),
                "Shift rectangle incorrect: {:?}",
                self.art.sheet.selection
            );
            pass("shift-click-selects-rectangle-across-drawing-columns");
            click(
                self,
                &ctx,
                &mut t,
                rect.min + Vec2::new(90., 12.),
                Default::default(),
                false,
            );
            ensure!(
                self.sheet_range().unwrap().end == 48,
                "Column header did not select shot"
            );
            pass("column-header-selects-full-shot");
            click(
                self,
                &ctx,
                &mut t,
                rect.min + Vec2::new(30., (3. + 1.) * 24. + 12.),
                Default::default(),
                false,
            );
            ensure!(
                self.sheet_range().unwrap()
                    == SheetRange {
                        layers: vec![ball, accent],
                        start: 3,
                        end: 4
                    },
                "Frame gutter missed"
            );
            pass("frame-gutter-selects-every-drawing-column");
            range(self, &[ball], 0, 4);
            let command = egui::Modifiers {
                command: true,
                mac_cmd: true,
                ..Default::default()
            };
            tick(
                self,
                &ctx,
                &mut t,
                vec![key(egui::Key::C, command)],
                command,
                false,
            );
            ensure!(
                self.art
                    .sheet
                    .clipboard
                    .as_ref()
                    .is_some_and(|c| c.duration == 4),
                "Cmd+C missed sheet"
            );
            pass("focused-sheet-command-copy-uses-project-clipboard");
            range(self, &[ball], 24, 25);
            tick(
                self,
                &ctx,
                &mut t,
                vec![key(egui::Key::V, command)],
                command,
                false,
            );
            ensure!(
                sample(&self.document, ball, 24) == sample(&source, ball, 0)
                    && sample(&self.document, ball, 28).is_none()
                    && self.history.undo_len() == 1,
                "Paste lost bounded timing"
            );
            pass("command-paste-reuses-cell-and-restores-destination-tail");
            let pasted = self.document.clone();
            self.history.undo(&mut self.document)?;
            ensure!(
                self.document.root == source.root && self.document.artwork == source.artwork,
                "Undo incomplete"
            );
            self.history.redo(&mut self.document)?;
            ensure!(self.document == pasted, "Redo changes IDs");
            pass("exposure-paste-is-one-undo-with-exact-redo");
            range(self, &[ball], 1, 3);
            self.sheet_clear();
            ensure!(
                sample(&self.document, ball, 1).is_none()
                    && sample(&self.document, ball, 3) == sample(&source, ball, 3),
                "Blank changed right hold"
            );
            pass("blank-selection-preserves-following-hold");
            reset(self, &source, ball);
            range(self, &[ball], 0, 20);
            self.sheet_repeat();
            ensure!(
                (0..20).all(
                    |f| sample(&self.document, ball, f) == sample(&self.document, ball, f + 20)
                ),
                "Repeat differs"
            );
            pass("repeat-copies-complete-cycle-timing-and-cell-references");
            reset(self, &source, ball);
            range(self, &[ball], 0, 4);
            self.sheet_copy();
            range(self, &[ball], 4, 5);
            self.sheet_paste();
            ensure!(
                self.document == source && self.history.undo_len() == 0,
                "Occupied paste was not rejected"
            );
            pass("occupied-paste-is-rejected-unless-explicitly-replacing");
            self.art.sheet.overwrite = true;
            self.sheet_paste();
            ensure!(
                sample(&self.document, ball, 4) == sample(&source, ball, 0)
                    && sample(&self.document, ball, 8) == sample(&source, ball, 8),
                "Replace leaked range"
            );
            pass("explicit-replace-destination-is-bounded");
            reset(self, &source, accent);
            range(self, &[accent], 16, 20);
            self.sheet_copy();
            range(self, &[ball], 24, 25);
            self.sheet_paste();
            let new = sample(&self.document, ball, 24).context("Copied cell missing")?;
            ensure!(
                Some(new) != sample(&source, accent, 16)
                    && self.document.artwork.texts.len() == source.artwork.texts.len() + 1,
                "Cross-column text not independent"
            );
            let mut rasters = 0;
            self.document.root.find(new).unwrap().visit(0, &mut |n, _| {
                if matches!(n.content, Content::Raster { .. }) {
                    rasters += 1
                }
            });
            ensure!(rasters == 1, "Raster not copied");
            self.document.validate()?;
            pass("cross-column-paste-independently-copies-raster-and-editable-text");
            reset(self, &source, ball);
            range(self, &[ball], 0, 4);
            self.sheet_copy();
            self.art.sheet.independent = true;
            range(self, &[ball], 24, 25);
            self.sheet_paste();
            ensure!(
                sample(&self.document, ball, 24) != sample(&source, ball, 0),
                "Independent paste reused source"
            );
            pass("independent-paste-creates-a-separate-editable-cell");
            reset(self, &source, ball);
            range(self, &[ball], 0, 8);
            self.sheet_edit(
                "Generate",
                ExposureEdit::NewCells {
                    drawings: vec![ball],
                    start: 0,
                    end: 8,
                    step: 2,
                    duplicate: true,
                }
                .into(),
            );
            let cells: std::collections::BTreeSet<_> = (0..8)
                .step_by(2)
                .map(|f| sample(&self.document, ball, f).unwrap())
                .collect();
            ensure!(
                cells.len() == 4
                    && sample(&self.document, ball, 8) == sample(&source, ball, 8)
                    && self.history.undo_len() == 1,
                "Generated cells not independent or tail changed"
            );
            pass("generate-on-twos-creates-four-independent-cells-in-one-undo");
            reset(self, &source, ball);
            range(self, &[ball], 0, 20);
            self.sheet_edit(
                "Reverse",
                ExposureEdit::Reverse {
                    drawings: vec![ball],
                    start: 0,
                    end: 20,
                }
                .into(),
            );
            ensure!(
                (0..20).all(|f| sample(&self.document, ball, f) == sample(&source, ball, 19 - f)),
                "Reverse lost held timing"
            );
            pass("reverse-preserves-each-held-segment-duration");
            reset(self, &source, ball);
            self.sheet_edit(
                "Twos",
                ExposureEdit::Retime {
                    drawings: vec![ball],
                    start: 0,
                    end: 20,
                    step: 2,
                }
                .into(),
            );
            ensure!(
                (0..5).all(|i| sample(&self.document, ball, i * 2) == sample(&source, ball, i * 4))
                    && sample(&self.document, ball, 10).is_none()
                    && self.document.animation == source.animation,
                "Retime changed animation or tail"
            );
            pass("retime-on-twos-ripples-drawing-exposures-only");
            reset(self, &source, ball);
            self.sheet_edit(
                "Insert",
                ExposureEdit::InsertFrames {
                    drawings: vec![ball],
                    frame: 4,
                    count: 3,
                    blank: true,
                }
                .into(),
            );
            ensure!(
                sample(&self.document, ball, 4).is_none()
                    && sample(&self.document, ball, 7) == sample(&source, ball, 4),
                "Insert missed"
            );
            self.sheet_edit(
                "Delete",
                ExposureEdit::DeleteFrames {
                    drawings: vec![ball],
                    start: 4,
                    end: 7,
                }
                .into(),
            );
            ensure!(
                (0..48).all(|f| sample(&self.document, ball, f) == sample(&source, ball, f)),
                "Delete did not close timing gap"
            );
            pass("insert-blank-and-delete-gap-preserve-later-drawing-timing");
            reset(self, &source, ball);
            self.document.root.find_mut(ball).unwrap().locked = true;
            let locked = self.document.clone();
            range(self, &[ball], 0, 4);
            self.sheet_clear();
            ensure!(
                self.document == locked && self.history.undo_len() == 0,
                "Locked edit changed scene"
            );
            pass("inherited-locks-reject-exposure-commands-atomically");
            reset(self, &source, ball);
            range(self, &[ball], 0, 4);
            self.art.draft.push([1., 1.]);
            self.sheet_clear();
            self.sheet_select(ball, 8, false);
            ensure!(
                self.document == source && self.frame == 0.,
                "Pending path allowed timing or destination change"
            );
            pass("unfinished-drawing-blocks-cell-selection-and-timing-edits");
            reset(self, &source, accent);
            self.sheet_select(accent, 16, false);
            ensure!(
                self.art.raster.target == Some(raster),
                "Cell paint target missed"
            );
            self.sheet_select(accent, 0, false);
            ensure!(
                self.art.raster.target.is_none() && self.art.target.is_none(),
                "Blank frame retained old paint target"
            );
            pass("cell-selection-retargets-paint-and-clears-it-on-blank-frames");
            reset(self, &source, ball);
            let dragctx = egui::Context::default();
            reset(self, &source, ball);
            range(self, &[ball], 0, 4);
            tick(self, &dragctx, &mut t, vec![], Default::default(), false);
            tick(self, &dragctx, &mut t, vec![], Default::default(), false);
            let r = self.art.sheet.grid.as_ref().unwrap().0;
            let from = r.min + Vec2::new(148., 60.);
            let to = r.min + Vec2::new(148., 636.);
            pointer(
                self,
                &dragctx,
                &mut t,
                from,
                Some(true),
                Default::default(),
                false,
            );
            pointer(self, &dragctx, &mut t, to, None, Default::default(), false);
            ensure!(
                self.document == source
                    && matches!(
                        self.art.sheet.gesture,
                        Some(sheet_ui::SheetGesture::Move { delta: 24, .. })
                    ),
                "Sheet move did not preview without authoring"
            );
            pointer(
                self,
                &dragctx,
                &mut t,
                to,
                Some(false),
                Default::default(),
                false,
            );
            ensure!(
                sample(&self.document, ball, 0).is_none()
                    && sample(&self.document, ball, 24) == sample(&source, ball, 0)
                    && self.history.undo_len() == 1,
                "Drag release did not commit selected exposure"
            );
            pass("grid-drag-previews-and-commits-on-release-in-one-undo");
            reset(self, &source, ball);
            range(self, &[ball], 0, 4);
            pointer(
                self,
                &dragctx,
                &mut t,
                from,
                Some(true),
                Default::default(),
                false,
            );
            pointer(self, &dragctx, &mut t, to, None, Default::default(), false);
            tick(
                self,
                &dragctx,
                &mut t,
                vec![key(egui::Key::Escape, Default::default())],
                Default::default(),
                false,
            );
            pointer(
                self,
                &dragctx,
                &mut t,
                to,
                Some(false),
                Default::default(),
                false,
            );
            ensure!(
                self.document == source
                    && self.history.undo_len() == 0
                    && self.art.sheet.gesture.is_none(),
                "Escape committed sheet drag"
            );
            pass("escape-cancels-exposure-drag-without-changing-timing");
            reset(self, &source, ball);
            let text = *source.artwork.texts.keys().next().unwrap();
            ensure!(self.begin_text_edit(text), "Text preview could not start");
            range(self, &[ball], 0, 4);
            self.sheet_clear();
            self.sheet_select(ball, 8, false);
            ensure!(
                self.document == source && self.frame == 0. && self.art.text.draft.is_some(),
                "Text draft allowed exposure switch"
            );
            pass("unfinished-text-blocks-cell-selection-and-timing-edits");
            self.art.sheet.focused = true;
            tick(
                self,
                &dragctx,
                &mut t,
                vec![key(egui::Key::N, Default::default())],
                Default::default(),
                false,
            );
            ensure!(
                self.document == source && self.art.text.draft.is_some(),
                "New-cell shortcut bypassed pending text guard"
            );
            pass("new-cell-shortcut-respects-pending-text-guard");

            reset(self, &source, ball);
            let (past, future) =
                magnetic_exposure_frames(&source.artwork.drawings[&ball], 6, 3, 0, 48);
            ensure!(
                past == vec![0] && future == vec![8, 12, 16],
                "Magnetic samples wrong: {past:?}/{future:?}"
            );
            pass("magnetic-onions-sample-neighboring-distinct-cells");
            self.art.onion = true;
            self.art.sheet.focused = false;
            self.art.trace.mode = TraceMode::Move;
            let cctx = egui::Context::default();
            tick(self, &cctx, &mut t, vec![], Default::default(), true);
            pointer(
                self,
                &cctx,
                &mut t,
                Pos2::new(100., 100.),
                Some(true),
                Default::default(),
                true,
            );
            pointer(
                self,
                &cctx,
                &mut t,
                Pos2::new(140., 120.),
                None,
                Default::default(),
                true,
            );
            ensure!(
                self.art.trace.display.placements[0].offset == [40., 20.]
                    && self.document == source
                    && self.history.undo_len() == 0,
                "Ghost drag authored content or did not move"
            );
            pass("canvas-shift-trace-move-is-view-only");
            tick(
                self,
                &cctx,
                &mut t,
                vec![key(egui::Key::Escape, Default::default())],
                Default::default(),
                true,
            );
            ensure!(
                self.art.trace.display.placements[0].offset == [0., 0.],
                "Escape failed to restore ghost"
            );
            pointer(
                self,
                &cctx,
                &mut t,
                Pos2::new(140., 120.),
                Some(false),
                Default::default(),
                true,
            );
            pass("escape-restores-original-ghost-placement");
            for (mode, to) in [
                (TraceMode::Rotate, Pos2::new(100., 150.)),
                (TraceMode::Scale, Pos2::new(200., 100.)),
            ] {
                self.art.trace.mode = mode;
                self.art.trace.display.placements[0] = crate::onion::TracePlacement {
                    pivot: [100., 100.],
                    ..Default::default()
                };
                pointer(
                    self,
                    &cctx,
                    &mut t,
                    Pos2::new(150., 100.),
                    Some(true),
                    Default::default(),
                    true,
                );
                pointer(self, &cctx, &mut t, to, None, Default::default(), true);
                pointer(
                    self,
                    &cctx,
                    &mut t,
                    to,
                    Some(false),
                    Default::default(),
                    true,
                );
                let p = self.art.trace.display.placements[0];
                ensure!(
                    if mode == TraceMode::Rotate {
                        (p.rotation - 90.).abs() < 0.01
                    } else {
                        (p.scale - 2.).abs() < 0.01
                    },
                    "Ghost {mode:?} failed: {p:?}"
                );
            }
            ensure!(
                self.document == source && self.history.undo_len() == 0,
                "Ghost rotate/scale authored"
            );
            pass("canvas-rotate-and-scale-ghosts-preserve-authored-state");
            self.art.trace.mode = TraceMode::Pivot;
            click(
                self,
                &cctx,
                &mut t,
                Pos2::new(250., 220.),
                Default::default(),
                true,
            );
            ensure!(
                self.art.trace.display.placements[0].pivot == [250., 220.]
                    && self.art.trace.display.placements[1] == Default::default(),
                "Pivot crossed ghost sides"
            );
            pass("pivot-and-placements-are-independent-for-past-and-future");

            let mut camera = source.clone();
            camera.scene.camera.enabled = true;
            reset(self, &camera, ball);
            self.setup = false;
            self.art.onion = true;
            self.art.trace.mode = TraceMode::Move;
            let view = self.scene_ui.camera_view;
            self.scene_ui.camera_view = true;
            let camctx = egui::Context::default();
            full_canvas_tick(self, &camctx, &mut t, vec![])?;
            for (at, pressed) in [
                (Pos2::new(300., 300.), Some(true)),
                (Pos2::new(340., 320.), None),
                (Pos2::new(340., 320.), Some(false)),
            ] {
                let mut events = vec![egui::Event::PointerMoved(at)];
                if let Some(pressed) = pressed {
                    events.push(egui::Event::PointerButton {
                        pos: at,
                        button: egui::PointerButton::Primary,
                        pressed,
                        modifiers: Default::default(),
                    });
                }
                full_canvas_tick(self, &camctx, &mut t, events)?;
            }
            ensure!(
                self.art.trace.display.placements[0].offset != [0., 0.]
                    && self.document == camera
                    && self.history.undo_len() == 0,
                "Camera-view ghost drag authored a camera or artwork edit"
            );
            self.scene_ui.camera_view = view;
            pass("full-canvas-ghost-controls-prevent-camera-authoring-in-animate");
            reset(self, &source, ball);
            range(self, &[ball], 0, 4);
            self.sheet_copy();
            self.art.trace.display.placements[0].offset = [18., -12.];
            let other = path.with_extension("fbf.other.riglab");
            project_io::save(&other, &Document::new("Other tab", 320, 240)?)?;
            self.file = None;
            self.saved_fingerprint = None;
            self.open_tab_path(other)?;
            ensure!(
                self.art.sheet.clipboard.is_none()
                    && self.art.trace.display.placements[0].offset == [0., 0.],
                "Ghost/clipboard state leaked to another tab"
            );
            self.activate_tab(0)?;
            ensure!(
                self.document == source
                    && self.art.sheet.clipboard.is_some()
                    && self.art.trace.display.placements[0].offset == [18., -12.],
                "Tab failed to restore F1 editor state"
            );
            pass("project-tabs-isolate-and-restore-sheet-clipboard-and-ghost-placement");
            let save = path.with_extension("fbf.roundtrip.riglab");
            project_io::save(&save, &self.document)?;
            ensure!(
                project_io::load(&save)?.document == source,
                "Editor ghost state leaked into file"
            );
            pass("save-roundtrip-excludes-sheet-selection-clipboard-and-ghost-placement");
            let mut options = crate::sequence::ExportOptions::for_document(&source);
            options.start = 0;
            options.end = 20;
            options.width = 200;
            options.height = 125;
            let frames = path.with_extension("fbf.frames");
            crate::sequence::export(
                &source,
                &frames,
                &options,
                &std::sync::atomic::AtomicBool::new(false),
                |_, _| {},
            )?;
            let mut distinct = std::collections::BTreeSet::new();
            for frame in 0..20 {
                let ops = crate::sequence::operations(&source, frame, &options)?;
                let cpu = render::cpu(&ops, 200, 125, options.view(&source))?;
                let encoded = crate::color_io::encode(cpu, options.color)?;
                ensure!(
                    std::fs::read(frames.join(format!("frame_{frame:06}.png")))? == encoded,
                    "Export differs from preview"
                );
                distinct.insert(encoded);
            }
            ensure!(
                distinct.len() == 5,
                "Exposure holds should give five drawings, got {}",
                distinct.len()
            );
            pass("twenty-cpu-export-frames-match-preview-with-five-distinct-held-drawings");
            let ops = crate::sequence::operations(&source, 16, &options)?;
            let cpu = render::cpu(&ops, 200, 125, options.view(&source))?;
            let mut gpu = render::Gpu::new(
                self.state.device.clone(),
                self.state.queue.clone(),
                200,
                125,
            );
            gpu.render(&ops, options.view(&source))?;
            let pixels = gpu.readback()?;
            let error = cpu
                .data_as_u8_slice()
                .iter()
                .zip(pixels.data_as_u8_slice())
                .map(|(a, b)| a.abs_diff(*b) as f64)
                .sum::<f64>()
                / (200. * 125. * 4.);
            ensure!(error < 2., "CPU/GPU error {error}");
            pass("cpu-gpu-preview-parity-for-vector-text-and-painted-cell");
            ensure!(std::fs::read(&path)? == bytes, "Practice file changed");
            pass("practice-source-file-preserved");
            Ok(
                serde_json::json!({"version":env!("CARGO_PKG_VERSION"),"schema":17,"container":2,"cases":cases,"practice_project":path,"source_file_unchanged":true,"synthetic_pointer_keyboard":true,"physical_input_tested":false,"cpu_export_frames":20,"distinct_export_drawings":distinct.len(),"gpu_mean_byte_error":error}),
            )
        })();
        (
            self.document,
            self.history,
            self.art,
            self.selected,
            self.selected_point,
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
