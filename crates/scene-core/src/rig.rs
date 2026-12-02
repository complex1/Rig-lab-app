use crate::point;
use anyhow::{Result, ensure};
use kurbo::{Affine, BezPath, PathEl, Point, Vec2};
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, Default, Serialize, Deserialize, PartialEq)]
pub struct Pose {
    pub shoulder: f64,
    pub elbow: f64,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct Rig {
    pub origin: [f64; 2],
    pub upper: f64,
    pub lower: f64,
    pub blend: f64,
}

impl Rig {
    pub fn validate(&self) -> Result<()> {
        ensure!(
            self.origin
                .iter()
                .all(|v| v.is_finite() && v.abs() <= 1_000_000.)
                && self.upper.is_finite()
                && (0.01..=10_000.).contains(&self.upper)
                && self.lower.is_finite()
                && (0.01..=10_000.).contains(&self.lower)
                && self.blend.is_finite()
                && (0.01..=10_000.).contains(&self.blend),
            "Invalid demonstration rig"
        );
        Ok(())
    }
    pub fn joints(&self, pose: Pose) -> [Point; 3] {
        let root = point(self.origin);
        let elbow = root + Vec2::from_angle(pose.shoulder) * self.upper;
        let tip = elbow + Vec2::from_angle(pose.shoulder + pose.elbow) * self.lower;
        [root, elbow, tip]
    }

    pub fn weight(&self, point: Point) -> f64 {
        let t = ((point.x - self.origin[0] - self.upper + self.blend) / (2. * self.blend))
            .clamp(0., 1.);
        t * t * (3. - 2. * t)
    }

    pub fn deform(&self, point: Point, pose: Pose) -> Point {
        let [root, elbow, _] = self.joints(pose);
        let rest_elbow = Point::new(root.x + self.upper, root.y);
        let upper = root + (Affine::rotate(pose.shoulder) * (point - root).to_point()).to_vec2();
        let lower = elbow
            + (Affine::rotate(pose.shoulder + pose.elbow) * (point - rest_elbow).to_point())
                .to_vec2();
        upper.lerp(lower, self.weight(point))
    }

    pub fn solve_ik(&self, target: Point, bend_positive: bool) -> Pose {
        let delta = target - point(self.origin);
        let distance = delta.hypot().clamp(
            (self.upper - self.lower).abs() + 1e-6,
            self.upper + self.lower - 1e-6,
        );
        let cosine = ((distance * distance - self.upper * self.upper - self.lower * self.lower)
            / (2. * self.upper * self.lower))
            .clamp(-1., 1.);
        let elbow = cosine.acos() * if bend_positive { 1. } else { -1. };
        let shoulder = delta.y.atan2(delta.x)
            - (self.lower * elbow.sin()).atan2(self.upper + self.lower * elbow.cos());
        Pose { shoulder, elbow }
    }

    pub fn evaluated_path(&self, curve: &BezPath, transform: Affine, pose: Pose) -> BezPath {
        // Subdivide the original curve, then evaluate skinning at every new sample.
        // This does not resample a cubic whose control points were already warped.
        let source = transform * curve;
        let mut result = BezPath::new();
        let mut current = Point::ZERO;
        let mut start = Point::ZERO;
        for element in source.elements() {
            match *element {
                PathEl::MoveTo(p) => {
                    result.move_to(self.deform(p, pose));
                    current = p;
                    start = p;
                }
                PathEl::LineTo(p) => {
                    let steps = ((p - current).hypot() / 4.).ceil().max(1.) as usize;
                    for i in 1..=steps {
                        result.line_to(self.deform(current.lerp(p, i as f64 / steps as f64), pose));
                    }
                    current = p;
                }
                PathEl::CurveTo(a, b, p) => {
                    // Bound sample spacing by the control polygon length (4 document units).
                    let length = (a - current).hypot() + (b - a).hypot() + (p - b).hypot();
                    let steps = (length / 4.).ceil().max(4.) as usize;
                    for i in 1..=steps {
                        let t = i as f64 / steps as f64;
                        let u = 1. - t;
                        let v = current.to_vec2() * u.powi(3)
                            + a.to_vec2() * (3. * u * u * t)
                            + b.to_vec2() * (3. * u * t * t)
                            + p.to_vec2() * t.powi(3);
                        result.line_to(self.deform(v.to_point(), pose));
                    }
                    current = p;
                }
                PathEl::ClosePath => {
                    let steps = ((start - current).hypot() / 4.).ceil().max(1.) as usize;
                    for i in 1..=steps {
                        result.line_to(
                            self.deform(current.lerp(start, i as f64 / steps as f64), pose),
                        );
                    }
                    result.close_path();
                    current = start;
                }
                PathEl::QuadTo(_, _) => unreachable!("import normalizes quadratics"),
            }
        }
        result
    }
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct Key {
    pub frame: u32,
    pub pose: Pose,
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Curve, CurveCommand as Command};
    use kurbo::Shape;
    fn rig() -> Rig {
        Rig {
            origin: [20., 30.],
            upper: 100.,
            lower: 80.,
            blend: 25.,
        }
    }
    #[test]
    fn rest_pose_is_identity_and_weights_are_bounded() {
        let rig = rig();
        for x in -20..250 {
            let p = Point::new(x as f64, 55.);
            assert!((rig.deform(p, Pose::default()) - p).hypot() < 1e-10);
            assert!((0. ..=1.).contains(&rig.weight(p)));
        }
    }
    #[test]
    fn ik_reaches_target_with_both_bend_directions() {
        let rig = rig();
        let target = Point::new(120., 80.);
        for bend in [true, false] {
            let pose = rig.solve_ik(target, bend);
            assert!((rig.joints(pose)[2] - target).hypot() < 1e-6);
            assert_eq!(pose.elbow > 0., bend);
        }
    }
    #[test]
    fn unreachable_and_coincident_ik_targets_stay_finite() {
        let rig = rig();
        for target in [Point::new(10000., 30.), Point::new(20., 30.)] {
            let pose = rig.solve_ik(target, false);
            assert!(pose.shoulder.is_finite() && pose.elbow.is_finite());
            assert!((rig.joints(pose)[2] - point(rig.origin)).hypot() <= 180.);
        }
    }
    #[test]
    fn curve_sampling_preserves_closed_contours() {
        let curve = Curve(vec![
            Command::Move([0., 0.]),
            Command::Line([200., 0.]),
            Command::Line([200., 50.]),
            Command::Close,
        ]);
        let result = rig().evaluated_path(
            &curve.path(),
            Affine::IDENTITY,
            Pose {
                shoulder: 0.2,
                elbow: 1.0,
            },
        );
        assert!(matches!(result.elements().last(), Some(PathEl::ClosePath)));
        assert!(result.elements().len() > curve.0.len());
        assert!(result.bounding_box().area() > 0.);
    }
}
