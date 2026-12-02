use super::*;
use art_ui::DrawMode;

fn tick(
    lab: &mut Lab,
    ctx: &egui::Context,
    time: &mut f64,
    mut events: Vec<egui::Event>,
    modifiers: egui::Modifiers,
) -> Result<()> {
    *time += 0.05;
    events.insert(0, egui::Event::ModifiersChanged(modifiers));
    let mut result = Ok(());
    let _ = ctx.run_ui(
        egui::RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, Vec2::new(800., 600.))),
            time: Some(*time),
            events,
            ..Default::default()
        },
        |root| {
            lab.shortcuts(root.ctx());
            egui::CentralPanel::default().show(root, |ui| {
                let response = ui.allocate_rect(
                    Rect::from_min_size(Pos2::ZERO, Vec2::new(800., 600.)),
                    Sense::click_and_drag(),
                );
                if lab.tool == Tool::Drawing {
                    lab.drawing_input(ui, &response, |p| Point::new(p.x as f64, p.y as f64));
                } else {
                    let preview = EvaluatedFrame::base(
                        &lab.document,
                        lab.document.root.clone(),
                        lab.document.skeleton.pose.clone(),
                    );
                    result = lab
                        .point_input(
                            ui,
                            &response,
                            &preview,
                            |p| Point::new(p.x as f64, p.y as f64),
                            |p| Pos2::new(p.x as f32, p.y as f32),
                        )
                        .map(|_| ());
                }
            });
        },
    );
    result
}
fn button(position: Pos2, pressed: bool, modifiers: egui::Modifiers) -> egui::Event {
    egui::Event::PointerButton {
        pos: position,
        button: egui::PointerButton::Primary,
        pressed,
        modifiers,
    }
}
fn click(lab: &mut Lab, ctx: &egui::Context, time: &mut f64, p: Pos2) -> Result<()> {
    tick(
        lab,
        ctx,
        time,
        vec![
            egui::Event::PointerMoved(p),
            button(p, true, egui::Modifiers::NONE),
        ],
        egui::Modifiers::NONE,
    )?;
    tick(
        lab,
        ctx,
        time,
        vec![button(p, false, egui::Modifiers::NONE)],
        egui::Modifiers::NONE,
    )?;
    // Avoid classifying independent intentional clicks as double-clicks.
    *time += 0.6;
    Ok(())
}
fn key(lab: &mut Lab, ctx: &egui::Context, time: &mut f64, key: egui::Key) -> Result<()> {
    for pressed in [true, false] {
        tick(
            lab,
            ctx,
            time,
            vec![egui::Event::Key {
                key,
                physical_key: None,
                pressed,
                repeat: false,
                modifiers: egui::Modifiers::NONE,
            }],
            egui::Modifiers::NONE,
        )?;
    }
    Ok(())
}
fn drag_start(
    lab: &mut Lab,
    ctx: &egui::Context,
    time: &mut f64,
    start: Pos2,
    end: Pos2,
    modifiers: egui::Modifiers,
) -> Result<()> {
    tick(
        lab,
        ctx,
        time,
        vec![
            egui::Event::PointerMoved(start),
            button(start, true, modifiers),
        ],
        modifiers,
    )?;
    tick(
        lab,
        ctx,
        time,
        vec![egui::Event::PointerMoved(end)],
        modifiers,
    )
}
fn release(
    lab: &mut Lab,
    ctx: &egui::Context,
    time: &mut f64,
    end: Pos2,
    modifiers: egui::Modifiers,
) -> Result<()> {
    tick(
        lab,
        ctx,
        time,
        vec![button(end, false, modifiers)],
        modifiers,
    )?;
    *time += 0.6;
    Ok(())
}
fn node_named(d: &Document, name: &str) -> Id {
    let mut id = 0;
    d.root.visit(0, &mut |n, _| {
        if n.name == name || n.source_id == name {
            id = n.id;
        }
    });
    assert_ne!(id, 0);
    id
}
fn geometry(d: &Document, node: Id) -> &Geometry {
    let Content::Path { geometry, .. } = d.root.find(node).unwrap().content else {
        unreachable!()
    };
    &d.geometries[&geometry]
}

impl Lab {
    pub(crate) fn audit_drawing(&mut self) -> Result<serde_json::Value> {
        let original = (
            self.document.clone(),
            std::mem::take(&mut self.history),
            std::mem::take(&mut self.art),
            std::mem::take(&mut self.points_ui),
            std::mem::take(&mut self.timeline_ui),
            self.workspace.prefs.clone(),
            self.selected,
            self.selected_point,
            self.setup,
            self.frame,
            self.tool,
            self.rig_tab,
            self.playing,
            self.message.clone(),
            std::mem::take(&mut self.selected_keys),
            self.active_track,
        );
        let result = (|| -> Result<serde_json::Value> {
            let source = crate::drawing::learning_document()?;
            let package = self
                .smoke_path
                .as_ref()
                .context("Drawing audit requires a smoke path")?
                .with_extension("drawing.riglab");
            ensure!(
                !package.exists(),
                "Practice path already exists; use a new smoke path"
            );
            project_io::save(&package, &source)?;
            let source_bytes = std::fs::read(&package)?;
            let mut cases = Vec::new();
            let mut passed =
                |name: &str| cases.push(serde_json::json!({"case":name,"passed":true}));
            self.document = source.clone();
            self.history = History::default();
            self.setup = true;
            self.frame = 0.;
            self.rig_tab = false;
            self.playing = false;
            self.tool = Tool::Drawing;
            self.art.target = Some(source.root.id);
            self.art.mode = DrawMode::Pen;
            self.art.smooth = false;
            let ctx = egui::Context::default();
            let mut time = 0.;
            tick(self, &ctx, &mut time, vec![], egui::Modifiers::NONE)?;
            for p in [(180., 150.), (260., 190.), (240., 260.)] {
                click(self, &ctx, &mut time, Pos2::new(p.0, p.1))?;
            }
            ensure!(
                self.art.draft.len() == 3 && self.document == source && !self.history.is_dirty(),
                "Pen preview modified artwork"
            );
            passed("pen-clicks-create-only-a-pending-draft");
            key(self, &ctx, &mut time, egui::Key::Backspace)?;
            ensure!(
                self.art.draft.len() == 2 && self.document == source,
                "Backspace deleted artwork"
            );
            passed("backspace-removes-draft-point-and-preserves-layer");
            key(self, &ctx, &mut time, egui::Key::Enter)?;
            ensure!(
                self.art.draft.is_empty() && self.history.undo_len() == 1,
                "Pen finish was not one command"
            );
            let drawn = self.document.clone();
            self.undo(false);
            let mut undone = self.document.clone();
            // Structural undo deliberately retains the monotonic ID allocator.
            undone.ids = source.ids.clone();
            ensure!(undone == source, "Pen undo changed original artwork");
            self.undo(true);
            ensure!(self.document == drawn, "Pen redo changed IDs");
            passed("enter-finishes-one-command-with-exact-undo-redo");

            self.document = source.clone();
            self.history = History::default();
            self.tool = Tool::Drawing;
            click(self, &ctx, &mut time, Pos2::new(120., 120.))?;
            key(self, &ctx, &mut time, egui::Key::Escape)?;
            ensure!(
                self.art.draft.is_empty()
                    && self.art.context.is_none()
                    && self.tool == Tool::Drawing
                    && self.document == source,
                "Escape changed artwork or tool"
            );
            passed("escape-cancels-draft-and-keeps-drawing-tool");
            self.art.closed = true;
            for p in [(100., 100.), (200., 100.)] {
                click(self, &ctx, &mut time, Pos2::new(p.0, p.1))?;
            }
            ensure!(
                !self.finish_drawing() && self.art.draft.len() == 2 && self.document == source,
                "Incomplete closed draft was lost"
            );
            self.cancel_drawing();
            self.art.closed = false;
            passed("invalid-finish-retains-draft-without-edit");

            for p in [(100., 100.), (200., 100.), (180., 180.), (100., 100.)] {
                click(self, &ctx, &mut time, Pos2::new(p.0, p.1))?;
            }
            let id = self.selected.unwrap();
            ensure!(
                geometry(&self.document, id).contours[0]
                    .segments
                    .iter()
                    .any(|s| matches!(s.kind, SegmentKind::Close)),
                "First point click did not close path"
            );
            passed("click-first-anchor-closes-and-finishes-pen-path");

            self.document = source.clone();
            self.history = History::default();
            self.art.mode = DrawMode::Ellipse;
            let modifiers = egui::Modifiers {
                shift: true,
                alt: true,
                ..Default::default()
            };
            drag_start(
                self,
                &ctx,
                &mut time,
                Pos2::new(300., 250.),
                Pos2::new(340., 270.),
                modifiers,
            )?;
            ensure!(self.document == source, "Shape preview authored geometry");
            release(self, &ctx, &mut time, Pos2::new(340., 270.), modifiers)?;
            let bounds = geometry(&self.document, self.selected.unwrap())
                .path()?
                .bounding_box();
            ensure!(
                (bounds.width() - 80.).abs() < 0.01
                    && (bounds.height() - 80.).abs() < 0.01
                    && (bounds.center() - Point::new(300., 250.)).hypot() < 0.01,
                "Shape constraints failed"
            );
            passed("ellipse-shift-and-alt-create-centered-circle");

            self.document = source.clone();
            self.history = History::default();
            self.art = Default::default();
            self.art.mode = DrawMode::Pen;
            self.art.target = Some(source.root.id);
            ensure!(self.start_drawing([100., 100.]), "Draft did not start");
            self.art.draft.push([150., 150.]);
            self.edit(
                "Lock destination",
                Edit::SetLocked {
                    node: source.root.id,
                    locked: true,
                },
            );
            let locked = self.document.clone();
            ensure!(
                !self.finish_drawing() && self.art.draft.len() == 2 && self.document == locked,
                "Locked finish discarded draft"
            );
            self.edit(
                "Unlock destination",
                Edit::SetLocked {
                    node: source.root.id,
                    locked: false,
                },
            );
            ensure!(
                self.finish_drawing(),
                "Retained draft could not be finished"
            );
            passed("locked-destination-retains-draft-for-retry");

            self.document = source.clone();
            self.history = History::default();
            self.art = Default::default();
            self.art.mode = DrawMode::Pen;
            let drawing = *source.artwork.drawings.keys().next().unwrap();
            self.art.drawing = Some(drawing);
            self.frame = 6.;
            let cell = source.artwork.drawings[&drawing]
                .sample(FrameTime::frame(6))
                .unwrap();
            ensure!(
                self.start_drawing([100., 100.]),
                "Held-cell draft did not start"
            );
            self.art.draft.push([150., 150.]);
            self.frame = 18.;
            self.art.fill_rgba = [1., 0., 0., 1.];
            ensure!(
                self.finish_drawing()
                    && self.document.parent_of(self.selected.unwrap()).unwrap().0 == cell,
                "Frame change redirected draft"
            );
            ensure!(
                source.artwork.drawings[&drawing].exposures
                    == self.document.artwork.drawings[&drawing].exposures,
                "Drawing created exposures"
            );
            passed("pending-path-keeps-source-cell-across-frame-changes");
            let created = self.selected.unwrap();
            let inactive = source.artwork.drawings[&drawing]
                .sample(FrameTime::frame(18))
                .unwrap();
            self.art.drawing = None;
            self.art.target = Some(cell);
            ensure!(
                !self.start_drawing([100., 100.]) && self.art.draft.is_empty(),
                "Inactive cell accepted new drawing"
            );
            self.tool = Tool::Points;
            self.selected = Some(created);
            ensure!(
                self.point_preview_document().is_none(),
                "Inactive cell has an edit preview"
            );
            ensure!(
                !crate::drawing::exposed(&self.document, created, 18)
                    && crate::drawing::exposed(&self.document, inactive, 18),
                "Exposure edit scope is wrong"
            );
            self.tool = Tool::Drawing;
            self.art.drawing = Some(drawing);
            passed("inactive-cell-cannot-receive-new-drawing");
            self.frame = 30.;
            let before = self.document.clone();
            ensure!(
                !self.start_drawing([100., 100.])
                    && self.document == before
                    && self.art.draft.is_empty(),
                "Blank exposure accepted a stroke"
            );
            passed("blank-exposure-blocks-drawing-before-gesture");
            self.frame = 6.;
            self.new_drawing_cell(true);
            let copy = self.art.target.unwrap();
            ensure!(copy != cell, "Cell was not duplicated");
            let old_child = self.document.root.find(cell).unwrap().children()?[0].id;
            let new_child = self.document.root.find(copy).unwrap().children()?[0].id;
            ensure!(
                geometry(&self.document, old_child).id != geometry(&self.document, new_child).id,
                "Duplicate shares geometry"
            );
            passed("duplicate-held-cell-creates-independent-geometry");

            self.document = source.clone();
            self.history = History::default();
            self.setup = true;
            self.frame = 0.;
            self.tool = Tool::Points;
            self.art = Default::default();
            let ribbon = node_named(&source, "Ribbon");
            self.selected = Some(ribbon);
            self.points_ui = Default::default();
            let g = geometry(&source, ribbon).clone();
            let anchor = g.contours[0].start;
            let p = g.points[&anchor].position;
            let start = Pos2::new(p[0] as f32 + 2., p[1] as f32 + 1.);
            let end = start + Vec2::new(30., 20.);
            click(self, &ctx, &mut time, start)?;
            ensure!(
                self.selected_point == Some((ribbon, anchor))
                    && self.document == source
                    && !self.history.is_dirty(),
                "Point click authored edits"
            );
            passed("point-click-selects-without-edit");
            drag_start(self, &ctx, &mut time, start, end, egui::Modifiers::NONE)?;
            ensure!(
                self.document == source
                    && !self.history.is_dirty()
                    && self.point_preview_document().is_some_and(|d| d != source),
                "Point preview leaked to project"
            );
            ensure!(
                project_io::load(&package)?.document == source,
                "Practice source changed during gesture"
            );
            passed("point-preview-stays-outside-authored-project");
            release(self, &ctx, &mut time, end, egui::Modifiers::NONE)?;
            let moved = self.document.clone();
            ensure!(
                self.history.undo_len() == 1,
                "Point drag made multiple commands"
            );
            for (id, to) in g.move_targets(anchor, [p[0] + 30., p[1] + 20.], true)? {
                ensure!(
                    geometry(&self.document, ribbon).points[&id].position == to,
                    "Anchor did not move attached handle"
                );
            }
            ensure!(
                geometry(&self.document, ribbon).contours == g.contours,
                "Point edit changed topology IDs"
            );
            self.undo(false);
            ensure!(self.document == source, "Point undo mismatch");
            self.undo(true);
            ensure!(self.document == moved, "Point redo mismatch");
            passed("anchor-drag-follows-handles-with-stable-ids-and-one-undo");

            self.document = source.clone();
            self.history = History::default();
            self.selected = Some(ribbon);
            self.tool = Tool::Points;
            drag_start(self, &ctx, &mut time, start, end, egui::Modifiers::NONE)?;
            key(self, &ctx, &mut time, egui::Key::Escape)?;
            release(self, &ctx, &mut time, end, egui::Modifiers::NONE)?;
            ensure!(
                self.document == source && !self.history.is_dirty() && self.tool == Tool::Points,
                "Escape committed point preview"
            );
            passed("escape-cancels-point-preview-and-keeps-tool");
            drag_start(self, &ctx, &mut time, start, end, egui::Modifiers::NONE)?;
            tick(
                self,
                &ctx,
                &mut time,
                vec![egui::Event::PointerMoved(start)],
                egui::Modifiers::NONE,
            )?;
            release(self, &ctx, &mut time, start, egui::Modifiers::NONE)?;
            ensure!(
                self.document == source && self.history.undo_len() == 0,
                "Return to start created edit"
            );
            passed("point-drag-return-to-offset-pickup-is-no-op");
            let alt = egui::Modifiers {
                alt: true,
                ..Default::default()
            };
            drag_start(self, &ctx, &mut time, start, end, alt)?;
            release(self, &ctx, &mut time, end, alt)?;
            for (a, h) in crate::drawing::handle_links(&g) {
                if a == anchor {
                    ensure!(
                        geometry(&self.document, ribbon).points[&h] == g.points[&h],
                        "Alt moved attached handles"
                    );
                }
            }
            passed("alt-anchor-drag-leaves-handles-in-place");

            self.document = source.clone();
            self.history = History::default();
            self.points_ui.snap = true;
            let shift = egui::Modifiers {
                shift: true,
                ..Default::default()
            };
            drag_start(
                self,
                &ctx,
                &mut time,
                start,
                start + Vec2::new(17., 8.),
                shift,
            )?;
            release(self, &ctx, &mut time, start + Vec2::new(17., 8.), shift)?;
            ensure!(
                geometry(&self.document, ribbon).points[&anchor].position == [p[0] + 20., p[1]],
                "Shift or relative snap failed"
            );
            passed("shift-axis-and-relative-grid-snapping");

            self.document = source.clone();
            self.history = History::default();
            self.points_ui = Default::default();
            let (owner, handle) = crate::drawing::handle_links(&g)[0];
            let hp = g.points[&handle].position;
            let hstart = Pos2::new(hp[0] as f32, hp[1] as f32);
            let hend = hstart + Vec2::new(-20., 15.);
            drag_start(self, &ctx, &mut time, hstart, hend, egui::Modifiers::NONE)?;
            release(self, &ctx, &mut time, hend, egui::Modifiers::NONE)?;
            ensure!(
                geometry(&self.document, ribbon).points[&owner] == g.points[&owner]
                    && geometry(&self.document, ribbon).points[&handle] != g.points[&handle],
                "Handle moved its anchor"
            );
            passed("handle-drag-edits-handle-without-moving-anchor");

            self.document = source.clone();
            self.history = History::default();
            let parent = self.document.parent_of(ribbon).unwrap().0;
            self.edit(
                "Lock parent",
                Edit::SetLocked {
                    node: parent,
                    locked: true,
                },
            );
            let before = self.document.clone();
            let count = self.history.undo_len();
            drag_start(self, &ctx, &mut time, start, end, egui::Modifiers::NONE)?;
            release(self, &ctx, &mut time, end, egui::Modifiers::NONE)?;
            ensure!(
                self.document == before && self.history.undo_len() == count,
                "Locked ancestry accepted point edit"
            );
            passed("inherited-lock-prevents-point-drag");
            self.document = source.clone();
            self.history = History::default();
            self.selected = Some(ribbon);
            self.selected_point = None;
            self.tool = Tool::Points;
            key(self, &ctx, &mut time, egui::Key::Delete)?;
            ensure!(
                self.document == source && self.history.undo_len() == 0,
                "Point Delete removed the whole layer"
            );
            passed("point-delete-with-no-point-does-not-delete-layer");

            self.edit(
                "Linked copy",
                Edit::DuplicateLayer {
                    node: ribbon,
                    linked_geometry: true,
                },
            );
            let alias = self
                .document
                .root
                .find(parent)
                .unwrap()
                .children()?
                .iter()
                .find(|n| {
                    n.id != ribbon
                        && matches!(n.content, Content::Path { geometry, .. } if geometry == g.id)
                })
                .context("Linked copy missing")?
                .id;
            self.edit(
                "Lock copy",
                Edit::SetLocked {
                    node: alias,
                    locked: true,
                },
            );
            let before = self.document.clone();
            let count = self.history.undo_len();
            drag_start(self, &ctx, &mut time, start, end, egui::Modifiers::NONE)?;
            release(self, &ctx, &mut time, end, egui::Modifiers::NONE)?;
            ensure!(
                self.document == before && self.history.undo_len() == count,
                "Locked linked copy changed through point drag"
            );
            passed("locked-linked-copy-blocks-shared-geometry-edit");

            self.document = source.clone();
            self.history = History::default();
            self.selected = Some(ribbon);
            self.points_ui = Default::default();
            self.points_ui.show_handles = false;
            click(self, &ctx, &mut time, hstart)?;
            ensure!(
                self.selected_point.is_none() && self.document == source,
                "Hidden handle remained hittable"
            );
            passed("hidden-handles-do-not-intercept-point-picking");

            self.tool = Tool::Drawing;
            self.art = Default::default();
            self.art.mode = DrawMode::Pencil;
            self.art.target = Some(source.root.id);
            drag_start(
                self,
                &ctx,
                &mut time,
                Pos2::new(120., 120.),
                Pos2::new(180., 150.),
                egui::Modifiers::NONE,
            )?;
            tick(
                self,
                &ctx,
                &mut time,
                vec![egui::Event::PointerMoved(Pos2::new(181., 151.))],
                egui::Modifiers::NONE,
            )?;
            release(
                self,
                &ctx,
                &mut time,
                Pos2::new(181., 151.),
                egui::Modifiers::NONE,
            )?;
            ensure!(
                self.history.undo_len() == 1
                    && geometry(&self.document, self.selected.unwrap())
                        .points
                        .values()
                        .any(|p| p.role == PointRole::Anchor && p.position == [181., 151.]),
                "Pencil dropped its final endpoint"
            );
            passed("pencil-release-includes-final-endpoint-in-one-command");

            self.document = source.clone();
            self.history = History::default();
            self.art = Default::default();
            self.art.mode = DrawMode::Pen;
            self.art.target = Some(source.root.id);
            self.art.fill = true;
            let fill = Paint::Solid(self.art.fill_rgba);
            ensure!(
                self.start_drawing([100., 100.]),
                "Paint draft did not start"
            );
            self.art.draft.push([150., 150.]);
            self.navigate(
                workspace::Workspace::Animate,
                workspace::Page::Properties,
                true,
            );
            ensure!(
                self.art.draft.len() == 2 && self.document == source,
                "Navigation lost draft"
            );
            self.art.fill_rgba = [1., 0., 0., 1.];
            self.choose_tool(Tool::Drawing);
            ensure!(self.finish_drawing(), "Resumed path failed");
            let Content::Path { fill: actual, .. } = &self
                .document
                .root
                .find(self.selected.unwrap())
                .unwrap()
                .content
            else {
                unreachable!()
            };
            ensure!(actual == &Some(fill), "Navigation changed draft paints");
            passed("workspace-navigation-preserves-pending-path-and-paints");

            self.document = source.clone();
            self.history = History::default();
            self.setup = true;
            self.art = Default::default();
            self.art.mode = DrawMode::Pen;
            self.art.target = Some(parent);
            ensure!(
                self.start_drawing([100., 100.]),
                "Transform draft did not start"
            );
            self.art.draft.push([150., 150.]);
            self.edit(
                "Move parent",
                Edit::SetTransform {
                    node: parent,
                    transform: Affine::translate((20., 0.)).as_coeffs(),
                },
            );
            let before = self.document.clone();
            ensure!(
                !self.finish_drawing() && self.art.draft.len() == 2 && self.document == before,
                "Changed destination silently redirected path"
            );
            self.cancel_drawing();
            passed("changed-destination-transform-retains-draft-without-edit");
            self.document = source.clone();
            self.history = History::default();
            self.selected = Some(ribbon);
            self.setup = true;
            self.tool = Tool::Points;
            let channel = Channel::LayerPosition(ribbon);
            ensure!(
                self.edit(
                    "Focus test key",
                    Edit::SetAnimationKey {
                        target: channel.clone(),
                        frame: 0,
                        value: AnimValue::Vector([0., 0.]),
                        interpolation: Interpolation::Linear
                    }
                ),
                "Focus key failed"
            );
            let track = self.document.animation.track(&channel).unwrap();
            self.selected_keys = std::collections::BTreeSet::from([track.keys[0].id]);
            self.active_track = Some(track.id);
            self.timeline_ui.focused = true;
            key(self, &ctx, &mut time, egui::Key::Delete)?;
            ensure!(
                self.selected_keys.is_empty()
                    && self
                        .document
                        .animation
                        .track(&channel)
                        .is_none_or(|t| t.keys.is_empty())
                    && self.document.root == source.root
                    && self.document.geometries == source.geometries,
                "Point tool intercepted timeline Delete"
            );
            let before = self.document.clone();
            key(self, &ctx, &mut time, egui::Key::Delete)?;
            ensure!(
                self.document == before,
                "Empty timeline selection deleted artwork"
            );
            passed("timeline-delete-owns-focus-even-with-point-tool-active");

            self.art = Default::default();
            self.art.target = Some(source.root.id);
            self.art.mode = DrawMode::Pen;
            self.tool = Tool::Drawing;
            ensure!(
                self.start_drawing([100., 100.]),
                "Focus draft did not start"
            );
            self.art.draft.push([160., 160.]);
            self.timeline_ui.focused = true;
            key(self, &ctx, &mut time, egui::Key::Backspace)?;
            ensure!(
                self.art.draft.len() == 2,
                "Timeline Backspace modified drawing draft"
            );
            self.choose_tool(Tool::Drawing);
            key(self, &ctx, &mut time, egui::Key::Backspace)?;
            ensure!(
                !self.timeline_ui.focused && self.art.draft.len() == 1,
                "Drawing tool did not reclaim keyboard focus"
            );
            self.cancel_drawing();
            passed("drawing-draft-backspace-follows-timeline-versus-canvas-focus");

            ensure!(
                std::fs::read(&package)? == source_bytes,
                "Audit rewrote practice file"
            );
            Ok(
                serde_json::json!({"version":env!("CARGO_PKG_VERSION"),"schema":source.version,"cases":cases,"practice_project":package,"synthetic_pointer_and_keyboard":true,"physical_input_tested":false,"source_file_unchanged":true}),
            )
        })();
        (
            self.document,
            self.history,
            self.art,
            self.points_ui,
            self.timeline_ui,
            self.workspace.prefs,
            self.selected,
            self.selected_point,
            self.setup,
            self.frame,
            self.tool,
            self.rig_tab,
            self.playing,
            self.message,
            self.selected_keys,
            self.active_track,
        ) = original;
        self.workspace_flags();
        self.refresh_pose();
        result
    }
}
