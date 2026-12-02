use kurbo::{Affine, Point};
use scene_core::*;
fn edit(d: &mut Document, h: &mut History, e: impl Into<Edit>) {
    h.execute(d, "Test", e.into()).unwrap();
}
fn fixture(model: TrackingModel) -> (Document, History, Id, Id, Id) {
    let mut d = Document::new("Tracked surface", 720, 480).unwrap();
    let mut h = History::default();
    let root = d.root.id;
    edit(
        &mut d,
        &mut h,
        TrackingEdit::Import {
            parent: root,
            start: 0,
            video: DecodedVideo {
                name: "Original fixture".into(),
                width: 360,
                height: 240,
                fps_num: 24,
                fps_den: 1,
                frames: vec![
                    include_bytes!("../../../fixtures/tracking/tr1-surface.png").to_vec();
                    4
                ],
            },
        },
    );
    let video = *d.tracking.videos.keys().next().unwrap();
    edit(
        &mut d,
        &mut h,
        ArtEdit::Draw {
            parent: root,
            name: "Attachment".into(),
            shape: DrawingShape::Rectangle {
                from: [0., 0.],
                to: [100., 60.],
            },
            fill: Some(Paint::Solid([0., 0.7, 0.6, 1.])),
            outline: None,
            style: None,
        },
    );
    let target = d.root.children().unwrap().last().unwrap().id;
    let seed = [[70., 60.], [190., 60.], [190., 140.], [70., 140.]];
    let samples = (0..4)
        .map(|frame| {
            let f = frame as f64;
            let matrix = Affine::translate((130. + f * 4., 100. + f * 2.))
                * Affine::rotate(f * 0.1)
                * Affine::scale(1. + f * 0.03)
                * Affine::translate((-130., -100.));
            let mut corners = seed.map(|p| {
                let p = matrix * point(p);
                [p.x, p.y]
            });
            if model == TrackingModel::Planar {
                corners[2][0] -= f * 3.;
                corners[2][1] += f * 2.;
            }
            let center = ProjectiveMap::new(corners)
                .unwrap()
                .project(Point::new(0.5, 0.5))
                .unwrap();
            TrackingSample {
                frame,
                position: [center.x, center.y],
                score: 0.95,
                review: Review::Accepted,
                corrected: false,
                transform: Some(TrackingTransform {
                    corners,
                    signal: TrackingSignal::Tracked,
                    features: 40,
                    inliers: 36,
                    residual: 0.2,
                }),
            }
        })
        .collect();
    let draft = TrackingDraft {
        id: 0,
        video,
        name: "Surface".into(),
        signature: d.tracking.videos[&video].signature(&d.animation.shot),
        seed_frame: 0,
        seed: [130., 100.],
        radius: 8,
        search: 24,
        samples,
        target: Some(target),
        preserve_offset: false,
        offset: [0., 0.],
        region: Some(TrackingRegion {
            version: 1,
            model,
            corners: seed,
        }),
    };
    edit(&mut d, &mut h, TrackingEdit::AddDraft(draft));
    let id = *d.tracking.drafts.keys().next().unwrap();
    (d, h, video, target, id)
}
fn bake(d: &mut Document, h: &mut History, id: Id) -> anyhow::Result<bool> {
    h.execute(
        d,
        "Bake",
        TrackingEdit::Bake {
            draft: id,
            start: 0,
            end: 4,
        }
        .into(),
    )
}
#[test]
fn similarity_bakes_three_channels_exactly_and_undo_redo_preserves_identity() {
    let (mut d, mut h, _, target, id) = fixture(TrackingModel::Similarity);
    let before = d.clone();
    bake(&mut d, &mut h, id).unwrap();
    for f in 0..4 {
        let e = d.evaluate_frame(FrameTime::frame(f)).unwrap();
        let m = e.root.find(target).unwrap().transform;
        let x = f as f64;
        assert!((m[4] - (130. + 4. * x + 180.)).abs() < 1e-8);
        assert!((m[5] - (100. + 2. * x + 120.)).abs() < 1e-8);
        assert!((m[0] - (x * 0.1).cos() * (1. + x * 0.03)).abs() < 1e-8);
        assert!((m[1] - (x * 0.1).sin() * (1. + x * 0.03)).abs() < 1e-8);
    }
    assert!(d.animation.track(&Channel::LayerScale(target)).is_some());
    let baked = d.clone();
    h.undo(&mut d).unwrap();
    let mut comparable = d.clone();
    comparable.ids = before.ids.clone();
    assert_eq!(comparable, before);
    h.redo(&mut d).unwrap();
    assert_eq!(d, baked);
}
#[test]
fn planar_bakes_four_corners_with_camera_depth_and_parent_animation() {
    let (mut d, mut h, video, target, id) = fixture(TrackingModel::Planar);
    let mut scene = d.scene.clone();
    scene.camera.enabled = true;
    scene.planes.insert(target, DepthPlane::default());
    edit(&mut d, &mut h, SceneEdit::Set(Box::new(scene)));
    edit(
        &mut d,
        &mut h,
        Edit::SetAnimationKey {
            target: Channel::CameraRoll,
            frame: 3,
            value: AnimValue::Angle(0.12),
            interpolation: Interpolation::Linear,
        },
    );
    edit(
        &mut d,
        &mut h,
        Edit::SetAnimationKey {
            target: Channel::CameraZoom,
            frame: 3,
            value: AnimValue::Scalar(1.3),
            interpolation: Interpolation::Linear,
        },
    );
    edit(
        &mut d,
        &mut h,
        Edit::SetAnimationKey {
            target: Channel::LayerDepth(target),
            frame: 3,
            value: AnimValue::Scalar(100.),
            interpolation: Interpolation::Linear,
        },
    );
    bake(&mut d, &mut h, id).unwrap();
    for f in 0..4 {
        let e = d.evaluate_frame(FrameTime::frame(f)).unwrap();
        let q = &e.quads[&target];
        for (i, p) in [[0., 0.], [100., 0.], [100., 60.], [0., 60.]]
            .into_iter()
            .enumerate()
        {
            let actual = e.projection(&d, target).unwrap()
                * e.root.world_transform(target).unwrap()
                * q.warp(point(p)).unwrap();
            let expected = e.projection(&d, d.tracking.videos[&video].image).unwrap()
                * e.video_point(
                    &d,
                    video,
                    point(
                        d.tracking.drafts[&id].samples[f as usize]
                            .transform
                            .as_ref()
                            .unwrap()
                            .corners[i],
                    ),
                )
                .unwrap();
            assert!(
                (actual - expected).hypot() < 1e-7,
                "{f} {i} {actual:?} {expected:?}"
            );
        }
    }
}
#[test]
fn planar_preserve_offset_keeps_initial_artwork_and_existing_outside_keys() {
    let (mut d, mut h, _, target, id) = fixture(TrackingModel::Planar);
    edit(
        &mut d,
        &mut h,
        Edit::SetTransform {
            node: target,
            transform: Affine::translate((300., 210.)).as_coeffs(),
        },
    );
    edit(
        &mut d,
        &mut h,
        MotionEdit::New(NewMotion::Quad { node: target }),
    );
    let quad = *d.motion.quads.keys().next().unwrap();
    edit(
        &mut d,
        &mut h,
        Edit::SetAnimationKey {
            target: Channel::QuadCorner { id: quad, index: 0 },
            frame: 10,
            value: AnimValue::Vector([2., 3.]),
            interpolation: Interpolation::Linear,
        },
    );
    let outside = d
        .animation
        .track(&Channel::QuadCorner { id: quad, index: 0 })
        .unwrap()
        .keys
        .last()
        .unwrap()
        .clone();
    let mut t = d.tracking.drafts[&id].clone();
    t.preserve_offset = true;
    edit(&mut d, &mut h, TrackingEdit::UpdateDraft(t));
    let initial = d.evaluate_frame(FrameTime::frame(0)).unwrap().quads[&target].clone();
    bake(&mut d, &mut h, id).unwrap();
    assert_eq!(
        d.animation
            .track(&Channel::QuadCorner { id: quad, index: 0 })
            .unwrap()
            .keys
            .last()
            .unwrap(),
        &outside
    );
    let current = d.evaluate_frame(FrameTime::frame(0)).unwrap().quads[&target].clone();
    for (a, b) in initial.source.corners.iter().zip(current.source.corners) {
        assert!((point(*a) - point(b)).hypot() < 1e-7);
    }
}
#[test]
fn pending_rejected_stale_locked_and_missing_samples_fail_atomically() {
    for case in 0..5 {
        let (mut d, mut h, video, target, id) = fixture(TrackingModel::Planar);
        match case {
            0 => d.tracking.drafts.get_mut(&id).unwrap().samples[1].review = Review::Pending,
            1 => d.tracking.drafts.get_mut(&id).unwrap().samples[1].review = Review::Rejected,
            2 => d.tracking.videos.get_mut(&video).unwrap().start = 1,
            3 => d.root.find_mut(target).unwrap().locked = true,
            _ => {
                d.tracking.drafts.get_mut(&id).unwrap().samples.remove(1);
            }
        }
        let before = d.clone();
        assert!(bake(&mut d, &mut h, id).is_err());
        assert_eq!(d, before);
    }
}
#[test]
fn malformed_region_diagnostics_and_false_similarity_fail_without_allocating() {
    for case in 0..5 {
        let (mut d, mut h, _, _, id) = fixture(TrackingModel::Similarity);
        let mut draft = d.tracking.drafts[&id].clone();
        draft.id = 0;
        match case {
            0 => draft.region.as_mut().unwrap().version = 2,
            1 => draft.samples[1].transform.as_mut().unwrap().inliers = 65,
            2 => draft.samples[1].transform.as_mut().unwrap().corners[1][1] += 1.,
            3 => draft.samples[1].transform.as_mut().unwrap().signal = TrackingSignal::Occluded,
            _ => draft.samples[1].position[0] += 1.,
        }
        let before = d.clone();
        assert!(
            h.execute(&mut d, "Invalid", TrackingEdit::AddDraft(draft).into())
                .is_err()
        );
        assert_eq!(d, before);
    }
}
#[test]
fn corrections_reset_review_and_analysis_metrics_cannot_be_rewritten() {
    let (mut d, mut h, _, _, id) = fixture(TrackingModel::Planar);
    let mut t = d.tracking.drafts[&id].clone();
    t.samples[1].score = 1.;
    let before = d.clone();
    assert!(
        h.execute(&mut d, "Rewrite", TrackingEdit::UpdateDraft(t).into())
            .is_err()
    );
    assert_eq!(d, before);
    let mut t = d.tracking.drafts[&id].clone();
    let s = &mut t.samples[1];
    s.transform.as_mut().unwrap().corners[1][0] += 2.;
    let p = ProjectiveMap::new(s.transform.as_ref().unwrap().corners)
        .unwrap()
        .project(Point::new(0.5, 0.5))
        .unwrap();
    s.position = [p.x, p.y];
    s.corrected = true;
    assert!(
        h.execute(
            &mut d,
            "Correct but accepted",
            TrackingEdit::UpdateDraft(t.clone()).into()
        )
        .is_err()
    );
    assert_eq!(d, before);
    t.samples[1].review = Review::Pending;
    edit(&mut d, &mut h, TrackingEdit::UpdateDraft(t));
    assert!(bake(&mut d, &mut h, id).is_err());
    let mut t = d.tracking.drafts[&id].clone();
    t.samples[1].review = Review::Accepted;
    edit(&mut d, &mut h, TrackingEdit::UpdateDraft(t));
    bake(&mut d, &mut h, id).unwrap();
}
#[test]
fn similarity_refuses_camera_parent_shear_instead_of_dropping_it() {
    let (mut d, mut h, video, _, id) = fixture(TrackingModel::Similarity);
    let image = d.tracking.videos[&video].image;
    edit(
        &mut d,
        &mut h,
        Edit::SetTransform {
            node: image,
            transform: Affine::scale_non_uniform(2., 1.).as_coeffs(),
        },
    );
    let before = d.clone();
    assert!(bake(&mut d, &mut h, id).is_err());
    assert_eq!(d, before);
}
#[test]
fn copies_remap_drafts_and_target_deletion_retains_review() {
    let (mut d, mut h, video, target, id) = fixture(TrackingModel::Planar);
    let group = d.tracking.videos[&video].group;
    edit(
        &mut d,
        &mut h,
        Edit::DuplicateLayer {
            node: group,
            linked_geometry: false,
        },
    );
    assert_eq!(d.tracking.drafts.len(), 2);
    let copy = d.tracking.drafts.values().find(|t| t.id != id).unwrap();
    assert!(copy.target.is_none());
    assert_eq!(copy.region, d.tracking.drafts[&id].region);
    edit(&mut d, &mut h, Edit::DeleteLayer { node: target });
    assert_eq!(d.tracking.drafts[&id].target, None);
    h.undo(&mut d).unwrap();
    assert_eq!(d.tracking.drafts[&id].target, Some(target));
}

#[test]
fn similarity_rotation_unwraps_across_pi_and_preserves_outside_rotation_keys() {
    let (mut d, mut h, _, target, id) = fixture(TrackingModel::Similarity);
    let region = d.tracking.drafts[&id].region.as_ref().unwrap().corners;
    for (s, angle) in d
        .tracking
        .drafts
        .get_mut(&id)
        .unwrap()
        .samples
        .iter_mut()
        .zip([0., 3., 3.2, 3.4])
    {
        let matrix = Affine::translate((130., 100.))
            * Affine::rotate(angle)
            * Affine::translate((-130., -100.));
        s.transform.as_mut().unwrap().corners = region.map(|p| {
            let p = matrix * point(p);
            [p.x, p.y]
        });
        s.position = [130., 100.];
    }
    edit(
        &mut d,
        &mut h,
        Edit::SetAnimationKey {
            target: Channel::LayerRotation(target),
            frame: 10,
            value: AnimValue::Angle(0.5),
            interpolation: Interpolation::Linear,
        },
    );
    // Anchor the first pose at zero; the outside key must not affect the initial orientation.
    edit(
        &mut d,
        &mut h,
        Edit::SetAnimationKey {
            target: Channel::LayerRotation(target),
            frame: 0,
            value: AnimValue::Angle(0.),
            interpolation: Interpolation::Linear,
        },
    );
    let outside = d
        .animation
        .track(&Channel::LayerRotation(target))
        .unwrap()
        .keys
        .last()
        .unwrap()
        .clone();
    bake(&mut d, &mut h, id).unwrap();
    let track = d.animation.track(&Channel::LayerRotation(target)).unwrap();
    for (key, angle) in track.keys.iter().take(4).zip([0., 3., 3.2, 3.4]) {
        let AnimValue::Angle(v) = key.value else {
            panic!()
        };
        assert!((v - angle).abs() < 1e-8);
    }
    assert_eq!(track.keys.last().unwrap(), &outside);
}
