use super::*;
use kurbo::{Point, Vec2};
const HZ: u32 = 120;
#[derive(Clone, Debug)]
struct Spring {
    angle: f64,
    velocity: f64,
    parent: f64,
    parent_velocity: f64,
}
#[derive(Clone, Debug)]
struct Mass {
    position: Point,
    velocity: Vec2,
}
fn desired(doc: &Document, time: FrameTime) -> Result<BonePose> {
    let values = doc.sample_channel_values(time)?;
    let mut pose = if doc.animation.tracks.is_empty() && !doc.skeleton.keys.is_empty() {
        doc.skeleton.sample(time.as_f64())
    } else {
        doc.skeleton.pose.clone()
    };
    for r in doc.motion.rigs.values().filter(|r| r.enabled) {
        let child = match values.get(&Channel::RigVariant(r.id)) {
            Some(AnimValue::Choice(c)) => *c,
            _ => r.selected,
        };
        if let Some(v) = r.variants.iter().find(|v| Some(v.child) == child) {
            pose.extend(v.pose.clone());
        }
    }
    for (target, value) in values {
        if let (Channel::BoneAngle(id), AnimValue::Angle(a)) = (target, value) {
            pose.insert(id, doc.skeleton.bones[&id].clamped(a));
        }
    }
    Ok(pose)
}
fn parent_angle(doc: &Document, id: Id, pose: &BonePose) -> f64 {
    let mut angle = 0.;
    let mut current = doc.skeleton.bones[&id].parent;
    while let Some(id) = current {
        let b = &doc.skeleton.bones[&id];
        angle += b.angle + pose.get(&id).copied().unwrap_or(0.);
        current = b.parent;
    }
    angle
}
impl Motion {
    pub fn simulate(
        &self,
        doc: &Document,
        frame: &mut EvaluatedFrame,
        time: FrameTime,
    ) -> Result<()> {
        let dynamics: Vec<_> = self.dynamics.values().filter(|d| d.enabled).collect();
        let bodies: Vec<_> = self.bodies.values().filter(|d| d.enabled).collect();
        if dynamics.is_empty() && bodies.is_empty() {
            return Ok(());
        }
        let shot = &doc.animation.shot;
        let ticks = (time.numerator as i128 - shot.start as i128 * time.denominator as i128).max(0)
            * shot.fps_den as i128
            * HZ as i128;
        let denominator = time.denominator as i128 * shot.fps_num as i128;
        let steps = (ticks / denominator) as usize;
        let fraction = (ticks % denominator) as f64 / denominator as f64;
        ensure!(
            steps <= 7200,
            "Procedural simulation supports 60 seconds from shot In; bake or shorten the shot"
        );
        let start = desired(doc, FrameTime::frame(shot.start))?;
        let mut springs: Vec<_> = dynamics
            .iter()
            .map(|d| Spring {
                angle: start.get(&d.bone).copied().unwrap_or(0.),
                velocity: 0.,
                parent: parent_angle(doc, d.bone, &start),
                parent_velocity: 0.,
            })
            .collect();
        let mut masses: Vec<_> = bodies
            .iter()
            .map(|b| {
                let m = doc.root.find(b.node).unwrap().transform;
                Mass {
                    position: Point::new(m[4], m[5]),
                    velocity: Vec2::new(b.velocity[0], b.velocity[1]),
                }
            })
            .collect();
        let dt = 1. / HZ as f64;
        let (mut last_springs, mut last_masses) = (springs.clone(), masses.clone());
        for step in 1..=steps + usize::from(fraction > 0.) {
            if step == steps + 1 {
                last_springs = springs.clone();
                last_masses = masses.clone();
            }
            let pose = if dynamics.is_empty() {
                BonePose::new()
            } else {
                desired(
                    doc,
                    FrameTime::new(
                        shot.start as i64 * HZ as i64 * shot.fps_den as i64
                            + step as i64 * shot.fps_num as i64,
                        HZ * shot.fps_den,
                    )?,
                )?
            };
            for (s, d) in springs.iter_mut().zip(&dynamics) {
                let parent = parent_angle(doc, d.bone, &pose);
                let parent_velocity = (parent - s.parent) / dt;
                let acceleration = (parent_velocity - s.parent_velocity) / dt;
                let goal = pose.get(&d.bone).copied().unwrap_or(0.);
                let torque = d.stiffness * (goal - s.angle)
                    - d.damping * s.velocity
                    - d.inertia * acceleration
                    + d.gravity * (parent + doc.skeleton.bones[&d.bone].angle + s.angle).cos();
                s.velocity = (s.velocity + torque * dt).clamp(-50., 50.);
                let angle = s.angle + s.velocity * dt;
                s.angle = doc.skeleton.bones[&d.bone].clamped(angle);
                if s.angle != angle {
                    s.velocity = 0.;
                }
                s.parent = parent;
                s.parent_velocity = parent_velocity;
            }
            for (s, b) in masses.iter_mut().zip(&bodies) {
                s.velocity += Vec2::new(b.gravity[0] + b.wind[0], b.gravity[1] + b.wind[1]) * dt;
                s.velocity *= (-b.drag * dt).exp();
                s.position += s.velocity * dt;
                if let Some(floor) = b.floor
                    && s.position.y + b.radius > floor
                {
                    s.position.y = floor - b.radius;
                    if s.velocity.y > 0. {
                        s.velocity.y = -s.velocity.y * b.bounce;
                        if s.velocity.y.abs() < 0.1 {
                            s.velocity.y = 0.;
                        }
                    }
                }
                ensure!(
                    s.position.x.is_finite()
                        && s.position.y.is_finite()
                        && s.position.x.abs() <= 1e6
                        && s.position.y.abs() <= 1e6,
                    "Physics escaped its coordinate bounds"
                );
            }
        }
        for (i, d) in dynamics.iter().enumerate() {
            let angle = if fraction > 0. {
                last_springs[i].angle + (springs[i].angle - last_springs[i].angle) * fraction
            } else {
                springs[i].angle
            };
            frame.pose.insert(d.bone, angle);
        }
        for (i, b) in bodies.iter().enumerate() {
            let p = if fraction > 0. {
                last_masses[i].position.lerp(masses[i].position, fraction)
            } else {
                masses[i].position
            };
            let node = frame
                .root
                .find_mut(b.node)
                .context("Physics layer missing")?;
            node.transform[4] = p.x;
            node.transform[5] = p.y;
        }
        Ok(())
    }
    pub fn particles_at(
        &self,
        doc: &Document,
        time: FrameTime,
    ) -> Result<BTreeMap<Id, Vec<ParticleSample>>> {
        let mut output: BTreeMap<Id, Vec<ParticleSample>> = BTreeMap::new();
        let fps = doc.animation.shot.fps();
        for e in self.emitters.values().filter(|e| e.enabled) {
            let seconds = (time.as_f64() - e.start as f64) / fps;
            if seconds < 0. {
                continue;
            }
            let duration = (e.end - e.start) as f64 / fps;
            let last = ((seconds.min(duration) * e.rate as f64).floor() as i64)
                .min((duration * e.rate as f64).ceil() as i64 - 1);
            let first = (((seconds - e.life).max(0.) * e.rate as f64).floor() as i64).max(0);
            if first > last {
                continue;
            }
            ensure!(last - first < 513, "Particle live-count bound exceeded");
            for index in first..=last {
                let age = seconds - index as f64 / e.rate as f64;
                if age < 0. || age >= e.life {
                    continue;
                }
                let seed = e.seed;
                let hash = |n| noise(seed, index as u64 * 8 + n);
                let angle = (hash(0) - 0.5) * e.cone;
                let speed = 0.8 + hash(1) * 0.4;
                let (vx, vy) = (e.velocity[0] * speed, e.velocity[1] * speed);
                let velocity = Vec2::new(
                    vx * angle.cos() - vy * angle.sin(),
                    vx * angle.sin() + vy * angle.cos(),
                );
                let acceleration = Vec2::new(e.gravity[0] + e.wind[0], e.gravity[1] + e.wind[1]);
                let displacement = if e.drag < 1e-9 {
                    velocity * age + acceleration * (age * age * 0.5)
                } else {
                    let terminal = acceleration / e.drag;
                    (velocity - terminal) * ((1. - (-e.drag * age).exp()) / e.drag) + terminal * age
                };
                let p = Point::new(
                    e.origin[0] + (hash(2) - 0.5) * e.spread[0],
                    e.origin[1] + (hash(3) - 0.5) * e.spread[1],
                ) + displacement;
                let mut color = e.color;
                color[3] *= (1. - age / e.life) as f32;
                output.entry(e.group).or_default().push(ParticleSample {
                    index: index as u32,
                    center: [p.x, p.y],
                    radius: e.radius * (0.75 + hash(4) * 0.5),
                    color,
                });
            }
        }
        Ok(output)
    }
}
pub fn boil_offsets(
    geometry: &Geometry,
    boil: &LineBoil,
    time: FrameTime,
) -> BTreeMap<Id, [f64; 2]> {
    let mut owners: BTreeMap<Id, Id> = geometry.points.keys().map(|id| (*id, *id)).collect();
    for contour in &geometry.contours {
        let mut from = contour.start;
        for segment in &contour.segments {
            match segment.kind {
                SegmentKind::Line { to } => from = to,
                SegmentKind::Cubic {
                    handle1,
                    handle2,
                    to,
                } => {
                    owners.insert(handle1, from);
                    owners.insert(handle2, to);
                    from = to;
                }
                SegmentKind::Close => {}
            }
        }
    }
    let anchors: BTreeMap<_, _> = geometry
        .points
        .iter()
        .filter(|(_, p)| p.role == PointRole::Anchor)
        .enumerate()
        .map(|(i, (id, _))| (*id, i as u64))
        .collect();
    let tick = (time.as_f64() / boil.hold as f64).floor() as i64 as u64;
    owners
        .into_iter()
        .map(|(id, anchor)| {
            let seed = boil.seed ^ anchors[&anchor].wrapping_mul(0x9e3779b97f4a7c15);
            (
                id,
                [
                    (noise(seed, tick.wrapping_mul(2)) * 2. - 1.) * boil.amplitude,
                    (noise(seed, tick.wrapping_mul(2).wrapping_add(1)) * 2. - 1.) * boil.amplitude,
                ],
            )
        })
        .collect()
}
