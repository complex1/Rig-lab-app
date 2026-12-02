//! Drawing presentation helpers. These do not add authored geometry or tool state.
use scene_core::kurbo::{Affine, Point};
use scene_core::*;

pub fn handle_links(geometry: &Geometry) -> Vec<(PointId, PointId)> {
    let mut links = Vec::new();
    for contour in &geometry.contours {
        let mut from = contour.start;
        for segment in &contour.segments {
            match segment.kind {
                SegmentKind::Cubic {
                    handle1,
                    handle2,
                    to,
                } => {
                    links.extend([(from, handle1), (to, handle2)]);
                    from = to;
                }
                SegmentKind::Line { to } => from = to,
                SegmentKind::Close => from = contour.start,
            }
        }
    }
    links
}

pub fn point_problem(document: &Document, node: Id) -> Option<String> {
    if document.artwork.texts.contains_key(&node) {
        return Some(
            "Editable text: edit its content in Drawing → Text, or convert it to outlines first."
                .into(),
        );
    }
    let Some(n) = document.root.find(node) else {
        return Some("Select a vector shape.".into());
    };
    let Content::Path { geometry, .. } = n.content else {
        return Some("Select a vector shape to edit points.".into());
    };
    if !document.effective_visible(node) {
        return Some("Show the shape and its parent groups first.".into());
    }
    let mut locked = false;
    document.root.visit(0, &mut |n, _| {
        if (matches!(n.content, Content::Path { geometry: id, .. } if id == geometry)
            || matches!(n.content, Content::Group { clip: Some(id), .. } if id == geometry))
            && document.effective_locked(n.id)
        {
            locked = true;
        }
    });
    if locked {
        return Some(
            "Unlock this shape, its parents, and any linked copy before editing points.".into(),
        );
    }
    if document
        .world_transform(node)
        .map_or(true, |m| !invertible(m))
    {
        return Some("The shape has a collapsed transform. Restore its scale first.".into());
    }
    None
}

pub fn invertible(world: Affine) -> bool {
    world.as_coeffs().iter().all(|v| v.is_finite()) && world.determinant().abs() > 1e-12
}

pub fn visible(root: &Node, id: Id) -> bool {
    if !root.visible {
        return false;
    }
    if root.id == id {
        return true;
    }
    root.children()
        .is_ok_and(|children| children.iter().any(|child| visible(child, id)))
}

pub fn exposed(document: &Document, node: Id, frame: u32) -> bool {
    document.artwork.drawings.iter().all(|(id, drawing)| {
        document
            .root
            .find(*id)
            .and_then(|n| n.children().ok())
            .is_none_or(|cells| {
                cells
                    .iter()
                    .filter(|cell| cell.find(node).is_some())
                    .all(|cell| drawing.sample(FrameTime::frame(frame)) == Some(cell.id))
            })
    })
}

/// Constrain in canvas axes; snap the displacement to keep pickup and return stable.
pub fn moved(
    start: Point,
    pointer_start: Point,
    pointer: Point,
    shift: bool,
    step: Option<f64>,
) -> Point {
    let mut d = pointer - pointer_start;
    if shift {
        if d.x.abs() >= d.y.abs() {
            d.y = 0.;
        } else {
            d.x = 0.;
        }
    }
    if let Some(step) = step.filter(|v| v.is_finite() && *v > 0.) {
        d.x = (d.x / step).round() * step;
        d.y = (d.y / step).round() * step;
    }
    start + d
}

pub fn shape_end(start: Point, pointer: Point, square: bool, center: bool) -> ([f64; 2], [f64; 2]) {
    let mut d = pointer - start;
    if square {
        let size = d.x.abs().max(d.y.abs());
        d.x = size * if d.x < 0. { -1. } else { 1. };
        d.y = size * if d.y < 0. { -1. } else { 1. };
    }
    let from = if center { start - d } else { start };
    let to = start + d;
    ([from.x, from.y], [to.x, to.y])
}

pub fn learning_document() -> anyhow::Result<Document> {
    let mut d = crate::import::parse(
        r##"<svg xmlns="http://www.w3.org/2000/svg" width="800" height="600">
      <g id="study"><path id="Ribbon" d="M130 380 C130 190 270 150 340 260 C410 370 470 180 580 200 C670 215 670 370 560 390 C410 420 340 310 270 350 C210 385 200 430 130 380 Z" fill="#63d0b9" stroke="#205852" stroke-width="4"/>
      <ellipse id="Orbit" cx="590" cy="120" rx="44" ry="44" fill="#efb965"/>
      <path id="Sweep" d="M135 470 C250 420 410 540 595 455" fill="none" stroke="#efb965" stroke-width="7"/>
      </g></svg>"##,
        "Drawing Studio",
    )?;
    d.animation.shot.end = 72;
    let mut history = History::default();
    let drawing = d.ids.next;
    let root = d.root.id;
    history.execute(
        &mut d,
        "Practice drawing layer",
        ArtEdit::NewDrawing {
            parent: root,
            name: "Accent drawings".into(),
        }
        .into(),
    )?;
    for (frame, x) in [(0, 80.), (12, 100.)] {
        history.execute(
            &mut d,
            "Practice cell",
            ArtEdit::NewCell {
                drawing,
                frame,
                copy: None,
            }
            .into(),
        )?;
        let parent = d.artwork.drawings[&drawing]
            .sample(FrameTime::frame(frame))
            .unwrap();
        history.execute(
            &mut d,
            "Practice mark",
            ArtEdit::Draw {
                parent,
                name: "Accent".into(),
                shape: DrawingShape::Ellipse {
                    from: [x, 100.],
                    to: [x + 35., 135.],
                },
                fill: Some(Paint::Solid([0.94, 0.5, 0.35, 1.])),
                outline: None,
                style: None,
            }
            .into(),
        )?;
    }
    history.execute(
        &mut d,
        "Practice blank",
        ArtEdit::SetExposure {
            drawing,
            frame: 24,
            cell: None,
        }
        .into(),
    )?;
    let first = d.artwork.drawings[&drawing].exposures[0].cell;
    history.execute(
        &mut d,
        "Practice hold",
        ArtEdit::SetExposure {
            drawing,
            frame: 36,
            cell: first,
        }
        .into(),
    )?;
    Ok(d)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn constraints_preserve_off_grid_pickup_and_return() {
        let p = Point::new(13.2, 18.8);
        assert_eq!(moved(p, Point::ZERO, Point::ZERO, false, Some(10.)), p);
        assert_eq!(
            moved(p, Point::ZERO, Point::new(17., 8.), true, Some(10.)),
            p + (20., 0.)
        );
        assert_eq!(
            shape_end(Point::new(100., 100.), Point::new(80., 110.), true, true),
            ([120., 80.], [80., 120.])
        );
        assert!(!invertible(Affine::scale(0.)));
    }
    #[test]
    fn cubic_guides_reference_their_own_anchor() {
        let g = Geometry::from_curve(
            &Curve(vec![
                CurveCommand::Move([0., 0.]),
                CurveCommand::Cubic([10., 0.], [30., 20.], [40., 20.]),
            ]),
            &mut Ids::default(),
        )
        .unwrap();
        let links = handle_links(&g);
        assert_eq!(links.len(), 2);
        for (a, h) in links {
            assert_eq!(g.points[&a].role, PointRole::Anchor);
            assert_eq!(g.points[&h].role, PointRole::Handle);
            assert_eq!(g.move_targets(a, [100., 100.], true).unwrap().len(), 2);
        }
    }
}
