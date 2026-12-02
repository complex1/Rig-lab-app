use super::*;

#[derive(Clone, Debug)]
pub enum TextEdit {
    Create {
        parent: Id,
        position: [f64; 2],
        text: PreparedText,
        color: [f32; 4],
    },
    Update {
        node: Id,
        text: PreparedText,
    },
    ConvertToOutlines {
        node: Id,
    },
}
impl From<TextEdit> for Edit {
    fn from(edit: TextEdit) -> Self {
        Self::Text(Box::new(edit))
    }
}
pub(super) fn create(doc: &mut Document, edit: TextEdit) -> Result<Patch> {
    let mut art = doc.artwork.clone();
    let mut ids = doc.ids.clone();
    let mut patches = Vec::new();
    match edit {
        TextEdit::Create {
            parent,
            position,
            text,
            color,
        } => {
            ensure!(
                !text.object.source.text.trim().is_empty(),
                "Enter visible text before creating a layer"
            );
            editable(doc, parent)?;
            ensure!(valid_xy(&position), "Text position exceeds bounds");
            ensure!(
                !art.drawings.contains_key(&parent),
                "Create text inside an exposed cell group"
            );
            let index = doc.root.find(parent).unwrap().children()?.len();
            text.object.validate(&text.curve)?;
            crate::document::validate_paint(&Paint::Solid(color))?;
            let geometry = Geometry::from_curve(&text.curve, &mut ids)?;
            let node = ids.allocate()?;
            let name: String = text
                .object
                .source
                .text
                .lines()
                .next()
                .unwrap_or("Text")
                .chars()
                .take(48)
                .collect();
            art.texts.insert(node, text.object);
            patches.push(Patch::Insert {
                parent,
                index,
                geometries: vec![geometry.clone()],
                assets: BTreeMap::new(),
                node: Box::new(Node {
                    id: node,
                    source_id: String::new(),
                    name: if name.trim().is_empty() {
                        "Text".into()
                    } else {
                        name
                    },
                    visible: true,
                    locked: false,
                    transform: [1., 0., 0., 1., position[0], position[1]],
                    content: Content::Path {
                        geometry: geometry.id,
                        fill: Some(Paint::Solid(color)),
                        outline: None,
                        even_odd: false,
                        stroke_first: false,
                        bound: false,
                    },
                }),
            });
        }
        TextEdit::Update { node, text } => {
            editable(doc, node)?;
            let old = art
                .texts
                .get(&node)
                .context("Select an editable text layer")?;
            text.object.validate(&text.curve)?;
            if *old == text.object {
                return Ok(Patch::None);
            }
            let id = node_geometry(doc, node)?.id;
            let mut geometry = Geometry::from_curve(&text.curve, &mut ids)?;
            geometry.id = id;
            art.texts.insert(node, text.object);
            patches.push(Patch::Geometry(Box::new(geometry)));
        }
        TextEdit::ConvertToOutlines { node } => {
            editable(doc, node)?;
            ensure!(
                art.texts.remove(&node).is_some(),
                "Select an editable text layer"
            );
        }
    }
    if art != doc.artwork {
        patches.push(Patch::Artwork(Box::new(art)));
    }
    doc.ids = ids;
    Ok(Patch::Batch(patches))
}
