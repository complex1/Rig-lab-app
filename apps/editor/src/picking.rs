use anyhow::Result;
use scene_core::kurbo::{Affine, BezPath, ParamCurveNearest, Point, Shape};
use scene_core::*;

pub fn shape_path_scene(
    doc: &Document,
    root: &Node,
    node: &Node,
    pose: Pose,
    bone_pose: &BonePose,
    setup: bool,
) -> Result<BezPath> {
    let Content::Path {
        geometry, bound, ..
    } = node.content
    else {
        anyhow::bail!("Not a vector shape");
    };
    let path = doc.geometry(geometry)?.path()?;
    let world = root.world_transform(node.id)?;
    if !setup && let Some(binding) = doc.skeleton.bindings.get(&node.id) {
        return Skin {
            geometry: doc.geometry(geometry)?,
            binding,
            world,
            matrices: &doc.scene_skin_matrices(root, bone_pose)?,
        }
        .path();
    }
    Ok(if bound && !setup {
        doc.rig.evaluated_path(&path, world, pose)
    } else {
        world * path
    })
}

#[cfg(test)]
pub fn hit(
    doc: &Document,
    point: Point,
    pose: Pose,
    setup: bool,
    tolerance: f64,
) -> Result<Option<NodeId>> {
    hit_pose(doc, point, pose, &doc.skeleton.pose, setup, tolerance)
}
#[cfg(test)]
pub fn hit_pose(
    doc: &Document,
    point: Point,
    pose: Pose,
    bone_pose: &BonePose,
    setup: bool,
    tolerance: f64,
) -> Result<Option<NodeId>> {
    let _ = pose;
    let frame = EvaluatedFrame::base(doc, doc.root.clone(), bone_pose.clone());
    hit_scene(doc, &frame, point, tolerance, setup)
}
pub fn hit_frame(
    doc: &Document,
    frame: &EvaluatedFrame,
    point: Point,
    tolerance: f64,
) -> Result<Option<NodeId>> {
    hit_scene(doc, frame, point, tolerance, false)
}
pub fn hit_scene(
    doc: &Document,
    frame: &EvaluatedFrame,
    p: Point,
    tolerance: f64,
    setup: bool,
) -> Result<Option<NodeId>> {
    fn visit(
        doc: &Document,
        frame: &EvaluatedFrame,
        node: &Node,
        parent: Affine,
        p: Point,
        tolerance: f64,
        setup: bool,
    ) -> Result<Option<NodeId>> {
        if !node.visible {
            return Ok(None);
        }
        let world = parent * Affine::new(node.transform);
        if !doc.effect_stack(frame, node.id)?.is_empty() {
            return Ok(
                (crate::render::filtered_alpha(doc, frame, node.id, p, setup)? > 0)
                    .then_some(node.id),
            );
        }
        match &node.content {
            Content::Group {
                opacity,
                clip,
                children: _,
            } => {
                if *opacity <= 0. {
                    return Ok(None);
                }
                if let Some(geometry) = clip
                    && (world * doc.geometry(*geometry)?.path()?).winding(p) == 0
                {
                    return Ok(None);
                }
                let mask = doc
                    .artwork
                    .effects
                    .get(&node.id)
                    .and_then(|e| e.mask.as_ref());
                if let Some(mask) = mask {
                    let alpha = crate::render::mask_value(doc, frame, mask, p, setup)?;
                    if (!mask.inverted && alpha == 0) || (mask.inverted && alpha == 255) {
                        return Ok(None);
                    }
                }
                if !setup && let Some(particles) = frame.particles.get(&node.id) {
                    let local = world.inverse() * p;
                    if particles.iter().any(|s| {
                        (local - scene_core::point(s.center)).hypot() <= s.radius && s.color[3] > 0.
                    }) {
                        return Ok(Some(node.id));
                    }
                }
                let ordered = frame.ordered_children(doc, node)?;
                for child in ordered.into_iter().rev() {
                    if mask.is_some_and(|m| m.source == child.id) {
                        continue;
                    }
                    let projection = if node.id == doc.root.id {
                        frame.projection(doc, child.id)?
                    } else {
                        Affine::IDENTITY
                    };
                    let scene_point = projection.inverse() * p;
                    let scene_tolerance = tolerance / projection.determinant().abs().sqrt();
                    if let Some(id) = visit(
                        doc,
                        frame,
                        child,
                        world,
                        scene_point,
                        scene_tolerance,
                        setup,
                    )? {
                        return Ok(Some(id));
                    }
                }
            }
            Content::Path {
                geometry,
                fill,
                outline,
                even_odd,
                ..
            } => {
                let source = if setup {
                    doc.geometry(*geometry)?
                } else {
                    frame.geometry(doc, node.id)?
                };
                let path = if setup {
                    world * source.path()?
                } else {
                    frame.vector_path(doc, node.id)?
                };
                let winding = path.winding(p);
                if fill.is_some()
                    && if *even_odd {
                        winding.abs() % 2 == 1
                    } else {
                        winding != 0
                    }
                {
                    return Ok(Some(node.id));
                }
                if let Some(outline) = outline {
                    let expanded = kurbo::stroke(
                        source.path()?.iter(),
                        &crate::render::stroke(outline),
                        &Default::default(),
                        0.15,
                    );
                    let outline = if setup {
                        world * expanded
                    } else {
                        frame.stroke_path(doc, node.id, &crate::render::stroke(outline))?
                    };
                    if outline.winding(p) != 0
                        || outline
                            .segments()
                            .any(|s| s.nearest(p, 0.1).distance_sq <= tolerance * tolerance)
                    {
                        return Ok(Some(node.id));
                    }
                }
            }
            Content::Raster { surface } => {
                let mut local = world.inverse() * p;
                if !setup
                    && let Some(mesh) = frame.meshes.get(&node.id).filter(|m| m.texture.is_some())
                {
                    let Some(source) = mesh.texture_source(local) else {
                        return Ok(None);
                    };
                    local = source;
                } else if !setup && let Some(quad) = frame.quads.get(&node.id) {
                    let Ok(uv) = quad.map.unproject(local) else {
                        return Ok(None);
                    };
                    local = kurbo::Point::new(
                        uv.x * surface.width as f64,
                        uv.y * surface.height as f64,
                    );
                }
                if local.x >= 0.
                    && local.y >= 0.
                    && local.x < surface.width as f64
                    && local.y < surface.height as f64
                    && surface.pixel(local.x.floor() as u16, local.y.floor() as u16)[3] > 0
                {
                    return Ok(Some(node.id));
                }
            }
            Content::Image { width, height, .. } => {
                let local = world.inverse() * p;
                if !setup
                    && let Some(mesh) = frame.meshes.get(&node.id).filter(|m| m.texture.is_some())
                {
                    let Some(source) = mesh.texture_source(local) else {
                        return Ok(None);
                    };
                    return Ok((crate::render::texture_alpha(doc, node.id, source)? > 0)
                        .then_some(node.id));
                }
                if !setup && let Some(quad) = frame.quads.get(&node.id) {
                    let Ok(uv) = quad.map.unproject(local) else {
                        return Ok(None);
                    };
                    return Ok(((0. ..=1.).contains(&uv.x) && (0. ..=1.).contains(&uv.y))
                        .then_some(node.id));
                }
                if (0. ..=*width as f64).contains(&local.x)
                    && (0. ..=*height as f64).contains(&local.y)
                {
                    return Ok(Some(node.id));
                }
            }
        }
        Ok(None)
    }
    if frame.scene.camera.enabled && !(0. ..=doc.width as f64).contains(&p.x) {
        return Ok(None);
    }
    if frame.scene.camera.enabled && !(0. ..=doc.height as f64).contains(&p.y) {
        return Ok(None);
    }
    if frame.spatial_active() {
        let x = p.x.floor() as i32;
        let y = p.y.floor() as i32;
        if x < 0 || y < 0 || x >= doc.width as i32 || y >= doc.height as i32 {
            return Ok(None);
        }
        let surface = crate::spatial_render::geometry_buffer(doc, frame, setup, true)?;
        let owner = surface.owners[y as usize * doc.width as usize + x as usize];
        if owner == 0 {
            return Ok(None);
        }
        if frame
            .scene
            .spatial
            .as_ref()
            .is_some_and(|s| s.meshes.contains_key(&owner))
        {
            return Ok(Some(owner));
        }
        let Ok(local) = frame.unprojected_point(doc, owner, p) else {
            return Ok(None);
        };
        return visit(
            doc,
            frame,
            frame.root.find(owner).unwrap(),
            Affine::new(frame.root.transform),
            local,
            tolerance,
            setup,
        );
    }
    visit(
        doc,
        frame,
        &frame.root,
        Affine::IDENTITY,
        p,
        tolerance,
        setup,
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::import;
    #[test]
    fn compound_holes_and_clip_regions_are_not_selected() {
        let doc = import::parse(import::FIDELITY, "Picking").unwrap();
        assert!(
            hit(&doc, Point::new(455., 390.), Pose::default(), true, 1.)
                .unwrap()
                .is_none()
        );
        let outer = hit(&doc, Point::new(370., 340.), Pose::default(), true, 1.)
            .unwrap()
            .unwrap();
        assert_eq!(doc.root.find(outer).unwrap().source_id, "compound-hole");
        assert!(
            hit(&doc, Point::new(640., 65.), Pose::default(), true, 1.)
                .unwrap()
                .is_none()
        );
        assert!(
            hit(&doc, Point::new(750., 160.), Pose::default(), true, 1.)
                .unwrap()
                .is_some()
        );
    }
    #[test]
    fn hidden_parents_and_zero_opacity_groups_are_not_selected() {
        let mut doc = import::parse(import::FIDELITY, "Picking").unwrap();
        let mut group = 0;
        doc.root.visit(0, &mut |node, _| {
            if node.source_id == "gradient-tests" {
                group = node.id;
            }
        });
        let mut history = History::default();
        history
            .execute(
                &mut doc,
                "Hide",
                Edit::SetVisible {
                    node: group,
                    visible: false,
                },
            )
            .unwrap();
        assert!(
            hit(&doc, Point::new(100., 100.), Pose::default(), true, 1.)
                .unwrap()
                .is_none()
        );
        history.undo(&mut doc).unwrap();
        history
            .execute(
                &mut doc,
                "Fade",
                Edit::SetOpacity {
                    node: group,
                    opacity: 0.,
                },
            )
            .unwrap();
        assert!(
            hit(&doc, Point::new(100., 100.), Pose::default(), true, 1.)
                .unwrap()
                .is_none()
        );
    }
    #[test]
    fn evaluated_weighted_picking_follows_mirrored_artwork_and_preserves_holes() {
        let mut doc=import::parse(r#"<svg xmlns="http://www.w3.org/2000/svg" width="320" height="240"><g transform="translate(200 40) scale(-1.5 0.75)"><path id="shape" d="M0 0H60V40H0Z M20 10H40V30H20Z" fill="red" fill-rule="evenodd"/></g></svg>"#,"Mirror").unwrap();
        let mut node = 0;
        doc.root.visit(0, &mut |n, _| {
            if n.source_id == "shape" {
                node = n.id
            }
        });
        let mut history = History::default();
        let bone = doc.ids.next;
        history
            .execute(
                &mut doc,
                "Bone",
                Edit::CreateBone {
                    parent: None,
                    head: [0., 0.],
                    tip: [100., 0.],
                    name: "Root".into(),
                },
            )
            .unwrap();
        let binding = doc.auto_binding(node, vec![bone]).unwrap();
        history
            .execute(
                &mut doc,
                "Bind",
                Edit::SetSkinBinding {
                    node,
                    binding: Some(binding),
                },
            )
            .unwrap();
        let pose = std::collections::BTreeMap::from([(bone, std::f64::consts::FRAC_PI_2)]);
        assert_eq!(
            hit_pose(
                &doc,
                Point::new(-55., 185.),
                Pose::default(),
                &pose,
                false,
                0.1
            )
            .unwrap(),
            Some(node)
        );
        assert!(
            hit_pose(
                &doc,
                Point::new(-55., 155.),
                Pose::default(),
                &pose,
                false,
                0.1
            )
            .unwrap()
            .is_none()
        );
        assert!(
            hit_pose(
                &doc,
                Point::new(185., 55.),
                Pose::default(),
                &pose,
                false,
                0.1
            )
            .unwrap()
            .is_none()
        );
    }
    #[test]
    fn rigid_stroke_picking_respects_nonuniform_scale_after_rotation() {
        let mut doc=import::parse(r#"<svg xmlns="http://www.w3.org/2000/svg" width="320" height="240"><path id="stroke" d="M10 50H110" fill="none" stroke="red" stroke-width="10" transform="translate(20 10) scale(2 0.5)"/></svg>"#,"Stroke").unwrap();
        let mut node = 0;
        doc.root.visit(0, &mut |n, _| {
            if n.source_id == "stroke" {
                node = n.id
            }
        });
        let mut history = History::default();
        let bone = doc.ids.next;
        history
            .execute(
                &mut doc,
                "Bone",
                Edit::CreateBone {
                    parent: None,
                    head: [0., 0.],
                    tip: [100., 0.],
                    name: "Root".into(),
                },
            )
            .unwrap();
        history
            .execute(
                &mut doc,
                "Bind",
                Edit::SetSkinBinding {
                    node,
                    binding: Some(Binding::Rigid(bone)),
                },
            )
            .unwrap();
        let pose = std::collections::BTreeMap::from([(bone, std::f64::consts::FRAC_PI_2)]);
        assert_eq!(
            hit_pose(
                &doc,
                Point::new(-33., 120.),
                Pose::default(),
                &pose,
                false,
                0.1
            )
            .unwrap(),
            Some(node)
        );
        assert!(
            hit_pose(
                &doc,
                Point::new(-31., 120.),
                Pose::default(),
                &pose,
                false,
                0.1
            )
            .unwrap()
            .is_none()
        );
    }
    #[test]
    fn post_skin_pin_deformation_is_used_by_picking() {
        let mut doc=import::parse(r#"<svg xmlns="http://www.w3.org/2000/svg" width="160" height="120"><path id="body" d="M0 0H80V80H0Z" fill="red"/></svg>"#,"Pin").unwrap();
        let mut node = 0;
        doc.root.visit(0, &mut |n, _| {
            if n.source_id == "body" {
                node = n.id
            }
        });
        let mut h = History::default();
        h.execute(
            &mut doc,
            "Pin",
            Edit::NewControl(NewControl::Pin {
                name: "Pin".into(),
                node,
                rest: [40., 40.],
                radius: 100.,
            }),
        )
        .unwrap();
        let pin = *doc.controls.pins.keys().next().unwrap();
        h.execute(
            &mut doc,
            "Move",
            Edit::SetAnimationKey {
                target: Channel::PinPosition(pin),
                frame: 0,
                value: AnimValue::Vector([40., 60.]),
                interpolation: Interpolation::Linear,
            },
        )
        .unwrap();
        let frame = doc.evaluate_frame(FrameTime::frame(0)).unwrap();
        assert_eq!(
            hit_frame(&doc, &frame, Point::new(40., 90.), 0.1).unwrap(),
            Some(node)
        );
        assert!(
            hit(&doc, Point::new(40., 90.), Pose::default(), true, 0.1)
                .unwrap()
                .is_none()
        );
    }
    #[test]
    fn hidden_switch_children_are_not_selected() {
        let mut doc=import::parse(r#"<svg xmlns="http://www.w3.org/2000/svg" width="160" height="120"><g id="parts"><path id="left" d="M0 0H40V40H0Z" fill="red"/><path id="right" d="M80 0H120V40H80Z" fill="blue"/></g></svg>"#,"Switch").unwrap();
        let (mut group, mut left, mut right) = (0, 0, 0);
        doc.root.visit(0, &mut |n, _| match n.source_id.as_str() {
            "parts" => group = n.id,
            "left" => left = n.id,
            "right" => right = n.id,
            _ => {}
        });
        let mut h = History::default();
        h.execute(
            &mut doc,
            "Switch",
            Edit::NewControl(NewControl::Switch { group }),
        )
        .unwrap();
        h.execute(
            &mut doc,
            "Choice",
            Edit::SetAnimationKey {
                target: Channel::SwitchChild(group),
                frame: 0,
                value: AnimValue::Choice(Some(right)),
                interpolation: Interpolation::Step,
            },
        )
        .unwrap();
        let frame = doc.evaluate_frame(FrameTime::frame(0)).unwrap();
        assert!(!frame.root.find(left).unwrap().visible);
        assert!(
            hit_frame(&doc, &frame, Point::new(20., 20.), 0.1)
                .unwrap()
                .is_none()
        );
        assert_eq!(
            hit_frame(&doc, &frame, Point::new(100., 20.), 0.1).unwrap(),
            Some(right)
        );
    }
}
