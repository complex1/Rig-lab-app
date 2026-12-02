//! Sparse exposure-sheet operations. Ranges are half-open; clipboard cells are project-local.
use crate::*;
use anyhow::{Context, Result, ensure};
use std::collections::BTreeSet;

#[derive(Clone, Debug, PartialEq)]
pub struct ExposureMark {
    pub offset: u32,
    pub cell: Option<Id>,
}
#[derive(Clone, Debug, PartialEq)]
pub struct ExposureColumn {
    pub drawing: Id,
    pub marks: Vec<ExposureMark>,
}
#[derive(Clone, Debug, PartialEq)]
pub struct ExposureClipboard {
    pub document_id: String,
    pub duration: u32,
    pub columns: Vec<ExposureColumn>,
}
pub fn exposure_clipboard(
    doc: &Document,
    drawings: &[Id],
    start: u32,
    end: u32,
) -> Result<ExposureClipboard> {
    ensure!(
        start < end && end <= MAX_FRAME,
        "Choose a nonempty frame range within the supported timeline"
    );
    ensure!(
        !drawings.is_empty()
            && drawings.len() <= 256
            && drawings.iter().copied().collect::<BTreeSet<_>>().len() == drawings.len(),
        "Choose unique drawing columns"
    );
    let mut columns = Vec::new();
    let mut total = 0;
    for id in drawings {
        let layer = doc
            .artwork
            .drawings
            .get(id)
            .context("Drawing column no longer exists")?;
        let mut marks = vec![ExposureMark {
            offset: 0,
            cell: layer.sample(FrameTime::frame(start)),
        }];
        marks.extend(
            layer
                .exposures
                .iter()
                .filter(|e| e.frame > start && e.frame < end)
                .map(|e| ExposureMark {
                    offset: e.frame - start,
                    cell: e.cell,
                }),
        );
        total += marks.len();
        ensure!(
            total <= 65536,
            "Clipboard exceeds 65,536 exposure boundaries"
        );
        columns.push(ExposureColumn {
            drawing: *id,
            marks,
        });
    }
    Ok(ExposureClipboard {
        document_id: doc.document_id.clone(),
        duration: end - start,
        columns,
    })
}
impl ExposureClipboard {
    pub fn validate(&self, doc: &Document) -> Result<()> {
        ensure!(
            self.document_id == doc.document_id,
            "Exposure clipboard belongs to another project. Copy cells in this project first"
        );
        ensure!(
            self.duration > 0
                && self.duration <= MAX_FRAME
                && !self.columns.is_empty()
                && self.columns.len() <= 256,
            "Invalid exposure clipboard dimensions"
        );
        let mut total = 0;
        let mut used = BTreeSet::new();
        for column in &self.columns {
            ensure!(
                used.insert(column.drawing) && doc.artwork.drawings.contains_key(&column.drawing),
                "Clipboard source drawing is missing or repeated"
            );
            ensure!(
                column.marks.first().is_some_and(|m| m.offset == 0)
                    && column.marks.windows(2).all(|p| p[0].offset < p[1].offset),
                "Clipboard boundaries must start at zero and be sorted"
            );
            for mark in &column.marks {
                ensure!(
                    mark.offset < self.duration
                        && mark.cell.is_none_or(|id| doc
                            .parent_of(id)
                            .is_some_and(|p| p.0 == column.drawing)),
                    "A copied cell is missing or moved out of its drawing"
                );
            }
            total += column.marks.len();
        }
        ensure!(
            total <= 65536,
            "Clipboard exceeds 65,536 exposure boundaries"
        );
        Ok(())
    }
}

/// Neighbor exposure entries for magnetic onion display, excluding the currently held cell.
pub fn magnetic_exposure_frames(
    layer: &DrawingLayer,
    frame: u32,
    count: u32,
    start: u32,
    end: u32,
) -> (Vec<u32>, Vec<u32>) {
    let current = layer.sample(FrameTime::frame(frame));
    let active = layer.exposures.iter().rposition(|e| e.frame <= frame);
    let mut past = Vec::new();
    let mut future = Vec::new();
    let mut seen = BTreeSet::new();
    if let Some(cell) = current {
        seen.insert(cell);
    }
    if let Some(index) = active {
        for e in layer.exposures[..index].iter().rev() {
            let time = e.frame.max(start);
            if time >= layer.exposures[index].frame
                || layer.sample(FrameTime::frame(time)) != e.cell
            {
                continue;
            }
            if let Some(cell) = e.cell
                && seen.insert(cell)
            {
                past.push(time);
            }
            if e.frame < start {
                break;
            }
            if past.len() >= count.min(3) as usize {
                break;
            }
        }
    }
    seen.clear();
    if let Some(cell) = current {
        seen.insert(cell);
    }
    for e in layer
        .exposures
        .iter()
        .filter(|e| e.frame > frame && e.frame < end && e.frame >= start)
    {
        if let Some(cell) = e.cell
            && seen.insert(cell)
        {
            future.push(e.frame);
        }
        if future.len() >= count.min(3) as usize {
            break;
        }
    }
    if count == 0 {
        past.clear();
        future.clear();
    }
    (past, future)
}
