use scene_core::*;
use std::collections::{BTreeMap, BTreeSet};
fn fixture() -> (Document, History, Id, Id, Id, Id) {
    let mut d = Document::new("Characters", 320, 240).unwrap();
    let mut h = History::default();
    let parent = d.root.id;
    h.execute(
        &mut d,
        "Group",
        Edit::NewGroup {
            parent,
            name: "Actor artwork".into(),
        },
    )
    .unwrap();
    let set = d.root.children().unwrap()[0].id;
    let geometry = d
        .add_geometry(&Curve(vec![
            CurveCommand::Move([80., 80.]),
            CurveCommand::Line([140., 80.]),
            CurveCommand::Line([140., 100.]),
            CurveCommand::Line([80., 100.]),
            CurveCommand::Close,
        ]))
        .unwrap();
    let node = d.ids.allocate().unwrap();
    d.root
        .find_mut(set)
        .unwrap()
        .children_mut()
        .unwrap()
        .push(Node {
            id: node,
            source_id: String::new(),
            name: "Arm".into(),
            visible: true,
            locked: false,
            transform: IDENTITY,
            content: Content::Path {
                geometry,
                fill: Some(Paint::Solid([0.2, 0.6, 0.5, 1.])),
                outline: None,
                even_odd: false,
                stroke_first: false,
                bound: false,
            },
        });
    let bone = d.ids.next;
    h.execute(
        &mut d,
        "Bone",
        Edit::CreateBone {
            parent: None,
            head: [80., 90.],
            tip: [140., 90.],
            name: "Arm".into(),
        },
    )
    .unwrap();
    h.execute(
        &mut d,
        "Bind",
        Edit::SetSkinBinding {
            node,
            binding: Some(Binding::Rigid(bone)),
        },
    )
    .unwrap();
    h.execute(
        &mut d,
        "Character",
        CharacterEdit::Register {
            branch: set,
            name: "Actor".into(),
        }
        .into(),
    )
    .unwrap();
    let rig = *d.characters.rigs.keys().next().unwrap();
    (d, h, rig, set, node, bone)
}
fn action(d: &mut Document, h: &mut History, set: Id, bone: Id) -> Id {
    h.execute(
        d,
        "Action",
        ActionEdit::New {
            owner: set,
            name: "Wave".into(),
            duration: 24,
        }
        .into(),
    )
    .unwrap();
    let id = *d.controls.actions.keys().next_back().unwrap();
    let mut w = d.action_document(id).unwrap();
    let mut wh = History::default();
    for (frame, v) in [(0, 0.), (12, 0.5), (23, 0.)] {
        wh.execute(
            &mut w,
            "Pose",
            Edit::SetAnimationKey {
                target: Channel::BoneAngle(bone),
                frame,
                value: AnimValue::Angle(v),
                interpolation: Interpolation::Smooth,
            },
        )
        .unwrap();
    }
    let e = d.action_update(id, &w).unwrap();
    h.execute(d, "Apply", e).unwrap();
    id
}
#[test]
fn registration_and_deletion_are_complete_and_undoable() {
    let (mut d, mut h, rig, set, _, bone) = fixture();
    let before = d.clone();
    let root = d.characters.rigs[&rig].root;
    h.execute(&mut d, "Delete", Edit::DeleteLayer { node: root })
        .unwrap();
    assert!(d.characters.rigs.is_empty() && d.skeleton.bones.is_empty());
    h.undo(&mut d).unwrap();
    assert_eq!(d, before);
    assert!(d.characters.rigs[&rig].sets[&set].bones.contains(&bone));
}
#[test]
fn copied_sets_have_disjoint_bones_artwork_and_action_ids() {
    let (mut d, mut h, rig, set, _, bone) = fixture();
    action(&mut d, &mut h, set, bone);
    h.execute(
        &mut d,
        "Copy set",
        CharacterEdit::DuplicateSet {
            set,
            name: "Back".into(),
        }
        .into(),
    )
    .unwrap();
    let r = &d.characters.rigs[&rig];
    assert_eq!(r.sets.len(), 2);
    let other = *r.sets.keys().find(|id| **id != set).unwrap();
    assert!(r.sets[&set].bones.is_disjoint(&r.sets[&other].bones));
    assert_eq!(d.controls.actions.len(), 2);
    assert!(d.controls.actions.values().any(|a| a.owner == Some(other)));
    d.validate().unwrap();
    let before = d.clone();
    h.execute(&mut d, "Remove set", Edit::DeleteLayer { node: other })
        .unwrap();
    assert_eq!(d.skeleton.bones.len(), 1);
    assert_eq!(d.controls.actions.len(), 1);
    h.undo(&mut d).unwrap();
    assert_eq!(d, before);
}
#[test]
fn moving_rig_moves_skin_and_bone_handles_together() {
    let (mut d, mut h, rig, _, node, bone) = fixture();
    let root = d.characters.rigs[&rig].root;
    h.execute(
        &mut d,
        "Pose",
        Edit::SetBonePose(BTreeMap::from([(bone, 0.5)])),
    )
    .unwrap();
    let f = d.evaluate_frame(FrameTime::frame(0)).unwrap();
    let p = f
        .control_point(
            &d,
            node,
            *d.geometry(match d.root.find(node).unwrap().content {
                Content::Path { geometry, .. } => geometry,
                _ => unreachable!(),
            })
            .unwrap()
            .points
            .keys()
            .nth(1)
            .unwrap(),
        )
        .unwrap();
    let b = f.bone_view(&d, bone).unwrap()
        * d.skeleton.frames(&f.pose).unwrap()[&bone]
        * kurbo::Point::ZERO;
    h.execute(
        &mut d,
        "Move",
        Edit::SetTransform {
            node: root,
            transform: kurbo::Affine::translate((70., 35.)).as_coeffs(),
        },
    )
    .unwrap();
    let f = d.evaluate_frame(FrameTime::frame(0)).unwrap();
    let p2 = f
        .control_point(
            &d,
            node,
            *d.geometry(match d.root.find(node).unwrap().content {
                Content::Path { geometry, .. } => geometry,
                _ => unreachable!(),
            })
            .unwrap()
            .points
            .keys()
            .nth(1)
            .unwrap(),
        )
        .unwrap();
    let b2 = f.bone_view(&d, bone).unwrap()
        * d.skeleton.frames(&f.pose).unwrap()[&bone]
        * kurbo::Point::ZERO;
    assert!((p2 - p - kurbo::Vec2::new(70., 35.)).hypot() < 1e-8);
    assert!((b2 - b - kurbo::Vec2::new(70., 35.)).hypot() < 1e-8);
}
#[test]
fn package_import_remaps_every_identity_and_preserves_destination() {
    let (mut d, mut h, rig, set, _, bone) = fixture();
    action(&mut d, &mut h, set, bone);
    let p = d.character_package(rig).unwrap();
    let uuid = d.document_id.clone();
    let old = d.clone();
    let parent = d.root.id;
    let imported = d.insert_character(&p, parent, [90., 0.]).unwrap();
    assert_ne!(rig, imported);
    assert_eq!(uuid, d.document_id);
    assert_eq!(d.characters.rigs.len(), 2);
    assert_eq!(d.skeleton.bones.len(), 2);
    assert_eq!(d.controls.actions.len(), 2);
    let new = d.characters.rigs[&imported].sets.values().next().unwrap();
    assert!(!new.bones.contains(&bone));
    assert_eq!(d.skeleton.bones[&bone], old.skeleton.bones[&bone]);
    d.validate().unwrap();
}
#[test]
fn package_rejects_external_dependencies_and_rate_mismatch_atomically() {
    let (mut d, _, rig, _, node, _) = fixture();
    let extra = d.ids.allocate().unwrap();
    let geometry = d
        .add_geometry(&Curve(vec![
            CurveCommand::Move([0., 0.]),
            CurveCommand::Line([1., 1.]),
        ]))
        .unwrap();
    d.root.children_mut().unwrap().push(Node {
        id: extra,
        source_id: String::new(),
        name: "External".into(),
        visible: true,
        locked: false,
        transform: IDENTITY,
        content: Content::Path {
            geometry,
            fill: None,
            outline: None,
            even_odd: false,
            stroke_first: false,
            bound: false,
        },
    });
    d.artwork.effects.insert(
        node,
        GroupEffect {
            blend: LayerBlend::Normal,
            mask: Some(AlphaMask {
                mode: MaskMode::Alpha,
                source: extra,
                inverted: false,
            }),
        },
    );
    assert!(d.character_package(rig).is_err());
    d.artwork.effects.clear();
    let mut p = d.character_package(rig).unwrap();
    p.animation.shot.fps_num = 30;
    let before = d.clone();
    let root = d.root.id;
    assert!(d.insert_character(&p, root, [0., 0.]).is_err());
    assert_eq!(d, before);
}
#[test]
fn draft_edits_leave_shot_untouched_until_one_apply() {
    let (mut d, mut h, _, set, _, bone) = fixture();
    let id = action(&mut d, &mut h, set, bone);
    let before = d.clone();
    let mut w = d.action_document(id).unwrap();
    let mut wh = History::default();
    wh.execute(
        &mut w,
        "Change",
        Edit::SetAnimationKey {
            target: Channel::BoneAngle(bone),
            frame: 12,
            value: AnimValue::Angle(0.8),
            interpolation: Interpolation::Linear,
        },
    )
    .unwrap();
    assert_eq!(d, before);
    let e = d.action_update(id, &w).unwrap();
    h.execute(&mut d, "Apply", e).unwrap();
    assert_eq!(d.animation, before.animation);
    assert_ne!(d.controls.actions[&id], before.controls.actions[&id]);
    h.undo(&mut d).unwrap();
    assert_eq!(d.controls, before.controls);
}
#[test]
fn draft_structural_and_cross_set_changes_are_rejected() {
    let (mut d, mut h, _, set, node, bone) = fixture();
    let id = action(&mut d, &mut h, set, bone);
    let mut w = d.action_document(id).unwrap();
    w.root.find_mut(node).unwrap().name = "Changed rest".into();
    assert!(d.action_update(id, &w).is_err());
    let mut w = d.action_document(id).unwrap();
    let root = w.root.id;
    let mut wh = History::default();
    wh.execute(
        &mut w,
        "Wrong scope",
        Edit::SetAnimationKey {
            target: Channel::LayerPosition(root),
            frame: 0,
            value: AnimValue::Vector([1., 2.]),
            interpolation: Interpolation::Linear,
        },
    )
    .unwrap();
    assert!(d.action_update(id, &w).is_err());
}
#[test]
fn retargeting_maps_bone_motion_and_preserves_source() {
    let (mut d, mut h, rig, set, _, bone) = fixture();
    let a = action(&mut d, &mut h, set, bone);
    h.execute(
        &mut d,
        "Copy",
        CharacterEdit::Duplicate {
            rig,
            parent: 1,
            offset: [100., 0.],
        }
        .into(),
    )
    .unwrap();
    let target = *d
        .characters
        .rigs
        .values()
        .find(|r| r.id != rig)
        .unwrap()
        .sets
        .keys()
        .next()
        .unwrap();
    let mapping = d.match_retarget_bones(a, target);
    assert_eq!(mapping.len(), 1);
    let source = d.controls.actions[&a].clone();
    h.execute(
        &mut d,
        "Retarget",
        ActionEdit::Retarget {
            action: a,
            target,
            mapping,
            name: "Target wave".into(),
            bone_motion_only: false,
            clamp_limits: false,
        }
        .into(),
    )
    .unwrap();
    let b = d.controls.actions.values().next_back().unwrap();
    assert_eq!(b.owner, Some(target));
    assert_ne!(b.id, a);
    assert_eq!(source, d.controls.actions[&a]);
    assert!(b.tracks.keys().all(|id| !source.tracks.contains_key(id)));
}
#[test]
fn retargeting_reports_missing_duplicate_and_exceeding_limits() {
    let (mut d, mut h, rig, set, _, bone) = fixture();
    let a = action(&mut d, &mut h, set, bone);
    h.execute(
        &mut d,
        "Copy",
        CharacterEdit::Duplicate {
            rig,
            parent: 1,
            offset: [100., 0.],
        }
        .into(),
    )
    .unwrap();
    let target = *d
        .characters
        .rigs
        .values()
        .find(|r| r.id != rig)
        .unwrap()
        .sets
        .keys()
        .next()
        .unwrap();
    assert!(d.retarget_review(a, target, &BTreeMap::new()).is_err());
    let mapping = d.match_retarget_bones(a, target);
    let mut b = d.skeleton.bones[&mapping[&bone]].clone();
    b.limits = Some([-0.2, 0.2]);
    h.execute(&mut d, "Limit", Edit::UpdateBone(b)).unwrap();
    assert_eq!(
        d.retarget_review(a, target, &mapping).unwrap().clamped_keys,
        1
    );
    let e = ActionEdit::Retarget {
        action: a,
        target,
        mapping: mapping.clone(),
        name: "Limited".into(),
        bone_motion_only: false,
        clamp_limits: false,
    };
    assert!(h.execute(&mut d, "Retarget", e.into()).is_err());
    h.execute(
        &mut d,
        "Retarget",
        ActionEdit::Retarget {
            action: a,
            target,
            mapping,
            name: "Limited".into(),
            bone_motion_only: false,
            clamp_limits: true,
        }
        .into(),
    )
    .unwrap();
}
#[test]
fn alternate_selection_is_keyable_and_does_not_mutate_source_visibility() {
    let (mut d, mut h, rig, set, _, bone) = fixture();
    h.execute(
        &mut d,
        "Copy",
        CharacterEdit::DuplicateSet {
            set,
            name: "Back".into(),
        }
        .into(),
    )
    .unwrap();
    let r = d.characters.rigs[&rig].clone();
    let other = *r.sets.keys().find(|id| **id != set).unwrap();
    h.execute(
        &mut d,
        "Switch",
        Edit::SetAnimationKey {
            target: Channel::SwitchChild(r.root),
            frame: 10,
            value: AnimValue::Choice(Some(other)),
            interpolation: Interpolation::Step,
        },
    )
    .unwrap();
    let f = d.evaluate_frame(FrameTime::frame(10)).unwrap();
    assert!(!f.root.find(set).unwrap().visible);
    assert!(f.root.find(other).unwrap().visible);
    assert!(!f.bone_visible(&d, bone));
    assert!(d.root.find(set).unwrap().visible);
    let mut malformed = d.clone();
    malformed
        .characters
        .rigs
        .get_mut(&rig)
        .unwrap()
        .sets
        .get_mut(&other)
        .unwrap()
        .bones = BTreeSet::from([bone]);
    assert!(malformed.validate().is_err());
}
#[test]
fn adding_and_removing_bones_updates_ownership_and_undo() {
    let (mut d, mut h, rig, set, _, bone) = fixture();
    let id = d.ids.next;
    h.execute(
        &mut d,
        "Extend",
        Edit::CreateBone {
            parent: Some(bone),
            head: [140., 90.],
            tip: [180., 95.],
            name: "Finger".into(),
        },
    )
    .unwrap();
    assert!(d.characters.rigs[&rig].sets[&set].bones.contains(&id));
    h.execute(&mut d, "Remove", Edit::DeleteBone(id)).unwrap();
    assert!(!d.characters.rigs[&rig].sets[&set].bones.contains(&id));
    h.undo(&mut d).unwrap();
    assert!(d.characters.rigs[&rig].sets[&set].bones.contains(&id));
    let before = d.clone();
    assert!(
        h.execute(&mut d, "Last tree", Edit::DeleteBone(bone))
            .is_err()
    );
    assert_eq!(d, before);
}
#[test]
fn texture_pixels_weights_styles_and_images_travel_with_independent_packages() {
    let (mut d, mut h, rig, set, _, bone) = fixture();
    h.execute(
        &mut d,
        "Paint",
        RasterEdit::New {
            parent: set,
            name: "Badge paint".into(),
            width: 64,
            height: 64,
        }
        .into(),
    )
    .unwrap();
    let node = d
        .root
        .find(set)
        .unwrap()
        .children()
        .unwrap()
        .last()
        .unwrap()
        .id;
    if let Content::Raster { surface } = &mut d.root.find_mut(node).unwrap().content {
        surface.tiles.insert(
            0,
            std::sync::Arc::new([64, 32, 16, 255].repeat(RASTER_TILE_BYTES / 4)),
        );
    }
    h.execute(
        &mut d,
        "Mesh",
        TextureMeshEdit::Create {
            node,
            columns: 3,
            rows: 3,
        }
        .into(),
    )
    .unwrap();
    let mesh = *d.controls.meshes.keys().next().unwrap();
    h.execute(
        &mut d,
        "Bind pixels",
        TextureMeshEdit::AutoWeights {
            mesh,
            bones: vec![bone],
        }
        .into(),
    )
    .unwrap();
    let bytes = include_bytes!("../../../fixtures/tile.png").to_vec();
    let hash = d.add_png("Tile", bytes.clone()).unwrap();
    let (w, ht) = png_size(&bytes).unwrap();
    let image = d.ids.allocate().unwrap();
    d.root
        .find_mut(set)
        .unwrap()
        .children_mut()
        .unwrap()
        .push(Node {
            id: image,
            source_id: String::new(),
            name: "Texture".into(),
            visible: true,
            locked: false,
            transform: IDENTITY,
            content: Content::Image {
                asset: hash.clone(),
                width: w,
                height: ht,
            },
        });
    let package = d.character_package(rig).unwrap();
    let mut destination = Document::new("Shot", 320, 240).unwrap();
    let root = destination.root.id;
    destination
        .insert_character(&package, root, [20., 0.])
        .unwrap();
    let imported = destination.controls.meshes.values().next().unwrap();
    assert_ne!(imported.id, mesh);
    assert!(
        imported
            .texture
            .as_ref()
            .unwrap()
            .weights
            .values()
            .flatten()
            .all(|i| i.bone != bone)
    );
    if let Content::Raster { surface } = &destination.root.find(imported.node).unwrap().content {
        assert_eq!(surface.pixel(10, 10), [64, 32, 16, 255]);
    } else {
        panic!()
    };
    assert_eq!(destination.assets[&hash].bytes, bytes);
    destination.validate().unwrap();
}
#[test]
fn set_copy_handles_switch_keys_and_deletion_prunes_dependencies() {
    let (mut d, mut h, rig, set, _, _) = fixture();
    h.execute(
        &mut d,
        "Copy",
        CharacterEdit::DuplicateSet {
            set,
            name: "Back".into(),
        }
        .into(),
    )
    .unwrap();
    let root = d.characters.rigs[&rig].root;
    let other = *d.characters.rigs[&rig]
        .sets
        .keys()
        .find(|id| **id != set)
        .unwrap();
    h.execute(
        &mut d,
        "Switch",
        Edit::SetAnimationKey {
            target: Channel::SwitchChild(root),
            frame: 10,
            value: AnimValue::Choice(Some(other)),
            interpolation: Interpolation::Step,
        },
    )
    .unwrap();
    h.execute(
        &mut d,
        "Copy animated set",
        CharacterEdit::DuplicateSet {
            set,
            name: "Side".into(),
        }
        .into(),
    )
    .unwrap();
    assert_eq!(d.characters.rigs[&rig].sets.len(), 3);
    h.execute(
        &mut d,
        "Remove",
        CharacterEdit::DeleteSet { set: other }.into(),
    )
    .unwrap();
    d.validate().unwrap();
}
#[test]
fn deleting_a_parent_group_removes_owned_rigs_and_undo_restores_resources() {
    let (mut d, mut h, rig, _, _, _) = fixture();
    let parent = d.root.id;
    h.execute(
        &mut d,
        "Parent",
        Edit::NewGroup {
            parent,
            name: "Cast".into(),
        },
    )
    .unwrap();
    let group = d.root.children().unwrap().last().unwrap().id;
    let root = d.characters.rigs[&rig].root;
    h.execute(
        &mut d,
        "Group rig",
        Edit::ReparentLayer {
            node: root,
            parent: group,
            index: 0,
        },
    )
    .unwrap();
    let before = d.clone();
    h.execute(&mut d, "Delete cast", Edit::DeleteLayer { node: group })
        .unwrap();
    assert!(d.characters.rigs.is_empty() && d.skeleton.bones.is_empty());
    h.undo(&mut d).unwrap();
    assert_eq!(d, before);
}
#[test]
fn adding_an_independent_root_keeps_it_owned_and_undoable() {
    let (mut d, mut h, rig, set, _, _) = fixture();
    let id = d.ids.next;
    h.execute(
        &mut d,
        "Root",
        CharacterEdit::AddRoot {
            set,
            head: [200., 100.],
            tip: [210., 120.],
            name: "Prop control".into(),
        }
        .into(),
    )
    .unwrap();
    assert!(d.characters.rigs[&rig].sets[&set].bones.contains(&id));
    assert!(d.skeleton.bones[&id].parent.is_none());
    h.undo(&mut d).unwrap();
    assert!(!d.skeleton.bones.contains_key(&id));
}
#[test]
fn retargeting_non_bone_tracks_requires_explicit_omission() {
    let (mut d, mut h, rig, set, node, bone) = fixture();
    let a = action(&mut d, &mut h, set, bone);
    let mut w = d.action_document(a).unwrap();
    History::default()
        .execute(
            &mut w,
            "Layer key",
            Edit::SetAnimationKey {
                target: Channel::LayerPosition(node),
                frame: 0,
                value: AnimValue::Vector([5., 0.]),
                interpolation: Interpolation::Linear,
            },
        )
        .unwrap();
    let e = d.action_update(a, &w).unwrap();
    h.execute(&mut d, "Apply", e).unwrap();
    let root = d.root.id;
    h.execute(
        &mut d,
        "Copy",
        CharacterEdit::Duplicate {
            rig,
            parent: root,
            offset: [80., 0.],
        }
        .into(),
    )
    .unwrap();
    let target = *d
        .characters
        .rigs
        .values()
        .find(|r| r.id != rig)
        .unwrap()
        .sets
        .keys()
        .next()
        .unwrap();
    let mapping = d.match_retarget_bones(a, target);
    assert_eq!(
        d.retarget_review(a, target, &mapping)
            .unwrap()
            .excluded_tracks,
        1
    );
    let controls = d.controls.clone();
    assert!(
        h.execute(
            &mut d,
            "Retarget",
            ActionEdit::Retarget {
                action: a,
                target,
                mapping: mapping.clone(),
                name: "Bones".into(),
                bone_motion_only: false,
                clamp_limits: false
            }
            .into()
        )
        .is_err()
    );
    assert_eq!(d.controls, controls);
    h.execute(
        &mut d,
        "Retarget",
        ActionEdit::Retarget {
            action: a,
            target,
            mapping,
            name: "Bones".into(),
            bone_motion_only: true,
            clamp_limits: false,
        }
        .into(),
    )
    .unwrap();
    assert_eq!(
        d.controls
            .actions
            .values()
            .next_back()
            .unwrap()
            .tracks
            .len(),
        1
    );
}
#[test]
fn ambiguous_target_names_are_never_auto_matched() {
    let (mut d, mut h, rig, set, _, bone) = fixture();
    let a = action(&mut d, &mut h, set, bone);
    let root = d.root.id;
    h.execute(
        &mut d,
        "Copy",
        CharacterEdit::Duplicate {
            rig,
            parent: root,
            offset: [80., 0.],
        }
        .into(),
    )
    .unwrap();
    let target = *d
        .characters
        .rigs
        .values()
        .find(|r| r.id != rig)
        .unwrap()
        .sets
        .keys()
        .next()
        .unwrap();
    h.execute(
        &mut d,
        "Another arm",
        CharacterEdit::AddRoot {
            set: target,
            head: [0., 0.],
            tip: [20., 0.],
            name: "ARM".into(),
        }
        .into(),
    )
    .unwrap();
    assert!(d.match_retarget_bones(a, target).is_empty());
}
