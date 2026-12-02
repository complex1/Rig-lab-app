//! Editor-only rig setup helpers. Test poses never enter the authored document.
use anyhow::{Context, Result, ensure};
use scene_core::*;
use std::collections::BTreeSet;

pub fn binding_problem(doc: &Document, node: Option<Id>) -> Option<String> {
    let Some(node) = node.and_then(|id| doc.root.find(id)) else {
        return Some("Select a vector shape in Layers to attach it to bones.".into());
    };
    if !matches!(node.content, Content::Path { .. }) {
        return Some(match node.content {
            Content::Image { .. } | Content::Raster { .. } => "Skeletal binding currently supports vector shapes. Image and raster paint layers can use a perspective quad in Deform.",
            _ => "Expand this group in Layers and select a vector shape inside it. Bind each piece of artwork separately.",
        }.into());
    }
    if doc.effective_locked(node.id) {
        return Some("This shape or one of its parent groups is locked. Unlock it in Layers before changing its binding.".into());
    }
    if doc.skeleton.bones.is_empty() {
        return Some(
            "Create the skeleton first. Draw a root bone, then draw a child from its tip.".into(),
        );
    }
    None
}

pub fn binding_bones(binding: Option<&Binding>) -> BTreeSet<Id> {
    match binding {
        Some(Binding::Rigid(id)) => BTreeSet::from([*id]),
        Some(Binding::Weighted { allowed, .. }) => allowed.iter().copied().collect(),
        Some(Binding::LegacySpatial { upper, lower, .. }) => BTreeSet::from([*upper, *lower]),
        None => BTreeSet::new(),
    }
}

pub fn branch(doc: &Document, root: Id) -> BTreeSet<Id> {
    let mut ids = BTreeSet::new();
    if doc.skeleton.bones.contains_key(&root) {
        ids.insert(root);
    }
    loop {
        let before = ids.len();
        for bone in doc.skeleton.bones.values() {
            if bone.parent.is_some_and(|id| ids.contains(&id)) {
                ids.insert(bone.id);
            }
        }
        if before == ids.len() {
            return ids;
        }
    }
}

pub fn zero_pose(doc: &Document) -> BonePose {
    doc.skeleton.bones.keys().map(|id| (*id, 0.)).collect()
}

pub fn test_frame(doc: &Document, time: FrameTime, pose: &BonePose) -> Result<EvaluatedFrame> {
    let mut clamped = zero_pose(doc);
    for (id, angle) in pose {
        ensure!(angle.is_finite(), "Test angle must be finite");
        let bone = doc
            .skeleton
            .bones
            .get(id)
            .context("Test bone no longer exists")?;
        clamped.insert(*id, bone.clamped(*angle));
    }
    let mut frame = EvaluatedFrame::base(doc, doc.root.clone(), clamped);
    frame.scene.camera.enabled = false;
    doc.artwork.apply_styles(&mut frame.root);
    doc.artwork.expose(&mut frame.root, time)?;
    Ok(frame)
}

/// The displayed weight range includes anchors and handles, matching the editable weights.
pub fn weight_range(binding: &Binding, bone: Id) -> Option<(f64, f64, usize)> {
    let Binding::Weighted { weights, .. } = binding else {
        return None;
    };
    let mut min: f64 = 1.;
    let mut max: f64 = 0.;
    let mut influenced = 0;
    for values in weights.values() {
        let weight: f64 = values
            .iter()
            .filter(|i| i.bone == bone)
            .map(|i| i.weight)
            .sum();
        min = min.min(weight);
        max = max.max(weight);
        influenced += usize::from(weight > 1e-12);
    }
    (!weights.is_empty()).then_some((min, max, influenced))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fixture() -> (Document, Id, Id, Id) {
        let mut doc = Document::new("Rig workflow", 960, 720).unwrap();
        let mut history = History::default();
        let root = doc.root.id;
        history
            .execute(
                &mut doc,
                "Shape",
                Edit::Art(Box::new(ArtEdit::Draw {
                    parent: root,
                    name: "Arm".into(),
                    shape: DrawingShape::Rectangle {
                        from: [100., 100.],
                        to: [260., 140.],
                    },
                    fill: Some(Paint::Solid([0.2, 0.5, 0.4, 1.])),
                    outline: None,
                    style: None,
                })),
            )
            .unwrap();
        let shape = doc.root.children().unwrap()[0].id;
        let a = doc.ids.next;
        history
            .execute(
                &mut doc,
                "Upper",
                Edit::CreateBone {
                    parent: None,
                    head: [100., 120.],
                    tip: [180., 120.],
                    name: "Upper".into(),
                },
            )
            .unwrap();
        let b = doc.ids.next;
        history
            .execute(
                &mut doc,
                "Lower",
                Edit::CreateBone {
                    parent: Some(a),
                    head: [180., 120.],
                    tip: [260., 120.],
                    name: "Lower".into(),
                },
            )
            .unwrap();
        doc.skeleton.bones.get_mut(&b).unwrap().limits = Some([-1., 1.]);
        let binding = doc.auto_binding(shape, vec![a, b]).unwrap();
        history
            .execute(
                &mut doc,
                "Bind",
                Edit::SetSkinBinding {
                    node: shape,
                    binding: Some(binding),
                },
            )
            .unwrap();
        (doc, shape, a, b)
    }

    #[test]
    fn test_bend_changes_evaluated_points_without_changing_keys_ids_or_saved_document() {
        let (doc, shape, _, b) = fixture();
        let before = doc.clone();
        let rest = test_frame(&doc, FrameTime::frame(0), &BonePose::new()).unwrap();
        let bent = test_frame(&doc, FrameTime::frame(0), &BonePose::from([(b, 2.)])).unwrap();
        assert_eq!(bent.pose[&b], 1.); // Limits apply to temporary poses as well.
        let Content::Path { geometry, .. } = doc.root.find(shape).unwrap().content else {
            panic!()
        };
        assert!(doc.geometry(geometry).unwrap().points.keys().any(|id| {
            (rest.control_point(&doc, shape, *id).unwrap()
                - bent.control_point(&doc, shape, *id).unwrap())
            .hypot()
                > 1.
        }));
        assert_eq!(doc, before);
        assert!(doc.animation.tracks.is_empty());
        assert!(test_frame(&doc, FrameTime::frame(0), &BonePose::from([(b, f64::NAN)])).is_err());
        let zero = zero_pose(&doc);
        assert!(zero.values().all(|a| *a == 0.));
        assert_eq!(
            test_frame(&doc, FrameTime::frame(0), &zero)
                .unwrap()
                .control_point(
                    &doc,
                    shape,
                    doc.geometry(geometry)
                        .unwrap()
                        .points
                        .keys()
                        .next()
                        .copied()
                        .unwrap()
                )
                .unwrap(),
            rest.control_point(
                &doc,
                shape,
                doc.geometry(geometry)
                    .unwrap()
                    .points
                    .keys()
                    .next()
                    .copied()
                    .unwrap()
            )
            .unwrap()
        );
    }

    #[test]
    fn binding_guidance_handles_groups_locked_ancestors_and_unrelated_bones() {
        let (mut doc, shape, a, b) = fixture();
        assert!(binding_problem(&doc, Some(shape)).is_none());
        assert!(
            binding_problem(&doc, Some(doc.root.id))
                .unwrap()
                .contains("Expand")
        );
        assert!(binding_problem(&doc, None).unwrap().contains("Select"));
        assert_eq!(branch(&doc, a), BTreeSet::from([a, b]));
        assert_eq!(branch(&doc, b), BTreeSet::from([b]));
        assert!(branch(&doc, u64::MAX).is_empty());
        doc.root.locked = true;
        assert!(
            binding_problem(&doc, Some(shape))
                .unwrap()
                .contains("locked")
        );
        doc.root.locked = false;
        assert_eq!(
            binding_bones(doc.skeleton.bindings.get(&shape)),
            BTreeSet::from([a, b])
        );
        let (min, max, count) = weight_range(&doc.skeleton.bindings[&shape], b).unwrap();
        assert!(min >= 0. && max <= 1. && max > min && count > 0);
    }
}
