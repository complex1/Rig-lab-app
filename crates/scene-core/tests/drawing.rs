use scene_core::*;
fn run(doc: &mut Document, h: &mut History, e: ArtEdit) {
    h.execute(doc, "Art", e.into()).unwrap();
}
fn rect(parent: Id, style: Option<Id>) -> ArtEdit {
    ArtEdit::Draw {
        parent,
        name: "Rectangle".into(),
        shape: DrawingShape::Rectangle {
            from: [10., 20.],
            to: [90., 80.],
        },
        fill: Some(Paint::Solid([1., 0., 0., 1.])),
        outline: None,
        style,
    }
}
#[test]
fn drawing_tools_allocate_editable_ids_and_undo_cleans_resources() {
    let mut d = Document::new("Drawing", 320, 240).unwrap();
    let mut h = History::default();
    let root = d.root.id;
    for shape in [
        DrawingShape::Rectangle {
            from: [0., 0.],
            to: [100., 50.],
        },
        DrawingShape::Ellipse {
            from: [20., 20.],
            to: [90., 70.],
        },
        DrawingShape::Polyline {
            points: vec![[0., 0.], [10., 30.], [40., 20.]],
            closed: false,
            smooth: true,
        },
    ] {
        run(
            &mut d,
            &mut h,
            ArtEdit::Draw {
                parent: root,
                name: "Native".into(),
                shape,
                fill: None,
                outline: Some(Box::new(Outline {
                    paint: Paint::Solid([0., 0., 0., 1.]),
                    width: 3.,
                    cap: 1,
                    join: 1,
                    miter_limit: 4.,
                    dash: vec![],
                    dash_offset: 0.,
                })),
                style: None,
            },
        );
    }
    let saved = d.clone();
    assert_eq!(d.stats().0, 3);
    assert!(
        d.geometries
            .values()
            .any(|g| g.points.values().any(|p| p.role == PointRole::Handle))
    );
    for _ in 0..3 {
        h.undo(&mut d).unwrap();
    }
    assert!(d.geometries.is_empty());
    assert!(d.root.children().unwrap().is_empty());
    let high = d.ids.next;
    for _ in 0..3 {
        h.redo(&mut d).unwrap();
    }
    assert_eq!(d, saved);
    assert_eq!(d.ids.next, high);
}
#[test]
fn exposures_hold_blank_before_first_and_subframes_do_not_mutate_source() {
    let mut d = Document::new("Cells", 320, 240).unwrap();
    let mut h = History::default();
    let group = d.ids.next;
    let root = d.root.id;
    run(
        &mut d,
        &mut h,
        ArtEdit::NewDrawing {
            parent: root,
            name: "Drawings".into(),
        },
    );
    run(
        &mut d,
        &mut h,
        ArtEdit::NewCell {
            drawing: group,
            frame: 6,
            copy: None,
        },
    );
    let a = d.artwork.drawings[&group]
        .sample(FrameTime::frame(6))
        .unwrap();
    run(&mut d, &mut h, rect(a, None));
    run(
        &mut d,
        &mut h,
        ArtEdit::NewCell {
            drawing: group,
            frame: 12,
            copy: Some(a),
        },
    );
    let b = d.artwork.drawings[&group]
        .sample(FrameTime::frame(12))
        .unwrap();
    assert_ne!(a, b);
    run(
        &mut d,
        &mut h,
        ArtEdit::SetExposure {
            drawing: group,
            frame: 24,
            cell: None,
        },
    );
    let saved = d.clone();
    for (time, cell) in [
        (0, None),
        (6, Some(a)),
        (11, Some(a)),
        (12, Some(b)),
        (23, Some(b)),
        (24, None),
        (119, None),
    ] {
        let f = d.evaluate_frame(FrameTime::frame(time)).unwrap();
        let children = f.root.find(group).unwrap().children().unwrap();
        assert_eq!(
            children
                .iter()
                .filter(|n| n.visible)
                .map(|n| n.id)
                .collect::<Vec<_>>(),
            cell.into_iter().collect::<Vec<_>>()
        );
    }
    assert_eq!(
        d.artwork.drawings[&group].sample(FrameTime::new(239, 20).unwrap()),
        Some(a)
    );
    assert_eq!(d, saved);
}
#[test]
fn exposure_retime_collision_rolls_back_and_deleting_a_cell_blanks_its_holds() {
    let mut d = Document::new("Cells", 320, 240).unwrap();
    let mut h = History::default();
    let root = d.root.id;
    let group = d.ids.next;
    run(
        &mut d,
        &mut h,
        ArtEdit::NewDrawing {
            parent: root,
            name: "Layer".into(),
        },
    );
    run(
        &mut d,
        &mut h,
        ArtEdit::NewCell {
            drawing: group,
            frame: 0,
            copy: None,
        },
    );
    let cell = d.artwork.drawings[&group]
        .sample(FrameTime::frame(0))
        .unwrap();
    run(
        &mut d,
        &mut h,
        ArtEdit::SetExposure {
            drawing: group,
            frame: 10,
            cell: None,
        },
    );
    let id = d.artwork.drawings[&group].exposures[0].id;
    let old = d.clone();
    assert!(
        h.execute(
            &mut d,
            "Collision",
            ArtEdit::MoveExposure {
                drawing: group,
                id,
                frame: 10
            }
            .into()
        )
        .is_err()
    );
    assert_eq!(d, old);
    h.execute(&mut d, "Delete cell", Edit::DeleteLayer { node: cell })
        .unwrap();
    assert_eq!(d.artwork.drawings[&group].sample(FrameTime::frame(0)), None);
    h.undo(&mut d).unwrap();
    assert_eq!(d, old);
    run(
        &mut d,
        &mut h,
        ArtEdit::MoveExposure {
            drawing: group,
            id,
            frame: 3,
        },
    );
    assert_eq!(d.artwork.drawings[&group].exposures[0].id, id);
}
#[test]
fn linked_styles_apply_before_animation_detach_keeps_appearance_and_locks_are_respected() {
    let mut d = Document::new("Styles", 320, 240).unwrap();
    let mut h = History::default();
    let root = d.root.id;
    run(
        &mut d,
        &mut h,
        ArtEdit::NewStyle {
            name: "Ink".into(),
            fill: Some(Paint::Solid([0., 1., 0., 1.])),
            outline: None,
        },
    );
    let style = *d.artwork.styles.keys().next().unwrap();
    run(&mut d, &mut h, rect(root, Some(style)));
    let node = d.root.children().unwrap()[0].id;
    let f = d.evaluate_frame(FrameTime::frame(0)).unwrap();
    assert!(matches!(
        f.root.find(node).unwrap().content,
        Content::Path {
            fill: Some(Paint::Solid([0., 1., 0., 1.])),
            ..
        }
    ));
    h.execute(
        &mut d,
        "Key",
        Edit::SetAnimationKey {
            target: Channel::FillColor(node),
            frame: 5,
            value: AnimValue::Color([0., 0., 1., 1.]),
            interpolation: Interpolation::Linear,
        },
    )
    .unwrap();
    let f = d.evaluate_frame(FrameTime::frame(5)).unwrap();
    assert!(matches!(
        f.root.find(node).unwrap().content,
        Content::Path {
            fill: Some(Paint::Solid([0., 0., 1., 1.])),
            ..
        }
    ));
    h.execute(&mut d, "Lock", Edit::SetLocked { node, locked: true })
        .unwrap();
    let mut s = d.artwork.styles[&style].clone();
    s.name = "Changed".into();
    assert!(
        h.execute(&mut d, "Style", ArtEdit::UpdateStyle(s).into())
            .is_err()
    );
    h.undo(&mut d).unwrap();
    run(&mut d, &mut h, ArtEdit::LinkStyle { node, style: None });
    assert!(!d.artwork.links.contains_key(&node));
    assert!(matches!(
        d.root.find(node).unwrap().content,
        Content::Path {
            fill: Some(Paint::Solid([0., 1., 0., 1.])),
            ..
        }
    ));
}
#[test]
fn masks_validate_ancestry_and_duplicate_remaps_sources_and_exposures() {
    let mut d = Document::new("Effects", 320, 240).unwrap();
    let mut h = History::default();
    let root = d.root.id;
    let group = d.ids.next;
    h.execute(
        &mut d,
        "Group",
        Edit::NewGroup {
            parent: root,
            name: "Group".into(),
        },
    )
    .unwrap();
    run(&mut d, &mut h, rect(group, None));
    let source = d.root.find(group).unwrap().children().unwrap()[0].id;
    run(
        &mut d,
        &mut h,
        ArtEdit::Effect {
            group,
            effect: Some(GroupEffect {
                blend: LayerBlend::Multiply,
                mask: Some(AlphaMask {
                    mode: MaskMode::Alpha,
                    source,
                    inverted: false,
                }),
            }),
        },
    );
    let old = d.clone();
    assert!(
        h.execute(
            &mut d,
            "Bad mask",
            ArtEdit::Effect {
                group,
                effect: Some(GroupEffect {
                    blend: LayerBlend::Normal,
                    mask: Some(AlphaMask {
                        mode: MaskMode::Alpha,
                        source: root,
                        inverted: false
                    })
                })
            }
            .into()
        )
        .is_err()
    );
    assert_eq!(d, old);
    h.execute(
        &mut d,
        "Copy",
        Edit::DuplicateLayer {
            node: group,
            linked_geometry: false,
        },
    )
    .unwrap();
    let copy = d.root.children().unwrap()[1].id;
    let copiedsource = d.artwork.effects[&copy].mask.as_ref().unwrap().source;
    assert_ne!(source, copiedsource);
    assert!(d.root.find(copy).unwrap().find(copiedsource).is_some());
    h.execute(&mut d, "Delete source", Edit::DeleteLayer { node: source })
        .unwrap();
    assert!(d.artwork.effects[&group].mask.is_none());
    h.undo(&mut d).unwrap();
    assert_eq!(d.artwork.effects[&group], old.artwork.effects[&group]);
}
#[test]
fn drawing_switch_conflicts_and_nonfinite_geometry_are_rejected() {
    let mut d = Document::new("Invalid", 320, 240).unwrap();
    let mut h = History::default();
    let root = d.root.id;
    run(&mut d, &mut h, ArtEdit::MakeDrawing { group: root });
    let old = d.clone();
    assert!(
        h.execute(
            &mut d,
            "Switch",
            Edit::NewControl(NewControl::Switch { group: root })
        )
        .is_err()
    );
    assert_eq!(d.root, old.root);
    assert!(
        h.execute(
            &mut d,
            "Invalid",
            ArtEdit::Draw {
                parent: root,
                name: "Bad".into(),
                shape: DrawingShape::Polyline {
                    points: vec![[f64::NAN, 0.], [10., 10.]],
                    closed: false,
                    smooth: false
                },
                fill: None,
                outline: None,
                style: None
            }
            .into()
        )
        .is_err()
    );
    assert!(d.geometries.is_empty());
    assert!(
        h.execute(
            &mut d,
            "Direct artwork in exposure layer",
            rect(root, None).into()
        )
        .is_err()
    );
    assert!(d.geometries.is_empty());
}

#[test]
fn copying_a_drawing_layer_remaps_cells_and_exposure_ids_and_keeps_styles_shared() {
    let mut d = Document::new("Copies", 320, 240).unwrap();
    let mut h = History::default();
    let root = d.root.id;
    let group = d.ids.next;
    run(
        &mut d,
        &mut h,
        ArtEdit::NewDrawing {
            parent: root,
            name: "Drawings".into(),
        },
    );
    run(
        &mut d,
        &mut h,
        ArtEdit::NewCell {
            drawing: group,
            frame: 0,
            copy: None,
        },
    );
    let cell = d.artwork.drawings[&group]
        .sample(FrameTime::frame(0))
        .unwrap();
    run(&mut d, &mut h, rect(cell, None));
    let old = d.artwork.drawings[&group].clone();
    h.execute(
        &mut d,
        "Copy drawings",
        Edit::DuplicateLayer {
            node: group,
            linked_geometry: false,
        },
    )
    .unwrap();
    let copied = d.root.children().unwrap()[1].id;
    let new = &d.artwork.drawings[&copied];
    assert_ne!(old.exposures[0].id, new.exposures[0].id);
    assert_ne!(old.exposures[0].cell, new.exposures[0].cell);
    assert!(
        d.root
            .find(copied)
            .unwrap()
            .find(new.exposures[0].cell.unwrap())
            .is_some()
    );
    let saved = d.clone();
    h.undo(&mut d).unwrap();
    assert_eq!(d.artwork.drawings.len(), 1);
    h.redo(&mut d).unwrap();
    assert_eq!(d, saved);
}
