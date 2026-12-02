use anyhow::{Context, Result, bail, ensure};
use kurbo::{BezPath, Point};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

pub type Id = u64;
pub type GeometryId = Id;
pub type PointId = Id;
pub type SegmentId = Id;
pub type NodeId = Id;
pub type Matrix = [f64; 6];
pub const IDENTITY: Matrix = [1., 0., 0., 1., 0., 0.];
pub fn point(p: [f64; 2]) -> Point {
    Point::new(p[0], p[1])
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct Ids {
    pub next: Id,
}
impl Default for Ids {
    fn default() -> Self {
        Self { next: 1 }
    }
}
impl Ids {
    pub fn allocate(&mut self) -> Result<Id> {
        ensure!(
            self.next > 0 && self.next < u64::MAX,
            "Document ID space exhausted"
        );
        let id = self.next;
        self.next += 1;
        Ok(id)
    }
}

// Import-only curve commands. Authored geometry below refers to stable point IDs.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub enum CurveCommand {
    Move([f64; 2]),
    Line([f64; 2]),
    Cubic([f64; 2], [f64; 2], [f64; 2]),
    Close,
}
#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq)]
pub struct Curve(pub Vec<CurveCommand>);
impl Curve {
    pub fn path(&self) -> BezPath {
        let mut path = BezPath::new();
        for command in &self.0 {
            match *command {
                CurveCommand::Move(p) => path.move_to(point(p)),
                CurveCommand::Line(p) => path.line_to(point(p)),
                CurveCommand::Cubic(a, b, p) => path.curve_to(point(a), point(b), point(p)),
                CurveCommand::Close => path.close_path(),
            }
        }
        path
    }
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub enum PointRole {
    Anchor,
    Handle,
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct ControlPoint {
    pub position: [f64; 2],
    pub role: PointRole,
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub enum SegmentKind {
    Line {
        to: PointId,
    },
    Cubic {
        handle1: PointId,
        handle2: PointId,
        to: PointId,
    },
    Close,
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct Segment {
    pub id: SegmentId,
    pub kind: SegmentKind,
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct Contour {
    pub id: Id,
    pub start: PointId,
    pub segments: Vec<Segment>,
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct Geometry {
    pub id: GeometryId,
    pub points: BTreeMap<PointId, ControlPoint>,
    pub contours: Vec<Contour>,
}

impl Geometry {
    pub fn from_curve(curve: &Curve, ids: &mut Ids) -> Result<Self> {
        let mut result = Self {
            id: ids.allocate()?,
            points: BTreeMap::new(),
            contours: Vec::new(),
        };
        fn add(
            geometry: &mut Geometry,
            ids: &mut Ids,
            position: [f64; 2],
            role: PointRole,
        ) -> Result<PointId> {
            let id = ids.allocate()?;
            geometry.points.insert(id, ControlPoint { position, role });
            Ok(id)
        }
        for command in &curve.0 {
            if let CurveCommand::Move(position) = *command {
                let start = add(&mut result, ids, position, PointRole::Anchor)?;
                result.contours.push(Contour {
                    id: ids.allocate()?,
                    start,
                    segments: Vec::new(),
                });
                continue;
            }
            ensure!(!result.contours.is_empty(), "Curve must start with Move");
            let kind = match *command {
                CurveCommand::Line(p) => SegmentKind::Line {
                    to: add(&mut result, ids, p, PointRole::Anchor)?,
                },
                CurveCommand::Cubic(a, b, p) => SegmentKind::Cubic {
                    handle1: add(&mut result, ids, a, PointRole::Handle)?,
                    handle2: add(&mut result, ids, b, PointRole::Handle)?,
                    to: add(&mut result, ids, p, PointRole::Anchor)?,
                },
                CurveCommand::Close => SegmentKind::Close,
                CurveCommand::Move(_) => unreachable!(),
            };
            let segment = Segment {
                id: ids.allocate()?,
                kind,
            };
            result.contours.last_mut().unwrap().segments.push(segment);
        }
        result.validate()?;
        Ok(result)
    }

    pub fn path(&self) -> Result<BezPath> {
        let mut path = BezPath::new();
        let get = |id| {
            self.points
                .get(&id)
                .map(|p| point(p.position))
                .with_context(|| format!("Missing point {id} in geometry {}", self.id))
        };
        for contour in &self.contours {
            path.move_to(get(contour.start)?);
            for segment in &contour.segments {
                match segment.kind {
                    SegmentKind::Line { to } => path.line_to(get(to)?),
                    SegmentKind::Cubic {
                        handle1,
                        handle2,
                        to,
                    } => path.curve_to(get(handle1)?, get(handle2)?, get(to)?),
                    SegmentKind::Close => path.close_path(),
                }
            }
        }
        Ok(path)
    }

    pub fn all_ids(&self) -> Vec<Id> {
        let mut ids = vec![self.id];
        ids.extend(self.points.keys().copied());
        for contour in &self.contours {
            ids.push(contour.id);
            ids.extend(contour.segments.iter().map(|s| s.id));
        }
        ids
    }

    pub fn validate(&self) -> Result<()> {
        ensure!(
            self.id > 0 && self.points.len() <= 100_000 && self.contours.len() <= 25_000,
            "Geometry size or ID is invalid"
        );
        let mut used = BTreeSet::new();
        for (id, p) in &self.points {
            ensure!(
                *id > 0
                    && p.position
                        .iter()
                        .all(|v| v.is_finite() && v.abs() <= 1_000_000.),
                "Invalid point {id}"
            );
        }
        let check = |id, role| -> Result<()> {
            ensure!(
                self.points.get(&id).is_some_and(|p| p.role == role),
                "Missing point {id} or wrong point role"
            );
            Ok(())
        };
        for contour in &self.contours {
            check(contour.start, PointRole::Anchor)?;
            used.insert(contour.start);
            for (index, segment) in contour.segments.iter().enumerate() {
                match segment.kind {
                    SegmentKind::Line { to } => {
                        check(to, PointRole::Anchor)?;
                        used.insert(to);
                    }
                    SegmentKind::Cubic {
                        handle1,
                        handle2,
                        to,
                    } => {
                        check(handle1, PointRole::Handle)?;
                        check(handle2, PointRole::Handle)?;
                        check(to, PointRole::Anchor)?;
                        used.extend([handle1, handle2, to]);
                    }
                    SegmentKind::Close => ensure!(
                        index + 1 == contour.segments.len(),
                        "Close must end its contour"
                    ),
                }
            }
        }
        ensure!(
            used.len() == self.points.len(),
            "Geometry contains unreferenced points"
        );
        let all = self.all_ids();
        let unique: BTreeSet<_> = all.iter().copied().collect();
        ensure!(
            all.len() == unique.len() && unique.first().is_none_or(|id| *id > 0),
            "Duplicate geometry IDs"
        );
        Ok(())
    }

    pub fn remapped(&self, ids: &mut Ids) -> Result<Self> {
        let mut mapping = BTreeMap::new();
        for old in self.all_ids() {
            mapping.insert(old, ids.allocate()?);
        }
        let get = |id| mapping[&id];
        Ok(Self {
            id: get(self.id),
            points: self
                .points
                .iter()
                .map(|(id, p)| (get(*id), p.clone()))
                .collect(),
            contours: self
                .contours
                .iter()
                .map(|c| Contour {
                    id: get(c.id),
                    start: get(c.start),
                    segments: c
                        .segments
                        .iter()
                        .map(|s| Segment {
                            id: get(s.id),
                            kind: match s.kind {
                                SegmentKind::Line { to } => SegmentKind::Line { to: get(to) },
                                SegmentKind::Cubic {
                                    handle1,
                                    handle2,
                                    to,
                                } => SegmentKind::Cubic {
                                    handle1: get(handle1),
                                    handle2: get(handle2),
                                    to: get(to),
                                },
                                SegmentKind::Close => SegmentKind::Close,
                            },
                        })
                        .collect(),
                })
                .collect(),
        })
    }

    pub fn move_targets(
        &self,
        id: PointId,
        target: [f64; 2],
        follow_handles: bool,
    ) -> Result<Vec<(PointId, [f64; 2])>> {
        let source = self
            .points
            .get(&id)
            .context("Selected point no longer exists")?;
        let mut targets = BTreeMap::from([(id, target)]);
        if follow_handles && source.role == PointRole::Anchor {
            let delta = [
                target[0] - source.position[0],
                target[1] - source.position[1],
            ];
            for contour in &self.contours {
                let mut from = contour.start;
                for segment in &contour.segments {
                    match segment.kind {
                        SegmentKind::Cubic {
                            handle1,
                            handle2,
                            to,
                        } => {
                            for handle in [
                                (from == id).then_some(handle1),
                                (to == id).then_some(handle2),
                            ]
                            .into_iter()
                            .flatten()
                            {
                                let p = &self.points[&handle];
                                targets.insert(
                                    handle,
                                    [p.position[0] + delta[0], p.position[1] + delta[1]],
                                );
                            }
                            from = to;
                        }
                        SegmentKind::Line { to } => from = to,
                        SegmentKind::Close => from = contour.start,
                    }
                }
            }
        }
        if targets
            .values()
            .flatten()
            .any(|v| !v.is_finite() || v.abs() > 1_000_000.)
        {
            bail!("Point movement exceeds the supported coordinate range");
        }
        Ok(targets.into_iter().collect())
    }
}
