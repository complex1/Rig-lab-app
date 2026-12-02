use kurbo::{Affine, Point, Shape};
use scene_core::*;
fn scene() -> (Document, History, Id, Id) {
    let mut d = Document::new("Motion", 320, 240).unwrap();
    let mut h = History::default();
    let root = d.root.id;
    let a = shape(&mut d, &mut h, root, [0., 0.], [100., 40.]);
    let b = shape(&mut d, &mut h, root, [50., 10.], [130., 50.]);
    (d, h, a, b)
}
fn shape(d: &mut Document, h: &mut History, parent: Id, from: [f64; 2], to: [f64; 2]) -> Id {
    h.execute(
        d,
        "Draw",
        ArtEdit::Draw {
            parent,
            name: "Shape".into(),
            shape: DrawingShape::Rectangle { from, to },
            fill: Some(Paint::Solid([0.3, 0.7, 0.6, 1.])),
            outline: None,
            style: None,
        }
        .into(),
    )
    .unwrap();
    d.root
        .find(parent)
        .unwrap()
        .children()
        .unwrap()
        .last()
        .unwrap()
        .id
}
fn new(d: &mut Document, h: &mut History, n: NewMotion) {
    h.execute(d, "Motion", MotionEdit::New(n).into()).unwrap();
}
fn set(d: &mut Document, h: &mut History, m: Motion) {
    h.execute(d, "Settings", MotionEdit::Set(Box::new(m)).into())
        .unwrap();
}
fn key(d: &mut Document, h: &mut History, c: Channel, n: u32, v: AnimValue) {
    h.execute(
        d,
        "Key",
        Edit::SetAnimationKey {
            target: c,
            frame: n,
            value: v,
            interpolation: Interpolation::Linear,
        },
    )
    .unwrap();
}
fn path(d: &Document, id: Id, n: u32) -> kurbo::BezPath {
    d.evaluate_frame(FrameTime::frame(n))
        .unwrap()
        .vector_path(d, id)
        .unwrap()
}
fn close(a: Point, b: Point) {
    assert!((a - b).hypot() < 1e-6, "{a:?} != {b:?}");
}
#[test]
fn straight_curver_is_identity_and_arc_mode_preserves_length() {
    let (mut d, mut h, a, _) = scene();
    let original = path(&d, a, 0);
    new(&mut d, &mut h, NewMotion::Curver { node: a });
    let c = d.motion.curvers.values().next().unwrap().clone();
    let map = CurveMap::new(c.clone()).unwrap();
    for p in [
        Point::new(0., 0.),
        Point::new(50., 30.),
        Point::new(130., 40.),
    ] {
        close(map.warp(p), p);
    }
    let after = path(&d, a, 0);
    close(
        original.bounding_box().origin(),
        after.bounding_box().origin(),
    );
    close(
        Point::new(original.bounding_box().x1, original.bounding_box().y1),
        Point::new(after.bounding_box().x1, after.bounding_box().y1),
    );
    let mut c = c;
    c.curve = [[0., 20.], [200. / 3., 20.], [400. / 3., 20.], [200., 20.]];
    c.stretch = false;
    close(
        CurveMap::new(c.clone())
            .unwrap()
            .warp(Point::new(100., 20.)),
        Point::new(100., 20.),
    );
    c.stretch = true;
    close(
        CurveMap::new(c).unwrap().warp(Point::new(100., 20.)),
        Point::new(200., 20.),
    );
}
#[test]
fn quad_homography_roundtrips_and_rejects_crossed_corners() {
    let p = ProjectiveMap::new([[0., 0.], [150., 10.], [110., 100.], [10., 70.]]).unwrap();
    for uv in [
        Point::new(0., 0.),
        Point::new(1., 1.),
        Point::new(0.27, 0.65),
    ] {
        close(p.unproject(p.project(uv).unwrap()).unwrap(), uv);
    }
    assert!(ProjectiveMap::new([[0., 0.], [100., 100.], [100., 0.], [0., 100.]]).is_err());
}
#[test]
fn invalid_quad_key_rolls_back_without_history_change() {
    let (mut d, mut h, a, _) = scene();
    new(&mut d, &mut h, NewMotion::Quad { node: a });
    let id = *d.motion.quads.keys().next().unwrap();
    let mut expected = d.clone();
    let revision = h.revision();
    assert!(
        h.execute(
            &mut d,
            "Bad corner",
            Edit::SetAnimationKey {
                target: Channel::QuadCorner { id, index: 0 },
                frame: 0,
                value: AnimValue::Vector([120., 80.]),
                interpolation: Interpolation::Linear
            }
        )
        .is_err()
    );
    expected.ids.next = d.ids.next;
    assert_eq!(d, expected);
    assert_eq!(revision, h.revision());
}
#[test]
fn booleans_compute_area_and_keep_authored_sources() {
    for (operation, area) in [
        (CombineOp::Union, 5700.),
        (CombineOp::Intersection, 1500.),
        (CombineOp::Difference, 2500.),
        (CombineOp::Xor, 4200.),
    ] {
        let (mut d, mut h, a, b) = scene();
        let source = node_geometry(&d, a).unwrap().clone();
        new(
            &mut d,
            &mut h,
            NewMotion::Combination {
                sources: vec![a, b],
                operation,
            },
        );
        let c = d.motion.combinations.values().next().unwrap();
        let f = d.evaluate_frame(FrameTime::frame(0)).unwrap();
        assert!((f.vector_path(&d, c.output).unwrap().area().abs() - area).abs() < 0.01);
        assert!(!f.root.find(a).unwrap().visible);
        assert!(d.root.find(a).unwrap().visible);
        assert_eq!(&source, node_geometry(&d, a).unwrap());
    }
}
#[test]
fn combination_bakes_static_result_and_delete_restores_sources() {
    let (mut d, mut h, a, b) = scene();
    new(
        &mut d,
        &mut h,
        NewMotion::Combination {
            sources: vec![a, b],
            operation: CombineOp::Union,
        },
    );
    let c = d.motion.combinations.values().next().unwrap().clone();
    let before = path(&d, c.output, 0);
    h.execute(
        &mut d,
        "Bake",
        MotionEdit::Bake {
            kind: MotionKind::Combination,
            id: c.id,
            start: 0,
            end: 1,
        }
        .into(),
    )
    .unwrap();
    assert!(d.motion.combinations.is_empty());
    assert_eq!(path(&d, c.output, 0).bounding_box(), before.bounding_box());
    h.undo(&mut d).unwrap();
    h.execute(
        &mut d,
        "Delete result",
        MotionEdit::Delete {
            kind: MotionKind::Combination,
            id: c.id,
        }
        .into(),
    )
    .unwrap();
    assert!(d.root.find(c.output).is_none());
    assert!(d.root.find(a).unwrap().visible);
    h.undo(&mut d).unwrap();
    assert_eq!(path(&d, c.output, 0), before);
}
#[test]
fn keyed_curve_survives_copy_delete_undo_and_random_seek() {
    let (mut d, mut h, a, _) = scene();
    new(&mut d, &mut h, NewMotion::Curver { node: a });
    let id = *d.motion.curvers.keys().next().unwrap();
    key(
        &mut d,
        &mut h,
        Channel::CurverPoint { id, index: 2 },
        24,
        AnimValue::Vector([70., -40.]),
    );
    let expected = path(&d, a, 24);
    let source = d.clone();
    for n in [0, 24, 3, 17, 24] {
        path(&d, a, n);
    }
    assert_eq!(source, d);
    h.execute(
        &mut d,
        "Copy",
        Edit::DuplicateLayer {
            node: a,
            linked_geometry: false,
        },
    )
    .unwrap();
    let copy = d.motion.curvers.values().find(|c| c.id != id).unwrap();
    assert_eq!(path(&d, copy.node, 24), expected);
    assert!(
        d.animation
            .track(&Channel::CurverPoint {
                id: copy.id,
                index: 2
            })
            .is_some()
    );
    h.execute(
        &mut d,
        "Remove",
        MotionEdit::Delete {
            kind: MotionKind::Curver,
            id,
        }
        .into(),
    )
    .unwrap();
    assert!(
        d.animation
            .track(&Channel::CurverPoint { id, index: 2 })
            .is_none()
    );
    h.undo(&mut d).unwrap();
    assert_eq!(path(&d, a, 24), expected);
}
#[test]
fn property_drag_back_to_start_is_clean_and_cancel_restores() {
    let (mut d, mut h, a, _) = scene();
    new(&mut d, &mut h, NewMotion::Boil { node: a });
    h.mark_saved();
    let original = d.motion.clone();
    let mut m = original.clone();
    m.boils.values_mut().next().unwrap().amplitude = 4.;
    h.begin("Boil drag").unwrap();
    set(&mut d, &mut h, m.clone());
    set(&mut d, &mut h, original.clone());
    h.commit();
    assert!(!h.is_dirty());
    h.begin("Cancel").unwrap();
    set(&mut d, &mut h, m);
    h.cancel(&mut d).unwrap();
    assert_eq!(d.motion, original);
    assert!(!h.is_dirty());
}
#[test]
fn path_following_handles_parent_transform_and_bakes_positions_and_angles() {
    let (mut d, mut h, a, b) = scene();
    d.root.transform = Affine::translate((50., 20.)).then_rotate(0.3).as_coeffs();
    new(&mut d, &mut h, NewMotion::Path { node: a, path: b });
    let id = *d.motion.followers.keys().next().unwrap();
    key(
        &mut d,
        &mut h,
        Channel::PathProgress(id),
        0,
        AnimValue::Scalar(0.),
    );
    key(
        &mut d,
        &mut h,
        Channel::PathProgress(id),
        23,
        AnimValue::Scalar(1.),
    );
    let frames: Vec<_> = (0..24).map(|n| path(&d, a, n)).collect();
    h.execute(
        &mut d,
        "Bake path",
        MotionEdit::Bake {
            kind: MotionKind::Path,
            id,
            start: 0,
            end: 24,
        }
        .into(),
    )
    .unwrap();
    for n in 0..24 {
        let p = path(&d, a, n);
        let a = p.bounding_box();
        let b = frames[n as usize].bounding_box();
        assert!((a.x0 - b.x0).abs() < 1e-6 && (a.y1 - b.y1).abs() < 1e-6);
    }
}
#[test]
fn physics_is_seek_independent_bounded_and_bakes_reversibly() {
    let (mut d, mut h, a, _) = scene();
    new(&mut d, &mut h, NewMotion::Body { node: a });
    let id = *d.motion.bodies.keys().next().unwrap();
    let source = d.clone();
    let expected: Vec<_> = (0..48)
        .map(|n| {
            d.evaluate_frame(FrameTime::frame(n))
                .unwrap()
                .root
                .find(a)
                .unwrap()
                .transform
        })
        .collect();
    for n in [47, 0, 33, 4, 47] {
        assert_eq!(
            d.evaluate_frame(FrameTime::frame(n))
                .unwrap()
                .root
                .find(a)
                .unwrap()
                .transform,
            expected[n as usize]
        );
    }
    assert_eq!(d, source);
    for m in &expected {
        assert!(m[5] <= d.motion.bodies[&id].floor.unwrap() - 12. + 1e-6);
    }
    h.execute(
        &mut d,
        "Bake body",
        MotionEdit::Bake {
            kind: MotionKind::Body,
            id,
            start: 0,
            end: 48,
        }
        .into(),
    )
    .unwrap();
    assert!(!d.motion.bodies[&id].enabled);
    for n in 0..48 {
        assert_eq!(
            d.evaluate_frame(FrameTime::frame(n))
                .unwrap()
                .root
                .find(a)
                .unwrap()
                .transform,
            expected[n as usize]
        );
    }
    h.undo(&mut d).unwrap();
    let mut source = source;
    source.ids.next = d.ids.next;
    assert_eq!(source, d);
}
#[test]
fn dynamics_replay_subframes_and_bake_match() {
    let (mut d, mut h, _, _) = scene();
    let bone = d.ids.next;
    h.execute(
        &mut d,
        "Bone",
        Edit::CreateBone {
            parent: None,
            head: [0., 0.],
            tip: [80., 0.],
            name: "Spring".into(),
        },
    )
    .unwrap();
    new(&mut d, &mut h, NewMotion::Dynamics { bone });
    let id = *d.motion.dynamics.keys().next().unwrap();
    key(
        &mut d,
        &mut h,
        Channel::BoneAngle(bone),
        0,
        AnimValue::Angle(0.),
    );
    key(
        &mut d,
        &mut h,
        Channel::BoneAngle(bone),
        12,
        AnimValue::Angle(1.),
    );
    let expected: Vec<_> = (0..24)
        .map(|n| d.evaluate_frame(FrameTime::frame(n)).unwrap().pose[&bone])
        .collect();
    assert!(expected[12] < 1.);
    let t = FrameTime::new(25, 2).unwrap();
    let sub = d.evaluate_frame(t).unwrap().pose[&bone];
    d.evaluate_frame(FrameTime::frame(1)).unwrap();
    assert_eq!(sub, d.evaluate_frame(t).unwrap().pose[&bone]);
    h.execute(
        &mut d,
        "Bake spring",
        MotionEdit::Bake {
            kind: MotionKind::Dynamics,
            id,
            start: 0,
            end: 24,
        }
        .into(),
    )
    .unwrap();
    for n in 0..24 {
        assert!(
            (d.evaluate_frame(FrameTime::frame(n)).unwrap().pose[&bone] - expected[n as usize])
                .abs()
                < 1e-9
        );
    }
}
#[test]
fn particles_seed_lifetime_copy_and_bake_keep_samples() {
    let (mut d, mut h, _, _) = scene();
    let root = d.root.id;
    new(&mut d, &mut h, NewMotion::Particles { parent: root });
    let e = d.motion.emitters.values().next().unwrap().clone();
    let mut m = d.motion.clone();
    m.emitters.get_mut(&e.id).unwrap().end = 12;
    set(&mut d, &mut h, m);
    let before = d.clone();
    let f = d.evaluate_frame(FrameTime::frame(12)).unwrap();
    let samples = f.particles[&e.group].clone();
    assert!(!samples.is_empty());
    assert!(
        d.evaluate_frame(FrameTime::frame(80))
            .unwrap()
            .particles
            .get(&e.group)
            .is_none_or(Vec::is_empty)
    );
    assert_eq!(before, d);
    h.execute(
        &mut d,
        "Copy emitter",
        Edit::DuplicateLayer {
            node: e.group,
            linked_geometry: false,
        },
    )
    .unwrap();
    let copied = d.motion.emitters.values().find(|x| x.id != e.id).unwrap();
    assert_eq!(
        d.evaluate_frame(FrameTime::frame(12)).unwrap().particles[&copied.group],
        samples
    );
    h.undo(&mut d).unwrap();
    h.execute(
        &mut d,
        "Bake sparks",
        MotionEdit::Bake {
            kind: MotionKind::Particles,
            id: e.id,
            start: 0,
            end: 24,
        }
        .into(),
    )
    .unwrap();
    let f = d.evaluate_frame(FrameTime::frame(12)).unwrap();
    assert!(!d.motion.emitters[&e.id].enabled);
    let actors = f.root.find(e.group).unwrap().children().unwrap();
    for p in samples {
        assert!(actors.iter().any(|n| n.visible
            && (n.transform[4] - p.center[0]).abs() < 1e-8
            && (n.transform[5] - p.center[1]).abs() < 1e-8));
    }
    h.undo(&mut d).unwrap();
    let mut before = before;
    before.ids.next = d.ids.next;
    assert_eq!(d, before);
}
#[test]
fn line_boil_holds_and_bakes_with_existing_offsets() {
    let (mut d, mut h, a, _) = scene();
    new(&mut d, &mut h, NewMotion::Boil { node: a });
    let id = *d.motion.boils.keys().next().unwrap();
    let point = *node_geometry(&d, a).unwrap().points.keys().next().unwrap();
    key(
        &mut d,
        &mut h,
        Channel::PointOffset { node: a, point },
        0,
        AnimValue::Vector([3., 4.]),
    );
    assert_eq!(path(&d, a, 0), path(&d, a, 1));
    assert_ne!(path(&d, a, 1), path(&d, a, 2));
    let expected: Vec<_> = (0..6).map(|n| path(&d, a, n)).collect();
    h.execute(
        &mut d,
        "Bake boil",
        MotionEdit::Bake {
            kind: MotionKind::Boil,
            id,
            start: 0,
            end: 6,
        }
        .into(),
    )
    .unwrap();
    for n in 0..6 {
        assert_eq!(path(&d, a, n), expected[n as usize]);
    }
}
#[test]
fn alternate_rigs_capture_pose_bindings_and_prune_deleted_bone() {
    let (mut d, mut h, a, b) = scene();
    let root = d.root.id;
    let bone = d.ids.next;
    h.execute(
        &mut d,
        "Bone",
        Edit::CreateBone {
            parent: None,
            head: [0., 0.],
            tip: [100., 0.],
            name: "Rig".into(),
        },
    )
    .unwrap();
    h.execute(
        &mut d,
        "Binding",
        Edit::SetSkinBinding {
            node: a,
            binding: Some(Binding::Rigid(bone)),
        },
    )
    .unwrap();
    new(
        &mut d,
        &mut h,
        NewMotion::Rig {
            group: root,
            child: a,
            pose: Some([(bone, 0.5)].into()),
        },
    );
    let id = *d.motion.rigs.keys().next().unwrap();
    new(
        &mut d,
        &mut h,
        NewMotion::Variant {
            rig: id,
            child: b,
            pose: Some([(bone, -0.4)].into()),
        },
    );
    key(
        &mut d,
        &mut h,
        Channel::RigVariant(id),
        0,
        AnimValue::Choice(Some(b)),
    );
    let f = d.evaluate_frame(FrameTime::frame(0)).unwrap();
    assert!(!f.root.find(a).unwrap().visible);
    assert!(f.root.find(b).unwrap().visible);
    assert_eq!(f.pose[&bone], -0.4);
    h.execute(&mut d, "Delete bone", Edit::DeleteBone(bone))
        .unwrap();
    assert_eq!(d.motion.rigs[&id].variants.len(), 2);
    assert!(
        d.motion.rigs[&id]
            .variants
            .iter()
            .all(|v| v.pose.is_empty() && v.bindings.is_empty())
    );
    h.undo(&mut d).unwrap();
    assert_eq!(
        d.evaluate_frame(FrameTime::frame(0)).unwrap().pose[&bone],
        -0.4
    );
}
#[test]
fn invalid_driver_conflict_and_long_simulation_are_explicit_errors() {
    let (mut d, mut h, a, b) = scene();
    new(&mut d, &mut h, NewMotion::Body { node: a });
    assert!(
        h.execute(
            &mut d,
            "Conflict",
            MotionEdit::New(NewMotion::Path { node: a, path: b }).into()
        )
        .is_err()
    );
    assert!(d.evaluate_frame(FrameTime::frame(24 * 61)).is_err());
    let body = *d.motion.bodies.keys().next().unwrap();
    assert!(
        h.execute(
            &mut d,
            "Excessive bake",
            MotionEdit::Bake {
                kind: MotionKind::Body,
                id: body,
                start: 0,
                end: 601
            }
            .into()
        )
        .is_err()
    );
}

#[test]
fn deep_copy_preserves_boil_pattern_and_adjacent_cubic_handle_deltas() {
    let (mut d, mut h, _, _) = scene();
    let root = d.root.id;
    h.execute(
        &mut d,
        "Ellipse",
        ArtEdit::Draw {
            parent: root,
            name: "Cubic".into(),
            shape: DrawingShape::Ellipse {
                from: [20., 20.],
                to: [90., 70.],
            },
            fill: None,
            outline: None,
            style: None,
        }
        .into(),
    )
    .unwrap();
    let node = d.root.children().unwrap().last().unwrap().id;
    new(&mut d, &mut h, NewMotion::Boil { node });
    let source = node_geometry(&d, node).unwrap();
    let first = source.contours[0].start;
    let SegmentKind::Cubic { handle1, .. } = source.contours[0].segments[0].kind else {
        panic!()
    };
    let f = d.evaluate_frame(FrameTime::frame(6)).unwrap();
    let warped = f.geometry(&d, node).unwrap();
    let delta = |id| point(warped.points[&id].position) - point(source.points[&id].position);
    assert!((delta(first) - delta(handle1)).hypot() < 1e-10);
    let expected = path(&d, node, 6);
    h.execute(
        &mut d,
        "Copy",
        Edit::DuplicateLayer {
            node,
            linked_geometry: false,
        },
    )
    .unwrap();
    let copy = d.root.children().unwrap().last().unwrap().id;
    assert_eq!(expected, path(&d, copy, 6));
}
#[test]
fn alternate_branch_delete_prunes_choice_keys_and_undo_restores_exact_capture() {
    let (mut d, mut h, a, b) = scene();
    let root = d.root.id;
    new(
        &mut d,
        &mut h,
        NewMotion::Rig {
            group: root,
            child: a,
            pose: None,
        },
    );
    let id = *d.motion.rigs.keys().next().unwrap();
    new(
        &mut d,
        &mut h,
        NewMotion::Variant {
            rig: id,
            child: b,
            pose: None,
        },
    );
    key(
        &mut d,
        &mut h,
        Channel::RigVariant(id),
        12,
        AnimValue::Choice(Some(b)),
    );
    let original = d.clone();
    h.execute(&mut d, "Delete branch", Edit::DeleteLayer { node: b })
        .unwrap();
    assert_eq!(d.motion.rigs[&id].variants.len(), 1);
    assert!(
        d.animation
            .track(&Channel::RigVariant(id))
            .is_none_or(|t| t.keys.iter().all(|k| k.value != AnimValue::Choice(Some(b))))
    );
    h.undo(&mut d).unwrap();
    assert_eq!(d, original);
}

#[test]
fn deleting_combination_input_removes_generated_outputs_and_undo_restores_everything() {
    let (mut d, mut h, a, b) = scene();
    new(
        &mut d,
        &mut h,
        NewMotion::Combination {
            sources: vec![a, b],
            operation: CombineOp::Union,
        },
    );
    let output = d.motion.combinations.values().next().unwrap().output;
    let original = d.clone();
    h.execute(&mut d, "Delete source", Edit::DeleteLayer { node: a })
        .unwrap();
    assert!(d.root.find(a).is_none() && d.root.find(output).is_none());
    assert!(d.root.find(b).is_some());
    assert!(d.motion.combinations.is_empty());
    h.undo(&mut d).unwrap();
    assert_eq!(d, original);
    h.execute(
        &mut d,
        "Lock result",
        Edit::SetLocked {
            node: output,
            locked: true,
        },
    )
    .unwrap();
    let original = d.clone();
    assert!(
        h.execute(
            &mut d,
            "Delete protected source",
            Edit::DeleteLayer { node: a }
        )
        .is_err()
    );
    assert_eq!(d, original);
}
#[test]
fn copying_alternate_rig_remaps_branch_choices_and_captured_bindings() {
    let (mut d, mut h, a, b) = scene();
    let root = d.root.id;
    let group = d.ids.next;
    h.execute(
        &mut d,
        "Group",
        Edit::NewGroup {
            parent: root,
            name: "Rig branches".into(),
        },
    )
    .unwrap();
    for node in [a, b] {
        h.execute(
            &mut d,
            "Reparent",
            Edit::ReparentLayer {
                node,
                parent: group,
                index: 0,
            },
        )
        .unwrap();
    }
    new(
        &mut d,
        &mut h,
        NewMotion::Rig {
            group,
            child: a,
            pose: None,
        },
    );
    let id = *d.motion.rigs.keys().next().unwrap();
    new(
        &mut d,
        &mut h,
        NewMotion::Variant {
            rig: id,
            child: b,
            pose: None,
        },
    );
    key(
        &mut d,
        &mut h,
        Channel::RigVariant(id),
        6,
        AnimValue::Choice(Some(b)),
    );
    h.execute(
        &mut d,
        "Copy rig",
        Edit::DuplicateLayer {
            node: group,
            linked_geometry: false,
        },
    )
    .unwrap();
    let copy = d.motion.rigs.values().find(|r| r.id != id).unwrap();
    assert_ne!(copy.group, group);
    assert!(copy.variants.iter().all(|v| v.child != a && v.child != b));
    let f = d.evaluate_frame(FrameTime::frame(6)).unwrap();
    let selected = match f.values[&Channel::RigVariant(copy.id)] {
        AnimValue::Choice(Some(c)) => c,
        _ => panic!(),
    };
    assert!(copy.variants.iter().any(|v| v.child == selected));
    assert!(f.root.find(selected).unwrap().visible);
    d.validate().unwrap();
}
