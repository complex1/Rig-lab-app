use scene_core::*;
fn prepared(value: &str, width: f64) -> PreparedText {
    let curve = DrawingShape::Rectangle {
        from: [0., 0.],
        to: [width, 40.],
    }
    .curve()
    .unwrap();
    PreparedText {
        object: TextObject {
            source: TextSource {
                text: value.into(),
                ..Default::default()
            },
            fonts: vec![TextFont {
                family: "Unavailable fixture font".into(),
                fingerprint: asset_hash(b"fixture font identity"),
                index: 0,
            }],
            layout_size: [width, 60.],
            glyph_count: 4,
            missing_glyphs: 0,
            warnings: Vec::new(),
            outline_hash: text_curve_hash(&curve),
        },
        curve,
    }
}
fn create() -> (Document, History, Id) {
    let mut d = Document::new("Text", 800, 600).unwrap();
    let mut h = History::default();
    let parent = d.root.id;
    h.execute(
        &mut d,
        "Text",
        TextEdit::Create {
            parent,
            position: [20., 30.],
            text: prepared("Café\nΚαλημέρα", 120.),
            color: [0.1, 0.2, 0.3, 1.],
        }
        .into(),
    )
    .unwrap();
    let node = *d.artwork.texts.keys().next().unwrap();
    (d, h, node)
}
#[test]
fn text_reshape_undo_conversion_preserve_layer_identity_and_animation() {
    let (mut d, mut h, node) = create();
    h.execute(
        &mut d,
        "Motion",
        Edit::SetAnimationKey {
            target: Channel::LayerPosition(node),
            frame: 12,
            value: AnimValue::Vector([70., 0.]),
            interpolation: Interpolation::Linear,
        },
    )
    .unwrap();
    let old = d.clone();
    let ids = old.geometries[&node_geometry(&d, node).unwrap().id].all_ids();
    h.execute(
        &mut d,
        "Reshape",
        TextEdit::Update {
            node,
            text: prepared("New 字", 180.),
        }
        .into(),
    )
    .unwrap();
    assert_eq!(d.root.find(node).unwrap(), old.root.find(node).unwrap());
    assert_eq!(d.animation, old.animation);
    assert_ne!(node_geometry(&d, node).unwrap().all_ids(), ids);
    h.undo(&mut d).unwrap();
    assert_eq!(d.artwork, old.artwork);
    assert_eq!(d.geometries, old.geometries);
    h.redo(&mut d).unwrap();
    let glyphs = d.geometries.clone();
    let n = h.undo_len();
    h.execute(
        &mut d,
        "Outlines",
        TextEdit::ConvertToOutlines { node }.into(),
    )
    .unwrap();
    assert_eq!(h.undo_len(), n + 1);
    assert!(d.artwork.texts.is_empty());
    assert_eq!(d.geometries, glyphs);
    h.undo(&mut d).unwrap();
    assert!(d.artwork.texts.contains_key(&node));
    assert_eq!(d.geometries, glyphs);
}
#[test]
fn text_duplicates_are_independent_and_deletion_restores_editable_source() {
    let (mut d, mut h, node) = create();
    h.execute(
        &mut d,
        "Copy",
        Edit::DuplicateLayer {
            node,
            linked_geometry: true,
        },
    )
    .unwrap();
    assert_eq!(d.artwork.texts.len(), 2);
    let copy = *d.artwork.texts.keys().find(|id| **id != node).unwrap();
    assert_ne!(
        node_geometry(&d, copy).unwrap().id,
        node_geometry(&d, node).unwrap().id
    );
    let copy_geometry = node_geometry(&d, copy).unwrap().clone();
    h.execute(
        &mut d,
        "Edit original",
        TextEdit::Update {
            node,
            text: prepared("Changed", 200.),
        }
        .into(),
    )
    .unwrap();
    assert_eq!(node_geometry(&d, copy).unwrap(), &copy_geometry);
    h.execute(&mut d, "Delete", Edit::DeleteLayer { node: copy })
        .unwrap();
    assert!(!d.artwork.texts.contains_key(&copy));
    h.undo(&mut d).unwrap();
    assert!(d.artwork.texts.contains_key(&copy));
    assert_eq!(node_geometry(&d, copy).unwrap(), &copy_geometry);
    d.validate().unwrap();
}
#[test]
fn cached_text_rejects_point_changes_bad_caches_and_locked_updates_without_history() {
    let (mut d, mut h, node) = create();
    let point = *node_geometry(&d, node)
        .unwrap()
        .points
        .keys()
        .next()
        .unwrap();
    let old = d.clone();
    let n = h.undo_len();
    assert!(
        h.execute(
            &mut d,
            "Point",
            Edit::MovePoint {
                node,
                point,
                to: [10., 10.],
                follow_handles: false
            }
        )
        .is_err()
    );
    assert!(
        h.execute(
            &mut d,
            "Point key",
            Edit::SetAnimationKey {
                target: Channel::PointOffset { node, point },
                frame: 0,
                value: AnimValue::Vector([1., 1.]),
                interpolation: Interpolation::Linear
            }
        )
        .is_err()
    );
    assert_eq!(d.root, old.root);
    assert_eq!(d.animation, old.animation);
    let mut bad = prepared("Bad", 30.);
    bad.curve.0.clear();
    let ids = d.ids.clone();
    assert!(
        h.execute(
            &mut d,
            "Bad cache",
            TextEdit::Update { node, text: bad }.into()
        )
        .is_err()
    );
    assert_eq!(d.ids, ids);
    assert_eq!(h.undo_len(), n);
    d.root.find_mut(node).unwrap().locked = true;
    assert!(
        h.execute(
            &mut d,
            "Locked",
            TextEdit::Update {
                node,
                text: prepared("Locked", 60.)
            }
            .into()
        )
        .is_err()
    );
    assert_eq!(h.undo_len(), n);
    d.root.find_mut(node).unwrap().locked = false;
    h.execute(
        &mut d,
        "Convert",
        TextEdit::ConvertToOutlines { node }.into(),
    )
    .unwrap();
    assert!(
        h.execute(
            &mut d,
            "Point",
            Edit::MovePoint {
                node,
                point,
                to: [10., 10.],
                follow_handles: false
            }
        )
        .unwrap()
    );
}
