use kurbo::{Affine, Point};
use scene_core::*;
use std::{collections::BTreeMap, f64::consts::FRAC_PI_2};

fn scene() -> (Document, History, Id, Id, Id, Id) {
    let mut d = Document::new("Rig tests", 640, 480).unwrap();
    let g = d
        .add_geometry(&Curve(vec![
            CurveCommand::Move([0., -12.]),
            CurveCommand::Cubic([60., -12.], [140., -12.], [200., -12.]),
            CurveCommand::Line([200., 12.]),
            CurveCommand::Line([0., 12.]),
            CurveCommand::Close,
            CurveCommand::Move([80., -4.]),
            CurveCommand::Line([80., 4.]),
            CurveCommand::Line([120., 4.]),
            CurveCommand::Line([120., -4.]),
            CurveCommand::Close,
        ]))
        .unwrap();
    let node = d.ids.allocate().unwrap();
    d.root.children_mut().unwrap().push(Node {
        id: node,
        source_id: String::new(),
        name: "Arm".into(),
        visible: true,
        locked: false,
        transform: IDENTITY,
        content: Content::Path {
            geometry: g,
            fill: Some(Paint::Solid([1., 0., 0., 1.])),
            outline: None,
            even_odd: true,
            stroke_first: false,
            bound: false,
        },
    });
    let mut h = History::default();
    let a = add(&mut d, &mut h, None, [0., 0.], [100., 0.]);
    let b = add(&mut d, &mut h, Some(a), [100., 0.], [200., 0.]);
    (d, h, node, g, a, b)
}
fn add(d: &mut Document, h: &mut History, parent: Option<Id>, head: [f64; 2], tip: [f64; 2]) -> Id {
    let id = d.ids.next;
    h.execute(
        d,
        "Create",
        Edit::CreateBone {
            parent,
            head,
            tip,
            name: format!("Bone {id}"),
        },
    )
    .unwrap();
    id
}
fn bind(d: &mut Document, h: &mut History, node: Id, allowed: Vec<Id>) {
    let binding = d.auto_binding(node, allowed).unwrap();
    h.execute(
        d,
        "Bind",
        Edit::SetSkinBinding {
            node,
            binding: Some(binding),
        },
    )
    .unwrap();
}
fn approx(a: Point, b: Point) {
    assert!((a - b).hypot() < 1e-7, "{a:?} != {b:?}");
}

#[test]
fn arbitrary_hierarchies_use_stable_ids_and_rest_frames() {
    let (mut d, mut h, _, _, a, b) = scene();
    let c = add(&mut d, &mut h, Some(b), [200., 0.], [200., 60.]);
    let root = add(&mut d, &mut h, None, [300., 100.], [260., 100.]);
    let branch = add(&mut d, &mut h, Some(a), [40., 0.], [40., 40.]);
    let frames = d.skeleton.rest_frames().unwrap();
    approx(frames[&c] * Point::new(60., 0.), Point::new(200., 60.));
    approx(frames[&root] * Point::new(40., 0.), Point::new(260., 100.));
    approx(frames[&branch] * Point::ZERO, Point::new(40., 0.));
    let high = d.ids.next;
    h.undo(&mut d).unwrap();
    h.redo(&mut d).unwrap();
    assert!(d.skeleton.bones.contains_key(&branch));
    assert_eq!(d.ids.next, high);
    d.validate().unwrap();
}
#[test]
fn bind_pose_identity_survives_nested_mirrored_artwork() {
    let (mut d, mut h, node, g, a, b) = scene();
    let root = d.root.id;
    h.execute(
        &mut d,
        "Group",
        Edit::NewGroup {
            parent: root,
            name: "Mirror".into(),
        },
    )
    .unwrap();
    let group = d.root.children().unwrap().last().unwrap().id;
    let parent = (Affine::translate((320., 200.))
        * Affine::rotate(0.37)
        * Affine::scale_non_uniform(-1.3, 0.7))
    .as_coeffs();
    h.execute(
        &mut d,
        "Transform",
        Edit::SetTransform {
            node: group,
            transform: parent,
        },
    )
    .unwrap();
    h.execute(
        &mut d,
        "Move",
        Edit::ReparentLayer {
            node,
            parent: group,
            index: 0,
        },
    )
    .unwrap();
    h.execute(
        &mut d,
        "Local transform",
        Edit::SetTransform {
            node,
            transform: Affine::translate((15., 25.)).as_coeffs(),
        },
    )
    .unwrap();
    bind(&mut d, &mut h, node, vec![a, b]);
    let matrices = d.skeleton.skin_matrices(&BonePose::new()).unwrap();
    let world = d.world_transform(node).unwrap();
    let skin = Skin {
        geometry: &d.geometries[&g],
        binding: &d.skeleton.bindings[&node],
        world,
        matrices: &matrices,
    };
    for (id, p) in &skin.geometry.points {
        approx(skin.point(*id), world * point(p.position));
    }
    let evaluated = skin.path().unwrap();
    assert_eq!(
        evaluated
            .elements()
            .iter()
            .filter(|el| matches!(el, kurbo::PathEl::ClosePath))
            .count(),
        2
    );
    assert!(!evaluated.elements().is_empty());
    let before = d.geometries.clone();
    let pose = BTreeMap::from([(a, 0.5), (b, -1.)]);
    let matrices = d.skeleton.skin_matrices(&pose).unwrap();
    let _ = Skin {
        geometry: &d.geometries[&g],
        binding: &d.skeleton.bindings[&node],
        world,
        matrices: &matrices,
    }
    .path()
    .unwrap();
    assert_eq!(d.geometries, before);
}
#[test]
fn rigid_binding_is_exact_under_mirror_and_nonuniform_scale() {
    let (mut d, mut h, node, g, a, _) = scene();
    let world = Affine::translate((100., 50.)) * Affine::scale_non_uniform(-2., 0.5);
    h.execute(
        &mut d,
        "Transform",
        Edit::SetTransform {
            node,
            transform: world.as_coeffs(),
        },
    )
    .unwrap();
    h.execute(
        &mut d,
        "Bind",
        Edit::SetSkinBinding {
            node,
            binding: Some(Binding::Rigid(a)),
        },
    )
    .unwrap();
    let pose = BTreeMap::from([(a, FRAC_PI_2)]);
    let matrices = d.skeleton.skin_matrices(&pose).unwrap();
    let skin = Skin {
        geometry: &d.geometries[&g],
        binding: &d.skeleton.bindings[&node],
        world,
        matrices: &matrices,
    };
    assert_eq!(
        skin.path().unwrap().elements().len(),
        d.geometries[&g].path().unwrap().elements().len()
    );
    for (id, p) in &skin.geometry.points {
        approx(
            skin.point(*id),
            Affine::rotate(FRAC_PI_2) * world * point(p.position),
        );
    }
}
#[test]
fn fk_propagates_parent_rotation_and_limits_are_enforced() {
    let (mut d, mut h, _, _, a, b) = scene();
    let mut bone = d.skeleton.bones[&b].clone();
    bone.limits = Some([-0.4, 0.8]);
    h.execute(&mut d, "Limits", Edit::UpdateBone(bone)).unwrap();
    h.execute(
        &mut d,
        "Pose",
        Edit::SetBonePose(BTreeMap::from([(a, FRAC_PI_2), (b, 2.)])),
    )
    .unwrap();
    assert_eq!(d.skeleton.pose[&b], 0.8);
    let frames = d.skeleton.frames(&d.skeleton.pose).unwrap();
    approx(frames[&b] * Point::ZERO, Point::new(0., 100.));
    approx(
        frames[&b] * Point::new(100., 0.),
        Point::new(-100. * 0.8f64.sin(), 100. + 100. * 0.8f64.cos()),
    );
}
#[test]
fn ik_reaches_both_bends_under_rotated_ancestor_and_nonzero_rest_angles() {
    let (mut d, mut h, _, _, a, b) = scene();
    let parent = add(&mut d, &mut h, None, [-40., -20.], [0., 0.]);
    h.execute(
        &mut d,
        "Parent",
        Edit::ReparentBone {
            bone: a,
            parent: Some(parent),
        },
    )
    .unwrap();
    let mut lower = d.skeleton.bones[&b].clone();
    lower.angle = 0.35;
    h.execute(&mut d, "Rest angle", Edit::UpdateBone(lower))
        .unwrap();
    let pose = BTreeMap::from([(parent, 0.6)]);
    let head = d.skeleton.frames(&pose).unwrap()[&a] * Point::ZERO;
    let target = head + kurbo::Vec2::new(95., 65.);
    for positive in [true, false] {
        let solved = d.skeleton.solve_ik(b, target, positive, &pose).unwrap();
        let frames = d.skeleton.frames(&solved).unwrap();
        approx(frames[&b] * Point::new(100., 0.), target);
        assert_eq!((solved[&b] + 0.35) > 0., positive);
        assert_eq!(solved[&parent], 0.6);
    }
}
#[test]
fn ik_unreachable_coincident_and_limited_targets_stay_finite() {
    let (mut d, mut h, _, _, a, b) = scene();
    for target in [Point::new(10000., 0.), Point::ZERO] {
        let p = d
            .skeleton
            .solve_ik(b, target, false, &BonePose::new())
            .unwrap();
        let end = d.skeleton.frames(&p).unwrap()[&b] * Point::new(100., 0.);
        assert!(end.x.is_finite() && end.y.is_finite());
        assert!(end.to_vec2().hypot() <= 200. + 1e-8);
    }
    for id in [a, b] {
        let mut bone = d.skeleton.bones[&id].clone();
        bone.limits = Some([-0.2, 0.3]);
        h.execute(&mut d, "Limits", Edit::UpdateBone(bone)).unwrap();
    }
    let p = d
        .skeleton
        .solve_ik(b, Point::new(-100., 150.), true, &BonePose::new())
        .unwrap();
    for id in [a, b] {
        assert!((-0.2..=0.3).contains(&p[&id]));
    }
    let mut bone = d.skeleton.bones[&b].clone();
    bone.origin[1] = 10.;
    h.execute(&mut d, "Offset", Edit::UpdateBone(bone)).unwrap();
    assert!(d.skeleton.solve_ik(b, Point::ZERO, false, &p).is_err());
}
#[test]
fn reparent_preserves_rest_placement_and_cycles_rollback() {
    let (mut d, mut h, _, _, a, b) = scene();
    let parent = add(&mut d, &mut h, None, [20., 90.], [50., 130.]);
    let before = d.skeleton.rest_frames().unwrap()[&b];
    h.execute(
        &mut d,
        "Reparent",
        Edit::ReparentBone {
            bone: b,
            parent: Some(parent),
        },
    )
    .unwrap();
    let after = d.skeleton.rest_frames().unwrap()[&b];
    approx(before * Point::new(25., 7.), after * Point::new(25., 7.));
    h.undo(&mut d).unwrap();
    assert_eq!(d.skeleton.bones[&b].parent, Some(a));
    let original = d.skeleton.clone();
    assert!(
        h.execute(
            &mut d,
            "Cycle",
            Edit::ReparentBone {
                bone: a,
                parent: Some(b)
            }
        )
        .is_err()
    );
    assert_eq!(d.skeleton, original);
}
#[test]
fn parent_length_moves_attached_joints_and_undo_restores_them() {
    let (mut d, mut h, _, _, a, b) = scene();
    let original = d.skeleton.clone();
    let mut bone = d.skeleton.bones[&a].clone();
    bone.length = 135.;
    h.execute(&mut d, "Length", Edit::UpdateBone(bone)).unwrap();
    assert_eq!(d.skeleton.bones[&b].origin, [135., 0.]);
    h.undo(&mut d).unwrap();
    assert_eq!(d.skeleton, original);
}
#[test]
fn manual_weights_normalize_follow_handles_and_keep_linked_shapes_independent() {
    let (mut d, mut h, node, g, a, b) = scene();
    bind(&mut d, &mut h, node, vec![a, b]);
    h.execute(
        &mut d,
        "Link",
        Edit::DuplicateLayer {
            node,
            linked_geometry: true,
        },
    )
    .unwrap();
    let copy = d.root.children().unwrap()[1].id;
    let before = d.skeleton.bindings[&copy].clone();
    let p = d.geometries[&g].contours[0].start;
    h.execute(
        &mut d,
        "Weights",
        Edit::SetPointWeights {
            node,
            point: p,
            weights: vec![
                Influence {
                    bone: a,
                    weight: 2.,
                },
                Influence {
                    bone: a,
                    weight: 1.,
                },
                Influence {
                    bone: b,
                    weight: 3.,
                },
            ],
            follow_handles: true,
        },
    )
    .unwrap();
    let Binding::Weighted { weights, .. } = &d.skeleton.bindings[&node] else {
        panic!()
    };
    assert_eq!(weights[&p].len(), 2);
    assert_eq!(weights[&p][0].weight, 0.5);
    let SegmentKind::Cubic { handle1, .. } = d.geometries[&g].contours[0].segments[0].kind else {
        panic!()
    };
    assert_eq!(weights[&handle1], weights[&p]);
    assert_eq!(d.skeleton.bindings[&copy], before);
    d.validate().unwrap();
    assert!(
        h.execute(
            &mut d,
            "Invalid weights",
            Edit::SetPointWeights {
                node,
                point: p,
                weights: vec![Influence {
                    bone: a,
                    weight: 0.
                }],
                follow_handles: false
            }
        )
        .is_err()
    );
}
#[test]
fn deep_copy_remaps_weighted_point_references_and_structural_undo_preserves_bindings() {
    let (mut d, mut h, node, g, a, b) = scene();
    bind(&mut d, &mut h, node, vec![a, b]);
    h.execute(
        &mut d,
        "Copy",
        Edit::DuplicateLayer {
            node,
            linked_geometry: false,
        },
    )
    .unwrap();
    let copy = d.root.children().unwrap()[1].id;
    let Content::Path {
        geometry: copy_g, ..
    } = d.root.find(copy).unwrap().content
    else {
        panic!()
    };
    assert_ne!(g, copy_g);
    let Binding::Weighted { weights, .. } = &d.skeleton.bindings[&copy] else {
        panic!()
    };
    assert!(
        d.geometries[&copy_g]
            .points
            .keys()
            .all(|p| weights.contains_key(p))
    );
    let before = d.skeleton.clone();
    h.execute(&mut d, "Delete", Edit::DeleteLayer { node: copy })
        .unwrap();
    assert!(!d.skeleton.bindings.contains_key(&copy));
    h.undo(&mut d).unwrap();
    assert_eq!(d.skeleton, before);
    h.undo(&mut d).unwrap();
    assert!(!d.skeleton.bindings.contains_key(&copy));
    h.redo(&mut d).unwrap();
    assert_eq!(d.skeleton, before);
    d.validate().unwrap();
}
#[test]
fn bone_branch_deletion_cleans_and_restores_binding_and_key_dependencies() {
    let (mut d, mut h, node, _, a, b) = scene();
    bind(&mut d, &mut h, node, vec![a, b]);
    h.execute(
        &mut d,
        "Pose",
        Edit::SetBonePose(BTreeMap::from([(a, 0.3), (b, -0.7)])),
    )
    .unwrap();
    let pose = d.skeleton.pose.clone();
    h.execute(
        &mut d,
        "Key",
        Edit::SetBoneKey {
            frame: 12,
            pose: Some(pose),
        },
    )
    .unwrap();
    let before = d.skeleton.clone();
    h.execute(&mut d, "Delete child", Edit::DeleteBone(b))
        .unwrap();
    assert!(!d.skeleton.bones.contains_key(&b));
    d.validate().unwrap();
    h.undo(&mut d).unwrap();
    assert_eq!(d.skeleton, before);
    h.execute(&mut d, "Delete root", Edit::DeleteBone(a))
        .unwrap();
    assert!(d.skeleton.bones.is_empty());
    assert!(d.skeleton.bindings.is_empty());
    h.undo(&mut d).unwrap();
    assert_eq!(d.skeleton, before);
}
#[test]
fn pose_drags_cancel_and_undo_without_geometry_snapshots() {
    let (mut d, mut h, _, _, a, b) = scene();
    let initial = h.undo_len();
    h.mark_saved();
    h.begin("Pose").unwrap();
    for angle in [0.2, 0.4, 0.7] {
        h.execute(
            &mut d,
            "Pose",
            Edit::SetBonePose(BTreeMap::from([(a, angle), (b, -angle)])),
        )
        .unwrap();
    }
    h.commit();
    assert_eq!(h.undo_len(), initial + 1);
    h.undo(&mut d).unwrap();
    assert!(!h.is_dirty());
    assert!(d.skeleton.pose.is_empty());
    h.redo(&mut d).unwrap();
    let pose = d.skeleton.pose.clone();
    h.begin("Cancel pose").unwrap();
    h.execute(&mut d, "Pose", Edit::SetBonePose(BTreeMap::from([(a, 1.)])))
        .unwrap();
    h.cancel(&mut d).unwrap();
    assert_eq!(d.skeleton.pose, pose);
}
#[test]
fn pose_keys_are_deterministic_for_random_seeks_and_serialization() {
    let (mut d, mut h, _, _, a, b) = scene();
    for (frame, angle) in [(0, 0.), (24, 1.), (72, -0.5)] {
        h.execute(
            &mut d,
            "Key",
            Edit::SetBoneKey {
                frame,
                pose: Some(BTreeMap::from([(a, angle), (b, -angle)])),
            },
        )
        .unwrap();
    }
    let reopened: Document = serde_json::from_slice(&serde_json::to_vec(&d).unwrap()).unwrap();
    for frame in [72., 3., 24., -1., 40., 0., 120., 3.] {
        assert_eq!(d.skeleton.sample(frame), reopened.skeleton.sample(frame));
    }
    assert_eq!(d.skeleton.sample(24.)[&a], 1.);
    assert!(d.skeleton.sample(12.)[&a] > 0.);
}

#[test]
fn invalid_bindings_and_locked_shape_edits_roll_back() {
    let (mut d, mut h, node, g, a, b) = scene();
    bind(&mut d, &mut h, node, vec![a, b]);
    let before = d.skeleton.clone();
    assert!(
        h.execute(
            &mut d,
            "Bad binding",
            Edit::SetSkinBinding {
                node,
                binding: Some(Binding::Rigid(999999))
            }
        )
        .is_err()
    );
    assert_eq!(d.skeleton, before);
    h.execute(&mut d, "Lock", Edit::SetLocked { node, locked: true })
        .unwrap();
    let p = d.geometries[&g].contours[0].start;
    assert!(
        h.execute(
            &mut d,
            "Edit locked",
            Edit::SetPointWeights {
                node,
                point: p,
                weights: vec![Influence {
                    bone: a,
                    weight: 1.
                }],
                follow_handles: false
            }
        )
        .is_err()
    );
    assert!(
        h.execute(
            &mut d,
            "Unbind locked",
            Edit::SetSkinBinding {
                node,
                binding: None
            }
        )
        .is_err()
    );
    assert_eq!(d.skeleton, before);
}
