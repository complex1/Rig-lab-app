//! Character ownership is separate from the scene-wide bone ID registry.
use crate::*;
use anyhow::{Context, Result, ensure};
use kurbo::Affine;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct BoneSet {
    pub name: String,
    pub bones: BTreeSet<Id>,
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct CharacterRig {
    pub id: Id,
    pub name: String,
    pub root: Id,
    pub anchor: Matrix,
    pub sets: BTreeMap<Id, BoneSet>,
}
#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq)]
pub struct Characters {
    pub rigs: BTreeMap<Id, CharacterRig>,
}
impl Characters {
    pub fn bone_owner(&self, bone: Id) -> Option<(&CharacterRig, Id)> {
        self.rigs.values().find_map(|r| {
            r.sets
                .iter()
                .find(|(_, s)| s.bones.contains(&bone))
                .map(|(id, _)| (r, *id))
        })
    }
    pub fn node_owner(&self, doc: &Document, node: Id) -> Option<(&CharacterRig, Id)> {
        self.rigs.values().find_map(|r| {
            r.sets
                .keys()
                .find(|id| doc.root.find(**id).is_some_and(|n| n.find(node).is_some()))
                .map(|id| (r, *id))
        })
    }
    pub fn set(&self, id: Id) -> Option<(&CharacterRig, &BoneSet)> {
        self.rigs
            .values()
            .find_map(|r| r.sets.get(&id).map(|s| (r, s)))
    }
    pub fn validate(&self, doc: &Document, used: &mut BTreeSet<Id>) -> Result<()> {
        ensure!(
            self.rigs.len() <= 32,
            "At most 32 character rigs are supported"
        );
        let mut bones = BTreeSet::new();
        let mut roots = BTreeSet::new();
        for (id, r) in &self.rigs {
            ensure!(
                *id > 0
                    && *id == r.id
                    && used.insert(*id)
                    && r.name.len() <= 1024
                    && !r.name.trim().is_empty()
                    && roots.insert(r.root)
                    && !r.sets.is_empty()
                    && r.sets.len() <= 16,
                "Invalid character identity/name or bone-set count"
            );
            crate::document::validate_matrix(r.anchor)?;
            let children = doc
                .root
                .find(r.root)
                .context("Character root missing")?
                .children()?;
            ensure!(
                children.len() == r.sets.len()
                    && children.iter().all(|n| r.sets.contains_key(&n.id)),
                "Character branches must remain direct bone-set children; use character tools to copy/remove a set"
            );
            let switch = doc
                .controls
                .switches
                .get(&r.root)
                .context("Character needs a bone-set switch")?;
            ensure!(
                switch.selected.is_some_and(|id| r.sets.contains_key(&id)),
                "Choose an existing default bone set"
            );
            for (set, s) in &r.sets {
                ensure!(
                    !s.bones.is_empty() && s.name.len() <= 1024 && !s.name.trim().is_empty(),
                    "Bone sets require a name and skeleton"
                );
                doc.root
                    .find(*set)
                    .context("Bone-set branch missing")?
                    .children()?;
                for id in &s.bones {
                    let b = doc
                        .skeleton
                        .bones
                        .get(id)
                        .context("Bone-set bone missing")?;
                    ensure!(
                        bones.insert(*id) && b.parent.is_none_or(|id| s.bones.contains(&id)),
                        "Bone sets must own independent complete bone hierarchies"
                    );
                }
            }
        }
        for b in doc.skeleton.bones.values() {
            if let Some(parent) = b.parent {
                ensure!(
                    self.bone_owner(b.id).map(|(_, s)| s)
                        == self.bone_owner(parent).map(|(_, s)| s),
                    "Bone hierarchy crosses independent character sets"
                );
            }
        }
        for r in self.rigs.values() {
            ensure!(
                self.rigs.values().all(|other| r.id == other.id
                    || doc.root.find(r.root).unwrap().find(other.root).is_none()),
                "Character roots cannot be nested"
            );
        }
        let check = |node: Id, bone: Id| -> Result<()> {
            if let Some((_, set)) = self.bone_owner(bone) {
                ensure!(
                    doc.root.find(set).is_some_and(|n| n.find(node).is_some()),
                    "A character bone cannot drive artwork outside its bone set"
                );
            }
            if let Some((r, set)) = self.node_owner(doc, node) {
                ensure!(
                    r.sets[&set].bones.contains(&bone),
                    "Artwork is bound to another bone set; remap its bones first"
                );
            }
            Ok(())
        };
        for (node, b) in &doc.skeleton.bindings {
            for id in binding_bones(b) {
                check(*node, id)?;
            }
        }
        for m in doc.controls.meshes.values() {
            if let Some(t) = &m.texture {
                for i in t.weights.values().flatten() {
                    check(m.node, i.bone)?;
                }
            }
        }
        for c in doc.controls.correctives.values() {
            check(c.node, c.bone)?;
        }
        for p in doc.controls.pins.values() {
            let owners: BTreeSet<_> = p
                .nodes
                .iter()
                .map(|n| self.node_owner(doc, *n).map(|(_, s)| s))
                .collect();
            ensure!(
                owners.len() <= 1,
                "Pins cannot cross character bone-set ownership"
            );
        }
        for variant in doc.motion.rigs.values() {
            for branch in &variant.variants {
                for (node, binding) in &branch.bindings {
                    for bone in binding_bones(binding) {
                        check(*node, bone)?;
                    }
                }
                let owner = self.node_owner(doc, branch.child).map(|(_, s)| s);
                ensure!(
                    branch
                        .pose
                        .keys()
                        .all(|id| self.bone_owner(*id).map(|(_, s)| s) == owner),
                    "Pose/binding variants cannot drive another character or bone set; use independent character sets"
                );
            }
        }
        for ik in doc.controls.ik.values() {
            ensure!(
                self.bone_owner(ik.root).map(|(_, s)| s) == self.bone_owner(ik.tip).map(|(_, s)| s),
                "IK cannot cross bone sets"
            );
        }
        Ok(())
    }
    pub fn setup(&self, controls: &CharacterControls, root: &mut Node) {
        for r in self.rigs.values() {
            let selected = controls.switches.get(&r.root).and_then(|s| s.selected);
            if let Some(n) = root.find_mut(r.root)
                && let Ok(children) = n.children_mut()
            {
                for c in children {
                    c.visible &= Some(c.id) == selected;
                }
            }
        }
    }
}
pub fn binding_bones(binding: &Binding) -> BTreeSet<Id> {
    match binding {
        Binding::Rigid(id) => BTreeSet::from([*id]),
        Binding::LegacySpatial { upper, lower, .. } => BTreeSet::from([*upper, *lower]),
        Binding::Weighted { allowed, .. } => allowed.iter().copied().collect(),
    }
}
impl Document {
    pub fn channel_nodes(&self, t: &Channel) -> Vec<Id> {
        if let Some(id) = t.node() {
            return vec![id];
        }
        match t {
            Channel::Effect { effect, .. } => self
                .layer_effect(*effect)
                .map(|(n, _)| vec![n])
                .unwrap_or_default(),
            Channel::MeshVertex { mesh, .. } => self
                .controls
                .meshes
                .get(mesh)
                .map(|m| vec![m.node])
                .unwrap_or_default(),
            Channel::PinPosition(id) => self
                .controls
                .pins
                .get(id)
                .map(|p| p.nodes.clone())
                .unwrap_or_default(),
            Channel::IkPosition(id) => self
                .controls
                .ik
                .get(id)
                .and_then(|ik| self.characters.bone_owner(ik.root))
                .map(|(_, s)| vec![s])
                .unwrap_or_default(),
            Channel::CurverPoint { id, .. } => self
                .motion
                .curvers
                .get(id)
                .map(|m| vec![m.node])
                .unwrap_or_default(),
            Channel::QuadCorner { id, .. } => self
                .motion
                .quads
                .get(id)
                .map(|m| vec![m.node])
                .unwrap_or_default(),
            Channel::PathProgress(id) => self
                .motion
                .followers
                .get(id)
                .map(|m| vec![m.node])
                .unwrap_or_default(),
            Channel::RigVariant(id) => self
                .motion
                .rigs
                .get(id)
                .map(|m| vec![m.group])
                .unwrap_or_default(),
            Channel::BoilAmount(id) => self
                .motion
                .boils
                .get(id)
                .map(|m| vec![m.node])
                .unwrap_or_default(),
            _ => vec![],
        }
    }
    pub fn channel_in_set(&self, t: &Channel, set: Id) -> bool {
        let Some((_, s)) = self.characters.set(set) else {
            return false;
        };
        if let Channel::BoneAngle(id) = t {
            return s.bones.contains(id);
        }
        let nodes = self.channel_nodes(t);
        !nodes.is_empty()
            && nodes
                .iter()
                .all(|id| self.root.find(set).is_some_and(|n| n.find(*id).is_some()))
    }
}
impl EvaluatedFrame {
    pub fn character_matrix(&self, doc: &Document, bone: Id) -> Result<Affine> {
        let Some((r, _)) = doc.characters.bone_owner(bone) else {
            return Ok(Affine::IDENTITY);
        };
        Ok(doc.scene_motion(&self.root).inverse()
            * self.root.world_transform(r.root)?
            * Affine::new(r.anchor).inverse())
    }
    pub fn bone_visible(&self, doc: &Document, bone: Id) -> bool {
        let Some((r, set)) = doc.characters.bone_owner(bone) else {
            return true;
        };
        let selected = match self.values.get(&Channel::SwitchChild(r.root)) {
            Some(AnimValue::Choice(id)) => *id,
            _ => doc.controls.switches.get(&r.root).and_then(|s| s.selected),
        };
        selected == Some(set)
    }
    pub fn node_view(&self, doc: &Document, node: Id) -> Result<Affine> {
        let motion = doc.scene_motion(&self.root);
        Ok(if let Some((r, _)) = doc.characters.node_owner(doc, node) {
            self.root.world_transform(r.root)? * Affine::new(r.anchor).inverse()
        } else {
            motion
        })
    }
    pub fn node_set_visible(&self, doc: &Document, node: Id) -> bool {
        doc.characters.node_owner(doc, node).is_none_or(|(r, set)| {
            match self.values.get(&Channel::SwitchChild(r.root)) {
                Some(AnimValue::Choice(selected)) => *selected == Some(set),
                _ => doc
                    .controls
                    .switches
                    .get(&r.root)
                    .is_some_and(|s| s.selected == Some(set)),
            }
        })
    }
    pub fn bone_view(&self, doc: &Document, bone: Id) -> Result<Affine> {
        Ok(doc.scene_motion(&self.root) * self.character_matrix(doc, bone)?)
    }
    pub fn pin_delta(&self, doc: &Document, node: Id, base: kurbo::Point) -> Result<kurbo::Vec2> {
        let transform = if let Some((r, _)) = doc.characters.node_owner(doc, node) {
            doc.scene_motion(&self.root).inverse()
                * self.root.world_transform(r.root)?
                * Affine::new(r.anchor).inverse()
        } else {
            Affine::IDENTITY
        };
        let source = transform.inverse() * base;
        let mut delta = kurbo::Vec2::ZERO;
        for pin in self
            .pins
            .iter()
            .filter(|p| p.enabled && p.nodes.contains(&node))
        {
            let t = (1. - (source - point(pin.rest)).hypot() / pin.radius).clamp(0., 1.);
            delta += (point(pin.position) - point(pin.rest)) * (t * t * (3. - 2. * t));
        }
        Ok(transform * (source + delta) - base)
    }
}
impl Document {
    /// A transient action workspace with the shot, clips and legacy pose keys removed.
    pub fn action_document(&self, action: Id) -> Result<Document> {
        let a = self
            .controls
            .actions
            .get(&action)
            .context("Select an action")?;
        let mut d = self.clone();
        d.animation.tracks = a.tracks.clone();
        d.animation.shot.start = 0;
        d.animation.shot.end = a.duration;
        d.controls.actions.clear();
        d.controls.clips.clear();
        d.keys.clear();
        d.skeleton.keys.clear();
        if let Some(set) = a.owner {
            let (r, _) = self
                .characters
                .set(set)
                .context("Action bone set missing")?;
            d.controls.switches.get_mut(&r.root).unwrap().selected = Some(set);
        }
        d.validate()?;
        Ok(d)
    }
    /// Turn a reviewed workspace into one undoable action update. Structural changes are rejected.
    pub fn action_update(&self, action: Id, working: &Document) -> Result<Edit> {
        working.validate()?;
        let base = self.action_document(action)?;
        let mut check = working.clone();
        ensure!(
            working.animation.shot.start == 0
                && working.animation.shot.end <= 10000
                && working.animation.shot.fps_num == base.animation.shot.fps_num
                && working.animation.shot.fps_den == base.animation.shot.fps_den,
            "Action duration must be 1–10,000 local frames at the shot frame rate"
        );
        check.animation = base.animation;
        check.ids = base.ids.clone();
        let mut expected = self.action_document(action)?;
        expected.ids = check.ids.clone();
        ensure!(
            check == expected,
            "Action drafts can change keys and duration only; cancel or apply before changing rig structure"
        );
        if let Some(owner) = self.controls.actions[&action].owner {
            ensure!(
                working
                    .animation
                    .tracks
                    .values()
                    .all(|t| self.channel_in_set(&t.target, owner)),
                "Action keys must belong to the chosen character bone set"
            );
        }
        Ok(ActionEdit::Update {
            action,
            tracks: working.animation.tracks.clone(),
            duration: working.animation.shot.end,
            next_id: working.ids.next,
        }
        .into())
    }
}
