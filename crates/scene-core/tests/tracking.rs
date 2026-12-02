use kurbo::{Affine, Point};
use scene_core::*;
fn source() -> DecodedVideo {
    DecodedVideo {
        name: "Original test footage".into(),
        width: 8,
        height: 8,
        fps_num: 24,
        fps_den: 1,
        frames: vec![
            include_bytes!("../../../fixtures/tracking/red.png").to_vec(),
            include_bytes!("../../../fixtures/tracking/blue.png").to_vec(),
            include_bytes!("../../../fixtures/tracking/red.png").to_vec(),
        ],
    }
}
fn scene() -> (Document, History, Id, Id) {
    let mut d = Document::new("Tracking", 320, 240).unwrap();
    let mut h = History::default();
    let parent = d.root.id;
    h.execute(
        &mut d,
        "Import",
        TrackingEdit::Import {
            parent,
            start: 12,
            video: source(),
        }
        .into(),
    )
    .unwrap();
    let video = *d.tracking.videos.keys().next().unwrap();
    h.execute(
        &mut d,
        "Target",
        ArtEdit::Draw {
            parent,
            name: "Target".into(),
            shape: DrawingShape::Ellipse {
                from: [-2., -2.],
                to: [2., 2.],
            },
            fill: Some(Paint::Solid([0., 1., 0., 1.])),
            outline: None,
            style: None,
        }
        .into(),
    )
    .unwrap();
    let target = d.root.children().unwrap().last().unwrap().id;
    (d, h, video, target)
}
fn draft(d: &Document, video: Id, target: Id) -> TrackingDraft {
    TrackingDraft {
        region: None,
        id: 0,
        video,
        name: "Reviewed".into(),
        signature: d.tracking.videos[&video].signature(&d.animation.shot),
        seed_frame: 12,
        seed: [4., 4.],
        radius: 4,
        search: 8,
        samples: (12..15)
            .map(|frame| TrackingSample {
                frame,
                position: [(frame - 10) as f64, 4.],
                score: 0.98,
                review: Review::Accepted,
                corrected: false,
                transform: None,
            })
            .collect(),
        target: Some(target),
        preserve_offset: false,
        offset: [0., 0.],
    }
}
fn add(d: &mut Document, h: &mut History, video: Id, target: Id) -> Id {
    let t = draft(d, video, target);
    h.execute(d, "Draft", TrackingEdit::AddDraft(t).into())
        .unwrap();
    *d.tracking.drafts.keys().next().unwrap()
}
#[test]
fn import_deduplicates_frames_and_undo_redo_has_no_asset_leaks() {
    let mut d = Document::new("Video", 64, 64).unwrap();
    let original = d.clone();
    let mut h = History::default();
    let parent = d.root.id;
    h.execute(
        &mut d,
        "Import",
        TrackingEdit::Import {
            parent,
            start: 0,
            video: source(),
        }
        .into(),
    )
    .unwrap();
    assert_eq!(d.assets.len(), 2);
    assert_eq!(d.tracking.videos.len(), 1);
    let saved = d.clone();
    h.undo(&mut d).unwrap();
    let mut original = original;
    original.ids.next = d.ids.next;
    assert_eq!(d, original);
    h.redo(&mut d).unwrap();
    assert_eq!(d, saved);
    d.validate().unwrap();
}
#[test]
fn footage_samples_rational_rate_and_hides_outside_trim_without_mutation() {
    let (mut d, mut h, id, _) = scene();
    let v = d.tracking.videos[&id].clone();
    let original = d.clone();
    let frame = d.evaluate_frame(FrameTime::frame(13)).unwrap();
    assert!(
        matches!(&frame.root.find(v.image).unwrap().content,Content::Image{asset,..}if asset==&v.frames[1])
    );
    assert!(
        !d.evaluate_frame(FrameTime::frame(11))
            .unwrap()
            .root
            .find(v.group)
            .unwrap()
            .visible
    );
    assert!(
        !d.evaluate_frame(FrameTime::frame(15))
            .unwrap()
            .root
            .find(v.group)
            .unwrap()
            .visible
    );
    assert_eq!(d, original);
    let mut shot = d.animation.shot.clone();
    shot.fps_num = 48;
    h.execute(&mut d, "Rate", Edit::SetShot(shot)).unwrap();
    assert_eq!(v.frame_at(&d.animation.shot, FrameTime::frame(14)), Some(1));
    assert_eq!(
        v.frame_at(&d.animation.shot, FrameTime::new(27, 2).unwrap()),
        Some(0)
    );
    assert_eq!(v.end_frame(&d.animation.shot).unwrap(), 18);
}
#[test]
fn deletion_removes_all_video_frames_and_undo_restores_review_target_and_ids() {
    let (mut d, mut h, id, target) = scene();
    add(&mut d, &mut h, id, target);
    let original = d.clone();
    let group = d.tracking.videos[&id].group;
    h.execute(&mut d, "Delete video", Edit::DeleteLayer { node: group })
        .unwrap();
    assert!(d.tracking.videos.is_empty() && d.tracking.drafts.is_empty() && d.assets.is_empty());
    h.undo(&mut d).unwrap();
    assert_eq!(d, original);
}
#[test]
fn source_copy_shares_frames_remaps_drafts_and_clears_external_target() {
    let (mut d, mut h, id, target) = scene();
    add(&mut d, &mut h, id, target);
    let group = d.tracking.videos[&id].group;
    h.execute(
        &mut d,
        "Copy reference",
        Edit::DuplicateLayer {
            node: group,
            linked_geometry: false,
        },
    )
    .unwrap();
    assert_eq!(d.assets.len(), 2);
    let copy = d.tracking.videos.values().find(|v| v.id != id).unwrap();
    let t = d
        .tracking
        .drafts
        .values()
        .find(|t| t.video == copy.id)
        .unwrap();
    assert!(t.target.is_none() && t.is_current(&d));
    assert_ne!(copy.group, group);
    let copygroup = copy.group;
    h.execute(&mut d, "Remove first", Edit::DeleteLayer { node: group })
        .unwrap();
    assert_eq!(d.assets.len(), 2);
    h.execute(
        &mut d,
        "Remove second",
        Edit::DeleteLayer { node: copygroup },
    )
    .unwrap();
    assert!(d.assets.is_empty());
}
#[test]
fn reference_timing_changes_make_reviews_stale_and_block_bake() {
    let (mut d, mut h, id, target) = scene();
    let track = add(&mut d, &mut h, id, target);
    let mut v = d.tracking.videos[&id].clone();
    v.start = 20;
    h.execute(
        &mut d,
        "Move reference",
        TrackingEdit::UpdateVideo(v).into(),
    )
    .unwrap();
    assert!(!d.tracking.drafts[&track].is_current(&d));
    let original = d.clone();
    assert!(
        h.execute(
            &mut d,
            "Stale bake",
            TrackingEdit::Bake {
                draft: track,
                start: 12,
                end: 15
            }
            .into()
        )
        .is_err()
    );
    assert_eq!(d, original);
    h.undo(&mut d).unwrap();
    assert!(d.tracking.drafts[&track].is_current(&d));
}
#[test]
fn unreviewed_or_rejected_gaps_never_create_partial_keys() {
    let (mut d, mut h, id, target) = scene();
    let mut t = draft(&d, id, target);
    t.samples[1].review = Review::Pending;
    h.execute(&mut d, "Draft", TrackingEdit::AddDraft(t).into())
        .unwrap();
    let track = *d.tracking.drafts.keys().next().unwrap();
    let before = d.clone();
    assert!(
        h.execute(
            &mut d,
            "Unreviewed bake",
            TrackingEdit::Bake {
                draft: track,
                start: 12,
                end: 15
            }
            .into()
        )
        .is_err()
    );
    assert_eq!(d, before);
    let mut t = d.tracking.drafts[&track].clone();
    t.samples[1].review = Review::Rejected;
    h.execute(&mut d, "Reject", TrackingEdit::UpdateDraft(t).into())
        .unwrap();
    assert!(
        h.execute(
            &mut d,
            "Rejected bake",
            TrackingEdit::Bake {
                draft: track,
                start: 12,
                end: 15
            }
            .into()
        )
        .is_err()
    );
    assert!(d.animation.tracks.is_empty());
}
#[test]
fn baked_positions_match_video_pixels_and_undo_keeps_ordinary_keys() {
    let (mut d, mut h, id, target) = scene();
    let track = add(&mut d, &mut h, id, target);
    let before = d.clone();
    let samples = d.tracking.drafts[&track].samples.clone();
    h.execute(
        &mut d,
        "Bake reviewed",
        TrackingEdit::Bake {
            draft: track,
            start: 12,
            end: 15,
        }
        .into(),
    )
    .unwrap();
    let t = d.animation.track(&Channel::LayerPosition(target)).unwrap();
    assert_eq!(t.keys.len(), 4);
    for s in samples {
        let f = d.evaluate_frame(FrameTime::frame(s.frame)).unwrap();
        let expected = f
            .tracked_target_position(&d, id, target, s.position)
            .unwrap();
        let p = f.root.find(target).unwrap().transform;
        assert!((Point::new(p[4], p[5]) - expected).hypot() < 1e-9);
    }
    h.undo(&mut d).unwrap();
    let mut before = before;
    before.ids.next = d.ids.next;
    assert_eq!(d, before);
}
#[test]
fn camera_planes_root_motion_and_quad_are_included_in_bake() {
    let (mut d, mut h, id, target) = scene();
    let v = d.tracking.videos[&id].clone();
    let mut scene = d.scene.clone();
    scene.camera = Camera {
        enabled: true,
        position: [35., 10.],
        zoom: 1.3,
        roll: 0.1,
        distance: 900.,
    };
    scene.planes.insert(
        v.group,
        DepthPlane {
            depth: 500.,
            keep_size: true,
        },
    );
    h.execute(&mut d, "Camera", SceneEdit::Set(Box::new(scene)).into())
        .unwrap();
    d.root.transform = Affine::translate((20., 15.)).as_coeffs();
    h.execute(
        &mut d,
        "Quad",
        MotionEdit::New(NewMotion::Quad { node: v.image }).into(),
    )
    .unwrap();
    let mut m = d.motion.clone();
    m.quads.values_mut().next().unwrap().corners = [[0., 0.], [10., 1.], [9., 9.], [0., 8.]];
    h.execute(&mut d, "Warp", MotionEdit::Set(Box::new(m)).into())
        .unwrap();
    let track = add(&mut d, &mut h, id, target);
    h.execute(
        &mut d,
        "Bake",
        TrackingEdit::Bake {
            draft: track,
            start: 12,
            end: 15,
        }
        .into(),
    )
    .unwrap();
    for s in &d.tracking.drafts[&track].samples {
        let f = d.evaluate_frame(FrameTime::frame(s.frame)).unwrap();
        let source =
            f.projection(&d, v.image).unwrap() * f.video_point(&d, id, point(s.position)).unwrap();
        let actual = f.projection(&d, target).unwrap()
            * f.root.world_transform(target).unwrap()
            * Point::ZERO;
        assert!((source - actual).hypot() < 1e-8);
    }
}
#[test]
fn target_deletion_retains_review_and_source_undo_restores_link() {
    let (mut d, mut h, id, target) = scene();
    let track = add(&mut d, &mut h, id, target);
    h.execute(&mut d, "Remove target", Edit::DeleteLayer { node: target })
        .unwrap();
    assert_eq!(d.tracking.drafts[&track].target, None);
    h.undo(&mut d).unwrap();
    assert_eq!(d.tracking.drafts[&track].target, Some(target));
}
#[test]
fn invalid_targets_locks_and_reference_child_reparent_rollback() {
    let (mut d, mut h, id, target) = scene();
    let group = d.tracking.videos[&id].group;
    let image = d.tracking.videos[&id].image;
    let mut t = draft(&d, id, group);
    t.target = Some(group);
    h.execute(&mut d, "Draft", TrackingEdit::AddDraft(t).into())
        .unwrap();
    let track = *d.tracking.drafts.keys().next().unwrap();
    assert!(
        h.execute(
            &mut d,
            "Feedback",
            TrackingEdit::Bake {
                draft: track,
                start: 12,
                end: 15
            }
            .into()
        )
        .is_err()
    );
    let root = d.root.id;
    let before = d.clone();
    assert!(
        h.execute(
            &mut d,
            "Detach source",
            Edit::ReparentLayer {
                node: image,
                parent: root,
                index: 0
            }
        )
        .is_err()
    );
    assert_eq!(d, before);
    h.execute(
        &mut d,
        "Lock",
        Edit::SetLocked {
            node: target,
            locked: true,
        },
    )
    .unwrap();
    let mut t = d.tracking.drafts[&track].clone();
    t.target = Some(target);
    h.execute(&mut d, "Target", TrackingEdit::UpdateDraft(t).into())
        .unwrap();
    assert!(
        h.execute(
            &mut d,
            "Locked bake",
            TrackingEdit::Bake {
                draft: track,
                start: 12,
                end: 15
            }
            .into()
        )
        .is_err()
    );
}
#[test]
fn trimmed_setup_uses_in_frame_and_malformed_import_leaves_no_resources() {
    let (mut d, mut h, id, _) = scene();
    let mut v = d.tracking.videos[&id].clone();
    v.source_in = 1;
    h.execute(&mut d, "Trim", TrackingEdit::UpdateVideo(v.clone()).into())
        .unwrap();
    assert!(d.artwork_fragment(v.group).is_err());
    assert!(d.artwork_fragment(v.image).is_err());
    let f = EvaluatedFrame::base(&d, d.root.clone(), d.skeleton.pose.clone());
    assert!(
        matches!(&f.root.find(v.image).unwrap().content,Content::Image{asset,..}if asset==&v.frames[1])
    );
    let mut original = d.clone();
    let mut video = source();
    video.frames[1] = vec![1, 2, 3];
    let parent = d.root.id;
    assert!(
        h.execute(
            &mut d,
            "Broken import",
            TrackingEdit::Import {
                parent,
                start: 0,
                video
            }
            .into()
        )
        .is_err()
    );
    original.ids.next = d.ids.next;
    assert_eq!(d, original);
}
#[test]
fn preserve_offset_retains_placement_and_extra_offset_is_in_target_parent_units() {
    let (mut d, mut h, id, target) = scene();
    h.execute(
        &mut d,
        "Placement",
        Edit::SetTransform {
            node: target,
            transform: Affine::translate((10., 20.)).as_coeffs(),
        },
    )
    .unwrap();
    let mut t = draft(&d, id, target);
    t.preserve_offset = true;
    t.offset = [3., 4.];
    h.execute(&mut d, "Draft", TrackingEdit::AddDraft(t).into())
        .unwrap();
    let track = *d.tracking.drafts.keys().next().unwrap();
    h.execute(
        &mut d,
        "Bake",
        TrackingEdit::Bake {
            draft: track,
            start: 12,
            end: 15,
        }
        .into(),
    )
    .unwrap();
    for (frame, x) in [(12, 13.), (13, 14.), (14, 15.)] {
        let f = d.evaluate_frame(FrameTime::frame(frame)).unwrap();
        let m = f.root.find(target).unwrap().transform;
        assert!((m[4] - x).abs() < 1e-9 && (m[5] - 24.).abs() < 1e-9);
    }
}
#[test]
fn bake_preserves_outside_keys_and_source_deletion_retains_baked_animation() {
    let (mut d, mut h, id, target) = scene();
    h.execute(
        &mut d,
        "Existing key",
        Edit::SetAnimationKey {
            target: Channel::LayerPosition(target),
            frame: 20,
            value: AnimValue::Vector([99., 88.]),
            interpolation: Interpolation::Linear,
        },
    )
    .unwrap();
    let old = d
        .animation
        .track(&Channel::LayerPosition(target))
        .unwrap()
        .keys
        .iter()
        .find(|k| k.frame == 20)
        .unwrap()
        .clone();
    let track = add(&mut d, &mut h, id, target);
    h.execute(
        &mut d,
        "Bake",
        TrackingEdit::Bake {
            draft: track,
            start: 12,
            end: 15,
        }
        .into(),
    )
    .unwrap();
    assert_eq!(
        d.animation
            .track(&Channel::LayerPosition(target))
            .unwrap()
            .keys
            .iter()
            .find(|k| k.frame == 20)
            .unwrap(),
        &old
    );
    let saved = d.animation.clone();
    let group = d.tracking.videos[&id].group;
    h.execute(&mut d, "Delete footage", Edit::DeleteLayer { node: group })
        .unwrap();
    assert_eq!(d.animation, saved);
}
