use super::*;
use crate::drawing;

struct Gesture {
    node: Id,
    point: Id,
    source: Geometry,
    world: Affine,
    pointer_start: Point,
    to: [f64; 2],
    follow: bool,
}
pub(super) struct PointsUi {
    pub(super) topology: super::topology_ui::TopologyUi,
    pub show_handles: bool,
    pub show_ids: bool,
    pub follow: bool,
    pub snap: bool,
    pub grid: f64,
    gesture: Option<Gesture>,
    hover: Option<(Id, Id)>,
}
impl Default for PointsUi {
    fn default() -> Self {
        Self {
            topology: Default::default(),
            show_handles: true,
            show_ids: false,
            follow: true,
            snap: false,
            grid: 10.,
            gesture: None,
            hover: None,
        }
    }
}
impl Lab {
    pub(crate) fn configure_drawing(
        &mut self,
        mode: Option<&str>,
        point_index: Option<usize>,
    ) -> Result<()> {
        if let Some(mode) = mode {
            self.choose_tool(Tool::Drawing);
            self.art.mode = match mode {
                "text" => art_ui::DrawMode::Text,
                "fill" => art_ui::DrawMode::VectorFill,
                "bucket" => art_ui::DrawMode::RasterBucket,
                "raster" => art_ui::DrawMode::RasterPaint,
                "eraser" => art_ui::DrawMode::RasterErase,
                "brush" => art_ui::DrawMode::Brush,
                "pencil" => art_ui::DrawMode::Pencil,
                "pen" => art_ui::DrawMode::Pen,
                "rectangle" => art_ui::DrawMode::Rectangle,
                "ellipse" => art_ui::DrawMode::Ellipse,
                _ => anyhow::bail!(
                    "--draw-tool needs brush, raster, eraser, pencil, pen, rectangle, or ellipse"
                ),
            };
        }
        if let Some(index) = point_index {
            ensure!(
                self.tool == Tool::Points,
                "--point-index requires --tool points"
            );
            let node = self.selected.context("Select a vector shape first")?;
            let Content::Path { geometry, .. } = self
                .document
                .root
                .find(node)
                .context("Shape missing")?
                .content
            else {
                anyhow::bail!("Select a vector shape")
            };
            let id = *self.document.geometries[&geometry]
                .points
                .keys()
                .nth(index)
                .context("Point index is out of range")?;
            self.selected_point = Some((node, id));
            self.select_topology_contour(id);
        }
        Ok(())
    }
    fn point_reason(&self, node: Id) -> Option<String> {
        drawing::point_problem(&self.document, node).or_else(|| (!drawing::exposed(&self.document, node, self.frame as u32)).then(|| "This cell is not exposed at the current frame. Choose its exposure in Drawing → Exposures.".into()))
    }
    pub(super) fn cancel_point_gesture(&mut self) -> bool {
        self.points_ui.gesture.take().is_some()
    }
    pub(super) fn point_options(&mut self, ui: &mut egui::Ui) {
        ui.horizontal_wrapped(|ui| {
            ui.selectable_value(&mut self.points_ui.topology.insert, false, "Edit points");
            ui.selectable_value(&mut self.points_ui.topology.insert, true, "Insert anchor");
        });
        ui.horizontal_wrapped(|ui| {
            ui.checkbox(&mut self.points_ui.show_handles, "Handles");
            ui.checkbox(&mut self.points_ui.follow, "Move attached handles");
            ui.checkbox(&mut self.points_ui.topology.snap_anchors, "Anchor snap");
            ui.allocate_ui_with_layout(
                egui::vec2(160., ui.spacing().interact_size.y),
                egui::Layout::left_to_right(egui::Align::Center),
                |ui| {
                    ui.checkbox(&mut self.points_ui.snap, "Grid snap");
                    ui.add_enabled(
                        self.points_ui.snap,
                        egui::DragValue::new(&mut self.points_ui.grid)
                            .suffix(" px")
                            .range(0.1..=1000.)
                            .speed(0.5),
                    );
                },
            );
        });
    }
    pub(super) fn point_inspector(&mut self, ui: &mut egui::Ui) {
        if !self.desktop.enabled {
            design::section(ui, "Point editor");
            self.point_options(ui);
            ui.checkbox(&mut self.points_ui.show_ids, "Show point IDs");
            design::hint(
                ui,
                "Squares are anchors; circles are curve handles. Shift constrains to canvas X/Y. Alt leaves attached handles in place. Escape cancels a drag.",
            );
        }
        let Some(node) = self.selected else { return };
        if let Some(reason) = self.point_reason(node) {
            design::hint(ui, &reason);
            return;
        }
        let Some((n, id)) = self.selected_point.filter(|(n, _)| *n == node) else {
            if self.desktop.enabled {
                ui.collapsing("Topology", |ui| self.topology_inspector(ui, node));
            } else {
                self.topology_inspector(ui, node);
            }
            if !self.desktop.enabled {
                design::hint(
                    ui,
                    "Click a point to inspect its coordinates. Click another shape to edit its points.",
                );
            }
            return;
        };
        let Content::Path { geometry, .. } = self.document.root.find(n).unwrap().content else {
            return;
        };
        let Some(p) = self.document.geometries[&geometry].points.get(&id).cloned() else {
            return;
        };
        let links = drawing::handle_links(&self.document.geometries[&geometry]);
        let attached = links.iter().filter(|(a, h)| *a == id || *h == id).count();
        ui.label(format!(
            "{} #{id} · {attached} attached {}",
            if p.role == PointRole::Anchor {
                "Anchor"
            } else {
                "Handle"
            },
            if p.role == PointRole::Anchor {
                if attached == 1 { "handle" } else { "handles" }
            } else {
                "anchor"
            }
        ));
        ui.label(
            RichText::new("Position · shape local coordinates")
                .small()
                .color(MUTED),
        );
        let mut to = p.position;
        ui.horizontal_wrapped(|ui| {
            let x = ui.add(
                egui::DragValue::new(&mut to[0])
                    .prefix("X ")
                    .suffix(" px")
                    .range(-1_000_000. ..=1_000_000.)
                    .speed(0.2)
                    .max_decimals(3),
            );
            let y = ui.add(
                egui::DragValue::new(&mut to[1])
                    .prefix("Y ")
                    .suffix(" px")
                    .range(-1_000_000. ..=1_000_000.)
                    .speed(0.2)
                    .max_decimals(3),
            );
            if x.drag_started() || y.drag_started() || x.gained_focus() || y.gained_focus() {
                self.begin("Point coordinates");
            }
            if to != p.position {
                self.edit(
                    "Point coordinates",
                    Edit::MovePoint {
                        node,
                        point: id,
                        to,
                        follow_handles: self.points_ui.follow,
                    },
                );
            }
            if x.drag_stopped() || y.drag_stopped() || x.lost_focus() || y.lost_focus() {
                self.history.commit();
            }
        });
        if self.desktop.enabled {
            ui.collapsing("Topology", |ui| self.topology_inspector(ui, node));
        } else {
            self.topology_inspector(ui, node);
        }
    }
    fn point_hit(&self, to_screen: &impl Fn(Point) -> Pos2, pointer: Pos2) -> Option<(Id, Id)> {
        let node = self.selected?;
        if !self.document.effective_visible(node)
            || !drawing::exposed(&self.document, node, self.frame as u32)
        {
            return None;
        }
        let Content::Path { geometry, .. } = self.document.root.find(node)?.content else {
            return None;
        };
        let world = self.document.world_transform(node).ok()?;
        self.document.geometries[&geometry]
            .points
            .iter()
            .filter(|(_, p)| p.role == PointRole::Anchor || self.points_ui.show_handles)
            .map(|(id, p)| (*id, to_screen(world * point(p.position)).distance(pointer)))
            .filter(|(_, distance)| *distance <= 10.)
            .min_by(|a, b| a.1.total_cmp(&b.1))
            .map(|(id, _)| (node, id))
    }
    pub(super) fn point_input(
        &mut self,
        ui: &egui::Ui,
        response: &egui::Response,
        preview: &EvaluatedFrame,
        from_screen: impl Fn(Pos2) -> Point,
        to_screen: impl Fn(Point) -> Pos2,
    ) -> Result<bool> {
        if self.tool != Tool::Points || !self.setup {
            return Ok(false);
        }
        if let Some(node) = self.selected
            && !drawing::exposed(&self.document, node, self.frame as u32)
        {
            self.cancel_point_gesture();
            self.points_ui.hover = None;
        }
        self.points_ui.hover = response
            .hover_pos()
            .and_then(|p| self.point_hit(&to_screen, p));
        if response.hovered() {
            ui.ctx().set_cursor_icon(if self.points_ui.hover.is_some() {
                egui::CursorIcon::Grab
            } else {
                egui::CursorIcon::Crosshair
            });
        }
        let pan = ui.input(|i| {
            i.pointer.button_down(egui::PointerButton::Middle) || i.key_down(egui::Key::Space)
        });
        if pan {
            self.cancel_point_gesture();
            if response.dragged() {
                self.pan += ui.input(|i| i.pointer.delta());
            }
            return Ok(true);
        }
        if self.points_ui.topology.insert {
            let hit = response
                .hover_pos()
                .and_then(|p| self.topology_edge_hit(&to_screen, p));
            if let Some((segment, t)) = hit {
                self.points_ui.topology.edge = Some(segment);
                self.points_ui.topology.split = t;
            }
            if response.clicked()
                && let Some((segment, t)) = hit
            {
                self.apply_topology(TopologyOp::Split { segment, t });
            }
            return Ok(true);
        }
        if response.drag_started() && !ui.input(|i| i.modifiers.command) {
            let origin = ui
                .input(|i| i.pointer.press_origin())
                .unwrap_or(response.interact_pointer_pos().unwrap());
            if let Some((node, id)) = self.point_hit(&to_screen, origin) {
                self.selected_point = Some((node, id));
                if let Some(reason) = self.point_reason(node) {
                    self.message = reason;
                } else {
                    let Content::Path { geometry, .. } =
                        self.document.root.find(node).unwrap().content
                    else {
                        unreachable!()
                    };
                    let source = self.document.geometries[&geometry].clone();
                    let to = source.points[&id].position;
                    self.points_ui.gesture = Some(Gesture {
                        node,
                        point: id,
                        source,
                        world: self.document.world_transform(node)?,
                        pointer_start: from_screen(origin),
                        to,
                        follow: self.points_ui.follow,
                    });
                    self.history.commit();
                    self.playing = false;
                }
            }
        }
        if response.dragged()
            && let Some(pointer) = response.interact_pointer_pos()
            && let Some(g) = &mut self.points_ui.gesture
        {
            let modifiers = ui.input(|i| i.modifiers);
            let next = drawing::moved(
                g.world * point(g.source.points[&g.point].position),
                g.pointer_start,
                from_screen(pointer),
                modifiers.shift,
                self.points_ui.snap.then_some(self.points_ui.grid),
            );
            let mut local = g.world.inverse() * next;
            self.points_ui.topology.snap_target = None;
            if self.points_ui.topology.snap_anchors
                && g.source.points[&g.point].role == PointRole::Anchor
            {
                let target = g
                    .source
                    .points
                    .iter()
                    .filter(|(id, p)| **id != g.point && p.role == PointRole::Anchor)
                    .map(|(id, p)| {
                        (
                            *id,
                            p,
                            to_screen(g.world * point(p.position)).distance(pointer),
                        )
                    })
                    .filter(|(_, p, d)| {
                        *d <= 10.
                            && (!modifiers.shift || {
                                let origin = g.world * point(g.source.points[&g.point].position);
                                let candidate = g.world * point(p.position);
                                if (next.x - origin.x).abs() < 1e-7 {
                                    (candidate.x - origin.x).abs() < 1e-7
                                } else {
                                    (candidate.y - origin.y).abs() < 1e-7
                                }
                            })
                    })
                    .min_by(|a, b| a.2.total_cmp(&b.2));
                if let Some((id, p, _)) = target {
                    local = point(p.position);
                    self.points_ui.topology.snap_target = Some(id);
                }
            }
            g.to = [local.x, local.y];
            g.follow = self.points_ui.follow && !modifiers.alt;
            ui.ctx().set_cursor_icon(egui::CursorIcon::Grabbing);
        }
        if response.drag_stopped()
            && let Some(g) = self.points_ui.gesture.take()
        {
            if self.selected != Some(g.node)
                || self.document.geometries.get(&g.source.id) != Some(&g.source)
            {
                self.message = "Point drag cancelled because its shape changed.".into();
            } else if let Some(reason) = self.point_reason(g.node) {
                self.message = reason;
            } else if (point(g.to) - point(g.source.points[&g.point].position)).hypot() > 1e-8 {
                self.edit(
                    "Move point",
                    Edit::MovePoint {
                        node: g.node,
                        point: g.point,
                        to: g.to,
                        follow_handles: g.follow,
                    },
                );
            }
        }
        if response.clicked()
            && let Some(pointer) = response.interact_pointer_pos()
        {
            let hit = self.point_hit(&to_screen, pointer);
            if ui.input(|i| i.modifiers.command)
                && hit.is_some()
                && self.selected_point.is_some()
                && hit != self.selected_point
            {
                self.points_ui.topology.secondary = if self.points_ui.topology.secondary == hit {
                    None
                } else {
                    hit
                };
            } else if let Some(hit) = hit {
                self.selected_point = Some(hit);
                self.points_ui.topology.secondary = None;
                self.select_topology_contour(hit.1);
            } else if let Some((edge, t)) = self.topology_edge_hit(&to_screen, pointer) {
                self.points_ui.topology.edge = Some(edge);
                self.points_ui.topology.split = t;
                self.selected_point = None;
            } else {
                self.selected_point = None;
                self.points_ui.topology.secondary = None;
                self.points_ui.topology.edge = None;
                self.selected =
                    picking::hit_scene(&self.document, preview, from_screen(pointer), 3., true)?;
            }
        }
        Ok(true)
    }
    pub(super) fn point_preview_document(&self) -> Option<Document> {
        let g = self.points_ui.gesture.as_ref()?;
        if self.selected != Some(g.node)
            || self.tool != Tool::Points
            || !self.setup
            || self.document.geometries.get(&g.source.id) != Some(&g.source)
        {
            return None;
        }
        let mut document = self.document.clone();
        let geometry = document.geometries.get_mut(&g.source.id)?;
        for (id, to) in g.source.move_targets(g.point, g.to, g.follow).ok()? {
            geometry.points.get_mut(&id)?.position = to;
        }
        Some(document)
    }
    pub(super) fn draw_point_feedback(
        &self,
        ui: &egui::Ui,
        painter: &egui::Painter,
        to_screen: impl Fn(Point) -> Pos2,
        document: &Document,
    ) -> Result<()> {
        if self.tool != Tool::Points || !self.setup {
            return Ok(());
        }
        let Some(node) = self.selected.and_then(|id| document.root.find(id)) else {
            return Ok(());
        };
        if !drawing::visible(&document.root, node.id)
            || !drawing::exposed(document, node.id, self.frame as u32)
        {
            return Ok(());
        }
        let Content::Path { geometry, .. } = node.content else {
            return Ok(());
        };
        let geometry = document.geometry(geometry)?;
        let world = document.world_transform(node.id)?;
        let locked = drawing::point_problem(document, node.id).is_some();
        if self.points_ui.show_handles {
            for (anchor, handle) in drawing::handle_links(geometry) {
                let guide = [
                    to_screen(world * point(geometry.points[&anchor].position)),
                    to_screen(world * point(geometry.points[&handle].position)),
                ];
                painter.line_segment(
                    guide,
                    Stroke::new(2.8, design::BACKGROUND.gamma_multiply(0.8)),
                );
                painter.line_segment(guide, Stroke::new(1.2, design::TEAL));
            }
        }
        let mut markers: Vec<_> = geometry.points.iter().collect();
        markers.sort_by_key(|(id, _)| self.selected_point == Some((node.id, **id)));
        for (id, p) in markers {
            if p.role == PointRole::Handle && !self.points_ui.show_handles {
                continue;
            }
            let selected = self.selected_point == Some((node.id, *id));
            let hover = self.points_ui.hover == Some((node.id, *id));
            let screen = to_screen(world * point(p.position));
            let color = if locked {
                MUTED
            } else if selected {
                design::AMBER
            } else {
                design::TEAL
            };
            if selected || hover {
                painter.circle_stroke(
                    screen,
                    10.,
                    Stroke::new(if selected { 2. } else { 1. }, color),
                );
            }
            if p.role == PointRole::Anchor {
                let rect = Rect::from_center_size(screen, Vec2::splat(8.));
                painter.rect_filled(rect, 0., if selected { color } else { design::BACKGROUND });
                painter.rect_stroke(rect, 0., Stroke::new(1.6, color), egui::StrokeKind::Middle);
            } else {
                painter.circle_filled(
                    screen,
                    4.,
                    if selected { color } else { design::BACKGROUND },
                );
                painter.circle_stroke(screen, 4., Stroke::new(1.6, color));
            }
            if self.points_ui.show_ids || hover {
                let text = format!(
                    "{} #{id}",
                    if p.role == PointRole::Anchor {
                        "Anchor"
                    } else {
                        "Handle"
                    }
                );
                let galley = painter.layout_no_wrap(text, FontId::monospace(10.), design::TEXT);
                let rect = Rect::from_min_size(
                    screen + Vec2::new(12., -24.),
                    galley.size() + Vec2::new(8., 6.),
                );
                painter.rect_filled(rect, 3., design::PANEL);
                painter.galley(rect.min + Vec2::new(4., 3.), galley, design::TEXT);
            }
        }
        self.draw_topology_feedback(painter, &to_screen, geometry, world);
        if self.points_ui.gesture.is_some() {
            ui.ctx().request_repaint();
        }
        Ok(())
    }
}
