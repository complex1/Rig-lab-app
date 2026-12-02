use super::*;
use kurbo::{Affine, Point};
#[derive(Clone, Debug)]
pub struct ChainSolution {
    pub pose: BonePose,
    pub scales: BTreeMap<BoneId, f64>,
    pub error: f64,
}
#[derive(Clone, Copy, Debug)]
pub struct ChainSettings {
    pub max_stretch: f64,
    pub iterations: u32,
    pub bend: Option<bool>,
}
impl Skeleton {
    pub fn chain(&self, root: BoneId, tip: BoneId) -> Result<Vec<BoneId>> {
        let mut result = Vec::new();
        let mut current = tip;
        loop {
            let bone = self.bones.get(&current).context("IK bone is missing")?;
            result.push(current);
            ensure!(result.len() <= 64, "IK chain exceeds hierarchy limit");
            if current == root {
                break;
            }
            let parent = bone
                .parent
                .context("IK root must be an ancestor of its tip")?;
            let p = self.bones.get(&parent).context("IK parent is missing")?;
            ensure!(
                (point(bone.origin) - Point::new(p.length, 0.)).hypot() < 1e-5,
                "IK requires child heads attached to parent tips"
            );
            current = parent;
        }
        result.reverse();
        Ok(result)
    }
    pub fn frames_with_lengths(
        &self,
        pose: &BonePose,
        scales: &BTreeMap<Id, f64>,
    ) -> Result<BTreeMap<Id, Affine>> {
        if scales.is_empty() {
            return self.frames(pose);
        }
        fn get(
            s: &Skeleton,
            id: Id,
            pose: &BonePose,
            scales: &BTreeMap<Id, f64>,
            frames: &mut BTreeMap<Id, Affine>,
            active: &mut BTreeSet<Id>,
        ) -> Result<Affine> {
            if let Some(frame) = frames.get(&id) {
                return Ok(*frame);
            }
            ensure!(
                active.len() < 64 && active.insert(id),
                "Invalid scaled bone hierarchy"
            );
            let b = s.bones.get(&id).context("Missing bone")?;
            let parent = b
                .parent
                .map(|p| get(s, p, pose, scales, frames, active))
                .transpose()?
                .unwrap_or(Affine::IDENTITY);
            let mut origin = b.origin;
            if let Some(p) = b.parent
                && (point(origin) - Point::new(s.bones[&p].length, 0.)).hypot() < 1e-5
            {
                origin[0] *= scales.get(&p).copied().unwrap_or(1.);
            }
            let frame = parent
                * Affine::translate((origin[0], origin[1]))
                * Affine::rotate(b.angle + b.clamped(*pose.get(&id).unwrap_or(&0.)));
            active.remove(&id);
            frames.insert(id, frame);
            Ok(frame)
        }
        let mut frames = BTreeMap::new();
        let mut active = BTreeSet::new();
        for id in self.bones.keys() {
            get(self, *id, pose, scales, &mut frames, &mut active)?;
        }
        Ok(frames)
    }
    pub fn solve_chain(
        &self,
        root: BoneId,
        tip: BoneId,
        target: Point,
        pose: &BonePose,
        max_stretch: f64,
        iterations: u32,
    ) -> Result<ChainSolution> {
        self.solve_chain_with(
            root,
            tip,
            target,
            pose,
            ChainSettings {
                max_stretch,
                iterations,
                bend: None,
            },
        )
    }
    pub fn solve_chain_with(
        &self,
        root: BoneId,
        tip: BoneId,
        target: Point,
        pose: &BonePose,
        settings: ChainSettings,
    ) -> Result<ChainSolution> {
        let ChainSettings {
            max_stretch,
            iterations,
            bend,
        } = settings;
        ensure!(
            target.x.is_finite()
                && target.y.is_finite()
                && max_stretch.is_finite()
                && (1. ..=3.).contains(&max_stretch)
                && (1..=128).contains(&iterations),
            "Invalid chain solver settings"
        );
        let chain = self.chain(root, tip)?;
        ensure!(
            chain.len() >= 2 && chain.len() <= 32,
            "IK requires 2–32 bones"
        );
        let frames = self.frames(pose)?;
        let head = frames[&root] * Point::ZERO;
        let length: f64 = chain.iter().map(|id| self.bones[id].length).sum();
        let stretch = ((target - head).hypot() / length).clamp(1., max_stretch);
        let scales = if stretch > 1. + 1e-12 {
            chain.iter().map(|id| (*id, stretch)).collect()
        } else {
            BTreeMap::new()
        };
        let wrap = |angle: f64| {
            (angle + std::f64::consts::PI).rem_euclid(std::f64::consts::TAU) - std::f64::consts::PI
        };
        let constrain = |id: Id, angle: f64| {
            let bone = &self.bones[&id];
            let mut angle = angle;
            if id == chain[1]
                && let Some(positive) = bend
            {
                let relative = wrap(bone.angle + angle);
                let bounded = if positive {
                    relative.clamp(0., std::f64::consts::PI)
                } else {
                    relative.clamp(-std::f64::consts::PI, 0.)
                };
                angle = wrap(angle + bounded - relative);
            }
            bone.clamped(angle)
        };
        let mut pose = pose.clone();
        let extended = (target - head).hypot() >= length * stretch - 1e-7;
        if extended {
            let direction = (target - head).y.atan2((target - head).x);
            for id in &chain {
                let frames = self.frames_with_lengths(&pose, &scales)?;
                let bone = &self.bones[id];
                let parent_angle = bone.parent.map_or(0., |p| {
                    let m = frames[&p].as_coeffs();
                    m[1].atan2(m[0])
                });
                pose.insert(
                    *id,
                    constrain(*id, wrap(direction - parent_angle - bone.angle)),
                );
            }
        } else if let Some(positive) = bend {
            // A deterministic two-link seed treats the trailing links as one straight limb.
            // CCD then refines within the requested bend side and authored limits.
            let upper = self.bones[&chain[0]].length * stretch;
            let lower = length * stretch - upper;
            let delta = target - head;
            let distance = delta.hypot().clamp((upper - lower).abs(), upper + lower);
            let elbow = ((distance * distance - upper * upper - lower * lower)
                / (2. * upper * lower))
                .clamp(-1., 1.)
                .acos()
                * if positive { 1. } else { -1. };
            let shoulder =
                delta.y.atan2(delta.x) - (lower * elbow.sin()).atan2(upper + lower * elbow.cos());
            let root_bone = &self.bones[&root];
            let parent_angle = root_bone.parent.map_or(0., |id| {
                let m = frames[&id].as_coeffs();
                m[1].atan2(m[0])
            });
            pose.insert(
                root,
                constrain(root, wrap(shoulder - parent_angle - root_bone.angle)),
            );
            for (index, id) in chain.iter().enumerate().skip(1) {
                let relative = if index == 1 { elbow } else { 0. };
                pose.insert(*id, constrain(*id, wrap(relative - self.bones[id].angle)));
            }
        }
        let tip_length = self.bones[&tip].length * stretch;
        for _ in 0..iterations {
            for id in chain.iter().rev() {
                let frames = self.frames_with_lengths(&pose, &scales)?;
                let pivot = frames[id] * Point::ZERO;
                let end = frames[&tip] * Point::new(tip_length, 0.);
                let a = end - pivot;
                let b = target - pivot;
                if a.hypot() > 1e-10 && b.hypot() > 1e-10 {
                    let delta = a.cross(b).atan2(a.dot(b));
                    let current = pose.get(id).copied().unwrap_or(0.);
                    let angle = (current + delta + std::f64::consts::PI)
                        .rem_euclid(std::f64::consts::TAU)
                        - std::f64::consts::PI;
                    pose.insert(*id, constrain(*id, angle));
                }
            }
            let end = self.frames_with_lengths(&pose, &scales)?[&tip] * Point::new(tip_length, 0.);
            if (end - target).hypot() < 1e-5 {
                break;
            }
        }
        let end = self.frames_with_lengths(&pose, &scales)?[&tip] * Point::new(tip_length, 0.);
        Ok(ChainSolution {
            pose,
            scales,
            error: (end - target).hypot(),
        })
    }
}
