use super::*;
use kurbo::{PathEl, Shape};
#[derive(Clone, Debug)]
pub enum NewMotion {
    Curver {
        node: Id,
    },
    Quad {
        node: Id,
    },
    Rig {
        group: Id,
        child: Id,
        pose: Option<BonePose>,
    },
    Variant {
        rig: Id,
        child: Id,
        pose: Option<BonePose>,
    },
    Combination {
        sources: Vec<Id>,
        operation: CombineOp,
    },
    Path {
        node: Id,
        path: Id,
    },
    Dynamics {
        bone: Id,
    },
    Body {
        node: Id,
    },
    Particles {
        parent: Id,
    },
    Boil {
        node: Id,
    },
}
#[derive(Clone, Debug)]
pub enum MotionEdit {
    New(NewMotion),
    Set(Box<Motion>),
    Delete {
        kind: MotionKind,
        id: Id,
    },
    Bake {
        kind: MotionKind,
        id: Id,
        start: u32,
        end: u32,
    },
}
impl From<MotionEdit> for Edit {
    fn from(m: MotionEdit) -> Self {
        Edit::Motion(Box::new(m))
    }
}
#[derive(Clone, Debug, PartialEq)]
pub(super) struct BakeState {
    pub root: Node,
    pub geometries: BTreeMap<Id, Geometry>,
    pub animation: Animation,
    pub motion: Motion,
}
impl BakeState {
    pub fn take(doc: &Document) -> Self {
        Self {
            root: doc.root.clone(),
            geometries: doc.geometries.clone(),
            animation: doc.animation.clone(),
            motion: doc.motion.clone(),
        }
    }
}
fn variant(doc: &Document, group: Id, child: Id, pose: Option<BonePose>) -> Result<RigVariant> {
    let source = doc
        .root
        .find(group)
        .context("Alternate group missing")?
        .children()?
        .iter()
        .find(|n| n.id == child)
        .context("Choose a direct child branch")?;
    let bindings = doc
        .skeleton
        .bindings
        .iter()
        .filter(|(node, _)| source.find(**node).is_some())
        .map(|(node, b)| (*node, b.clone()))
        .collect();
    Ok(RigVariant {
        child,
        pose: pose.unwrap_or_else(|| doc.skeleton.pose.clone()),
        bindings,
    })
}
pub(super) fn prepare_motion(doc: &mut Document, e: MotionEdit) -> Result<Patch> {
    if let MotionEdit::Delete {
        kind: MotionKind::Combination,
        id,
    } = &e
    {
        let node = doc
            .motion
            .combinations
            .get(id)
            .context("Combined result missing")?
            .output;
        return prepare(doc, Edit::DeleteLayer { node });
    }
    if let MotionEdit::Bake {
        kind,
        id,
        start,
        end,
    } = e
    {
        return bake(doc, kind, id, start, end);
    }
    let mut motion = doc.motion.clone();
    let mut extra = Vec::new();
    match e {
        MotionEdit::Set(next) => {
            check_locks(doc, &next)?;
            motion = *next;
        }
        MotionEdit::Delete { kind, id } => {
            macro_rules! remove {
                ($field:ident) => {{
                    motion.$field.remove(&id);
                }};
            }
            match kind {
                MotionKind::Curver => remove!(curvers),
                MotionKind::Quad => remove!(quads),
                MotionKind::Rig => remove!(rigs),
                MotionKind::Combination => remove!(combinations),
                MotionKind::Path => remove!(followers),
                MotionKind::Dynamics => remove!(dynamics),
                MotionKind::Body => remove!(bodies),
                MotionKind::Particles => remove!(emitters),
                MotionKind::Boil => remove!(boils),
            }
            check_locks(doc, &motion)?;
        }
        MotionEdit::New(request) => match request {
            NewMotion::Curver { node } => {
                editable(doc, node)?;
                let b = node_geometry(doc, node)?.path()?.bounding_box();
                let a = [b.x0, b.center().y];
                let z = [b.x1, b.center().y];
                let id = doc.ids.allocate()?;
                motion.curvers.insert(
                    id,
                    Curver {
                        id,
                        node,
                        rest: [a, z],
                        curve: [
                            a,
                            [a[0] + (z[0] - a[0]) / 3., a[1]],
                            [a[0] + 2. * (z[0] - a[0]) / 3., a[1]],
                            z,
                        ],
                        width: 1.,
                        stretch: true,
                        enabled: true,
                    },
                );
            }
            NewMotion::Quad { node } => {
                editable(doc, node)?;
                let n = doc.root.find(node).unwrap();
                let b = match n.content {
                    Content::Path { geometry, .. } => {
                        doc.geometry(geometry)?.path()?.bounding_box()
                    }
                    Content::Image { width, height, .. } => {
                        kurbo::Rect::new(0., 0., width as f64, height as f64)
                    }
                    Content::Raster { ref surface } => {
                        kurbo::Rect::new(0., 0., surface.width as f64, surface.height as f64)
                    }
                    _ => bail!("Select a vector shape or image"),
                };
                let id = doc.ids.allocate()?;
                motion.quads.insert(
                    id,
                    QuadWarp {
                        id,
                        node,
                        rect: [b.x0, b.y0, b.x1, b.y1],
                        corners: [[b.x0, b.y0], [b.x1, b.y0], [b.x1, b.y1], [b.x0, b.y1]],
                        enabled: true,
                    },
                );
            }
            NewMotion::Rig { group, child, pose } => {
                editable(doc, group)?;
                let v = variant(doc, group, child, pose)?;
                let id = doc.ids.allocate()?;
                motion.rigs.insert(
                    id,
                    AlternateRig {
                        id,
                        group,
                        selected: Some(child),
                        variants: vec![v],
                        enabled: true,
                    },
                );
            }
            NewMotion::Variant { rig, child, pose } => {
                let r = motion
                    .rigs
                    .get_mut(&rig)
                    .context("Choose an alternate rig")?;
                editable(doc, r.group)?;
                let v = variant(doc, r.group, child, pose)?;
                if let Some(old) = r.variants.iter_mut().find(|v| v.child == child) {
                    *old = v;
                } else {
                    r.variants.push(v);
                }
            }
            NewMotion::Combination { sources, operation } => {
                ensure!(sources.len() >= 2, "Choose at least two shapes");
                let parent = doc
                    .parent_of(sources[0])
                    .context("Source cannot be root")?
                    .0;
                editable(doc, parent)?;
                for source in &sources {
                    editable(doc, *source)?;
                }
                let Content::Path {
                    geometry,
                    fill,
                    outline,
                    ..
                } = &doc.root.find(sources[0]).context("Source missing")?.content
                else {
                    bail!("Choose vector shapes")
                };
                let g = doc.geometry(*geometry)?.clone().remapped(&mut doc.ids)?;
                let node = doc.ids.allocate()?;
                let style = doc
                    .artwork
                    .links
                    .get(&sources[0])
                    .and_then(|id| doc.artwork.styles.get(id));
                let transform = doc.root.find(sources[0]).unwrap().transform;
                let n = Node {
                    id: node,
                    source_id: String::new(),
                    name: format!("{operation:?} result"),
                    visible: true,
                    locked: false,
                    transform,
                    content: Content::Path {
                        geometry: g.id,
                        fill: style.map_or_else(|| fill.clone(), |s| s.fill.clone()),
                        outline: style.map_or_else(|| outline.clone(), |s| s.outline.clone()),
                        even_odd: false,
                        stroke_first: false,
                        bound: false,
                    },
                };
                extra.push(Patch::Insert {
                    parent,
                    index: doc.root.find(parent).unwrap().children()?.len(),
                    node: Box::new(n),
                    geometries: vec![g],
                    assets: BTreeMap::new(),
                });
                let id = doc.ids.allocate()?;
                motion.combinations.insert(
                    id,
                    ShapeCombination {
                        id,
                        output: node,
                        sources,
                        operation,
                        hide_sources: true,
                        enabled: true,
                    },
                );
            }
            NewMotion::Path { node, path } => {
                editable(doc, node)?;
                let id = doc.ids.allocate()?;
                motion.followers.insert(
                    id,
                    PathFollower {
                        id,
                        node,
                        path,
                        progress: 0.,
                        offset: [0., 0.],
                        angle: 0.,
                        align: true,
                        looping: false,
                        enabled: true,
                    },
                );
            }
            NewMotion::Dynamics { bone } => {
                ensure!(doc.skeleton.bones.contains_key(&bone), "Select a bone");
                let id = doc.ids.allocate()?;
                motion.dynamics.insert(
                    id,
                    BoneDynamics {
                        id,
                        bone,
                        stiffness: 60.,
                        damping: 8.,
                        inertia: 0.15,
                        gravity: 2.,
                        enabled: true,
                    },
                );
            }
            NewMotion::Body { node } => {
                editable(doc, node)?;
                let id = doc.ids.allocate()?;
                motion.bodies.insert(
                    id,
                    PhysicsBody {
                        id,
                        node,
                        velocity: [35., -120.],
                        gravity: [0., 360.],
                        wind: [0., 0.],
                        drag: 0.1,
                        floor: Some(doc.height as f64 - 20.),
                        radius: 12.,
                        bounce: 0.55,
                        enabled: true,
                    },
                );
            }
            NewMotion::Particles { parent } => {
                editable(doc, parent)?;
                let group = doc.ids.next;
                extra.push(prepare(
                    doc,
                    Edit::NewGroup {
                        parent,
                        name: "Particle emitter".into(),
                    },
                )?);
                let id = doc.ids.allocate()?;
                motion.emitters.insert(
                    id,
                    ParticleEmitter {
                        id,
                        group,
                        start: doc.animation.shot.start,
                        end: doc.animation.shot.end,
                        rate: 6,
                        life: 1.4,
                        origin: [80., 80.],
                        spread: [24., 8.],
                        velocity: [30., -80.],
                        cone: 0.7,
                        gravity: [0., 60.],
                        wind: [15., 0.],
                        drag: 0.2,
                        radius: 4.,
                        color: [1., 0.65, 0.3, 1.],
                        seed: 1,
                        enabled: true,
                    },
                );
            }
            NewMotion::Boil { node } => {
                editable(doc, node)?;
                node_geometry(doc, node)?;
                let id = doc.ids.allocate()?;
                motion.boils.insert(
                    id,
                    LineBoil {
                        id,
                        node,
                        amplitude: 1.5,
                        hold: 2,
                        seed: 1,
                        enabled: true,
                    },
                );
            }
        },
        MotionEdit::Bake { .. } => unreachable!(),
    }
    let removed = doc
        .motion
        .curvers
        .keys()
        .any(|id| !motion.curvers.contains_key(id))
        || doc
            .motion
            .quads
            .keys()
            .any(|id| !motion.quads.contains_key(id))
        || doc.motion.rigs.iter().any(|(id, r)| {
            motion.rigs.get(id).is_none_or(|next| {
                r.variants
                    .iter()
                    .any(|v| !next.variants.iter().any(|n| n.child == v.child))
            })
        })
        || doc
            .motion
            .followers
            .keys()
            .any(|id| !motion.followers.contains_key(id))
        || doc
            .motion
            .boils
            .keys()
            .any(|id| !motion.boils.contains_key(id));
    if extra.is_empty() && !removed {
        return Ok(Patch::Motion(Box::new(motion)));
    }
    extra.push(Patch::Motion(Box::new(motion)));
    if removed {
        extra.push(Patch::PruneControls);
    }
    Ok(Patch::Batch(extra))
}
fn check_locks(doc: &Document, next: &Motion) -> Result<()> {
    macro_rules! check {
        ($field:ident,$owner:ident) => {
            for (id, c) in &next.$field {
                if doc.motion.$field.get(id) != Some(c) {
                    editable(doc, c.$owner)?;
                }
            }
            for (id, c) in &doc.motion.$field {
                if !next.$field.contains_key(id) {
                    editable(doc, c.$owner)?;
                }
            }
        };
    }
    check!(curvers, node);
    check!(quads, node);
    check!(rigs, group);
    check!(combinations, output);
    check!(followers, node);
    check!(bodies, node);
    check!(emitters, group);
    check!(boils, node);
    Ok(())
}
pub(super) fn prune(doc: &mut Document) -> Patch {
    let old = doc.motion.clone();
    let mut next = old.clone();
    next.prune(doc);
    doc.motion = next;
    if old == doc.motion {
        Patch::None
    } else {
        Patch::Motion(Box::new(old))
    }
}
pub(super) fn duplicate(
    doc: &mut Document,
    nodes: &BTreeMap<Id, Id>,
    points: &BTreeMap<Id, Id>,
) -> Result<(Patch, BTreeMap<Id, Id>)> {
    let mut next = doc.motion.clone();
    let mut ids = BTreeMap::new();
    macro_rules! copy {
        ($field:ident,$owner:ident) => {
            for old in doc
                .motion
                .$field
                .values()
                .filter(|c| nodes.contains_key(&c.$owner))
            {
                let mut c = old.clone();
                c.id = doc.ids.allocate()?;
                ids.insert(old.id, c.id);
                c.$owner = nodes[&old.$owner];
                next.$field.insert(c.id, c);
            }
        };
    }
    copy!(curvers, node);
    copy!(quads, node);
    copy!(bodies, node);
    copy!(emitters, group);
    copy!(boils, node);
    for old in doc
        .motion
        .followers
        .values()
        .filter(|c| nodes.contains_key(&c.node))
    {
        let mut c = old.clone();
        c.id = doc.ids.allocate()?;
        ids.insert(old.id, c.id);
        c.node = nodes[&c.node];
        c.path = nodes.get(&c.path).copied().unwrap_or(c.path);
        next.followers.insert(c.id, c);
    }
    for old in doc
        .motion
        .combinations
        .values()
        .filter(|c| nodes.contains_key(&c.output))
    {
        let mut c = old.clone();
        c.id = doc.ids.allocate()?;
        ids.insert(old.id, c.id);
        c.output = nodes[&c.output];
        c.sources = c
            .sources
            .iter()
            .map(|id| nodes.get(id).copied().unwrap_or(*id))
            .collect();
        next.combinations.insert(c.id, c);
    }
    for old in doc
        .motion
        .rigs
        .values()
        .filter(|r| nodes.contains_key(&r.group))
    {
        let mut r = old.clone();
        r.id = doc.ids.allocate()?;
        ids.insert(old.id, r.id);
        r.group = nodes[&r.group];
        r.selected = r.selected.map(|id| nodes[&id]);
        for v in &mut r.variants {
            v.child = nodes[&v.child];
            v.bindings = v
                .bindings
                .iter()
                .map(|(id, b)| {
                    let mut b = b.clone();
                    if let Binding::Weighted { weights, .. } = &mut b {
                        *weights = weights
                            .iter()
                            .map(|(p, w)| (points.get(p).copied().unwrap_or(*p), w.clone()))
                            .collect();
                    }
                    (nodes[id], b)
                })
                .collect();
        }
        next.rigs.insert(r.id, r);
    }
    Ok((Patch::Motion(Box::new(next)), ids))
}
pub(super) fn remap_channel(c: &Channel, ids: &BTreeMap<Id, Id>) -> Option<Channel> {
    match *c {
        Channel::CurverPoint { id, index } => Some(Channel::CurverPoint {
            id: *ids.get(&id)?,
            index,
        }),
        Channel::QuadCorner { id, index } => Some(Channel::QuadCorner {
            id: *ids.get(&id)?,
            index,
        }),
        Channel::RigVariant(id) => ids.get(&id).copied().map(Channel::RigVariant),
        Channel::PathProgress(id) => ids.get(&id).copied().map(Channel::PathProgress),
        Channel::BoilAmount(id) => ids.get(&id).copied().map(Channel::BoilAmount),
        _ => None,
    }
}
fn bake(doc: &mut Document, kind: MotionKind, id: Id, start: u32, end: u32) -> Result<Patch> {
    ensure!(
        start < end && end <= MAX_FRAME && end - start <= 600,
        "Bake needs 1–600 frames in [In,Out)"
    );
    let mut node_count = 0;
    doc.root.visit(0, &mut |_, _| node_count += 1);
    ensure!(
        node_count * (end - start) as usize <= 250000
            && doc.stats().1 * (end - start) as usize <= 2_000_000,
        "Bake range exceeds its scene-size budget"
    );
    let frames = (start..end)
        .map(|n| doc.evaluate_frame(FrameTime::frame(n)))
        .collect::<Result<Vec<_>>>()?;
    let mut scratch = doc.clone();
    for a in scratch.assets.values_mut() {
        a.bytes.clear();
    }
    for a in scratch.media.audio.values_mut() {
        a.bytes.clear();
    }
    let mut history = History::default();
    let mut settings = scratch.motion.clone();
    settings.set_enabled(kind, id, false)?;
    history.execute(
        &mut scratch,
        "Disable procedural driver",
        MotionEdit::Set(Box::new(settings)).into(),
    )?;
    let key = |scratch: &mut Document,
               history: &mut History,
               channel: Channel,
               n: u32,
               value: AnimValue|
     -> Result<()> {
        history.execute(
            scratch,
            "Baked motion",
            Edit::SetAnimationKey {
                target: channel.clone(),
                frame: n,
                value,
                interpolation: if channel.is_discrete() {
                    Interpolation::Step
                } else {
                    Interpolation::Linear
                },
            },
        )?;
        Ok(())
    };
    match kind {
        MotionKind::Dynamics => {
            let bone = doc
                .motion
                .dynamics
                .get(&id)
                .context("Dynamics missing")?
                .bone;
            for (n, f) in (start..end).zip(&frames) {
                key(
                    &mut scratch,
                    &mut history,
                    Channel::BoneAngle(bone),
                    n,
                    AnimValue::Angle(f.pose.get(&bone).copied().unwrap_or(0.)),
                )?;
            }
        }
        MotionKind::Body | MotionKind::Path => {
            let node = if kind == MotionKind::Body {
                doc.motion.bodies.get(&id).context("Body missing")?.node
            } else {
                doc.motion
                    .followers
                    .get(&id)
                    .context("Follower missing")?
                    .node
            };
            editable(doc, node)?;
            let mut base = doc.root.find(node).unwrap().transform;
            base[4] = 0.;
            base[5] = 0.;
            let mut previous = 0.;
            for (n, f) in (start..end).zip(&frames) {
                let m = f.root.find(node).unwrap().transform;
                key(
                    &mut scratch,
                    &mut history,
                    Channel::LayerPosition(node),
                    n,
                    AnimValue::Vector([m[4], m[5]]),
                )?;
                if kind == MotionKind::Path {
                    let mut linear = m;
                    linear[4] = 0.;
                    linear[5] = 0.;
                    let matrix = kurbo::Affine::new(base).inverse() * kurbo::Affine::new(linear);
                    let v = matrix.as_coeffs();
                    let mut angle = v[1].atan2(v[0]);
                    if n > start {
                        angle = previous
                            + (angle - previous + std::f64::consts::PI)
                                .rem_euclid(std::f64::consts::TAU)
                            - std::f64::consts::PI;
                    }
                    previous = angle;
                    key(
                        &mut scratch,
                        &mut history,
                        Channel::LayerRotation(node),
                        n,
                        AnimValue::Angle(angle),
                    )?;
                }
            }
        }
        MotionKind::Boil => {
            let b = doc.motion.boils.get(&id).context("Boil missing")?;
            editable(doc, b.node)?;
            let g = node_geometry(doc, b.node)?;
            ensure!(
                g.points.len() * (end - start) as usize <= 100000,
                "Boil bake exceeds 100,000 point keys"
            );
            for (n, f) in (start..end).zip(&frames) {
                let amount = match f.values.get(&Channel::BoilAmount(id)) {
                    Some(AnimValue::Scalar(x)) => *x,
                    _ => 1.,
                };
                for (point, delta) in
                    crate::motion::simulation::boil_offsets(g, b, FrameTime::frame(n))
                {
                    let target = Channel::PointOffset {
                        node: b.node,
                        point,
                    };
                    let base = match f.values.get(&target) {
                        Some(AnimValue::Vector(p)) => *p,
                        _ => [0., 0.],
                    };
                    key(
                        &mut scratch,
                        &mut history,
                        target,
                        n,
                        AnimValue::Vector([
                            base[0] + delta[0] * amount,
                            base[1] + delta[1] * amount,
                        ]),
                    )?;
                }
            }
        }
        MotionKind::Particles => {
            let e = doc.motion.emitters.get(&id).context("Emitter missing")?;
            editable(doc, e.group)?;
            let mut particles: BTreeMap<u32, ParticleSample> = BTreeMap::new();
            for f in &frames {
                if let Some(p) = f.particles.get(&e.group) {
                    for p in p {
                        particles.entry(p.index).or_insert_with(|| p.clone());
                    }
                }
            }
            ensure!(
                particles.len() <= 200 && particles.len() * (end - start) as usize * 3 <= 100000,
                "Particle bake exceeds 200 actors or 100,000 keys"
            );
            for (index, p) in particles {
                let group = scratch.ids.next;
                history.execute(
                    &mut scratch,
                    "Particle actor",
                    Edit::NewGroup {
                        parent: e.group,
                        name: format!("Baked particle {index}"),
                    },
                )?;
                history.execute(
                    &mut scratch,
                    "Particle artwork",
                    ArtEdit::Draw {
                        parent: group,
                        name: "Particle".into(),
                        shape: DrawingShape::Ellipse {
                            from: [-p.radius, -p.radius],
                            to: [p.radius, p.radius],
                        },
                        fill: Some(Paint::Solid([p.color[0], p.color[1], p.color[2], 1.])),
                        outline: None,
                        style: None,
                    }
                    .into(),
                )?;
                for (n, f) in (start..end).zip(&frames) {
                    let sample = f
                        .particles
                        .get(&e.group)
                        .and_then(|v| v.iter().find(|p| p.index == index));
                    key(
                        &mut scratch,
                        &mut history,
                        Channel::LayerVisible(group),
                        n,
                        AnimValue::Bool(sample.is_some()),
                    )?;
                    key(
                        &mut scratch,
                        &mut history,
                        Channel::LayerPosition(group),
                        n,
                        AnimValue::Vector(sample.map_or([0., 0.], |p| p.center)),
                    )?;
                    key(
                        &mut scratch,
                        &mut history,
                        Channel::GroupOpacity(group),
                        n,
                        AnimValue::Scalar(sample.map_or(0., |p| p.color[3] as f64)),
                    )?;
                }
            }
        }
        MotionKind::Combination => {
            let c = doc
                .motion
                .combinations
                .get(&id)
                .context("Combination missing")?;
            editable(doc, c.output)?;
            let f = &frames[0];
            let world = f.root.world_transform(c.output)?;
            let path = world.inverse() * f.vector_path(doc, c.output)?;
            let mut commands = Vec::new();
            for e in path.iter() {
                match e {
                    PathEl::MoveTo(p) => commands.push(CurveCommand::Move([p.x, p.y])),
                    PathEl::LineTo(p) => commands.push(CurveCommand::Line([p.x, p.y])),
                    PathEl::CurveTo(a, b, p) => {
                        commands.push(CurveCommand::Cubic([a.x, a.y], [b.x, b.y], [p.x, p.y]))
                    }
                    PathEl::ClosePath => commands.push(CurveCommand::Close),
                    _ => bail!("Unexpected baked path command"),
                }
            }
            let g = Geometry::from_curve(&Curve(commands), &mut scratch.ids)?;
            let node = scratch.root.find_mut(c.output).unwrap();
            if let Content::Path { geometry, .. } = &mut node.content {
                *geometry = g.id;
            }
            scratch.geometries.insert(g.id, g);
            scratch.motion.combinations.remove(&id);
            if c.hide_sources {
                for source in &c.sources {
                    editable(doc, *source)?;
                    scratch.root.find_mut(*source).unwrap().visible = false;
                }
            }
        }
        _ => bail!(
            "This control already has editable keys; choose a simulation, follower, line boil, particle emitter or combined shape"
        ),
    }
    doc.ids.next = doc.ids.next.max(scratch.ids.next);
    Ok(Patch::Bake(Box::new(BakeState::take(&scratch))))
}
