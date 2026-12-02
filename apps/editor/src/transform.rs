//! Layer transform math and command planning, independent of pointer/UI state.
use anyhow::{Context, Result, ensure};
use scene_core::kurbo::{Affine, Point, Rect, Shape, Vec2};
use scene_core::*;

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum Space {
    #[default]
    Local,
    World,
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::import;
    fn fixture() -> (Document, Id, Id) {
        let d=import::parse(r##"<svg xmlns="http://www.w3.org/2000/svg" width="640" height="480"><g id="parent" transform="translate(230 150) rotate(28) scale(-1.4 0.8)"><path id="shape" d="M10 10H110V70H10Z" fill="#63d0b9"/><path id="other" d="M140 10H170V40H140Z" fill="#fff"/></g></svg>"##,"Transform test").unwrap();
        let mut ids = [0, 0];
        d.root.visit(0, &mut |n, _| match n.source_id.as_str() {
            "parent" => ids[0] = n.id,
            "shape" => ids[1] = n.id,
            _ => {}
        });
        assert!(ids.iter().all(|id| *id != 0));
        (d, ids[0], ids[1])
    }
    fn snapshot(d: &Document, id: Id, setup: bool, frame: u32) -> Snapshot {
        let f = if setup {
            EvaluatedFrame::base(d, d.root.clone(), d.skeleton.pose.clone())
        } else {
            d.evaluate_frame(FrameTime::frame(frame)).unwrap()
        };
        Snapshot::new(d, &f, id, setup, frame).unwrap()
    }
    fn close(a: Point, b: Point) {
        assert!((a - b).hypot() < 1e-7, "{a:?} != {b:?}");
    }
    #[test]
    fn world_movement_and_camera_unprojection_survive_mirrored_parent() {
        let (mut d, _, id) = fixture();
        d.scene.camera.enabled = true;
        d.scene.camera.position = [25., -10.];
        d.scene.camera.zoom = 1.7;
        d.scene.camera.roll = 0.3;
        let s = snapshot(&d, id, false, 24);
        let start = s.world() * Point::new(50., 30.);
        let screen_start = s.projection * start;
        let screen_end = screen_start + Vec2::new(47., -19.);
        let delta = s.projection.inverse() * screen_end - start;
        let next = s.moved(delta);
        close(
            s.projection * s.parent * next * Point::new(50., 30.),
            screen_end,
        );
        let mut h = History::default();
        let edit = s.plan(&d, next, true, None).unwrap().unwrap();
        h.execute(&mut d, "Move", edit).unwrap();
        let f = d.evaluate_frame(FrameTime::frame(24)).unwrap();
        assert!(near(f.root.world_transform(id).unwrap(), s.parent * next));
        assert!(d.animation.track(&Channel::LayerScale(id)).is_none());
        assert!(d.animation.track(&Channel::LayerRotation(id)).is_none());
    }
    #[test]
    fn setup_rotation_scale_and_custom_pivot_preserve_geometry_and_shear() {
        let (mut d, _, id) = fixture();
        d.root.find_mut(id).unwrap().transform = [1.2, 0.3, 0.4, 0.9, 8., 12.];
        let s = snapshot(&d, id, true, 0);
        let pivot = Point::new(14., 27.);
        let shapes = d.geometries.clone();
        for next in [
            s.rotated(0.6, pivot, Space::Local),
            s.rotated(0.6, pivot, Space::World),
            s.scaled([1.7, 0.6], pivot, Space::Local),
            s.scaled([1.7, 0.6], pivot, Space::World),
        ] {
            close(s.parent * next * pivot, s.world() * pivot);
            let mut candidate = d.clone();
            let mut h = History::default();
            h.execute(
                &mut candidate,
                "Transform",
                s.plan(&d, next, true, None).unwrap().unwrap(),
            )
            .unwrap();
            assert_eq!(candidate.geometries, shapes);
            assert!(candidate.animation.tracks.is_empty());
            h.undo(&mut candidate).unwrap();
            assert!(near(
                Affine::new(candidate.root.find(id).unwrap().transform),
                s.local
            ));
        }
    }
    #[test]
    fn animated_rotation_scale_pivot_are_one_undo_and_keep_rest_data() {
        let (mut d, _, id) = fixture();
        let rest = d.root.clone();
        let mut h = History::default();
        let s = snapshot(&d, id, false, 24);
        let pivot = s.pivot(Pivot::Center);
        h.begin("Scale gesture").unwrap();
        for factor in [1.1, 1.3, 1.8] {
            let next = s.scaled([factor, 0.7], pivot, Space::Local);
            let edit = s.plan(&d, next, true, None).unwrap().unwrap();
            h.execute(&mut d, "Scale", edit).unwrap();
        }
        h.commit();
        assert_eq!(h.undo_len(), 1);
        assert_eq!(d.root, rest);
        let f = d.evaluate_frame(FrameTime::frame(24)).unwrap();
        close(
            f.root.world_transform(id).unwrap() * pivot,
            s.world() * pivot,
        );
        assert!(
            matches!(f.values[&Channel::LayerScale(id)],AnimValue::Vector([x,y]) if (x-1.8).abs()<1e-8&&(y-0.7).abs()<1e-8)
        );
        assert!(d.animation.track(&Channel::LayerPosition(id)).is_some());
        assert!(d.animation.track(&Channel::LayerRotation(id)).is_none());
        h.undo(&mut d).unwrap();
        assert!(d.animation.tracks.is_empty());
        assert!(!h.is_dirty());
        h.redo(&mut d).unwrap();
        assert_eq!(d.root, rest);
    }
    #[test]
    fn auto_key_off_and_parent_locks_reject_before_partial_changes() {
        let (mut d, parent, id) = fixture();
        let mut h = History::default();
        h.execute(
            &mut d,
            "Position key",
            Edit::SetAnimationKey {
                target: Channel::LayerPosition(id),
                frame: 24,
                value: AnimValue::Vector([0., 0.]),
                interpolation: Interpolation::Linear,
            },
        )
        .unwrap();
        let s = snapshot(&d, id, false, 24);
        let before = d.clone();
        assert!(
            s.plan(
                &d,
                s.rotated(0.5, s.pivot(Pivot::Center), Space::Local),
                false,
                Some(0.5)
            )
            .is_err()
        );
        assert_eq!(d, before);
        d.root.find_mut(parent).unwrap().locked = true;
        let locked = d.clone();
        let s = snapshot(&d, id, true, 24);
        assert!(s.plan(&d, s.moved(Vec2::new(10., 0.)), true, None).is_err());
        assert_eq!(d, locked);
    }
    #[test]
    fn unchanged_and_cancelled_gestures_leave_no_keys_or_undo_entry() {
        let (mut d, _, id) = fixture();
        let s = snapshot(&d, id, false, 24);
        let mut h = History::default();
        assert!(s.plan(&d, s.local, true, None).unwrap().is_none());
        h.begin("Move").unwrap();
        let edit = s
            .plan(&d, s.moved(Vec2::new(30., 0.)), true, None)
            .unwrap()
            .unwrap();
        h.execute(&mut d, "Move", edit).unwrap();
        let back = s.plan(&d, s.local, true, None).unwrap().unwrap();
        h.execute(&mut d, "Move", back).unwrap();
        assert!(s.unchanged(&d));
        h.cancel(&mut d).unwrap();
        assert!(!h.is_dirty());
        assert!(d.animation.tracks.is_empty());
        assert_eq!(h.undo_len(), 0);
    }
    #[test]
    fn full_turn_is_preserved_and_world_shear_is_rejected() {
        let (mut d, _, id) = fixture();
        let s = snapshot(&d, id, false, 24);
        let mut h = History::default();
        let turn = std::f64::consts::TAU;
        let edit = s
            .plan(
                &d,
                s.rotated(turn, Point::ZERO, Space::Local),
                true,
                Some(turn),
            )
            .unwrap()
            .unwrap();
        h.execute(&mut d, "Turn", edit).unwrap();
        assert_eq!(
            d.evaluate_frame(FrameTime::frame(24)).unwrap().values[&Channel::LayerRotation(id)],
            AnimValue::Angle(turn)
        );
        assert!(!s.unchanged(&d));
        let s = snapshot(&d, id, false, 24);
        assert!(
            s.plan(&d, s.rotated(0.4, Point::ZERO, Space::World), true, None)
                .is_err()
        );
        assert!(
            s.plan(
                &d,
                s.scaled([1.4, 1.4], Point::ZERO, Space::World),
                true,
                None
            )
            .is_ok()
        );
    }
    #[test]
    fn group_bounds_follow_visibility_and_bound_artwork_requires_setup() {
        let (mut d, parent, id) = fixture();
        let wide = snapshot(&d, parent, true, 0).bounds;
        let other = d.root.find(parent).unwrap().children().unwrap()[1].id;
        d.root.find_mut(other).unwrap().visible = false;
        assert!(snapshot(&d, parent, true, 0).bounds.width() < wide.width());
        let bone = d.ids.next;
        let mut h = History::default();
        h.execute(
            &mut d,
            "Bone",
            Edit::CreateBone {
                parent: None,
                head: [0., 0.],
                tip: [100., 0.],
                name: "Bone".into(),
            },
        )
        .unwrap();
        h.execute(
            &mut d,
            "Bind",
            Edit::SetSkinBinding {
                node: id,
                binding: Some(Binding::Rigid(bone)),
            },
        )
        .unwrap();
        assert!(snapshot(&d, id, false, 0).edit_reason(&d).is_some());
        assert!(snapshot(&d, parent, false, 0).edit_reason(&d).is_some());
        assert!(snapshot(&d, parent, true, 0).edit_reason(&d).is_none());
    }
}
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum Pivot {
    #[default]
    Center,
    Origin,
    Custom(Point),
}
#[derive(Clone, Debug)]
pub struct Snapshot {
    pub node: Id,
    pub local: Affine,
    pub rest: Affine,
    pub parent: Affine,
    pub projection: Affine,
    pub bounds: Rect,
    pub rotation: f64,
    pub scale: [f64; 2],
    pub setup: bool,
    pub frame: u32,
    driven: bool,
}
pub fn linear(m: Affine) -> Affine {
    let mut m = m.as_coeffs();
    m[4] = 0.;
    m[5] = 0.;
    Affine::new(m)
}
pub fn vector(m: Affine, v: Vec2) -> Vec2 {
    (linear(m) * v.to_point()).to_vec2()
}
pub fn near(a: Affine, b: Affine) -> bool {
    a.as_coeffs()
        .iter()
        .zip(b.as_coeffs())
        .all(|(a, b)| (a - b).abs() <= 1e-8 * (1. + a.abs().max(b.abs())))
}
pub fn snap(value: f64, step: f64) -> f64 {
    (value / step).round() * step
}
pub fn local_bounds(doc: &Document, frame: &EvaluatedFrame, id: Id, setup: bool) -> Result<Rect> {
    if let Some(mesh) = frame.scene.spatial.as_ref().and_then(|s| s.meshes.get(&id)) {
        return Ok(mesh.vertices.iter().fold(
            Rect::new(
                f64::INFINITY,
                f64::INFINITY,
                f64::NEG_INFINITY,
                f64::NEG_INFINITY,
            ),
            |r, p| {
                Rect::new(
                    r.x0.min(p[0]),
                    r.y0.min(p[1]),
                    r.x1.max(p[0]),
                    r.y1.max(p[1]),
                )
            },
        ));
    }

    let node = frame.root.find(id).context("Select a layer first")?;
    let inverse = frame.root.world_transform(id)?.inverse();
    let mut effects = false;
    node.visit(0, &mut |n, _| {
        effects |= doc.artwork.filters.contains_key(&n.id)
            || doc
                .artwork
                .effects
                .get(&n.id)
                .and_then(|e| e.mask.as_ref())
                .is_some_and(|m| m.mode == scene_core::MaskMode::Luminance)
    });
    if effects {
        let mut ops = crate::render::unprojected_part(doc, frame, id, setup)?;
        crate::render::project_ops(&mut ops, inverse);
        return crate::effect_render::bounds(&ops);
    }
    fn visit(
        doc: &Document,
        frame: &EvaluatedFrame,
        node: &Node,
        inverse: Affine,
        setup: bool,
        result: &mut Option<Rect>,
    ) -> Result<()> {
        if !node.visible {
            return Ok(());
        }
        let bounds = match &node.content {
            Content::Group {
                opacity, children, ..
            } => {
                if *opacity > 0. {
                    for child in children {
                        visit(doc, frame, child, inverse, setup, result)?;
                    }
                }
                None
            }
            Content::Path { geometry, .. } => {
                let path = if setup {
                    frame.root.world_transform(node.id)? * doc.geometry(*geometry)?.path()?
                } else {
                    frame.vector_path(doc, node.id)?
                };
                Some((inverse * path).bounding_box())
            }
            Content::Raster {
                surface: scene_core::RasterSurface { width, height, .. },
            }
            | Content::Image { width, height, .. } => {
                if !setup
                    && let Some(mesh) = frame.meshes.get(&node.id).filter(|m| m.texture.is_some())
                {
                    for v in mesh.vertices.values() {
                        let p = inverse
                            * frame.root.world_transform(node.id)?
                            * (scene_core::point(v.rest)
                                + kurbo::Vec2::new(v.offset[0], v.offset[1]));
                        *result = Some(result.map_or(Rect::from_points(p, p), |r| r.union_pt(p)));
                    }
                    return Ok(());
                }
                if !setup && let Some(quad) = frame.quads.get(&node.id) {
                    let world = inverse * frame.root.world_transform(node.id)?;
                    let pts = quad.source.corners.map(|p| world * point(p));
                    let mut bounds = Rect::new(pts[0].x, pts[0].y, pts[0].x, pts[0].y);
                    for p in pts {
                        bounds = bounds.union_pt(p);
                    }
                    *result = Some(result.map_or(bounds, |r| r.union(bounds)));
                    return Ok(());
                }
                let bounds = Rect::new(0., 0., *width as f64, *height as f64);
                Some(
                    (inverse * frame.root.world_transform(node.id)? * bounds.to_path(0.1))
                        .bounding_box(),
                )
            }
        };
        if let Some(bounds) = bounds {
            *result = Some(result.map_or(bounds, |r| r.union(bounds)));
        }
        Ok(())
    }
    let mut result = None;
    visit(doc, frame, node, inverse, setup, &mut result)?;
    let r = result.context("This layer has no visible artwork")?;
    // Keep handles usable for horizontal/vertical paths and tiny artwork.
    Ok(Rect::from_center_size(
        r.center(),
        (r.width().max(1.), r.height().max(1.)),
    ))
}
impl Snapshot {
    pub fn unchanged(&self, doc: &Document) -> bool {
        if self.setup {
            return doc
                .root
                .find(self.node)
                .is_some_and(|n| near(Affine::new(n.transform), self.local));
        }
        doc.evaluate_frame(FrameTime::frame(self.frame))
            .ok()
            .is_some_and(|f| {
                let rotation = match f.values.get(&Channel::LayerRotation(self.node)) {
                    Some(AnimValue::Angle(v)) => *v,
                    _ => 0.,
                };
                (rotation - self.rotation).abs() < 1e-8
                    && f.root
                        .find(self.node)
                        .is_some_and(|n| near(Affine::new(n.transform), self.local))
            })
    }
    pub fn new(
        doc: &Document,
        evaluated: &EvaluatedFrame,
        node: Id,
        setup: bool,
        frame: u32,
    ) -> Result<Self> {
        let rest = Affine::new(
            doc.root
                .find(node)
                .context("Layer no longer exists")?
                .transform,
        );
        let local = Affine::new(
            evaluated
                .root
                .find(node)
                .context("Layer is not exposed at this frame")?
                .transform,
        );
        let parent = doc
            .parent_of(node)
            .map_or(Ok(Affine::IDENTITY), |(id, _)| {
                evaluated.root.world_transform(id)
            })?;
        let rotation = match evaluated.values.get(&Channel::LayerRotation(node)) {
            Some(AnimValue::Angle(v)) => *v,
            _ => 0.,
        };
        let scale = match evaluated.values.get(&Channel::LayerScale(node)) {
            Some(AnimValue::Vector(v)) => *v,
            _ => [1., 1.],
        };
        let mut expected =
            rest * Affine::rotate(rotation) * Affine::scale_non_uniform(scale[0], scale[1]);
        if let Some(AnimValue::Vector(p)) = evaluated.values.get(&Channel::LayerPosition(node)) {
            let mut m = expected.as_coeffs();
            m[4] = p[0];
            m[5] = p[1];
            expected = Affine::new(m);
        }
        Ok(Self {
            node,
            rest,
            local,
            parent,
            projection: evaluated.projection(doc, node)?,
            bounds: local_bounds(doc, evaluated, node, setup)?,
            rotation,
            scale,
            setup,
            frame,
            driven: !near(expected, local),
        })
    }
    pub fn pivot(&self, pivot: Pivot) -> Point {
        match pivot {
            Pivot::Center => self.bounds.center(),
            Pivot::Origin => Point::ZERO,
            Pivot::Custom(p) => p,
        }
    }
    pub fn world(&self) -> Affine {
        self.parent * self.local
    }
    pub fn edit_reason(&self, doc: &Document) -> Option<String> {
        if self.node == doc.root.id {
            return Some("Choose an artwork layer or group.".into());
        }
        if doc.effective_locked(self.node) {
            return Some("Unlock this layer and its parents to transform it.".into());
        }
        if !doc.effective_visible(self.node) {
            return Some("Show this layer and its parents to transform it.".into());
        }
        if !self.setup {
            let node = doc.root.find(self.node)?;
            let mut bound = false;
            node.visit(0, &mut |n, _| {
                bound |= doc.skeleton.bindings.contains_key(&n.id)
            });
            if bound {
                return Some("Bone-bound artwork: use Setup for layer transforms, or pose the rig in Animate.".into());
            }
            if self.driven {
                return Some("This transform is driven by a procedural control. Edit or disable that control first.".into());
            }
            if doc.controls.clips.values().any(|clip| clip.enabled && self.frame >= clip.start && self.frame < clip.end && doc.controls.actions.get(&clip.action).is_some_and(|a| a.tracks.values().any(|t| matches!(t.target,Channel::LayerPosition(id)|Channel::LayerRotation(id)|Channel::LayerScale(id) if id==self.node)))) {
                return Some("An active action drives this transform. Edit the action or disable its clip first.".into());
            }
        }
        None
    }
    pub fn moved(&self, world_delta: Vec2) -> Affine {
        let delta = vector(linear(self.parent).inverse(), world_delta);
        Affine::translate(delta) * self.local
    }
    pub fn around(&self, next_linear: Affine, pivot: Point) -> Affine {
        let fixed = self.local * pivot;
        let delta = fixed - next_linear * pivot;
        Affine::translate(delta) * next_linear
    }
    pub fn rotated(&self, angle: f64, pivot: Point, space: Space) -> Affine {
        let next = if space == Space::World {
            linear(self.parent).inverse()
                * Affine::rotate(angle)
                * linear(self.parent)
                * linear(self.local)
        } else if self.setup {
            Affine::rotate(angle) * linear(self.local)
        } else {
            linear(self.rest)
                * Affine::rotate(self.rotation + angle)
                * Affine::scale_non_uniform(self.scale[0], self.scale[1])
        };
        self.around(next, pivot)
    }
    pub fn scaled(&self, factors: [f64; 2], pivot: Point, space: Space) -> Affine {
        let scale = Affine::scale_non_uniform(factors[0], factors[1]);
        let next = if space == Space::World {
            linear(self.parent).inverse() * scale * linear(self.parent) * linear(self.local)
        } else {
            linear(self.local) * scale
        };
        self.around(next, pivot)
    }
    pub fn key_values(
        &self,
        next: Affine,
        rotation_reference: f64,
    ) -> Result<[(Channel, AnimValue); 3]> {
        let delta = linear(self.rest).inverse() * linear(next);
        let m = delta.as_coeffs();
        let sx = m[0].hypot(m[1]);
        let sy = delta.determinant() / sx;
        ensure!(
            sx.is_finite()
                && sy.is_finite()
                && (0.001..=1000.).contains(&sx)
                && (0.001..=1000.).contains(&sy),
            "Scale must stay between 0.1% and 100000%; mirroring remains in the rest artwork."
        );
        let angle = m[1].atan2(m[0]);
        ensure!(
            near(
                delta,
                Affine::rotate(angle) * Affine::scale_non_uniform(sx, sy)
            ),
            "This world transform would introduce animated shear. Use Local axes or uniform scale."
        );
        // Keep the nearest unwrapped angle, including multiple revolutions.
        let angle = rotation_reference
            + (angle - rotation_reference + std::f64::consts::PI).rem_euclid(std::f64::consts::TAU)
            - std::f64::consts::PI;
        let m = next.as_coeffs();
        Ok([
            (
                Channel::LayerPosition(self.node),
                AnimValue::Vector([m[4], m[5]]),
            ),
            (Channel::LayerRotation(self.node), AnimValue::Angle(angle)),
            (Channel::LayerScale(self.node), AnimValue::Vector([sx, sy])),
        ])
    }
    pub fn plan(
        &self,
        doc: &Document,
        next: Affine,
        auto_key: bool,
        rotation_hint: Option<f64>,
    ) -> Result<Option<Edit>> {
        if let Some(reason) = self.edit_reason(doc) {
            anyhow::bail!(reason);
        }
        if self.setup {
            return Ok((!near(
                Affine::new(doc.root.find(self.node).context("Layer missing")?.transform),
                next,
            ))
            .then_some(Edit::SetTransform {
                node: self.node,
                transform: next.as_coeffs(),
            }));
        }
        let current = doc.evaluate_frame(FrameTime::frame(self.frame))?;
        let rotation = match current.values.get(&Channel::LayerRotation(self.node)) {
            Some(AnimValue::Angle(v)) => *v,
            _ => 0.,
        };
        let before = self.key_values(
            Affine::new(
                current
                    .root
                    .find(self.node)
                    .context("Layer missing")?
                    .transform,
            ),
            rotation,
        )?;
        let after = self.key_values(next, rotation_hint.unwrap_or(rotation))?;
        let mut edits = Vec::new();
        for ((_, old), (target, value)) in before.into_iter().zip(after) {
            let same = match (&old, &value) {
                (AnimValue::Vector(a), AnimValue::Vector(b)) => {
                    a.iter().zip(b).all(|(a, b)| (a - b).abs() < 1e-8)
                }
                (AnimValue::Angle(a), AnimValue::Angle(b)) => (a - b).abs() < 1e-8,
                _ => false,
            };
            if same {
                continue;
            }
            ensure!(
                auto_key
                    || doc
                        .animation
                        .track(&target)
                        .is_some_and(|t| t.keys.iter().any(|k| k.frame == self.frame)),
                "Insert transform keys at this frame or enable Auto-key. The gesture was not applied."
            );
            let interpolation = doc
                .animation
                .track(&target)
                .and_then(|t| t.keys.iter().find(|k| k.frame == self.frame))
                .map_or(Interpolation::Smooth, |k| k.interpolation);
            edits.push(Edit::SetAnimationKey {
                target,
                frame: self.frame,
                value,
                interpolation,
            });
        }
        Ok((!edits.is_empty()).then_some(Edit::Batch(edits)))
    }
}
