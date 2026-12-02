use scene_core::*;
use std::collections::BTreeMap;
fn fixture(n: u32) -> (Document, Id, Id) {
    let mut d = Document::new("Raster rig", 120, 100).unwrap();
    let root = d.root.id;
    let mut h = History::default();
    h.execute(
        &mut d,
        "Paint",
        RasterEdit::New {
            parent: root,
            name: "Cloth".into(),
            width: 120,
            height: 100,
        }
        .into(),
    )
    .unwrap();
    let node = d.root.children().unwrap()[0].id;
    h.execute(
        &mut d,
        "Mesh",
        TextureMeshEdit::Create {
            node,
            columns: n,
            rows: n,
        }
        .into(),
    )
    .unwrap();
    let mesh = *d.controls.meshes.keys().next().unwrap();
    (d, node, mesh)
}
fn middle(d: &Document, m: Id) -> Id {
    *d.controls.meshes[&m]
        .vertices
        .iter()
        .find(|(_, v)| v.rest == [60., 50.])
        .unwrap()
        .0
}
#[test]
fn grid_uvs_identity_inverse_and_capacity_are_validated_atomically() {
    let (mut d, node, m) = fixture(3);
    let source = d.clone();
    let mesh = &d.controls.meshes[&m];
    assert_eq!(mesh.vertices.len(), 9);
    assert_eq!(mesh.triangles.len(), 8);
    assert!(mesh.texture_identity());
    assert_eq!(
        mesh.texture_source(kurbo::Point::new(35., 25.)).unwrap(),
        kurbo::Point::new(35., 25.)
    );
    let mut h = History::default();
    assert!(
        h.execute(
            &mut d,
            "Second mesh",
            TextureMeshEdit::Create {
                node,
                columns: 3,
                rows: 3
            }
            .into()
        )
        .is_err()
    );
    assert_eq!(d, source);
    assert!(
        h.execute(
            &mut d,
            "Huge",
            TextureMeshEdit::Create {
                node,
                columns: 17,
                rows: 2
            }
            .into()
        )
        .is_err()
    );
    assert_eq!(d, source);
    for invalid in [0, 1, 2] {
        let mut c = d.controls.clone();
        let t = c.meshes.get_mut(&m).unwrap().texture.as_mut().unwrap();
        if invalid == 0 {
            t.uv.clear();
        } else if invalid == 1 {
            t.uv.insert(middle(&d, m), [f64::NAN, 0.5]);
        } else {
            let first = c.meshes[&m].triangles[0];
            c.meshes
                .get_mut(&m)
                .unwrap()
                .triangles
                .push([first[1], first[2], first[0]]);
        }
        assert!(
            h.execute(&mut d, "Invalid", Edit::SetControls(Box::new(c)))
                .is_err()
        );
        assert_eq!(d.root, source.root);
        assert_eq!(d.controls, source.controls);
    }
}
#[test]
fn insertion_splits_shared_edges_and_faces_and_undo_restores_topology() {
    for p in [[30., 25.], [20., 35.], [0., 25.]] {
        let (mut d, _, m) = fixture(3);
        let source = d.clone();
        let mut h = History::default();
        h.execute(
            &mut d,
            "Insert",
            TextureMeshEdit::Insert {
                mesh: m,
                position: p,
            }
            .into(),
        )
        .unwrap();
        d.validate().unwrap();
        assert_eq!(d.controls.meshes[&m].vertices.len(), 10);
        assert!(d.controls.meshes[&m].texture_identity());
        let changed = d.clone();
        h.undo(&mut d).unwrap();
        assert_eq!(d.controls, source.controls);
        h.redo(&mut d).unwrap();
        assert_eq!(d, changed);
    }
}
#[test]
fn interior_fan_removal_and_edge_flip_keep_source_coverage_and_surviving_ids() {
    let (mut d, _, m) = fixture(3);
    let v = middle(&d, m);
    let old = d.clone();
    let mut h = History::default();
    h.execute(
        &mut d,
        "Remove",
        TextureMeshEdit::RemoveVertex { mesh: m, vertex: v }.into(),
    )
    .unwrap();
    d.validate().unwrap();
    assert_eq!(d.controls.meshes[&m].vertices.len(), 8);
    assert!(d.controls.meshes[&m].texture_identity());
    h.undo(&mut d).unwrap();
    assert_eq!(d.controls, old.controls);
    let corner = *d.controls.meshes[&m].vertices.keys().next().unwrap();
    assert!(
        h.execute(
            &mut d,
            "Corner",
            TextureMeshEdit::RemoveVertex {
                mesh: m,
                vertex: corner
            }
            .into()
        )
        .is_err()
    );
    let (a, b) = *d.controls.meshes[&m]
        .edges()
        .iter()
        .find(|((a, b), count)| {
            **count == 2
                && d.controls.meshes[&m].vertices[a].rest == [0., 0.]
                && d.controls.meshes[&m].vertices[b].rest == [60., 50.]
        })
        .unwrap()
        .0;
    h.execute(
        &mut d,
        "Flip",
        TextureMeshEdit::Flip { mesh: m, a, b }.into(),
    )
    .unwrap();
    d.validate().unwrap();
    assert_eq!(
        d.controls.meshes[&m].vertices,
        old.controls.meshes[&m].vertices
    );
    assert_ne!(
        d.controls.meshes[&m].triangles,
        old.controls.meshes[&m].triangles
    );
}
#[test]
fn source_edit_keeps_uv_identity_and_rejects_crossings_boundaries_and_animated_topology() {
    let (mut d, _, m) = fixture(3);
    let v = middle(&d, m);
    let mut h = History::default();
    h.execute(
        &mut d,
        "Source",
        TextureMeshEdit::Source {
            mesh: m,
            positions: BTreeMap::from([(v, [70., 45.])]),
        }
        .into(),
    )
    .unwrap();
    assert!(d.controls.meshes[&m].texture_identity());
    let old = d.clone();
    assert!(
        h.execute(
            &mut d,
            "Collapse",
            TextureMeshEdit::Source {
                mesh: m,
                positions: BTreeMap::from([(v, [0., 0.])])
            }
            .into()
        )
        .is_err()
    );
    assert_eq!(d, old);
    h.execute(
        &mut d,
        "Pose",
        TextureMeshEdit::Pose {
            mesh: m,
            frame: 12,
            offsets: BTreeMap::from([(v, [8., -6.])]),
            create: true,
        }
        .into(),
    )
    .unwrap();
    let keyed = d.clone();
    assert!(
        h.execute(
            &mut d,
            "Topology after keys",
            TextureMeshEdit::Insert {
                mesh: m,
                position: [20., 20.]
            }
            .into()
        )
        .is_err()
    );
    assert_eq!(d, keyed);
}
#[test]
fn pose_is_one_undo_exact_redo_with_fold_autokey_and_lock_guards() {
    let (mut d, node, m) = fixture(3);
    let v = middle(&d, m);
    let source = d.clone();
    let mut h = History::default();
    assert!(
        h.execute(
            &mut d,
            "No key",
            TextureMeshEdit::Pose {
                mesh: m,
                frame: 12,
                offsets: BTreeMap::from([(v, [10., -8.])]),
                create: false
            }
            .into()
        )
        .is_err()
    );
    assert_eq!(d, source);
    h.execute(
        &mut d,
        "Pose",
        TextureMeshEdit::Pose {
            mesh: m,
            frame: 12,
            offsets: BTreeMap::from([(v, [10., -8.])]),
            create: true,
        }
        .into(),
    )
    .unwrap();
    assert_eq!(h.undo_len(), 1);
    let keyed = d.clone();
    assert_eq!(
        d.evaluate_frame(FrameTime::frame(12)).unwrap().meshes[&node].vertices[&v].offset,
        [10., -8.]
    );
    h.undo(&mut d).unwrap();
    assert_eq!(d.animation, source.animation);
    h.redo(&mut d).unwrap();
    assert_eq!(d, keyed);
    assert!(
        h.execute(
            &mut d,
            "Fold",
            TextureMeshEdit::Pose {
                mesh: m,
                frame: 12,
                offsets: BTreeMap::from([(v, [500., 0.])]),
                create: false
            }
            .into()
        )
        .is_err()
    );
    assert_eq!(d, keyed);
    d.root.find_mut(node).unwrap().locked = true;
    let locked = d.clone();
    assert!(
        h.execute(
            &mut d,
            "Locked",
            TextureMeshEdit::Pose {
                mesh: m,
                frame: 12,
                offsets: BTreeMap::from([(v, [1., 0.])]),
                create: false
            }
            .into()
        )
        .is_err()
    );
    assert_eq!(d, locked);
}
#[test]
fn normalized_bone_weights_drive_raster_vertices_and_prune_with_bone_undo() {
    let (mut d, node, m) = fixture(3);
    let mut h = History::default();
    h.execute(
        &mut d,
        "Bone",
        Edit::CreateBone {
            name: "Cloth bone".into(),
            parent: None,
            head: [0., 0.],
            tip: [120., 0.],
        },
    )
    .unwrap();
    let bone = *d.skeleton.bones.keys().next().unwrap();
    h.execute(
        &mut d,
        "Bind",
        TextureMeshEdit::AutoWeights {
            mesh: m,
            bones: vec![bone],
        }
        .into(),
    )
    .unwrap();
    assert_eq!(
        d.controls.meshes[&m]
            .texture
            .as_ref()
            .unwrap()
            .weights
            .len(),
        9
    );
    h.execute(
        &mut d,
        "Bend",
        Edit::SetAnimationKey {
            target: Channel::BoneAngle(bone),
            frame: 12,
            value: AnimValue::Angle(0.2),
            interpolation: Interpolation::Linear,
        },
    )
    .unwrap();
    let f = d.evaluate_frame(FrameTime::frame(12)).unwrap();
    let v = middle(&d, m);
    let p = kurbo::Affine::rotate(0.2) * kurbo::Point::new(60., 50.);
    let posed = &f.meshes[&node].vertices[&v];
    assert!((posed.rest[0] + posed.offset[0] - p.x).abs() < 1e-8);
    let bound = d.controls.clone();
    h.execute(&mut d, "Delete bone", Edit::DeleteBone(bone))
        .unwrap();
    assert!(
        d.controls.meshes[&m]
            .texture
            .as_ref()
            .unwrap()
            .weights
            .is_empty()
    );
    d.validate().unwrap();
    h.undo(&mut d).unwrap();
    assert_eq!(d.controls, bound);
}
#[test]
fn pins_compose_and_duplicates_reidentify_uv_weights_tracks_and_cleanup() {
    let (mut d, node, m) = fixture(3);
    let mut h = History::default();
    let v = middle(&d, m);
    h.execute(
        &mut d,
        "Pin",
        Edit::NewControl(NewControl::Pin {
            name: "Center".into(),
            node,
            rest: [60., 50.],
            radius: 80.,
        }),
    )
    .unwrap();
    let pin = *d.controls.pins.keys().next().unwrap();
    h.execute(
        &mut d,
        "Move pin",
        Edit::SetAnimationKey {
            target: Channel::PinPosition(pin),
            frame: 12,
            value: AnimValue::Vector([64., 45.]),
            interpolation: Interpolation::Linear,
        },
    )
    .unwrap();
    let f = d.evaluate_frame(FrameTime::frame(12)).unwrap();
    assert_eq!(f.meshes[&node].vertices[&v].offset, [4., -5.]);
    h.execute(
        &mut d,
        "Pose",
        TextureMeshEdit::Pose {
            mesh: m,
            frame: 12,
            offsets: BTreeMap::from([(v, [2., 0.])]),
            create: true,
        }
        .into(),
    )
    .unwrap();
    h.execute(
        &mut d,
        "Duplicate",
        Edit::DuplicateLayer {
            node,
            linked_geometry: false,
        },
    )
    .unwrap();
    assert_eq!(d.controls.meshes.len(), 2);
    let copied = d
        .controls
        .meshes
        .values()
        .find(|other| other.id != m)
        .unwrap();
    assert!(
        copied
            .vertices
            .keys()
            .all(|id| !d.controls.meshes[&m].vertices.contains_key(id))
    );
    assert_eq!(copied.texture.as_ref().unwrap().uv.len(), 9);
    assert!(
        d.animation
            .tracks
            .values()
            .any(|t| matches!(t.target,Channel::MeshVertex {mesh,..} if mesh==copied.id))
    );
    d.validate().unwrap();
    h.execute(
        &mut d,
        "Remove mesh",
        Edit::DeleteControl {
            kind: ControlKind::Mesh,
            id: m,
        },
    )
    .unwrap();
    assert!(d.controls.pins.values().all(|p| !p.nodes.contains(&node)));
    assert!(
        d.animation
            .tracks
            .values()
            .all(|t| !matches!(t.target,Channel::MeshVertex {mesh,..} if mesh==m))
    );
    d.validate().unwrap();
}

#[test]
fn combined_deformed_surface_budget_rejects_a_fifth_four_megapixel_mesh() {
    let mut d = Document::new("Mesh budget", 512, 512).unwrap();
    let root = d.root.id;
    let mut h = History::default();
    for n in 0..5 {
        h.execute(
            &mut d,
            "Source",
            RasterEdit::New {
                parent: root,
                name: format!("Source {n}"),
                width: 512,
                height: 512,
            }
            .into(),
        )
        .unwrap();
        let node = d.root.children().unwrap().last().unwrap().id;
        h.execute(
            &mut d,
            "Mesh",
            TextureMeshEdit::Create {
                node,
                columns: 2,
                rows: 2,
            }
            .into(),
        )
        .unwrap();
        let mesh = d.controls.meshes.values().find(|m| m.node == node).unwrap();
        let id = mesh.id;
        let offsets = mesh
            .vertices
            .iter()
            .map(|(id, v)| (*id, [v.rest[0] * 3., v.rest[1] * 3.]))
            .collect();
        let before = d.clone();
        let result = h.execute(
            &mut d,
            "Scale",
            TextureMeshEdit::Pose {
                mesh: id,
                frame: 0,
                offsets,
                create: true,
            }
            .into(),
        );
        if n < 4 {
            assert!(result.is_ok());
        } else {
            assert!(result.is_err());
            assert_eq!(d, before);
        }
    }
}
