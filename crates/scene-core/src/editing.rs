mod effect_edit;
pub use effect_edit::EffectEdit;
mod character_edit;
pub use character_edit::CharacterEdit;
mod action_edit;
pub use action_edit::{ActionEdit, RetargetReview};
mod tracking_edit;
pub use tracking_edit::{DecodedVideo, TrackingEdit};
mod scene_edit;
pub use scene_edit::SceneEdit;
mod motion_edit;
pub use motion_edit::{MotionEdit, NewMotion};
mod media_edit;
pub use media_edit::MediaEdit;
mod art_edit;
pub use art_edit::ArtEdit;
mod raster_edit;
pub use raster_edit::RasterEdit;
mod topology_edit;
pub use topology_edit::{TopologyEdit, TopologyImpact, topology_impact};
mod text_edit;
pub use text_edit::TextEdit;
mod texture_mesh_edit;
pub use texture_mesh_edit::TextureMeshEdit;
mod exposure_edit;
pub use exposure_edit::ExposureEdit;
mod advanced_edit;
pub use advanced_edit::{ControlKind, NewControl};
mod animation_edit;
use crate::*;
use anyhow::{Context, Result, bail, ensure};
use std::collections::BTreeMap;

#[derive(Clone, Debug)]
pub enum Edit {
    Effects(Box<EffectEdit>),
    Character(Box<CharacterEdit>),
    Action(Box<ActionEdit>),
    TextureMesh(Box<TextureMeshEdit>),
    Exposures(Box<ExposureEdit>),
    Text(Box<TextEdit>),
    Topology(Box<TopologyEdit>),
    Raster(Box<RasterEdit>),
    SetColorOutput(ColorOutput),
    Tracking(Box<TrackingEdit>),
    Scene(Box<SceneEdit>),
    Motion(Box<MotionEdit>),
    Media(Box<MediaEdit>),
    Art(Box<ArtEdit>),
    MovePoint {
        node: NodeId,
        point: PointId,
        to: [f64; 2],
        follow_handles: bool,
    },
    RenameLayer {
        node: NodeId,
        name: String,
    },
    SetVisible {
        node: NodeId,
        visible: bool,
    },
    SetLocked {
        node: NodeId,
        locked: bool,
    },
    SetTransform {
        node: NodeId,
        transform: Matrix,
    },
    SetBinding {
        node: NodeId,
        bound: bool,
    },
    SetFill {
        node: NodeId,
        fill: Option<Paint>,
    },
    SetOpacity {
        node: NodeId,
        opacity: f32,
    },
    ResizeCanvas {
        width: u16,
        height: u16,
    },
    NewGroup {
        parent: NodeId,
        name: String,
    },
    DuplicateLayer {
        node: NodeId,
        linked_geometry: bool,
    },
    DeleteLayer {
        node: NodeId,
    },
    ReparentLayer {
        node: NodeId,
        parent: NodeId,
        index: usize,
    },
    RenameProject(String),
    SetPose(Pose),
    SetRig(Rig),
    SetKey {
        frame: u32,
        pose: Option<Pose>,
    },
    CreateBone {
        parent: Option<BoneId>,
        head: [f64; 2],
        tip: [f64; 2],
        name: String,
    },
    UpdateBone(Bone),
    ReparentBone {
        bone: BoneId,
        parent: Option<BoneId>,
    },
    DeleteBone(BoneId),
    SetBonePose(BonePose),
    SetSkinBinding {
        node: NodeId,
        binding: Option<Binding>,
    },
    SetPointWeights {
        node: NodeId,
        point: PointId,
        weights: Vec<Influence>,
        follow_handles: bool,
    },
    SetBoneKey {
        frame: u32,
        pose: Option<BonePose>,
    },
    SetAnimationKey {
        target: Channel,
        frame: u32,
        value: AnimValue,
        interpolation: Interpolation,
    },
    KeyPose {
        frame: u32,
        pose: BonePose,
        create: bool,
        only_changed: bool,
    },
    EditAnimationKeys {
        ids: std::collections::BTreeSet<Id>,
        operation: KeyOperation,
    },
    SetRotationPath {
        track: Id,
        path: RotationPath,
    },
    SetShot(Shot),
    NewControl(NewControl),
    SetControls(Box<CharacterControls>),
    DeleteControl {
        kind: ControlKind,
        id: Id,
    },
    Batch(Vec<Edit>),
}

#[derive(Clone, Debug, PartialEq)]
enum Patch {
    CharacterDocument(Box<Document>),
    Characters(Box<Characters>),
    Geometry(Box<Geometry>),
    RasterTiles {
        node: NodeId,
        tiles: BTreeMap<u32, Option<std::sync::Arc<Vec<u8>>>>,
    },
    ColorOutput(ColorOutput),
    None,
    Points {
        geometry: GeometryId,
        positions: Vec<(PointId, [f64; 2])>,
    },
    Name(NodeId, String),
    Visible(NodeId, bool),
    Locked(NodeId, bool),
    Transform(NodeId, Matrix),
    Binding(NodeId, bool),
    Insert {
        parent: NodeId,
        index: usize,
        node: Box<Node>,
        geometries: Vec<Geometry>,
        assets: BTreeMap<String, Asset>,
    },
    Remove(NodeId),
    RemoveResources(NodeId, std::collections::BTreeSet<String>),
    Move {
        node: NodeId,
        parent: NodeId,
        index: usize,
        transform: Matrix,
    },
    Fill(NodeId, Option<Paint>),
    Opacity(NodeId, f32),
    Dimensions(u16, u16),
    ProjectName(String),
    Pose(Pose),
    Rig(Rig),
    Key(u32, Option<Pose>),
    Bone(BoneId, Option<Bone>),
    BonePose(BonePose),
    SkinBinding(NodeId, Option<Binding>),
    BoneKey(u32, Option<BonePose>),
    Skeleton(Skeleton),
    AnimationTrack(Id, Option<Track>),
    Shot(Shot),
    Controls(Box<CharacterControls>),
    PruneControls,
    Artwork(Box<Artwork>),
    Media(Box<Media>),
    Tracking(Box<Tracking>),
    Scene(Box<SceneSettings>),
    Motion(Box<Motion>),
    Bake(Box<motion_edit::BakeState>),
    Paints(NodeId, Option<Paint>, Option<Box<Outline>>),
    Batch(Vec<Patch>),
}

fn editable(doc: &Document, id: NodeId) -> Result<()> {
    ensure!(doc.root.find(id).is_some(), "Layer no longer exists");
    ensure!(
        !doc.effective_locked(id),
        "Unlock the layer or its parent before editing"
    );
    Ok(())
}

fn prepare(doc: &mut Document, edit: Edit) -> Result<Patch> {
    Ok(match edit {
        Edit::Effects(e) => return effect_edit::create(doc, *e),
        Edit::Character(e) => return character_edit::create(doc, *e),
        Edit::Action(e) => return action_edit::create(doc, *e),
        Edit::Exposures(edit) => return exposure_edit::create(doc, *edit),
        Edit::Text(edit) => return text_edit::create(doc, *edit),
        Edit::Topology(edit) => return topology_edit::create(doc, *edit),
        Edit::TextureMesh(edit) => return texture_mesh_edit::create(doc, *edit),
        Edit::Raster(edit) => return raster_edit::create(doc, *edit),
        Edit::SetColorOutput(v) => Patch::ColorOutput(v),
        Edit::Tracking(e) => tracking_edit::prepare_tracking(doc, *e)?,
        Edit::Scene(e) => scene_edit::prepare_scene(doc, *e)?,
        Edit::Motion(e) => motion_edit::prepare_motion(doc, *e)?,
        Edit::Media(e) => media_edit::prepare_media(doc, *e)?,
        Edit::Art(e) => art_edit::create(doc, *e)?,
        Edit::NewControl(request) => advanced_edit::create(doc, request)?,
        Edit::SetControls(controls) => {
            for (id, c) in &controls.correctives {
                if doc.controls.correctives.get(id) != Some(c) {
                    editable(doc, c.node)?;
                }
            }
            for (id, m) in &controls.meshes {
                if doc.controls.meshes.get(id) != Some(m) {
                    editable(doc, m.node)?;
                }
            }
            for (id, p) in &controls.pins {
                if doc.controls.pins.get(id) != Some(p) {
                    for node in &p.nodes {
                        editable(doc, *node)?;
                    }
                }
            }
            for (id, m) in &doc.controls.meshes {
                if controls.meshes.get(id) != Some(m) {
                    editable(doc, m.node)?;
                }
            }
            for (id, p) in &doc.controls.pins {
                if controls.pins.get(id) != Some(p) {
                    for node in &p.nodes {
                        editable(doc, *node)?;
                    }
                }
            }
            Patch::Controls(controls)
        }
        Edit::DeleteControl { kind, id } => {
            if matches!(kind, ControlKind::Mesh)
                && let Some(m) = doc.controls.meshes.get(&id)
            {
                editable(doc, m.node)?;
            }
            if matches!(kind, ControlKind::Pin)
                && let Some(p) = doc.controls.pins.get(&id)
            {
                for node in &p.nodes {
                    editable(doc, *node)?;
                }
            }
            advanced_edit::remove(doc, kind, id)
        }
        Edit::SetAnimationKey {
            target,
            frame,
            value,
            interpolation,
        } => animation_edit::key(doc, target, frame, value, interpolation, true)?,
        Edit::KeyPose {
            frame,
            pose,
            create,
            only_changed,
        } => animation_edit::pose(doc, frame, pose, create, only_changed)?,
        Edit::EditAnimationKeys { ids, operation } => {
            animation_edit::edit_keys(doc, ids, operation)?
        }
        Edit::SetRotationPath { track, path } => {
            if let Some(node) = doc
                .animation
                .tracks
                .get(&track)
                .and_then(|t| t.target.node())
            {
                editable(doc, node)?;
            }
            let mut value = doc
                .animation
                .tracks
                .get(&track)
                .context("Track no longer exists")?
                .clone();
            value.rotation = path;
            Patch::AnimationTrack(track, Some(value))
        }
        Edit::SetShot(shot) => {
            shot.validate()?;
            Patch::Shot(shot)
        }
        Edit::CreateBone {
            parent,
            head,
            tip,
            name,
        } => {
            let frames = doc.skeleton.rest_frames()?;
            let frame = parent
                .map(|id| {
                    frames
                        .get(&id)
                        .copied()
                        .context("Parent bone no longer exists")
                })
                .transpose()?
                .unwrap_or(kurbo::Affine::IDENTITY);
            let head = frame.inverse() * point(head);
            let tip = frame.inverse() * point(tip);
            let delta = tip - head;
            let id = doc.ids.allocate()?;
            let patch = Patch::Bone(
                id,
                Some(Bone {
                    id,
                    name,
                    parent,
                    origin: [head.x, head.y],
                    angle: delta.y.atan2(delta.x),
                    length: delta.hypot(),
                    limits: None,
                }),
            );
            if let Some((_, set)) = parent.and_then(|p| doc.characters.bone_owner(p)) {
                let mut c = doc.characters.clone();
                let r = c
                    .rigs
                    .values_mut()
                    .find(|r| r.sets.contains_key(&set))
                    .unwrap();
                r.sets.get_mut(&set).unwrap().bones.insert(id);
                Patch::Batch(vec![patch, Patch::Characters(Box::new(c))])
            } else {
                patch
            }
        }
        Edit::UpdateBone(bone) => {
            let old = doc
                .skeleton
                .bones
                .get(&bone.id)
                .context("Bone no longer exists")?;
            ensure!(
                bone.parent == old.parent,
                "Use the reparent command to change bone hierarchy"
            );
            let mut patches = vec![Patch::Bone(bone.id, Some(bone.clone()))];
            if old.length != bone.length {
                for child in doc.skeleton.bones.values().filter(|b| {
                    b.parent == Some(bone.id)
                        && (point(b.origin) - kurbo::Point::new(old.length, 0.)).hypot() < 1e-6
                }) {
                    let mut child = child.clone();
                    child.origin = [bone.length, 0.];
                    patches.push(Patch::Bone(child.id, Some(child)));
                }
            }
            if patches.len() == 1 {
                patches.pop().unwrap()
            } else {
                Patch::Batch(patches)
            }
        }
        Edit::ReparentBone { bone, parent } => {
            let frames = doc.skeleton.rest_frames()?;
            let mut value = doc
                .skeleton
                .bones
                .get(&bone)
                .context("Bone no longer exists")?
                .clone();
            let parent_frame = parent
                .map(|id| {
                    frames
                        .get(&id)
                        .copied()
                        .context("Parent bone no longer exists")
                })
                .transpose()?
                .unwrap_or(kurbo::Affine::IDENTITY);
            let local = parent_frame.inverse() * frames[&bone];
            let head = local * kurbo::Point::ZERO;
            let m = local.as_coeffs();
            value.parent = parent;
            value.origin = [head.x, head.y];
            value.angle = m[1].atan2(m[0]);
            Patch::Bone(bone, Some(value))
        }
        Edit::DeleteBone(id) => {
            ensure!(
                doc.skeleton.bones.contains_key(&id),
                "Bone no longer exists"
            );
            let mut skeleton = doc.skeleton.clone();
            let mut removed = std::collections::BTreeSet::from([id]);
            loop {
                let before = removed.len();
                for b in skeleton.bones.values() {
                    if b.parent.is_some_and(|p| removed.contains(&p)) {
                        removed.insert(b.id);
                    }
                }
                if removed.len() == before {
                    break;
                }
            }
            skeleton.bones.retain(|id, _| !removed.contains(id));
            skeleton.pose.retain(|id, _| !removed.contains(id));
            for key in &mut skeleton.keys {
                key.pose.retain(|id, _| !removed.contains(id));
            }
            skeleton.bindings.retain(|_, binding| match binding {
                Binding::Rigid(id) => !removed.contains(id),
                Binding::LegacySpatial { upper, lower, .. } => {
                    !removed.contains(upper) && !removed.contains(lower)
                }
                Binding::Weighted { allowed, weights } => {
                    allowed.retain(|id| !removed.contains(id));
                    if allowed.is_empty() {
                        return false;
                    }
                    for w in weights.values_mut() {
                        w.retain(|i| !removed.contains(&i.bone));
                        *w = normalize_weights(w.clone()).unwrap_or_else(|_| {
                            vec![Influence {
                                bone: allowed[0],
                                weight: 1.,
                            }]
                        });
                    }
                    true
                }
            });
            let mut characters = doc.characters.clone();
            for r in characters.rigs.values_mut() {
                for s in r.sets.values_mut() {
                    s.bones.retain(|id| !removed.contains(id));
                    ensure!(
                        !s.bones.is_empty(),
                        "Delete the complete bone set using Characters instead of removing its last bone"
                    );
                }
            }
            let mut patches = vec![
                Patch::Skeleton(skeleton),
                Patch::Characters(Box::new(characters)),
                Patch::PruneControls,
            ];
            patches.extend(
                doc.animation
                    .tracks
                    .values()
                    .filter(|t| matches!(t.target,Channel::BoneAngle(id) if removed.contains(&id)))
                    .map(|t| Patch::AnimationTrack(t.id, None)),
            );
            Patch::Batch(patches)
        }
        Edit::SetBonePose(mut pose) => {
            for (id, angle) in &mut pose {
                *angle = doc
                    .skeleton
                    .bones
                    .get(id)
                    .context("Bone no longer exists")?
                    .clamped(*angle);
            }
            Patch::BonePose(pose)
        }
        Edit::SetSkinBinding { node, binding } => {
            editable(doc, node)?;
            Patch::SkinBinding(node, binding)
        }
        Edit::SetPointWeights {
            node,
            point,
            weights,
            follow_handles,
        } => {
            editable(doc, node)?;
            let Content::Path { geometry, .. } = doc.root.find(node).unwrap().content else {
                bail!("Select a vector shape");
            };
            let mut binding = doc
                .skeleton
                .bindings
                .get(&node)
                .context("Apply weighted binding first")?
                .clone();
            let Binding::Weighted {
                allowed,
                weights: values,
            } = &mut binding
            else {
                bail!("Apply weighted binding first");
            };
            let weights = normalize_weights(weights)?;
            ensure!(
                weights.iter().all(|i| allowed.contains(&i.bone)),
                "Weight uses a bone outside the allowed set"
            );
            let g = doc.geometry(geometry)?;
            let to = g
                .points
                .get(&point)
                .context("Point no longer exists")?
                .position;
            for (id, _) in g.move_targets(point, to, follow_handles)? {
                values.insert(id, weights.clone());
            }
            Patch::SkinBinding(node, Some(binding))
        }
        Edit::SetBoneKey { frame, pose } => Patch::BoneKey(frame, pose),
        Edit::MovePoint {
            node,
            point,
            to,
            follow_handles,
        } => {
            editable(doc, node)?;
            ensure!(
                !doc.artwork.texts.contains_key(&node),
                "Convert text to outlines before editing points"
            );
            let Content::Path { geometry, .. } = doc.root.find(node).unwrap().content else {
                bail!("Select a vector shape to edit its points");
            };
            // A shared curve cannot be modified through an unlocked alias of a locked shape.
            let mut shared_locked = false;
            doc.root.visit(0, &mut |node, _| {
                if (matches!(node.content,Content::Path { geometry:id,.. } if id==geometry)
                    || matches!(node.content,Content::Group { clip:Some(id),.. } if id==geometry))
                    && doc.effective_locked(node.id)
                {
                    shared_locked = true;
                }
            });
            ensure!(
                !shared_locked,
                "Another shape sharing this geometry is locked"
            );
            Patch::Points {
                geometry,
                positions: doc
                    .geometry(geometry)?
                    .move_targets(point, to, follow_handles)?,
            }
        }
        Edit::RenameLayer { node, name } => {
            editable(doc, node)?;
            Patch::Name(node, name)
        }
        Edit::SetVisible { node, visible } => Patch::Visible(node, visible),
        Edit::SetLocked { node, locked } => Patch::Locked(node, locked),
        Edit::SetTransform { node, transform } => {
            editable(doc, node)?;
            validate_matrix(transform)?;
            Patch::Transform(node, transform)
        }
        Edit::SetBinding { node, bound } => {
            editable(doc, node)?;
            Patch::Binding(node, bound)
        }
        Edit::SetFill { node, fill } => {
            editable(doc, node)?;
            ensure!(
                !doc.artwork.links.contains_key(&node),
                "Detach the linked style before editing this fill"
            );
            Patch::Fill(node, fill)
        }
        Edit::SetOpacity { node, opacity } => {
            editable(doc, node)?;
            Patch::Opacity(node, opacity)
        }
        Edit::ResizeCanvas { width, height } => Patch::Dimensions(width, height),
        Edit::NewGroup { parent, name } => {
            editable(doc, parent)?;
            let index = doc.root.find(parent).unwrap().children()?.len();
            let node = Node {
                id: doc.ids.allocate()?,
                source_id: String::new(),
                name,
                visible: true,
                locked: false,
                transform: IDENTITY,
                content: Content::Group {
                    opacity: 1.,
                    clip: None,
                    children: Vec::new(),
                },
            };
            Patch::Insert {
                parent,
                index,
                node: Box::new(node),
                geometries: Vec::new(),
                assets: BTreeMap::new(),
            }
        }
        Edit::DuplicateLayer {
            node,
            linked_geometry,
        } => {
            if let Some(rig) = doc.characters.rigs.values().find(|r| r.root == node) {
                let rig = rig.id;
                let parent = doc.parent_of(node).unwrap().0;
                return character_edit::create(
                    doc,
                    CharacterEdit::Duplicate {
                        rig,
                        parent,
                        offset: [24., 24.],
                    },
                );
            }
            ensure!(
                doc.characters.set(node).is_none(),
                "Use Copy bone set to duplicate this branch independently"
            );
            editable(doc, node)?;
            let (parent, index) = doc
                .parent_of(node)
                .context("The document root cannot be duplicated")?;
            let mut copy = doc.root.find(node).unwrap().clone();
            let mut geometries = Vec::new();
            let mut remap = BTreeMap::new();
            let mut point_remap = BTreeMap::new();
            let mut contains_text = false;
            copy.visit(0, &mut |n, _| {
                contains_text |= doc.artwork.texts.contains_key(&n.id)
            });
            if !linked_geometry || contains_text {
                for id in copy.references().0 {
                    let g = doc.geometry(id)?.clone().remapped(&mut doc.ids)?;
                    point_remap.extend(
                        doc.geometry(id)?
                            .points
                            .keys()
                            .copied()
                            .zip(g.points.keys().copied()),
                    );
                    remap.insert(id, g.id);
                    geometries.push(g);
                }
            }
            fn remap_node(
                node: &mut Node,
                ids: &mut Ids,
                mapping: &BTreeMap<Id, Id>,
            ) -> Result<()> {
                node.id = ids.allocate()?;
                node.source_id.clear();
                match &mut node.content {
                    Content::Group { clip, children, .. } => {
                        if let Some(id) = clip {
                            *id = mapping.get(id).copied().unwrap_or(*id);
                        }
                        for child in children {
                            remap_node(child, ids, mapping)?;
                        }
                    }
                    Content::Path { geometry, .. } => {
                        *geometry = mapping.get(geometry).copied().unwrap_or(*geometry)
                    }
                    _ => {}
                }
                Ok(())
            }
            let mut old_nodes = Vec::new();
            copy.visit(0, &mut |n, _| old_nodes.push(n.id));
            remap_node(&mut copy, &mut doc.ids, &remap)?;
            let mut new_nodes = Vec::new();
            copy.visit(0, &mut |n, _| new_nodes.push(n.id));
            let mut bindings = Vec::new();
            let mapping: BTreeMap<_, _> = old_nodes.into_iter().zip(new_nodes).collect();
            let (motion_patch, motion_ids) = motion_edit::duplicate(doc, &mapping, &point_remap)?;
            bindings.push(tracking_edit::duplicate(doc, &mapping)?);
            bindings.push(scene_edit::duplicate(doc, &mapping));
            bindings.push(motion_patch);
            let mut filters = BTreeMap::new();
            for (node, stack) in &doc.artwork.filters {
                if mapping.contains_key(node) {
                    for e in stack {
                        filters.insert(e.id, doc.ids.allocate()?);
                    }
                }
            }
            let advanced =
                advanced_edit::duplicate(doc, &mapping, &point_remap, &motion_ids, &filters)?;
            bindings.extend(advanced);
            bindings.push(art_edit::duplicate(doc, &mapping, &filters)?);
            let mut media = doc.media.clone();
            for (old, new) in &mapping {
                if let Some(source) = doc.media.sources.get(old) {
                    media.sources.insert(*new, source.clone());
                }
            }
            if media != doc.media {
                bindings.push(Patch::Media(Box::new(media)));
            }
            for (old, new) in &mapping {
                let (old, new) = (*old, *new);
                for track in doc
                    .animation
                    .tracks
                    .values()
                    .filter(|t| t.target.node() == Some(old))
                {
                    let mut copy = track.clone();
                    copy.id = doc.ids.allocate()?;
                    copy.target = copy.target.remap_node(new);
                    if let Channel::PointOffset { point, .. } = &mut copy.target {
                        *point = point_remap.get(point).copied().unwrap_or(*point);
                    }
                    for key in &mut copy.keys {
                        if let AnimValue::Choice(Some(child)) = &mut key.value {
                            *child = mapping.get(child).copied().unwrap_or(*child);
                        }
                    }
                    for key in &mut copy.keys {
                        key.id = doc.ids.allocate()?;
                    }
                    bindings.push(Patch::AnimationTrack(copy.id, Some(copy)));
                }
                if let Some(mut binding) = doc.skeleton.bindings.get(&old).cloned() {
                    if !linked_geometry && let Binding::Weighted { weights, .. } = &mut binding {
                        *weights = weights
                            .iter()
                            .map(|(id, w)| (point_remap[id], w.clone()))
                            .collect();
                    }
                    bindings.push(Patch::SkinBinding(new, Some(binding)));
                }
            }
            copy.name
                .push_str(if linked_geometry { " linked" } else { " copy" });
            let mut patches = vec![Patch::Insert {
                parent,
                index: index + 1,
                node: Box::new(copy),
                geometries,
                assets: BTreeMap::new(),
            }];
            patches.extend(bindings);
            Patch::Batch(patches)
        }
        Edit::DeleteLayer { node } => {
            if doc.characters.rigs.values().any(|r| {
                r.root != node
                    && doc
                        .root
                        .find(node)
                        .is_some_and(|n| n.find(r.root).is_some())
            }) {
                return character_edit::create(doc, CharacterEdit::DeleteTree { node });
            }
            if let Some(r) = doc.characters.rigs.values().find(|r| r.root == node) {
                let rig = r.id;
                return character_edit::create(doc, CharacterEdit::Delete { rig });
            }
            if doc.characters.set(node).is_some() {
                return character_edit::create(doc, CharacterEdit::DeleteSet { set: node });
            }
            editable(doc, node)?;
            let target = doc.root.find(node).unwrap();
            let mut locked = false;
            target.visit(0, &mut |n, _| locked |= n.locked);
            ensure!(!locked, "The group contains locked layers");
            ensure!(node != doc.root.id, "The document root cannot be deleted");
            let outputs: Vec<_> = doc
                .motion
                .combinations
                .values()
                .filter(|c| {
                    target.find(c.output).is_none()
                        && c.sources.iter().any(|id| target.find(*id).is_some())
                })
                .map(|c| c.output)
                .collect();
            for output in &outputs {
                editable(doc, *output)?;
            }
            if outputs.is_empty() {
                Patch::Remove(node)
            } else {
                Patch::Batch(
                    outputs
                        .into_iter()
                        .map(Patch::Remove)
                        .chain(std::iter::once(Patch::Remove(node)))
                        .collect(),
                )
            }
        }
        Edit::ReparentLayer {
            node,
            parent,
            index,
        } => {
            editable(doc, node)?;
            editable(doc, parent)?;
            let target = doc.root.find(node).unwrap();
            ensure!(
                target.find(parent).is_none(),
                "A layer cannot be moved inside itself"
            );
            let (old_parent, _) = doc
                .parent_of(node)
                .context("The document root cannot be moved")?;
            doc.root.find(parent).unwrap().children()?;
            let transform = if old_parent == parent {
                target.transform
            } else {
                (doc.world_transform(parent)?.inverse() * doc.world_transform(node)?).as_coeffs()
            };
            Patch::Move {
                node,
                parent,
                index,
                transform,
            }
        }
        Edit::RenameProject(name) => Patch::ProjectName(name),
        Edit::SetPose(pose) => Patch::Pose(pose),
        Edit::SetRig(rig) => Patch::Rig(rig),
        Edit::SetKey { frame, pose } => Patch::Key(frame, pose),
        Edit::Batch(_) => unreachable!("Batches are prepared sequentially"),
    })
}

fn apply(doc: &mut Document, patch: &Patch) -> Result<Patch> {
    Ok(match patch {
        Patch::Characters(c) => {
            Patch::Characters(Box::new(std::mem::replace(&mut doc.characters, *c.clone())))
        }
        Patch::CharacterDocument(d) => {
            let mut value = *d.clone();
            value.ids.next = value.ids.next.max(doc.ids.next);
            let previous = std::mem::replace(doc, value);
            Patch::CharacterDocument(Box::new(previous))
        }
        Patch::Geometry(g) => {
            let old = doc
                .geometries
                .get_mut(&g.id)
                .context("Geometry no longer exists")?;
            if old == g.as_ref() {
                return Ok(Patch::None);
            }
            Patch::Geometry(Box::new(std::mem::replace(old, *g.clone())))
        }
        Patch::RasterTiles { node, tiles } => {
            let Content::Raster { surface } = &mut doc
                .root
                .find_mut(*node)
                .context("Raster layer missing")?
                .content
            else {
                bail!("Select a raster paint layer");
            };
            let mut inverse = BTreeMap::new();
            for (key, value) in tiles {
                let old = surface.tiles.get(key).cloned();
                if &old == value {
                    continue;
                }
                if let Some(tile) = value {
                    surface.tiles.insert(*key, tile.clone());
                } else {
                    surface.tiles.remove(key);
                }
                inverse.insert(*key, old);
            }
            if inverse.is_empty() {
                Patch::None
            } else {
                Patch::RasterTiles {
                    node: *node,
                    tiles: inverse,
                }
            }
        }
        Patch::ColorOutput(v) => {
            if doc.color_output == *v {
                return Ok(Patch::None);
            }
            Patch::ColorOutput(std::mem::replace(&mut doc.color_output, *v))
        }
        Patch::Tracking(value) => {
            if doc.tracking == **value {
                return Ok(Patch::None);
            }
            Patch::Tracking(Box::new(std::mem::replace(
                &mut doc.tracking,
                *value.clone(),
            )))
        }
        Patch::Scene(value) => {
            if doc.scene == **value {
                return Ok(Patch::None);
            }
            Patch::Scene(Box::new(std::mem::replace(&mut doc.scene, *value.clone())))
        }
        Patch::Motion(value) => {
            if doc.motion == **value {
                return Ok(Patch::None);
            }
            Patch::Motion(Box::new(std::mem::replace(&mut doc.motion, *value.clone())))
        }
        Patch::Bake(value) => {
            let old = motion_edit::BakeState::take(doc);
            doc.root = value.root.clone();
            doc.geometries = value.geometries.clone();
            doc.animation = value.animation.clone();
            doc.motion = value.motion.clone();
            Patch::Bake(Box::new(old))
        }
        Patch::Media(value) => {
            if doc.media == **value {
                return Ok(Patch::None);
            }
            Patch::Media(Box::new(std::mem::replace(&mut doc.media, *value.clone())))
        }
        Patch::Artwork(value) => {
            if doc.artwork == **value {
                return Ok(Patch::None);
            }
            Patch::Artwork(Box::new(std::mem::replace(
                &mut doc.artwork,
                *value.clone(),
            )))
        }
        Patch::Paints(id, fill_value, outline_value) => {
            let Content::Path { fill, outline, .. } =
                &mut doc.root.find_mut(*id).context("Shape is missing")?.content
            else {
                bail!("Select a vector shape");
            };
            if *fill == *fill_value && *outline == *outline_value {
                return Ok(Patch::None);
            }
            Patch::Paints(
                *id,
                std::mem::replace(fill, fill_value.clone()),
                std::mem::replace(outline, outline_value.clone()),
            )
        }
        Patch::Controls(value) => {
            if doc.controls == **value {
                return Ok(Patch::None);
            }
            let old = Patch::Controls(Box::new(std::mem::replace(
                &mut doc.controls,
                *value.clone(),
            )));
            let media = media_edit::prune(doc);
            if media == Patch::None {
                old
            } else {
                Patch::Batch(vec![old, media])
            }
        }
        Patch::PruneControls => {
            let tracking = tracking_edit::prune(doc);
            let scene = scene_edit::prune(doc);
            let motion = motion_edit::prune(doc);
            let controls = advanced_edit::prune(doc);
            let media = media_edit::prune(doc);
            let inverse: Vec<_> = [tracking, scene, motion, controls, media]
                .into_iter()
                .filter(|p| *p != Patch::None)
                .collect();
            if inverse.is_empty() {
                Patch::None
            } else {
                Patch::Batch(inverse)
            }
        }
        Patch::AnimationTrack(id, value) => {
            let previous = doc.animation.tracks.get(id).cloned();
            if previous == *value {
                return Ok(Patch::None);
            }
            if let Some(track) = value {
                doc.animation.tracks.insert(*id, track.clone());
            } else {
                doc.animation.tracks.remove(id);
            }
            Patch::AnimationTrack(*id, previous)
        }
        Patch::Shot(value) => {
            if doc.animation.shot == *value {
                return Ok(Patch::None);
            }
            Patch::Shot(std::mem::replace(&mut doc.animation.shot, value.clone()))
        }
        Patch::Bone(id, value) => {
            let old = doc.skeleton.bones.get(id).cloned();
            if old == *value {
                return Ok(Patch::None);
            }
            if let Some(bone) = value {
                doc.skeleton.bones.insert(*id, bone.clone());
            } else {
                doc.skeleton.bones.remove(id);
            }
            Patch::Bone(*id, old)
        }
        Patch::BonePose(value) => {
            if doc.skeleton.pose == *value {
                return Ok(Patch::None);
            }
            Patch::BonePose(std::mem::replace(&mut doc.skeleton.pose, value.clone()))
        }
        Patch::SkinBinding(id, value) => {
            let old = doc.skeleton.bindings.get(id).cloned();
            if old == *value {
                return Ok(Patch::None);
            }
            if let Some(binding) = value {
                doc.skeleton.bindings.insert(*id, binding.clone());
            } else {
                doc.skeleton.bindings.remove(id);
            }
            Patch::SkinBinding(*id, old)
        }
        Patch::Skeleton(value) => {
            if doc.skeleton == *value {
                return Ok(Patch::None);
            }
            Patch::Skeleton(std::mem::replace(&mut doc.skeleton, value.clone()))
        }
        Patch::BoneKey(frame, pose) => {
            let old = doc
                .skeleton
                .keys
                .iter()
                .find(|k| k.frame == *frame)
                .map(|k| k.pose.clone());
            if old == *pose {
                return Ok(Patch::None);
            }
            doc.skeleton.keys.retain(|k| k.frame != *frame);
            if let Some(pose) = pose {
                doc.skeleton.keys.push(BoneKey {
                    frame: *frame,
                    pose: pose.clone(),
                });
                doc.skeleton.keys.sort_by_key(|k| k.frame);
            }
            Patch::BoneKey(*frame, old)
        }
        Patch::None => Patch::None,
        Patch::Points {
            geometry,
            positions,
        } => {
            let target = doc
                .geometries
                .get_mut(geometry)
                .context("Geometry no longer exists")?;
            ensure!(
                positions
                    .iter()
                    .all(|(id, p)| target.points.contains_key(id)
                        && p.iter().all(|v| v.is_finite() && v.abs() <= 1e6)),
                "Invalid point edit"
            );
            let previous: Vec<_> = positions
                .iter()
                .map(|(id, _)| (*id, target.points[id].position))
                .collect();
            if *positions == previous {
                return Ok(Patch::None);
            }
            for (id, p) in positions {
                target.points.get_mut(id).unwrap().position = *p;
            }
            Patch::Points {
                geometry: *geometry,
                positions: previous,
            }
        }
        Patch::Name(id, value) => {
            let n = doc.root.find_mut(*id).context("Layer no longer exists")?;
            if n.name == *value {
                return Ok(Patch::None);
            }
            Patch::Name(*id, std::mem::replace(&mut n.name, value.clone()))
        }
        Patch::Visible(id, value) => {
            let n = doc.root.find_mut(*id).context("Layer no longer exists")?;
            if n.visible == *value {
                return Ok(Patch::None);
            }
            Patch::Visible(*id, std::mem::replace(&mut n.visible, *value))
        }
        Patch::Locked(id, value) => {
            let n = doc.root.find_mut(*id).context("Layer no longer exists")?;
            if n.locked == *value {
                return Ok(Patch::None);
            }
            Patch::Locked(*id, std::mem::replace(&mut n.locked, *value))
        }
        Patch::Transform(id, value) => {
            validate_matrix(*value)?;
            let n = doc.root.find_mut(*id).context("Layer no longer exists")?;
            if n.transform == *value {
                return Ok(Patch::None);
            }
            Patch::Transform(*id, std::mem::replace(&mut n.transform, *value))
        }
        Patch::Binding(id, value) => {
            let n = doc.root.find_mut(*id).context("Layer no longer exists")?;
            let Content::Path { bound, .. } = &mut n.content else {
                bail!("Only vector shapes can bind to this rig");
            };
            if *bound == *value {
                return Ok(Patch::None);
            }
            Patch::Binding(*id, std::mem::replace(bound, *value))
        }
        Patch::Insert {
            parent,
            index,
            node,
            geometries,
            assets,
        } => {
            let dest = doc
                .root
                .find(*parent)
                .context("Destination group no longer exists")?
                .children()?;
            ensure!(
                *index <= dest.len() && doc.root.find(node.id).is_none(),
                "Invalid insertion position or layer ID"
            );
            ensure!(
                geometries
                    .iter()
                    .all(|g| !doc.geometries.contains_key(&g.id))
                    && assets.keys().all(|id| !doc.assets.contains_key(id)),
                "Inserted resources collide with existing data"
            );
            for geometry in geometries {
                doc.geometries.insert(geometry.id, geometry.clone());
            }
            doc.assets.extend(assets.clone());
            doc.root
                .find_mut(*parent)
                .unwrap()
                .children_mut()?
                .insert(*index, *node.clone());
            if assets.is_empty() {
                Patch::Remove(node.id)
            } else {
                Patch::RemoveResources(node.id, assets.keys().cloned().collect())
            }
        }
        Patch::RemoveResources(id, extra) => {
            let mut inverse = apply(doc, &Patch::Remove(*id))?;
            let (_, mut used) = doc.root.references();
            used.extend(doc.tracking.asset_refs());
            let mut retired = BTreeMap::new();
            for h in extra.difference(&used) {
                if let Some(a) = doc.assets.remove(h) {
                    retired.insert(h.clone(), a);
                }
            }
            if let Patch::Batch(patches) = &mut inverse
                && let Some(Patch::Insert { assets, .. }) = patches.first_mut()
            {
                assets.extend(retired);
            }
            inverse
        }
        Patch::Remove(id) => {
            let (parent, index) = doc.parent_of(*id).context("Layer cannot be removed")?;
            let node = doc
                .root
                .find_mut(parent)
                .unwrap()
                .children_mut()?
                .remove(index);
            let mut removed_bindings = Vec::new();
            node.visit(0, &mut |n, _| {
                if let Some(binding) = doc.skeleton.bindings.remove(&n.id) {
                    removed_bindings.push(Patch::SkinBinding(n.id, Some(binding)));
                }
            });
            let mut nodes = std::collections::BTreeSet::new();
            node.visit(0, &mut |n, _| {
                nodes.insert(n.id);
            });
            let tracks: Vec<_> = doc
                .animation
                .tracks
                .values()
                .filter(|t| t.target.node().is_some_and(|id| nodes.contains(&id)))
                .map(|t| t.id)
                .collect();
            for id in tracks {
                removed_bindings.push(Patch::AnimationTrack(id, doc.animation.tracks.remove(&id)));
            }
            let (node_geometry, mut node_assets) = node.references();
            node_assets.extend(doc.tracking.asset_refs());
            let tracking_inverse = tracking_edit::prune(doc);
            if tracking_inverse != Patch::None {
                removed_bindings.push(tracking_inverse);
            }
            let (used_geometry, mut used_assets) = doc.root.references();
            used_assets.extend(doc.tracking.asset_refs());
            let geometries = node_geometry
                .difference(&used_geometry)
                .filter_map(|id| doc.geometries.remove(id))
                .collect();
            let assets = node_assets
                .difference(&used_assets)
                .filter_map(|id| doc.assets.remove(id).map(|asset| (id.clone(), asset)))
                .collect();
            let old_art = doc.artwork.clone();
            doc.artwork.prune(&doc.root);
            if old_art != doc.artwork {
                removed_bindings.push(Patch::Artwork(Box::new(old_art)));
            }
            let scene_inverse = scene_edit::prune(doc);
            if scene_inverse != Patch::None {
                removed_bindings.push(scene_inverse);
            }
            let motion_inverse = motion_edit::prune(doc);
            if motion_inverse != Patch::None {
                removed_bindings.push(motion_inverse);
            }
            let advanced_inverse = advanced_edit::prune(doc);
            let media_inverse = media_edit::prune(doc);
            if media_inverse != Patch::None {
                removed_bindings.push(media_inverse);
            }
            let mut patches = vec![Patch::Insert {
                parent,
                index,
                node: Box::new(node),
                geometries,
                assets,
            }];
            patches.extend(removed_bindings);
            if advanced_inverse != Patch::None {
                patches.push(advanced_inverse);
            }
            Patch::Batch(patches)
        }
        Patch::Move {
            node,
            parent,
            index,
            transform,
        } => {
            let (old_parent, old_index) = doc.parent_of(*node).context("Layer cannot be moved")?;
            ensure!(
                doc.root.find(*node).unwrap().find(*parent).is_none(),
                "A layer cannot be moved inside itself"
            );
            let length = doc
                .root
                .find(*parent)
                .context("Destination group no longer exists")?
                .children()?
                .len()
                - usize::from(old_parent == *parent);
            ensure!(*index <= length, "Invalid destination position");
            validate_matrix(*transform)?;
            let mut moving = doc
                .root
                .find_mut(old_parent)
                .unwrap()
                .children_mut()?
                .remove(old_index);
            let previous = moving.transform;
            moving.transform = *transform;
            doc.root
                .find_mut(*parent)
                .unwrap()
                .children_mut()?
                .insert(*index, moving);
            Patch::Move {
                node: *node,
                parent: old_parent,
                index: old_index,
                transform: previous,
            }
        }
        Patch::ProjectName(value) => {
            if doc.name == *value {
                return Ok(Patch::None);
            }
            Patch::ProjectName(std::mem::replace(&mut doc.name, value.clone()))
        }
        Patch::Fill(id, value) => {
            let node = doc.root.find_mut(*id).context("Layer no longer exists")?;
            let Content::Path { fill, .. } = &mut node.content else {
                bail!("Only vector shapes have a fill");
            };
            if *fill == *value {
                return Ok(Patch::None);
            }
            Patch::Fill(*id, std::mem::replace(fill, value.clone()))
        }
        Patch::Opacity(id, value) => {
            let node = doc.root.find_mut(*id).context("Layer no longer exists")?;
            let Content::Group { opacity, .. } = &mut node.content else {
                bail!("Select a group to change its compositing opacity");
            };
            if *opacity == *value {
                return Ok(Patch::None);
            }
            Patch::Opacity(*id, std::mem::replace(opacity, *value))
        }
        Patch::Dimensions(width, height) => {
            if doc.width == *width && doc.height == *height {
                return Ok(Patch::None);
            }
            let old = (doc.width, doc.height);
            doc.width = *width;
            doc.height = *height;
            Patch::Dimensions(old.0, old.1)
        }
        Patch::Pose(value) => {
            if doc.pose == *value {
                return Ok(Patch::None);
            }
            Patch::Pose(std::mem::replace(&mut doc.pose, *value))
        }
        Patch::Rig(value) => {
            if doc.rig == *value {
                return Ok(Patch::None);
            }
            Patch::Rig(std::mem::replace(&mut doc.rig, value.clone()))
        }
        Patch::Key(frame, pose) => {
            let previous = doc.keys.iter().find(|k| k.frame == *frame).map(|k| k.pose);
            if previous == *pose {
                return Ok(Patch::None);
            }
            doc.keys.retain(|k| k.frame != *frame);
            if let Some(pose) = pose {
                doc.keys.push(Key {
                    frame: *frame,
                    pose: *pose,
                });
                doc.keys.sort_by_key(|k| k.frame);
            }
            Patch::Key(*frame, previous)
        }
        Patch::Batch(patches) => {
            let mut inverses = Vec::new();
            for patch in patches {
                match apply(doc, patch) {
                    Ok(inverse) => inverses.push(inverse),
                    Err(error) => {
                        for inverse in inverses.iter().rev() {
                            apply(doc, inverse).context("Batch rollback failed")?;
                        }
                        return Err(error);
                    }
                }
            }
            inverses.reverse();
            Patch::Batch(inverses)
        }
    })
}

fn run(doc: &mut Document, edit: Edit) -> Result<(Patch, Patch)> {
    if let Edit::Batch(edits) = edit {
        let (mut forward, mut inverse) = (Vec::new(), Vec::new());
        for edit in edits {
            match run(doc, edit) {
                Ok((f, i)) => {
                    if i != Patch::None {
                        forward.push(f);
                        inverse.push(i);
                    }
                }
                Err(error) => {
                    for i in inverse.iter().rev() {
                        apply(doc, i).context("Command rollback failed")?;
                    }
                    return Err(error);
                }
            }
        }
        if forward.is_empty() {
            return Ok((Patch::None, Patch::None));
        }
        inverse.reverse();
        return Ok((Patch::Batch(forward), Patch::Batch(inverse)));
    }
    let forward = prepare(doc, edit)?;
    let inverse = apply(doc, &forward)?;
    Ok((forward, inverse))
}

fn same_target(a: &Patch, b: &Patch) -> bool {
    match (a, b) {
        (
            Patch::Points {
                geometry: a,
                positions: ap,
            },
            Patch::Points {
                geometry: b,
                positions: bp,
            },
        ) => a == b && ap.iter().map(|p| p.0).eq(bp.iter().map(|p| p.0)),
        (Patch::Name(a, _), Patch::Name(b, _))
        | (Patch::Visible(a, _), Patch::Visible(b, _))
        | (Patch::Locked(a, _), Patch::Locked(b, _))
        | (Patch::Transform(a, _), Patch::Transform(b, _))
        | (Patch::Binding(a, _), Patch::Binding(b, _))
        | (Patch::Fill(a, _), Patch::Fill(b, _))
        | (Patch::Opacity(a, _), Patch::Opacity(b, _)) => a == b,
        (Patch::Key(a, _), Patch::Key(b, _)) | (Patch::BoneKey(a, _), Patch::BoneKey(b, _)) => {
            a == b
        }
        (Patch::Bone(a, _), Patch::Bone(b, _))
        | (Patch::SkinBinding(a, _), Patch::SkinBinding(b, _)) => a == b,
        (Patch::Controls(_), Patch::Controls(_))
        | (Patch::Artwork(_), Patch::Artwork(_))
        | (Patch::Media(_), Patch::Media(_))
        | (Patch::Tracking(_), Patch::Tracking(_))
        | (Patch::Scene(_), Patch::Scene(_))
        | (Patch::ColorOutput(_), Patch::ColorOutput(_))
        | (Patch::Motion(_), Patch::Motion(_)) => true,
        (Patch::Paints(a, ..), Patch::Paints(b, ..)) => a == b,
        (Patch::BonePose(_), Patch::BonePose(_)) | (Patch::Shot(_), Patch::Shot(_)) => true,
        (Patch::AnimationTrack(a, _), Patch::AnimationTrack(b, _)) => a == b,
        (Patch::ProjectName(_), Patch::ProjectName(_))
        | (Patch::Pose(_), Patch::Pose(_))
        | (Patch::Rig(_), Patch::Rig(_))
        | (Patch::Dimensions(..), Patch::Dimensions(..)) => true,
        (Patch::Batch(a), Patch::Batch(b)) => {
            a.len() == b.len() && a.iter().zip(b).all(|(a, b)| same_target(a, b))
        }
        _ => false,
    }
}

#[derive(Clone)]
struct Entry {
    label: String,
    forward: Patch,
    inverse: Patch,
    before: u64,
    after: u64,
}
struct Transaction {
    label: String,
    forward: Vec<Patch>,
    inverse: Vec<Patch>,
    before: u64,
}
pub struct History {
    past: Vec<Entry>,
    future: Vec<Entry>,
    active: Option<Transaction>,
    state: u64,
    saved: Option<u64>,
    counter: u64,
    revision: u64,
}
impl Default for History {
    fn default() -> Self {
        Self {
            past: Vec::new(),
            future: Vec::new(),
            active: None,
            state: 0,
            saved: Some(0),
            counter: 0,
            revision: 0,
        }
    }
}
impl History {
    pub fn unsaved() -> Self {
        Self {
            saved: None,
            ..Self::default()
        }
    }
    pub fn is_dirty(&self) -> bool {
        self.saved != Some(self.state)
    }
    pub fn revision(&self) -> u64 {
        self.revision
    }
    pub fn in_transaction(&self) -> bool {
        self.active.is_some()
    }
    pub fn transaction_label(&self) -> Option<&str> {
        self.active
            .as_ref()
            .map(|transaction| transaction.label.as_str())
    }
    pub fn undo_label(&self) -> Option<&str> {
        self.past.last().map(|e| e.label.as_str())
    }
    pub fn redo_label(&self) -> Option<&str> {
        self.future.last().map(|e| e.label.as_str())
    }
    pub fn undo_len(&self) -> usize {
        self.past.len()
    }
    pub fn mark_saved(&mut self) {
        self.saved = Some(self.state);
    }
    pub fn begin(&mut self, label: &str) -> Result<()> {
        ensure!(self.active.is_none(), "Finish the current edit first");
        self.active = Some(Transaction {
            label: label.into(),
            forward: Vec::new(),
            inverse: Vec::new(),
            before: self.state,
        });
        Ok(())
    }
    pub fn execute(&mut self, doc: &mut Document, label: &str, edit: Edit) -> Result<bool> {
        let sample = match &edit {
            Edit::SetAnimationKey {
                target:
                    Channel::CameraDistance
                    | Channel::LayerDepth(_)
                    | Channel::MeshVertex { .. }
                    | Channel::PinPosition(_)
                    | Channel::BoneAngle(_)
                    | Channel::CurverPoint { .. }
                    | Channel::QuadCorner { .. },
                frame,
                ..
            } => Some(*frame),
            _ => None,
        };
        let (forward, inverse) = run(doc, edit)?;
        if inverse == Patch::None {
            return Ok(false);
        }
        if let Err(error) = doc.validate_structure().and_then(|_| {
            if let Some(frame) = sample {
                doc.evaluate_frame(FrameTime::frame(frame))?;
            }
            Ok(())
        }) {
            apply(doc, &inverse).context("Invalid edit rollback failed")?;
            return Err(error);
        }
        self.counter += 1;
        let before = self.state;
        self.state = self.counter;
        self.revision += 1;
        if let Some(active) = &mut self.active {
            if active
                .forward
                .last()
                .is_some_and(|last| same_target(last, &forward))
            {
                *active.forward.last_mut().unwrap() = forward;
                if active.forward.last() == active.inverse.last() {
                    active.forward.pop();
                    active.inverse.pop();
                }
            } else {
                active.forward.push(forward);
                active.inverse.push(inverse);
            }
            if active.forward.is_empty() {
                self.state = active.before;
            }
        } else {
            self.past.push(Entry {
                label: label.into(),
                forward,
                inverse,
                before,
                after: self.state,
            });
            self.future.clear();
            self.trim();
        }
        Ok(true)
    }
    pub fn commit(&mut self) {
        if let Some(mut active) = self.active.take()
            && !active.forward.is_empty()
        {
            active.inverse.reverse();
            self.past.push(Entry {
                label: active.label,
                forward: Patch::Batch(active.forward),
                inverse: Patch::Batch(active.inverse),
                before: active.before,
                after: self.state,
            });
            self.future.clear();
            self.trim();
        }
    }
    pub fn cancel(&mut self, doc: &mut Document) -> Result<()> {
        if let Some(active) = self.active.take() {
            for inverse in active.inverse.iter().rev() {
                apply(doc, inverse)?;
            }
            self.state = active.before;
            self.revision += 1;
            doc.validate_structure()?;
        }
        Ok(())
    }
    pub fn undo(&mut self, doc: &mut Document) -> Result<bool> {
        self.commit();
        let Some(entry) = self.past.last() else {
            return Ok(false);
        };
        apply(doc, &entry.inverse)?;
        doc.validate_structure()?;
        let entry = self.past.pop().unwrap();
        self.state = entry.before;
        self.future.push(entry);
        self.revision += 1;
        Ok(true)
    }
    pub fn redo(&mut self, doc: &mut Document) -> Result<bool> {
        self.commit();
        let Some(entry) = self.future.last() else {
            return Ok(false);
        };
        apply(doc, &entry.forward)?;
        doc.validate_structure()?;
        let entry = self.future.pop().unwrap();
        self.state = entry.after;
        self.past.push(entry);
        self.revision += 1;
        Ok(true)
    }
    fn trim(&mut self) {
        if self.past.len() > 128 {
            self.past.remove(0);
        }
        self.trim_raster(128 * 1024 * 1024);
    }
    fn trim_raster(&mut self, limit: usize) {
        fn node_bytes(node: &Node) -> usize {
            let mut n = 0;
            node.visit(0, &mut |node, _| {
                if let Content::Raster { surface } = &node.content {
                    n += surface.tiles.len() * RASTER_TILE_BYTES;
                }
            });
            n
        }
        fn bytes(patch: &Patch) -> usize {
            match patch {
                Patch::RasterTiles { tiles, .. } => tiles.values().flatten().map(|t| t.len()).sum(),
                Patch::Insert { node, .. } => node_bytes(node),
                Patch::Bake(state) => node_bytes(&state.root),
                Patch::CharacterDocument(d) => {
                    node_bytes(&d.root)
                        + d.assets.values().map(|a| a.bytes.len()).sum::<usize>()
                        + d.media
                            .audio
                            .values()
                            .chain(d.media.originals.values())
                            .map(|a| a.bytes.len())
                            .sum::<usize>()
                        + d.geometries
                            .values()
                            .map(|g| {
                                g.points.len() * 64
                                    + g.contours
                                        .iter()
                                        .map(|c| c.segments.len() * 48)
                                        .sum::<usize>()
                            })
                            .sum::<usize>()
                        + d.animation
                            .tracks
                            .values()
                            .map(|t| t.keys.len() * 96)
                            .sum::<usize>()
                        + d.controls
                            .actions
                            .values()
                            .map(|a| a.tracks.values().map(|t| t.keys.len() * 96).sum::<usize>())
                            .sum::<usize>()
                }
                Patch::Scene(scene) => scene
                    .spatial
                    .iter()
                    .map(|s| {
                        s.poses.len() * 96
                            + s.meshes
                                .values()
                                .map(|m| m.vertices.len() * 24 + m.triangles.len() * 12)
                                .sum::<usize>()
                    })
                    .sum(),
                Patch::Media(m) => {
                    m.audio
                        .values()
                        .chain(m.originals.values())
                        .map(|a| a.bytes.len())
                        .sum::<usize>()
                        + m.cues.len() * 96
                }
                Patch::Batch(patches) => patches.iter().map(bytes).sum(),
                _ => 0,
            }
        }
        let mut total = self
            .past
            .iter()
            .map(|entry| bytes(&entry.forward) + bytes(&entry.inverse))
            .sum::<usize>();
        while total > limit && self.past.len() > 1 {
            let entry = self.past.remove(0);
            total -= bytes(&entry.forward) + bytes(&entry.inverse);
        }
    }
}

#[cfg(test)]
mod raster_history_tests {
    use super::*;
    #[test]
    fn raster_history_budget_discards_old_entries_but_keeps_latest_undo_redo() {
        let mut d = Document::new("Undo budget", 64, 64).unwrap();
        let mut h = History::default();
        let parent = d.root.id;
        h.execute(
            &mut d,
            "New",
            RasterEdit::New {
                parent,
                name: "Paint".into(),
                width: 64,
                height: 64,
            }
            .into(),
        )
        .unwrap();
        let node = d.root.children().unwrap()[0].id;
        for color in [[1., 0., 0., 1.], [0., 1., 0., 1.], [0., 0., 1., 1.]] {
            let Content::Raster { surface } = &d.root.find(node).unwrap().content else {
                panic!()
            };
            let s = RasterStroke::begin(
                surface,
                RasterBrush {
                    color,
                    ..Default::default()
                },
                InkSample {
                    position: [30., 30.],
                    pressure: 1.,
                },
            )
            .unwrap();
            h.execute(
                &mut d,
                "Paint",
                RasterEdit::Paint {
                    node,
                    change: s.change(),
                }
                .into(),
            )
            .unwrap();
        }
        h.trim_raster(RASTER_TILE_BYTES * 2);
        assert_eq!(h.undo_len(), 1);
        let after = d.clone();
        h.undo(&mut d).unwrap();
        assert_ne!(d, after);
        h.redo(&mut d).unwrap();
        assert_eq!(d, after);
    }
}
