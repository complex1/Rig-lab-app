use anyhow::{Result, ensure};
use serde::{Deserialize, Serialize};
use vello_cpu::kurbo::{Affine, BezPath, PathEl, Point, Vec2};

pub type Matrix = [f64; 6];
pub fn point(p: [f64; 2]) -> Point {
    Point::new(p[0], p[1])
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub enum Command {
    Move([f64; 2]),
    Line([f64; 2]),
    Cubic([f64; 2], [f64; 2], [f64; 2]),
    Close,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq)]
pub struct Curve(pub Vec<Command>);

impl Curve {
    pub fn path(&self) -> BezPath {
        let mut path = BezPath::new();
        for command in &self.0 {
            match *command {
                Command::Move(p) => path.move_to(point(p)),
                Command::Line(p) => path.line_to(point(p)),
                Command::Cubic(a, b, p) => path.curve_to(point(a), point(b), point(p)),
                Command::Close => path.close_path(),
            }
        }
        path
    }

    pub fn points(&self) -> Vec<[f64; 2]> {
        self.0
            .iter()
            .flat_map(|command| match command {
                Command::Move(p) | Command::Line(p) => vec![*p],
                Command::Cubic(a, b, p) => vec![*a, *b, *p],
                Command::Close => Vec::new(),
            })
            .collect()
    }

    pub fn set_point(&mut self, index: usize, point: [f64; 2]) {
        let mut cursor = 0;
        for command in &mut self.0 {
            let points: Vec<&mut [f64; 2]> = match command {
                Command::Move(p) | Command::Line(p) => vec![p],
                Command::Cubic(a, b, p) => vec![a, b, p],
                Command::Close => Vec::new(),
            };
            for p in points {
                if cursor == index {
                    *p = point;
                    return;
                }
                cursor += 1;
            }
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct Stop {
    pub offset: f32,
    pub rgba: [f32; 4],
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub enum Paint {
    Solid([f32; 4]),
    Linear {
        start: [f64; 2],
        end: [f64; 2],
        stops: Vec<Stop>,
        transform: Matrix,
        spread: u8,
    },
    Radial {
        center: [f64; 2],
        focus: [f64; 2],
        radius: f32,
        focal_radius: f32,
        stops: Vec<Stop>,
        transform: Matrix,
        spread: u8,
    },
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct Outline {
    pub paint: Paint,
    pub width: f64,
    pub cap: u8,
    pub join: u8,
    pub miter_limit: f64,
    pub dash: Vec<f64>,
    pub dash_offset: f64,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub enum Content {
    Group {
        opacity: f32,
        clip: Option<Curve>,
        children: Vec<Node>,
    },
    Path {
        curve: Curve,
        transform: Matrix,
        fill: Option<Paint>,
        outline: Option<Box<Outline>>,
        even_odd: bool,
        stroke_first: bool,
        bound: bool,
    },
    Image {
        png: Vec<u8>,
        transform: Matrix,
        width: u16,
        height: u16,
    },
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct Node {
    pub id: u64,
    pub source_id: String,
    pub name: String,
    pub visible: bool,
    pub content: Content,
}

impl Node {
    pub fn visit(&self, depth: usize, f: &mut impl FnMut(&Node, usize)) {
        f(self, depth);
        if let Content::Group { children, .. } = &self.content {
            for child in children {
                child.visit(depth + 1, f);
            }
        }
    }
    pub fn find(&self, id: u64) -> Option<&Node> {
        if self.id == id {
            return Some(self);
        }
        if let Content::Group { children, .. } = &self.content {
            for child in children {
                if let Some(node) = child.find(id) {
                    return Some(node);
                }
            }
        }
        None
    }
    pub fn find_mut(&mut self, id: u64) -> Option<&mut Node> {
        if self.id == id {
            return Some(self);
        }
        if let Content::Group { children, .. } = &mut self.content {
            for child in children {
                if let Some(node) = child.find_mut(id) {
                    return Some(node);
                }
            }
        }
        None
    }
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct SourceNode {
    pub index: u32,
    pub parent_index: Option<u32>,
    pub id: String,
    pub parent: Option<String>,
    pub tag: String,
    pub label: String,
}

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

    pub fn evaluated_path(&self, curve: &Curve, transform: Affine, pose: Pose) -> BezPath {
        // Subdivide the original curve, then evaluate skinning at every new sample.
        // This does not resample a cubic whose control points were already warped.
        let source = transform * curve.path();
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

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct Document {
    pub version: u32,
    pub name: String,
    pub width: u16,
    pub height: u16,
    pub root: Node,
    pub source_svg: String,
    pub source_nodes: Vec<SourceNode>,
    pub diagnostics: Vec<String>,
    pub rig: Rig,
    pub pose: Pose,
    pub keys: Vec<Key>,
}

impl Document {
    pub fn sample(&self, frame: f64) -> Pose {
        let Some(first) = self.keys.first() else {
            return self.pose;
        };
        if frame <= first.frame as f64 {
            return first.pose;
        }
        for pair in self.keys.windows(2) {
            if frame <= pair[1].frame as f64 {
                let t = (frame - pair[0].frame as f64) / (pair[1].frame - pair[0].frame) as f64;
                let t = t * t * (3. - 2. * t);
                return Pose {
                    shoulder: pair[0].pose.shoulder * (1. - t) + pair[1].pose.shoulder * t,
                    elbow: pair[0].pose.elbow * (1. - t) + pair[1].pose.elbow * t,
                };
            }
        }
        self.keys.last().unwrap().pose
    }

    pub fn insert_key(&mut self, frame: u32) {
        self.keys.retain(|key| key.frame != frame);
        self.keys.push(Key {
            frame,
            pose: self.pose,
        });
        self.keys.sort_by_key(|key| key.frame);
    }

    pub fn validate(&self) -> Result<()> {
        ensure!(self.version == 1, "Unsupported prototype document version");
        ensure!(
            self.width > 0 && self.height > 0 && self.width <= 4096 && self.height <= 4096,
            "Canvas must be 1–4096 pixels per side"
        );
        ensure!(
            self.rig.upper.is_finite()
                && self.rig.upper > 0.
                && self.rig.lower.is_finite()
                && self.rig.lower > 0.
                && self.rig.blend.is_finite()
                && self.rig.blend > 0.,
            "Invalid bone lengths or blend distance"
        );
        ensure!(
            self.rig.origin.iter().all(|v| v.is_finite()),
            "Invalid rig origin"
        );
        ensure!(
            self.pose.shoulder.is_finite() && self.pose.elbow.is_finite(),
            "Nonfinite pose"
        );
        ensure!(
            self.keys
                .windows(2)
                .all(|pair| pair[0].frame < pair[1].frame),
            "Keys must have unique, increasing frame numbers"
        );
        ensure!(
            self.keys
                .iter()
                .all(|key| key.pose.shoulder.is_finite() && key.pose.elbow.is_finite()),
            "Nonfinite keyframe"
        );
        let mut ids = std::collections::HashSet::new();
        let mut valid = true;
        self.root.visit(0, &mut |node, depth| {
            valid &= depth <= 64 && ids.insert(node.id);
            match &node.content {
                Content::Path {
                    curve, transform, ..
                } => {
                    valid &= transform.iter().all(|v| v.is_finite())
                        && Affine::new(*transform).determinant().abs() > 1e-12
                        && curve.points().iter().flatten().all(|v| v.is_finite())
                        && curve.0.len() <= 100_000
                }
                Content::Image { width, height, .. } => {
                    valid &= *width > 0 && *height > 0 && *width <= 4096 && *height <= 4096
                }
                Content::Group { opacity, .. } => {
                    valid &= opacity.is_finite() && (0. ..=1.).contains(opacity)
                }
            }
        });
        ensure!(valid, "Invalid geometry, IDs, or hierarchy");
        Ok(())
    }

    pub fn stats(&self) -> (usize, usize) {
        let (mut shapes, mut points) = (0, 0);
        self.root.visit(0, &mut |node, _| {
            if let Content::Path { curve, .. } = &node.content {
                shapes += 1;
                points += curve.points().len();
            }
        });
        (shapes, points)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use vello_cpu::kurbo::Shape;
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
            &curve,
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
