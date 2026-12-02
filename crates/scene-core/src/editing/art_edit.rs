use super::*;

#[derive(Clone, Debug)]
pub enum ArtEdit {
    FillRegion {
        source: NodeId,
        curve: Curve,
        color: [f32; 4],
    },
    Draw {
        parent: NodeId,
        name: String,
        shape: DrawingShape,
        fill: Option<Paint>,
        outline: Option<Box<Outline>>,
        style: Option<Id>,
    },
    NewDrawing {
        parent: NodeId,
        name: String,
    },
    MakeDrawing {
        group: NodeId,
    },
    NewCell {
        drawing: NodeId,
        frame: u32,
        copy: Option<NodeId>,
    },
    SetExposure {
        drawing: NodeId,
        frame: u32,
        cell: Option<NodeId>,
    },
    MoveExposure {
        drawing: NodeId,
        id: Id,
        frame: u32,
    },
    DeleteExposure {
        drawing: NodeId,
        id: Id,
    },
    NewStyle {
        name: String,
        fill: Option<Paint>,
        outline: Option<Box<Outline>>,
    },
    UpdateStyle(ArtStyle),
    LinkStyle {
        node: NodeId,
        style: Option<Id>,
    },
    DeleteStyle(Id),
    SetOutline {
        node: NodeId,
        outline: Option<Box<Outline>>,
    },
    Effect {
        group: NodeId,
        effect: Option<GroupEffect>,
    },
}
impl From<ArtEdit> for Edit {
    fn from(e: ArtEdit) -> Edit {
        Edit::Art(Box::new(e))
    }
}
fn exposure(
    doc: &mut Document,
    art: &mut Artwork,
    group: Id,
    frame: u32,
    cell: Option<Id>,
) -> Result<()> {
    editable(doc, group)?;
    ensure!(frame < MAX_FRAME, "Exposure exceeds frame bounds");
    let drawing = art
        .drawings
        .get_mut(&group)
        .context("Select a drawing layer")?;
    if let Some(e) = drawing.exposures.iter_mut().find(|e| e.frame == frame) {
        e.cell = cell;
    } else {
        drawing.exposures.push(Exposure {
            id: doc.ids.allocate()?,
            frame,
            cell,
        });
        drawing.exposures.sort_by_key(|e| e.frame);
    }
    Ok(())
}
pub(super) fn create(doc: &mut Document, edit: ArtEdit) -> Result<Patch> {
    let mut art = doc.artwork.clone();
    let mut patches = Vec::new();
    match edit {
        ArtEdit::FillRegion {
            source,
            curve,
            color,
        } => {
            editable(doc, source)?;
            ensure!(
                !doc.artwork
                    .effects
                    .values()
                    .any(|e| e.mask.as_ref().is_some_and(|m| m.source == source)),
                "For a mask source, use Recolor whole shape or edit its mask first"
            );
            let node = doc.root.find(source).unwrap();
            let Content::Path { fill, .. } = &node.content else {
                bail!("Select a vector boundary shape");
            };
            let linked_fill = doc
                .artwork
                .links
                .get(&source)
                .and_then(|id| doc.artwork.styles.get(id))
                .and_then(|s| s.fill.as_ref());
            ensure!(
                fill.is_none() && linked_fill.is_none(),
                "Region copies go below an unfilled boundary. Remove its fill first, or recolor the whole shape"
            );
            ensure!(curve.0.len() <= 32768, "Region fill exceeds 32768 commands");
            crate::document::validate_paint(&Paint::Solid(color))?;
            let (parent, index) = doc
                .parent_of(source)
                .context("Boundary cannot be the document root")?;
            editable(doc, parent)?;
            let transform = node.transform;
            let geometry = Geometry::from_curve(&curve, &mut doc.ids)?;
            patches.push(Patch::Insert {
                parent,
                index,
                node: Box::new(Node {
                    id: doc.ids.allocate()?,
                    source_id: String::new(),
                    name: "Region fill".into(),
                    visible: true,
                    locked: false,
                    transform,
                    content: Content::Path {
                        geometry: geometry.id,
                        fill: Some(Paint::Solid(color)),
                        outline: None,
                        even_odd: false,
                        stroke_first: false,
                        bound: false,
                    },
                }),
                geometries: vec![geometry],
                assets: BTreeMap::new(),
            });
        }
        ArtEdit::Draw {
            parent,
            name,
            shape,
            fill,
            outline,
            style,
        } => {
            editable(doc, parent)?;
            let index = doc.root.find(parent).unwrap().children()?.len();
            let geometry = Geometry::from_curve(&shape.curve()?, &mut doc.ids)?;
            geometry.validate()?;
            let id = doc.ids.allocate()?;
            let (fill, outline) = if let Some(style) = style {
                let s = art.styles.get(&style).context("Style is missing")?;
                art.links.insert(id, style);
                (s.fill.clone(), s.outline.clone())
            } else {
                (fill, outline)
            };
            patches.push(Patch::Insert {
                parent,
                index,
                node: Box::new(Node {
                    id,
                    source_id: String::new(),
                    name,
                    visible: true,
                    locked: false,
                    transform: IDENTITY,
                    content: Content::Path {
                        geometry: geometry.id,
                        fill,
                        outline,
                        even_odd: false,
                        stroke_first: false,
                        bound: false,
                    },
                }),
                geometries: vec![geometry],
                assets: BTreeMap::new(),
            });
        }
        ArtEdit::NewDrawing { parent, name } => {
            let id = doc.ids.next;
            patches.push(prepare(doc, Edit::NewGroup { parent, name })?);
            art.drawings.insert(id, DrawingLayer::default());
        }
        ArtEdit::MakeDrawing { group } => {
            editable(doc, group)?;
            doc.root.find(group).unwrap().children()?;
            art.drawings.entry(group).or_default();
        }
        ArtEdit::NewCell {
            drawing,
            frame,
            copy,
        } => {
            editable(doc, drawing)?;
            let id;
            let patch = if let Some(source) = copy {
                ensure!(
                    doc.parent_of(source).is_some_and(|p| p.0 == drawing),
                    "Copied cell must belong to the drawing layer"
                );
                let p = prepare(
                    doc,
                    Edit::DuplicateLayer {
                        node: source,
                        linked_geometry: false,
                    },
                )?;
                fn inserted(p: &Patch) -> Option<Id> {
                    match p {
                        Patch::Insert { node, .. } => Some(node.id),
                        Patch::Batch(v) => v.iter().find_map(inserted),
                        _ => None,
                    }
                }
                id = inserted(&p).context("Cell duplication did not insert a layer")?;
                // Duplication may include a new Artwork patch; merge it before the exposure edit.
                fn merged(p: &Patch, art: &mut Artwork) {
                    match p {
                        Patch::Artwork(a) => *art = *a.clone(),
                        Patch::Batch(v) => {
                            for p in v {
                                merged(p, art)
                            }
                        }
                        _ => {}
                    }
                }
                merged(&p, &mut art);
                p
            } else {
                id = doc.ids.next;
                prepare(
                    doc,
                    Edit::NewGroup {
                        parent: drawing,
                        name: format!("Drawing {frame}"),
                    },
                )?
            };
            exposure(doc, &mut art, drawing, frame, Some(id))?;
            patches.push(patch);
        }
        ArtEdit::SetExposure {
            drawing,
            frame,
            cell,
        } => exposure(doc, &mut art, drawing, frame, cell)?,
        ArtEdit::MoveExposure { drawing, id, frame } => {
            editable(doc, drawing)?;
            let d = art
                .drawings
                .get_mut(&drawing)
                .context("Drawing is missing")?;
            ensure!(
                frame < MAX_FRAME && !d.exposures.iter().any(|e| e.id != id && e.frame == frame),
                "Exposure destination collides or exceeds bounds"
            );
            d.exposures
                .iter_mut()
                .find(|e| e.id == id)
                .context("Exposure is missing")?
                .frame = frame;
            d.exposures.sort_by_key(|e| e.frame);
        }
        ArtEdit::DeleteExposure { drawing, id } => {
            editable(doc, drawing)?;
            art.drawings
                .get_mut(&drawing)
                .context("Drawing is missing")?
                .exposures
                .retain(|e| e.id != id);
        }
        ArtEdit::NewStyle {
            name,
            fill,
            outline,
        } => {
            let id = doc.ids.allocate()?;
            art.styles.insert(
                id,
                ArtStyle {
                    id,
                    name,
                    fill,
                    outline,
                },
            );
        }
        ArtEdit::UpdateStyle(style) => {
            ensure!(art.styles.contains_key(&style.id), "Style no longer exists");
            for (node, id) in &art.links {
                if *id == style.id {
                    editable(doc, *node)?;
                }
            }
            art.styles.insert(style.id, style);
        }
        ArtEdit::LinkStyle { node, style } => {
            editable(doc, node)?;
            ensure!(
                matches!(doc.root.find(node).unwrap().content, Content::Path { .. }),
                "Styles target vector shapes"
            );
            if let Some(id) = style {
                ensure!(art.styles.contains_key(&id), "Style is missing");
                art.links.insert(node, id);
            } else if let Some(id) = art.links.remove(&node) {
                let s = &art.styles[&id];
                patches.push(Patch::Paints(node, s.fill.clone(), s.outline.clone()));
            }
        }
        ArtEdit::DeleteStyle(id) => {
            ensure!(
                !art.links.values().any(|v| *v == id),
                "Detach the style from its shapes before deleting it"
            );
            art.styles.remove(&id);
        }
        ArtEdit::SetOutline { node, outline } => {
            editable(doc, node)?;
            ensure!(
                !art.links.contains_key(&node),
                "Detach the linked style before changing this stroke"
            );
            let Content::Path { fill, .. } = &doc.root.find(node).unwrap().content else {
                bail!("Select a vector shape");
            };
            patches.push(Patch::Paints(node, fill.clone(), outline));
        }
        ArtEdit::Effect { group, effect } => {
            editable(doc, group)?;
            doc.root.find(group).unwrap().children()?;
            if let Some(e) = effect {
                art.effects.insert(group, e);
            } else {
                art.effects.remove(&group);
            }
        }
    }
    if art != doc.artwork {
        patches.push(Patch::Artwork(Box::new(art)));
    }
    Ok(Patch::Batch(patches))
}
pub(super) fn duplicate(
    doc: &mut Document,
    mapping: &BTreeMap<Id, Id>,
    filters: &BTreeMap<Id, Id>,
) -> Result<Patch> {
    let mut art = doc.artwork.clone();
    for (old, new) in mapping {
        if let Some(stack) = doc.artwork.filters.get(old) {
            let mut stack = stack.clone();
            for e in &mut stack {
                e.id = filters[&e.id];
            }
            art.filters.insert(*new, stack);
        }
        if let Some(text) = doc.artwork.texts.get(old) {
            art.texts.insert(*new, text.clone());
        }
        if let Some(s) = doc.artwork.links.get(old) {
            art.links.insert(*new, *s);
        }
        if let Some(d) = doc.artwork.drawings.get(old) {
            let mut d = d.clone();
            for e in &mut d.exposures {
                e.id = doc.ids.allocate()?;
                e.cell = e.cell.and_then(|id| mapping.get(&id).copied());
            }
            art.drawings.insert(*new, d);
        }
        if let Some(e) = doc.artwork.effects.get(old) {
            let mut e = e.clone();
            if let Some(m) = &mut e.mask {
                m.source = *mapping
                    .get(&m.source)
                    .context("Mask source was not copied")?;
            }
            art.effects.insert(*new, e);
        }
    }
    Ok(Patch::Artwork(Box::new(art)))
}
