use kurbo::Point;
use scene_core::*;
fn scene() -> (Document, History, Id, Id, Vec<Id>) {
    let mut d = Document::new("Controls", 320, 240).unwrap();
    let mut h = History::default();
    let geometry = d
        .add_geometry(&Curve(vec![
            CurveCommand::Move([0., 0.]),
            CurveCommand::Line([80., 0.]),
            CurveCommand::Line([80., 80.]),
            CurveCommand::Line([0., 80.]),
            CurveCommand::Close,
            CurveCommand::Move([20., 20.]),
            CurveCommand::Line([20., 40.]),
            CurveCommand::Line([40., 40.]),
            CurveCommand::Line([40., 20.]),
            CurveCommand::Close,
        ]))
        .unwrap();
    let node = d.ids.allocate().unwrap();
    d.root.children_mut().unwrap().push(Node {
        id: node,
        source_id: String::new(),
        name: "Shape".into(),
        visible: true,
        locked: false,
        transform: IDENTITY,
        content: Content::Path {
            geometry,
            fill: Some(Paint::Solid([0.3, 0.5, 0.7, 1.])),
            outline: None,
            even_odd: true,
            stroke_first: false,
            bound: false,
        },
    });
    let mut bones = Vec::new();
    for i in 0..3 {
        let id = d.ids.next;
        h.execute(
            &mut d,
            "Bone",
            Edit::CreateBone {
                parent: bones.last().copied(),
                head: [i as f64 * 40., 0.],
                tip: [(i + 1) as f64 * 40., 0.],
                name: format!("Bone {i}"),
            },
        )
        .unwrap();
        bones.push(id);
    }
    (d, h, node, geometry, bones)
}
fn key(
    d: &mut Document,
    h: &mut History,
    target: Channel,
    frame: u32,
    value: AnimValue,
    interpolation: Interpolation,
) {
    h.execute(
        d,
        "Key",
        Edit::SetAnimationKey {
            target,
            frame,
            value,
            interpolation,
        },
    )
    .unwrap();
}
#[test]
fn bezier_time_handles_preserve_endpoints_and_reject_nonmonotone_time() {
    let linear = CurveEase {
        first: [1. / 3., 1. / 3.],
        second: [2. / 3., 2. / 3.],
    };
    for i in 0..100 {
        let t = i as f64 / 99.;
        assert!((linear.sample(t) - t).abs() < 1e-10);
    }
    let overshoot = CurveEase {
        first: [0.2, 2.],
        second: [0.8, 2.],
    };
    assert!(overshoot.sample(0.5) > 1.);
    assert!(
        CurveEase {
            first: [0.8, 0.],
            second: [0.2, 1.]
        }
        .validate()
        .is_err()
    );
    let (mut d, mut h, _, _, b) = scene();
    key(
        &mut d,
        &mut h,
        Channel::BoneAngle(b[0]),
        0,
        AnimValue::Angle(0.),
        Interpolation::Bezier(linear),
    );
    key(
        &mut d,
        &mut h,
        Channel::BoneAngle(b[0]),
        10,
        AnimValue::Angle(1.),
        Interpolation::Linear,
    );
    assert!((d.evaluate_frame(FrameTime::frame(5)).unwrap().pose[&b[0]] - 0.5).abs() < 1e-10);
}
#[test]
fn invalid_graph_handles_roll_back_and_bounded_values_clamp_overshoot() {
    let (mut d, mut h, n, _, _) = scene();
    let root = d.root.id;
    key(
        &mut d,
        &mut h,
        Channel::GroupOpacity(root),
        0,
        AnimValue::Scalar(0.),
        Interpolation::Bezier(CurveEase {
            first: [0.2, 2.],
            second: [0.8, 2.],
        }),
    );
    key(
        &mut d,
        &mut h,
        Channel::GroupOpacity(root),
        10,
        AnimValue::Scalar(1.),
        Interpolation::Linear,
    );
    let f = d.evaluate_frame(FrameTime::frame(5)).unwrap();
    let Content::Group { opacity, .. } = f.root.content else {
        panic!()
    };
    assert_eq!(opacity, 1.);
    let before = d.animation.clone();
    assert!(
        h.execute(
            &mut d,
            "Invalid curve",
            Edit::SetAnimationKey {
                target: Channel::LayerRotation(n),
                frame: 0,
                value: AnimValue::Angle(0.),
                interpolation: Interpolation::Bezier(CurveEase {
                    first: [0.9, 0.],
                    second: [0.1, 1.]
                })
            }
        )
        .is_err()
    );
    assert_eq!(d.animation, before);
}
#[test]
fn captured_actions_reuse_without_changing_source_tracks_and_support_weight_and_looping() {
    let (mut d, mut h, _, _, b) = scene();
    h.execute(
        &mut d,
        "Shot",
        Edit::SetShot(Shot {
            start: 0,
            end: 5,
            fps_num: 24,
            fps_den: 1,
        }),
    )
    .unwrap();
    key(
        &mut d,
        &mut h,
        Channel::BoneAngle(b[0]),
        0,
        AnimValue::Angle(0.),
        Interpolation::Linear,
    );
    key(
        &mut d,
        &mut h,
        Channel::BoneAngle(b[0]),
        4,
        AnimValue::Angle(1.),
        Interpolation::Linear,
    );
    let source = d.animation.clone();
    let track = d.animation.track(&Channel::BoneAngle(b[0])).unwrap().id;
    h.execute(
        &mut d,
        "Capture",
        Edit::NewControl(NewControl::Action {
            name: "Wave".into(),
            tracks: vec![track],
        }),
    )
    .unwrap();
    assert_eq!(d.animation, source);
    let action = *d.controls.actions.keys().next().unwrap();
    h.execute(
        &mut d,
        "Place",
        Edit::NewControl(NewControl::Clip { action, start: 10 }),
    )
    .unwrap();
    assert_eq!(
        d.evaluate_frame(FrameTime::frame(12)).unwrap().pose[&b[0]],
        0.5
    );
    let clip = *d.controls.clips.keys().next().unwrap();
    let mut controls = d.controls.clone();
    controls.clips.get_mut(&clip).unwrap().end = 20;
    controls.clips.get_mut(&clip).unwrap().repeats = 2;
    h.execute(&mut d, "Loop", Edit::SetControls(Box::new(controls)))
        .unwrap();
    assert_eq!(
        d.evaluate_frame(FrameTime::frame(17)).unwrap().pose[&b[0]],
        0.5
    );
    key(
        &mut d,
        &mut h,
        Channel::ActionWeight(clip),
        10,
        AnimValue::Scalar(0.),
        Interpolation::Step,
    );
    assert_eq!(
        d.evaluate_frame(FrameTime::frame(12)).unwrap().pose[&b[0]],
        1.
    );
}
#[test]
fn additive_actions_use_the_captured_reference_pose_and_stable_priority() {
    let (mut d, mut h, _, _, b) = scene();
    h.execute(
        &mut d,
        "Shot",
        Edit::SetShot(Shot {
            start: 0,
            end: 5,
            fps_num: 24,
            fps_den: 1,
        }),
    )
    .unwrap();
    key(
        &mut d,
        &mut h,
        Channel::BoneAngle(b[0]),
        0,
        AnimValue::Angle(0.),
        Interpolation::Linear,
    );
    key(
        &mut d,
        &mut h,
        Channel::BoneAngle(b[0]),
        4,
        AnimValue::Angle(1.),
        Interpolation::Linear,
    );
    let track = d.animation.track(&Channel::BoneAngle(b[0])).unwrap().id;
    h.execute(
        &mut d,
        "Capture",
        Edit::NewControl(NewControl::Action {
            name: "Add".into(),
            tracks: vec![track],
        }),
    )
    .unwrap();
    let action = *d.controls.actions.keys().next().unwrap();
    h.execute(
        &mut d,
        "Place",
        Edit::NewControl(NewControl::Clip { action, start: 0 }),
    )
    .unwrap();
    let clip = *d.controls.clips.keys().next().unwrap();
    let mut c = d.controls.clone();
    let clip = c.clips.get_mut(&clip).unwrap();
    clip.blend = ActionBlend::Additive;
    clip.weight = 0.5;
    h.execute(&mut d, "Blend", Edit::SetControls(Box::new(c)))
        .unwrap();
    assert!((d.evaluate_frame(FrameTime::frame(2)).unwrap().pose[&b[0]] - 0.75).abs() < 1e-10);
}
#[test]
fn action_weight_feedback_and_missing_sources_are_rejected() {
    let (mut d, mut h, _, _, b) = scene();
    key(
        &mut d,
        &mut h,
        Channel::BoneAngle(b[0]),
        0,
        AnimValue::Angle(0.3),
        Interpolation::Linear,
    );
    let t = d.animation.track(&Channel::BoneAngle(b[0])).unwrap().id;
    h.execute(
        &mut d,
        "Capture",
        Edit::NewControl(NewControl::Action {
            name: "A".into(),
            tracks: vec![t],
        }),
    )
    .unwrap();
    let a = *d.controls.actions.keys().next().unwrap();
    h.execute(
        &mut d,
        "Clip",
        Edit::NewControl(NewControl::Clip {
            action: a,
            start: 0,
        }),
    )
    .unwrap();
    let clip = *d.controls.clips.keys().next().unwrap();
    key(
        &mut d,
        &mut h,
        Channel::ActionWeight(clip),
        0,
        AnimValue::Scalar(1.),
        Interpolation::Linear,
    );
    let t = d.animation.track(&Channel::ActionWeight(clip)).unwrap().id;
    let before = d.controls.clone();
    assert!(
        h.execute(
            &mut d,
            "Feedback",
            Edit::NewControl(NewControl::Action {
                name: "Cycle".into(),
                tracks: vec![t]
            })
        )
        .is_err()
    );
    assert_eq!(d.controls, before);
    assert!(
        h.execute(
            &mut d,
            "Missing",
            Edit::NewControl(NewControl::Clip {
                action: 999999,
                start: 0
            })
        )
        .is_err()
    );
}
#[test]
fn corrective_deltas_are_local_and_do_not_change_linked_geometry_or_ids() {
    let (mut d, mut h, n, g, b) = scene();
    h.execute(
        &mut d,
        "Link",
        Edit::DuplicateLayer {
            node: n,
            linked_geometry: true,
        },
    )
    .unwrap();
    let alias = d.root.children().unwrap()[1].id;
    let p = d.geometries[&g].contours[0].start;
    h.execute(
        &mut d,
        "Corrective",
        Edit::NewControl(NewControl::Corrective {
            name: "Elbow".into(),
            node: n,
            bone: b[0],
            rest_angle: 0.,
            full_angle: 1.,
        }),
    )
    .unwrap();
    let id = *d.controls.correctives.keys().next().unwrap();
    let mut c = d.controls.clone();
    c.correctives
        .get_mut(&id)
        .unwrap()
        .deltas
        .insert(p, [20., 4.]);
    h.execute(&mut d, "Sculpt", Edit::SetControls(Box::new(c)))
        .unwrap();
    key(
        &mut d,
        &mut h,
        Channel::BoneAngle(b[0]),
        0,
        AnimValue::Angle(0.5),
        Interpolation::Linear,
    );
    let original = d.geometries.clone();
    let frame = d.evaluate_frame(FrameTime::frame(0)).unwrap();
    assert_eq!(
        frame.geometry(&d, n).unwrap().points[&p].position,
        [10., 2.]
    );
    assert_eq!(
        frame.geometry(&d, alias).unwrap().points[&p].position,
        [0., 0.]
    );
    assert_eq!(d.geometries, original);
    assert_eq!(
        frame.geometry(&d, n).unwrap().all_ids(),
        d.geometries[&g].all_ids()
    );
}
#[test]
fn mesh_rest_is_identity_and_triangle_warp_preserves_holes_and_root_motion() {
    let (mut d, mut h, n, g, _) = scene();
    h.execute(
        &mut d,
        "Cage",
        Edit::NewControl(NewControl::Mesh {
            node: n,
            columns: 3,
            rows: 3,
        }),
    )
    .unwrap();
    let m = *d.controls.meshes.keys().next().unwrap();
    let mesh = d.controls.meshes[&m].clone();
    for p in [
        Point::new(0., 0.),
        Point::new(40., 40.),
        Point::new(80., 80.),
    ] {
        assert_eq!(mesh.warp(p), p);
    }
    let center = *mesh.vertices.keys().nth(4).unwrap();
    key(
        &mut d,
        &mut h,
        Channel::MeshVertex {
            mesh: m,
            vertex: center,
        },
        0,
        AnimValue::Vector([6., 8.]),
        Interpolation::Linear,
    );
    let frame = d.evaluate_frame(FrameTime::frame(0)).unwrap();
    let p = point(mesh.vertices[&center].rest);
    assert!((frame.meshes[&n].warp(p) - (p + kurbo::Vec2::new(6., 8.))).hypot() < 1e-8);
    assert_eq!(
        frame.meshes[&n].warp(Point::new(-100., -100.)),
        Point::new(-100., -100.)
    );
    let path = frame.vector_path(&d, n).unwrap();
    assert_eq!(
        path.elements()
            .iter()
            .filter(|e| matches!(e, kurbo::PathEl::ClosePath))
            .count(),
        2
    );
    let root = d.root.id;
    key(
        &mut d,
        &mut h,
        Channel::LayerPosition(root),
        0,
        AnimValue::Vector([30., 50.]),
        Interpolation::Linear,
    );
    let frame = d.evaluate_frame(FrameTime::frame(0)).unwrap();
    let id = d.geometries[&g].contours[0].start;
    let point = frame.control_point(&d, n, id).unwrap();
    assert!(point.x >= 30. && point.y >= 50.);
}
#[test]
fn folding_mesh_keys_fail_without_leaving_invalid_tracks() {
    let (mut d, mut h, n, _, _) = scene();
    h.execute(
        &mut d,
        "Cage",
        Edit::NewControl(NewControl::Mesh {
            node: n,
            columns: 3,
            rows: 3,
        }),
    )
    .unwrap();
    let mesh = *d.controls.meshes.keys().next().unwrap();
    let vertex = *d.controls.meshes[&mesh].vertices.keys().nth(4).unwrap();
    let before = d.animation.clone();
    assert!(
        h.execute(
            &mut d,
            "Fold",
            Edit::SetAnimationKey {
                target: Channel::MeshVertex { mesh, vertex },
                frame: 12,
                value: AnimValue::Vector([1000., 0.]),
                interpolation: Interpolation::Linear
            }
        )
        .is_err()
    );
    assert_eq!(d.animation, before);
}
#[test]
fn pin_falloff_and_animated_root_share_one_document_coordinate_space() {
    let (mut d, mut h, n, g, _) = scene();
    h.execute(
        &mut d,
        "Pin",
        Edit::NewControl(NewControl::Pin {
            name: "Pin".into(),
            node: n,
            rest: [0., 0.],
            radius: 20.,
        }),
    )
    .unwrap();
    let pin = *d.controls.pins.keys().next().unwrap();
    key(
        &mut d,
        &mut h,
        Channel::PinPosition(pin),
        0,
        AnimValue::Vector([10., 5.]),
        Interpolation::Linear,
    );
    let root = d.root.id;
    key(
        &mut d,
        &mut h,
        Channel::LayerPosition(root),
        0,
        AnimValue::Vector([30., 50.]),
        Interpolation::Linear,
    );
    let frame = d.evaluate_frame(FrameTime::frame(0)).unwrap();
    let id = d.geometries[&g].contours[0].start;
    assert!((frame.control_point(&d, n, id).unwrap() - Point::new(40., 55.)).hypot() < 1e-9);
    assert_eq!(
        frame.post_point(&d, n, Point::new(130., 150.)).unwrap(),
        Point::new(130., 150.)
    );
}
#[test]
fn multi_bone_ik_reaches_targets_respects_limits_and_stretches_without_mutating_rest() {
    let (mut d, mut h, _, _, b) = scene();
    let rest = d.skeleton.clone();
    let target = Point::new(70., 45.);
    let solution = d
        .skeleton
        .solve_chain(b[0], b[2], target, &BonePose::new(), 1., 128)
        .unwrap();
    assert!(solution.error < 1e-3, "{}", solution.error);
    assert_eq!(d.skeleton, rest);
    let solution = d
        .skeleton
        .solve_chain(b[0], b[2], Point::new(180., 0.), &BonePose::new(), 1.5, 128)
        .unwrap();
    assert!(solution.error < 1e-6);
    assert_eq!(solution.scales[&b[0]], 1.5);
    let mut bone = d.skeleton.bones[&b[1]].clone();
    bone.limits = Some([-0.1, 0.1]);
    h.execute(&mut d, "Limit", Edit::UpdateBone(bone)).unwrap();
    let result = d
        .skeleton
        .solve_chain(b[0], b[2], Point::new(10., 80.), &BonePose::new(), 1., 128)
        .unwrap();
    assert!((-0.1..=0.1).contains(&result.pose[&b[1]]));
    let result = d
        .skeleton
        .solve_chain(b[0], b[2], Point::ZERO, &BonePose::new(), 1., 128)
        .unwrap();
    assert!(result.error.is_finite());
}
#[test]
fn persistent_ik_runs_before_correctives_and_overlapping_constraints_are_rejected() {
    let (mut d, mut h, n, _, b) = scene();
    h.execute(
        &mut d,
        "IK",
        Edit::NewControl(NewControl::Ik {
            name: "Target".into(),
            root: b[0],
            tip: b[2],
            position: [70., 45.],
        }),
    )
    .unwrap();
    h.execute(
        &mut d,
        "Driver",
        Edit::NewControl(NewControl::Corrective {
            name: "Solved angle".into(),
            node: n,
            bone: b[2],
            rest_angle: 0.,
            full_angle: 1.,
        }),
    )
    .unwrap();
    let frame = d.evaluate_frame(FrameTime::frame(0)).unwrap();
    assert!(frame.pose.contains_key(&b[2]));
    let before = d.controls.clone();
    assert!(
        h.execute(
            &mut d,
            "Overlap",
            Edit::NewControl(NewControl::Ik {
                name: "Overlap".into(),
                root: b[1],
                tip: b[2],
                position: [50., 50.]
            })
        )
        .is_err()
    );
    assert_eq!(d.controls, before);
}
#[test]
fn switch_keys_are_discrete_and_select_only_direct_children() {
    let (mut d, mut h, n, _, _) = scene();
    h.execute(
        &mut d,
        "Copy",
        Edit::DuplicateLayer {
            node: n,
            linked_geometry: false,
        },
    )
    .unwrap();
    let second = d.root.children().unwrap()[1].id;
    let group = d.root.id;
    h.execute(
        &mut d,
        "Switch",
        Edit::NewControl(NewControl::Switch { group }),
    )
    .unwrap();
    key(
        &mut d,
        &mut h,
        Channel::SwitchChild(group),
        0,
        AnimValue::Choice(Some(n)),
        Interpolation::Smooth,
    );
    key(
        &mut d,
        &mut h,
        Channel::SwitchChild(group),
        10,
        AnimValue::Choice(Some(second)),
        Interpolation::Smooth,
    );
    let a = d.evaluate_frame(FrameTime::frame(9)).unwrap();
    assert!(a.root.find(n).unwrap().visible && !a.root.find(second).unwrap().visible);
    let a = d.evaluate_frame(FrameTime::frame(10)).unwrap();
    assert!(!a.root.find(n).unwrap().visible && a.root.find(second).unwrap().visible);
    assert!(
        h.execute(
            &mut d,
            "Bad choice",
            Edit::SetAnimationKey {
                target: Channel::SwitchChild(group),
                frame: 4,
                value: AnimValue::Choice(Some(999999)),
                interpolation: Interpolation::Step
            }
        )
        .is_err()
    );
}
#[test]
fn point_tracks_and_controls_survive_deep_copy_and_structural_undo() {
    let (mut d, mut h, n, g, b) = scene();
    let p = d.geometries[&g].contours[0].start;
    key(
        &mut d,
        &mut h,
        Channel::PointOffset { node: n, point: p },
        0,
        AnimValue::Vector([2., 3.]),
        Interpolation::Linear,
    );
    h.execute(
        &mut d,
        "Driver",
        Edit::NewControl(NewControl::Corrective {
            name: "C".into(),
            node: n,
            bone: b[0],
            rest_angle: 0.,
            full_angle: 1.,
        }),
    )
    .unwrap();
    h.execute(
        &mut d,
        "Mesh",
        Edit::NewControl(NewControl::Mesh {
            node: n,
            columns: 2,
            rows: 2,
        }),
    )
    .unwrap();
    h.execute(
        &mut d,
        "Copy",
        Edit::DuplicateLayer {
            node: n,
            linked_geometry: false,
        },
    )
    .unwrap();
    let copy = d.root.children().unwrap()[1].id;
    assert!(d.controls.meshes.values().any(|m| m.node == copy));
    assert!(
        d.animation
            .tracks
            .values()
            .any(|t| matches!(t.target,Channel::PointOffset {node,..} if node==copy))
    );
    d.validate().unwrap();
    let original = d.clone();
    h.execute(&mut d, "Delete", Edit::DeleteLayer { node: n })
        .unwrap();
    d.validate().unwrap();
    h.undo(&mut d).unwrap();
    assert_eq!(d.controls, original.controls);
    assert_eq!(d.animation, original.animation);
    h.execute(&mut d, "Delete bone", Edit::DeleteBone(b[0]))
        .unwrap();
    assert!(d.controls.correctives.is_empty());
    h.undo(&mut d).unwrap();
    assert_eq!(d.controls, original.controls);
}
#[test]
fn deleting_actions_prunes_clip_weight_tracks_and_undo_restores_ids() {
    let (mut d, mut h, _, _, b) = scene();
    key(
        &mut d,
        &mut h,
        Channel::BoneAngle(b[0]),
        0,
        AnimValue::Angle(0.2),
        Interpolation::Linear,
    );
    let t = d.animation.track(&Channel::BoneAngle(b[0])).unwrap().id;
    h.execute(
        &mut d,
        "Capture",
        Edit::NewControl(NewControl::Action {
            name: "A".into(),
            tracks: vec![t],
        }),
    )
    .unwrap();
    let action = *d.controls.actions.keys().next().unwrap();
    h.execute(
        &mut d,
        "Clip",
        Edit::NewControl(NewControl::Clip { action, start: 0 }),
    )
    .unwrap();
    let clip = *d.controls.clips.keys().next().unwrap();
    key(
        &mut d,
        &mut h,
        Channel::ActionWeight(clip),
        0,
        AnimValue::Scalar(0.5),
        Interpolation::Linear,
    );
    let controls = d.controls.clone();
    let animation = d.animation.clone();
    h.execute(
        &mut d,
        "Delete",
        Edit::DeleteControl {
            kind: ControlKind::Action,
            id: action,
        },
    )
    .unwrap();
    assert!(d.controls.clips.is_empty());
    assert!(d.animation.track(&Channel::ActionWeight(clip)).is_none());
    h.undo(&mut d).unwrap();
    assert_eq!(d.controls, controls);
    assert_eq!(d.animation, animation);
    d.validate().unwrap();
}
#[test]
fn advanced_evaluation_is_stateless_and_preserves_authored_data() {
    let (mut d, mut h, n, _, b) = scene();
    h.execute(
        &mut d,
        "Driver",
        Edit::NewControl(NewControl::Corrective {
            name: "C".into(),
            node: n,
            bone: b[0],
            rest_angle: 0.,
            full_angle: -1.,
        }),
    )
    .unwrap();
    key(
        &mut d,
        &mut h,
        Channel::BoneAngle(b[0]),
        0,
        AnimValue::Angle(0.),
        Interpolation::Bezier(CurveEase::default()),
    );
    key(
        &mut d,
        &mut h,
        Channel::BoneAngle(b[0]),
        60,
        AnimValue::Angle(-1.),
        Interpolation::Linear,
    );
    let original = serde_json::to_vec(&d).unwrap();
    let expected = d.evaluate_frame(FrameTime::frame(37)).unwrap();
    for f in [60, 0, 3, 37, 1, 59] {
        let _ = d.evaluate_frame(FrameTime::frame(f)).unwrap();
    }
    assert_eq!(
        d.evaluate_frame(FrameTime::new(74, 2).unwrap()).unwrap(),
        expected
    );
    assert_eq!(serde_json::to_vec(&d).unwrap(), original);
}

#[test]
fn persistent_chain_bend_preference_prevents_elbow_side_flips() {
    let (d, _, _, _, bones) = scene();
    for positive in [false, true] {
        for y in [10., 20., 35., 45., 35., 20., 10.] {
            let pose = std::collections::BTreeMap::from([
                (bones[0], -0.3),
                (bones[1], if positive { -0.6 } else { 0.6 }),
            ]);
            let solution = d
                .skeleton
                .solve_chain_with(
                    bones[0],
                    bones[2],
                    Point::new(85., y),
                    &pose,
                    ChainSettings {
                        max_stretch: 1.,
                        iterations: 128,
                        bend: Some(positive),
                    },
                )
                .unwrap();
            assert_eq!(solution.pose[&bones[1]] >= -1e-9, positive);
            assert!(
                solution.error < 0.2,
                "bend {positive}, y {y}, residual {}",
                solution.error
            );
        }
    }
}
