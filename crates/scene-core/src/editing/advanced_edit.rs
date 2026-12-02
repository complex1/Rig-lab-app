use super::*;
use kurbo::Shape;

#[derive(Clone, Debug)]
pub enum NewControl {
    Action {
        name: String,
        tracks: Vec<Id>,
    },
    Clip {
        action: Id,
        start: u32,
    },
    Corrective {
        name: String,
        node: NodeId,
        bone: BoneId,
        rest_angle: f64,
        full_angle: f64,
    },
    Mesh {
        node: NodeId,
        columns: u32,
        rows: u32,
    },
    Pin {
        name: String,
        node: NodeId,
        rest: [f64; 2],
        radius: f64,
    },
    Ik {
        name: String,
        root: BoneId,
        tip: BoneId,
        position: [f64; 2],
    },
    Switch {
        group: NodeId,
    },
}
#[derive(Clone, Copy, Debug)]
pub enum ControlKind {
    Action,
    Clip,
    Corrective,
    Mesh,
    Pin,
    Ik,
    Switch,
}
pub(super) fn create(doc: &mut Document, request: NewControl) -> Result<Patch> {
    let mut controls = doc.controls.clone();
    match request {
        NewControl::Action { name, tracks } => {
            let source: Vec<_> = tracks
                .iter()
                .map(|id| {
                    doc.animation
                        .tracks
                        .get(id)
                        .cloned()
                        .context("Source track is missing")
                })
                .collect::<Result<_>>()?;
            let duration = doc.animation.shot.count();
            ensure!(
                !source.is_empty()
                    && duration <= 10000
                    && source.len() * duration as usize <= 100000,
                "Capture requires 1–100,000 sampled track keys"
            );
            ensure!(
                source
                    .iter()
                    .all(|t| !matches!(t.target, Channel::ActionWeight(_))),
                "Action weight tracks cannot feed action clips"
            );
            let id = doc.ids.allocate()?;
            let mut tracks = BTreeMap::new();
            let mut reference = BTreeMap::new();
            for old in source {
                let track_id = doc.ids.allocate()?;
                let mut keys = Vec::new();
                for frame in 0..duration {
                    let value = old
                        .sample(FrameTime::frame(doc.animation.shot.start + frame))
                        .context("Source track is empty")?;
                    if frame == 0 {
                        reference.insert(track_id, value.clone());
                    }
                    keys.push(Keyframe {
                        id: doc.ids.allocate()?,
                        frame,
                        value,
                        interpolation: if old.target.is_discrete() {
                            Interpolation::Step
                        } else {
                            Interpolation::Linear
                        },
                    });
                }
                tracks.insert(
                    track_id,
                    Track {
                        id: track_id,
                        target: old.target,
                        rotation: old.rotation,
                        keys,
                    },
                );
            }
            controls.actions.insert(
                id,
                Action {
                    owner: None,
                    id,
                    name,
                    duration,
                    tracks,
                    reference,
                },
            );
        }
        NewControl::Clip { action, start } => {
            let source = controls.actions.get(&action).context("Action is missing")?;
            let end = start
                .checked_add(source.duration)
                .context("Clip range overflow")?;
            ensure!(end <= MAX_FRAME, "Clip exceeds frame bounds");
            for track in source.tracks.values() {
                if let Some(node) = track.target.node() {
                    editable(doc, node)?;
                }
            }
            let id = doc.ids.allocate()?;
            let priority = controls
                .clips
                .values()
                .map(|c| c.priority)
                .max()
                .unwrap_or(0)
                .saturating_add(1);
            controls.clips.insert(
                id,
                ActionClip {
                    id,
                    action,
                    start,
                    end,
                    repeats: 1,
                    weight: 1.,
                    blend: ActionBlend::Replace,
                    enabled: true,
                    priority,
                },
            );
        }
        NewControl::Corrective {
            name,
            node,
            bone,
            rest_angle,
            full_angle,
        } => {
            editable(doc, node)?;
            if node_geometry(doc, node).is_err() {
                ensure!(
                    doc.controls
                        .meshes
                        .values()
                        .any(|m| m.node == node && m.texture.is_some()),
                    "Create a raster mesh before adding pins"
                );
            }
            let id = doc.ids.allocate()?;
            controls.correctives.insert(
                id,
                Corrective {
                    id,
                    name,
                    node,
                    bone,
                    rest_angle,
                    full_angle,
                    deltas: BTreeMap::new(),
                    enabled: true,
                },
            );
        }
        NewControl::Mesh {
            node,
            columns,
            rows,
        } => {
            editable(doc, node)?;
            ensure!(
                (2..=16).contains(&columns) && (2..=16).contains(&rows),
                "Cage grid must be 2–16 vertices per side"
            );
            let bounds = node_geometry(doc, node)?
                .path()?
                .bounding_box()
                .inflate(12., 12.);
            let id = doc.ids.allocate()?;
            let mut vertices = BTreeMap::new();
            let mut grid = Vec::new();
            for y in 0..rows {
                for x in 0..columns {
                    let vertex = doc.ids.allocate()?;
                    grid.push(vertex);
                    vertices.insert(
                        vertex,
                        MeshVertex {
                            rest: [
                                bounds.x0 + bounds.width() * x as f64 / (columns - 1) as f64,
                                bounds.y0 + bounds.height() * y as f64 / (rows - 1) as f64,
                            ],
                            offset: [0., 0.],
                        },
                    );
                }
            }
            let mut triangles = Vec::new();
            for y in 0..rows - 1 {
                for x in 0..columns - 1 {
                    let a = grid[(y * columns + x) as usize];
                    let b = grid[(y * columns + x + 1) as usize];
                    let c = grid[((y + 1) * columns + x) as usize];
                    let d = grid[((y + 1) * columns + x + 1) as usize];
                    triangles.push([a, b, d]);
                    triangles.push([a, d, c]);
                }
            }
            controls.meshes.insert(
                id,
                Mesh {
                    texture: None,
                    id,
                    name: "Vector cage".into(),
                    node,
                    vertices,
                    triangles,
                    enabled: true,
                },
            );
        }
        NewControl::Pin {
            name,
            node,
            rest,
            radius,
        } => {
            editable(doc, node)?;
            if node_geometry(doc, node).is_err() {
                ensure!(
                    doc.controls
                        .meshes
                        .values()
                        .any(|m| m.node == node && m.texture.is_some()),
                    "Create a raster mesh before adding pins"
                );
            }
            let id = doc.ids.allocate()?;
            controls.pins.insert(
                id,
                Pin {
                    id,
                    name,
                    rest,
                    position: rest,
                    radius,
                    nodes: vec![node],
                    enabled: true,
                },
            );
        }
        NewControl::Ik {
            name,
            root,
            tip,
            position,
        } => {
            let id = doc.ids.allocate()?;
            controls.ik.insert(
                id,
                IkTarget {
                    id,
                    name,
                    root,
                    tip,
                    position,
                    iterations: 64,
                    max_stretch: 1.,
                    bend_positive: false,
                    enabled: true,
                },
            );
        }
        NewControl::Switch { group } => {
            editable(doc, group)?;
            let selected = doc
                .root
                .find(group)
                .context("Switch group is missing")?
                .children()?
                .first()
                .map(|n| n.id);
            controls.switches.insert(group, SwitchGroup { selected });
        }
    }
    Ok(Patch::Controls(Box::new(controls)))
}
pub(super) fn remove(doc: &Document, kind: ControlKind, id: Id) -> Patch {
    let mut controls = doc.controls.clone();
    match kind {
        ControlKind::Action => {
            controls.actions.remove(&id);
        }
        ControlKind::Clip => {
            controls.clips.remove(&id);
        }
        ControlKind::Corrective => {
            controls.correctives.remove(&id);
        }
        ControlKind::Mesh => {
            controls.meshes.remove(&id);
        }
        ControlKind::Pin => {
            controls.pins.remove(&id);
        }
        ControlKind::Ik => {
            controls.ik.remove(&id);
        }
        ControlKind::Switch => {
            controls.switches.remove(&id);
        }
    }
    Patch::Batch(vec![
        Patch::Controls(Box::new(controls)),
        Patch::PruneControls,
    ])
}
pub(super) fn prune(doc: &mut Document) -> Patch {
    let old = doc.controls.clone();
    let mut next = old.clone();
    next.prune(doc);
    doc.controls = next;
    let removed: Vec<_> = doc
        .animation
        .tracks
        .values()
        .filter(|t| !doc.channel_is_valid(t))
        .map(|t| t.id)
        .collect();
    let mut inverse = Vec::new();
    if old != doc.controls {
        inverse.push(Patch::Controls(Box::new(old)));
    }
    for id in removed {
        inverse.push(Patch::AnimationTrack(id, doc.animation.tracks.remove(&id)));
    }
    if inverse.is_empty() {
        Patch::None
    } else {
        Patch::Batch(inverse)
    }
}
pub(super) fn duplicate(
    doc: &mut Document,
    nodes: &BTreeMap<Id, Id>,
    points: &BTreeMap<Id, Id>,
    motion_ids: &BTreeMap<Id, Id>,
    filters: &BTreeMap<Id, Id>,
) -> Result<Vec<Patch>> {
    let mut controls = doc.controls.clone();
    let mut meshes = BTreeMap::new();
    let mut vertices = BTreeMap::new();
    let mut pins = BTreeMap::new();
    let mut actions = BTreeMap::new();
    let mut clips = BTreeMap::new();
    for old in doc
        .controls
        .correctives
        .values()
        .filter(|c| nodes.contains_key(&c.node))
    {
        let mut c = old.clone();
        c.id = doc.ids.allocate()?;
        c.node = nodes[&old.node];
        c.deltas = old
            .deltas
            .iter()
            .map(|(p, d)| (points.get(p).copied().unwrap_or(*p), *d))
            .collect();
        controls.correctives.insert(c.id, c);
    }
    for old in doc
        .controls
        .meshes
        .values()
        .filter(|m| nodes.contains_key(&m.node))
    {
        let mut m = old.clone();
        m.id = doc.ids.allocate()?;
        meshes.insert(old.id, m.id);
        m.node = nodes[&old.node];
        m.vertices = BTreeMap::new();
        for (id, v) in &old.vertices {
            let new = doc.ids.allocate()?;
            vertices.insert(*id, new);
            m.vertices.insert(new, v.clone());
        }
        m.triangles = old
            .triangles
            .iter()
            .map(|t| t.map(|id| vertices[&id]))
            .collect();
        if let Some(t) = &mut m.texture {
            t.uv = t.uv.iter().map(|(id, uv)| (vertices[id], *uv)).collect();
            t.weights = t
                .weights
                .iter()
                .map(|(id, w)| (vertices[id], w.clone()))
                .collect();
        }
        controls.meshes.insert(m.id, m);
    }
    for old in doc.controls.pins.values() {
        let bound: Vec<_> = old
            .nodes
            .iter()
            .filter_map(|id| nodes.get(id).copied())
            .collect();
        if !bound.is_empty() {
            let mut p = old.clone();
            p.id = doc.ids.allocate()?;
            pins.insert(old.id, p.id);
            p.nodes = bound;
            controls.pins.insert(p.id, p);
        }
    }
    for (old, switch) in &doc.controls.switches {
        if let Some(new) = nodes.get(old) {
            controls.switches.insert(
                *new,
                SwitchGroup {
                    selected: switch.selected.and_then(|id| nodes.get(&id).copied()),
                },
            );
        }
    }
    let remap = |target: &Channel| -> Option<Channel> {
        if let Some(target) = super::motion_edit::remap_channel(target, motion_ids) {
            return Some(target);
        }
        match target {
            Channel::Effect { effect, param } => Some(Channel::Effect {
                effect: *filters.get(effect)?,
                param: *param,
            }),
            Channel::MeshVertex { mesh, vertex } => Some(Channel::MeshVertex {
                mesh: *meshes.get(mesh)?,
                vertex: *vertices.get(vertex)?,
            }),
            Channel::PinPosition(id) => pins.get(id).copied().map(Channel::PinPosition),
            _ => {
                let node = target.node()?;
                let new = nodes.get(&node)?;
                let mut t = target.remap_node(*new);
                if let Channel::PointOffset { point, .. } = &mut t {
                    *point = points.get(point).copied().unwrap_or(*point);
                }
                Some(t)
            }
        }
    };
    for old in doc.controls.actions.values() {
        let mut action = old.clone();
        action.id = doc.ids.allocate()?;
        action.name.push_str(" copy");
        action.tracks.clear();
        action.reference.clear();
        for track in old.tracks.values() {
            if let Some(target) = remap(&track.target) {
                let mut t = track.clone();
                t.id = doc.ids.allocate()?;
                t.target = target.clone();
                for k in &mut t.keys {
                    k.id = doc.ids.allocate()?;
                    if let AnimValue::Choice(Some(child)) = &mut k.value {
                        *child = nodes.get(child).copied().unwrap_or(*child);
                    }
                }
                let mut reference = old.reference[&track.id].clone();
                if let AnimValue::Choice(Some(child)) = &mut reference {
                    *child = nodes.get(child).copied().unwrap_or(*child);
                }
                action.reference.insert(t.id, reference);
                action.tracks.insert(t.id, t);
            }
        }
        if !action.tracks.is_empty() {
            actions.insert(old.id, action.id);
            controls.actions.insert(action.id, action);
        }
    }
    for old in doc.controls.clips.values() {
        if let Some(action) = actions.get(&old.action) {
            let mut clip = old.clone();
            clip.id = doc.ids.allocate()?;
            clip.action = *action;
            clips.insert(old.id, clip.id);
            controls.clips.insert(clip.id, clip);
        }
    }
    let mut patches = vec![Patch::Controls(Box::new(controls))];
    for old in doc.animation.tracks.values() {
        let target = if let Channel::ActionWeight(id) = old.target {
            clips.get(&id).copied().map(Channel::ActionWeight)
        } else if old.target.node().is_none() {
            remap(&old.target)
        } else {
            None
        };
        if let Some(target) = target {
            let mut track = old.clone();
            track.id = doc.ids.allocate()?;
            track.target = target;
            for key in &mut track.keys {
                key.id = doc.ids.allocate()?;
                if let AnimValue::Choice(Some(child)) = &mut key.value {
                    *child = nodes.get(child).copied().unwrap_or(*child);
                }
            }
            patches.push(Patch::AnimationTrack(track.id, Some(track)));
        }
    }
    Ok(patches)
}
