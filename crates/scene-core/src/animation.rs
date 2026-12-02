use crate::*;
use anyhow::{Context, Result, ensure};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

pub const MAX_FRAME: u32 = 1_000_000;
#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct FrameTime {
    pub numerator: i64,
    pub denominator: u32,
}
impl FrameTime {
    pub fn frame(frame: u32) -> Self {
        Self {
            numerator: frame as i64,
            denominator: 1,
        }
    }
    pub fn new(numerator: i64, denominator: u32) -> Result<Self> {
        ensure!(
            denominator > 0 && denominator <= 1_000_000_000,
            "Invalid frame-time denominator"
        );
        Ok(Self {
            numerator,
            denominator,
        })
    }
    pub fn as_f64(self) -> f64 {
        self.numerator as f64 / self.denominator as f64
    }
    fn offset(self, frame: u32) -> i128 {
        self.numerator as i128 - frame as i128 * self.denominator as i128
    }
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct Shot {
    pub start: u32,
    pub end: u32,
    pub fps_num: u32,
    pub fps_den: u32,
}
impl Default for Shot {
    fn default() -> Self {
        Self {
            start: 0,
            end: 120,
            fps_num: 24,
            fps_den: 1,
        }
    }
}
impl Shot {
    pub fn validate(&self) -> Result<()> {
        ensure!(
            self.start < self.end
                && self.end <= MAX_FRAME
                && self.fps_num > 0
                && self.fps_num <= 240000
                && self.fps_den > 0
                && self.fps_den <= 100000
                && self.fps_num >= self.fps_den
                && self.fps_num as u64 <= 240 * self.fps_den as u64,
            "Shot needs a nonempty [In, Out) range and 1–240 fps"
        );
        Ok(())
    }
    pub fn count(&self) -> u32 {
        self.end - self.start
    }
    pub fn fps(&self) -> f64 {
        self.fps_num as f64 / self.fps_den as f64
    }
    pub fn playback_frame(&self, anchor: u32, elapsed_ns: u128, looping: bool) -> u32 {
        let elapsed = elapsed_ns.saturating_mul(self.fps_num as u128)
            / (self.fps_den as u128 * 1_000_000_000);
        let offset = anchor.saturating_sub(self.start) as u128 + elapsed;
        self.start
            + if looping {
                (offset % self.count() as u128) as u32
            } else {
                offset.min((self.count() - 1) as u128) as u32
            }
    }
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq, PartialOrd, Ord)]
pub enum Channel {
    Effect {
        effect: Id,
        param: EffectParam,
    },
    CameraPosition,
    CameraZoom,
    CameraRoll,
    CameraDistance,
    LayerDepth(NodeId),
    CurverPoint {
        id: Id,
        index: u8,
    },
    QuadCorner {
        id: Id,
        index: u8,
    },
    PathProgress(Id),
    RigVariant(Id),
    BoilAmount(Id),
    BoneAngle(BoneId),
    LayerPosition(NodeId),
    LayerRotation(NodeId),
    /// Positive multipliers of the rest artwork axes, after animated rotation.
    LayerScale(NodeId),
    GroupOpacity(NodeId),
    LayerVisible(NodeId),
    FillColor(NodeId),
    PointOffset {
        node: NodeId,
        point: PointId,
    },
    SwitchChild(NodeId),
    ActionWeight(Id),
    PinPosition(Id),
    MeshVertex {
        mesh: Id,
        vertex: Id,
    },
    IkPosition(Id),
    LayerPitch(NodeId),
    LayerYaw(NodeId),
    LayerScaleZ(NodeId),
    CameraFocus,
    CameraAperture,
}
impl Channel {
    pub fn node(&self) -> Option<NodeId> {
        match *self {
            Self::Effect { .. }
            | Self::CameraPosition
            | Self::CameraZoom
            | Self::CameraRoll
            | Self::CameraDistance
            | Self::CameraFocus
            | Self::CameraAperture
            | Self::CurverPoint { .. }
            | Self::QuadCorner { .. }
            | Self::PathProgress(_)
            | Self::RigVariant(_)
            | Self::BoilAmount(_)
            | Self::BoneAngle(_)
            | Self::ActionWeight(_)
            | Self::PinPosition(_)
            | Self::MeshVertex { .. }
            | Self::IkPosition(_) => None,
            Self::PointOffset { node, .. } => Some(node),
            Self::LayerPitch(id)
            | Self::LayerYaw(id)
            | Self::LayerScaleZ(id)
            | Self::LayerDepth(id)
            | Self::LayerPosition(id)
            | Self::LayerRotation(id)
            | Self::LayerScale(id)
            | Self::GroupOpacity(id)
            | Self::LayerVisible(id)
            | Self::FillColor(id)
            | Self::SwitchChild(id) => Some(id),
        }
    }
    pub fn remap_node(&self, id: Id) -> Self {
        match self {
            Self::LayerDepth(_) => Self::LayerDepth(id),
            Self::LayerPitch(_) => Self::LayerPitch(id),
            Self::LayerYaw(_) => Self::LayerYaw(id),
            Self::LayerScaleZ(_) => Self::LayerScaleZ(id),
            Self::LayerPosition(_) => Self::LayerPosition(id),
            Self::LayerRotation(_) => Self::LayerRotation(id),
            Self::LayerScale(_) => Self::LayerScale(id),
            Self::GroupOpacity(_) => Self::GroupOpacity(id),
            Self::LayerVisible(_) => Self::LayerVisible(id),
            Self::FillColor(_) => Self::FillColor(id),
            Self::PointOffset { point, .. } => Self::PointOffset {
                node: id,
                point: *point,
            },
            Self::SwitchChild(_) => Self::SwitchChild(id),
            Self::Effect { .. }
            | Self::CameraPosition
            | Self::CameraZoom
            | Self::CameraRoll
            | Self::CameraDistance
            | Self::CameraFocus
            | Self::CameraAperture
            | Self::CurverPoint { .. }
            | Self::QuadCorner { .. }
            | Self::PathProgress(_)
            | Self::RigVariant(_)
            | Self::BoilAmount(_)
            | Self::BoneAngle(_)
            | Self::ActionWeight(_)
            | Self::PinPosition(_)
            | Self::MeshVertex { .. }
            | Self::IkPosition(_) => self.clone(),
        }
    }
    pub fn vector_limits(&self) -> (f64, f64) {
        match self {
            Self::LayerScale(_) => (0.001, 1000.),
            Self::Effect {
                param: EffectParam::Offset,
                ..
            } => (-1024., 1024.),
            _ => (-1e6, 1e6),
        }
    }
    pub fn is_discrete(&self) -> bool {
        matches!(
            self,
            Self::LayerVisible(_)
                | Self::SwitchChild(_)
                | Self::RigVariant(_)
                | Self::Effect {
                    param: EffectParam::Enabled,
                    ..
                }
        )
    }
    pub fn label(&self, doc: &Document) -> String {
        match self {
            Self::Effect { effect, param } => format!(
                "{} · {}",
                doc.layer_effect(*effect)
                    .map_or("Effect", |(_, e)| e.name.as_str()),
                param.label()
            ),
            Self::CameraPosition => "Camera · position".into(),
            Self::CameraZoom => "Camera · zoom".into(),
            Self::CameraRoll => "Camera · roll".into(),
            Self::CameraDistance => "Camera · distance".into(),
            Self::CameraFocus => "Camera · focus distance".into(),
            Self::CameraAperture => "Camera · aperture".into(),
            Self::CurverPoint { id, index } => format!("Curver {id} · point {index}"),
            Self::QuadCorner { id, index } => format!("Perspective {id} · corner {index}"),
            Self::PathProgress(id) => format!("Path {id} · progress"),
            Self::RigVariant(id) => format!("Rig {id} · variant"),
            Self::BoilAmount(id) => format!("Boil {id} · amount"),
            Self::ActionWeight(id) => format!("Action clip {id} · weight"),
            Self::PinPosition(id) => format!(
                "{} · pin",
                doc.controls.pins.get(id).map_or("Pin", |p| &p.name)
            ),
            Self::MeshVertex { mesh, vertex } => format!("Mesh {mesh} · vertex {vertex}"),
            Self::IkPosition(id) => format!(
                "{} · target",
                doc.controls.ik.get(id).map_or("IK", |t| &t.name)
            ),
            Self::BoneAngle(id) => format!(
                "{} · angle",
                doc.skeleton
                    .bones
                    .get(id)
                    .map_or("Missing bone", |b| &b.name)
            ),
            _ => format!(
                "{} · {}",
                self.node()
                    .and_then(|id| doc.root.find(id))
                    .map_or("Missing layer", |n| &n.name),
                match self {
                    Self::LayerDepth(_) => "depth",
                    Self::LayerPitch(_) => "rotation X",
                    Self::LayerYaw(_) => "rotation Y",
                    Self::LayerScaleZ(_) => "scale Z",
                    Self::LayerPosition(_) => "position",
                    Self::LayerRotation(_) => "rotation",
                    Self::LayerScale(_) => "scale",
                    Self::GroupOpacity(_) => "opacity",
                    Self::LayerVisible(_) => "visibility",
                    Self::FillColor(_) => "fill",
                    Self::PointOffset { .. } => "point offset",
                    Self::SwitchChild(_) => "switch",
                    _ => unreachable!(),
                }
            ),
        }
    }
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub enum AnimValue {
    Angle(f64),
    Vector([f64; 2]),
    Scalar(f64),
    Bool(bool),
    Color([f32; 4]),
    Choice(Option<Id>),
}
#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq)]
pub enum Interpolation {
    Step,
    Linear,
    Smooth,
    Bezier(CurveEase),
}
#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub enum RotationPath {
    Unwrapped,
    Shortest,
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct Keyframe {
    pub id: Id,
    pub frame: u32,
    pub value: AnimValue,
    pub interpolation: Interpolation,
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct Track {
    pub id: Id,
    pub target: Channel,
    pub rotation: RotationPath,
    pub keys: Vec<Keyframe>,
}
#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq)]
pub struct Animation {
    pub shot: Shot,
    pub tracks: BTreeMap<Id, Track>,
}
#[derive(Clone, Debug, PartialEq)]
pub struct EvaluatedFrame {
    pub root: Node,
    pub scene: SceneSettings,
    pub pose: BonePose,
    pub geometries: BTreeMap<NodeId, Geometry>,
    pub values: BTreeMap<Channel, AnimValue>,
    pub meshes: BTreeMap<NodeId, Mesh>,
    pub pins: Vec<Pin>,
    pub scales: BTreeMap<BoneId, f64>,
    pub diagnostics: Vec<String>,
    pub bindings: BTreeMap<NodeId, Binding>,
    pub curvers: BTreeMap<NodeId, CurveMap>,
    pub quads: BTreeMap<NodeId, QuadMap>,
    pub paths: BTreeMap<NodeId, kurbo::BezPath>,
    pub particles: BTreeMap<NodeId, Vec<ParticleSample>>,
}
#[derive(Clone, Debug)]
pub enum KeyOperation {
    Move(i64),
    Duplicate(i64),
    Delete,
    Interpolation(Interpolation),
}

impl Interpolation {
    pub fn label(self) -> &'static str {
        match self {
            Self::Step => "Step",
            Self::Linear => "Linear",
            Self::Smooth => "Smooth",
            Self::Bezier(_) => "Bézier",
        }
    }
}
impl Track {
    pub fn sample(&self, time: FrameTime) -> Option<AnimValue> {
        let first = self.keys.first()?;
        if time.offset(first.frame) <= 0 {
            return Some(first.value.clone());
        }
        let index = self.keys.partition_point(|k| time.offset(k.frame) >= 0);
        let a = &self.keys[index - 1];
        let Some(b) = self.keys.get(index) else {
            return Some(a.value.clone());
        };
        self.segment(
            index - 1,
            time.offset(a.frame) as f64 / (time.denominator as f64 * (b.frame - a.frame) as f64),
        )
    }
    pub fn sample_local(&self, frame: f64) -> Option<AnimValue> {
        let first = self.keys.first()?;
        if frame <= first.frame as f64 {
            return Some(first.value.clone());
        }
        let index = self.keys.partition_point(|k| k.frame as f64 <= frame);
        let a = &self.keys[index - 1];
        let Some(b) = self.keys.get(index) else {
            return Some(a.value.clone());
        };
        self.segment(
            index - 1,
            (frame - a.frame as f64) / (b.frame - a.frame) as f64,
        )
    }
    fn segment(&self, index: usize, t: f64) -> Option<AnimValue> {
        let a = &self.keys[index];
        let b = &self.keys[index + 1];
        let t = t.clamp(0., 1.);
        let t = match a.interpolation {
            Interpolation::Step => return Some(a.value.clone()),
            Interpolation::Linear => t,
            Interpolation::Smooth => t * t * (3. - 2. * t),
            Interpolation::Bezier(curve) => curve.sample(t),
        };
        Some(interpolate_channel(
            &self.target,
            &a.value,
            &b.value,
            t,
            self.rotation,
        ))
    }
}
pub fn interpolate_channel(
    channel: &Channel,
    a: &AnimValue,
    b: &AnimValue,
    t: f64,
    path: RotationPath,
) -> AnimValue {
    if let (AnimValue::Vector(a), AnimValue::Vector(b)) = (a, b) {
        let (lo, hi) = channel.vector_limits();
        return AnimValue::Vector(std::array::from_fn(|i| {
            (a[i] + (b[i] - a[i]) * t).clamp(lo, hi)
        }));
    }
    if let (Some((lo, hi)), AnimValue::Scalar(a), AnimValue::Scalar(b)) =
        (channel.scalar_limits(), a, b)
    {
        return AnimValue::Scalar((a + (b - a) * t).clamp(lo, hi));
    }
    interpolate_value(a, b, t, path)
}
impl Channel {
    pub fn scalar_limits(&self) -> Option<(f64, f64)> {
        match self {
            Self::Effect { param, .. } => param.scalar_limits(),
            Self::CameraZoom => Some((0.05, 20.)),
            Self::CameraDistance => Some((100., 10000.)),
            Self::CameraFocus => Some((1., 30000.)),
            Self::CameraAperture => Some((0., 64.)),
            Self::LayerScaleZ(_) => Some((0.001, 1000.)),
            Self::LayerDepth(_) => Some((-900., 10000.)),
            Self::PathProgress(_)
            | Self::BoilAmount(_)
            | Self::GroupOpacity(_)
            | Self::ActionWeight(_) => Some((0., 1.)),
            _ => None,
        }
    }
}
pub fn interpolate_value(a: &AnimValue, b: &AnimValue, t: f64, path: RotationPath) -> AnimValue {
    match (a, b) {
        (AnimValue::Angle(a), AnimValue::Angle(b)) => {
            if path == RotationPath::Unwrapped {
                AnimValue::Angle(a * (1. - t) + b * t)
            } else {
                let delta = (b - a + std::f64::consts::PI).rem_euclid(std::f64::consts::TAU)
                    - std::f64::consts::PI;
                AnimValue::Angle(a + delta * t)
            }
        }
        (AnimValue::Vector(a), AnimValue::Vector(b)) => {
            AnimValue::Vector([a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t])
        }
        (AnimValue::Scalar(a), AnimValue::Scalar(b)) => {
            AnimValue::Scalar((a + (b - a) * t).clamp(0., 1.))
        }
        (AnimValue::Color(a), AnimValue::Color(b)) => AnimValue::Color(std::array::from_fn(|i| {
            (a[i] + (b[i] - a[i]) * t as f32).clamp(0., 1.)
        })),
        _ => {
            if t >= 0.5 {
                b.clone()
            } else {
                a.clone()
            }
        }
    }
}
pub fn validate_track(track: &Track, doc: &Document, used: &mut BTreeSet<Id>) -> Result<()> {
    ensure!(
        track.id > 0 && used.insert(track.id),
        "Duplicate track identity"
    );
    doc.base_value(&track.target)?;
    ensure!(
        !track.keys.is_empty()
            && track.keys.len() <= 10000
            && track.keys.windows(2).all(|p| p[0].frame < p[1].frame),
        "Track keys must be sorted and unique"
    );
    for key in &track.keys {
        ensure!(
            key.id > 0 && used.insert(key.id) && key.frame < MAX_FRAME,
            "Invalid key identity or frame"
        );
        doc.validate_animation_value(&track.target, &key.value)?;
        ensure!(
            !track.target.is_discrete() || key.interpolation == Interpolation::Step,
            "Discrete channels require Step interpolation"
        );
        if let Interpolation::Bezier(curve) = key.interpolation {
            curve.validate()?;
        }
    }
    Ok(())
}
impl Animation {
    pub fn track(&self, target: &Channel) -> Option<&Track> {
        self.tracks.values().find(|t| &t.target == target)
    }
    pub fn validate(&self, doc: &Document, used: &mut BTreeSet<Id>) -> Result<()> {
        self.shot.validate()?;
        ensure!(self.tracks.len() <= 10000, "Too many animation tracks");
        let mut targets = BTreeSet::new();
        let mut total = 0;
        for (id, track) in &self.tracks {
            ensure!(
                *id == track.id && targets.insert(&track.target),
                "Duplicate channel or track ID"
            );
            validate_track(track, doc, used)?;
            total += track.keys.len();
            ensure!(total <= 100000, "Animation exceeds 100,000 keys");
        }

        Ok(())
    }
}
pub fn valid_value(channel: &Channel, value: &AnimValue) -> bool {
    if let Channel::Effect { param, .. } = channel {
        return param.valid(value);
    }
    if let (Channel::LayerScale(_), AnimValue::Vector(v)) = (channel, value) {
        return v
            .iter()
            .all(|v| v.is_finite() && (0.001..=1000.).contains(v));
    }
    if let (Some((lo, hi)), AnimValue::Scalar(v)) = (channel.scalar_limits(), value) {
        return v.is_finite() && (lo..=hi).contains(v);
    }
    match (channel, value) {
        (
            Channel::CameraRoll
            | Channel::BoneAngle(_)
            | Channel::LayerRotation(_)
            | Channel::LayerPitch(_)
            | Channel::LayerYaw(_),
            AnimValue::Angle(v),
        ) => v.is_finite() && v.abs() <= 1e6,
        (
            Channel::CameraPosition
            | Channel::CurverPoint { .. }
            | Channel::QuadCorner { .. }
            | Channel::LayerPosition(_)
            | Channel::PointOffset { .. }
            | Channel::PinPosition(_)
            | Channel::MeshVertex { .. }
            | Channel::IkPosition(_),
            AnimValue::Vector(v),
        ) => v.iter().all(|v| v.is_finite() && v.abs() <= 1e6),
        (
            Channel::PathProgress(_)
            | Channel::BoilAmount(_)
            | Channel::GroupOpacity(_)
            | Channel::ActionWeight(_),
            AnimValue::Scalar(v),
        ) => v.is_finite() && (0. ..=1.).contains(v),
        (Channel::LayerVisible(_), AnimValue::Bool(_)) => true,
        (Channel::SwitchChild(_) | Channel::RigVariant(_), AnimValue::Choice(_)) => true,
        (Channel::FillColor(_), AnimValue::Color(v)) => {
            v.iter().all(|v| v.is_finite() && (0. ..=1.).contains(v))
        }
        _ => false,
    }
}
impl Document {
    pub fn scene_motion(&self, root: &Node) -> kurbo::Affine {
        kurbo::Affine::new(root.transform) * kurbo::Affine::new(self.root.transform).inverse()
    }
    pub fn scene_skin_matrices(
        &self,
        root: &Node,
        pose: &BonePose,
    ) -> Result<BTreeMap<Id, kurbo::Affine>> {
        EvaluatedFrame::base(self, root.clone(), pose.clone()).matrices(self)
    }

    pub fn base_value(&self, target: &Channel) -> Result<AnimValue> {
        if let Channel::Effect { effect, param } = target {
            return self.effect_value(*effect, *param);
        }
        if let Channel::BoneAngle(id) = target {
            ensure!(
                self.skeleton.bones.contains_key(id),
                "Animation references a missing bone"
            );
            return Ok(AnimValue::Angle(*self.skeleton.pose.get(id).unwrap_or(&0.)));
        }
        match target {
            Channel::CameraPosition => return Ok(AnimValue::Vector(self.scene.camera.position)),
            Channel::CameraZoom => return Ok(AnimValue::Scalar(self.scene.camera.zoom)),
            Channel::CameraRoll => return Ok(AnimValue::Angle(self.scene.camera.roll)),
            Channel::CameraDistance => return Ok(AnimValue::Scalar(self.scene.camera.distance)),
            Channel::CameraFocus | Channel::CameraAperture => {
                let s = self
                    .scene
                    .spatial
                    .as_ref()
                    .context("Enable 3D scene controls first")?;
                return Ok(AnimValue::Scalar(if *target == Channel::CameraFocus {
                    s.focus.distance
                } else {
                    s.focus.aperture
                }));
            }
            Channel::LayerPitch(id) | Channel::LayerYaw(id) | Channel::LayerScaleZ(id) => {
                let p = self
                    .scene
                    .spatial
                    .as_ref()
                    .and_then(|s| s.poses.get(id))
                    .context("Add 3D pose controls first")?;
                return Ok(match target {
                    Channel::LayerPitch(_) => AnimValue::Angle(p.tilt[0]),
                    Channel::LayerYaw(_) => AnimValue::Angle(p.tilt[1]),
                    _ => AnimValue::Scalar(p.z_scale),
                });
            }
            Channel::LayerDepth(id) => {
                return Ok(AnimValue::Scalar(
                    self.scene
                        .planes
                        .get(id)
                        .context("Depth plane missing")?
                        .depth,
                ));
            }
            Channel::CurverPoint { id, index } => {
                return Ok(AnimValue::Vector(
                    *self
                        .motion
                        .curvers
                        .get(id)
                        .context("Curver missing")?
                        .curve
                        .get(*index as usize)
                        .context("Curve point missing")?,
                ));
            }
            Channel::QuadCorner { id, index } => {
                return Ok(AnimValue::Vector(
                    *self
                        .motion
                        .quads
                        .get(id)
                        .context("Quad missing")?
                        .corners
                        .get(*index as usize)
                        .context("Corner missing")?,
                ));
            }
            Channel::PathProgress(id) => {
                return Ok(AnimValue::Scalar(
                    self.motion
                        .followers
                        .get(id)
                        .context("Path follower missing")?
                        .progress,
                ));
            }
            Channel::RigVariant(id) => {
                return Ok(AnimValue::Choice(
                    self.motion
                        .rigs
                        .get(id)
                        .context("Alternate rig missing")?
                        .selected,
                ));
            }
            Channel::BoilAmount(id) => {
                ensure!(self.motion.boils.contains_key(id), "Line boil missing");
                return Ok(AnimValue::Scalar(1.));
            }
            Channel::ActionWeight(id) => {
                return Ok(AnimValue::Scalar(
                    self.controls
                        .clips
                        .get(id)
                        .context("Action clip is missing")?
                        .weight,
                ));
            }
            Channel::PinPosition(id) => {
                return Ok(AnimValue::Vector(
                    self.controls
                        .pins
                        .get(id)
                        .context("Pin is missing")?
                        .position,
                ));
            }
            Channel::IkPosition(id) => {
                return Ok(AnimValue::Vector(
                    self.controls
                        .ik
                        .get(id)
                        .context("IK target is missing")?
                        .position,
                ));
            }
            Channel::MeshVertex { mesh, vertex } => {
                return Ok(AnimValue::Vector(
                    self.controls
                        .meshes
                        .get(mesh)
                        .context("Mesh is missing")?
                        .vertices
                        .get(vertex)
                        .context("Mesh vertex is missing")?
                        .offset,
                ));
            }
            Channel::PointOffset { node, point } => {
                ensure!(
                    node_geometry(self, *node)?.points.contains_key(point),
                    "Animated point is missing"
                );
                return Ok(AnimValue::Vector([0., 0.]));
            }
            Channel::SwitchChild(id) => {
                return Ok(AnimValue::Choice(
                    self.controls
                        .switches
                        .get(id)
                        .context("Switch group is not configured")?
                        .selected,
                ));
            }
            _ => {}
        }
        let node = self
            .root
            .find(target.node().unwrap())
            .context("Animation references a missing layer")?;
        Ok(match target {
            Channel::LayerPosition(_) => AnimValue::Vector([node.transform[4], node.transform[5]]),
            Channel::LayerRotation(_) => AnimValue::Angle(0.),
            Channel::LayerScale(_) => AnimValue::Vector([1., 1.]),
            Channel::LayerVisible(_) => AnimValue::Bool(node.visible),
            Channel::GroupOpacity(_) => {
                let Content::Group { opacity, .. } = node.content else {
                    anyhow::bail!("Opacity channels require a group");
                };
                AnimValue::Scalar(opacity as f64)
            }
            Channel::FillColor(_) => {
                if let Some(style) = self
                    .artwork
                    .links
                    .get(&node.id)
                    .and_then(|id| self.artwork.styles.get(id))
                {
                    let Some(Paint::Solid(c)) = &style.fill else {
                        anyhow::bail!("Fill animation requires a solid-filled style");
                    };
                    return Ok(AnimValue::Color(*c));
                }
                let Content::Path {
                    fill: Some(Paint::Solid(color)),
                    ..
                } = node.content
                else {
                    anyhow::bail!("Fill animation requires a solid-filled vector shape");
                };
                AnimValue::Color(color)
            }
            _ => unreachable!(),
        })
    }
    pub fn evaluate_frame(&self, time: FrameTime) -> Result<EvaluatedFrame> {
        self.evaluate_character(time)
    }
    pub fn validate_animation_value(&self, target: &Channel, value: &AnimValue) -> Result<()> {
        ensure!(
            valid_value(target, value),
            "Wrong or invalid animation value type"
        );
        if let (Channel::SwitchChild(group), AnimValue::Choice(Some(child))) = (target, value) {
            ensure!(
                self.root
                    .find(*group)
                    .context("Switch group is missing")?
                    .children()?
                    .iter()
                    .any(|n| n.id == *child),
                "Switch key must select a direct child"
            );
        }
        if let (Channel::RigVariant(id), AnimValue::Choice(Some(child))) = (target, value) {
            ensure!(
                self.motion
                    .rigs
                    .get(id)
                    .context("Alternate rig missing")?
                    .variants
                    .iter()
                    .any(|v| v.child == *child),
                "Rig key must select a captured variant"
            );
        }
        Ok(())
    }
    pub fn channel_is_valid(&self, track: &Track) -> bool {
        self.base_value(&track.target).is_ok()
            && track.keys.iter().all(|k| {
                self.validate_animation_value(&track.target, &k.value)
                    .is_ok()
            })
    }
    pub fn promote_pose_keys(&mut self) -> Result<()> {
        if self.skeleton.keys.is_empty() {
            return Ok(());
        }
        ensure!(
            self.animation.tracks.is_empty(),
            "Cannot merge legacy and typed animation tracks"
        );
        for bone in self.skeleton.bones.keys() {
            let id = self.ids.allocate()?;
            let mut keys = Vec::new();
            for old in &self.skeleton.keys {
                keys.push(Keyframe {
                    id: self.ids.allocate()?,
                    frame: old.frame,
                    value: AnimValue::Angle(*old.pose.get(bone).unwrap_or(&0.)),
                    interpolation: Interpolation::Smooth,
                });
            }
            self.animation.tracks.insert(
                id,
                Track {
                    id,
                    target: Channel::BoneAngle(*bone),
                    rotation: RotationPath::Unwrapped,
                    keys,
                },
            );
        }
        self.animation.shot.end = self
            .animation
            .shot
            .end
            .max(self.skeleton.keys.last().unwrap().frame.saturating_add(1));
        self.skeleton.keys.clear();
        Ok(())
    }
}
