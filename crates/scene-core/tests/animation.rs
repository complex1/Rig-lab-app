use scene_core::*;
use std::{
    collections::{BTreeMap, BTreeSet},
    f64::consts::PI,
};
#[test]
fn layer_scale_composes_after_rotation_and_preserves_reflected_rest_axes() {
    use scene_core::kurbo::Affine;
    let (mut d, mut h, _, n, _) = scene();
    d.root.find_mut(n).unwrap().transform = [-1.2, 0.2, 0.3, 0.8, 25., 35.];
    let rest = d.root.find(n).unwrap().transform;
    for (target, value) in [
        (Channel::LayerPosition(n), AnimValue::Vector([80., 90.])),
        (Channel::LayerRotation(n), AnimValue::Angle(0.6)),
        (Channel::LayerScale(n), AnimValue::Vector([2., 0.5])),
    ] {
        h.execute(
            &mut d,
            "Key",
            Edit::SetAnimationKey {
                target,
                frame: 24,
                value,
                interpolation: Interpolation::Linear,
            },
        )
        .unwrap();
    }
    let f = d.evaluate_frame(FrameTime::frame(24)).unwrap();
    let mut base = rest;
    base[4] = 80.;
    base[5] = 90.;
    let expected =
        (Affine::new(base) * Affine::rotate(0.6) * Affine::scale_non_uniform(2., 0.5)).as_coeffs();
    let actual = f.root.find(n).unwrap().transform;
    for (a, b) in actual.into_iter().zip(expected) {
        assert!((a - b).abs() < 1e-9);
    }
    assert_eq!(d.root.find(n).unwrap().transform, rest);
    let middle = d.evaluate_frame(FrameTime::frame(12)).unwrap();
    assert_eq!(
        middle.values[&Channel::LayerScale(n)],
        AnimValue::Vector([1.5, 0.75])
    );
    assert!(Affine::new(actual).determinant() < 0.);
    for invalid in [[0., 1.], [-1., 1.], [f64::NAN, 1.], [1001., 1.]] {
        assert!(!valid_value(
            &Channel::LayerScale(n),
            &AnimValue::Vector(invalid)
        ));
    }
    let clipped = interpolate_channel(
        &Channel::LayerScale(n),
        &AnimValue::Vector([1., 1.]),
        &AnimValue::Vector([2., 0.5]),
        -10.,
        RotationPath::Unwrapped,
    );
    assert!(matches!(clipped,AnimValue::Vector([x,y]) if x>=0.001&&y>=0.001));
}
fn scene() -> (Document, History, Id, Id, Id) {
    let mut doc = Document::new("Animation", 320, 240).unwrap();
    let mut h = History::default();
    let bone = doc.ids.next;
    h.execute(
        &mut doc,
        "Bone",
        Edit::CreateBone {
            parent: None,
            head: [50., 50.],
            tip: [120., 50.],
            name: "Arm".into(),
        },
    )
    .unwrap();
    let geometry = doc
        .add_geometry(&Curve(vec![
            CurveCommand::Move([20., 20.]),
            CurveCommand::Line([50., 20.]),
            CurveCommand::Line([50., 50.]),
            CurveCommand::Close,
        ]))
        .unwrap();
    let node = doc.ids.allocate().unwrap();
    doc.root.children_mut().unwrap().push(Node {
        id: node,
        name: "Shape".into(),
        source_id: String::new(),
        visible: true,
        locked: false,
        transform: IDENTITY,
        content: Content::Path {
            geometry,
            fill: Some(Paint::Solid([1., 0., 0., 1.])),
            outline: None,
            even_odd: false,
            stroke_first: false,
            bound: false,
        },
    });
    let root = doc.root.id;
    h.execute(
        &mut doc,
        "Group",
        Edit::NewGroup {
            parent: root,
            name: "Group".into(),
        },
    )
    .unwrap();
    let group = doc.root.children().unwrap().last().unwrap().id;
    (doc, h, bone, node, group)
}
fn key(
    doc: &mut Document,
    h: &mut History,
    target: Channel,
    frame: u32,
    value: AnimValue,
    interpolation: Interpolation,
) {
    h.execute(
        doc,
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
fn ids(doc: &Document, target: &Channel) -> BTreeSet<Id> {
    doc.animation
        .track(target)
        .unwrap()
        .keys
        .iter()
        .map(|k| k.id)
        .collect()
}
#[test]
fn rational_samples_have_exact_endpoints_and_random_seek_determinism() {
    let (mut d, mut h, b, _, _) = scene();
    let t = Channel::BoneAngle(b);
    key(
        &mut d,
        &mut h,
        t.clone(),
        0,
        AnimValue::Angle(0.),
        Interpolation::Linear,
    );
    key(
        &mut d,
        &mut h,
        t,
        24,
        AnimValue::Angle(1.2),
        Interpolation::Smooth,
    );
    let before = d.clone();
    let expected = d.evaluate_frame(FrameTime::frame(12)).unwrap();
    assert!((expected.pose[&b] - 0.6).abs() < 1e-12);
    assert_eq!(
        expected,
        d.evaluate_frame(FrameTime::new(120, 10).unwrap()).unwrap()
    );
    for frame in [0, 120, 3, 24, 12, 119, 1, 12] {
        let _ = d.evaluate_frame(FrameTime::frame(frame)).unwrap();
    }
    assert_eq!(expected, d.evaluate_frame(FrameTime::frame(12)).unwrap());
    assert_eq!(before, d);
    assert_eq!(
        d.evaluate_frame(FrameTime::frame(24)).unwrap().pose[&b],
        1.2
    );
    assert!(
        d.evaluate_frame(FrameTime {
            numerator: 1,
            denominator: 0
        })
        .is_err()
    );
}
#[test]
fn step_smooth_and_shortest_angles_have_declared_semantics() {
    let (mut d, mut h, b, _, _) = scene();
    let t = Channel::BoneAngle(b);
    key(
        &mut d,
        &mut h,
        t.clone(),
        0,
        AnimValue::Angle(170f64.to_radians()),
        Interpolation::Linear,
    );
    key(
        &mut d,
        &mut h,
        t.clone(),
        20,
        AnimValue::Angle(-170f64.to_radians()),
        Interpolation::Linear,
    );
    assert!(d.evaluate_frame(FrameTime::frame(10)).unwrap().pose[&b].abs() < 1e-10);
    let track = d.animation.track(&t).unwrap().id;
    h.execute(
        &mut d,
        "Shortest",
        Edit::SetRotationPath {
            track,
            path: RotationPath::Shortest,
        },
    )
    .unwrap();
    assert!((d.evaluate_frame(FrameTime::frame(10)).unwrap().pose[&b] - PI).abs() < 1e-10);
    let first = d.animation.track(&t).unwrap().keys[0].id;
    h.execute(
        &mut d,
        "Step",
        Edit::EditAnimationKeys {
            ids: BTreeSet::from([first]),
            operation: KeyOperation::Interpolation(Interpolation::Step),
        },
    )
    .unwrap();
    assert_eq!(
        d.evaluate_frame(FrameTime::frame(19)).unwrap().pose[&b],
        170f64.to_radians()
    );
    h.execute(
        &mut d,
        "Smooth",
        Edit::EditAnimationKeys {
            ids: BTreeSet::from([first]),
            operation: KeyOperation::Interpolation(Interpolation::Smooth),
        },
    )
    .unwrap();
    let sample = d
        .animation
        .track(&t)
        .unwrap()
        .sample(FrameTime::frame(5))
        .unwrap();
    let AnimValue::Angle(value) = sample else {
        panic!()
    };
    assert!((value - (170f64.to_radians() + 20f64.to_radians() * 0.15625)).abs() < 1e-10);
}
#[test]
fn all_layer_value_types_evaluate_without_mutating_authored_resources() {
    let (mut d, mut h, _, n, g) = scene();
    for (target, a, b) in [
        (
            Channel::LayerPosition(n),
            AnimValue::Vector([0., 0.]),
            AnimValue::Vector([100., 40.]),
        ),
        (
            Channel::LayerRotation(n),
            AnimValue::Angle(0.),
            AnimValue::Angle(PI),
        ),
        (
            Channel::GroupOpacity(g),
            AnimValue::Scalar(1.),
            AnimValue::Scalar(0.2),
        ),
        (
            Channel::FillColor(n),
            AnimValue::Color([1., 0., 0., 1.]),
            AnimValue::Color([0., 0., 1., 0.5]),
        ),
    ] {
        key(&mut d, &mut h, target.clone(), 0, a, Interpolation::Linear);
        key(&mut d, &mut h, target, 10, b, Interpolation::Linear);
    }
    key(
        &mut d,
        &mut h,
        Channel::LayerVisible(n),
        8,
        AnimValue::Bool(false),
        Interpolation::Smooth,
    );
    let before = d.clone();
    let f = d.evaluate_frame(FrameTime::frame(5)).unwrap();
    let node = f.root.find(n).unwrap();
    assert_eq!([node.transform[4], node.transform[5]], [50., 20.]);
    assert!((node.transform[0]).abs() < 1e-9);
    assert!(node.visible);
    assert!(
        !d.evaluate_frame(FrameTime::frame(8))
            .unwrap()
            .root
            .find(n)
            .unwrap()
            .visible
    );
    let Content::Path {
        fill: Some(Paint::Solid(c)),
        ..
    } = node.content
    else {
        panic!()
    };
    assert_eq!(c, [0.5, 0., 0.5, 0.75]);
    assert_eq!(d, before);
}
#[test]
fn wrong_types_invalid_targets_and_invalid_shots_roll_back() {
    let (mut d, mut h, b, n, _) = scene();
    let before = d.animation.clone();
    for (target, value) in [
        (Channel::BoneAngle(b), AnimValue::Scalar(1.)),
        (Channel::GroupOpacity(n), AnimValue::Scalar(0.5)),
        (Channel::BoneAngle(99999), AnimValue::Angle(1.)),
        (Channel::LayerPosition(n), AnimValue::Vector([f64::NAN, 0.])),
    ] {
        assert!(
            h.execute(
                &mut d,
                "Invalid",
                Edit::SetAnimationKey {
                    target,
                    frame: 4,
                    value,
                    interpolation: Interpolation::Linear
                }
            )
            .is_err()
        );
        assert_eq!(d.animation, before);
    }
    assert!(
        h.execute(
            &mut d,
            "Bad shot",
            Edit::SetShot(Shot {
                start: 10,
                end: 10,
                fps_num: 24,
                fps_den: 1
            })
        )
        .is_err()
    );
    assert!(FrameTime::new(1, 0).is_err());
}
#[test]
fn auto_key_anchors_and_manual_key_policy_are_explicit() {
    let (mut d, mut h, b, _, _) = scene();
    let pose = BTreeMap::from([(b, 0.8)]);
    assert!(
        h.execute(
            &mut d,
            "Auto off",
            Edit::KeyPose {
                frame: 24,
                pose: pose.clone(),
                create: false,
                only_changed: true
            }
        )
        .is_err()
    );
    assert!(d.animation.tracks.is_empty());
    h.execute(
        &mut d,
        "Auto",
        Edit::KeyPose {
            frame: 24,
            pose: pose.clone(),
            create: true,
            only_changed: true,
        },
    )
    .unwrap();
    let t = d.animation.track(&Channel::BoneAngle(b)).unwrap();
    assert_eq!(
        t.keys.iter().map(|k| k.frame).collect::<Vec<_>>(),
        vec![0, 24]
    );
    h.execute(
        &mut d,
        "Existing key",
        Edit::KeyPose {
            frame: 24,
            pose: BTreeMap::from([(b, 1.)]),
            create: false,
            only_changed: true,
        },
    )
    .unwrap();
    assert_eq!(d.evaluate_frame(FrameTime::frame(24)).unwrap().pose[&b], 1.);
}
#[test]
fn pose_drag_is_one_undo_and_cancellation_restores_tracks() {
    let (mut d, mut h, b, _, _) = scene();
    let start = h.undo_len();
    let before = d.animation.clone();
    h.begin("Pose").unwrap();
    for a in [0.2, 0.5, 0.9] {
        h.execute(
            &mut d,
            "Auto",
            Edit::KeyPose {
                frame: 20,
                pose: BTreeMap::from([(b, a)]),
                create: true,
                only_changed: true,
            },
        )
        .unwrap();
    }
    h.commit();
    assert_eq!(h.undo_len(), start + 1);
    h.undo(&mut d).unwrap();
    assert_eq!(d.animation, before);
    h.redo(&mut d).unwrap();
    let keyed = d.animation.clone();
    h.begin("Cancel").unwrap();
    h.execute(
        &mut d,
        "Auto",
        Edit::KeyPose {
            frame: 20,
            pose: BTreeMap::from([(b, 1.4)]),
            create: true,
            only_changed: true,
        },
    )
    .unwrap();
    h.cancel(&mut d).unwrap();
    assert_eq!(d.animation, keyed);
}
#[test]
fn key_move_collision_is_atomic_and_move_duplicate_delete_undo_keep_ids() {
    let (mut d, mut h, b, _, _) = scene();
    let t = Channel::BoneAngle(b);
    for f in [0, 10, 20] {
        key(
            &mut d,
            &mut h,
            t.clone(),
            f,
            AnimValue::Angle(f as f64 * 0.01),
            Interpolation::Linear,
        );
    }
    let selected = BTreeSet::from([d.animation.track(&t).unwrap().keys[1].id]);
    let before = d.animation.clone();
    assert!(
        h.execute(
            &mut d,
            "Collision",
            Edit::EditAnimationKeys {
                ids: selected.clone(),
                operation: KeyOperation::Move(10)
            }
        )
        .is_err()
    );
    assert_eq!(d.animation, before);
    h.execute(
        &mut d,
        "Move",
        Edit::EditAnimationKeys {
            ids: selected.clone(),
            operation: KeyOperation::Move(3),
        },
    )
    .unwrap();
    assert_eq!(d.animation.track(&t).unwrap().keys[1].frame, 13);
    h.undo(&mut d).unwrap();
    assert_eq!(d.animation, before);
    h.execute(
        &mut d,
        "Copy",
        Edit::EditAnimationKeys {
            ids: selected.clone(),
            operation: KeyOperation::Duplicate(4),
        },
    )
    .unwrap();
    assert_eq!(d.animation.track(&t).unwrap().keys.len(), 4);
    let copied = d.animation.clone();
    h.undo(&mut d).unwrap();
    h.redo(&mut d).unwrap();
    assert_eq!(d.animation, copied);
    let all = ids(&d, &t);
    h.execute(
        &mut d,
        "Delete",
        Edit::EditAnimationKeys {
            ids: all,
            operation: KeyOperation::Delete,
        },
    )
    .unwrap();
    assert!(d.animation.tracks.is_empty());
    h.undo(&mut d).unwrap();
    assert_eq!(d.animation, copied);
}
#[test]
fn multi_track_collisions_and_negative_moves_do_not_partially_apply() {
    let (mut d, mut h, b, n, _) = scene();
    for target in [Channel::BoneAngle(b), Channel::LayerRotation(n)] {
        for f in [0, 10] {
            key(
                &mut d,
                &mut h,
                target.clone(),
                f,
                AnimValue::Angle(0.2),
                Interpolation::Smooth,
            );
        }
    }
    let selected = d.animation.tracks.values().map(|t| t.keys[0].id).collect();
    let before = d.animation.clone();
    assert!(
        h.execute(
            &mut d,
            "Negative",
            Edit::EditAnimationKeys {
                ids: selected,
                operation: KeyOperation::Move(-1)
            }
        )
        .is_err()
    );
    assert_eq!(d.animation, before);
}
#[test]
fn node_copy_deletion_and_bone_branch_undo_restore_animation_dependencies() {
    let (mut d, mut h, b, n, _) = scene();
    key(
        &mut d,
        &mut h,
        Channel::LayerPosition(n),
        12,
        AnimValue::Vector([30., 40.]),
        Interpolation::Linear,
    );
    key(
        &mut d,
        &mut h,
        Channel::BoneAngle(b),
        12,
        AnimValue::Angle(0.7),
        Interpolation::Smooth,
    );
    let before = d.animation.clone();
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
    assert!(d.animation.track(&Channel::LayerPosition(copy)).is_some());
    d.validate().unwrap();
    h.undo(&mut d).unwrap();
    assert_eq!(d.animation, before);
    h.execute(&mut d, "Delete", Edit::DeleteLayer { node: n })
        .unwrap();
    assert!(d.animation.track(&Channel::LayerPosition(n)).is_none());
    h.undo(&mut d).unwrap();
    assert_eq!(d.animation, before);
    h.execute(&mut d, "Delete bone", Edit::DeleteBone(b))
        .unwrap();
    assert!(d.animation.track(&Channel::BoneAngle(b)).is_none());
    h.undo(&mut d).unwrap();
    assert_eq!(d.animation, before);
    d.validate().unwrap();
}
#[test]
fn rational_fps_playback_has_no_accumulated_drift_and_ranges_are_half_open() {
    let shot = Shot {
        start: 10,
        end: 130,
        fps_num: 24000,
        fps_den: 1001,
    };
    shot.validate().unwrap();
    assert_eq!(shot.playback_frame(10, 1_001_000_000, false), 34);
    assert_eq!(shot.playback_frame(10, 5_005_000_000, true), 10);
    assert_eq!(shot.playback_frame(10, u128::MAX, false), 129);
    let shot = Shot::default();
    assert_eq!(shot.count(), 120);
    assert_eq!(shot.playback_frame(0, 5_000_000_000, true), 0);
    assert_eq!(shot.playback_frame(0, 5_000_000_000, false), 119);
}
#[test]
fn trimming_a_shot_keeps_off_range_keys_and_round_trips() {
    let (mut d, mut h, b, _, _) = scene();
    key(
        &mut d,
        &mut h,
        Channel::BoneAngle(b),
        100,
        AnimValue::Angle(1.),
        Interpolation::Linear,
    );
    h.execute(
        &mut d,
        "Trim",
        Edit::SetShot(Shot {
            start: 10,
            end: 30,
            fps_num: 30000,
            fps_den: 1001,
        }),
    )
    .unwrap();
    assert!(
        d.animation
            .track(&Channel::BoneAngle(b))
            .unwrap()
            .keys
            .iter()
            .any(|k| k.frame == 100)
    );
    let bytes = serde_json::to_vec(&d).unwrap();
    let loaded: Document = serde_json::from_slice(&bytes).unwrap();
    loaded.validate().unwrap();
    assert_eq!(d, loaded);
}

#[test]
fn animated_root_moves_bound_artwork_and_rig_together_under_nonuniform_base_transform() {
    use kurbo::{Affine, Point};
    let (mut d, mut h, b, n, _) = scene();
    let root = d.root.id;
    h.execute(
        &mut d,
        "Base mirror",
        Edit::SetTransform {
            node: root,
            transform: (Affine::translate((100., 20.)) * Affine::scale_non_uniform(-1.2, 0.8))
                .as_coeffs(),
        },
    )
    .unwrap();
    h.execute(
        &mut d,
        "Rigid bind",
        Edit::SetSkinBinding {
            node: n,
            binding: Some(Binding::Rigid(b)),
        },
    )
    .unwrap();
    key(
        &mut d,
        &mut h,
        Channel::BoneAngle(b),
        0,
        AnimValue::Angle(0.7),
        Interpolation::Linear,
    );
    key(
        &mut d,
        &mut h,
        Channel::LayerPosition(root),
        0,
        AnimValue::Vector([160., 50.]),
        Interpolation::Linear,
    );
    key(
        &mut d,
        &mut h,
        Channel::LayerRotation(root),
        0,
        AnimValue::Angle(0.3),
        Interpolation::Linear,
    );
    let frame = d.evaluate_frame(FrameTime::frame(0)).unwrap();
    let motion = d.scene_motion(&frame.root);
    let source = d.skeleton.skin_matrices(&frame.pose).unwrap();
    let evaluated = d.scene_skin_matrices(&frame.root, &frame.pose).unwrap();
    let p = Point::new(30., 30.);
    let expected = motion * source[&b] * d.world_transform(n).unwrap() * p;
    let actual = evaluated[&b] * frame.root.world_transform(n).unwrap() * p;
    assert!((expected - actual).hypot() < 1e-9);
}
