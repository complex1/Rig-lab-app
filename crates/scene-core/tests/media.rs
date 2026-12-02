use scene_core::*;
fn wave(samples: &[i16], rate: u32) -> Vec<u8> {
    pcm16_wav(samples, rate, 1).unwrap()
}
fn add(d: &mut Document, h: &mut History, e: MediaEdit) {
    h.execute(d, "Media", e.into()).unwrap();
}
fn source() -> (Document, History, Id) {
    let mut d = Document::new("Audio", 160, 120).unwrap();
    let mut h = History::default();
    add(
        &mut d,
        &mut h,
        MediaEdit::ImportAudio {
            name: "Reference".into(),
            bytes: wave(&vec![16384; 8000], 8000),
            start: 24,
        },
    );
    let id = *d.media.clips.keys().next().unwrap();
    (d, h, id)
}
#[test]
fn wav_parser_checks_riff_lengths_format_padding_and_block_alignment() {
    let valid = wave(&[1, 2, 3, 4], 8000);
    let w = wav_info(&valid).unwrap();
    assert_eq!(w.frames, 4);
    assert_eq!(w.sample(&valid, 0, 0), 1. / 32768.);
    for n in [0, 8, 20, 43, valid.len() - 1] {
        assert!(wav_info(&valid[..n]).is_err());
    }
    let mut bad = valid.clone();
    bad[34] = 24;
    assert!(wav_info(&bad).is_err());
    let mut bad = valid;
    bad[32] = 3;
    assert!(wav_info(&bad).is_err());
}
#[test]
fn mix_places_trims_resamples_and_clamps_gain_at_exact_rational_time() {
    let (mut d, mut h, id) = source();
    let mut c = d.media.clips[&id].clone();
    c.source_in = 2000;
    c.source_out = 6000;
    c.gain = 4.;
    add(&mut d, &mut h, MediaEdit::UpdateClip(c));
    let wav = d.media.mix(&d.animation.shot, 0, 48).unwrap();
    let w = wav_info(&wav).unwrap();
    assert_eq!(w.frames, 96000);
    assert_eq!(w.channels, 2);
    assert_eq!(w.sample(&wav, 47999, 0), 0.);
    assert!(w.sample(&wav, 48000, 0) > 0.99);
    assert_eq!(w.sample(&wav, 72000, 1), 0.);
    let old = d.clone();
    d.animation.shot.fps_num = 24000;
    d.animation.shot.fps_den = 1001;
    let wav = d.media.mix(&d.animation.shot, 0, 24).unwrap();
    assert_eq!(wav_info(&wav).unwrap().frames, 48048);
    assert_eq!(old.media, d.media);
}
#[test]
fn mono_stereo_mute_and_mix_are_deterministic_without_authored_changes() {
    let (mut d, mut h, id) = source();
    let old = d.clone();
    let a = d.media.mix(&d.animation.shot, 24, 48).unwrap();
    assert_eq!(a, d.media.mix(&d.animation.shot, 24, 48).unwrap());
    let w = wav_info(&a).unwrap();
    assert_eq!(w.sample(&a, 100, 0), 0.5);
    assert_eq!(w.sample(&a, 100, 1), 0.5);
    assert_eq!(d, old);
    let mut c = d.media.clips[&id].clone();
    c.muted = true;
    add(&mut d, &mut h, MediaEdit::UpdateClip(c));
    let b = d.media.mix(&d.animation.shot, 24, 48).unwrap();
    assert_eq!(wav_info(&b).unwrap().sample(&b, 0, 0), 0.);
}
fn mouth(d: &mut Document, h: &mut History) -> (Id, Id, Id) {
    let root = d.root.id;
    let group = d.ids.next;
    h.execute(
        d,
        "Group",
        Edit::NewGroup {
            parent: root,
            name: "Mouth".into(),
        },
    )
    .unwrap();
    let a = d.ids.next;
    h.execute(
        d,
        "Open",
        Edit::NewGroup {
            parent: group,
            name: "Open".into(),
        },
    )
    .unwrap();
    let b = d.ids.next;
    h.execute(
        d,
        "Closed",
        Edit::NewGroup {
            parent: group,
            name: "Closed".into(),
        },
    )
    .unwrap();
    h.execute(d, "Switch", Edit::NewControl(NewControl::Switch { group }))
        .unwrap();
    (group, a, b)
}
#[test]
fn mouth_cues_override_switch_choices_only_inside_their_half_open_ranges() {
    let (mut d, mut h, clip) = source();
    let (group, a, b) = mouth(&mut d, &mut h);
    add(
        &mut d,
        &mut h,
        MediaEdit::Cue(MouthCue {
            viseme: None,
            id: 0,
            clip,
            start: 24,
            end: 28,
            group,
            child: Some(b),
        }),
    );
    for (frame, selected) in [(23, a), (24, b), (27, b), (28, a)] {
        let f = d.evaluate_frame(FrameTime::frame(frame)).unwrap();
        assert_eq!(
            f.root
                .find(group)
                .unwrap()
                .children()
                .unwrap()
                .iter()
                .find(|n| n.visible)
                .unwrap()
                .id,
            selected
        );
    }
    let old = d.media.clone();
    assert!(
        h.execute(
            &mut d,
            "Overlap",
            MediaEdit::Cue(MouthCue {
                viseme: None,
                id: 0,
                clip,
                start: 26,
                end: 30,
                group,
                child: Some(a)
            })
            .into()
        )
        .is_err()
    );
    assert_eq!(d.media, old);
}
#[test]
fn moving_audio_moves_cues_and_delete_undo_restores_asset_and_cue_identities() {
    let (mut d, mut h, clip) = source();
    let (group, a, _) = mouth(&mut d, &mut h);
    add(
        &mut d,
        &mut h,
        MediaEdit::Cue(MouthCue {
            viseme: None,
            id: 0,
            clip,
            start: 24,
            end: 28,
            group,
            child: Some(a),
        }),
    );
    let mut c = d.media.clips[&clip].clone();
    c.start = 40;
    add(&mut d, &mut h, MediaEdit::UpdateClip(c));
    assert_eq!(d.media.cues.values().next().unwrap().start, 40);
    let before = d.clone();
    add(&mut d, &mut h, MediaEdit::DeleteClip(clip));
    assert!(d.media.audio.is_empty() && d.media.cues.is_empty());
    h.undo(&mut d).unwrap();
    assert_eq!(d, before);
}
#[test]
fn removing_switch_or_child_prunes_cues_and_undo_restores_them() {
    let (mut d, mut h, clip) = source();
    let (group, a, _) = mouth(&mut d, &mut h);
    add(
        &mut d,
        &mut h,
        MediaEdit::Cue(MouthCue {
            viseme: None,
            id: 0,
            clip,
            start: 24,
            end: 28,
            group,
            child: Some(a),
        }),
    );
    let old = d.media.clone();
    h.execute(
        &mut d,
        "Delete switch",
        Edit::DeleteControl {
            kind: ControlKind::Switch,
            id: group,
        },
    )
    .unwrap();
    assert!(d.media.cues.is_empty());
    h.undo(&mut d).unwrap();
    assert_eq!(d.media, old);
    h.execute(&mut d, "Delete mouth", Edit::DeleteLayer { node: a })
        .unwrap();
    assert!(d.media.cues.is_empty());
    h.undo(&mut d).unwrap();
    assert_eq!(d.media, old);
}
#[test]
fn amplitude_draft_uses_original_signal_and_rejects_overlapping_edits() {
    let (mut d, mut h, clip) = source();
    let (group, a, b) = mouth(&mut d, &mut h);
    add(
        &mut d,
        &mut h,
        MediaEdit::DraftLip {
            clip,
            group,
            open: a,
            closed: b,
            threshold: 0.1,
            step: 2,
        },
    );
    assert_eq!(d.media.cues.len(), 1);
    let cue = d.media.cues.values().next().unwrap();
    assert_eq!((cue.start, cue.end, cue.child), (24, 48, Some(a)));
    assert!(
        h.execute(
            &mut d,
            "Draft twice",
            MediaEdit::DraftLip {
                clip,
                group,
                open: a,
                closed: b,
                threshold: 0.1,
                step: 2
            }
            .into()
        )
        .is_err()
    );
}
#[test]
fn artwork_library_fragments_remap_ids_preserve_images_and_undo_as_one_edit() {
    let (mut d, mut h, _) = source();
    let root = d.root.id;
    h.execute(
        &mut d,
        "Art",
        ArtEdit::Draw {
            parent: root,
            name: "Prop".into(),
            shape: DrawingShape::Ellipse {
                from: [10., 10.],
                to: [80., 90.],
            },
            fill: Some(Paint::Solid([1., 0.5, 0., 1.])),
            outline: None,
            style: None,
        }
        .into(),
    )
    .unwrap();
    let node = d.root.children().unwrap()[0].id;
    let fragment = d.artwork_fragment(node).unwrap();
    assert!(fragment.media.audio.is_empty());
    let before = d.clone();
    add(
        &mut d,
        &mut h,
        MediaEdit::InsertArtwork {
            parent: root,
            source: Box::new(fragment),
        },
    );
    assert_eq!(d.stats().0, 2);
    let last = d.root.children().unwrap().last().unwrap().id;
    assert_ne!(last, node);
    h.undo(&mut d).unwrap();
    assert_eq!(d.root, before.root);
    assert_eq!(d.geometries, before.geometries);
}
