use crate::*;
use anyhow::{Context, Result, ensure};
use kurbo::{Affine, BezPath, ParamCurveNearest, PathEl, Point, Vec2};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

pub type BoneId = Id;
pub type BonePose = BTreeMap<BoneId, f64>;
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct Bone {
    pub id: BoneId,
    pub name: String,
    pub parent: Option<BoneId>,
    /// Position in the parent's rest head coordinate frame (document space for roots).
    pub origin: [f64; 2],
    pub angle: f64,
    pub length: f64,
    /// Pose-angle bounds, relative to the rest orientation, in radians.
    pub limits: Option<[f64; 2]>,
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct Influence {
    pub bone: BoneId,
    pub weight: f64,
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub enum Binding {
    Rigid(BoneId),
    LegacySpatial {
        upper: BoneId,
        lower: BoneId,
        rig: Rig,
    },
    Weighted {
        allowed: Vec<BoneId>,
        weights: BTreeMap<PointId, Vec<Influence>>,
    },
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct BoneKey {
    pub frame: u32,
    pub pose: BonePose,
}
#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq)]
pub struct Skeleton {
    pub bones: BTreeMap<BoneId, Bone>,
    pub pose: BonePose,
    pub bindings: BTreeMap<NodeId, Binding>,
    pub keys: Vec<BoneKey>,
}
impl Bone {
    pub fn clamped(&self, value: f64) -> f64 {
        self.limits
            .map_or(value, |[min, max]| value.clamp(min, max))
    }
}
pub fn normalize_weights(weights: Vec<Influence>) -> Result<Vec<Influence>> {
    let mut merged = BTreeMap::<Id, f64>::new();
    for i in weights {
        ensure!(
            i.weight.is_finite() && i.weight >= 0.,
            "Weights must be finite and nonnegative"
        );
        *merged.entry(i.bone).or_default() += i.weight;
    }
    let total: f64 = merged.values().sum();
    ensure!(
        total.is_finite() && total > 1e-12,
        "At least one weight must be positive"
    );
    Ok(merged
        .into_iter()
        .filter(|(_, w)| *w > 0.)
        .map(|(bone, w)| Influence {
            bone,
            weight: w / total,
        })
        .collect())
}
impl Skeleton {
    pub fn frames(&self, pose: &BonePose) -> Result<BTreeMap<Id, Affine>> {
        fn frame(
            s: &Skeleton,
            id: Id,
            pose: &BonePose,
            result: &mut BTreeMap<Id, Affine>,
            active: &mut BTreeSet<Id>,
        ) -> Result<Affine> {
            if let Some(value) = result.get(&id) {
                return Ok(*value);
            }
            ensure!(
                active.len() < 64 && active.insert(id),
                "Bone hierarchy contains a cycle or exceeds 64 levels"
            );
            let bone = s.bones.get(&id).context("Parent bone no longer exists")?;
            let parent = bone
                .parent
                .map(|p| frame(s, p, pose, result, active))
                .transpose()?
                .unwrap_or(Affine::IDENTITY);
            let angle = bone.angle + bone.clamped(*pose.get(&id).unwrap_or(&0.));
            let world = parent
                * Affine::translate((bone.origin[0], bone.origin[1]))
                * Affine::rotate(angle);
            active.remove(&id);
            result.insert(id, world);
            Ok(world)
        }
        let mut result = BTreeMap::new();
        let mut active = BTreeSet::new();
        for id in self.bones.keys() {
            frame(self, *id, pose, &mut result, &mut active)?;
        }
        Ok(result)
    }
    pub fn rest_frames(&self) -> Result<BTreeMap<Id, Affine>> {
        self.frames(&BonePose::new())
    }
    pub fn skin_matrices(&self, pose: &BonePose) -> Result<BTreeMap<Id, Affine>> {
        let rest = self.rest_frames()?;
        Ok(self
            .frames(pose)?
            .into_iter()
            .map(|(id, frame)| (id, frame * rest[&id].inverse()))
            .collect())
    }
    pub fn sample(&self, frame: f64) -> BonePose {
        let Some(first) = self.keys.first() else {
            return self.pose.clone();
        };
        if frame <= first.frame as f64 {
            return first.pose.clone();
        }
        for pair in self.keys.windows(2) {
            if frame <= pair[1].frame as f64 {
                let t = (frame - pair[0].frame as f64) / (pair[1].frame - pair[0].frame) as f64;
                let t = t * t * (3. - 2. * t);
                return self
                    .bones
                    .keys()
                    .map(|id| {
                        (
                            *id,
                            pair[0].pose.get(id).copied().unwrap_or(0.) * (1. - t)
                                + pair[1].pose.get(id).copied().unwrap_or(0.) * t,
                        )
                    })
                    .collect();
            }
        }
        self.keys.last().unwrap().pose.clone()
    }
    pub fn validate(&self, doc: &Document, used: &mut BTreeSet<Id>) -> Result<()> {
        ensure!(self.bones.len() <= 512, "Skeleton exceeds 512 bones");
        for (id, bone) in &self.bones {
            ensure!(
                *id == bone.id && *id > 0 && used.insert(*id),
                "Invalid or duplicate bone ID"
            );
            ensure!(
                bone.name.len() <= 1024
                    && bone.origin.iter().all(|v| v.is_finite() && v.abs() <= 1e6)
                    && bone.angle.is_finite()
                    && bone.angle.abs() <= 1e6
                    && bone.length.is_finite()
                    && (0.01..=10000.).contains(&bone.length),
                "Invalid bone setup"
            );
            if let Some([min, max]) = bone.limits {
                ensure!(
                    min.is_finite()
                        && max.is_finite()
                        && min <= 0.
                        && max >= 0.
                        && min >= -std::f64::consts::TAU
                        && max <= std::f64::consts::TAU,
                    "Angle limits must include the rest pose and stay within ±360°"
                );
            }
        }
        self.rest_frames()?;
        let valid_pose = |pose: &BonePose| {
            pose.iter().all(|(id, angle)| {
                self.bones.contains_key(id) && angle.is_finite() && angle.abs() <= 1e6
            })
        };
        ensure!(
            valid_pose(&self.pose)
                && self.keys.len() <= 10000
                && self.keys.windows(2).all(|k| k[0].frame < k[1].frame)
                && self.keys.iter().all(|key| valid_pose(&key.pose)),
            "Invalid skeleton pose or keys"
        );
        for (node, binding) in &self.bindings {
            self.validate_binding(doc, *node, binding)?;
        }
        Ok(())
    }
    pub fn validate_binding(&self, doc: &Document, node: NodeId, binding: &Binding) -> Result<()> {
        let n = doc
            .root
            .find(node)
            .context("Binding references a missing layer")?;
        let Content::Path { geometry, .. } = n.content else {
            anyhow::bail!("Only vector shapes support skeletal binding");
        };
        match binding {
            Binding::LegacySpatial { upper, lower, rig } => {
                ensure!(
                    self.bones.contains_key(upper) && self.bones.contains_key(lower),
                    "Legacy spatial binding references a missing bone"
                );
                rig.validate()?;
            }
            Binding::Rigid(id) => ensure!(
                self.bones.contains_key(id),
                "Rigid binding references a missing bone"
            ),
            Binding::Weighted { allowed, weights } => {
                let set: BTreeSet<_> = allowed.iter().copied().collect();
                ensure!(
                    !set.is_empty()
                        && set.len() == allowed.len()
                        && set.iter().all(|id| self.bones.contains_key(id)),
                    "Invalid allowed-bone set"
                );
                let g = doc.geometry(geometry)?;
                ensure!(
                    weights.len() == g.points.len()
                        && g.points.keys().all(|id| weights.contains_key(id)),
                    "Binding point identities do not match the geometry"
                );
                for w in weights.values() {
                    let ids: BTreeSet<_> = w.iter().map(|i| i.bone).collect();
                    ensure!(
                        !w.is_empty()
                            && ids.len() == w.len()
                            && w.iter().all(|i| set.contains(&i.bone)
                                && i.weight.is_finite()
                                && i.weight > 0.)
                            && (w.iter().map(|i| i.weight).sum::<f64>() - 1.).abs() < 1e-8,
                        "Weights must be normalized and use allowed bones"
                    );
                }
            }
        }
        Ok(())
    }
    /// Analytic two-link seed followed by bounded coordinate descent for angle limits.
    pub fn solve_ik(
        &self,
        tip: BoneId,
        target: Point,
        positive: bool,
        pose: &BonePose,
    ) -> Result<BonePose> {
        ensure!(
            target.x.is_finite() && target.y.is_finite(),
            "Invalid IK target"
        );
        let lower = self.bones.get(&tip).context("Select a tip bone")?;
        let upper = self
            .bones
            .get(&lower.parent.context("Two-bone IK needs a parent bone")?)
            .context("Missing parent bone")?;
        ensure!(
            (point(lower.origin) - Point::new(upper.length, 0.)).hypot() < 1e-5,
            "Two-bone IK requires the child head at the parent tip; use FK for offset bones"
        );
        let frames = self.frames(pose)?;
        let head = frames[&upper.id] * Point::ZERO;
        let d = target - head;
        let distance = d.hypot().clamp(
            (upper.length - lower.length).abs(),
            upper.length + lower.length,
        );
        let elbow = ((distance * distance - upper.length.powi(2) - lower.length.powi(2))
            / (2. * upper.length * lower.length))
            .clamp(-1., 1.)
            .acos()
            * if positive { 1. } else { -1. };
        let parent_angle = upper.parent.map_or(0., |id| {
            let m = frames[&id].as_coeffs();
            m[1].atan2(m[0])
        });
        let shoulder = d.y.atan2(d.x)
            - (lower.length * elbow.sin()).atan2(upper.length + lower.length * elbow.cos());
        let wrap = |a: f64| {
            (a + std::f64::consts::PI).rem_euclid(std::f64::consts::TAU) - std::f64::consts::PI
        };
        let mut result = pose.clone();
        result.insert(
            upper.id,
            upper.clamped(wrap(shoulder - parent_angle - upper.angle)),
        );
        result.insert(lower.id, lower.clamped(wrap(elbow - lower.angle)));
        // Unconstrained analytic result is exact. With constraints, reduce endpoint error without violating limits.
        if upper.limits.is_some() || lower.limits.is_some() {
            for _ in 0..24 {
                for id in [lower.id, upper.id] {
                    let frames = self.frames(&result)?;
                    let pivot = frames[&id] * Point::ZERO;
                    let end = frames[&lower.id] * Point::new(lower.length, 0.);
                    let a = end - pivot;
                    let b = target - pivot;
                    if a.hypot() > 1e-10 && b.hypot() > 1e-10 {
                        let delta = a.cross(b).atan2(a.dot(b));
                        let bone = &self.bones[&id];
                        let angle = result[&id];
                        result.insert(id, bone.clamped(wrap(angle + delta)));
                    }
                }
            }
        }
        Ok(result)
    }
}

impl Document {
    pub fn auto_binding(&self, node: NodeId, allowed: Vec<BoneId>) -> Result<Binding> {
        let Content::Path { geometry, .. } = self
            .root
            .find(node)
            .context("Layer no longer exists")?
            .content
        else {
            anyhow::bail!("Select a vector shape");
        };
        let set: BTreeSet<_> = allowed.iter().copied().collect();
        ensure!(
            !allowed.is_empty()
                && set.len() == allowed.len()
                && allowed
                    .iter()
                    .all(|id| self.skeleton.bones.contains_key(id)),
            "Choose at least one distinct allowed bone"
        );
        let frames = self.skeleton.rest_frames()?;
        let world = self.world_transform(node)?;
        let mut weights = BTreeMap::new();
        for (id, p) in &self.geometry(geometry)?.points {
            let p = world * point(p.position);
            let mut distances: Vec<_> = allowed
                .iter()
                .map(|id| {
                    let bone = &self.skeleton.bones[id];
                    let local = frames[id].inverse() * p;
                    let distance = (local - Point::new(local.x.clamp(0., bone.length), 0.)).hypot();
                    (*id, distance)
                })
                .collect();
            distances.sort_by(|a, b| a.1.total_cmp(&b.1));
            let nearest = distances[0].1;
            let influences = distances
                .into_iter()
                .take(4)
                .map(|(bone, d)| Influence {
                    bone,
                    weight: ((nearest + 8.) / (d + 8.)).powi(4),
                })
                .collect();
            weights.insert(*id, normalize_weights(influences)?);
        }
        Ok(Binding::Weighted { allowed, weights })
    }
    pub fn adopt_legacy_rig_exact(&mut self) -> Result<()> {
        if !self.skeleton.bones.is_empty() {
            return Ok(());
        }
        self.adopt_legacy_rig()?;
        let ids: Vec<_> = self.skeleton.bones.keys().copied().collect();
        if ids.len() == 2 {
            for binding in self.skeleton.bindings.values_mut() {
                *binding = Binding::LegacySpatial {
                    upper: ids[0],
                    lower: ids[1],
                    rig: self.rig.clone(),
                };
            }
        }
        Ok(())
    }
    /// Upgrade old demonstration bindings, keeping geometry and layer identities.
    pub fn adopt_legacy_rig(&mut self) -> Result<()> {
        if !self.skeleton.bones.is_empty() {
            return Ok(());
        }
        let mut bound = Vec::new();
        self.root.visit(0, &mut |node, _| {
            if let Content::Path {
                bound: true,
                geometry,
                ..
            } = node.content
            {
                bound.push((node.id, geometry));
            }
        });
        if bound.is_empty() {
            return Ok(());
        }
        let a = self.ids.allocate()?;
        let b = self.ids.allocate()?;
        self.skeleton.bones.insert(
            a,
            Bone {
                id: a,
                name: "Upper arm".into(),
                parent: None,
                origin: self.rig.origin,
                angle: 0.,
                length: self.rig.upper,
                limits: None,
            },
        );
        self.skeleton.bones.insert(
            b,
            Bone {
                id: b,
                name: "Forearm".into(),
                parent: Some(a),
                origin: [self.rig.upper, 0.],
                angle: 0.,
                length: self.rig.lower,
                limits: None,
            },
        );
        self.skeleton.pose = BTreeMap::from([(a, self.pose.shoulder), (b, self.pose.elbow)]);
        self.skeleton.keys = self
            .keys
            .iter()
            .map(|k| BoneKey {
                frame: k.frame,
                pose: BTreeMap::from([(a, k.pose.shoulder), (b, k.pose.elbow)]),
            })
            .collect();
        for (id, geometry) in bound {
            let world = self.world_transform(id)?;
            let weights = self
                .geometry(geometry)?
                .points
                .iter()
                .map(|(id, p)| {
                    let weight = self.rig.weight(world * point(p.position));
                    Ok((
                        *id,
                        normalize_weights(vec![
                            Influence {
                                bone: a,
                                weight: 1. - weight,
                            },
                            Influence { bone: b, weight },
                        ])?,
                    ))
                })
                .collect::<Result<_>>()?;
            self.skeleton.bindings.insert(
                id,
                Binding::Weighted {
                    allowed: vec![a, b],
                    weights,
                },
            );
            if let Content::Path { bound, .. } = &mut self.root.find_mut(id).unwrap().content {
                *bound = false;
            }
        }
        self.keys.clear();
        Ok(())
    }
}

/// Per-frame binding evaluator. Artwork transforms are applied before skeletal skinning.
pub struct Skin<'a> {
    pub geometry: &'a Geometry,
    pub binding: &'a Binding,
    pub world: Affine,
    pub matrices: &'a BTreeMap<Id, Affine>,
}
impl Skin<'_> {
    fn blend(&self, p: Point, influences: impl IntoIterator<Item = Influence>) -> Point {
        let world = self.world * p;
        influences
            .into_iter()
            .fold(Vec2::ZERO, |sum, i| {
                sum + (self.matrices[&i.bone] * world).to_vec2() * i.weight
            })
            .to_point()
    }
    pub fn point_matrix(&self, id: PointId) -> Result<Affine> {
        let p = point(
            self.geometry
                .points
                .get(&id)
                .context("Point is missing")?
                .position,
        );
        let influences = match self.binding {
            Binding::Rigid(bone) => vec![Influence {
                bone: *bone,
                weight: 1.,
            }],
            Binding::Weighted { weights, .. } => weights[&id].clone(),
            Binding::LegacySpatial { .. } => self.influences_at(p, &[], &[]),
        };
        let mut coefficients = [0.; 6];
        for influence in influences {
            let matrix = (self.matrices[&influence.bone] * self.world).as_coeffs();
            for i in 0..6 {
                coefficients[i] += matrix[i] * influence.weight;
            }
        }
        Ok(Affine::new(coefficients))
    }
    pub fn point(&self, id: PointId) -> Point {
        let p = point(self.geometry.points[&id].position);
        match self.binding {
            Binding::Rigid(bone) => self.matrices[bone] * self.world * p,
            Binding::Weighted { weights, .. } => self.blend(p, weights[&id].clone()),
            Binding::LegacySpatial { .. } => self.blend(p, self.influences_at(p, &[], &[])),
        }
    }
    fn influences_at(&self, p: Point, ids: &[Id], coefficients: &[f64]) -> Vec<Influence> {
        if let Binding::LegacySpatial { upper, lower, rig } = self.binding {
            let weight = rig.weight(self.world * p);
            vec![
                Influence {
                    bone: *upper,
                    weight: 1. - weight,
                },
                Influence {
                    bone: *lower,
                    weight,
                },
            ]
        } else {
            self.mix(ids, coefficients)
        }
    }
    fn mix(&self, ids: &[PointId], coefficients: &[f64]) -> Vec<Influence> {
        let Binding::Weighted { weights, .. } = self.binding else {
            unreachable!()
        };
        let mut result = BTreeMap::<Id, f64>::new();
        for (id, c) in ids.iter().zip(coefficients) {
            for i in &weights[id] {
                *result.entry(i.bone).or_default() += c * i.weight;
            }
        }
        result
            .into_iter()
            .map(|(bone, weight)| Influence { bone, weight })
            .collect()
    }
    fn segment_ids(&self) -> Vec<Vec<Id>> {
        let mut result = Vec::new();
        for c in &self.geometry.contours {
            let mut from = c.start;
            for s in &c.segments {
                let ids = match s.kind {
                    SegmentKind::Line { to } => vec![from, to],
                    SegmentKind::Cubic {
                        handle1,
                        handle2,
                        to,
                    } => vec![from, handle1, handle2, to],
                    SegmentKind::Close => vec![from, c.start],
                };
                from = *ids.last().unwrap();
                result.push(ids);
            }
        }
        result
    }
    fn coefficients(n: usize, t: f64) -> Vec<f64> {
        if n == 2 {
            vec![1. - t, t]
        } else {
            let u = 1. - t;
            vec![u.powi(3), 3. * u * u * t, 3. * u * t * t, t.powi(3)]
        }
    }
    pub fn path(&self) -> Result<BezPath> {
        let source = self.geometry.path()?;
        if let Binding::Rigid(bone) = self.binding {
            return Ok(self.matrices[bone] * self.world * source);
        }
        let mut result = BezPath::new();
        let mut all = self.segment_ids().into_iter();
        let mut from = Point::ZERO;
        let mut start = Point::ZERO;
        let mut contours = self.geometry.contours.iter();
        for el in source.elements() {
            if let PathEl::MoveTo(p) = *el {
                // Contour starts carry their own authored weights, including empty contours.
                let contour = contours.next().context("Contour mapping failed")?;
                result.move_to(self.point(contour.start));
                from = p;
                start = p;
                continue;
            }
            let ids = all.next().context("Geometry segment mapping failed")?;
            let (to, controls) = match *el {
                PathEl::LineTo(p) => (p, vec![from, p]),
                PathEl::CurveTo(a, b, p) => (p, vec![from, a, b, p]),
                PathEl::ClosePath => (start, vec![from, start]),
                _ => unreachable!(),
            };
            let length: f64 = controls
                .windows(2)
                .map(|p| (self.world * p[1] - self.world * p[0]).hypot())
                .sum();
            let steps = ((length / 3.).ceil() as usize).clamp(1, 8192);
            for i in 1..=steps {
                let coefficients = Self::coefficients(ids.len(), i as f64 / steps as f64);
                let p = controls
                    .iter()
                    .zip(&coefficients)
                    .fold(Vec2::ZERO, |v, (p, c)| v + p.to_vec2() * *c)
                    .to_point();
                result.line_to(self.blend(p, self.influences_at(p, &ids, &coefficients)));
            }
            if matches!(el, PathEl::ClosePath) {
                result.close_path();
            }
            from = to;
        }
        Ok(result)
    }
    /// Expanded stroke offsets use the nearest source-curve parameter's interpolated weights.
    pub fn warped_outline(&self, outline: &BezPath) -> Result<BezPath> {
        if let Binding::Rigid(bone) = self.binding {
            return Ok(self.matrices[bone] * self.world * outline);
        }
        let ids = self.segment_ids();
        let segments: Vec<kurbo::PathSeg> = ids
            .iter()
            .map(|ids| {
                let p: Vec<_> = ids
                    .iter()
                    .map(|id| point(self.geometry.points[id].position))
                    .collect();
                if p.len() == 2 {
                    kurbo::Line::new(p[0], p[1]).into()
                } else {
                    kurbo::CubicBez::new(p[0], p[1], p[2], p[3]).into()
                }
            })
            .collect();
        if segments.is_empty() {
            return Ok(self.world * outline);
        }
        let deform = |p: Point| {
            let (index, nearest) = segments
                .iter()
                .enumerate()
                .map(|(i, s)| (i, s.nearest(p, 0.05)))
                .min_by(|a, b| a.1.distance_sq.total_cmp(&b.1.distance_sq))
                .unwrap();
            self.blend(
                p,
                self.influences_at(
                    p,
                    &ids[index],
                    &Self::coefficients(ids[index].len(), nearest.t),
                ),
            )
        };
        let mut result = BezPath::new();
        let mut current = Point::ZERO;
        let mut start = Point::ZERO;
        kurbo::flatten(outline.iter(), 0.2, |el| match el {
            PathEl::MoveTo(p) => {
                result.move_to(deform(p));
                current = p;
                start = p;
            }
            PathEl::LineTo(p) => {
                let steps = (((self.world * p - self.world * current).hypot() / 3.).ceil()
                    as usize)
                    .clamp(1, 8192);
                for i in 1..=steps {
                    result.line_to(deform(current.lerp(p, i as f64 / steps as f64)));
                }
                current = p;
            }
            PathEl::ClosePath => {
                let steps = (((self.world * start - self.world * current).hypot() / 3.).ceil()
                    as usize)
                    .clamp(1, 8192);
                for i in 1..=steps {
                    result.line_to(deform(current.lerp(start, i as f64 / steps as f64)));
                }
                result.close_path();
                current = start;
            }
            _ => unreachable!(),
        });
        Ok(result)
    }
}
