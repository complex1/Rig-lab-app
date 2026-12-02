use super::*;
use std::collections::BTreeSet;

#[derive(Clone, Debug)]
pub enum ExposureEdit {
    NewCells {
        drawings: Vec<Id>,
        start: u32,
        end: u32,
        step: u32,
        duplicate: bool,
    },
    Fill {
        drawings: Vec<Id>,
        start: u32,
        end: u32,
        cell: Option<Id>,
    },
    Paste {
        drawings: Vec<Id>,
        start: u32,
        clipboard: ExposureClipboard,
        independent: bool,
        overwrite: bool,
    },
    Move {
        drawings: Vec<Id>,
        start: u32,
        end: u32,
        to: u32,
    },
    Reverse {
        drawings: Vec<Id>,
        start: u32,
        end: u32,
    },
    Retime {
        drawings: Vec<Id>,
        start: u32,
        end: u32,
        step: u32,
    },
    InsertFrames {
        drawings: Vec<Id>,
        frame: u32,
        count: u32,
        blank: bool,
    },
    DeleteFrames {
        drawings: Vec<Id>,
        start: u32,
        end: u32,
    },
}
impl From<ExposureEdit> for Edit {
    fn from(e: ExposureEdit) -> Self {
        Self::Exposures(Box::new(e))
    }
}
type Mark = (u32, Option<Id>, Option<Id>);
fn sample(layer: &DrawingLayer, frame: u32) -> Option<Id> {
    if frame >= MAX_FRAME {
        None
    } else {
        layer.sample(FrameTime::frame(frame))
    }
}
fn put(
    layer: &mut DrawingLayer,
    ids: &mut Ids,
    frame: u32,
    cell: Option<Id>,
    preferred: Option<Id>,
) -> Result<()> {
    if frame == MAX_FRAME {
        return Ok(());
    }
    ensure!(frame < MAX_FRAME, "Exposure exceeds the timeline");
    if let Some(e) = layer.exposures.iter_mut().find(|e| e.frame == frame) {
        e.cell = cell;
        if let Some(id) = preferred {
            e.id = id;
        }
    } else {
        layer.exposures.push(Exposure {
            id: match preferred {
                Some(id) => id,
                None => ids.allocate()?,
            },
            frame,
            cell,
        });
    }
    layer.exposures.sort_by_key(|e| e.frame);
    Ok(())
}
fn marks(layer: &DrawingLayer, start: u32, end: u32) -> Vec<Mark> {
    let mut result = vec![(
        0,
        sample(layer, start),
        layer
            .exposures
            .iter()
            .find(|e| e.frame == start)
            .map(|e| e.id),
    )];
    result.extend(
        layer
            .exposures
            .iter()
            .filter(|e| e.frame > start && e.frame < end)
            .map(|e| (e.frame - start, e.cell, Some(e.id))),
    );
    result
}
fn replace(
    layer: &mut DrawingLayer,
    ids: &mut Ids,
    start: u32,
    end: u32,
    values: &[Mark],
) -> Result<()> {
    ensure!(
        start < end && end <= MAX_FRAME && values.first().is_some_and(|v| v.0 == 0),
        "Invalid exposure replacement range"
    );
    let old = marks(layer, start, end);
    if old
        .iter()
        .map(|m| (m.0, m.1))
        .eq(values.iter().map(|m| (m.0, m.1)))
    {
        return Ok(());
    }
    let right = sample(layer, end);
    let existing_start = layer
        .exposures
        .iter()
        .find(|e| e.frame == start)
        .map(|e| e.id);
    let has_end = layer.exposures.iter().any(|e| e.frame == end);
    layer
        .exposures
        .retain(|e| e.frame < start || e.frame >= end);
    for (index, &(offset, cell, id)) in values.iter().enumerate() {
        ensure!(
            offset < end - start,
            "Exposure boundary exceeds the selected range"
        );
        put(
            layer,
            ids,
            start + offset,
            cell,
            id.or(if index == 0 { existing_start } else { None }),
        )?;
    }
    if !has_end && values.last().unwrap().1 != right {
        put(layer, ids, end, right, None)?;
    }
    Ok(())
}
fn occupied(layer: &DrawingLayer, start: u32, end: u32) -> bool {
    marks(layer, start, end).iter().any(|m| m.1.is_some())
}
fn shift(layer: &mut DrawingLayer, from: u32, delta: i64) -> Result<()> {
    for e in &mut layer.exposures {
        if e.frame >= from {
            let next = e.frame as i64 + delta;
            ensure!(
                (0..MAX_FRAME as i64).contains(&next),
                "Ripple timing exceeds the supported timeline"
            );
            e.frame = next as u32;
        }
    }
    layer.exposures.sort_by_key(|e| e.frame);
    Ok(())
}
fn append(doc: &mut Document, patches: &mut Vec<Patch>, edit: Edit) -> Result<()> {
    let patch = prepare(doc, edit)?;
    apply(doc, &patch)?;
    fn without_art(p: Patch) -> Patch {
        match p {
            Patch::Artwork(_) => Patch::None,
            Patch::Batch(v) => Patch::Batch(
                v.into_iter()
                    .map(without_art)
                    .filter(|p| *p != Patch::None)
                    .collect(),
            ),
            p => p,
        }
    }
    patches.push(without_art(patch));
    Ok(())
}
fn copied_cell(
    doc: &mut Document,
    patches: &mut Vec<Patch>,
    source: Id,
    drawing: Id,
) -> Result<Id> {
    let parent = doc.parent_of(source).context("Copied cell missing")?.0;
    let old: BTreeSet<_> = doc
        .root
        .find(parent)
        .unwrap()
        .children()?
        .iter()
        .map(|n| n.id)
        .collect();
    append(
        doc,
        patches,
        Edit::DuplicateLayer {
            node: source,
            linked_geometry: false,
        },
    )?;
    let node = doc
        .root
        .find(parent)
        .unwrap()
        .children()?
        .iter()
        .find(|n| !old.contains(&n.id))
        .context("Cell copy missing")?
        .id;
    if parent != drawing {
        let index = doc
            .root
            .find(drawing)
            .context("Destination drawing missing")?
            .children()?
            .len();
        append(
            doc,
            patches,
            Edit::ReparentLayer {
                node,
                parent: drawing,
                index,
            },
        )?;
    }
    Ok(node)
}
pub(super) fn create(doc: &mut Document, edit: ExposureEdit) -> Result<Patch> {
    let mut candidate = doc.clone();
    let mut patches = Vec::new();
    let drawings = match &edit {
        ExposureEdit::NewCells { drawings, .. }
        | ExposureEdit::Fill { drawings, .. }
        | ExposureEdit::Paste { drawings, .. }
        | ExposureEdit::Move { drawings, .. }
        | ExposureEdit::Reverse { drawings, .. }
        | ExposureEdit::Retime { drawings, .. }
        | ExposureEdit::InsertFrames { drawings, .. }
        | ExposureEdit::DeleteFrames { drawings, .. } => drawings,
    };
    ensure!(
        !drawings.is_empty()
            && drawings.len() <= 256
            && drawings.iter().copied().collect::<BTreeSet<_>>().len() == drawings.len(),
        "Select unique drawing columns"
    );
    for drawing in drawings {
        editable(doc, *drawing)?;
        ensure!(
            doc.artwork.drawings.contains_key(drawing),
            "Drawing column missing"
        );
    }
    match edit {
        ExposureEdit::NewCells {
            drawings,
            start,
            end,
            step,
            duplicate,
        } => {
            ensure!(
                start < end && end <= MAX_FRAME && (1..=120).contains(&step),
                "Select frames and a cell spacing of 1–120 frames"
            );
            ensure!(
                (end - start).div_ceil(step) as usize * drawings.len() <= 256,
                "Generate at most 256 cells per command"
            );
            for drawing in drawings {
                let original = candidate.artwork.drawings[&drawing].clone();
                let right = sample(&original, end);
                replace(
                    candidate.artwork.drawings.get_mut(&drawing).unwrap(),
                    &mut candidate.ids,
                    start,
                    end,
                    &[(0, None, None)],
                )?;
                for frame in (start..end).step_by(step as usize) {
                    let copy = if duplicate {
                        sample(&original, frame)
                    } else {
                        None
                    };
                    append(
                        &mut candidate,
                        &mut patches,
                        ArtEdit::NewCell {
                            drawing,
                            frame,
                            copy,
                        }
                        .into(),
                    )?;
                }
                put(
                    candidate.artwork.drawings.get_mut(&drawing).unwrap(),
                    &mut candidate.ids,
                    end,
                    right,
                    None,
                )?;
            }
        }
        ExposureEdit::Fill {
            drawings,
            start,
            end,
            cell,
        } => {
            for drawing in drawings {
                ensure!(
                    cell.is_none_or(|id| candidate.parent_of(id).is_some_and(|p| p.0 == drawing)),
                    "Choose a cell belonging to this drawing column"
                );
                replace(
                    candidate.artwork.drawings.get_mut(&drawing).unwrap(),
                    &mut candidate.ids,
                    start,
                    end,
                    &[(0, cell, None)],
                )?;
            }
        }
        ExposureEdit::Paste {
            drawings,
            start,
            clipboard,
            independent,
            overwrite,
        } => {
            clipboard.validate(&candidate)?;
            ensure!(
                drawings.len() == clipboard.columns.len(),
                "Select the same number of destination columns as the copied range"
            );
            let end = start
                .checked_add(clipboard.duration)
                .context("Paste exceeds timeline")?;
            ensure!(end <= MAX_FRAME, "Paste exceeds timeline");
            let mut copies = BTreeMap::new();
            let mut copy_count = 0;
            for (drawing, column) in drawings.into_iter().zip(clipboard.columns) {
                let layer = &candidate.artwork.drawings[&drawing];
                ensure!(
                    overwrite || !occupied(layer, start, end),
                    "Destination contains cells. Enable Replace destination to paste over them"
                );
                let mut values = Vec::new();
                for mark in column.marks {
                    let cell = if let Some(source) = mark.cell {
                        if independent || column.drawing != drawing {
                            let key = (drawing, source);
                            if let Some(id) = copies.get(&key) {
                                Some(*id)
                            } else {
                                copy_count += 1;
                                ensure!(
                                    copy_count <= 256,
                                    "Paste would create more than 256 independent cells"
                                );
                                let id =
                                    copied_cell(&mut candidate, &mut patches, source, drawing)?;
                                copies.insert(key, id);
                                Some(id)
                            }
                        } else {
                            Some(source)
                        }
                    } else {
                        None
                    };
                    values.push((mark.offset, cell, None));
                }
                replace(
                    candidate.artwork.drawings.get_mut(&drawing).unwrap(),
                    &mut candidate.ids,
                    start,
                    end,
                    &values,
                )?;
            }
        }
        ExposureEdit::Move {
            drawings,
            start,
            end,
            to,
        } => {
            ensure!(
                start < end && end <= MAX_FRAME,
                "Select a nonempty frame range"
            );
            let dest_end = to
                .checked_add(end - start)
                .context("Move exceeds timeline")?;
            ensure!(dest_end <= MAX_FRAME, "Move exceeds timeline");
            if to == start {
                return Ok(Patch::None);
            }
            for drawing in drawings {
                let layer = candidate.artwork.drawings.get_mut(&drawing).unwrap();
                if to < start {
                    ensure!(
                        !occupied(layer, to, start.min(dest_end)),
                        "Move would overwrite unselected cells"
                    );
                }
                if dest_end > end {
                    ensure!(
                        !occupied(layer, end.max(to), dest_end),
                        "Move would overwrite unselected cells"
                    );
                }
                let values = marks(layer, start, end);
                replace(layer, &mut candidate.ids, start, end, &[(0, None, None)])?;
                // The newly blank source boundary cannot retain an identity that moved with a cell.
                if let Some(e) = layer.exposures.iter_mut().find(|e| e.frame == start)
                    && values.iter().any(|v| v.2 == Some(e.id))
                {
                    e.id = candidate.ids.allocate()?;
                }
                replace(layer, &mut candidate.ids, to, dest_end, &values)?;
            }
        }
        ExposureEdit::Reverse {
            drawings,
            start,
            end,
        } => {
            ensure!(
                start < end && end <= MAX_FRAME,
                "Select a nonempty frame range"
            );
            for drawing in drawings {
                let layer = candidate.artwork.drawings.get_mut(&drawing).unwrap();
                let old = marks(layer, start, end);
                let mut values = Vec::new();
                for (index, &(_, cell, _)) in old.iter().enumerate().rev() {
                    let stop = old.get(index + 1).map_or(end - start, |m| m.0);
                    values.push((end - start - stop, cell, None));
                }
                replace(layer, &mut candidate.ids, start, end, &values)?;
            }
        }
        ExposureEdit::Retime {
            drawings,
            start,
            end,
            step,
        } => {
            ensure!(
                start < end && end <= MAX_FRAME && (1..=120).contains(&step),
                "Select frames and a duration of 1–120 frames"
            );
            for drawing in drawings {
                let layer = candidate.artwork.drawings.get_mut(&drawing).unwrap();
                let old = marks(layer, start, end);
                let right = sample(layer, end);
                let duration = (old.len() as u32)
                    .checked_mul(step)
                    .context("Retime exceeds timeline")?;
                let new_end = start
                    .checked_add(duration)
                    .context("Retime exceeds timeline")?;
                ensure!(new_end <= MAX_FRAME, "Retime exceeds timeline");
                if old.iter().enumerate().all(|(i, m)| m.0 == i as u32 * step)
                    && duration == end - start
                {
                    continue;
                }
                layer
                    .exposures
                    .retain(|e| e.frame < start || e.frame >= end);
                shift(layer, end, duration as i64 - (end - start) as i64)?;
                put(layer, &mut candidate.ids, new_end, right, None)?;
                for (i, &(_, cell, id)) in old.iter().enumerate() {
                    put(layer, &mut candidate.ids, start + i as u32 * step, cell, id)?;
                }
            }
        }
        ExposureEdit::InsertFrames {
            drawings,
            frame,
            count,
            blank,
        } => {
            ensure!(
                count > 0 && frame.checked_add(count).is_some_and(|end| end < MAX_FRAME),
                "Insert exceeds timeline"
            );
            for drawing in drawings {
                let layer = candidate.artwork.drawings.get_mut(&drawing).unwrap();
                let right = sample(layer, frame);
                let fill = if blank || frame == 0 {
                    None
                } else {
                    sample(layer, frame - 1)
                };
                shift(layer, frame, count as i64)?;
                if fill != right || layer.exposures.iter().any(|e| e.frame >= frame) {
                    put(layer, &mut candidate.ids, frame, fill, None)?;
                    put(layer, &mut candidate.ids, frame + count, right, None)?;
                }
            }
        }
        ExposureEdit::DeleteFrames {
            drawings,
            start,
            end,
        } => {
            ensure!(
                start < end && end <= MAX_FRAME,
                "Select a nonempty frame range"
            );
            for drawing in drawings {
                let layer = candidate.artwork.drawings.get_mut(&drawing).unwrap();
                let right = sample(layer, end);
                let affected = layer.exposures.iter().any(|e| e.frame >= start);
                layer
                    .exposures
                    .retain(|e| e.frame < start || e.frame >= end);
                shift(layer, end, -((end - start) as i64))?;
                if affected {
                    put(layer, &mut candidate.ids, start, right, None)?;
                }
            }
        }
    }
    // Copy/reparent patches have already brought candidate.artwork forward. Install timing last.
    let timing = candidate.artwork.clone();
    patches.push(Patch::Artwork(Box::new(timing)));
    candidate.validate_structure()?;
    if candidate.artwork == doc.artwork && patches.len() == 1 {
        return Ok(Patch::None);
    }
    doc.ids = candidate.ids;
    Ok(Patch::Batch(patches))
}
