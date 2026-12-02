use scene_core::*;
fn fixture() -> (Document, Id, Id, Id, Id) {
    let mut d = Document::new("Exposure sheet", 320, 240).unwrap();
    d.animation.shot.end = 32;
    let mut h = History::default();
    let root = d.root.id;
    h.execute(
        &mut d,
        "Drawing",
        ArtEdit::NewDrawing {
            parent: root,
            name: "Actor".into(),
        }
        .into(),
    )
    .unwrap();
    let layer = *d.artwork.drawings.keys().next().unwrap();
    for frame in [0, 4] {
        h.execute(
            &mut d,
            "Cell",
            ArtEdit::NewCell {
                drawing: layer,
                frame,
                copy: None,
            }
            .into(),
        )
        .unwrap();
    }
    let a = d.artwork.drawings[&layer]
        .sample(FrameTime::frame(0))
        .unwrap();
    let b = d.artwork.drawings[&layer]
        .sample(FrameTime::frame(4))
        .unwrap();
    for (frame, cell) in [(8, None), (12, Some(a)), (16, None)] {
        h.execute(
            &mut d,
            "Expose",
            ArtEdit::SetExposure {
                drawing: layer,
                frame,
                cell,
            }
            .into(),
        )
        .unwrap();
    }
    h.execute(
        &mut d,
        "Other drawing",
        ArtEdit::NewDrawing {
            parent: root,
            name: "Accent".into(),
        }
        .into(),
    )
    .unwrap();
    let other = *d.artwork.drawings.keys().find(|id| **id != layer).unwrap();
    d.validate().unwrap();
    (d, layer, other, a, b)
}
fn samples(d: &Document, layer: Id, end: u32) -> Vec<Option<Id>> {
    (0..end)
        .map(|f| d.artwork.drawings[&layer].sample(FrameTime::frame(f)))
        .collect()
}
#[test]
fn generating_cells_is_atomic_independent_and_preserves_following_exposure() {
    let (mut d, layer, _, a, _) = fixture();
    let old = d.clone();
    let mut h = History::default();
    h.execute(
        &mut d,
        "New cells",
        ExposureEdit::NewCells {
            drawings: vec![layer],
            start: 0,
            end: 8,
            step: 2,
            duplicate: true,
        }
        .into(),
    )
    .unwrap();
    let cells: Vec<_> = (0..8)
        .step_by(2)
        .map(|f| {
            d.artwork.drawings[&layer]
                .sample(FrameTime::frame(f))
                .unwrap()
        })
        .collect();
    assert_eq!(
        cells
            .iter()
            .copied()
            .collect::<std::collections::BTreeSet<_>>()
            .len(),
        4
    );
    assert!(!cells.contains(&a));
    assert_eq!(d.artwork.drawings[&layer].sample(FrameTime::frame(8)), None);
    assert_eq!(h.undo_len(), 1);
    h.undo(&mut d).unwrap();
    assert_eq!(d.root, old.root);
    assert_eq!(d.artwork, old.artwork);
    h.redo(&mut d).unwrap();
    d.validate().unwrap();
    let saved = d.clone();
    assert!(
        h.execute(
            &mut d,
            "Too many",
            ExposureEdit::NewCells {
                drawings: vec![layer],
                start: 0,
                end: 257,
                step: 1,
                duplicate: false
            }
            .into()
        )
        .is_err()
    );
    assert_eq!(d, saved);
}
#[test]
fn bounded_fill_clear_and_clipboard_restore_the_right_hand_hold() {
    let (mut d, layer, _, a, b) = fixture();
    let original = samples(&d, layer, 24);
    let original_art = d.artwork.clone();
    let clip = exposure_clipboard(&d, &[layer], 2, 10).unwrap();
    assert_eq!(
        clip.columns[0]
            .marks
            .iter()
            .map(|m| (m.offset, m.cell))
            .collect::<Vec<_>>(),
        vec![(0, Some(a)), (2, Some(b)), (6, None)]
    );
    let mut h = History::default();
    h.execute(
        &mut d,
        "Fill",
        ExposureEdit::Fill {
            drawings: vec![layer],
            start: 2,
            end: 10,
            cell: Some(a),
        }
        .into(),
    )
    .unwrap();
    let mut expected = original.clone();
    expected[2..10].fill(Some(a));
    assert_eq!(samples(&d, layer, 24), expected);
    h.undo(&mut d).unwrap();
    assert_eq!(d.artwork, original_art);
    h.redo(&mut d).unwrap();
    h.execute(
        &mut d,
        "Clear",
        ExposureEdit::Fill {
            drawings: vec![layer],
            start: 3,
            end: 5,
            cell: None,
        }
        .into(),
    )
    .unwrap();
    expected[3..5].fill(None);
    assert_eq!(samples(&d, layer, 24), expected);
    let undo = h.undo_len();
    assert!(
        !h.execute(
            &mut d,
            "No change",
            ExposureEdit::Fill {
                drawings: vec![layer],
                start: 3,
                end: 5,
                cell: None
            }
            .into()
        )
        .unwrap()
    );
    assert_eq!(h.undo_len(), undo);
}
#[test]
fn paste_reuses_or_independently_copies_cells_and_rejects_stale_foreign_clipboards() {
    let (mut d, layer, other, a, b) = fixture();
    let clip = exposure_clipboard(&d, &[layer], 0, 8).unwrap();
    let mut h = History::default();
    let before = d.clone();
    assert!(
        h.execute(
            &mut d,
            "Occupied",
            ExposureEdit::Paste {
                drawings: vec![layer],
                start: 4,
                clipboard: clip.clone(),
                independent: false,
                overwrite: false
            }
            .into()
        )
        .is_err()
    );
    assert_eq!(d, before);
    h.execute(
        &mut d,
        "Reuse",
        ExposureEdit::Paste {
            drawings: vec![layer],
            start: 16,
            clipboard: clip.clone(),
            independent: false,
            overwrite: false,
        }
        .into(),
    )
    .unwrap();
    assert_eq!(
        d.artwork.drawings[&layer].sample(FrameTime::frame(16)),
        Some(a)
    );
    assert_eq!(
        d.artwork.drawings[&layer].sample(FrameTime::frame(20)),
        Some(b)
    );
    assert_eq!(
        d.artwork.drawings[&layer].sample(FrameTime::frame(24)),
        None
    );
    h.execute(
        &mut d,
        "Cross layer",
        ExposureEdit::Paste {
            drawings: vec![other],
            start: 0,
            clipboard: clip.clone(),
            independent: false,
            overwrite: false,
        }
        .into(),
    )
    .unwrap();
    let copied = d.artwork.drawings[&other]
        .sample(FrameTime::frame(0))
        .unwrap();
    assert_ne!(copied, a);
    assert_eq!(d.parent_of(copied).unwrap().0, other);
    h.undo(&mut d).unwrap();
    assert!(d.root.find(copied).is_none());
    h.redo(&mut d).unwrap();
    assert!(d.root.find(copied).is_some());
    let mut foreign = clip;
    foreign.document_id = uuid::Uuid::new_v4().to_string();
    let n = h.undo_len();
    assert!(
        h.execute(
            &mut d,
            "Foreign",
            ExposureEdit::Paste {
                drawings: vec![other],
                start: 16,
                clipboard: foreign,
                independent: true,
                overwrite: false
            }
            .into()
        )
        .is_err()
    );
    assert_eq!(h.undo_len(), n);
    d.validate().unwrap();
}
#[test]
fn moving_overlapping_spans_matches_a_dense_oracle_and_keeps_moved_key_ids() {
    for (start, end, to) in [(0, 8, 2), (2, 7, 1), (4, 8, 8), (0, 4, 20)] {
        let (mut d, layer, _, _, _) = fixture();
        // Blank destination portions outside the source before testing overlapping moves.
        let mut h = History::default();
        for (a, b) in [
            (to, start.min(to + end - start)),
            (end.max(to), to + end - start),
        ] {
            if a < b {
                h.execute(
                    &mut d,
                    "Space",
                    ExposureEdit::Fill {
                        drawings: vec![layer],
                        start: a,
                        end: b,
                        cell: None,
                    }
                    .into(),
                )
                .unwrap();
            }
        }
        let original = samples(&d, layer, 32);
        let moved_ids: Vec<_> = d.artwork.drawings[&layer]
            .exposures
            .iter()
            .filter(|e| e.frame >= start && e.frame < end)
            .map(|e| e.id)
            .collect();
        let saved = d.artwork.clone();
        let mut expected = original.clone();
        expected[start as usize..end as usize].fill(None);
        expected[to as usize..(to + end - start) as usize]
            .copy_from_slice(&original[start as usize..end as usize]);
        h.execute(
            &mut d,
            "Move",
            ExposureEdit::Move {
                drawings: vec![layer],
                start,
                end,
                to,
            }
            .into(),
        )
        .unwrap();
        assert_eq!(samples(&d, layer, 32), expected, "{start}..{end} to {to}");
        for id in moved_ids {
            assert!(
                d.artwork.drawings[&layer]
                    .exposures
                    .iter()
                    .any(|e| e.id == id)
            );
        }
        h.undo(&mut d).unwrap();
        assert_eq!(d.artwork, saved);
        h.redo(&mut d).unwrap();
        d.validate().unwrap();
    }
}
#[test]
fn reverse_retime_insert_and_delete_frames_match_dense_timing() {
    let (mut d, layer, _, a, b) = fixture();
    let mut h = History::default();
    let original = samples(&d, layer, 32);
    h.execute(
        &mut d,
        "Reverse",
        ExposureEdit::Reverse {
            drawings: vec![layer],
            start: 2,
            end: 14,
        }
        .into(),
    )
    .unwrap();
    let mut expected = original.clone();
    expected[2..14].reverse();
    assert_eq!(samples(&d, layer, 32), expected);
    h.undo(&mut d).unwrap();
    h.execute(
        &mut d,
        "Twos",
        ExposureEdit::Retime {
            drawings: vec![layer],
            start: 0,
            end: 8,
            step: 2,
        }
        .into(),
    )
    .unwrap();
    assert_eq!(
        &samples(&d, layer, 16)[..12],
        &[
            Some(a),
            Some(a),
            Some(b),
            Some(b),
            None,
            None,
            None,
            None,
            Some(a),
            Some(a),
            Some(a),
            Some(a)
        ]
    );
    h.undo(&mut d).unwrap();
    for blank in [false, true] {
        h.execute(
            &mut d,
            "Insert",
            ExposureEdit::InsertFrames {
                drawings: vec![layer],
                frame: 4,
                count: 3,
                blank,
            }
            .into(),
        )
        .unwrap();
        let mut expected = original[..4].to_vec();
        expected.extend(vec![if blank { None } else { Some(a) }; 3]);
        expected.extend_from_slice(&original[4..29]);
        assert_eq!(samples(&d, layer, 32), expected);
        h.execute(
            &mut d,
            "Delete",
            ExposureEdit::DeleteFrames {
                drawings: vec![layer],
                start: 4,
                end: 7,
            }
            .into(),
        )
        .unwrap();
        assert_eq!(samples(&d, layer, 32), original);
        h.undo(&mut d).unwrap();
        h.undo(&mut d).unwrap();
    }
}
#[test]
fn locked_columns_and_overflow_are_atomic_and_magnetic_samples_follow_distinct_cells() {
    let (mut d, layer, other, a, b) = fixture();
    let mut h = History::default();
    d.root.find_mut(other).unwrap().locked = true;
    let saved = d.clone();
    assert!(
        h.execute(
            &mut d,
            "Locked",
            ExposureEdit::Fill {
                drawings: vec![layer, other],
                start: 0,
                end: 8,
                cell: None
            }
            .into()
        )
        .is_err()
    );
    assert_eq!(d, saved);
    assert!(
        h.execute(
            &mut d,
            "Overflow",
            ExposureEdit::InsertFrames {
                drawings: vec![layer],
                frame: 0,
                count: MAX_FRAME,
                blank: true
            }
            .into()
        )
        .is_err()
    );
    assert_eq!(d, saved);
    assert_eq!(h.undo_len(), 0);
    let layer = &d.artwork.drawings[&layer];
    let (past, future) = magnetic_exposure_frames(layer, 5, 3, 0, 32);
    assert_eq!(past, vec![0]);
    assert_eq!(future, vec![12]);
    assert_eq!(layer.sample(FrameTime::frame(5)), Some(b));
    assert_eq!(layer.sample(FrameTime::frame(12)), Some(a));
    assert_eq!(magnetic_exposure_frames(layer, 5, 1, 2, 32).0, vec![2]);
}
