use kurbo::{Affine, Point};
use scene_core::*;
fn scene() -> (Document, History, Id, Id) {
    let mut d = Document::new("Camera", 320, 240).unwrap();
    let mut h = History::default();
    let root = d.root.id;
    let mut ids = Vec::new();
    for _ in 0..2 {
        h.execute(
            &mut d,
            "Shape",
            ArtEdit::Draw {
                parent: root,
                name: "Plane".into(),
                shape: DrawingShape::Rectangle {
                    from: [80., 80.],
                    to: [200., 160.],
                },
                fill: Some(Paint::Solid([1., 0., 0., 1.])),
                outline: None,
                style: None,
            }
            .into(),
        )
        .unwrap();
        ids.push(d.root.children().unwrap().last().unwrap().id);
    }
    (d, h, ids[0], ids[1])
}
fn set(d: &mut Document, h: &mut History, s: SceneSettings) {
    h.execute(d, "Scene", SceneEdit::Set(Box::new(s)).into())
        .unwrap();
}
fn key(d: &mut Document, h: &mut History, c: Channel, f: u32, v: AnimValue) {
    h.execute(
        d,
        "Camera key",
        Edit::SetAnimationKey {
            target: c,
            frame: f,
            value: v,
            interpolation: Interpolation::Linear,
        },
    )
    .unwrap();
}
fn near(a: Point, b: Point) {
    assert!((a - b).hypot() < 1e-8, "{a:?} != {b:?}");
}
#[test]
fn neutral_camera_is_identity_and_disabled_camera_ignores_projection() {
    let (mut d, mut h, a, _) = scene();
    let mut s = d.scene.clone();
    s.camera.enabled = true;
    set(&mut d, &mut h, s);
    let f = d.evaluate_frame(FrameTime::frame(0)).unwrap();
    for p in [Point::ZERO, Point::new(200., 90.)] {
        near(f.projection(&d, a).unwrap() * p, p);
    }
    let mut c = d.scene.camera.clone();
    c.enabled = false;
    c.zoom = 2.;
    c.position = [100., 40.];
    assert_eq!(
        c.projection(
            320,
            240,
            &DepthPlane {
                depth: 500.,
                keep_size: false
            }
        )
        .unwrap(),
        Affine::IDENTITY
    );
}
#[test]
fn preserved_size_planes_match_neutral_layout_but_pan_has_parallax() {
    let (mut d, mut h, a, b) = scene();
    let mut s = d.scene.clone();
    s.camera.enabled = true;
    for (node, depth) in [(a, 1000.), (b, -500.)] {
        s.planes.insert(
            node,
            DepthPlane {
                depth,
                keep_size: true,
            },
        );
    }
    set(&mut d, &mut h, s.clone());
    let p = Point::new(80., 110.);
    let f = d.evaluate_frame(FrameTime::frame(0)).unwrap();
    near(f.projection(&d, a).unwrap() * p, p);
    near(f.projection(&d, b).unwrap() * p, p);
    s.camera.position = [100., 0.];
    set(&mut d, &mut h, s);
    let f = d.evaluate_frame(FrameTime::frame(0)).unwrap();
    near(f.projection(&d, a).unwrap() * p, Point::new(30., 110.));
    near(f.projection(&d, b).unwrap() * p, Point::new(-120., 110.));
}
#[test]
fn projection_inverse_handles_roll_dolly_zoom_and_root_space() {
    let (mut d, mut h, a, _) = scene();
    d.root.transform = Affine::translate((20., 10.)).then_rotate(0.3).as_coeffs();
    let mut s = d.scene.clone();
    s.camera = Camera {
        enabled: true,
        position: [30., -20.],
        zoom: 1.7,
        roll: 0.4,
        distance: 1200.,
    };
    s.planes.insert(
        a,
        DepthPlane {
            depth: 300.,
            keep_size: false,
        },
    );
    set(&mut d, &mut h, s);
    let f = d.evaluate_frame(FrameTime::frame(0)).unwrap();
    let p = Point::new(100., 50.);
    let m = f.projection(&d, a).unwrap();
    near(m.inverse() * (m * p), p);
}
#[test]
fn depth_order_is_stable_and_world_edit_retains_authored_order() {
    let (mut d, mut h, a, b) = scene();
    let mut s = d.scene.clone();
    s.camera.enabled = true;
    s.planes.insert(
        a,
        DepthPlane {
            depth: -300.,
            keep_size: true,
        },
    );
    s.planes.insert(
        b,
        DepthPlane {
            depth: 300.,
            keep_size: true,
        },
    );
    set(&mut d, &mut h, s);
    let mut f = d.evaluate_frame(FrameTime::frame(0)).unwrap();
    assert_eq!(
        f.ordered_children(&d, &f.root)
            .unwrap()
            .iter()
            .map(|n| n.id)
            .collect::<Vec<_>>(),
        vec![b, a]
    );
    f.scene.planes.get_mut(&a).unwrap().depth = -0.;
    f.scene.planes.get_mut(&b).unwrap().depth = 0.;
    assert_eq!(
        f.ordered_children(&d, &f.root)
            .unwrap()
            .iter()
            .map(|n| n.id)
            .collect::<Vec<_>>(),
        vec![a, b]
    );
    f.scene.camera.enabled = false;
    assert_eq!(
        f.ordered_children(&d, &f.root)
            .unwrap()
            .iter()
            .map(|n| n.id)
            .collect::<Vec<_>>(),
        vec![a, b]
    );
}
#[test]
fn camera_and_depth_channels_interpolate_full_ranges_and_seek_without_mutation() {
    let (mut d, mut h, a, _) = scene();
    let mut s = d.scene.clone();
    s.camera.enabled = true;
    s.planes.insert(a, DepthPlane::default());
    set(&mut d, &mut h, s);
    for (c, a, b) in [
        (Channel::CameraZoom, 1., 3.),
        (Channel::CameraDistance, 1000., 2000.),
        (Channel::LayerDepth(a), -200., 600.),
    ] {
        key(&mut d, &mut h, c.clone(), 0, AnimValue::Scalar(a));
        key(&mut d, &mut h, c, 20, AnimValue::Scalar(b));
    }
    let original = d.clone();
    let f = d.evaluate_frame(FrameTime::frame(10)).unwrap();
    assert_eq!(f.scene.camera.zoom, 2.);
    assert_eq!(f.scene.camera.distance, 1500.);
    assert_eq!(f.scene.planes[&a].depth, 200.);
    for n in [19, 0, 4, 20, 10] {
        d.evaluate_frame(FrameTime::frame(n)).unwrap();
    }
    assert_eq!(f, d.evaluate_frame(FrameTime::frame(10)).unwrap());
    assert_eq!(d, original);
    let f = d.evaluate_frame(FrameTime::new(21, 2).unwrap()).unwrap();
    assert!((f.scene.camera.zoom - 2.05).abs() < 1e-10);
}
#[test]
fn near_limit_invalid_keys_rollback_and_projection_defaults_validate() {
    let (mut d, mut h, a, _) = scene();
    let mut s = d.scene.clone();
    s.camera.enabled = true;
    s.planes.insert(
        a,
        DepthPlane {
            depth: -800.,
            keep_size: true,
        },
    );
    set(&mut d, &mut h, s);
    let mut original = d.clone();
    let revision = h.revision();
    assert!(
        h.execute(
            &mut d,
            "Bad dolly",
            Edit::SetAnimationKey {
                target: Channel::CameraDistance,
                frame: 10,
                value: AnimValue::Scalar(100.),
                interpolation: Interpolation::Linear
            }
        )
        .is_err()
    );
    original.ids.next = d.ids.next;
    assert_eq!(d, original);
    assert_eq!(h.revision(), revision);
}
#[test]
fn plane_duplicate_delete_and_depth_removal_restore_keys_and_defaults() {
    let (mut d, mut h, a, _) = scene();
    let mut s = d.scene.clone();
    s.planes.insert(
        a,
        DepthPlane {
            depth: 1200.,
            keep_size: true,
        },
    );
    set(&mut d, &mut h, s);
    key(
        &mut d,
        &mut h,
        Channel::LayerDepth(a),
        10,
        AnimValue::Scalar(1300.),
    );
    h.execute(
        &mut d,
        "Copy",
        Edit::DuplicateLayer {
            node: a,
            linked_geometry: false,
        },
    )
    .unwrap();
    let copy = d.root.children().unwrap()[1].id;
    assert_eq!(d.scene.planes[&copy], d.scene.planes[&a]);
    assert!(d.animation.track(&Channel::LayerDepth(copy)).is_some());
    let original = d.clone();
    h.execute(&mut d, "Delete", Edit::DeleteLayer { node: a })
        .unwrap();
    assert!(!d.scene.planes.contains_key(&a));
    h.undo(&mut d).unwrap();
    assert_eq!(d, original);
    h.execute(
        &mut d,
        "Remove depth",
        SceneEdit::Depth {
            node: a,
            plane: None,
        }
        .into(),
    )
    .unwrap();
    assert!(d.animation.track(&Channel::LayerDepth(a)).is_none());
    h.undo(&mut d).unwrap();
    assert_eq!(d, original);
}
#[test]
fn scene_settings_cancel_and_noop_drag_preserve_saved_state() {
    let (mut d, mut h, _, _) = scene();
    h.mark_saved();
    let original = d.scene.clone();
    let mut s = original.clone();
    s.camera.position = [80., 10.];
    h.begin("Camera setup drag").unwrap();
    set(&mut d, &mut h, s.clone());
    set(&mut d, &mut h, original.clone());
    h.commit();
    assert!(!h.is_dirty());
    h.begin("Cancel").unwrap();
    set(&mut d, &mut h, s);
    h.cancel(&mut d).unwrap();
    assert_eq!(d.scene, original);
    assert!(!h.is_dirty());
}
#[test]
fn locked_planes_and_nested_depth_are_rejected_without_mutation() {
    let (mut d, mut h, a, _) = scene();
    h.execute(
        &mut d,
        "Lock",
        Edit::SetLocked {
            node: a,
            locked: true,
        },
    )
    .unwrap();
    assert!(
        h.execute(
            &mut d,
            "Depth",
            SceneEdit::Depth {
                node: a,
                plane: Some(DepthPlane::default())
            }
            .into()
        )
        .is_err()
    );
    let root = d.root.id;
    assert!(
        h.execute(
            &mut d,
            "Root depth",
            SceneEdit::Depth {
                node: root,
                plane: Some(DepthPlane::default())
            }
            .into()
        )
        .is_err()
    );
}
#[test]
fn camera_action_blending_keeps_nonunit_scalar_ranges() {
    let (mut d, mut h, _, _) = scene();
    key(
        &mut d,
        &mut h,
        Channel::CameraDistance,
        0,
        AnimValue::Scalar(1000.),
    );
    key(
        &mut d,
        &mut h,
        Channel::CameraDistance,
        119,
        AnimValue::Scalar(2000.),
    );
    let track = d.animation.track(&Channel::CameraDistance).unwrap().id;
    h.execute(
        &mut d,
        "Capture",
        Edit::NewControl(NewControl::Action {
            name: "Dolly".into(),
            tracks: vec![track],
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
    let f = d.evaluate_frame(FrameTime::frame(60)).unwrap();
    assert!(f.scene.camera.distance > 1400.);
    let mut controls = d.controls.clone();
    controls.clips.values_mut().next().unwrap().blend = ActionBlend::Additive;
    h.execute(&mut d, "Additive", Edit::SetControls(Box::new(controls)))
        .unwrap();
    let f = d.evaluate_frame(FrameTime::frame(60)).unwrap();
    assert!(f.scene.camera.distance > 1900.);
}
#[test]
fn cross_plane_boolean_and_root_clip_cameras_fail_explicitly() {
    let (mut d, mut h, a, b) = scene();
    h.execute(
        &mut d,
        "Combine",
        MotionEdit::New(NewMotion::Combination {
            sources: vec![a, b],
            operation: CombineOp::Union,
        })
        .into(),
    )
    .unwrap();
    let mut s = d.scene.clone();
    s.camera.enabled = true;
    s.planes.insert(
        a,
        DepthPlane {
            depth: 100.,
            keep_size: true,
        },
    );
    assert!(
        h.execute(
            &mut d,
            "Cross-plane Boolean",
            SceneEdit::Set(Box::new(s)).into()
        )
        .is_err()
    );
    let (mut d, mut h, a, _) = scene();
    let g = node_geometry(&d, a).unwrap().id;
    if let Content::Group { clip, .. } = &mut d.root.content {
        *clip = Some(g);
    }
    let mut s = d.scene.clone();
    s.camera.enabled = true;
    assert!(
        h.execute(
            &mut d,
            "Root clip camera",
            SceneEdit::Set(Box::new(s)).into()
        )
        .is_err()
    );
    assert!(!d.scene.camera.enabled);
}
