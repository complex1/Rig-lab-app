use super::*;
use std::collections::BTreeSet;
#[derive(Clone, Debug)]
pub enum ActionEdit {
    New {
        owner: Id,
        name: String,
        duration: u32,
    },
    Update {
        action: Id,
        tracks: BTreeMap<Id, Track>,
        duration: u32,
        next_id: Id,
    },
    Retarget {
        action: Id,
        target: Id,
        mapping: BTreeMap<Id, Id>,
        name: String,
        bone_motion_only: bool,
        clamp_limits: bool,
    },
}
impl From<ActionEdit> for Edit {
    fn from(e: ActionEdit) -> Self {
        Self::Action(Box::new(e))
    }
}
#[derive(Clone, Debug, PartialEq)]
pub struct RetargetReview {
    pub bones: BTreeSet<Id>,
    pub excluded_tracks: usize,
    pub clamped_keys: usize,
}
impl Document {
    pub fn retarget_review(
        &self,
        action: Id,
        target: Id,
        mapping: &BTreeMap<Id, Id>,
    ) -> Result<RetargetReview> {
        let a = self
            .controls
            .actions
            .get(&action)
            .context("Source action missing")?;
        let (_, set) = self
            .characters
            .set(target)
            .context("Choose a target bone set")?;
        ensure!(
            a.owner != Some(target),
            "Choose a different target bone set"
        );
        let bones: BTreeSet<_> = a
            .tracks
            .values()
            .filter_map(|t| {
                if let Channel::BoneAngle(id) = t.target {
                    Some(id)
                } else {
                    None
                }
            })
            .collect();
        ensure!(
            !bones.is_empty(),
            "Source action has no bone rotation channels"
        );
        ensure!(
            mapping.keys().copied().collect::<BTreeSet<_>>() == bones,
            "Map every animated source bone"
        );
        let mut used = BTreeSet::new();
        for (source, dest) in mapping {
            ensure!(
                set.bones.contains(dest) && used.insert(*dest),
                "Map to unique bones in the target set"
            );
            if let Some(parent) = self.skeleton.bones[source].parent
                && let Some(mapped) = mapping.get(&parent)
            {
                ensure!(
                    self.skeleton.bones[dest].parent == Some(*mapped),
                    "Mapped parent/child hierarchy differs"
                );
            }
        }
        let mut clamped_keys = 0;
        for t in a.tracks.values() {
            if let Channel::BoneAngle(source) = t.target
                && let Some([lo, hi]) = self.skeleton.bones[&mapping[&source]].limits
            {
                for k in &t.keys {
                    if let AnimValue::Angle(v) = k.value
                        && v.clamp(lo, hi) != v
                    {
                        clamped_keys += 1;
                    }
                }
            }
        }
        Ok(RetargetReview {
            excluded_tracks: a.tracks.len() - bones.len(),
            bones,
            clamped_keys,
        })
    }
    pub fn match_retarget_bones(&self, action: Id, target: Id) -> BTreeMap<Id, Id> {
        let Some(a) = self.controls.actions.get(&action) else {
            return BTreeMap::new();
        };
        let Some((_, s)) = self.characters.set(target) else {
            return BTreeMap::new();
        };
        let normalize = |name: &str| {
            name.chars()
                .filter(|c| c.is_alphanumeric())
                .flat_map(char::to_lowercase)
                .collect::<String>()
        };
        let mut out = BTreeMap::new();
        for t in a.tracks.values() {
            if let Channel::BoneAngle(id) = t.target {
                let name = normalize(&self.skeleton.bones[&id].name);
                let matches: Vec<_> = s
                    .bones
                    .iter()
                    .filter(|b| normalize(&self.skeleton.bones[b].name) == name)
                    .copied()
                    .collect();
                if matches.len() == 1 {
                    out.insert(id, matches[0]);
                }
            }
        }
        out
    }
}
pub(super) fn create(doc: &mut Document, edit: ActionEdit) -> Result<Patch> {
    let mut controls = doc.controls.clone();
    match edit {
        ActionEdit::New {
            owner,
            name,
            duration,
        } => {
            ensure!(
                doc.characters.set(owner).is_some(),
                "Choose a character bone set"
            );
            let id = doc.ids.allocate()?;
            controls.actions.insert(
                id,
                Action {
                    owner: Some(owner),
                    id,
                    name,
                    duration,
                    tracks: BTreeMap::new(),
                    reference: BTreeMap::new(),
                },
            );
        }
        ActionEdit::Update {
            action,
            tracks,
            duration,
            next_id,
        } => {
            ensure!(
                next_id >= doc.ids.next,
                "Action draft uses an obsolete identity allocator"
            );
            doc.ids.next = next_id;
            let a = controls
                .actions
                .get_mut(&action)
                .context("Action missing")?;
            a.duration = duration;
            a.reference = tracks
                .values()
                .map(|t| {
                    Ok((
                        t.id,
                        t.sample_local(0.).unwrap_or(doc.base_value(&t.target)?),
                    ))
                })
                .collect::<Result<_>>()?;
            a.tracks = tracks;
        }
        ActionEdit::Retarget {
            action,
            target,
            mapping,
            name,
            bone_motion_only,
            clamp_limits,
        } => {
            let review = doc.retarget_review(action, target, &mapping)?;
            ensure!(
                review.excluded_tracks == 0 || bone_motion_only,
                "Confirm bone motion only: {} non-bone tracks will be excluded",
                review.excluded_tracks
            );
            ensure!(
                review.clamped_keys == 0 || clamp_limits,
                "{} keys exceed target limits; review and enable clamping",
                review.clamped_keys
            );
            let source = controls.actions[&action].clone();
            let id = doc.ids.allocate()?;
            let mut a = Action {
                owner: Some(target),
                id,
                name,
                duration: source.duration,
                tracks: BTreeMap::new(),
                reference: BTreeMap::new(),
            };
            for mut t in source.tracks.into_values() {
                let Channel::BoneAngle(source) = t.target else {
                    continue;
                };
                let target = mapping[&source];
                let reference = controls.actions[&action].reference[&t.id].clone();
                t.id = doc.ids.allocate()?;
                t.target = Channel::BoneAngle(target);
                for k in &mut t.keys {
                    k.id = doc.ids.allocate()?;
                    if clamp_limits
                        && let Some([lo, hi]) = doc.skeleton.bones[&target].limits
                        && let AnimValue::Angle(v) = &mut k.value
                    {
                        *v = v.clamp(lo, hi);
                    }
                }
                let mut reference = reference;
                if clamp_limits
                    && let Some([lo, hi]) = doc.skeleton.bones[&target].limits
                    && let AnimValue::Angle(v) = &mut reference
                {
                    *v = v.clamp(lo, hi);
                }
                a.reference.insert(t.id, reference);
                a.tracks.insert(t.id, t);
            }
            controls.actions.insert(id, a);
        }
    }
    let mut check = doc.clone();
    check.controls = controls.clone();
    check.validate()?;
    Ok(Patch::Controls(Box::new(controls)))
}
