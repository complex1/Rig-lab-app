mod evaluate;
pub(crate) mod simulation;
mod warp;
use crate::*;
use anyhow::{Context, Result, ensure};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};
pub use warp::{CurveMap, ProjectiveMap, QuadMap, curve_sample, flatten_contours};
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct Curver {
    pub id: Id,
    pub node: Id,
    pub rest: [[f64; 2]; 2],
    pub curve: [[f64; 2]; 4],
    pub width: f64,
    pub stretch: bool,
    pub enabled: bool,
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct QuadWarp {
    pub id: Id,
    pub node: Id,
    pub rect: [f64; 4],
    pub corners: [[f64; 2]; 4],
    pub enabled: bool,
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct RigVariant {
    pub child: Id,
    pub pose: BonePose,
    pub bindings: BTreeMap<Id, Binding>,
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct AlternateRig {
    pub id: Id,
    pub group: Id,
    pub selected: Option<Id>,
    pub variants: Vec<RigVariant>,
    pub enabled: bool,
}
#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub enum CombineOp {
    Union,
    Intersection,
    Difference,
    Xor,
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct ShapeCombination {
    pub id: Id,
    pub output: Id,
    pub sources: Vec<Id>,
    pub operation: CombineOp,
    pub hide_sources: bool,
    pub enabled: bool,
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct PathFollower {
    pub id: Id,
    pub node: Id,
    pub path: Id,
    pub progress: f64,
    pub offset: [f64; 2],
    pub angle: f64,
    pub align: bool,
    pub looping: bool,
    pub enabled: bool,
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct BoneDynamics {
    pub id: Id,
    pub bone: Id,
    pub stiffness: f64,
    pub damping: f64,
    pub inertia: f64,
    pub gravity: f64,
    pub enabled: bool,
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct PhysicsBody {
    pub id: Id,
    pub node: Id,
    pub velocity: [f64; 2],
    pub gravity: [f64; 2],
    pub wind: [f64; 2],
    pub drag: f64,
    pub floor: Option<f64>,
    pub radius: f64,
    pub bounce: f64,
    pub enabled: bool,
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct ParticleEmitter {
    pub id: Id,
    pub group: Id,
    pub start: u32,
    pub end: u32,
    pub rate: u32,
    pub life: f64,
    pub origin: [f64; 2],
    pub spread: [f64; 2],
    pub velocity: [f64; 2],
    pub cone: f64,
    pub gravity: [f64; 2],
    pub wind: [f64; 2],
    pub drag: f64,
    pub radius: f64,
    pub color: [f32; 4],
    pub seed: u64,
    pub enabled: bool,
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct LineBoil {
    pub id: Id,
    pub node: Id,
    pub amplitude: f64,
    pub hold: u32,
    pub seed: u64,
    pub enabled: bool,
}
#[derive(Clone, Debug, PartialEq)]
pub struct ParticleSample {
    pub index: u32,
    pub center: [f64; 2],
    pub radius: f64,
    pub color: [f32; 4],
}
#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq)]
pub struct Motion {
    pub curvers: BTreeMap<Id, Curver>,
    pub quads: BTreeMap<Id, QuadWarp>,
    pub rigs: BTreeMap<Id, AlternateRig>,
    pub combinations: BTreeMap<Id, ShapeCombination>,
    pub followers: BTreeMap<Id, PathFollower>,
    pub dynamics: BTreeMap<Id, BoneDynamics>,
    pub bodies: BTreeMap<Id, PhysicsBody>,
    pub emitters: BTreeMap<Id, ParticleEmitter>,
    pub boils: BTreeMap<Id, LineBoil>,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MotionKind {
    Curver,
    Quad,
    Rig,
    Combination,
    Path,
    Dynamics,
    Body,
    Particles,
    Boil,
}
impl Motion {
    pub fn is_empty(&self) -> bool {
        self.curvers.is_empty()
            && self.quads.is_empty()
            && self.rigs.is_empty()
            && self.combinations.is_empty()
            && self.followers.is_empty()
            && self.dynamics.is_empty()
            && self.bodies.is_empty()
            && self.emitters.is_empty()
            && self.boils.is_empty()
    }
    pub fn validate(&self, doc: &Document, used: &mut BTreeSet<Id>) -> Result<()> {
        ensure!(
            self.curvers.len() <= 64
                && self.quads.len() <= 64
                && self.rigs.len() <= 32
                && self.combinations.len() <= 64
                && self.followers.len() <= 64
                && self.dynamics.len() <= 16
                && self.bodies.len() <= 32
                && self.emitters.len() <= 16
                && self.boils.len() <= 128,
            "Procedural control count exceeds limits"
        );
        let mut identity = |key: Id, id: Id| -> Result<()> {
            ensure!(
                key == id && id > 0 && used.insert(id),
                "Duplicate procedural identity"
            );
            Ok(())
        };
        let valid = |v: f64| v.is_finite() && v.abs() <= 1e6;
        let xy = |p: [f64; 2]| p.into_iter().all(valid);
        let path = |id| node_geometry(doc, id).map(|_| ());
        let mut curver_nodes = BTreeSet::new();
        for (id, c) in &self.curvers {
            identity(*id, c.id)?;
            path(c.node)?;
            ensure!(
                curver_nodes.insert(c.node)
                    && c.rest.iter().chain(&c.curve).all(|p| xy(*p))
                    && (point(c.rest[1]) - point(c.rest[0])).hypot() > 0.01
                    && c.width.is_finite()
                    && (0.01..=10.).contains(&c.width),
                "Invalid curve deformer"
            );
            curve_sample(&c.curve, 0.5)?;
        }
        let mut quad_nodes = BTreeSet::new();
        for (id, q) in &self.quads {
            identity(*id, q.id)?;
            ensure!(
                quad_nodes.insert(q.node)
                    && doc.root.find(q.node).is_some_and(|n| matches!(
                        n.content,
                        Content::Path { .. } | Content::Image { .. } | Content::Raster { .. }
                    ))
                    && q.rect.into_iter().all(valid)
                    && q.rect[2] - q.rect[0] > 0.01
                    && q.rect[3] - q.rect[1] > 0.01,
                "Invalid perspective target or rest rectangle"
            );
            ProjectiveMap::new(q.corners)?;
        }
        let mut rig_groups = BTreeSet::new();
        for (id, r) in &self.rigs {
            identity(*id, r.id)?;
            let children = doc
                .root
                .find(r.group)
                .context("Alternate rig group missing")?
                .children()?;
            ensure!(
                rig_groups.insert(r.group)
                    && !doc.controls.switches.contains_key(&r.group)
                    && !doc.artwork.drawings.contains_key(&r.group)
                    && !r.variants.is_empty()
                    && r.variants.len() <= 16
                    && r.selected
                        .is_none_or(|id| r.variants.iter().any(|v| v.child == id)),
                "Invalid alternate rig selection or group ownership"
            );
            let mut seen = BTreeSet::new();
            for variant in &r.variants {
                let child = children
                    .iter()
                    .find(|n| n.id == variant.child)
                    .context("Rig variant needs a direct child")?;
                ensure!(seen.insert(variant.child), "Duplicate rig variant");
                for (node, binding) in &variant.bindings {
                    ensure!(
                        child.find(*node).is_some(),
                        "Variant bindings must stay in their child subtree"
                    );
                    doc.skeleton.validate_binding(doc, *node, binding)?;
                }
                ensure!(
                    variant
                        .pose
                        .iter()
                        .all(|(id, a)| doc.skeleton.bones.contains_key(id) && valid(*a)),
                    "Invalid variant pose"
                );
            }
        }
        let mut outputs = BTreeSet::new();
        let mut all_sources = BTreeSet::new();
        for (id, c) in &self.combinations {
            identity(*id, c.id)?;
            path(c.output)?;
            ensure!(
                outputs.insert(c.output)
                    && c.sources.len() >= 2
                    && c.sources.len() <= 16
                    && c.sources.iter().copied().collect::<BTreeSet<_>>().len() == c.sources.len(),
                "Invalid shape combination"
            );
            for source in &c.sources {
                ensure!(
                    node_geometry(doc, *source)?.contours.iter().all(|c| c
                        .segments
                        .last()
                        .is_some_and(|s| matches!(s.kind, SegmentKind::Close))),
                    "Shape combinations require closed source contours"
                );
            }
            let parent = doc
                .parent_of(c.output)
                .context("Combination output cannot be root")?
                .0;
            for source in &c.sources {
                path(*source)?;
                ensure!(
                    *source != c.output && doc.parent_of(*source).is_some_and(|p| p.0 == parent),
                    "Combination sources and output must be distinct siblings"
                );
                all_sources.insert(*source);
            }
            ensure!(
                !self
                    .bodies
                    .values()
                    .any(|b| b.enabled && b.node == c.output),
                "Combine output cannot own physics"
            );
        }
        for f in self.followers.values().filter(|f| f.enabled) {
            ensure!(
                !outputs.contains(&f.path),
                "A combined output cannot drive a path follower"
            );
        }
        ensure!(
            outputs.is_disjoint(&all_sources),
            "Shape combination feedback is not supported"
        );
        let mut driven = BTreeSet::new();
        for (id, f) in &self.followers {
            identity(*id, f.id)?;
            path(f.path)?;
            ensure!(
                doc.root.find(f.node).is_some()
                    && f.node != f.path
                    && doc
                        .parent_of(f.node)
                        .is_some_and(|p| doc.parent_of(f.path).is_some_and(|q| q.0 == p.0))
                    && f.progress.is_finite()
                    && (0. ..=1.).contains(&f.progress)
                    && xy(f.offset)
                    && valid(f.angle),
                "Path follower needs distinct sibling layers and valid progress"
            );
            if f.enabled {
                ensure!(
                    driven.insert(f.node),
                    "Multiple position drivers on a layer"
                );
            }
        }
        for f in self.followers.values().filter(|f| f.enabled) {
            ensure!(
                !self
                    .followers
                    .values()
                    .any(|other| other.enabled && other.node == f.path),
                "Path driver chains are not supported"
            );
        }
        let mut bones = BTreeSet::new();
        for (id, d) in &self.dynamics {
            identity(*id, d.id)?;
            ensure!(
                doc.skeleton.bones.contains_key(&d.bone)
                    && d.stiffness.is_finite()
                    && (0. ..=400.).contains(&d.stiffness)
                    && d.damping.is_finite()
                    && (0. ..=80.).contains(&d.damping)
                    && d.inertia.is_finite()
                    && (0. ..=2.).contains(&d.inertia)
                    && d.gravity.is_finite()
                    && d.gravity.abs() <= 20.,
                "Invalid angular dynamics"
            );
            if d.enabled {
                ensure!(bones.insert(d.bone), "Duplicate dynamic bone");
                for target in doc.controls.ik.values().filter(|t| t.enabled) {
                    let mut current = Some(target.tip);
                    while let Some(b) = current {
                        ensure!(
                            b != d.bone,
                            "Dynamics cannot modify an IK chain or its ancestors"
                        );
                        current = doc.skeleton.bones[&b].parent;
                    }
                }
            }
        }
        for (id, b) in &self.bodies {
            identity(*id, b.id)?;
            ensure!(
                doc.root.find(b.node).is_some()
                    && b.node != doc.root.id
                    && xy(b.velocity)
                    && xy(b.gravity)
                    && xy(b.wind)
                    && b.drag.is_finite()
                    && (0. ..=20.).contains(&b.drag)
                    && b.floor.is_none_or(valid)
                    && b.radius.is_finite()
                    && (0. ..=500.).contains(&b.radius)
                    && b.bounce.is_finite()
                    && (0. ..=1.).contains(&b.bounce),
                "Invalid point-mass physics body"
            );
            if b.enabled {
                ensure!(
                    driven.insert(b.node),
                    "Multiple position drivers on a layer"
                );
                ensure!(
                    doc.animation
                        .track(&Channel::LayerPosition(b.node))
                        .is_none()
                        && !doc.controls.actions.values().any(|a| a
                            .tracks
                            .values()
                            .any(|t| t.target == Channel::LayerPosition(b.node))),
                    "Disable physics to key its position; use Bake to retain its motion"
                );
            }
        }
        ensure!(
            driven.is_disjoint(&outputs),
            "Combined outputs cannot own a position driver"
        );
        for out in &outputs {
            ensure!(
                !self.curvers.values().any(|c| c.enabled && c.node == *out)
                    && !self.quads.values().any(|c| c.enabled && c.node == *out)
                    && !self.boils.values().any(|c| c.enabled && c.node == *out)
                    && !doc
                        .controls
                        .meshes
                        .values()
                        .any(|c| c.enabled && c.node == *out)
                    && !doc
                        .controls
                        .pins
                        .values()
                        .any(|c| c.enabled && c.nodes.contains(out))
                    && !doc.skeleton.bindings.contains_key(out)
                    && !doc
                        .animation
                        .tracks
                        .values()
                        .any(|t| matches!(t.target,Channel::PointOffset{node,..}if node==*out))
                    && !doc
                        .controls
                        .actions
                        .values()
                        .any(|a| a.tracks.values().any(
                            |t| matches!(t.target,Channel::PointOffset{node,..}if node==*out)
                        ))
                    && !self
                        .rigs
                        .values()
                        .any(|r| r.variants.iter().any(|v| v.bindings.contains_key(out))),
                "Deform combination inputs rather than its generated output"
            );
        }
        for a in &driven {
            for b in &driven {
                ensure!(
                    a == b || doc.root.find(*a).unwrap().find(*b).is_none(),
                    "Nested position drivers are not supported"
                );
            }
        }
        for (id, e) in &self.emitters {
            identity(*id, e.id)?;
            doc.root
                .find(e.group)
                .context("Emitter group missing")?
                .children()?;
            ensure!(
                !doc.controls.switches.contains_key(&e.group)
                    && !doc.artwork.drawings.contains_key(&e.group)
                    && !self.rigs.values().any(|r| r.group == e.group),
                "Particle emitters need an ordinary group"
            );
            ensure!(
                e.start < e.end
                    && e.end <= MAX_FRAME
                    && (1..=120).contains(&e.rate)
                    && e.life.is_finite()
                    && (0.05..=10.).contains(&e.life)
                    && e.rate as f64 * e.life <= 512.
                    && [e.origin, e.spread, e.velocity, e.gravity, e.wind]
                        .into_iter()
                        .all(xy)
                    && e.spread.iter().all(|v| *v >= 0.)
                    && e.cone.is_finite()
                    && (0. ..=std::f64::consts::TAU).contains(&e.cone)
                    && e.drag.is_finite()
                    && (0. ..=20.).contains(&e.drag)
                    && e.radius.is_finite()
                    && (0.1..=200.).contains(&e.radius)
                    && e.color
                        .iter()
                        .all(|v| v.is_finite() && (0. ..=1.).contains(v)),
                "Invalid particle emitter or live-particle bound"
            );
        }
        let mut boil_nodes = BTreeSet::new();
        for (id, b) in &self.boils {
            identity(*id, b.id)?;
            path(b.node)?;
            ensure!(
                boil_nodes.insert(b.node)
                    && b.amplitude.is_finite()
                    && (0. ..=50.).contains(&b.amplitude)
                    && (1..=120).contains(&b.hold),
                "Invalid line boil"
            );
        }
        Ok(())
    }
    pub fn prune(&mut self, doc: &Document) {
        let exists = |id| doc.root.find(id).is_some();
        self.curvers.retain(|_, c| exists(c.node));
        self.quads.retain(|_, c| exists(c.node));
        self.followers
            .retain(|_, c| exists(c.node) && exists(c.path));
        self.bodies.retain(|_, c| exists(c.node));
        self.boils.retain(|_, c| exists(c.node));
        self.emitters.retain(|_, c| exists(c.group));
        self.combinations
            .retain(|_, c| exists(c.output) && c.sources.iter().all(|id| exists(*id)));
        self.dynamics
            .retain(|_, c| doc.skeleton.bones.contains_key(&c.bone));
        self.rigs.retain(|_, r| {
            if !exists(r.group) {
                return false;
            }
            r.variants
                .retain(|v| doc.parent_of(v.child).is_some_and(|p| p.0 == r.group));
            for v in &mut r.variants {
                v.pose.retain(|id, _| doc.skeleton.bones.contains_key(id));
                v.bindings.retain(|node, b| {
                    doc.root
                        .find(v.child)
                        .is_some_and(|n| n.find(*node).is_some())
                        && doc.skeleton.validate_binding(doc, *node, b).is_ok()
                });
            }
            if r.selected
                .is_some_and(|id| !r.variants.iter().any(|v| v.child == id))
            {
                r.selected = r.variants.first().map(|v| v.child);
            }
            !r.variants.is_empty()
        });
    }
    pub fn set_enabled(&mut self, kind: MotionKind, id: Id, enabled: bool) -> Result<()> {
        macro_rules! set {
            ($field:ident) => {
                self.$field
                    .get_mut(&id)
                    .context("Procedural control missing")?
                    .enabled = enabled
            };
        }
        match kind {
            MotionKind::Curver => set!(curvers),
            MotionKind::Quad => set!(quads),
            MotionKind::Rig => set!(rigs),
            MotionKind::Combination => set!(combinations),
            MotionKind::Path => set!(followers),
            MotionKind::Dynamics => set!(dynamics),
            MotionKind::Body => set!(bodies),
            MotionKind::Particles => set!(emitters),
            MotionKind::Boil => set!(boils),
        }
        Ok(())
    }
}
pub(crate) fn noise(seed: u64, index: u64) -> f64 {
    let mut x = seed.wrapping_add(index.wrapping_mul(0x9e3779b97f4a7c15));
    x = (x ^ (x >> 30)).wrapping_mul(0xbf58476d1ce4e5b9);
    x = (x ^ (x >> 27)).wrapping_mul(0x94d049bb133111eb);
    ((x ^ (x >> 31)) >> 11) as f64 / (1u64 << 53) as f64
}
