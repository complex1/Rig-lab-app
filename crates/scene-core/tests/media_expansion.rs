use scene_core::*;
use std::collections::BTreeMap;
fn fixture() -> (Document, History, Id, Id, Vec<Id>) {
    let mut d = Document::new("Speech", 320, 240).unwrap();
    d.animation.shot.end = 96;
    let mut h = History::default();
    let root = d.root.id;
    h.execute(
        &mut d,
        "Mouth",
        Edit::NewGroup {
            parent: root,
            name: "Mouth".into(),
        },
    )
    .unwrap();
    let group = d.root.children().unwrap()[0].id;
    let mut children = Vec::new();
    for v in Viseme::ALL {
        h.execute(
            &mut d,
            "Drawing",
            Edit::NewGroup {
                parent: group,
                name: format!("{v:?}"),
            },
        )
        .unwrap();
        children.push(
            d.root
                .find(group)
                .unwrap()
                .children()
                .unwrap()
                .last()
                .unwrap()
                .id,
        );
    }
    h.execute(
        &mut d,
        "Switch",
        Edit::NewControl(NewControl::Switch { group }),
    )
    .unwrap();
    let bytes = pcm16_wav(
        &(0..32000).map(|i| (i % 30000) as i16).collect::<Vec<_>>(),
        16000,
        1,
    )
    .unwrap();
    h.execute(
        &mut d,
        "Audio",
        MediaEdit::ImportDecodedAudio {
            name: "Dialogue".into(),
            bytes: bytes.clone(),
            original: Asset {
                name: "dialogue.aiff".into(),
                bytes: b"original local recording".to_vec(),
            },
            format: "AIFF".into(),
            adapter: "test decoder".into(),
            start: 12,
        }
        .into(),
    )
    .unwrap();
    let clip = *d.media.clips.keys().next().unwrap();
    let mut c = d.media.clips[&clip].clone();
    c.source_in = 8000;
    c.source_out = 24000;
    h.execute(&mut d, "Trim", MediaEdit::UpdateClip(c).into())
        .unwrap();
    (d, h, clip, group, children)
}
fn spans() -> Vec<VisemeSpan> {
    vec![
        VisemeSpan {
            start: 0.,
            end: 0.25,
            shape: Viseme::A,
        },
        VisemeSpan {
            start: 0.25,
            end: 0.5,
            shape: Viseme::D,
        },
        VisemeSpan {
            start: 0.5,
            end: 1.,
            shape: Viseme::X,
        },
    ]
}
fn mapping(children: &[Id]) -> BTreeMap<Viseme, Option<Id>> {
    Viseme::ALL
        .into_iter()
        .zip(children.iter().copied().map(Some))
        .collect()
}
fn cues(d: &Document, clip: Id, group: Id, children: &[Id]) -> Vec<MouthCue> {
    d.media
        .lip_sync_draft(d, clip, group, &spans(), &mapping(children))
        .unwrap()
}
#[test]
fn phonetic_draft_uses_trim_relative_seconds_rational_shot_time_and_half_open_ranges() {
    let (mut d, _, clip, g, children) = fixture();
    d.animation.shot.fps_num = 24000;
    d.animation.shot.fps_den = 1001;
    let before = d.clone();
    let q = cues(&d, clip, g, &children);
    assert_eq!(
        q.iter().map(|c| (c.start, c.end)).collect::<Vec<_>>(),
        vec![(12, 18), (18, 24), (24, 36)]
    );
    assert_eq!(q[1].child, Some(children[3]));
    assert_eq!(q[2].viseme, Some(Viseme::X));
    assert_eq!(d, before);
    let b = d.media.clip_wav(clip).unwrap();
    let w = wav_info(&b).unwrap();
    assert_eq!(w.frames, 16000);
    assert_eq!(w.channels, 1);
    assert_eq!(w.sample(&b, 0, 0), 8000. / 32768.);
}
#[test]
fn unmapped_invalid_nonfinite_overlapping_and_wrong_child_spans_are_rejected() {
    let (d, _, clip, g, children) = fixture();
    let mut m = mapping(&children);
    m.remove(&Viseme::X);
    assert!(d.media.lip_sync_draft(&d, clip, g, &spans(), &m).is_err());
    m.insert(Viseme::X, Some(d.root.id));
    assert!(d.media.lip_sync_draft(&d, clip, g, &spans(), &m).is_err());
    m = mapping(&children);
    for bad in [
        VisemeSpan {
            start: f64::NAN,
            end: 0.2,
            shape: Viseme::A,
        },
        VisemeSpan {
            start: 0.,
            end: 1.1,
            shape: Viseme::A,
        },
        VisemeSpan {
            start: 0.5,
            end: 0.1,
            shape: Viseme::A,
        },
    ] {
        assert!(d.media.lip_sync_draft(&d, clip, g, &[bad], &m).is_err());
    }
    let mut bad = spans();
    bad[1].start = 0.1;
    assert!(d.media.lip_sync_draft(&d, clip, g, &bad, &m).is_err());
}
#[test]
fn applying_review_allocates_ids_once_and_undo_redo_preserves_labels_and_source() {
    let (mut d, _, clip, g, children) = fixture();
    let q = cues(&d, clip, g, &children);
    let old = d.media.clone();
    let mut h = History::default();
    h.execute(
        &mut d,
        "Apply",
        MediaEdit::ApplyLipSync {
            clip,
            group: g,
            cues: q,
            replace: false,
        }
        .into(),
    )
    .unwrap();
    assert_eq!(h.undo_len(), 1);
    let changed = d.clone();
    assert!(
        d.media
            .cues
            .values()
            .all(|c| c.id > 0 && c.viseme.is_some())
    );
    h.undo(&mut d).unwrap();
    assert_eq!(d.media, old);
    h.redo(&mut d).unwrap();
    assert_eq!(d, changed);
    for (f, child) in [(12, children[0]), (18, children[3]), (24, children[8])] {
        let frame = d.evaluate_frame(FrameTime::frame(f)).unwrap();
        assert!(
            frame
                .root
                .find(g)
                .unwrap()
                .children()
                .unwrap()
                .iter()
                .all(|n| n.visible == (n.id == child))
        );
    }
}
#[test]
fn replacement_is_explicit_keeps_other_group_cues_and_rejects_locked_or_conflicting_plans() {
    let (mut d, mut h, clip, g, children) = fixture();
    let q = cues(&d, clip, g, &children);
    h.execute(
        &mut d,
        "Apply",
        MediaEdit::ApplyLipSync {
            clip,
            group: g,
            cues: q.clone(),
            replace: false,
        }
        .into(),
    )
    .unwrap();
    let before = d.clone();
    assert!(
        h.execute(
            &mut d,
            "Conflict",
            MediaEdit::ApplyLipSync {
                clip,
                group: g,
                cues: q.clone(),
                replace: false
            }
            .into()
        )
        .is_err()
    );
    assert_eq!(d, before);
    d.root.find_mut(g).unwrap().locked = true;
    let before = d.clone();
    assert!(
        h.execute(
            &mut d,
            "Locked",
            MediaEdit::ApplyLipSync {
                clip,
                group: g,
                cues: q.clone(),
                replace: true
            }
            .into()
        )
        .is_err()
    );
    assert_eq!(d, before);
    d.root.find_mut(g).unwrap().locked = false;
    h.execute(
        &mut d,
        "Replace",
        MediaEdit::ApplyLipSync {
            clip,
            group: g,
            cues: q,
            replace: true,
        }
        .into(),
    )
    .unwrap();
    assert_eq!(d.media.cues.len(), 3);
}
#[test]
fn rejected_review_is_atomic_when_a_later_row_has_bad_ranges() {
    let (mut d, mut h, clip, g, children) = fixture();
    let mut q = cues(&d, clip, g, &children);
    q[2].end = q[2].start;
    let before = d.clone();
    assert!(
        h.execute(
            &mut d,
            "Invalid plan",
            MediaEdit::ApplyLipSync {
                clip,
                group: g,
                cues: q,
                replace: false
            }
            .into()
        )
        .is_err()
    );
    assert_eq!(d, before);
}
#[test]
fn source_hashes_and_owners_validate_and_last_clip_deletion_restores_bytes_through_undo() {
    let (mut d, mut h, clip, _, _) = fixture();
    let before = d.media.clone();
    let mut bad = d.clone();
    bad.media
        .originals
        .values_mut()
        .next()
        .unwrap()
        .bytes
        .push(1);
    assert!(bad.validate().is_err());
    let mut bad = d.clone();
    bad.media
        .sources
        .insert(99999, before.sources[&clip].clone());
    assert!(bad.validate().is_err());
    h.execute(&mut d, "Delete audio", MediaEdit::DeleteClip(clip).into())
        .unwrap();
    assert!(d.media.originals.is_empty() && d.media.sources.is_empty() && d.media.audio.is_empty());
    h.undo(&mut d).unwrap();
    assert_eq!(d.media, before);
}
#[test]
fn trim_and_clip_move_keep_phonetic_labels_and_shift_absolute_cues() {
    let (mut d, mut h, clip, g, children) = fixture();
    let q = cues(&d, clip, g, &children);
    h.execute(
        &mut d,
        "Apply",
        MediaEdit::ApplyLipSync {
            clip,
            group: g,
            cues: q,
            replace: false,
        }
        .into(),
    )
    .unwrap();
    let mut c = d.media.clips[&clip].clone();
    c.start += 10;
    h.execute(&mut d, "Move", MediaEdit::UpdateClip(c).into())
        .unwrap();
    assert_eq!(d.media.cues.values().next().unwrap().start, 22);
    assert!(d.media.cues.values().all(|c| c.viseme.is_some()));
}
#[test]
fn artwork_originals_follow_copy_fragment_insertion_and_deletion() {
    let (mut d, mut h, _, g, _) = fixture();
    let bytes = b"original PSD bytes".to_vec();
    let hash = asset_hash(&bytes);
    d.media.originals.insert(
        hash.clone(),
        Asset {
            name: "art.psd".into(),
            bytes,
        },
    );
    d.media.sources.insert(
        g,
        MediaOrigin {
            original: hash.clone(),
            format: "PSD".into(),
            adapter: "PSD v1".into(),
        },
    );
    d.validate().unwrap();
    let fragment = d.artwork_fragment(g).unwrap();
    assert_eq!(fragment.media.sources.len(), 1);
    assert!(fragment.media.originals.contains_key(&hash));
    h.execute(
        &mut d,
        "Copy",
        Edit::DuplicateLayer {
            node: g,
            linked_geometry: false,
        },
    )
    .unwrap();
    let copy = d.root.children().unwrap()[1].id;
    assert_eq!(d.media.sources[&g], d.media.sources[&copy]);
    h.execute(&mut d, "Delete", Edit::DeleteLayer { node: g })
        .unwrap();
    assert!(!d.media.sources.contains_key(&g) && d.media.originals.contains_key(&hash));
    h.undo(&mut d).unwrap();
    assert!(d.media.sources.contains_key(&g));
    let mut target = Document::new("Destination", 320, 240).unwrap();
    let parent = target.root.id;
    History::default()
        .execute(
            &mut target,
            "Insert",
            MediaEdit::InsertArtwork {
                parent,
                source: Box::new(fragment),
            }
            .into(),
        )
        .unwrap();
    target.validate().unwrap();
    assert_eq!(target.media.sources.len(), 1);
    assert_eq!(target.media.originals[&hash], d.media.originals[&hash]);
}
