use super::*;
#[derive(Clone, Debug)]
pub enum RasterEdit {
    New {
        parent: NodeId,
        name: String,
        width: u16,
        height: u16,
    },
    Paint {
        node: NodeId,
        change: RasterChange,
    },
    Clear {
        node: NodeId,
    },
}
impl From<RasterEdit> for Edit {
    fn from(edit: RasterEdit) -> Self {
        Edit::Raster(Box::new(edit))
    }
}
pub(super) fn create(doc: &mut Document, edit: RasterEdit) -> Result<Patch> {
    Ok(match edit {
        RasterEdit::New {
            parent,
            name,
            width,
            height,
        } => {
            editable(doc, parent)?;
            let surface = RasterSurface::new(width, height)?;
            let index = doc.root.find(parent).unwrap().children()?.len();
            let mut bytes = surface.canvas_bytes();
            let mut layers = 1;
            doc.root.visit(0, &mut |n, _| {
                if let Content::Raster { surface } = &n.content {
                    bytes += surface.canvas_bytes();
                    layers += 1;
                }
            });
            ensure!(
                bytes <= RASTER_PROJECT_BYTES && layers <= 64,
                "Raster canvases exceed the 64 MiB / 64-layer project budget"
            );
            ensure!(name.len() <= 1024, "Layer name exceeds limit");
            Patch::Insert {
                parent,
                index,
                node: Box::new(Node {
                    id: doc.ids.allocate()?,
                    source_id: String::new(),
                    name,
                    visible: true,
                    locked: false,
                    transform: IDENTITY,
                    content: Content::Raster { surface },
                }),
                geometries: Vec::new(),
                assets: BTreeMap::new(),
            }
        }
        RasterEdit::Paint { node, change } => {
            editable(doc, node)?;
            let Content::Raster { surface } = &doc.root.find(node).unwrap().content else {
                bail!("Select a raster paint layer");
            };
            ensure!(
                surface.width == change.width
                    && surface.height == change.height
                    && change.before.keys().eq(change.after.keys()),
                "Raster stroke target dimensions or tile inventory changed"
            );
            for (key, before) in &change.before {
                ensure!(
                    surface.tiles.get(key) == before.as_ref(),
                    "Raster layer changed during the pending stroke; undo that edit or cancel"
                );
            }
            // Validate the proposed surface before applying any tile or recording history.
            let mut candidate = surface.clone();
            for (key, value) in &change.after {
                if let Some(t) = value {
                    candidate.tiles.insert(*key, t.clone());
                } else {
                    candidate.tiles.remove(key);
                }
            }
            candidate.validate()?;
            Patch::RasterTiles {
                node,
                tiles: change.after,
            }
        }
        RasterEdit::Clear { node } => {
            editable(doc, node)?;
            let Content::Raster { surface } = &doc.root.find(node).unwrap().content else {
                bail!("Select a raster paint layer");
            };
            Patch::RasterTiles {
                node,
                tiles: surface.tiles.keys().map(|k| (*k, None)).collect(),
            }
        }
    })
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn tile_edits_are_atomic_undoable_independent_and_reject_stale_or_locked_targets() {
        let mut doc = Document::new("Paint", 128, 128).unwrap();
        let root = doc.root.id;
        let mut h = History::default();
        h.execute(
            &mut doc,
            "New paint",
            RasterEdit::New {
                parent: root,
                name: "Ink".into(),
                width: 128,
                height: 128,
            }
            .into(),
        )
        .unwrap();
        let node = doc.root.children().unwrap()[0].id;
        let Content::Raster { surface } = &doc.root.find(node).unwrap().content else {
            panic!()
        };
        let s = RasterStroke::begin(
            surface,
            RasterBrush::default(),
            InkSample {
                position: [30., 30.],
                pressure: 1.,
            },
        )
        .unwrap();
        let change = s.change();
        let before = doc.clone();
        let n = h.undo_len();
        h.execute(
            &mut doc,
            "Paint",
            RasterEdit::Paint {
                node,
                change: change.clone(),
            }
            .into(),
        )
        .unwrap();
        assert_eq!(h.undo_len(), n + 1);
        let painted = doc.clone();
        assert!(
            h.execute(&mut doc, "Stale", RasterEdit::Paint { node, change }.into())
                .is_err()
        );
        assert_eq!(doc, painted);
        h.undo(&mut doc).unwrap();
        assert_eq!(doc, before);
        h.redo(&mut doc).unwrap();
        assert_eq!(doc, painted);
        h.execute(
            &mut doc,
            "Copy",
            Edit::DuplicateLayer {
                node,
                linked_geometry: false,
            },
        )
        .unwrap();
        let copy = doc.root.children().unwrap()[1].id;
        h.execute(&mut doc, "Clear", RasterEdit::Clear { node: copy }.into())
            .unwrap();
        assert_eq!(
            doc.root.find(node).unwrap(),
            painted.root.find(node).unwrap()
        );
        h.execute(&mut doc, "Lock", Edit::SetLocked { node, locked: true })
            .unwrap();
        let locked = doc.clone();
        assert!(
            h.execute(&mut doc, "Erase", RasterEdit::Clear { node }.into())
                .is_err()
        );
        assert_eq!(doc, locked);
        doc.validate().unwrap();
    }
    #[test]
    fn empty_raster_canvases_reserve_their_render_budget_before_allocating_tiles() {
        let mut doc = Document::new("Capacity", 100, 100).unwrap();
        let mut h = History::default();
        let parent = doc.root.id;
        for _ in 0..4 {
            h.execute(
                &mut doc,
                "New",
                RasterEdit::New {
                    parent,
                    name: "Paint".into(),
                    width: 2048,
                    height: 2048,
                }
                .into(),
            )
            .unwrap();
        }
        let before = doc.clone();
        let undo = h.undo_len();
        assert!(
            h.execute(
                &mut doc,
                "Too large",
                RasterEdit::New {
                    parent,
                    name: "Paint".into(),
                    width: 1,
                    height: 1
                }
                .into()
            )
            .is_err()
        );
        assert_eq!(doc, before);
        assert_eq!(h.undo_len(), undo);
    }
}
