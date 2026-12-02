//! Identity-preserving edits of authored contour walks, including shared/reversed edges.
use crate::*;
use anyhow::{Context, Result, ensure};
use kurbo::{CubicBez, Line, PathSeg, Shape};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone, Debug)]
pub enum TopologyOp {
    Split {
        segment: Id,
        t: f64,
    },
    Delete {
        point: Id,
    },
    Join {
        first: Id,
        second: Id,
    },
    Weld {
        first: Id,
        second: Id,
        tolerance: f64,
    },
    SetClosed {
        contour: Id,
        closed: bool,
    },
    Repair {
        tolerance: f64,
    },
}
#[derive(Clone, Debug)]
pub struct TopologyEdge {
    pub contour: Id,
    pub segment: Id,
    pub from: Id,
    pub to: Id,
    pub handles: Option<[Id; 2]>,
    pub closing: bool,
}
impl TopologyEdge {
    pub fn path_segment(&self, g: &Geometry, world: kurbo::Affine) -> PathSeg {
        let p = |id| world * point(g.points[&id].position);
        if let Some([a, b]) = self.handles {
            PathSeg::Cubic(CubicBez::new(p(self.from), p(a), p(b), p(self.to)))
        } else {
            PathSeg::Line(Line::new(p(self.from), p(self.to)))
        }
    }
}
pub fn topology_edges(g: &Geometry) -> Vec<TopologyEdge> {
    let mut edges = Vec::new();
    for c in &g.contours {
        let mut from = c.start;
        for s in &c.segments {
            let (to, handles, closing) = match s.kind {
                SegmentKind::Line { to } => (to, None, false),
                SegmentKind::Cubic {
                    handle1,
                    handle2,
                    to,
                } => (to, Some([handle1, handle2]), false),
                SegmentKind::Close => (c.start, None, true),
            };
            edges.push(TopologyEdge {
                contour: c.id,
                segment: s.id,
                from,
                to,
                handles,
                closing,
            });
            from = to;
        }
    }
    edges
}
pub struct TopologyChange {
    pub geometry: Geometry,
    pub ids: Ids,
    /// New/modified control points as affine combinations of the original point basis.
    pub stencils: BTreeMap<Id, Vec<(Id, f64)>>,
}
fn xy(p: kurbo::Point) -> [f64; 2] {
    [p.x, p.y]
}
fn same_edge(a: &TopologyEdge, b: &TopologyEdge) -> bool {
    a.from == b.from && a.to == b.to && a.handles == b.handles
        || a.from == b.to && a.to == b.from && a.handles == b.handles.map(|[a, b]| [b, a])
}
fn referenced(g: &Geometry) -> BTreeSet<Id> {
    let mut used = BTreeSet::new();
    for c in &g.contours {
        used.insert(c.start);
        for s in &c.segments {
            match s.kind {
                SegmentKind::Line { to } => {
                    used.insert(to);
                }
                SegmentKind::Cubic {
                    handle1,
                    handle2,
                    to,
                } => {
                    used.extend([handle1, handle2, to]);
                }
                SegmentKind::Close => {}
            }
        }
    }
    used
}
fn clean(g: &mut Geometry) {
    g.contours.retain(|c| {
        let origin = point(g.points[&c.start].position);
        c.segments.iter().any(|s| match s.kind {
            SegmentKind::Line { to } => (point(g.points[&to].position) - origin).hypot() > 1e-10,
            SegmentKind::Cubic {
                handle1,
                handle2,
                to,
            } => [handle1, handle2, to]
                .iter()
                .any(|id| (point(g.points[id].position) - origin).hypot() > 1e-10),
            SegmentKind::Close => false,
        })
    });
    let used = referenced(g);
    g.points.retain(|id, _| used.contains(id));
}
fn reverse(c: &mut Contour) {
    let mut from = c.start;
    let mut segments = Vec::new();
    for s in &c.segments {
        let kind = match s.kind {
            SegmentKind::Line { to } => {
                let k = SegmentKind::Line { to: from };
                from = to;
                k
            }
            SegmentKind::Cubic {
                handle1,
                handle2,
                to,
            } => {
                let k = SegmentKind::Cubic {
                    handle1: handle2,
                    handle2: handle1,
                    to: from,
                };
                from = to;
                k
            }
            SegmentKind::Close => unreachable!("Only open contours are reversed"),
        };
        segments.push(Segment { id: s.id, kind });
    }
    segments.reverse();
    c.start = from;
    c.segments = segments;
}
fn endpoint(g: &Geometry, id: Id) -> Option<(usize, bool)> {
    let mut found = Vec::new();
    for (i, c) in g.contours.iter().enumerate() {
        if c.segments
            .last()
            .is_some_and(|s| matches!(s.kind, SegmentKind::Close))
        {
            continue;
        }
        if c.start == id {
            found.push((i, true));
        }
        if c.segments.last().is_some_and(
            |s| matches!(s.kind,SegmentKind::Line {to}|SegmentKind::Cubic {to,..} if to==id),
        ) {
            found.push((i, false));
        }
    }
    (found.len() == 1).then(|| found[0])
}
fn join(g: &mut Geometry, ids: &mut Ids, a: Id, b: Id) -> Result<()> {
    let (i, first_start) =
        endpoint(g, a).context("First point must be an unambiguous open endpoint")?;
    let (j, second_start) =
        endpoint(g, b).context("Second point must be an unambiguous open endpoint")?;
    if i == j {
        g.contours[i].segments.push(Segment {
            id: ids.allocate()?,
            kind: SegmentKind::Close,
        });
        return Ok(());
    }
    let mut first = g.contours[i].clone();
    let mut second = g.contours[j].clone();
    if first_start {
        reverse(&mut first);
    }
    if !second_start {
        reverse(&mut second);
    }
    first.segments.push(Segment {
        id: ids.allocate()?,
        kind: SegmentKind::Line { to: second.start },
    });
    first.segments.extend(second.segments);
    g.contours[i] = first;
    g.contours.remove(j);
    Ok(())
}
fn alias(g: &mut Geometry, keep: Id, remove: Id) {
    let delta = point(g.points[&keep].position) - point(g.points[&remove].position);
    let mut handles = BTreeSet::new();
    for e in topology_edges(g) {
        if let Some([a, b]) = e.handles {
            if e.from == remove {
                handles.insert(a);
            }
            if e.to == remove {
                handles.insert(b);
            }
        }
    }
    for id in handles {
        g.points.get_mut(&id).unwrap().position = xy(point(g.points[&id].position) + delta);
    }
    for c in &mut g.contours {
        if c.start == remove {
            c.start = keep;
        }
        for s in &mut c.segments {
            match &mut s.kind {
                SegmentKind::Line { to } | SegmentKind::Cubic { to, .. } => {
                    if *to == remove {
                        *to = keep;
                    }
                }
                SegmentKind::Close => {}
            }
        }
    }
    // Collapsed straight connectors carry no geometry. Curved loops are retained.
    for c in &mut g.contours {
        let mut from = c.start;
        c.segments.retain(|s| match s.kind {
            SegmentKind::Line { to } => {
                let keep = from != to;
                from = to;
                keep
            }
            SegmentKind::Cubic { to, .. } => {
                from = to;
                true
            }
            SegmentKind::Close => true,
        });
    }
    let used = referenced(g);
    g.points.retain(|id, _| used.contains(id));
}
pub fn topology_change(source: &Geometry, ids: &Ids, op: TopologyOp) -> Result<TopologyChange> {
    source.validate()?;
    ensure!(
        source.points.len() <= 32768
            && source.contours.len() <= 4096
            && source
                .contours
                .iter()
                .map(|c| c.segments.len())
                .sum::<usize>()
                <= 16384,
        "Topology tool limit: 32768 points, 16384 segments and 4096 contours"
    );
    let mut g = source.clone();
    let mut ids = ids.clone();
    let mut stencils = BTreeMap::new();
    match op {
        TopologyOp::Split { segment, t } => {
            ensure!(
                t.is_finite() && (0.001..=0.999).contains(&t),
                "Split position must be 0.1–99.9%"
            );
            let edges = topology_edges(&g);
            let e = edges
                .iter()
                .find(|e| e.segment == segment)
                .context("Choose an existing edge")?
                .clone();
            ensure!(
                (point(g.points[&e.from].position) - point(g.points[&e.to].position)).hypot()
                    > 1e-10
                    || e.handles.is_some(),
                "Repair this collapsed edge before splitting"
            );
            if let Some(h) = e.handles {
                ensure!(
                    edges
                        .iter()
                        .filter(|edge| !same_edge(edge, &e))
                        .all(|edge| edge
                            .handles
                            .is_none_or(|v| v.iter().all(|id| !h.contains(id)))),
                    "A control handle is shared by a different edge; split an independent curve"
                );
            }
            let mix = |terms: &[(Id, f64)]| -> ControlPoint {
                let p = terms.iter().fold(kurbo::Vec2::ZERO, |v, (id, w)| {
                    v + point(source.points[id].position).to_vec2() * *w
                });
                ControlPoint {
                    position: [p.x, p.y],
                    role: PointRole::Handle,
                }
            };
            let mut add = |terms: Vec<(Id, f64)>,
                           role: PointRole,
                           g: &mut Geometry,
                           ids: &mut Ids|
             -> Result<Id> {
                let id = ids.allocate()?;
                let mut p = mix(&terms);
                p.role = role;
                g.points.insert(id, p);
                stencils.insert(id, terms);
                Ok(id)
            };
            let u = 1. - t;
            let (middle, inner) = if let Some([a, b]) = e.handles {
                let m = add(
                    vec![
                        (e.from, u * u * u),
                        (a, 3. * u * u * t),
                        (b, 3. * u * t * t),
                        (e.to, t * t * t),
                    ],
                    PointRole::Anchor,
                    &mut g,
                    &mut ids,
                )?;
                let left = add(
                    vec![(e.from, u * u), (a, 2. * u * t), (b, t * t)],
                    PointRole::Handle,
                    &mut g,
                    &mut ids,
                )?;
                let right = add(
                    vec![(a, u * u), (b, 2. * u * t), (e.to, t * t)],
                    PointRole::Handle,
                    &mut g,
                    &mut ids,
                )?;
                let a_basis = vec![(e.from, u), (a, t)];
                let b_basis = vec![(b, u), (e.to, t)];
                g.points.insert(a, mix(&a_basis));
                g.points.insert(b, mix(&b_basis));
                stencils.insert(a, a_basis);
                stencils.insert(b, b_basis);
                (m, Some([left, right]))
            } else {
                (
                    add(
                        vec![(e.from, u), (e.to, t)],
                        PointRole::Anchor,
                        &mut g,
                        &mut ids,
                    )?,
                    None,
                )
            };
            let lookup = edges
                .iter()
                .map(|e| (e.segment, e))
                .collect::<BTreeMap<_, _>>();
            for c in &mut g.contours {
                let mut result = Vec::new();
                for s in &c.segments {
                    let edge = lookup[&s.id];
                    if !same_edge(edge, &e) {
                        result.push(s.clone());
                        continue;
                    }
                    let forward = edge.from == e.from && edge.handles == e.handles;
                    let (first, second) =
                        if let (Some([a, b]), Some([left, right])) = (e.handles, inner) {
                            let (a, b, left, right) = if forward {
                                (a, b, left, right)
                            } else {
                                (b, a, right, left)
                            };
                            (
                                SegmentKind::Cubic {
                                    handle1: a,
                                    handle2: left,
                                    to: middle,
                                },
                                SegmentKind::Cubic {
                                    handle1: right,
                                    handle2: b,
                                    to: edge.to,
                                },
                            )
                        } else {
                            (
                                SegmentKind::Line { to: middle },
                                if edge.closing {
                                    SegmentKind::Close
                                } else {
                                    SegmentKind::Line { to: edge.to }
                                },
                            )
                        };
                    result.push(Segment {
                        id: s.id,
                        kind: first,
                    });
                    result.push(Segment {
                        id: ids.allocate()?,
                        kind: second,
                    });
                }
                c.segments = result;
            }
        }
        TopologyOp::Delete { point: id } => {
            let p = g.points.get(&id).context("Choose an existing point")?;
            if p.role == PointRole::Handle {
                for c in &mut g.contours {
                    for s in &mut c.segments {
                        if let SegmentKind::Cubic {
                            handle1,
                            handle2,
                            to,
                        } = s.kind
                            && [handle1, handle2].contains(&id)
                        {
                            s.kind = SegmentKind::Line { to };
                        }
                    }
                }
            } else {
                let mut contours = Vec::new();
                for c in &g.contours {
                    let mut next = c.clone();
                    let mut old_from = c.start;
                    let mut result = Vec::new();
                    let mut started = c.start != id;
                    let mut gap = false;
                    for s in &c.segments {
                        match s.kind {
                            SegmentKind::Close => {
                                if started {
                                    result.push(s.clone());
                                }
                            }
                            SegmentKind::Line { to } | SegmentKind::Cubic { to, .. } => {
                                if !started {
                                    if to != id {
                                        next.start = to;
                                        started = true;
                                    }
                                    old_from = to;
                                    continue;
                                }
                                if to == id {
                                    gap = true;
                                    old_from = to;
                                    continue;
                                }
                                let mut s = s.clone();
                                if gap || old_from == id {
                                    s.kind = SegmentKind::Line { to };
                                }
                                result.push(s);
                                gap = false;
                                old_from = to;
                            }
                        }
                    }
                    if started {
                        next.segments = result;
                        contours.push(next);
                    }
                }
                g.contours = contours;
            }
            clean(&mut g);
        }
        TopologyOp::Join { first, second } => {
            ensure!(first != second, "Choose two distinct endpoints");
            join(&mut g, &mut ids, first, second)?;
        }
        TopologyOp::Weld {
            first,
            second,
            tolerance,
        } => {
            ensure!(
                tolerance.is_finite() && (0.000001..=100.).contains(&tolerance),
                "Weld tolerance must be 0.000001–100 px"
            );
            ensure!(
                first != second
                    && [first, second].iter().all(|id| g
                        .points
                        .get(id)
                        .is_some_and(|p| p.role == PointRole::Anchor)),
                "Choose two distinct anchors to weld"
            );
            ensure!(
                (point(g.points[&first].position) - point(g.points[&second].position)).hypot()
                    <= tolerance,
                "Anchors are outside the weld tolerance; snap them together first"
            );
            if endpoint(&g, first).is_some() && endpoint(&g, second).is_some() {
                join(&mut g, &mut ids, first, second)?;
            }
            alias(&mut g, first, second);
            clean(&mut g);
        }
        TopologyOp::SetClosed { contour, closed } => {
            let c = g
                .contours
                .iter_mut()
                .find(|c| c.id == contour)
                .context("Choose a contour")?;
            let was = c
                .segments
                .last()
                .is_some_and(|s| matches!(s.kind, SegmentKind::Close));
            if closed && !was {
                ensure!(!c.segments.is_empty(), "Add another anchor before closing");
                c.segments.push(Segment {
                    id: ids.allocate()?,
                    kind: SegmentKind::Close,
                });
            } else if !closed && was {
                c.segments.pop();
            }
        }
        TopologyOp::Repair { tolerance } => {
            ensure!(
                tolerance.is_finite() && (0.000001..=20.).contains(&tolerance),
                "Repair tolerance must be 0.000001–20 px"
            );
            for step in 0..=1024 {
                let collapsed = topology_edges(&g).into_iter().find(|e| {
                    !e.closing
                        && (point(g.points[&e.from].position) - point(g.points[&e.to].position))
                            .hypot()
                            <= tolerance
                        && e.handles.is_none_or(|h| {
                            h.iter().all(|id| {
                                (point(g.points[id].position) - point(g.points[&e.from].position))
                                    .hypot()
                                    <= tolerance
                            })
                        })
                });
                let Some(e) = collapsed else {
                    break;
                };
                ensure!(
                    step < 1024,
                    "Repair exceeds 1024 collapsed edges; repair smaller artwork"
                );
                if e.from != e.to {
                    alias(&mut g, e.from, e.to);
                }
                for c in &mut g.contours {
                    c.segments.retain(|s| s.id != e.segment);
                }
            }
            // A closed seam can use two coincident anchor IDs; share the start ID explicitly.
            let seams = topology_edges(&g)
                .into_iter()
                .filter(|e| {
                    e.closing
                        && e.from != e.to
                        && (point(g.points[&e.from].position) - point(g.points[&e.to].position))
                            .hypot()
                            <= tolerance
                })
                .collect::<Vec<_>>();
            for e in seams {
                if g.points.contains_key(&e.from) && g.points.contains_key(&e.to) {
                    alias(&mut g, e.to, e.from);
                }
            }
            clean(&mut g);
        }
    }
    let used = referenced(&g);
    g.points.retain(|id, _| used.contains(id));
    g.validate()?;
    Ok(TopologyChange {
        geometry: g,
        ids,
        stencils,
    })
}

/// Find one bounded connected fill region. The returned contours are independent flattened geometry.
pub fn vector_fill_region(
    g: &Geometry,
    at: [f64; 2],
    even_odd: bool,
    tolerance: f64,
) -> Result<Curve> {
    use i_overlay::{
        core::{fill_rule::FillRule, overlay_rule::OverlayRule},
        float::{simplify::SimplifyShape, single::SingleFloatOverlay},
    };
    ensure!(
        at.iter().all(|v| v.is_finite())
            && tolerance.is_finite()
            && (0.05..=2.).contains(&tolerance),
        "Invalid vector fill point or tolerance"
    );
    ensure!(
        !g.contours.is_empty()
            && g.contours.iter().all(|c| c
                .segments
                .last()
                .is_some_and(|s| matches!(s.kind, SegmentKind::Close))),
        "Close all boundary contours before filling"
    );
    ensure!(
        g.points.len() <= 32768 && g.contours.len() <= 128,
        "Region fill limit: 32768 source points and 128 contours"
    );
    let mut contours = Vec::<Vec<[f64; 2]>>::new();
    let mut count = 0;
    kurbo::flatten(g.path()?.iter(), tolerance, |el| match el {
        kurbo::PathEl::MoveTo(p) => {
            count += 1;
            if count <= 8192 {
                contours.push(vec![xy(p)]);
            }
        }
        kurbo::PathEl::LineTo(p) => {
            count += 1;
            if count <= 8192
                && let Some(c) = contours.last_mut()
            {
                c.push(xy(p));
            }
        }
        _ => {}
    });
    ensure!(
        count <= 8192,
        "Vector fill exceeds 8192 flattened vertices; increase flatten tolerance"
    );
    let curve_for = |region: &Vec<Vec<[f64; 2]>>| {
        let mut out = Vec::new();
        for contour in region {
            if let Some(first) = contour.first() {
                out.push(CurveCommand::Move(*first));
                out.extend(contour[1..].iter().map(|p| CurveCommand::Line(*p)));
                out.push(CurveCommand::Close);
            }
        }
        Curve(out)
    };
    let contains = |shapes: &Vec<Vec<Vec<[f64; 2]>>>| {
        shapes
            .iter()
            .any(|r| curve_for(r).path().winding(point(at)) != 0)
    };
    let rule = if even_odd {
        FillRule::EvenOdd
    } else {
        FillRule::NonZero
    };
    let mut result = contours.simplify_shape(rule);
    ensure!(
        contains(&result),
        "Click inside a closed filled region; holes and the outside are not fill regions"
    );
    // Keep internal contour boundaries: adjacent or overlapping closed walks define separate cells.
    for contour in &contours {
        let boundary = vec![contour.clone()].simplify_shape(rule);
        let operation = if contains(&boundary) {
            OverlayRule::Intersect
        } else {
            OverlayRule::Difference
        };
        result = result.overlay(&boundary, operation, FillRule::NonZero);
        ensure!(
            result.iter().flatten().map(Vec::len).sum::<usize>() <= 8192,
            "Vector fill result exceeds 8192 vertices"
        );
        result.retain(|r| curve_for(r).path().winding(point(at)) != 0);
    }
    result
        .iter()
        .map(curve_for)
        .find(|r| r.path().winding(point(at)) != 0)
        .context("No bounded region at this position")
}

#[cfg(test)]
mod tests {
    use super::*;
    use kurbo::ParamCurve;
    #[test]
    fn cubic_subdivision_is_exact_and_splits_reversed_shared_edges_once() {
        let mut ids = Ids::default();
        let mut g = Geometry::from_curve(
            &Curve(vec![
                CurveCommand::Move([0., 0.]),
                CurveCommand::Cubic([10., 40.], [30., 40.], [40., 0.]),
            ]),
            &mut ids,
        )
        .unwrap();
        let original = topology_edges(&g)[0].path_segment(&g, kurbo::Affine::IDENTITY);
        let mut back = g.contours[0].clone();
        reverse(&mut back);
        back.id = ids.allocate().unwrap();
        back.segments[0].id = ids.allocate().unwrap();
        g.contours.push(back);
        let segment = g.contours[0].segments[0].id;
        let changed = topology_change(&g, &ids, TopologyOp::Split { segment, t: 0.3 }).unwrap();
        assert_eq!(changed.geometry.points.len(), g.points.len() + 3);
        assert_eq!(changed.geometry.id, g.id);
        let edges = topology_edges(&changed.geometry);
        assert_eq!(edges.len(), 4);
        assert_eq!(edges[0].to, edges[2].to);
        assert_eq!(edges[0].segment, segment);
        for i in 0..=20 {
            let t = i as f64 / 20.;
            let p = if t <= 0.3 {
                edges[0]
                    .path_segment(&changed.geometry, kurbo::Affine::IDENTITY)
                    .eval(t / 0.3)
            } else {
                edges[1]
                    .path_segment(&changed.geometry, kurbo::Affine::IDENTITY)
                    .eval((t - 0.3) / 0.7)
            };
            assert!((p - original.eval(t)).hypot() < 1e-9);
        }
        changed.geometry.validate().unwrap();
    }
    #[test]
    fn delete_join_weld_and_repair_keep_valid_surviving_identities() {
        let mut ids = Ids::default();
        let g = Geometry::from_curve(
            &Curve(vec![
                CurveCommand::Move([0., 0.]),
                CurveCommand::Line([10., 0.]),
                CurveCommand::Move([20., 0.]),
                CurveCommand::Line([10.01, 0.]),
            ]),
            &mut ids,
        )
        .unwrap();
        let a = topology_edges(&g)[0].to;
        let b = topology_edges(&g)[1].to;
        let weld = topology_change(
            &g,
            &ids,
            TopologyOp::Weld {
                first: a,
                second: b,
                tolerance: 0.1,
            },
        )
        .unwrap();
        assert_eq!(weld.geometry.contours.len(), 1);
        assert!(weld.geometry.points.contains_key(&a));
        assert!(!weld.geometry.points.contains_key(&b));
        assert!(
            topology_change(
                &g,
                &ids,
                TopologyOp::Weld {
                    first: a,
                    second: b,
                    tolerance: 0.001
                }
            )
            .is_err()
        );
        let removed =
            topology_change(&weld.geometry, &weld.ids, TopologyOp::Delete { point: a }).unwrap();
        removed.geometry.validate().unwrap();
        assert!(!removed.geometry.points.contains_key(&a));
        let c = Geometry::from_curve(
            &Curve(vec![
                CurveCommand::Move([0., 0.]),
                CurveCommand::Line([0., 0.]),
                CurveCommand::Line([10., 0.]),
                CurveCommand::Line([10., 10.]),
                CurveCommand::Close,
            ]),
            &mut ids,
        )
        .unwrap();
        let repaired = topology_change(&c, &ids, TopologyOp::Repair { tolerance: 0.01 }).unwrap();
        assert_eq!(repaired.geometry.points.len(), 3);
        let again = topology_change(
            &repaired.geometry,
            &repaired.ids,
            TopologyOp::Repair { tolerance: 0.01 },
        )
        .unwrap();
        assert_eq!(again.geometry, repaired.geometry);
    }
    #[test]
    fn region_fill_respects_holes_islands_open_boundaries_and_limits() {
        let mut ids = Ids::default();
        let mut commands = Vec::new();
        for [x, y, w, h] in [
            [0., 0., 100., 100.],
            [25., 25., 50., 50.],
            [120., 0., 30., 30.],
        ] {
            commands.extend([
                CurveCommand::Move([x, y]),
                CurveCommand::Line([x + w, y]),
                CurveCommand::Line([x + w, y + h]),
                CurveCommand::Line([x, y + h]),
                CurveCommand::Close,
            ]);
        }
        let mut g = Geometry::from_curve(&Curve(commands), &mut ids).unwrap();
        let region = vector_fill_region(&g, [10., 10.], true, 0.25).unwrap();
        assert_ne!(region.path().winding(point([10., 10.])), 0);
        assert_eq!(region.path().winding(point([50., 50.])), 0);
        assert_eq!(region.path().winding(point([130., 10.])), 0);
        assert!(vector_fill_region(&g, [50., 50.], true, 0.25).is_err());
        g.contours[0].segments.pop();
        assert!(vector_fill_region(&g, [10., 10.], true, 0.25).is_err());
    }
    #[test]
    fn overlapping_and_adjacent_closed_contours_remain_separate_fill_cells() {
        for x in [50., 100.] {
            let mut commands = Vec::new();
            for x in [0., x] {
                commands.extend([
                    CurveCommand::Move([x, 0.]),
                    CurveCommand::Line([x + 100., 0.]),
                    CurveCommand::Line([x + 100., 100.]),
                    CurveCommand::Line([x, 100.]),
                    CurveCommand::Close,
                ]);
            }
            let mut ids = Ids::default();
            let g = Geometry::from_curve(&Curve(commands), &mut ids).unwrap();
            let region = vector_fill_region(&g, [25., 50.], false, 0.25).unwrap();
            assert_ne!(region.path().winding(point([25., 50.])), 0);
            assert_eq!(region.path().winding(point([125., 50.])), 0);
            if x == 50. {
                assert_eq!(region.path().winding(point([75., 50.])), 0);
                let overlap = vector_fill_region(&g, [75., 50.], false, 0.25).unwrap();
                assert_ne!(overlap.path().winding(point([75., 50.])), 0);
                assert_eq!(overlap.path().winding(point([25., 50.])), 0);
            }
        }
    }
}
