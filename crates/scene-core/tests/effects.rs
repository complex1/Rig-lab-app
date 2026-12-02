use scene_core::*;
fn fixture() -> (Document, History, Id) {
    let mut d = Document::new("Effects", 160, 120).unwrap();
    let mut h = History::default();
    let root = d.root.id;
    h.execute(
        &mut d,
        "Shape",
        ArtEdit::Draw {
            parent: root,
            name: "Card".into(),
            shape: DrawingShape::Rectangle {
                from: [30., 30.],
                to: [80., 70.],
            },
            fill: Some(Paint::Solid([0.8, 0.4, 0.2, 1.])),
            outline: None,
            style: None,
        }
        .into(),
    )
    .unwrap();
    let n = d.root.children().unwrap()[0].id;
    (d, h, n)
}
fn add(d: &mut Document, h: &mut History, node: Id, kind: EffectKind) -> Id {
    h.execute(d, "Add filter", EffectEdit::Add { node, kind }.into())
        .unwrap();
    d.artwork.filters[&node].last().unwrap().id
}
fn key(d: &mut Document, h: &mut History, e: Id, p: EffectParam, f: u32, v: AnimValue) {
    h.execute(
        d,
        "Key",
        Edit::SetAnimationKey {
            target: Channel::Effect {
                effect: e,
                param: p,
            },
            frame: f,
            value: v,
            interpolation: Interpolation::Smooth,
        },
    )
    .unwrap();
}
#[test]
fn ordered_effect_commands_keep_identities_and_undo_redo() {
    let (mut d, mut h, n) = fixture();
    let a = add(&mut d, &mut h, n, EffectKind::Blur { radius: 3. });
    let b = add(
        &mut d,
        &mut h,
        n,
        EffectKind::Shadow {
            radius: 4.,
            offset: [5., 6.],
            color: [0., 0., 0., 1.],
            opacity: 0.5,
        },
    );
    let original = d.clone();
    h.execute(
        &mut d,
        "Move",
        EffectEdit::Move {
            node: n,
            effect: b,
            delta: -1,
        }
        .into(),
    )
    .unwrap();
    assert_eq!(d.artwork.filters[&n][0].id, b);
    h.undo(&mut d).unwrap();
    assert_eq!(d, original);
    h.redo(&mut d).unwrap();
    assert_eq!(d.artwork.filters[&n][1].id, a);
}
#[test]
fn invalid_parameters_duplicate_ids_locks_and_capacity_are_atomic() {
    let (mut d, mut h, n) = fixture();
    let e = add(&mut d, &mut h, n, EffectKind::Blur { radius: 3. });
    let before = d.clone();
    let mut bad = d.artwork.filters[&n][0].clone();
    bad.kind = EffectKind::Blur { radius: f64::NAN };
    assert!(
        h.execute(
            &mut d,
            "Bad",
            EffectEdit::Update {
                node: n,
                effect: bad
            }
            .into()
        )
        .is_err()
    );
    assert_eq!(d, before);
    let mut broken = d.clone();
    let duplicate = broken.artwork.filters[&n][0].clone();
    broken.artwork.filters.get_mut(&n).unwrap().push(duplicate);
    assert!(broken.validate().is_err());
    d.root.find_mut(n).unwrap().locked = true;
    assert!(
        h.execute(
            &mut d,
            "Locked",
            EffectEdit::Remove { node: n, effect: e }.into()
        )
        .is_err()
    );
    d.root.find_mut(n).unwrap().locked = false;
    for _ in 1..8 {
        add(&mut d, &mut h, n, EffectKind::Blur { radius: 1. });
    }
    let before = d.clone();
    assert!(
        h.execute(
            &mut d,
            "Ninth",
            EffectEdit::Add {
                node: n,
                kind: EffectKind::Blur { radius: 1. }
            }
            .into()
        )
        .is_err()
    );
    assert_eq!(d, before);
}
#[test]
fn typed_channels_sample_parameters_and_clamp_overshooting_curves() {
    let (mut d, mut h, n) = fixture();
    let e = add(
        &mut d,
        &mut h,
        n,
        EffectKind::Shadow {
            radius: 3.,
            offset: [0., 0.],
            color: [0., 0., 0., 1.],
            opacity: 0.5,
        },
    );
    for (f, v) in [(0, 0.), (10, 64.)] {
        key(
            &mut d,
            &mut h,
            e,
            EffectParam::Radius,
            f,
            AnimValue::Scalar(v),
        );
    }
    let frame = d.evaluate_frame(FrameTime::frame(5)).unwrap();
    assert_eq!(
        d.effect_stack(&frame, n).unwrap()[0]
            .value(EffectParam::Radius)
            .unwrap(),
        AnimValue::Scalar(32.)
    );
    let ease = Interpolation::Bezier(CurveEase {
        first: [0.2, 4.],
        second: [0.8, 4.],
    });
    let ids = d
        .animation
        .tracks
        .values()
        .flat_map(|t| t.keys.iter().map(|k| k.id))
        .collect();
    h.execute(
        &mut d,
        "Overshoot",
        Edit::EditAnimationKeys {
            ids,
            operation: KeyOperation::Interpolation(ease),
        },
    )
    .unwrap();
    let frame = d.evaluate_frame(FrameTime::frame(5)).unwrap();
    assert_eq!(
        d.effect_stack(&frame, n).unwrap()[0]
            .value(EffectParam::Radius)
            .unwrap(),
        AnimValue::Scalar(64.)
    );
    assert!(
        d.base_value(&Channel::Effect {
            effect: e,
            param: EffectParam::Exposure
        })
        .is_err()
    );
    assert_eq!(
        interpolate_channel(
            &Channel::Effect {
                effect: e,
                param: EffectParam::Offset
            },
            &AnimValue::Vector([-1024., 0.]),
            &AnimValue::Vector([1024., 0.]),
            4.,
            RotationPath::Unwrapped
        ),
        AnimValue::Vector([1024., 0.])
    );
}
#[test]
fn removing_a_filter_prunes_shot_action_and_clip_dependencies_with_exact_undo() {
    let (mut d, mut h, n) = fixture();
    let e = add(&mut d, &mut h, n, EffectKind::Blur { radius: 3. });
    key(
        &mut d,
        &mut h,
        e,
        EffectParam::Radius,
        0,
        AnimValue::Scalar(2.),
    );
    let tracks = d.animation.tracks.keys().copied().collect();
    h.execute(
        &mut d,
        "Capture",
        Edit::NewControl(NewControl::Action {
            name: "Focus".into(),
            tracks,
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
    let before = d.clone();
    h.execute(
        &mut d,
        "Remove",
        EffectEdit::Remove { node: n, effect: e }.into(),
    )
    .unwrap();
    assert!(
        d.animation.tracks.is_empty()
            && d.controls.actions.is_empty()
            && d.controls.clips.is_empty()
    );
    h.undo(&mut d).unwrap();
    assert_eq!(d, before);
}
#[test]
fn layer_duplication_remaps_effect_keys_and_mixed_action_tracks() {
    let (mut d, mut h, n) = fixture();
    let e = add(&mut d, &mut h, n, EffectKind::Blur { radius: 3. });
    key(
        &mut d,
        &mut h,
        e,
        EffectParam::Radius,
        0,
        AnimValue::Scalar(2.),
    );
    h.execute(
        &mut d,
        "Position",
        Edit::SetAnimationKey {
            target: Channel::LayerPosition(n),
            frame: 0,
            value: AnimValue::Vector([0., 0.]),
            interpolation: Interpolation::Linear,
        },
    )
    .unwrap();
    let tracks = d.animation.tracks.keys().copied().collect();
    h.execute(
        &mut d,
        "Capture",
        Edit::NewControl(NewControl::Action {
            name: "Float".into(),
            tracks,
        }),
    )
    .unwrap();
    h.execute(
        &mut d,
        "Duplicate",
        Edit::DuplicateLayer {
            node: n,
            linked_geometry: false,
        },
    )
    .unwrap();
    let copy = d.root.children().unwrap()[1].id;
    let ce = d.artwork.filters[&copy][0].id;
    assert_ne!(ce, e);
    assert!(
        d.animation
            .track(&Channel::Effect {
                effect: ce,
                param: EffectParam::Radius
            })
            .is_some()
    );
    let ca = d.controls.actions.values().next_back().unwrap();
    assert_eq!(ca.tracks.len(), 2);
    assert!(
        ca.tracks
            .values()
            .any(|t| matches!(t.target,Channel::Effect{effect,..}if effect==ce))
    );
    d.validate().unwrap();
}
#[test]
fn luminance_masks_keep_existing_hierarchy_rules() {
    let (mut d, mut h, n) = fixture();
    let root = d.root.id;
    h.execute(
        &mut d,
        "Mask",
        ArtEdit::Effect {
            group: root,
            effect: Some(GroupEffect {
                blend: LayerBlend::Normal,
                mask: Some(AlphaMask {
                    mode: MaskMode::Luminance,
                    source: n,
                    inverted: false,
                }),
            }),
        }
        .into(),
    )
    .unwrap();
    assert_eq!(
        d.artwork.effects[&root].mask.as_ref().unwrap().mode,
        MaskMode::Luminance
    );
    let mut bad = d.artwork.clone();
    bad.effects
        .get_mut(&root)
        .unwrap()
        .mask
        .as_mut()
        .unwrap()
        .source = root;
    assert!(
        h.execute(
            &mut d,
            "Wrong source",
            Edit::Art(Box::new(ArtEdit::Effect {
                group: root,
                effect: Some(bad.effects[&root].clone())
            }))
        )
        .is_err()
    );
}
#[test]
fn complete_rig_packages_preserve_filter_ids_keys_and_scope_on_import() {
    let (mut d, mut h, n) = fixture();
    let root = d.root.id;
    h.execute(
        &mut d,
        "Group",
        Edit::NewGroup {
            parent: root,
            name: "Actor".into(),
        },
    )
    .unwrap();
    let set = d.root.children().unwrap()[1].id;
    h.execute(
        &mut d,
        "Move",
        Edit::ReparentLayer {
            node: n,
            parent: set,
            index: 0,
        },
    )
    .unwrap();
    let bone = d.ids.next;
    h.execute(
        &mut d,
        "Bone",
        Edit::CreateBone {
            parent: None,
            head: [30., 40.],
            tip: [80., 40.],
            name: "Arm".into(),
        },
    )
    .unwrap();
    h.execute(
        &mut d,
        "Bind",
        Edit::SetSkinBinding {
            node: n,
            binding: Some(Binding::Rigid(bone)),
        },
    )
    .unwrap();
    h.execute(
        &mut d,
        "Rig",
        CharacterEdit::Register {
            branch: set,
            name: "Actor".into(),
        }
        .into(),
    )
    .unwrap();
    let rig = *d.characters.rigs.keys().next().unwrap();
    let e = add(&mut d, &mut h, n, EffectKind::Blur { radius: 3. });
    h.execute(
        &mut d,
        "Action",
        ActionEdit::New {
            owner: set,
            name: "Focus".into(),
            duration: 24,
        }
        .into(),
    )
    .unwrap();
    let action = *d.controls.actions.keys().next().unwrap();
    let mut proxy = d.action_document(action).unwrap();
    key(
        &mut proxy,
        &mut History::default(),
        e,
        EffectParam::Radius,
        0,
        AnimValue::Scalar(5.),
    );
    let edit = d.action_update(action, &proxy).unwrap();
    h.execute(&mut d, "Apply", edit).unwrap();
    let package = d.character_package(rig).unwrap();
    let imported = d.insert_character(&package, root, [30., 0.]).unwrap();
    let set = *d.characters.rigs[&imported].sets.keys().next().unwrap();
    let action = d
        .controls
        .actions
        .values()
        .find(|a| a.owner == Some(set))
        .unwrap();
    let Channel::Effect { effect, .. } = action.tracks.values().next().unwrap().target else {
        panic!()
    };
    assert_ne!(effect, e);
    assert!(d.channel_in_set(
        &Channel::Effect {
            effect,
            param: EffectParam::Radius
        },
        set
    ));
    d.validate().unwrap();
}
#[test]
fn deleting_filtered_layers_releases_effect_tracks_and_undo_restores_stack() {
    let (mut d, mut h, n) = fixture();
    let e = add(
        &mut d,
        &mut h,
        n,
        EffectKind::Color {
            exposure: 1.,
            contrast: 1.,
            saturation: 1.,
        },
    );
    key(
        &mut d,
        &mut h,
        e,
        EffectParam::Exposure,
        0,
        AnimValue::Scalar(2.),
    );
    let before = d.clone();
    h.execute(&mut d, "Delete", Edit::DeleteLayer { node: n })
        .unwrap();
    assert!(d.artwork.filters.is_empty() && d.animation.tracks.is_empty());
    h.undo(&mut d).unwrap();
    assert_eq!(d, before);
}

#[test]
fn locked_effect_key_and_curve_edits_are_atomic() {
    let (mut d, mut h, n) = fixture();
    let e = add(&mut d, &mut h, n, EffectKind::Blur { radius: 3. });
    key(
        &mut d,
        &mut h,
        e,
        EffectParam::Radius,
        12,
        AnimValue::Scalar(6.),
    );
    let target = Channel::Effect {
        effect: e,
        param: EffectParam::Radius,
    };
    let key_id = d.animation.track(&target).unwrap().keys[1].id;
    d.root.find_mut(n).unwrap().locked = true;
    let before = d.clone();
    assert!(
        h.execute(
            &mut d,
            "Locked key",
            Edit::SetAnimationKey {
                target,
                frame: 12,
                value: AnimValue::Scalar(10.),
                interpolation: Interpolation::Smooth
            }
        )
        .is_err()
    );
    assert_eq!(d, before);
    for operation in [
        KeyOperation::Delete,
        KeyOperation::Move(1),
        KeyOperation::Duplicate(2),
        KeyOperation::Interpolation(Interpolation::Linear),
    ] {
        assert!(
            h.execute(
                &mut d,
                "Locked curve",
                Edit::EditAnimationKeys {
                    ids: std::collections::BTreeSet::from([key_id]),
                    operation
                }
            )
            .is_err()
        );
        assert_eq!(d, before);
    }
}
