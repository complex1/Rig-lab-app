use kurbo::Point;
use scene_core::*;
fn fixture() -> (Document, History, Id) {
    let mut d = Document::new("Space", 640, 400).unwrap();
    let mut h = History::default();
    h.execute(
        &mut d,
        "Cube",
        SceneEdit::Geometry {
            mesh: Geometry3D::cube(120.).unwrap(),
            original: None,
        }
        .into(),
    )
    .unwrap();
    let id = *d
        .scene
        .spatial
        .as_ref()
        .unwrap()
        .meshes
        .keys()
        .next()
        .unwrap();
    (d, h, id)
}
#[test]
fn plane_projection_matches_legacy_when_tilt_is_zero_and_inverts_tilted_points() {
    let (mut d, _, id) = fixture();
    d.scene
        .spatial
        .as_mut()
        .unwrap()
        .poses
        .get_mut(&id)
        .unwrap()
        .tilt = [0., 0.];
    d.scene.camera.position = [12., -23.];
    d.scene.camera.roll = 0.2;
    d.scene.camera.zoom = 1.3;
    d.scene.planes.get_mut(&id).unwrap().depth = 100.;
    for keep in [false, true] {
        d.scene.planes.get_mut(&id).unwrap().keep_size = keep;
        let e = d.evaluate_frame(FrameTime::frame(0)).unwrap();
        for p in [Point::new(200., 150.), Point::new(400., 230.)] {
            let legacy = e.projection(&d, id).unwrap() * p;
            let actual = e.projected_point(&d, id, p).unwrap();
            assert!((legacy - actual).hypot() < 1e-8);
        }
    }
    d.scene
        .spatial
        .as_mut()
        .unwrap()
        .poses
        .get_mut(&id)
        .unwrap()
        .tilt = [0.4, -0.3];
    let e = d.evaluate_frame(FrameTime::frame(0)).unwrap();
    for p in [Point::new(250., 160.), Point::new(380., 240.)] {
        let screen = e.projected_point(&d, id, p).unwrap();
        assert!((e.unprojected_point(&d, id, screen).unwrap() - p).hypot() < 1e-8);
    }
}
#[test]
fn spatial_channels_key_sample_actions_and_remove_with_pose() {
    let (mut d, mut h, id) = fixture();
    for (channel, value) in [
        (Channel::LayerPitch(id), AnimValue::Angle(0.7)),
        (Channel::LayerYaw(id), AnimValue::Angle(-0.4)),
        (Channel::LayerScaleZ(id), AnimValue::Scalar(1.5)),
        (Channel::CameraFocus, AnimValue::Scalar(1300.)),
        (Channel::CameraAperture, AnimValue::Scalar(16.)),
    ] {
        h.execute(
            &mut d,
            "Key",
            Edit::SetAnimationKey {
                target: channel,
                frame: 20,
                value,
                interpolation: Interpolation::Linear,
            },
        )
        .unwrap();
    }
    let e = d.evaluate_frame(FrameTime::frame(20)).unwrap();
    let p = &e.scene.spatial.as_ref().unwrap().poses[&id];
    assert_eq!(p.tilt, [0.7, -0.4]);
    assert_eq!(p.z_scale, 1.5);
    assert_eq!(e.scene.spatial.as_ref().unwrap().focus.distance, 1300.);
    assert_eq!(e.scene.spatial.as_ref().unwrap().focus.aperture, 16.);
    let before = d.clone();
    h.execute(&mut d, "Delete", Edit::DeleteLayer { node: id })
        .unwrap();
    assert!(d.scene.spatial.as_ref().unwrap().meshes.is_empty());
    assert!(d.animation.track(&Channel::LayerPitch(id)).is_none());
    h.undo(&mut d).unwrap();
    assert_eq!(d, before);
}
#[test]
fn invalid_geometry_and_oversized_canvas_fail_without_ids_or_resources() {
    for bad in 0..4 {
        let mut d = Document::new("Bounds", if bad == 3 { 3000 } else { 640 }, 400).unwrap();
        let mut mesh = Geometry3D::cube(100.).unwrap();
        match bad {
            0 => mesh.vertices[0][0] = f64::NAN,
            1 => mesh.triangles[0] = [0, 0, 0],
            2 => mesh.triangles[0] = [0, 1, 9000],
            _ => {}
        }
        let before = d.clone();
        assert!(
            History::default()
                .execute(
                    &mut d,
                    "Import",
                    SceneEdit::Geometry {
                        mesh,
                        original: Some(Asset {
                            name: "source.obj".into(),
                            bytes: b"source".to_vec()
                        })
                    }
                    .into()
                )
                .is_err()
        );
        assert_eq!(d, before);
    }
}
#[test]
fn copying_geometry_remaps_pose_channels_and_source_ownership() {
    let (mut d, mut h, id) = fixture();
    h.execute(
        &mut d,
        "Key",
        Edit::SetAnimationKey {
            target: Channel::LayerYaw(id),
            frame: 12,
            value: AnimValue::Angle(0.8),
            interpolation: Interpolation::Linear,
        },
    )
    .unwrap();
    h.execute(
        &mut d,
        "Copy",
        Edit::DuplicateLayer {
            node: id,
            linked_geometry: false,
        },
    )
    .unwrap();
    let copy = *d
        .scene
        .spatial
        .as_ref()
        .unwrap()
        .meshes
        .keys()
        .find(|n| **n != id)
        .unwrap();
    assert_eq!(
        d.scene.spatial.as_ref().unwrap().meshes[&copy],
        d.scene.spatial.as_ref().unwrap().meshes[&id]
    );
    assert!(d.animation.track(&Channel::LayerYaw(copy)).is_some());
    let original = d.scene.spatial.as_ref().unwrap().poses[&id].clone();
    let mut pose = original.clone();
    pose.tilt[0] = 0.1;
    h.execute(
        &mut d,
        "Pose",
        SceneEdit::Pose3D {
            node: copy,
            pose: Some(pose),
        }
        .into(),
    )
    .unwrap();
    assert_eq!(d.scene.spatial.as_ref().unwrap().poses[&id], original);
}
#[test]
fn near_clipping_is_allowed_but_invalid_clip_configuration_is_atomic() {
    let (mut d, mut h, id) = fixture();
    let mut settings = d.scene.clone();
    settings.camera.distance = 100.;
    settings.planes.get_mut(&id).unwrap().depth = -100.;
    h.execute(
        &mut d,
        "Cross near plane",
        SceneEdit::Set(Box::new(settings)).into(),
    )
    .unwrap();
    d.evaluate_frame(FrameTime::frame(0)).unwrap();
    let before = d.clone();
    let mut settings = d.scene.clone();
    settings.spatial.as_mut().unwrap().near = 200.;
    settings.spatial.as_mut().unwrap().far = 100.;
    assert!(
        h.execute(
            &mut d,
            "Bad clip",
            SceneEdit::Set(Box::new(settings)).into()
        )
        .is_err()
    );
    assert_eq!(d, before);
}
#[test]
fn original_obj_bytes_are_retained_and_library_capture_is_explicitly_rejected() {
    let mut d = Document::new("OBJ", 640, 400).unwrap();
    let bytes = b"v 0 0 0\nv 1 0 0\nv 0 1 0\nf 1 2 3\n".to_vec();
    let mut h = History::default();
    h.execute(
        &mut d,
        "Import",
        SceneEdit::Geometry {
            mesh: Geometry3D::cube(100.).unwrap(),
            original: Some(Asset {
                name: "original.obj".into(),
                bytes: bytes.clone(),
            }),
        }
        .into(),
    )
    .unwrap();
    let id = *d
        .scene
        .spatial
        .as_ref()
        .unwrap()
        .meshes
        .keys()
        .next()
        .unwrap();
    let hash = &d.media.sources[&id].original;
    assert_eq!(d.media.originals[hash].bytes, bytes);
    assert!(d.artwork_fragment(id).is_err());
    let before = d.clone();
    h.undo(&mut d).unwrap();
    assert!(d.media.originals.is_empty());
    h.redo(&mut d).unwrap();
    assert_eq!(d, before);
}
#[test]
fn typed_rotation_and_focus_ranges_reject_nonfinite_or_wrong_values() {
    let (mut d, mut h, id) = fixture();
    for (target, value) in [
        (Channel::LayerPitch(id), AnimValue::Angle(f64::NAN)),
        (Channel::LayerScaleZ(id), AnimValue::Scalar(0.)),
        (Channel::CameraFocus, AnimValue::Scalar(0.)),
        (Channel::CameraAperture, AnimValue::Scalar(100.)),
        (Channel::LayerYaw(id), AnimValue::Vector([0., 0.])),
    ] {
        let before = d.clone();
        assert!(
            h.execute(
                &mut d,
                "Invalid",
                Edit::SetAnimationKey {
                    target,
                    frame: 5,
                    value,
                    interpolation: Interpolation::Linear
                }
            )
            .is_err()
        );
        assert_eq!(d, before);
    }
}
