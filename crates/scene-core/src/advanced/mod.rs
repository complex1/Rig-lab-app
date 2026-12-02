mod deform;
mod evaluate;
mod ik;
use crate::*;
use anyhow::{Context, Result, ensure};
pub use ik::{ChainSettings, ChainSolution};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq)]
pub struct CurveEase {
    pub first: [f64; 2],
    pub second: [f64; 2],
}
impl Default for CurveEase {
    fn default() -> Self {
        Self {
            first: [0.33, 0.],
            second: [0.67, 1.],
        }
    }
}
impl CurveEase {
    pub fn validate(self) -> Result<()> {
        ensure!(
            self.first.iter().chain(&self.second).all(|v| v.is_finite())
                && 0. <= self.first[0]
                && self.first[0] <= self.second[0]
                && self.second[0] <= 1.
                && (-4. ..=5.).contains(&self.first[1])
                && (-4. ..=5.).contains(&self.second[1]),
            "Bezier handles need ordered time coordinates in 0–1 and value coordinates in -4–5"
        );
        Ok(())
    }
    pub fn sample(self, x: f64) -> f64 {
        if x <= 0. {
            return 0.;
        }
        if x >= 1. {
            return 1.;
        }
        let coordinate = |t: f64, a: f64, b: f64| {
            3. * (1. - t).powi(2) * t * a + 3. * (1. - t) * t * t * b + t.powi(3)
        };
        let (mut low, mut high) = (0., 1.);
        for _ in 0..40 {
            let mid = (low + high) / 2.;
            if coordinate(mid, self.first[0], self.second[0]) < x {
                low = mid;
            } else {
                high = mid;
            }
        }
        coordinate((low + high) / 2., self.first[1], self.second[1])
    }
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct Action {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub owner: Option<Id>,
    pub id: Id,
    pub name: String,
    pub duration: u32,
    pub tracks: BTreeMap<Id, Track>,
    pub reference: BTreeMap<Id, AnimValue>,
}
#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub enum ActionBlend {
    Replace,
    Additive,
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct ActionClip {
    pub id: Id,
    pub action: Id,
    pub start: u32,
    pub end: u32,
    pub repeats: u32,
    pub weight: f64,
    pub blend: ActionBlend,
    pub enabled: bool,
    pub priority: i32,
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct Corrective {
    pub id: Id,
    pub name: String,
    pub node: NodeId,
    pub bone: BoneId,
    pub rest_angle: f64,
    pub full_angle: f64,
    pub deltas: BTreeMap<PointId, [f64; 2]>,
    pub enabled: bool,
}
impl Corrective {
    pub fn weight(&self, pose: &BonePose) -> f64 {
        let t = ((pose.get(&self.bone).copied().unwrap_or(0.) - self.rest_angle)
            / (self.full_angle - self.rest_angle))
            .clamp(0., 1.);
        t * t * (3. - 2. * t)
    }
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct MeshVertex {
    pub rest: [f64; 2],
    pub offset: [f64; 2],
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct Mesh {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub texture: Option<TextureMapping>,
    pub id: Id,
    pub name: String,
    pub node: NodeId,
    pub vertices: BTreeMap<Id, MeshVertex>,
    pub triangles: Vec<[Id; 3]>,
    pub enabled: bool,
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct Pin {
    pub id: Id,
    pub name: String,
    pub rest: [f64; 2],
    pub position: [f64; 2],
    pub radius: f64,
    pub nodes: Vec<NodeId>,
    pub enabled: bool,
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct IkTarget {
    pub id: Id,
    pub name: String,
    pub root: BoneId,
    pub tip: BoneId,
    pub position: [f64; 2],
    pub iterations: u32,
    pub max_stretch: f64,
    #[serde(default)]
    pub bend_positive: bool,
    pub enabled: bool,
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct SwitchGroup {
    pub selected: Option<NodeId>,
}
#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq)]
pub struct CharacterControls {
    pub actions: BTreeMap<Id, Action>,
    pub clips: BTreeMap<Id, ActionClip>,
    pub correctives: BTreeMap<Id, Corrective>,
    pub meshes: BTreeMap<Id, Mesh>,
    pub pins: BTreeMap<Id, Pin>,
    pub ik: BTreeMap<Id, IkTarget>,
    pub switches: BTreeMap<NodeId, SwitchGroup>,
}
impl CharacterControls {
    pub fn is_empty(&self) -> bool {
        self.actions.is_empty()
            && self.clips.is_empty()
            && self.correctives.is_empty()
            && self.meshes.is_empty()
            && self.pins.is_empty()
            && self.ik.is_empty()
            && self.switches.is_empty()
    }
    pub fn validate(&self, doc: &Document, used: &mut BTreeSet<Id>) -> Result<()> {
        ensure!(
            self.actions.len() <= 128
                && self.clips.len() <= 512
                && self.correctives.len() <= 256
                && self.meshes.len() <= 64
                && self.pins.len() <= 128
                && self.ik.len() <= 32,
            "Character control count exceeds limits"
        );
        let mut add = |id: Id| -> Result<()> {
            ensure!(
                id > 0 && used.insert(id),
                "Duplicate character control identity"
            );
            Ok(())
        };
        for (id, a) in &self.actions {
            ensure!(
                *id == a.id && a.name.len() <= 1024 && a.duration > 0 && a.duration <= 10000,
                "Invalid action"
            );
            if let Some(owner) = a.owner {
                ensure!(
                    doc.characters.set(owner).is_some()
                        && a.tracks
                            .values()
                            .all(|t| doc.channel_in_set(&t.target, owner)),
                    "Action channels must belong to their character bone set"
                );
            }
            add(*id)?;
        }
        for (id, c) in &self.clips {
            ensure!(
                *id == c.id
                    && self.actions.contains_key(&c.action)
                    && c.start < c.end
                    && c.end <= MAX_FRAME
                    && c.repeats > 0
                    && c.repeats <= 100
                    && c.weight.is_finite()
                    && (0. ..=1.).contains(&c.weight),
                "Invalid action clip"
            );
            add(*id)?;
        }
        for (id, c) in &self.correctives {
            ensure!(
                *id == c.id
                    && c.name.len() <= 1024
                    && doc.skeleton.bones.contains_key(&c.bone)
                    && c.rest_angle.is_finite()
                    && c.full_angle.is_finite()
                    && (c.full_angle - c.rest_angle).abs() > 1e-5
                    && c.rest_angle.abs() <= 1e6
                    && c.full_angle.abs() <= 1e6,
                "Invalid corrective driver"
            );
            add(*id)?;
            let g = node_geometry(doc, c.node)?;
            ensure!(
                c.deltas
                    .iter()
                    .all(|(id, d)| g.points.contains_key(id) && valid_xy(d)),
                "Corrective point references or deltas are invalid"
            );
        }
        let mut mesh_nodes = BTreeSet::new();
        for (id, m) in &self.meshes {
            ensure!(
                *id == m.id
                    && m.name.len() <= 1024
                    && mesh_nodes.insert(m.node)
                    && m.vertices.len() >= 3
                    && m.vertices.len() <= 1024
                    && m.triangles.len() <= 4096
                    && !m.triangles.is_empty(),
                "Invalid mesh or multiple meshes on one shape"
            );
            add(*id)?;
            if m.texture.is_none() {
                node_geometry(doc, m.node)?;
            }
            for (id, v) in &m.vertices {
                add(*id)?;
                ensure!(
                    valid_xy(&v.rest) && valid_xy(&v.offset),
                    "Invalid mesh vertex"
                );
            }
            m.validate_triangles()?;
            m.validate_texture(doc)?;
        }
        for (id, p) in &self.pins {
            ensure!(
                *id == p.id
                    && p.name.len() <= 1024
                    && valid_xy(&p.rest)
                    && valid_xy(&p.position)
                    && p.radius.is_finite()
                    && (0.01..=1e6).contains(&p.radius)
                    && !p.nodes.is_empty()
                    && p.nodes.len() <= 10000,
                "Invalid pin controller"
            );
            add(*id)?;
            let mut nodes = BTreeSet::new();
            for node in &p.nodes {
                if node_geometry(doc, *node).is_err() {
                    ensure!(
                        self.meshes
                            .values()
                            .any(|m| m.node == *node && m.texture.is_some()),
                        "Raster pins require a raster mesh"
                    );
                }
                ensure!(nodes.insert(*node), "Duplicate pin binding");
            }
        }
        let mut constrained = BTreeSet::new();
        let mut chains: Vec<Vec<Id>> = Vec::new();
        for (id, target) in &self.ik {
            ensure!(
                *id == target.id
                    && target.name.len() <= 1024
                    && valid_xy(&target.position)
                    && (1..=128).contains(&target.iterations)
                    && target.max_stretch.is_finite()
                    && (1. ..=3.).contains(&target.max_stretch),
                "Invalid IK target"
            );
            add(*id)?;
            let chain = doc.skeleton.chain(target.root, target.tip)?;
            ensure!(
                chain.len() >= 2 && chain.len() <= 32,
                "IK chains require 2–32 connected bones"
            );
            if target.enabled {
                let ancestors = |mut id: Id| {
                    let mut result = BTreeSet::new();
                    while let Some(parent) = doc.skeleton.bones[&id].parent {
                        result.insert(parent);
                        id = parent;
                    }
                    result
                };
                for previous in &chains {
                    ensure!(
                        !ancestors(chain[0]).iter().any(|id| previous.contains(id))
                            && !ancestors(previous[0]).iter().any(|id| chain.contains(id)),
                        "Enabled IK targets require independent constrained chains"
                    );
                }
                chains.push(chain.clone());
                for bone in chain {
                    ensure!(
                        constrained.insert(bone),
                        "Enabled IK targets cannot constrain overlapping chains"
                    );
                }
            }
        }
        for (group, switch) in &self.switches {
            let children = doc
                .root
                .find(*group)
                .context("Switch group is missing")?
                .children()?;
            ensure!(
                switch
                    .selected
                    .is_none_or(|id| children.iter().any(|n| n.id == id)),
                "Switch selection must be a direct child"
            );
        }
        let mut total = 0;
        for action in self.actions.values() {
            let mut targets = BTreeSet::new();
            ensure!(
                (action.owner.is_some() || !action.tracks.is_empty())
                    && action.tracks.len() <= 10000
                    && action.reference.len() == action.tracks.len()
                    && action
                        .reference
                        .keys()
                        .all(|id| action.tracks.contains_key(id)),
                "Action needs at least one track"
            );
            for (id, track) in &action.tracks {
                ensure!(
                    *id == track.id
                        && targets.insert(&track.target)
                        && !matches!(track.target, Channel::ActionWeight(_)),
                    "Invalid or cyclic action channel"
                );
                validate_track(track, doc, used)?;
                ensure!(
                    track.keys.iter().all(|k| k.frame < action.duration),
                    "Action key is outside its local range"
                );
                let reference = action
                    .reference
                    .get(&track.id)
                    .context("Action reference value is missing")?;
                doc.validate_animation_value(&track.target, reference)?;
                total += track.keys.len();
            }
        }
        ensure!(total <= 100000, "Action library exceeds 100,000 keys");
        Ok(())
    }
    pub fn prune(&mut self, doc: &Document) {
        let path_exists = |id| node_geometry(doc, id).is_ok();
        self.correctives
            .retain(|_, c| path_exists(c.node) && doc.skeleton.bones.contains_key(&c.bone));
        self.meshes.retain(|_, m| {
            if m.texture.is_some() {
                texture_size(doc, m.node).is_ok()
            } else {
                path_exists(m.node)
            }
        });
        for mesh in self.meshes.values_mut() {
            if let Some(t) = &mut mesh.texture {
                t.weights.retain(|_, w| {
                    w.retain(|i| doc.skeleton.bones.contains_key(&i.bone));
                    if w.is_empty() {
                        false
                    } else {
                        *w = normalize_weights(w.clone()).unwrap();
                        true
                    }
                });
            }
        }
        self.pins.retain(|_, p| {
            p.nodes.retain(|id| {
                path_exists(*id)
                    || self
                        .meshes
                        .values()
                        .any(|m| m.node == *id && m.texture.is_some())
            });
            !p.nodes.is_empty()
        });
        self.ik
            .retain(|_, t| doc.skeleton.chain(t.root, t.tip).is_ok());
        self.switches.retain(|id, s| {
            let Some(n) = doc.root.find(*id) else {
                return false;
            };
            let Ok(children) = n.children() else {
                return false;
            };
            if s.selected
                .is_some_and(|id| !children.iter().any(|n| n.id == id))
            {
                s.selected = children.first().map(|n| n.id);
            }
            true
        });
        // Action-weight outputs are forbidden, so pruning does not need a feedback solver.
        let mut context = doc.clone();
        context.assets.clear();
        context.source_svg.clear();
        context.controls = self.clone();
        self.actions.retain(|_, action| {
            action.tracks.retain(|_, t| context.channel_is_valid(t));
            action
                .reference
                .retain(|id, _| action.tracks.contains_key(id));
            action.owner.is_some() || !action.tracks.is_empty()
        });
        self.clips
            .retain(|_, clip| self.actions.contains_key(&clip.action));
    }
}
pub fn node_geometry(doc: &Document, node: NodeId) -> Result<&Geometry> {
    let n = doc.root.find(node).context("Vector shape is missing")?;
    let Content::Path { geometry, .. } = n.content else {
        anyhow::bail!("This control requires a vector shape");
    };
    doc.geometry(geometry)
}
pub fn valid_xy(p: &[f64; 2]) -> bool {
    p.iter().all(|v| v.is_finite() && v.abs() <= 1e6)
}
