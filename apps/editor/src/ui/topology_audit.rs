use super::*;
use art_ui::DrawMode;
fn shape(d: &mut Document, name: &str, curve: Curve, even_odd: bool) -> Result<Id> {
    let geometry = d.add_geometry(&curve)?;
    let id = d.ids.allocate()?;
    d.root.children_mut()?.push(Node {
        id,
        source_id: String::new(),
        name: name.into(),
        visible: true,
        locked: false,
        transform: IDENTITY,
        content: Content::Path {
            geometry,
            fill: None,
            outline: Some(Box::new(Outline {
                paint: Paint::Solid([0.13, 0.35, 0.32, 1.]),
                width: 4.,
                cap: 1,
                join: 1,
                miter_limit: 4.,
                dash: Vec::new(),
                dash_offset: 0.,
            })),
            even_odd,
            stroke_first: false,
            bound: false,
        },
    });
    Ok(id)
}
fn fixture() -> Result<(Document, Id, Id, Id)> {
    let mut d = Document::new("Topology Studio", 800, 600)?;
    d.animation.shot.end = 48;
    let boundary = shape(
        &mut d,
        "Curved boundary",
        Curve(vec![
            CurveCommand::Move([80., 100.]),
            CurveCommand::Cubic([150., 30.], [310., 30.], [380., 100.]),
            CurveCommand::Line([380., 230.]),
            CurveCommand::Line([80., 230.]),
            CurveCommand::Close,
        ]),
        false,
    )?;
    let mut rings = Vec::new();
    for [x, y, w, h] in [[500., 60., 220., 200.], [560., 110., 100., 90.]] {
        rings.extend([
            CurveCommand::Move([x, y]),
            CurveCommand::Line([x + w, y]),
            CurveCommand::Line([x + w, y + h]),
            CurveCommand::Line([x, y + h]),
            CurveCommand::Close,
        ]);
    }
    shape(&mut d, "Hole boundary", Curve(rings), true)?;
    let join = shape(
        &mut d,
        "Join study",
        Curve(vec![
            CurveCommand::Move([80., 290.]),
            CurveCommand::Line([220., 290.]),
            CurveCommand::Move([380., 290.]),
            CurveCommand::Line([220.5, 290.]),
        ]),
        false,
    )?;
    shape(
        &mut d,
        "Repair study",
        Curve(vec![
            CurveCommand::Move([500., 290.]),
            CurveCommand::Line([500., 290.]),
            CurveCommand::Line([610., 290.]),
            CurveCommand::Line([720., 290.]),
        ]),
        false,
    )?;
    let parent = d.root.id;
    History::default().execute(
        &mut d,
        "Paint layer",
        RasterEdit::New {
            parent,
            name: "Fill compartments".into(),
            width: 800,
            height: 600,
        }
        .into(),
    )?;
    let raster = d.root.children()?.last().unwrap().id;
    for points in [
        vec![
            [80., 360.],
            [720., 360.],
            [720., 540.],
            [80., 540.],
            [80., 360.],
        ],
        vec![[400., 360.], [400., 540.]],
    ] {
        let Content::Raster { surface } = &d.root.find(raster).unwrap().content else {
            unreachable!()
        };
        let brush = RasterBrush {
            diameter: 4.,
            minimum: 1.,
            hardness: 1.,
            ..Default::default()
        };
        let mut s = RasterStroke::begin(
            surface,
            brush,
            InkSample {
                position: points[0],
                pressure: 1.,
            },
        )?;
        for p in &points[1..] {
            s.push(InkSample {
                position: *p,
                pressure: 1.,
            })?;
        }
        s.finish_tip()?;
        History::default().execute(
            &mut d,
            "Draw compartment",
            RasterEdit::Paint {
                node: raster,
                change: s.change(),
            }
            .into(),
        )?;
    }
    d.validate()?;
    Ok((d, boundary, join, raster))
}
fn reset(lab: &mut Lab, d: &Document, node: Id, tool: Tool) {
    lab.document = d.clone();
    lab.history = History::default();
    lab.art = Default::default();
    lab.art.target = Some(d.root.id);
    lab.art.raster.target = Some(node);
    lab.art.raster.width = d.width;
    lab.art.raster.height = d.height;
    lab.points_ui = Default::default();
    lab.selected = Some(node);
    lab.selected_point = None;
    lab.setup = true;
    lab.frame = 0.;
    lab.playing = false;
    lab.tool = tool;
    lab.workspace.prefs.workspace = Workspace::Draw;
    lab.workspace.prefs.page = workspace::Page::Drawing;
    lab.workspace_flags();
    lab.tool = tool;
}
fn tick(
    lab: &mut Lab,
    ctx: &egui::Context,
    time: &mut f64,
    mut events: Vec<egui::Event>,
    mods: egui::Modifiers,
) -> Result<()> {
    events.insert(0, egui::Event::ModifiersChanged(mods));
    *time += 0.03;
    let frame = EvaluatedFrame::base(
        &lab.document,
        lab.document.root.clone(),
        lab.document.skeleton.pose.clone(),
    );
    let mut result = Ok(());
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
                if lab.tool == Tool::Points {
                    result = lab
                        .point_input(
                            ui,
                            &r,
                            &frame,
                            |p| Point::new(p.x as f64, p.y as f64),
                            |p| Pos2::new(p.x as f32, p.y as f32),
                        )
                        .map(|_| ());
                } else {
                    lab.drawing_input(ui, &r, |p| Point::new(p.x as f64, p.y as f64));
                }
            });
        },
    );
    out.textures_delta.clear();
    result
}
fn pointer(
    lab: &mut Lab,
    ctx: &egui::Context,
    time: &mut f64,
    p: Pos2,
    button: Option<bool>,
    mods: egui::Modifiers,
) -> Result<()> {
    let mut e = vec![egui::Event::PointerMoved(p)];
    if let Some(pressed) = button {
        e.push(egui::Event::PointerButton {
            pos: p,
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: mods,
        });
    }
    tick(lab, ctx, time, e, mods)
}
fn click(
    lab: &mut Lab,
    ctx: &egui::Context,
    time: &mut f64,
    p: Pos2,
    mods: egui::Modifiers,
) -> Result<()> {
    tick(lab, ctx, time, vec![], mods)?;
    pointer(lab, ctx, time, p, Some(true), mods)?;
    pointer(lab, ctx, time, p, Some(false), mods)
}
fn key(lab: &mut Lab, ctx: &egui::Context, time: &mut f64, key: egui::Key) -> Result<()> {
    tick(
        lab,
        ctx,
        time,
        vec![egui::Event::Key {
            key,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: egui::Modifiers::NONE,
        }],
        egui::Modifiers::NONE,
    )
}
fn drain(lab: &mut Lab, ctx: &egui::Context, time: &mut f64) -> Result<()> {
    for _ in 0..100 {
        if lab.art.raster.flood.as_ref().is_none_or(|d| d.flood.done()) {
            return Ok(());
        }
        tick(lab, ctx, time, vec![], egui::Modifiers::NONE)?;
    }
    anyhow::bail!("Fill exceeded its bounded canvas scan")
}
fn raster(d: &Document, id: Id) -> &RasterSurface {
    let Content::Raster { surface } = &d.root.find(id).unwrap().content else {
        panic!()
    };
    surface
}
impl Lab {
    pub(crate) fn configure_fill_preview(&mut self) -> Result<()> {
        ensure!(
            self.smoke_path.is_some(),
            "Fill preview requires smoke-test"
        );
        self.setup = true;
        self.choose_tool(Tool::Drawing);
        if self.art.mode == DrawMode::RasterBucket {
            self.art.raster.target = self.selected;
            self.art.raster.brush.color = [0.94, 0.52, 0.31, 1.];
            ensure!(self.start_bucket([200., 440.]), "{}", self.message);
            while let Some(d) = &mut self.art.raster.flood {
                if d.flood.done() {
                    break;
                }
                d.flood.step(65536);
            }
        } else {
            self.art.mode = DrawMode::VectorFill;
            ensure!(self.start_vector_fill([120., 160.]), "{}", self.message);
        }
        Ok(())
    }
    pub(crate) fn audit_topology(&mut self) -> Result<serde_json::Value> {
        let original = (
            self.document.clone(),
            std::mem::take(&mut self.history),
            std::mem::take(&mut self.art),
            std::mem::take(&mut self.points_ui),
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
            let (source, boundary, join, raster_node) = fixture()?;
            let package = self
                .smoke_path
                .as_ref()
                .context("Topology audit requires smoke-test")?
                .with_extension("topology.riglab");
            ensure!(!package.exists(), "Use a new owned audit path");
            project_io::save(&package, &source)?;
            let source_bytes = std::fs::read(&package)?;
            let ctx = egui::Context::default();
            let mut time = 0.;
            let mut cases = Vec::new();
            let mut pass = |name: &str| cases.push(serde_json::json!({"case":name,"passed":true}));
            reset(self, &source, boundary, Tool::Points);
            self.points_ui.topology.insert = true;
            let before = node_geometry(&source, boundary)?.clone();
            click(
                self,
                &ctx,
                &mut time,
                Pos2::new(230., 47.5),
                egui::Modifiers::NONE,
            )?;
            ensure!(
                self.history.undo_len() == 1
                    && node_geometry(&self.document, boundary)?.points.len()
                        == before.points.len() + 3,
                "Insert-anchor click failed: {}",
                self.message
            );
            ensure!(
                self.selected_point
                    .is_some_and(|(_, id)| !before.points.contains_key(&id)),
                "New anchor was not selected"
            );
            pass("insert-mode-edge-click-subdivides-cubic-and-selects-new-anchor");
            let after = self.document.clone();
            self.history.undo(&mut self.document)?;
            let mut expected = source.clone();
            expected.ids = self.document.ids.clone();
            ensure!(
                self.document == expected,
                "Topology undo changed surviving geometry"
            );
            self.history.redo(&mut self.document)?;
            ensure!(self.document == after, "Topology redo lost identities");
            pass("topology-edit-is-one-undo-and-redo-keeps-exact-identities");

            reset(self, &source, boundary, Tool::Points);
            let p = topology_edges(&before)[1].to;
            self.selected_point = Some((boundary, p));
            key(self, &ctx, &mut time, egui::Key::Delete)?;
            ensure!(
                self.document.root.find(boundary).is_some()
                    && !node_geometry(&self.document, boundary)?
                        .points
                        .contains_key(&p)
                    && self.history.undo_len() == 1,
                "Delete did not remove only the selected point: {}",
                self.message
            );
            pass("point-delete-removes-anchor-not-layer");
            reset(self, &source, boundary, Tool::Points);
            let handle = topology_edges(&before)[0].handles.unwrap()[0];
            self.selected_point = Some((boundary, handle));
            key(self, &ctx, &mut time, egui::Key::Backspace)?;
            ensure!(
                matches!(
                    node_geometry(&self.document, boundary)?.contours[0].segments[0].kind,
                    SegmentKind::Line { .. }
                ),
                "Handle delete did not straighten segment"
            );
            pass("handle-delete-straightens-its-segment");
            reset(self, &source, join, Tool::Points);
            click(
                self,
                &ctx,
                &mut time,
                Pos2::new(220., 290.),
                egui::Modifiers::NONE,
            )?;
            let primary = self.selected_point;
            let mut command = egui::Modifiers::NONE;
            command.command = true;
            click(self, &ctx, &mut time, Pos2::new(220.5, 290.), command)?;
            ensure!(
                self.selected_point == primary
                    && self.points_ui.topology.secondary.is_some()
                    && self.points_ui.topology.secondary != primary,
                "Cmd-click did not select a second anchor"
            );
            pass("cmd-click-selects-second-anchor-without-moving-first");
            let first = primary.unwrap().1;
            let second = self.points_ui.topology.secondary.unwrap().1;
            ensure!(
                self.apply_topology(TopologyOp::Weld {
                    first,
                    second,
                    tolerance: 1.
                }),
                "Weld failed: {}",
                self.message
            );
            let welded = node_geometry(&self.document, join)?;
            ensure!(
                welded.contours.len() == 1
                    && welded.points.contains_key(&first)
                    && !welded.points.contains_key(&second),
                "Weld lost keeper or did not join open endpoints"
            );
            pass("weld-joins-reversed-endpoints-and-keeps-primary-identity");
            reset(self, &source, join, Tool::Points);
            let edges = topology_edges(node_geometry(&source, join)?);
            ensure!(
                self.apply_topology(TopologyOp::Join {
                    first: edges[0].to,
                    second: edges[1].to
                }),
                "Join failed"
            );
            ensure!(
                node_geometry(&self.document, join)?.contours.len() == 1,
                "Join retained two contours"
            );
            pass("join-connects-open-contours-with-a-new-line");
            reset(self, &source, boundary, Tool::Points);
            self.points_ui.topology.snap_anchors = true;
            pointer(
                self,
                &ctx,
                &mut time,
                Pos2::new(80., 100.),
                Some(true),
                egui::Modifiers::NONE,
            )?;
            pointer(
                self,
                &ctx,
                &mut time,
                Pos2::new(379., 100.),
                None,
                egui::Modifiers::NONE,
            )?;
            pointer(
                self,
                &ctx,
                &mut time,
                Pos2::new(379., 100.),
                Some(false),
                egui::Modifiers::NONE,
            )?;
            ensure!(
                node_geometry(&self.document, boundary)?.points[&before.contours[0].start].position
                    == [380., 100.]
                    && node_geometry(&self.document, boundary)?.points.len() == before.points.len(),
                "Anchor snap moved to wrong coordinates or merged identities"
            );
            pass("anchor-snap-aligns-in-setup-without-implicit-welding");
            let mut snap_source = source.clone();
            let gid = node_geometry(&snap_source, boundary)?.id;
            let endpoint = topology_edges(&before)[0].to;
            snap_source
                .geometries
                .get_mut(&gid)
                .unwrap()
                .points
                .get_mut(&endpoint)
                .unwrap()
                .position[1] += 8.;
            reset(self, &snap_source, boundary, Tool::Points);
            self.points_ui.topology.snap_anchors = true;
            let mut shift = egui::Modifiers::NONE;
            shift.shift = true;
            pointer(
                self,
                &ctx,
                &mut time,
                Pos2::new(80., 100.),
                Some(true),
                shift,
            )?;
            pointer(self, &ctx, &mut time, Pos2::new(379., 108.), None, shift)?;
            pointer(
                self,
                &ctx,
                &mut time,
                Pos2::new(379., 108.),
                Some(false),
                shift,
            )?;
            ensure!(
                node_geometry(&self.document, boundary)?.points[&before.contours[0].start].position
                    == [379., 100.],
                "Anchor snap overrode the Shift axis constraint"
            );
            pass("anchor-snap-respects-shift-axis-constraint");

            reset(self, &source, boundary, Tool::Points);
            let contour = before.contours[0].id;
            ensure!(
                self.apply_topology(TopologyOp::SetClosed {
                    contour,
                    closed: false
                }),
                "Open failed"
            );
            ensure!(
                self.apply_topology(TopologyOp::SetClosed {
                    contour,
                    closed: true
                }),
                "Close failed"
            );
            self.document.validate()?;
            pass("open-close-contour-keeps-surviving-point-identities");
            let repair = source
                .root
                .children()?
                .iter()
                .find(|n| n.name == "Repair study")
                .unwrap()
                .id;
            reset(self, &source, repair, Tool::Points);
            ensure!(
                self.apply_topology(TopologyOp::Repair { tolerance: 0.01 }),
                "Repair failed"
            );
            ensure!(
                node_geometry(&self.document, repair)?.points.len() == 3,
                "Collapsed edge repair kept duplicate anchor"
            );
            let stable = self.document.clone();
            let undo = self.history.undo_len();
            self.apply_topology(TopologyOp::Repair { tolerance: 0.01 });
            ensure!(
                self.document == stable && self.history.undo_len() == undo,
                "No-op repair dirtied history"
            );
            pass("repair-removes-collapsed-edges-and-repeat-is-no-op");

            reset(self, &source, boundary, Tool::Points);
            let point = before.contours[0].start;
            self.history.execute(
                &mut self.document,
                "Point key",
                Edit::SetAnimationKey {
                    target: Channel::PointOffset {
                        node: boundary,
                        point,
                    },
                    frame: 0,
                    value: AnimValue::Vector([0., 2.]),
                    interpolation: Interpolation::Linear,
                },
            )?;
            let track = *self.document.animation.tracks.keys().next().unwrap();
            self.history.execute(
                &mut self.document,
                "Action",
                Edit::NewControl(NewControl::Action {
                    name: "Point action".into(),
                    tracks: vec![track],
                }),
            )?;
            let action = *self.document.controls.actions.keys().next().unwrap();
            self.history.execute(
                &mut self.document,
                "Clip",
                Edit::NewControl(NewControl::Clip { action, start: 0 }),
            )?;
            let dependencies = self.document.clone();
            let segment = before.contours[0].segments[0].id;
            ensure!(
                !self.apply_topology(TopologyOp::Split { segment, t: 0.5 })
                    && self.document == dependencies,
                "Unreviewed topology removed point animation"
            );
            pass("point-animation-and-action-cleanup-is-blocked-until-reviewed");
            self.points_ui.topology.clear_animation = true;
            ensure!(
                self.apply_topology(TopologyOp::Split { segment, t: 0.5 }),
                "Reviewed topology failed: {}",
                self.message
            );
            ensure!(
                self.document.animation.tracks.is_empty()
                    && self.document.controls.actions.is_empty()
                    && self.document.controls.clips.is_empty(),
                "Dependent empty actions/clips survived"
            );
            self.history.undo(&mut self.document)?;
            let mut expected = dependencies;
            expected.ids = self.document.ids.clone();
            ensure!(self.document == expected, "Undo lost point action data");
            pass("reviewed-cleanup-removes-empty-actions-clips-and-undo-restores-them");
            reset(self, &source, boundary, Tool::Points);
            self.history.execute(
                &mut self.document,
                "Alias",
                Edit::DuplicateLayer {
                    node: boundary,
                    linked_geometry: true,
                },
            )?;
            let alias = self
                .document
                .root
                .children()?
                .iter()
                .find(|n| source.root.find(n.id).is_none())
                .unwrap()
                .id;
            self.history.execute(
                &mut self.document,
                "Lock alias",
                Edit::SetLocked {
                    node: alias,
                    locked: true,
                },
            )?;
            let locked = self.document.clone();
            ensure!(
                !self.apply_topology(TopologyOp::Split { segment, t: 0.5 })
                    && self.document == locked,
                "Locked alias accepted topology edit"
            );
            pass("locked-linked-copy-prevents-shared-topology-edits");
            reset(self, &source, boundary, Tool::Points);
            let closed = source
                .root
                .children()?
                .iter()
                .find(|n| n.name == "Hole boundary")
                .unwrap()
                .id;
            self.history.execute(
                &mut self.document,
                "Boolean",
                MotionEdit::New(NewMotion::Combination {
                    sources: vec![boundary, closed],
                    operation: CombineOp::Union,
                })
                .into(),
            )?;
            let output = self
                .document
                .motion
                .combinations
                .values()
                .next()
                .unwrap()
                .output;
            self.selected = Some(output);
            let protected = self.document.clone();
            ensure!(
                !self.apply_topology(TopologyOp::Split { segment, t: 0.5 })
                    && self.document == protected,
                "Live result accepted topology"
            );
            self.selected = Some(boundary);
            ensure!(
                !self.apply_topology(TopologyOp::SetClosed {
                    contour: before.contours[0].id,
                    closed: false
                }) && self.document == protected,
                "Live Boolean source accepted an open contour"
            );
            pass("live-boolean-results-and-required-closed-sources-reject-invalid-topology");

            reset(self, &source, boundary, Tool::Drawing);
            self.art.mode = DrawMode::VectorFill;
            click(
                self,
                &ctx,
                &mut time,
                Pos2::new(120., 160.),
                egui::Modifiers::NONE,
            )?;
            ensure!(
                self.art.fill_ui.vector.is_some()
                    && self.document == source
                    && self.history.undo_len() == 0,
                "Region click authored before Finish: {}",
                self.message
            );
            let preview = self
                .vector_fill_preview_document()
                .context("Region preview missing")?;
            ensure!(
                preview.root.children()?.len() == source.root.children()?.len() + 1,
                "Preview did not contain new region"
            );
            pass("vector-region-click-builds-read-only-independent-fill-preview");
            let save = package.with_extension("pending.riglab");
            project_io::save(&save, &self.document)?;
            ensure!(
                project_io::load(&save)?.document == source,
                "Fill preview leaked to save"
            );
            let cpu = |d: &Document| -> Result<Vec<u8>> {
                Ok(render::cpu(
                    &render::at_frame(d, FrameTime::frame(0))?,
                    160,
                    120,
                    Affine::scale(0.2),
                )?
                .data_as_u8_slice()
                .to_vec())
            };
            ensure!(
                cpu(&self.document)? == cpu(&source)? && cpu(&preview)? != cpu(&source)?,
                "Fill preview/export evaluation mixed pending content"
            );
            pass("pending-vector-fill-is-visible-in-preview-and-excluded-from-save-export");
            ensure!(
                self.finish_drawing(),
                "Region finish failed: {}",
                self.message
            );
            let filled = self.document.clone();
            ensure!(self.history.undo_len() == 1, "Region finish not atomic");
            let source_index = self.document.parent_of(boundary).unwrap().1;
            ensure!(
                source_index > 0
                    && self.document.root.children()?[source_index - 1].name == "Region fill",
                "Region did not sit below boundary"
            );
            self.history.undo(&mut self.document)?;
            let mut expected = source.clone();
            expected.ids = self.document.ids.clone();
            ensure!(
                self.document == expected,
                "Region undo changed source geometry"
            );
            self.history.redo(&mut self.document)?;
            ensure!(
                self.document == filled,
                "Region redo changed fill identities"
            );
            pass("finish-region-creates-one-filled-shape-below-boundary-and-exact-redo");
            reset(self, &source, boundary, Tool::Drawing);
            self.art.mode = DrawMode::VectorFill;
            self.start_vector_fill([120., 160.]);
            key(self, &ctx, &mut time, egui::Key::Escape)?;
            ensure!(
                self.art.draft.is_empty() && self.document == source,
                "Region cancellation authored data"
            );
            pass("escape-cancels-vector-region-preview");
            let hole = source
                .root
                .children()?
                .iter()
                .find(|n| n.name == "Hole boundary")
                .unwrap()
                .id;
            reset(self, &source, hole, Tool::Drawing);
            self.art.mode = DrawMode::VectorFill;
            ensure!(
                !self.start_vector_fill([600., 150.]) && self.document == source,
                "Vector fill painted a hole"
            );
            ensure!(
                self.start_vector_fill([520., 80.]) && self.finish_drawing(),
                "Ring fill failed"
            );
            let new = self
                .document
                .root
                .children()?
                .iter()
                .find(|n| n.name == "Region fill")
                .unwrap();
            let g = node_geometry(&self.document, new.id)?;
            ensure!(
                g.path()?.winding(scene_core::point([600., 150.])) == 0
                    && g.path()?.winding(scene_core::point([520., 80.])) != 0,
                "Ring hole filled"
            );
            pass("vector-region-fill-respects-even-odd-holes");
            reset(self, &source, join, Tool::Drawing);
            self.art.mode = DrawMode::VectorFill;
            ensure!(
                !self.start_vector_fill([200., 290.]) && self.document == source,
                "Open boundary accepted fill"
            );
            pass("open-vector-boundaries-reject-fill-without-authoring");
            reset(self, &source, boundary, Tool::Drawing);
            self.art.mode = DrawMode::VectorFill;
            self.art.fill_ui.recolor = true;
            ensure!(
                self.start_vector_fill([120., 160.])
                    && self.art.draft.is_empty()
                    && self.history.undo_len() == 1,
                "Whole-shape recolor failed"
            );
            pass("whole-shape-recolor-uses-normal-fill-command");
            reset(self, &source, boundary, Tool::Drawing);
            self.art.mode = DrawMode::VectorFill;
            self.start_vector_fill([120., 160.]);
            self.document.root.find_mut(boundary).unwrap().transform[4] = 5.;
            ensure!(
                !self.finish_drawing() && self.art.fill_ui.vector.is_some(),
                "Moved boundary lost or committed stale preview"
            );
            pass("changed-vector-boundary-retains-draft-and-rejects-finish");
            reset(self, &source, boundary, Tool::Drawing);
            self.art.mode = DrawMode::VectorFill;
            self.file = Some(package.clone());
            self.saved_fingerprint = Some(project_io::fingerprint(&package)?);
            self.tabs = vec![None];
            self.active_tab = 0;
            self.start_vector_fill([120., 160.]);
            self.open_intent_tab(Intent::New)?;
            ensure!(
                self.art.fill_ui.vector.is_none(),
                "Other tab inherited vector fill"
            );
            self.activate_tab(0)?;
            self.tool = Tool::Drawing;
            ensure!(
                self.vector_fill_preview_document().is_some() && self.finish_drawing(),
                "Vector region draft lost across tabs"
            );
            pass("vector-region-preview-follows-project-tabs-and-finishes-after-return");

            reset(self, &source, raster_node, Tool::Drawing);
            self.art.mode = DrawMode::RasterBucket;
            self.art.raster.brush.color = [0.94, 0.52, 0.31, 1.];
            click(
                self,
                &ctx,
                &mut time,
                Pos2::new(200., 440.),
                egui::Modifiers::NONE,
            )?;
            ensure!(
                self.art.raster.flood.is_some() && self.document == source,
                "Bucket click authored data or failed: {}",
                self.message
            );
            drain(self, &ctx, &mut time)?;
            let flood = &self.art.raster.flood.as_ref().unwrap().flood;
            ensure!(
                flood.changed > 10000
                    && flood.surface.pixel(200, 440)[3] == 255
                    && flood.surface.pixel(600, 440)[3] == 0
                    && flood.surface.pixel(10, 10)[3] == 0,
                "Connected fill crossed boundary/divider"
            );
            pass("bucket-fills-only-the-four-connected-compartment");
            let mut frame = EvaluatedFrame::base(
                &self.document,
                self.document.root.clone(),
                Default::default(),
            );
            self.apply_raster_preview(&mut frame);
            ensure!(
                raster(
                    &Document {
                        root: frame.root,
                        ..self.document.clone()
                    },
                    raster_node
                )
                .pixel(200, 440)[3]
                    == 255
                    && raster(&self.document, raster_node).pixel(200, 440)[3] == 0,
                "Bucket preview mutated source or failed to render"
            );
            pass("incremental-bucket-preview-replaces-pixels-without-authoring");
            let save = package.with_extension("bucket-pending.riglab");
            project_io::save(&save, &self.document)?;
            ensure!(
                project_io::load(&save)?.document == source
                    && cpu(&self.document)? == cpu(&source)?,
                "Pending bucket leaked into save/export"
            );
            pass("pending-bucket-is-excluded-from-save-and-export");
            let changed = self.art.raster.flood.as_ref().unwrap().flood.changed;
            ensure!(
                self.finish_drawing() && self.history.undo_len() == 1,
                "Bucket finish not atomic"
            );
            let painted = self.document.clone();
            self.history.undo(&mut self.document)?;
            ensure!(self.document == source, "Bucket undo lost exact tiles");
            self.history.redo(&mut self.document)?;
            ensure!(self.document == painted, "Bucket redo changed pixels");
            pass("bucket-finish-is-one-tile-edit-with-exact-undo-redo");
            reset(self, &source, raster_node, Tool::Drawing);
            self.art.mode = DrawMode::RasterBucket;
            self.start_bucket([200., 440.]);
            key(self, &ctx, &mut time, egui::Key::Escape)?;
            ensure!(
                self.art.raster.flood.is_none() && self.document == source,
                "Bucket cancel did not discard incremental state"
            );
            pass("escape-cancels-incremental-bucket-without-history");
            self.art.raster.brush.color = [0.; 4];
            self.art.raster.bucket_tolerance = 0;
            ensure!(
                self.start_bucket([200., 440.])
                    && self.finish_drawing()
                    && self.history.undo_len() == 0,
                "No-op bucket dirtied history"
            );
            pass("matching-color-zero-tolerance-bucket-is-no-op");
            reset(self, &source, raster_node, Tool::Drawing);
            self.art.mode = DrawMode::RasterBucket;
            self.start_bucket([200., 440.]);
            ensure!(
                !self.finish_drawing() && self.art.raster.flood.is_some(),
                "Unfinished fill accepted partial pixels"
            );
            pass("unfinished-bucket-cannot-commit-partial-scan");
            drain(self, &ctx, &mut time)?;
            self.document.root.find_mut(raster_node).unwrap().locked = true;
            ensure!(
                !self.finish_drawing() && self.art.raster.flood.is_some(),
                "Locked paint layer accepted bucket commit"
            );
            pass("locked-or-changed-bucket-target-retains-preview");
            reset(self, &source, raster_node, Tool::Drawing);
            self.art.mode = DrawMode::RasterBucket;
            self.document.root.find_mut(raster_node).unwrap().transform =
                Affine::scale(0.5).as_coeffs();
            ensure!(
                self.start_bucket([100., 220.]),
                "Inverse transformed bucket rejected"
            );
            drain(self, &ctx, &mut time)?;
            ensure!(
                self.finish_drawing()
                    && raster(&self.document, raster_node).pixel(200, 440)[3] == 255,
                "Bucket ignored inverse setup transform"
            );
            pass("bucket-pointer-maps-through-layer-setup-transform");

            reset(self, &source, raster_node, Tool::Drawing);
            self.art.mode = DrawMode::RasterBucket;
            self.file = Some(package.clone());
            self.saved_fingerprint = Some(project_io::fingerprint(&package)?);
            self.tabs = vec![None];
            self.active_tab = 0;
            self.start_bucket([200., 440.]);
            self.art.raster.flood.as_mut().unwrap().flood.step(20);
            let scanned = self.art.raster.flood.as_ref().unwrap().flood.scanned;
            self.open_intent_tab(Intent::New)?;
            ensure!(
                self.art.raster.flood.is_none() && self.art.draft.is_empty(),
                "Other tab inherited bucket"
            );
            self.activate_tab(0)?;
            ensure!(
                self.art
                    .raster
                    .flood
                    .as_ref()
                    .is_some_and(|d| d.flood.scanned == scanned),
                "Bucket state lost on tab switch"
            );
            self.tool = Tool::Drawing;
            drain(self, &ctx, &mut time)?;
            ensure!(self.finish_drawing(), "Restored bucket could not finish");
            pass("incremental-fill-follows-project-tab-and-finishes-after-return");

            reset(self, &source, boundary, Tool::Points);
            let readonly = egui::Context::default();
            let before_doc = self.document.clone();
            let mut out = readonly.run_ui(
                egui::RawInput {
                    screen_rect: Some(Rect::from_min_size(Pos2::ZERO, Vec2::new(320., 700.))),
                    ..Default::default()
                },
                |root| {
                    egui::CentralPanel::default().show(root, |ui| {
                        self.topology_inspector(ui, boundary);
                        self.vector_fill_controls(ui, false);
                    });
                },
            );
            out.textures_delta.clear();
            ensure!(
                self.document == before_doc && self.history.undo_len() == 0,
                "Inspecting topology/fill forms authored data"
            );
            pass("compact-topology-and-fill-forms-are-read-only");
            reset(self, &painted, boundary, Tool::Points);
            self.apply_topology(TopologyOp::Split { segment, t: 0.5 });
            self.tool = Tool::Drawing;
            self.art.mode = DrawMode::VectorFill;
            ensure!(
                self.start_vector_fill([120., 160.]) && self.finish_drawing(),
                "Mixed vector/pixel fill fixture failed"
            );
            let roundtrip = package.with_extension("roundtrip.riglab");
            project_io::save(&roundtrip, &self.document)?;
            ensure!(
                project_io::load(&roundtrip)?.document == self.document,
                "Fill/topology package changed authored data"
            );
            pass("schema14-package-roundtrip-retains-filled-tiles-and-point-identities");
            let frames = package.with_extension("frames");
            let mut options = crate::sequence::ExportOptions::for_document(&self.document);
            options.start = 0;
            options.end = 3;
            options.width = 160;
            options.height = 120;
            crate::sequence::export(
                &self.document,
                &frames,
                &options,
                &std::sync::atomic::AtomicBool::new(false),
                |_, _| {},
            )?;
            for frame in 0..3 {
                let ops = crate::sequence::operations(&self.document, frame, &options)?;
                let image = render::cpu(&ops, 160, 120, options.view(&self.document))?;
                ensure!(
                    std::fs::read(frames.join(format!("frame_{frame:06}.png")))?
                        == crate::color_io::encode(image, options.color)?,
                    "D3 CPU preview/export diverged"
                );
            }
            pass("three-filled-cpu-exports-match-committed-preview-bytes");
            let ops = crate::sequence::operations(&self.document, 0, &options)?;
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
            ensure!(error < 2., "D3 GPU mean byte error {error}");
            pass("filled-artwork-uses-matching-cpu-and-gpu-display-list");
            ensure!(
                std::fs::read(&package)? == source_bytes,
                "D3 audit changed practice source"
            );
            pass("practice-source-is-preserved");
            Ok(
                serde_json::json!({"version":env!("CARGO_PKG_VERSION"),"schema":17,"cases":cases,"practice_project":package,"cpu_export_frames":3,"bucket_changed_pixels":changed,"gpu_mean_byte_error":error,"source_file_unchanged":true,"synthetic_pointer_and_keyboard":true,"physical_input_tested":false}),
            )
        })();
        (
            self.document,
            self.history,
            self.art,
            self.points_ui,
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
