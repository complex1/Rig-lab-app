use super::*;
use kurbo::Affine;
fn add_value(
    channel: &Channel,
    current: &AnimValue,
    sample: &AnimValue,
    reference: &AnimValue,
    weight: f64,
) -> AnimValue {
    match (current, sample, reference) {
        (AnimValue::Angle(c), AnimValue::Angle(v), AnimValue::Angle(r)) => {
            AnimValue::Angle(c + (v - r) * weight)
        }
        (AnimValue::Vector(c), AnimValue::Vector(v), AnimValue::Vector(r)) => {
            let values = [c[0] + (v[0] - r[0]) * weight, c[1] + (v[1] - r[1]) * weight];
            let (lo, hi) = channel.vector_limits();
            AnimValue::Vector(values.map(|v| v.clamp(lo, hi)))
        }
        (AnimValue::Scalar(c), AnimValue::Scalar(v), AnimValue::Scalar(r)) => {
            let (lo, hi) = channel.scalar_limits().unwrap_or((0., 1.));
            AnimValue::Scalar((c + (v - r) * weight).clamp(lo, hi))
        }
        (AnimValue::Color(c), AnimValue::Color(v), AnimValue::Color(r)) => {
            AnimValue::Color(std::array::from_fn(|i| {
                (c[i] + (v[i] - r[i]) * weight as f32).clamp(0., 1.)
            }))
        }
        _ => {
            if weight >= 0.5 {
                sample.clone()
            } else {
                current.clone()
            }
        }
    }
}
impl Document {
    pub fn sample_channel_values(&self, time: FrameTime) -> Result<BTreeMap<Channel, AnimValue>> {
        let mut values = BTreeMap::new();
        for track in self.animation.tracks.values() {
            if let Some(value) = track.sample(time) {
                values.insert(track.target.clone(), value);
            }
        }
        let mut clips: Vec<_> = self
            .controls
            .clips
            .values()
            .filter(|c| {
                c.enabled && time.as_f64() >= c.start as f64 && time.as_f64() < (c.end as f64)
            })
            .collect();
        clips.sort_by_key(|c| (c.priority, c.id));
        for clip in clips {
            let action = self
                .controls
                .actions
                .get(&clip.action)
                .context("Action clip source is missing")?;
            let weight = match values.get(&Channel::ActionWeight(clip.id)) {
                Some(AnimValue::Scalar(w)) => *w,
                _ => clip.weight,
            };
            if weight <= 0. {
                continue;
            }
            let mut local =
                (time.as_f64() - clip.start as f64) * action.duration as f64 * clip.repeats as f64
                    / (clip.end - clip.start) as f64;
            if clip.repeats > 1 {
                local = local.rem_euclid(action.duration as f64);
            }
            local = local.clamp(0., (action.duration - 1) as f64);
            for track in action.tracks.values() {
                let Some(value) = track.sample_local(local) else {
                    continue;
                };
                let current = values
                    .get(&track.target)
                    .cloned()
                    .unwrap_or(self.base_value(&track.target)?);
                let mixed = if clip.blend == ActionBlend::Replace {
                    interpolate_channel(
                        &track.target,
                        &current,
                        &value,
                        weight,
                        RotationPath::Unwrapped,
                    )
                } else {
                    add_value(
                        &track.target,
                        &current,
                        &value,
                        action
                            .reference
                            .get(&track.id)
                            .context("Action reference is missing")?,
                        weight,
                    )
                };
                values.insert(track.target.clone(), mixed);
            }
        }

        Ok(values)
    }
    pub fn evaluate_character(&self, time: FrameTime) -> Result<EvaluatedFrame> {
        FrameTime::new(time.numerator, time.denominator)?;
        let mut frame = EvaluatedFrame::base(self, self.root.clone(), self.skeleton.pose.clone());
        self.artwork.apply_styles(&mut frame.root);
        if self.animation.tracks.is_empty() && !self.skeleton.keys.is_empty() {
            frame.pose = self.skeleton.sample(time.as_f64());
        }
        frame.values = self.sample_channel_values(time)?;
        self.motion.apply_variants(self, &mut frame)?;
        for (target, value) in frame.values.clone() {
            match (target, value) {
                (Channel::BoneAngle(id), AnimValue::Angle(a)) => {
                    frame.pose.insert(
                        id,
                        self.skeleton
                            .bones
                            .get(&id)
                            .context("Animated bone is missing")?
                            .clamped(a),
                    );
                }
                (Channel::PointOffset { node, point }, AnimValue::Vector(delta)) => {
                    let geometry = frame
                        .geometries
                        .entry(node)
                        .or_insert(node_geometry(self, node)?.clone());
                    let p = geometry
                        .points
                        .get_mut(&point)
                        .context("Animated point is missing")?;
                    p.position[0] += delta[0];
                    p.position[1] += delta[1];
                }
                (Channel::LayerPosition(id), AnimValue::Vector([x, y])) => {
                    let n = frame
                        .root
                        .find_mut(id)
                        .context("Animated layer is missing")?;
                    n.transform[4] = x;
                    n.transform[5] = y;
                }
                (Channel::LayerRotation(id), AnimValue::Angle(a)) => {
                    let n = frame
                        .root
                        .find_mut(id)
                        .context("Animated layer is missing")?;
                    let mut m = n.transform;
                    m[4] = 0.;
                    m[5] = 0.;
                    let r = (Affine::new(m) * Affine::rotate(a)).as_coeffs();
                    n.transform[..4].copy_from_slice(&r[..4]);
                }
                (Channel::LayerScale(id), AnimValue::Vector(s)) => {
                    let n = frame
                        .root
                        .find_mut(id)
                        .context("Animated layer is missing")?;
                    n.transform = (Affine::new(n.transform)
                        * Affine::scale_non_uniform(s[0], s[1]))
                    .as_coeffs();
                }
                (Channel::LayerVisible(id), AnimValue::Bool(v)) => {
                    frame
                        .root
                        .find_mut(id)
                        .context("Animated layer is missing")?
                        .visible = v
                }
                (Channel::GroupOpacity(id), AnimValue::Scalar(v)) => {
                    if let Content::Group { opacity, .. } = &mut frame
                        .root
                        .find_mut(id)
                        .context("Animated group is missing")?
                        .content
                    {
                        *opacity = v as f32;
                    }
                }
                (Channel::FillColor(id), AnimValue::Color(v)) => {
                    if let Content::Path { fill, .. } = &mut frame
                        .root
                        .find_mut(id)
                        .context("Animated shape is missing")?
                        .content
                    {
                        *fill = Some(Paint::Solid(v));
                    }
                }
                _ => {}
            }
        }
        for (id, a) in &mut frame.pose {
            *a = self
                .skeleton
                .bones
                .get(id)
                .context("Pose bone is missing")?
                .clamped(*a);
        }
        for target in self.controls.ik.values().filter(|t| t.enabled) {
            let position = match frame.values.get(&Channel::IkPosition(target.id)) {
                Some(AnimValue::Vector(p)) => *p,
                _ => target.position,
            };
            let solution = self.skeleton.solve_chain_with(
                target.root,
                target.tip,
                point(position),
                &frame.pose,
                ChainSettings {
                    max_stretch: target.max_stretch,
                    iterations: target.iterations,
                    bend: Some(target.bend_positive),
                },
            )?;
            frame.pose = solution.pose;
            frame.scales.extend(solution.scales);
            if solution.error > 0.1 {
                frame.diagnostics.push(format!(
                    "{}: target residual {:.2} px",
                    target.name, solution.error
                ));
            }
        }
        self.motion.simulate(self, &mut frame, time)?;
        for corrective in self.controls.correctives.values().filter(|c| c.enabled) {
            let weight = corrective.weight(&frame.pose);
            if weight == 0. {
                continue;
            }
            let geometry = frame
                .geometries
                .entry(corrective.node)
                .or_insert(node_geometry(self, corrective.node)?.clone());
            for (id, delta) in &corrective.deltas {
                let p = geometry
                    .points
                    .get_mut(id)
                    .context("Corrective point is missing")?;
                p.position[0] += delta[0] * weight;
                p.position[1] += delta[1] * weight;
            }
        }
        self.motion.apply_boils(self, &mut frame, time)?;
        for geometry in frame.geometries.values() {
            geometry.validate()?;
        }
        for mesh in self.controls.meshes.values().filter(|m| m.enabled) {
            let mut mesh = mesh.clone();
            for (id, v) in &mut mesh.vertices {
                if let Some(AnimValue::Vector(offset)) = frame.values.get(&Channel::MeshVertex {
                    mesh: mesh.id,
                    vertex: *id,
                }) {
                    v.offset = *offset;
                }
            }
            mesh.validate_triangles()?;
            frame.meshes.insert(mesh.node, mesh);
        }
        for pin in self.controls.pins.values().filter(|p| p.enabled) {
            let mut pin = pin.clone();
            if let Some(AnimValue::Vector(position)) =
                frame.values.get(&Channel::PinPosition(pin.id))
            {
                pin.position = *position;
            }
            frame.pins.push(pin);
        }
        for (id, switch) in &self.controls.switches {
            let selected = match frame.values.get(&Channel::SwitchChild(*id)) {
                Some(AnimValue::Choice(id)) => *id,
                _ => switch.selected,
            };
            let children = frame
                .root
                .find_mut(*id)
                .context("Switch group is missing")?
                .children_mut()?;
            ensure!(
                selected.is_none_or(|id| children.iter().any(|n| n.id == id)),
                "Switch sample references a missing child"
            );
            for child in children {
                if self.characters.rigs.values().any(|r| r.root == *id) {
                    let visible = match frame.values.get(&Channel::LayerVisible(child.id)) {
                        Some(AnimValue::Bool(v)) => *v,
                        _ => self.root.find(child.id).is_some_and(|n| n.visible),
                    };
                    child.visible = visible && Some(child.id) == selected;
                } else if Some(child.id) != selected {
                    child.visible = false;
                }
            }
        }
        self.artwork.expose(&mut frame.root, time)?;
        self.media.apply_cues(self, &mut frame, time)?;
        self.motion.finish(self, &mut frame, time)?;
        self.tracking.evaluate(self, &mut frame, time)?;
        self.scene.evaluate(self, &mut frame)?;
        frame.finish_texture_meshes(self)?;
        Ok(frame)
    }
}
