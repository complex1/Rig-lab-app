use scene_core::*;

fn scene() -> (Document, NodeId, GeometryId, PointId) {
    let mut doc = Document::new("Test", 320, 240).unwrap();
    let geometry = doc
        .add_geometry(&Curve(vec![
            CurveCommand::Move([10., 10.]),
            CurveCommand::Cubic([40., 10.], [60., 60.], [90., 60.]),
            CurveCommand::Line([10., 60.]),
            CurveCommand::Close,
        ]))
        .unwrap();
    let node = doc.ids.allocate().unwrap();
    doc.root.children_mut().unwrap().push(Node {
        id: node,
        source_id: "source-path".into(),
        name: "Shape".into(),
        visible: true,
        locked: false,
        transform: IDENTITY,
        content: Content::Path {
            geometry,
            fill: Some(Paint::Solid([0.2, 0.5, 0.8, 1.])),
            outline: None,
            even_odd: false,
            stroke_first: false,
            bound: false,
        },
    });
    let point = *doc.geometries[&geometry].points.keys().next().unwrap();
    doc.validate().unwrap();
    (doc, node, geometry, point)
}

#[test]
fn point_ids_survive_movement_reordering_and_serialization() {
    let (mut doc, node, geometry, point) = scene();
    let mut history = History::default();
    let ids = doc.geometries[&geometry].all_ids();
    history
        .execute(
            &mut doc,
            "Move point",
            Edit::MovePoint {
                node,
                point,
                to: [15., 20.],
                follow_handles: true,
            },
        )
        .unwrap();
    let root = doc.root.id;
    history
        .execute(
            &mut doc,
            "Group",
            Edit::NewGroup {
                parent: root,
                name: "Group".into(),
            },
        )
        .unwrap();
    let group = doc.root.children().unwrap().last().unwrap().id;
    history
        .execute(
            &mut doc,
            "Move layer",
            Edit::ReparentLayer {
                node,
                parent: group,
                index: 0,
            },
        )
        .unwrap();
    let bytes = serde_json::to_vec(&doc).unwrap();
    let reopened: Document = serde_json::from_slice(&bytes).unwrap();
    reopened.validate().unwrap();
    assert_eq!(ids, reopened.geometries[&geometry].all_ids());
    assert_eq!(
        reopened.geometries[&geometry].points[&point].position,
        [15., 20.]
    );
}

#[test]
fn pointer_transaction_is_one_undo_entry_and_cancel_preserves_redo() {
    let (mut doc, node, geometry, point) = scene();
    let before = doc.geometries[&geometry].clone();
    let mut history = History::default();
    history.begin("Move point").unwrap();
    for x in 11..30 {
        history
            .execute(
                &mut doc,
                "Move point",
                Edit::MovePoint {
                    node,
                    point,
                    to: [x as f64, 20.],
                    follow_handles: true,
                },
            )
            .unwrap();
    }
    history.commit();
    assert_eq!(history.undo_len(), 1);
    history.undo(&mut doc).unwrap();
    assert_eq!(doc.geometries[&geometry], before);
    assert!(!history.is_dirty());
    history.begin("Cancelled drag").unwrap();
    history
        .execute(
            &mut doc,
            "Move point",
            Edit::MovePoint {
                node,
                point,
                to: [99., 99.],
                follow_handles: false,
            },
        )
        .unwrap();
    history.cancel(&mut doc).unwrap();
    assert_eq!(doc.geometries[&geometry], before);
    assert!(history.redo_label().is_some());
    history.redo(&mut doc).unwrap();
    assert_eq!(
        doc.geometries[&geometry].points[&point].position,
        [29., 20.]
    );
}

#[test]
fn deleting_shared_geometry_keeps_other_shape_and_undo_restores_exact_ids() {
    let (mut doc, node, geometry, _) = scene();
    let mut history = History::default();
    history
        .execute(
            &mut doc,
            "Linked copy",
            Edit::DuplicateLayer {
                node,
                linked_geometry: true,
            },
        )
        .unwrap();
    let copy = doc.root.children().unwrap()[1].clone();
    let geometry_ids = doc.geometries[&geometry].all_ids();
    history
        .execute(&mut doc, "Delete", Edit::DeleteLayer { node })
        .unwrap();
    assert!(doc.geometries.contains_key(&geometry));
    history.undo(&mut doc).unwrap();
    assert_eq!(doc.root.children().unwrap()[1], copy);
    assert_eq!(doc.geometries[&geometry].all_ids(), geometry_ids);
    history
        .execute(&mut doc, "Delete", Edit::DeleteLayer { node: copy.id })
        .unwrap();
    history
        .execute(&mut doc, "Delete", Edit::DeleteLayer { node })
        .unwrap();
    assert!(!doc.geometries.contains_key(&geometry));
    history.undo(&mut doc).unwrap();
    assert_eq!(doc.geometries[&geometry].all_ids(), geometry_ids);
    doc.validate().unwrap();
}

#[test]
fn independent_copy_and_redo_keep_their_own_stable_ids() {
    let (mut doc, node, geometry, _) = scene();
    let mut history = History::default();
    history
        .execute(
            &mut doc,
            "Duplicate",
            Edit::DuplicateLayer {
                node,
                linked_geometry: false,
            },
        )
        .unwrap();
    let copy = doc.root.children().unwrap()[1].clone();
    let Content::Path {
        geometry: copy_geometry,
        ..
    } = copy.content
    else {
        panic!()
    };
    assert_ne!(geometry, copy_geometry);
    let copy_ids = doc.geometries[&copy_geometry].all_ids();
    assert!(
        copy_ids
            .iter()
            .all(|id| !doc.geometries[&geometry].all_ids().contains(id))
    );
    history.undo(&mut doc).unwrap();
    history.redo(&mut doc).unwrap();
    assert_eq!(doc.root.children().unwrap()[1], copy);
    assert_eq!(doc.geometries[&copy_geometry].all_ids(), copy_ids);
    history.undo(&mut doc).unwrap();
    let high_water = doc.ids.next;
    let root = doc.root.id;
    history
        .execute(
            &mut doc,
            "New group",
            Edit::NewGroup {
                parent: root,
                name: "Fresh".into(),
            },
        )
        .unwrap();
    assert!(doc.root.children().unwrap().last().unwrap().id >= high_water);
    assert!(history.redo_label().is_none());
}

#[test]
fn reparent_preserves_world_transform_and_undo_restores_local_matrix() {
    let (mut doc, node, _, _) = scene();
    let mut history = History::default();
    let root = doc.root.id;
    history
        .execute(
            &mut doc,
            "Group",
            Edit::NewGroup {
                parent: root,
                name: "Transformed".into(),
            },
        )
        .unwrap();
    let group = doc.root.children().unwrap()[1].id;
    history
        .execute(
            &mut doc,
            "Transform",
            Edit::SetTransform {
                node: group,
                transform: [-1., 0.2, 0.3, 1.5, 120., 25.],
            },
        )
        .unwrap();
    let original = doc.world_transform(node).unwrap();
    let local = doc.root.find(node).unwrap().transform;
    history
        .execute(
            &mut doc,
            "Reparent",
            Edit::ReparentLayer {
                node,
                parent: group,
                index: 0,
            },
        )
        .unwrap();
    let current = doc.world_transform(node).unwrap();
    for (a, b) in original.as_coeffs().iter().zip(current.as_coeffs()) {
        assert!((*a - b).abs() < 1e-10);
    }
    history.undo(&mut doc).unwrap();
    assert_eq!(doc.root.find(node).unwrap().transform, local);
    assert_eq!(doc.parent_of(node), Some((root, 0)));
}

#[test]
fn cycles_locks_and_invalid_batches_do_not_damage_document() {
    let (mut doc, node, geometry, point) = scene();
    let mut history = History::default();
    let root = doc.root.id;
    assert!(
        history
            .execute(
                &mut doc,
                "Cycle",
                Edit::ReparentLayer {
                    node: root,
                    parent: node,
                    index: 0
                }
            )
            .is_err()
    );
    history
        .execute(&mut doc, "Lock", Edit::SetLocked { node, locked: true })
        .unwrap();
    let before = doc.clone();
    assert!(
        history
            .execute(
                &mut doc,
                "Move",
                Edit::MovePoint {
                    node,
                    point,
                    to: [55., 55.],
                    follow_handles: false
                }
            )
            .is_err()
    );
    assert_eq!(doc, before);
    history.undo(&mut doc).unwrap();
    let before = doc.clone();
    let invalid_rig = Rig {
        upper: -1.,
        ..doc.rig.clone()
    };
    assert!(
        history
            .execute(
                &mut doc,
                "Bad batch",
                Edit::Batch(vec![
                    Edit::MovePoint {
                        node,
                        point,
                        to: [55., 55.],
                        follow_handles: true
                    },
                    Edit::SetRig(invalid_rig)
                ])
            )
            .is_err()
    );
    assert_eq!(doc, before);
    assert!(history.redo_label().is_some());
    assert_eq!(
        doc.geometries[&geometry].points[&point].position,
        [10., 10.]
    );
}

#[test]
fn locked_alias_protects_shared_geometry() {
    let (mut doc, node, _, point) = scene();
    let mut history = History::default();
    history
        .execute(
            &mut doc,
            "Link",
            Edit::DuplicateLayer {
                node,
                linked_geometry: true,
            },
        )
        .unwrap();
    let copy = doc.root.children().unwrap()[1].id;
    history
        .execute(
            &mut doc,
            "Lock",
            Edit::SetLocked {
                node: copy,
                locked: true,
            },
        )
        .unwrap();
    assert!(
        history
            .execute(
                &mut doc,
                "Move",
                Edit::MovePoint {
                    node,
                    point,
                    to: [20., 20.],
                    follow_handles: false
                }
            )
            .is_err()
    );
}

#[test]
fn saved_state_is_correct_across_undo_redo_and_noop() {
    let (mut doc, node, _, _) = scene();
    let mut history = History::default();
    history
        .execute(
            &mut doc,
            "Rename",
            Edit::RenameLayer {
                node,
                name: "Renamed".into(),
            },
        )
        .unwrap();
    history.mark_saved();
    assert!(!history.is_dirty());
    let revision = history.revision();
    assert!(
        !history
            .execute(
                &mut doc,
                "Rename",
                Edit::RenameLayer {
                    node,
                    name: "Renamed".into()
                }
            )
            .unwrap()
    );
    assert_eq!(history.revision(), revision);
    history.undo(&mut doc).unwrap();
    assert!(history.is_dirty());
    history.redo(&mut doc).unwrap();
    assert!(!history.is_dirty());
}

#[test]
fn returning_a_drag_to_its_start_does_not_create_a_dirty_undo_entry() {
    let (mut doc, node, _, point) = scene();
    let before = doc.clone();
    let mut history = History::default();
    history.begin("No net movement").unwrap();
    for to in [[20., 20.], [35., 30.], [10., 10.]] {
        history
            .execute(
                &mut doc,
                "Move",
                Edit::MovePoint {
                    node,
                    point,
                    to,
                    follow_handles: true,
                },
            )
            .unwrap();
    }
    history.commit();
    assert!(doc == before);
    assert!(!history.is_dirty());
    assert_eq!(history.undo_len(), 0);
}

#[test]
fn sibling_reorder_undo_and_redo_preserve_identity_and_placement() {
    let (mut doc, node, _, _) = scene();
    let mut history = History::default();
    history
        .execute(
            &mut doc,
            "Copy",
            Edit::DuplicateLayer {
                node,
                linked_geometry: false,
            },
        )
        .unwrap();
    let copy = doc.root.children().unwrap()[1].id;
    let root = doc.root.id;
    let world = doc.world_transform(node).unwrap();
    history
        .execute(
            &mut doc,
            "Reorder",
            Edit::ReparentLayer {
                node,
                parent: root,
                index: 1,
            },
        )
        .unwrap();
    assert_eq!(
        doc.root
            .children()
            .unwrap()
            .iter()
            .map(|n| n.id)
            .collect::<Vec<_>>(),
        vec![copy, node]
    );
    assert_eq!(world, doc.world_transform(node).unwrap());
    history.undo(&mut doc).unwrap();
    assert_eq!(doc.root.children().unwrap()[0].id, node);
    history.redo(&mut doc).unwrap();
    assert_eq!(doc.root.children().unwrap()[1].id, node);
}
