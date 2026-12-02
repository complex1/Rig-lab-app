//! Timeline presentation and edit plans; no UI state is stored in animation documents.
use anyhow::{Context, Result, ensure};
use scene_core::*;
use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum GroupKey {
    Layer(Id),
    Bone(Id),
    Camera,
    Control(u8, Id),
}
#[derive(Clone, Debug)]
pub struct Group {
    pub key: GroupKey,
    pub name: String,
    pub kind: &'static str,
    pub path: String,
    pub tracks: Vec<Id>,
}

pub fn owner(doc: &Document, channel: &Channel) -> Option<Id> {
    channel.node().or_else(|| match channel {
        Channel::Effect { effect, .. } => doc.layer_effect(*effect).map(|(n, _)| n),
        Channel::MeshVertex { mesh, .. } => doc.controls.meshes.get(mesh).map(|v| v.node),
        Channel::CurverPoint { id, .. } => doc.motion.curvers.get(id).map(|v| v.node),
        Channel::QuadCorner { id, .. } => doc.motion.quads.get(id).map(|v| v.node),
        Channel::PathProgress(id) => doc.motion.followers.get(id).map(|v| v.node),
        Channel::RigVariant(id) => doc.motion.rigs.get(id).map(|v| v.group),
        Channel::BoilAmount(id) => doc.motion.boils.get(id).map(|v| v.node),
        _ => None,
    })
}
pub fn group_key(channel: &Channel) -> GroupKey {
    if let Some(id) = channel.node() {
        return GroupKey::Layer(id);
    }
    match *channel {
        Channel::Effect { effect, .. } => GroupKey::Control(9, effect),
        Channel::BoneAngle(id) => GroupKey::Bone(id),
        Channel::CameraPosition
        | Channel::CameraZoom
        | Channel::CameraRoll
        | Channel::CameraDistance
        | Channel::CameraFocus
        | Channel::CameraAperture => GroupKey::Camera,
        Channel::ActionWeight(id) => GroupKey::Control(0, id),
        Channel::PinPosition(id) => GroupKey::Control(1, id),
        Channel::MeshVertex { mesh, .. } => GroupKey::Control(2, mesh),
        Channel::IkPosition(id) => GroupKey::Control(3, id),
        Channel::CurverPoint { id, .. } => GroupKey::Control(4, id),
        Channel::QuadCorner { id, .. } => GroupKey::Control(5, id),
        Channel::PathProgress(id) => GroupKey::Control(6, id),
        Channel::RigVariant(id) => GroupKey::Control(7, id),
        Channel::BoilAmount(id) => GroupKey::Control(8, id),
        _ => unreachable!(),
    }
}
pub fn short_label(channel: &Channel) -> String {
    match channel {
        Channel::Effect { param, .. } => param.label().into(),
        Channel::LayerPosition(_) | Channel::CameraPosition => "Position".into(),
        Channel::LayerRotation(_) | Channel::CameraRoll => "Rotation".into(),
        Channel::LayerScale(_) => "Scale".into(),
        Channel::BoneAngle(_) => "Angle".into(),
        Channel::GroupOpacity(_) => "Opacity".into(),
        Channel::LayerVisible(_) => "Visibility · Step".into(),
        Channel::FillColor(_) => "Fill color".into(),
        Channel::PointOffset { point, .. } => format!("Point {point} offset"),
        Channel::SwitchChild(_) => "Switch · Step".into(),
        Channel::CameraZoom => "Zoom".into(),
        Channel::CameraFocus => "Focus distance".into(),
        Channel::CameraAperture => "Aperture".into(),
        Channel::LayerPitch(_) => "Rotation X".into(),
        Channel::LayerYaw(_) => "Rotation Y".into(),
        Channel::LayerScaleZ(_) => "Scale Z".into(),
        Channel::CameraDistance => "Distance".into(),
        Channel::LayerDepth(_) => "Depth".into(),
        Channel::CurverPoint { index, .. } => format!("Point {index}"),
        Channel::QuadCorner { index, .. } => format!("Corner {index}"),
        Channel::MeshVertex { vertex, .. } => format!("Vertex {vertex}"),
        Channel::ActionWeight(_) => "Weight".into(),
        Channel::PathProgress(_) => "Progress".into(),
        Channel::RigVariant(_) => "Variant · Step".into(),
        Channel::BoilAmount(_) => "Amount".into(),
        Channel::PinPosition(_) | Channel::IkPosition(_) => "Position".into(),
    }
}
fn channel_order(channel: &Channel) -> u8 {
    match channel {
        Channel::LayerPosition(_) | Channel::CameraPosition => 0,
        Channel::LayerRotation(_) | Channel::CameraRoll => 1,
        Channel::LayerScale(_) | Channel::CameraZoom => 2,
        Channel::GroupOpacity(_) | Channel::CameraDistance => 3,
        Channel::LayerVisible(_) => 4,
        Channel::FillColor(_) => 5,
        Channel::SwitchChild(_) => 6,
        _ => 7,
    }
}
pub fn groups(
    doc: &Document,
    search: &str,
    selected_only: bool,
    selected: Option<Id>,
    bone: Option<Id>,
    bone_context: bool,
) -> Vec<Group> {
    let mut order = BTreeMap::new();
    let mut paths = BTreeMap::new();
    let mut stack: Vec<String> = Vec::new();
    doc.root.visit(0, &mut |node, depth| {
        order.insert(GroupKey::Layer(node.id), order.len());
        stack.truncate(depth);
        stack.push(node.name.clone());
        paths.insert(GroupKey::Layer(node.id), stack.join(" / "));
    });
    fn bones(
        doc: &Document,
        parent: Option<Id>,
        path: &str,
        order: &mut BTreeMap<GroupKey, usize>,
        paths: &mut BTreeMap<GroupKey, String>,
    ) {
        for bone in doc.skeleton.bones.values().filter(|b| b.parent == parent) {
            let key = GroupKey::Bone(bone.id);
            order.insert(key, order.len());
            let path = if path.is_empty() {
                bone.name.clone()
            } else {
                format!("{path} / {}", bone.name)
            };
            paths.insert(key, path.clone());
            bones(doc, Some(bone.id), &path, order, paths);
        }
    }
    bones(doc, None, "", &mut order, &mut paths);
    let search = search.trim().to_lowercase();
    let mut map: BTreeMap<GroupKey, Group> = BTreeMap::new();
    for track in doc.animation.tracks.values() {
        if selected_only {
            let visible = if bone_context || selected.is_none() {
                matches!(track.target,Channel::BoneAngle(id) if Some(id)==bone)
                    || matches!(track.target,Channel::IkPosition(id) if doc.controls.ik.get(&id).is_some_and(|t|Some(t.tip)==bone||Some(t.root)==bone))
            } else {
                owner(doc, &track.target).is_some_and(|id| {
                    selected
                        .and_then(|s| doc.root.find(s))
                        .is_some_and(|n| n.find(id).is_some())
                }) || matches!(track.target,Channel::PinPosition(id) if doc.controls.pins.get(&id).is_some_and(|p|p.nodes.iter().any(|id|selected.and_then(|s|doc.root.find(s)).is_some_and(|n|n.find(*id).is_some()))))
            };
            if !visible {
                continue;
            }
        }
        let key = group_key(&track.target);
        let (name, kind) = match key {
            GroupKey::Layer(id) => (
                doc.root
                    .find(id)
                    .map_or("Missing layer", |n| &n.name)
                    .to_owned(),
                "Layer",
            ),
            GroupKey::Bone(id) => (
                doc.skeleton
                    .bones
                    .get(&id)
                    .map_or("Missing bone", |b| &b.name)
                    .to_owned(),
                "Bone",
            ),
            GroupKey::Camera => ("Camera".into(), "Scene"),
            GroupKey::Control(kind, id) => {
                let name = match kind {
                    0 => doc
                        .controls
                        .clips
                        .get(&id)
                        .and_then(|c| doc.controls.actions.get(&c.action))
                        .map(|a| format!("{} · clip {id}", a.name)),
                    1 => doc.controls.pins.get(&id).map(|v| v.name.clone()),
                    2 => doc.controls.meshes.get(&id).map(|v| v.name.clone()),
                    9 => doc.layer_effect(id).map(|(_, e)| e.name.clone()),
                    3 => doc.controls.ik.get(&id).map(|v| v.name.clone()),
                    _ => owner(doc, &track.target)
                        .and_then(|n| doc.root.find(n))
                        .map(|n| n.name.clone()),
                }
                .unwrap_or_else(|| format!("Control {id}"));
                (
                    name,
                    [
                        "Action",
                        "Pin",
                        "Mesh",
                        "IK",
                        "Curver",
                        "Perspective",
                        "Path",
                        "Alternate rig",
                        "Line boil",
                        "Effect",
                    ][kind as usize],
                )
            }
        };
        if !search.is_empty()
            && !format!("{name} {kind} {}", track.target.label(doc))
                .to_lowercase()
                .contains(&search)
        {
            continue;
        }
        let group = map.entry(key).or_insert_with(|| Group {
            key,
            name,
            kind,
            path: paths.get(&key).cloned().unwrap_or_default(),
            tracks: Vec::new(),
        });
        group.tracks.push(track.id);
    }
    let mut groups: Vec<_> = map.into_values().collect();
    groups.sort_by_key(|g| {
        (
            match g.key {
                GroupKey::Layer(_) => 0,
                GroupKey::Bone(_) => 1,
                GroupKey::Camera => 2,
                GroupKey::Control(..) => 3,
            },
            order.get(&g.key).copied().unwrap_or(usize::MAX),
            g.key,
        )
    });
    for g in &mut groups {
        g.tracks.sort_by_key(|id| {
            (
                channel_order(&doc.animation.tracks[id].target),
                short_label(&doc.animation.tracks[id].target),
                *id,
            )
        });
    }
    groups
}

pub fn track_problem(doc: &Document, track: &Track) -> Option<String> {
    let locked = owner(doc, &track.target).is_some_and(|id| doc.effective_locked(id))
        || matches!(track.target,Channel::PinPosition(id) if doc.controls.pins.get(&id).is_some_and(|p|p.nodes.iter().any(|id|doc.effective_locked(*id))));
    locked.then(|| {
        format!(
            "{} is locked. Unlock its artwork or parent group before editing keys.",
            track.target.label(doc)
        )
    })
}

pub fn retime_problem(
    doc: &Document,
    ids: &BTreeSet<Id>,
    delta: i64,
    duplicate: bool,
) -> Option<String> {
    for track in doc
        .animation
        .tracks
        .values()
        .filter(|t| t.keys.iter().any(|k| ids.contains(&k.id)))
    {
        if let Some(problem) = track_problem(doc, track) {
            return Some(problem);
        }
        let occupied: BTreeSet<_> = track
            .keys
            .iter()
            .filter(|k| duplicate || !ids.contains(&k.id))
            .map(|k| k.frame)
            .collect();
        for key in track.keys.iter().filter(|k| ids.contains(&k.id)) {
            let frame = key.frame as i128 + delta as i128;
            if !(0..MAX_FRAME as i128).contains(&frame) {
                return Some("The destination is outside the supported frame range.".into());
            }
            if occupied.contains(&(frame as u32)) {
                return Some(format!(
                    "{} already has a key at frame {frame}. Choose a different offset.",
                    track.target.label(doc)
                ));
            }
        }
    }
    None
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct View {
    pub start: f64,
    pub end: f64,
}
impl View {
    pub fn shot(shot: &Shot) -> Self {
        Self {
            start: shot.start as f64,
            end: (shot.end - 1).max(shot.start + 1) as f64,
        }
    }
    pub fn span(self) -> f64 {
        (self.end - self.start).max(1.)
    }
    pub fn fit(values: impl Iterator<Item = f64>, fallback: Self) -> Self {
        let mut min = f64::INFINITY;
        let mut max = f64::NEG_INFINITY;
        for value in values.filter(|v| v.is_finite()) {
            min = min.min(value);
            max = max.max(value);
        }
        if !min.is_finite() {
            return fallback;
        }
        let pad = ((max - min) * 0.08).max(3.);
        Self {
            start: min - pad,
            end: max + pad,
        }
        .bounded()
    }
    pub fn bounded(self) -> Self {
        let span = self.span().clamp(1., (MAX_FRAME - 1) as f64);
        let start = self.start.clamp(0., (MAX_FRAME - 1) as f64 - span);
        Self {
            start,
            end: start + span,
        }
    }
    pub fn zoom(self, factor: f64, anchor: f64) -> Self {
        let ratio = ((anchor - self.start) / self.span()).clamp(0., 1.);
        let span = (self.span() * factor).clamp(1., (MAX_FRAME - 1) as f64);
        Self {
            start: anchor - span * ratio,
            end: anchor + span * (1. - ratio),
        }
        .bounded()
    }
    pub fn pan(self, frames: f64) -> Self {
        Self {
            start: self.start + frames,
            end: self.end + frames,
        }
        .bounded()
    }
    pub fn tick_step(self, width: f32) -> u32 {
        let raw = (self.span() / (width as f64 / 85.).max(1.)).max(1.);
        let power = 10_f64.powf(raw.log10().floor());
        ([1., 2., 5., 10.]
            .into_iter()
            .find(|v| *v * power >= raw)
            .unwrap()
            * power) as u32
    }
}

pub fn snapped_delta(pixels: f32, width: f32, view: View, step: u32) -> i64 {
    let frames = pixels as f64 / width.max(1.) as f64 * view.span();
    (frames / step.max(1) as f64).round() as i64 * step.max(1) as i64
}

pub fn component(value: &AnimValue, index: usize) -> f64 {
    match value {
        AnimValue::Angle(v) => v.to_degrees(),
        AnimValue::Vector(v) => v[index.min(1)],
        AnimValue::Scalar(v) => *v,
        AnimValue::Color(v) => v[index.min(3)] as f64,
        AnimValue::Bool(v) => f64::from(*v),
        AnimValue::Choice(_) => 0.,
    }
}
pub fn with_component(
    channel: &Channel,
    value: &AnimValue,
    index: usize,
    display: f64,
) -> Result<AnimValue> {
    ensure!(display.is_finite(), "Key value must be finite");
    let mut result = value.clone();
    match &mut result {
        AnimValue::Angle(v) => *v = display.to_radians(),
        AnimValue::Vector(v) => {
            v[index.min(1)] = if matches!(
                channel,
                Channel::Effect {
                    param: EffectParam::Offset,
                    ..
                }
            ) {
                display.clamp(-1024., 1024.)
            } else if matches!(channel, Channel::LayerScale(_)) {
                display.clamp(0.001, 1000.)
            } else {
                display.clamp(-1e6, 1e6)
            }
        }
        AnimValue::Scalar(v) => {
            let (lo, hi) = channel.scalar_limits().unwrap_or((-1e6, 1e6));
            *v = display.clamp(lo, hi);
        }
        AnimValue::Color(v) => v[index.min(3)] = display.clamp(0., 1.) as f32,
        _ => anyhow::bail!("Discrete keys use Step; edit their value in the channel inspector"),
    }
    Ok(result)
}
pub fn key_edit(
    doc: &Document,
    track_id: Id,
    key_id: Id,
    frame: u32,
    value: AnimValue,
) -> Result<Edit> {
    let track = doc
        .animation
        .tracks
        .get(&track_id)
        .context("Channel no longer exists")?;
    if let Some(problem) = track_problem(doc, track) {
        anyhow::bail!(problem);
    }
    let key = track
        .keys
        .iter()
        .find(|k| k.id == key_id)
        .context("Key no longer exists")?;
    ensure!(
        frame < MAX_FRAME,
        "Key frame is outside the supported range"
    );
    doc.validate_animation_value(&track.target, &value)?;
    let edit = Edit::Batch(vec![
        Edit::EditAnimationKeys {
            ids: BTreeSet::from([key_id]),
            operation: KeyOperation::Move(frame as i64 - key.frame as i64),
        },
        Edit::SetAnimationKey {
            target: track.target.clone(),
            frame,
            value,
            interpolation: key.interpolation,
        },
    ]);
    // Cross-channel constraints (for example camera/depth near limits) need evaluation as well.
    let mut check = doc.clone();
    History::default().execute(&mut check, "Check key edit", edit.clone())?;
    check.evaluate_frame(FrameTime::frame(frame))?;
    Ok(edit)
}

pub fn learning_document() -> Result<Document> {
    let mut doc = crate::import::parse(crate::import::DEMO, "Timeline Studio")?;
    doc.animation = Animation::default();
    doc.animation.shot.end = 72;
    doc.skeleton.keys.clear();
    doc.skeleton.pose = crate::rigging::zero_pose(&doc);
    let mut history = History::default();
    let root = doc.root.id;
    history.execute(
        &mut doc,
        "Parcel",
        Edit::Art(Box::new(ArtEdit::Draw {
            parent: root,
            name: "Parcel".into(),
            shape: DrawingShape::Rectangle {
                from: [0., 0.],
                to: [110., 80.],
            },
            fill: Some(Paint::Solid([0.92, 0.64, 0.34, 1.])),
            outline: None,
            style: None,
        })),
    )?;
    let node = doc
        .root
        .children()?
        .last()
        .context("Practice artwork missing")?
        .id;
    doc.root.find_mut(node).unwrap().source_id = "timeline-parcel".into();
    history.execute(
        &mut doc,
        "Place parcel",
        Edit::SetTransform {
            node,
            transform: [1., 0., 0., 1., 620., 360.],
        },
    )?;
    for (i, frame) in [0, 12, 24, 48].into_iter().enumerate() {
        for (target, value) in [
            (
                Channel::LayerPosition(node),
                AnimValue::Vector([[620., 360.], [660., 320.], [710., 350.], [620., 360.]][i]),
            ),
            (
                Channel::LayerRotation(node),
                AnimValue::Angle([0., -0.15, 0.2, 0.][i]),
            ),
            (
                Channel::LayerScale(node),
                AnimValue::Vector([[1., 1.], [1.08, 1.08], [0.95, 0.95], [1., 1.]][i]),
            ),
            (
                Channel::FillColor(node),
                AnimValue::Color(
                    [
                        [0.92, 0.64, 0.34, 1.],
                        [0.96, 0.72, 0.42, 1.],
                        [0.92, 0.64, 0.34, 1.],
                        [0.92, 0.64, 0.34, 1.],
                    ][i],
                ),
            ),
            (Channel::LayerVisible(node), AnimValue::Bool(true)),
        ] {
            history.execute(
                &mut doc,
                "Practice key",
                Edit::SetAnimationKey {
                    target,
                    frame,
                    value,
                    interpolation: Interpolation::Smooth,
                },
            )?;
        }
    }
    let bones: Vec<_> = doc.skeleton.bones.keys().copied().collect();
    for (index, bone) in bones.into_iter().enumerate() {
        for (frame, angle) in [(0, 0.), (12, 0.3), (24, -0.2), (48, 0.)] {
            history.execute(
                &mut doc,
                "Pose",
                Edit::SetAnimationKey {
                    target: Channel::BoneAngle(bone),
                    frame,
                    value: AnimValue::Angle(if index == 0 { angle } else { -angle * 1.5 }),
                    interpolation: Interpolation::Smooth,
                },
            )?;
        }
    }
    doc.scene.camera.enabled = true;
    for (frame, zoom) in [(0, 1.), (24, 1.1), (48, 1.)] {
        history.execute(
            &mut doc,
            "Camera",
            Edit::SetAnimationKey {
                target: Channel::CameraZoom,
                frame,
                value: AnimValue::Scalar(zoom),
                interpolation: Interpolation::Smooth,
            },
        )?;
    }
    Ok(doc)
}

#[cfg(test)]
mod tests {
    use super::*;
    fn fixture() -> (Document, Id, Id) {
        let mut doc = Document::new("Timeline", 640, 480).unwrap();
        let mut h = History::default();
        let root = doc.root.id;
        h.execute(
            &mut doc,
            "Shape",
            Edit::Art(Box::new(ArtEdit::Draw {
                parent: root,
                name: "Parcel".into(),
                shape: DrawingShape::Rectangle {
                    from: [100., 100.],
                    to: [200., 180.],
                },
                fill: Some(Paint::Solid([0.2, 0.7, 0.5, 1.])),
                outline: None,
                style: None,
            })),
        )
        .unwrap();
        let node = doc.root.children().unwrap()[0].id;
        for (frame, x) in [(0, 0.), (24, 50.), (48, 100.)] {
            h.execute(
                &mut doc,
                "Key",
                Edit::SetAnimationKey {
                    target: Channel::LayerPosition(node),
                    frame,
                    value: AnimValue::Vector([x, 20.]),
                    interpolation: Interpolation::Smooth,
                },
            )
            .unwrap();
        }
        h.execute(
            &mut doc,
            "Visibility",
            Edit::SetAnimationKey {
                target: Channel::LayerVisible(node),
                frame: 0,
                value: AnimValue::Bool(true),
                interpolation: Interpolation::Step,
            },
        )
        .unwrap();
        (doc, root, node)
    }
    #[test]
    fn grouping_and_scope_follow_artwork_order_without_mutating_ids_or_keys() {
        let (doc, root, node) = fixture();
        let original = doc.clone();
        let all = groups(&doc, "", false, None, None, false);
        assert_eq!(all.len(), 1);
        assert_eq!(all[0].key, GroupKey::Layer(node));
        assert_eq!(
            short_label(&doc.animation.tracks[&all[0].tracks[0]].target),
            "Position"
        );
        assert_eq!(
            groups(&doc, "visibility", false, None, None, false)[0]
                .tracks
                .len(),
            1
        );
        assert_eq!(
            groups(&doc, "", true, Some(root), None, false)[0]
                .tracks
                .len(),
            2
        );
        assert!(groups(&doc, "", true, None, None, true).is_empty());
        assert_eq!(doc, original);
    }
    #[test]
    fn graph_key_edit_is_atomic_preserves_ids_and_other_components_and_is_reversible() {
        let (mut doc, _, node) = fixture();
        let track = doc.animation.track(&Channel::LayerPosition(node)).unwrap();
        let (tid, kid) = (track.id, track.keys[1].id);
        let before = doc.clone();
        let value = with_component(&track.target, &track.keys[1].value, 0, 75.).unwrap();
        let edit = key_edit(&doc, tid, kid, 30, value).unwrap();
        let mut h = History::default();
        h.execute(&mut doc, "Graph", edit).unwrap();
        let key = &doc.animation.tracks[&tid].keys[1];
        assert_eq!((key.id, key.frame), (kid, 30));
        assert_eq!(key.value, AnimValue::Vector([75., 20.]));
        h.undo(&mut doc).unwrap();
        assert_eq!(doc, before);
        assert!(key_edit(&doc, tid, kid, 48, AnimValue::Vector([75., 20.])).is_err());
        assert_eq!(doc, before);
        doc.root.locked = true;
        assert!(key_edit(&doc, tid, kid, 30, AnimValue::Vector([75., 20.])).is_err());
    }
    #[test]
    fn view_and_snapping_keep_off_grid_keys_still_and_preserve_supported_bounds() {
        let view = View {
            start: 0.,
            end: 100.,
        };
        assert_eq!(snapped_delta(0., 100., view, 5), 0);
        assert_eq!(snapped_delta(12., 100., view, 5), 10);
        assert_eq!(view.pan(-30.).start, 0.);
        assert!(view.zoom(0.1, 50.).span() < view.span());
        let fit = View::fit([27.].into_iter(), view);
        assert!(fit.start < 27. && fit.end > 27.);
        assert!(
            View {
                start: MAX_FRAME as f64,
                end: MAX_FRAME as f64 + 100.
            }
            .bounded()
            .end < MAX_FRAME as f64
        );
    }
}
