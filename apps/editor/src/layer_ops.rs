//! Structural layer plans use the existing validated commands and preserve one undo entry.
use anyhow::{Context, Result, ensure};
use scene_core::*;
use std::collections::BTreeSet;

pub fn roots(doc: &Document, selected: &BTreeSet<Id>) -> Result<Vec<Id>> {
    for id in selected {
        ensure!(
            doc.root.find(*id).is_some(),
            "Selected layer no longer exists"
        );
    }
    let mut out = Vec::new();
    doc.root.visit(0, &mut |n, _| {
        if selected.contains(&n.id) {
            let mut current = n.id;
            let mut ancestor = false;
            while let Some((p, _)) = doc.parent_of(current) {
                ancestor |= selected.contains(&p);
                current = p;
            }
            if !ancestor {
                out.push(n.id);
            }
        }
    });
    Ok(out)
}
fn step(
    doc: &mut Document,
    history: &mut History,
    edits: &mut Vec<Edit>,
    edit: Edit,
) -> Result<()> {
    if history.execute(doc, "Layer plan", edit.clone())? {
        edits.push(edit);
    }
    Ok(())
}
pub fn move_layers(
    doc: &Document,
    selected: &BTreeSet<Id>,
    parent: Id,
    boundary: usize,
) -> Result<Option<Edit>> {
    let moving = roots(doc, selected)?;
    ensure!(!moving.is_empty(), "Select layers to move");
    let destination = doc
        .root
        .find(parent)
        .context("Destination group no longer exists")?
        .children()?;
    ensure!(boundary <= destination.len(), "Invalid drop position");
    for id in &moving {
        ensure!(*id != doc.root.id, "The document root cannot be moved");
        ensure!(
            doc.root.find(*id).unwrap().find(parent).is_none(),
            "A layer cannot be moved inside itself or its descendants"
        );
        ensure!(
            !doc.effective_locked(*id),
            "Unlock the selected layer or its parent before moving it"
        );
    }
    ensure!(
        !doc.effective_locked(parent),
        "Unlock the destination group or its parent"
    );
    let anchor = destination
        .iter()
        .skip(boundary)
        .find(|n| !moving.contains(&n.id))
        .map(|n| n.id);
    let mut working = doc.clone();
    let mut history = History::default();
    let mut edits = Vec::new();
    for id in moving {
        let children = working.root.find(parent).unwrap().children()?;
        let mut index = anchor
            .and_then(|a| children.iter().position(|n| n.id == a))
            .unwrap_or(children.len());
        let (old_parent, old_index) = working.parent_of(id).unwrap();
        if old_parent == parent && old_index < index {
            index -= 1;
        }
        step(
            &mut working,
            &mut history,
            &mut edits,
            Edit::ReparentLayer {
                node: id,
                parent,
                index,
            },
        )?;
    }
    Ok((working != *doc).then_some(Edit::Batch(edits)))
}
pub fn delete_layers(doc: &Document, selected: &BTreeSet<Id>) -> Result<Option<Edit>> {
    let deleting = roots(doc, selected)?;
    ensure!(!deleting.is_empty(), "Select layers to delete");
    for id in &deleting {
        ensure!(*id != doc.root.id, "The document root cannot be deleted");
        ensure!(
            !doc.effective_locked(*id),
            "Unlock the selected layer or its parent before deleting"
        );
    }
    let mut working = doc.clone();
    let mut history = History::default();
    let mut edits = Vec::new();
    for node in deleting {
        if working.root.find(node).is_some() {
            step(
                &mut working,
                &mut history,
                &mut edits,
                Edit::DeleteLayer { node },
            )?;
        }
    }
    Ok((working != *doc).then_some(Edit::Batch(edits)))
}

#[cfg(test)]
mod tests {
    use super::*;
    fn fixture() -> (Document, Vec<Id>) {
        let mut d = Document::new("Layers", 100, 100).unwrap();
        let mut h = History::default();
        let root = d.root.id;
        for name in ["A", "B", "C", "D"] {
            h.execute(
                &mut d,
                "Group",
                Edit::NewGroup {
                    parent: root,
                    name: name.into(),
                },
            )
            .unwrap();
        }
        let ids = d.root.children().unwrap().iter().map(|n| n.id).collect();
        (d, ids)
    }
    #[test]
    fn block_moves_preserve_order_noop_and_atomic_undo() {
        let (mut d, ids) = fixture();
        let root = d.root.id;
        let original = d.clone();
        let selected = BTreeSet::from([ids[0], ids[2]]);
        let edit = move_layers(&d, &selected, root, 4).unwrap().unwrap();
        let mut h = History::default();
        h.execute(&mut d, "Move", edit).unwrap();
        assert_eq!(
            d.root
                .children()
                .unwrap()
                .iter()
                .map(|n| n.id)
                .collect::<Vec<_>>(),
            vec![ids[1], ids[3], ids[0], ids[2]]
        );
        assert_eq!(h.undo_len(), 1);
        let after = d.clone();
        h.undo(&mut d).unwrap();
        assert_eq!(d, original);
        h.redo(&mut d).unwrap();
        assert_eq!(d, after);
        assert!(move_layers(&d, &selected, root, 4).unwrap().is_none());
    }
    #[test]
    fn moving_into_and_out_of_transformed_groups_preserves_setup_world_placement() {
        let (mut d, ids) = fixture();
        d.root.find_mut(ids[1]).unwrap().transform =
            scene_core::kurbo::Affine::translate((20., 30.)).as_coeffs();
        let before = d.world_transform(ids[0]).unwrap();
        let mut h = History::default();
        let e = move_layers(&d, &BTreeSet::from([ids[0], ids[2]]), ids[1], 0)
            .unwrap()
            .unwrap();
        h.execute(&mut d, "Inside", e).unwrap();
        assert_eq!(d.world_transform(ids[0]).unwrap(), before);
        let root = d.root.id;
        let e = move_layers(&d, &BTreeSet::from([ids[0], ids[2]]), root, 0)
            .unwrap()
            .unwrap();
        h.execute(&mut d, "Outside", e).unwrap();
        assert_eq!(d.world_transform(ids[0]).unwrap(), before);
        assert_eq!(d.parent_of(ids[2]).unwrap().0, root);
    }
    #[test]
    fn cycles_locks_and_multi_delete_fail_atomically() {
        let (mut d, ids) = fixture();
        let root = d.root.id;
        let mut h = History::default();
        h.execute(
            &mut d,
            "Nest",
            Edit::ReparentLayer {
                node: ids[0],
                parent: ids[1],
                index: 0,
            },
        )
        .unwrap();
        assert!(move_layers(&d, &BTreeSet::from([ids[1]]), ids[0], 0).is_err());
        d.root.find_mut(ids[2]).unwrap().locked = true;
        let before = d.clone();
        assert!(delete_layers(&d, &BTreeSet::from([ids[0], ids[2]])).is_err());
        assert!(move_layers(&d, &BTreeSet::from([ids[0], ids[2]]), root, 0).is_err());
        assert_eq!(d, before);
        d.root.find_mut(ids[2]).unwrap().locked = false;
        let edit = delete_layers(&d, &BTreeSet::from([ids[0], ids[1]]))
            .unwrap()
            .unwrap();
        let before = d.clone();
        let mut h = History::default();
        h.execute(&mut d, "Delete", edit).unwrap();
        assert!(d.root.find(ids[0]).is_none() && d.root.find(ids[1]).is_none());
        h.undo(&mut d).unwrap();
        assert_eq!(d, before);
    }
}
