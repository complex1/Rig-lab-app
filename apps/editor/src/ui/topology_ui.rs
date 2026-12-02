use super::*;
use kurbo::{ParamCurve, ParamCurveNearest};
pub(super) struct TopologyUi {
    pub insert: bool,
    pub edge: Option<Id>,
    pub split: f64,
    pub contour: Option<Id>,
    pub secondary: Option<(Id, Id)>,
    pub snap_anchors: bool,
    pub snap_target: Option<Id>,
    pub weld_tolerance: f64,
    pub repair_tolerance: f64,
    pub clear_animation: bool,
}
impl Default for TopologyUi {
    fn default() -> Self {
        Self {
            insert: false,
            edge: None,
            split: 0.5,
            contour: None,
            secondary: None,
            snap_anchors: false,
            snap_target: None,
            weld_tolerance: 1.,
            repair_tolerance: 0.01,
            clear_animation: false,
        }
    }
}
impl Lab {
    pub(super) fn topology_edge_hit(
        &self,
        to_screen: &impl Fn(Point) -> Pos2,
        pointer: Pos2,
    ) -> Option<(Id, f64)> {
        let node = self.selected?;
        if !self.document.effective_visible(node)
            || !crate::drawing::exposed(&self.document, node, self.frame as u32)
        {
            return None;
        }
        let g = node_geometry(&self.document, node).ok()?;
        let world = self.document.world_transform(node).ok()?;
        let screen = |id| {
            let p = to_screen(world * point(g.points[&id].position));
            Point::new(p.x as f64, p.y as f64)
        };
        topology_edges(g)
            .into_iter()
            .filter_map(|e| {
                let seg = if let Some([a, b]) = e.handles {
                    kurbo::PathSeg::Cubic(kurbo::CubicBez::new(
                        screen(e.from),
                        screen(a),
                        screen(b),
                        screen(e.to),
                    ))
                } else {
                    kurbo::PathSeg::Line(kurbo::Line::new(screen(e.from), screen(e.to)))
                };
                let nearest = seg.nearest(Point::new(pointer.x as f64, pointer.y as f64), 0.1);
                (nearest.distance_sq <= 100. && nearest.t > 0.001 && nearest.t < 0.999).then_some((
                    e.segment,
                    nearest.t,
                    nearest.distance_sq,
                ))
            })
            .min_by(|a, b| a.2.total_cmp(&b.2))
            .map(|(s, t, _)| (s, t))
    }
    pub(super) fn select_topology_contour(&mut self, point: Id) {
        if let Some(node) = self.selected
            && let Ok(g) = node_geometry(&self.document, node)
            && let Some(edge) = topology_edges(g).into_iter().find(|e| {
                e.from == point || e.to == point || e.handles.is_some_and(|h| h.contains(&point))
            })
        {
            self.points_ui.topology.contour = Some(edge.contour);
            self.points_ui.topology.edge = Some(edge.segment);
            self.points_ui.topology.split = 0.5;
        }
    }
    pub(super) fn delete_topology_point(&mut self) {
        if let Some((node, point)) = self
            .selected_point
            .filter(|(n, _)| Some(*n) == self.selected)
        {
            if self.document.root.find(node).is_some() {
                self.apply_topology(TopologyOp::Delete { point });
            }
        } else {
            self.message =
                "Select an anchor or handle to delete it. Whole layers are deleted in Layers."
                    .into();
        }
    }
    pub(super) fn apply_topology(&mut self, operation: TopologyOp) -> bool {
        if !self.setup {
            self.message = "Switch to Setup to edit source topology.".into();
            return false;
        }
        if !self.art.draft.is_empty() {
            self.message = "Finish or cancel the pending drawing before changing topology.".into();
            return false;
        }
        let Some(node) = self.selected else {
            return false;
        };
        if let Some(reason) = crate::drawing::point_problem(&self.document, node) {
            self.message = reason;
            return false;
        }
        if !crate::drawing::exposed(&self.document, node, self.frame as u32) {
            self.message = "Choose an exposed drawing cell first.".into();
            return false;
        }
        let old = node_geometry(&self.document, node).unwrap().clone();
        if matches!(operation, TopologyOp::Repair { .. })
            && topology_change(&old, &self.document.ids, operation.clone())
                .is_ok_and(|c| c.geometry == old)
        {
            self.message = "No collapsed edges or seams to repair · history unchanged".into();
            return true;
        }
        let undo = self.history.undo_len();
        let label = match operation {
            TopologyOp::Split { .. } => "Insert anchor",
            TopologyOp::Delete { .. } => "Delete point",
            TopologyOp::Join { .. } => "Join endpoints",
            TopologyOp::Weld { .. } => "Weld anchors",
            TopologyOp::SetClosed { closed: true, .. } => "Close contour",
            TopologyOp::SetClosed { .. } => "Open contour",
            TopologyOp::Repair { .. } => "Repair contours",
        };
        self.cancel_point_gesture();
        self.history.commit();
        if !self.edit(
            label,
            TopologyEdit {
                node,
                operation,
                clear_point_animation: self.points_ui.topology.clear_animation,
            }
            .into(),
        ) {
            return false;
        }
        let Ok(g) = node_geometry(&self.document, node) else {
            return false;
        };
        if let Some(id) = g
            .points
            .iter()
            .find(|(id, p)| !old.points.contains_key(id) && p.role == PointRole::Anchor)
            .map(|(id, _)| *id)
        {
            self.selected_point = Some((node, id));
        }
        if self
            .selected_point
            .is_some_and(|(n, p)| n != node || !g.points.contains_key(&p))
        {
            self.selected_point = None;
        }
        if self
            .points_ui
            .topology
            .secondary
            .is_some_and(|(n, p)| n != node || !g.points.contains_key(&p))
        {
            self.points_ui.topology.secondary = None;
        }
        self.points_ui.topology.edge = None;
        self.points_ui.topology.contour = None;
        self.points_ui.topology.snap_target = None;
        self.points_ui.topology.clear_animation = false;
        self.message = if self.history.undo_len() == undo {
            "Topology unchanged · history unchanged".into()
        } else {
            format!("{label} · linked geometry updated · one undo step")
        };
        true
    }
    pub(super) fn topology_inspector(&mut self, ui: &mut egui::Ui, node: Id) {
        let Ok(g) = node_geometry(&self.document, node).cloned() else {
            return;
        };
        design::section(ui, "Fill & topology");
        let edges = topology_edges(&g);
        if self
            .points_ui
            .topology
            .contour
            .is_none_or(|id| !g.contours.iter().any(|c| c.id == id))
        {
            self.points_ui.topology.contour = g.contours.first().map(|c| c.id);
        }
        egui::ComboBox::from_id_salt("topology-contour")
            .selected_text(
                self.points_ui
                    .topology
                    .contour
                    .and_then(|id| g.contours.iter().position(|c| c.id == id))
                    .map_or("No contours".into(), |i| format!("Contour {}", i + 1)),
            )
            .show_ui(ui, |ui| {
                for (i, c) in g.contours.iter().enumerate() {
                    let closed = c
                        .segments
                        .last()
                        .is_some_and(|s| matches!(s.kind, SegmentKind::Close));
                    ui.selectable_value(
                        &mut self.points_ui.topology.contour,
                        Some(c.id),
                        format!(
                            "Contour {} · {}",
                            i + 1,
                            if closed { "closed" } else { "open" }
                        ),
                    );
                }
            });
        let edge = self
            .points_ui
            .topology
            .edge
            .filter(|id| edges.iter().any(|e| e.segment == *id));
        let mut t = self.points_ui.topology.split * 100.;
        if design::slider(ui, "Split position", &mut t, 0.1..=99.9, "%").changed() {
            self.points_ui.topology.split = t / 100.;
        }
        ui.horizontal_wrapped(|ui| {
            if ui
                .add_enabled(edge.is_some(), egui::Button::new("Insert anchor"))
                .clicked()
            {
                self.apply_topology(TopologyOp::Split {
                    segment: edge.unwrap(),
                    t: self.points_ui.topology.split,
                });
            }
            if ui
                .add_enabled(
                    self.selected_point.is_some(),
                    egui::Button::new("Delete point"),
                )
                .clicked()
            {
                self.delete_topology_point();
            }
            if let Some(c) = self
                .points_ui
                .topology
                .contour
                .and_then(|id| g.contours.iter().find(|c| c.id == id))
            {
                let closed = c
                    .segments
                    .last()
                    .is_some_and(|s| matches!(s.kind, SegmentKind::Close));
                if ui
                    .button(if closed {
                        "Open contour"
                    } else {
                        "Close contour"
                    })
                    .clicked()
                {
                    self.apply_topology(TopologyOp::SetClosed {
                        contour: c.id,
                        closed: !closed,
                    });
                }
            }
        });
        design::hint(
            ui,
            "Click an edge to inspect its split. Insert anchor mode adds on click. Delete joins surviving neighbors with a straight edge; deleting a handle straightens its segment.",
        );
        design::advanced(
            ui,
            "topology-join",
            "Join, weld & repair",
            format!(
                "{} second anchor",
                if self.points_ui.topology.secondary.is_some() {
                    "1"
                } else {
                    "No"
                }
            ),
            |ui| {
                design::hint(
                    ui,
                    "Select an anchor, then Cmd-click a second. Join connects open endpoints. Weld shares the first anchor identity within the chosen tolerance; coincident open ends are joined.",
                );
                let pair = self.selected_point.filter(|(n, _)| *n == node).zip(
                    self.points_ui
                        .topology
                        .secondary
                        .filter(|(n, _)| *n == node),
                );
                if let Some(((_, a), (_, b))) = pair {
                    design::summary(ui, format!("First #{a} · second #{b}"));
                }
                design::number(
                    ui,
                    "Weld tolerance",
                    &mut self.points_ui.topology.weld_tolerance,
                    " px",
                    0.000001..=100.,
                    0.1,
                );
                ui.horizontal_wrapped(|ui| {
                    if ui
                        .add_enabled(pair.is_some(), egui::Button::new("Join endpoints"))
                        .clicked()
                    {
                        let ((_, first), (_, second)) = pair.unwrap();
                        self.apply_topology(TopologyOp::Join { first, second });
                    }
                    if ui
                        .add_enabled(pair.is_some(), egui::Button::new("Weld anchors"))
                        .clicked()
                    {
                        let ((_, first), (_, second)) = pair.unwrap();
                        self.apply_topology(TopologyOp::Weld {
                            first,
                            second,
                            tolerance: self.points_ui.topology.weld_tolerance,
                        });
                    }
                });
                design::number(
                    ui,
                    "Repair tolerance",
                    &mut self.points_ui.topology.repair_tolerance,
                    " px",
                    0.000001..=20.,
                    0.01,
                );
                if ui.button("Repair collapsed edges & seams").clicked() {
                    self.apply_topology(TopologyOp::Repair {
                        tolerance: self.points_ui.topology.repair_tolerance,
                    });
                }
            },
        );
        if let Ok(impact) = topology_impact(&self.document, node) {
            let dependent = impact.point_tracks + impact.action_point_tracks + impact.correctives;
            design::advanced(
                ui,
                "topology-dependencies",
                "Shared geometry & animation",
                format!(
                    "{} shapes · {} clips · {} point dependencies",
                    impact.shapes.len(),
                    impact.clips.len(),
                    dependent
                ),
                |ui| {
                    design::summary(
                        ui,
                        format!(
                            "{} point tracks · {} action tracks · {} correctives · {} weighted bindings",
                            impact.point_tracks,
                            impact.action_point_tracks,
                            impact.correctives,
                            impact.weighted_bindings
                        ),
                    );
                    design::hint(
                        ui,
                        "Edits affect all linked shapes and clipping users. Identical shared edges split together, including reversed edges. Weights are interpolated for inserted controls; rigid binding and other animation stay.",
                    );
                    if dependent > 0 {
                        ui.checkbox(
                            &mut self.points_ui.topology.clear_animation,
                            "Remove point tracks/correctives and empty actions/clips",
                        );
                        design::hint(
                            ui,
                            "Topology edits are blocked until this cleanup is selected. Undo restores the removed data. Duplicate independent artwork if linked copies should keep different topology.",
                        );
                    }
                },
            );
        }
    }
    pub(super) fn draw_topology_feedback(
        &self,
        painter: &egui::Painter,
        to_screen: &impl Fn(Point) -> Pos2,
        g: &Geometry,
        world: Affine,
    ) {
        if let Some(edge) = self
            .points_ui
            .topology
            .edge
            .and_then(|id| topology_edges(g).into_iter().find(|e| e.segment == id))
        {
            let curve = edge.path_segment(g, world);
            let points = (0..=40)
                .map(|i| to_screen(curve.eval(i as f64 / 40.)))
                .collect();
            painter.add(egui::Shape::line(points, Stroke::new(2., design::AMBER)));
            let split = to_screen(curve.eval(self.points_ui.topology.split));
            painter.circle_filled(split, 4., design::AMBER);
        }
        for id in [
            self.points_ui
                .topology
                .secondary
                .filter(|(n, _)| Some(*n) == self.selected)
                .map(|(_, p)| p),
            self.points_ui.topology.snap_target,
        ]
        .into_iter()
        .flatten()
        {
            if let Some(p) = g.points.get(&id) {
                painter.circle_stroke(
                    to_screen(world * point(p.position)),
                    12.,
                    Stroke::new(2., design::TEAL),
                );
            }
        }
    }
}
