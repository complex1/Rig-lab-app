use super::*;
use std::collections::BTreeSet;

pub(super) fn key(
    doc: &mut Document,
    target: Channel,
    frame: u32,
    value: AnimValue,
    interpolation: Interpolation,
    create: bool,
) -> Result<Patch> {
    ensure!(
        frame < MAX_FRAME,
        "Key frame is outside the supported range"
    );
    ensure!(
        valid_value(&target, &value),
        "Channel and key value types do not match"
    );
    let base = doc.base_value(&target)?;
    if let Some(node) = target.node() {
        editable(doc, node)?;
    }
    if let Channel::Effect { effect, .. } = &target {
        editable(doc, doc.layer_effect(*effect).context("Effect missing")?.0)?;
    }
    if let Channel::MeshVertex { mesh, .. } = &target {
        editable(
            doc,
            doc.controls.meshes.get(mesh).context("Mesh missing")?.node,
        )?;
    }
    if let Channel::PinPosition(id) = &target {
        for node in &doc.controls.pins.get(id).context("Pin missing")?.nodes {
            editable(doc, *node)?;
        }
    }
    let existing = doc.animation.track(&target).cloned();
    ensure!(
        create
            || existing
                .as_ref()
                .is_some_and(|t| t.keys.iter().any(|k| k.frame == frame)),
        "Insert keys here (K) or enable Auto-key before posing"
    );
    let mut track = if let Some(track) = existing {
        track
    } else {
        let id = doc.ids.allocate()?;
        let mut keys = Vec::new();
        if frame != doc.animation.shot.start {
            keys.push(Keyframe {
                id: doc.ids.allocate()?,
                frame: doc.animation.shot.start,
                value: base,
                interpolation: if target.is_discrete() {
                    Interpolation::Step
                } else {
                    interpolation
                },
            });
        }
        Track {
            id,
            target: target.clone(),
            rotation: RotationPath::Unwrapped,
            keys,
        }
    };
    let interpolation = if target.is_discrete() {
        Interpolation::Step
    } else {
        interpolation
    };
    if let Some(key) = track.keys.iter_mut().find(|k| k.frame == frame) {
        key.value = value;
        key.interpolation = interpolation;
    } else {
        track.keys.push(Keyframe {
            id: doc.ids.allocate()?,
            frame,
            value,
            interpolation,
        });
    }
    track.keys.sort_by_key(|k| k.frame);
    Ok(Patch::AnimationTrack(track.id, Some(track)))
}
pub(super) fn pose(
    doc: &mut Document,
    frame: u32,
    pose: BonePose,
    create: bool,
    only_changed: bool,
) -> Result<Patch> {
    let sampled = doc.evaluate_frame(FrameTime::frame(frame))?.pose;
    let mut patches = Vec::new();
    for (id, angle) in pose {
        let bone = doc
            .skeleton
            .bones
            .get(&id)
            .context("Bone no longer exists")?;
        ensure!(angle.is_finite(), "Invalid pose angle");
        let angle = bone.clamped(angle);
        if only_changed && (angle - sampled.get(&id).copied().unwrap_or(0.)).abs() < 1e-12 {
            continue;
        }
        patches.push(key(
            doc,
            Channel::BoneAngle(id),
            frame,
            AnimValue::Angle(angle),
            Interpolation::Smooth,
            create,
        )?);
    }
    if patches.is_empty() {
        Ok(Patch::None)
    } else {
        Ok(Patch::Batch(patches))
    }
}
pub(super) fn edit_keys(
    doc: &mut Document,
    ids: BTreeSet<Id>,
    operation: KeyOperation,
) -> Result<Patch> {
    let present: BTreeSet<_> = doc
        .animation
        .tracks
        .values()
        .flat_map(|t| t.keys.iter().map(|k| k.id))
        .collect();
    ensure!(
        !ids.is_empty() && ids.is_subset(&present),
        "Select existing keys first"
    );
    let mut patches = Vec::new();
    for old in doc.animation.tracks.values() {
        if !old.keys.iter().any(|k| ids.contains(&k.id)) {
            continue;
        }
        if let Some(node) = old.target.node() {
            editable(doc, node)?;
        }
        if let Channel::Effect { effect, .. } = &old.target {
            editable(doc, doc.layer_effect(*effect).context("Effect missing")?.0)?;
        }
        if let Channel::MeshVertex { mesh, .. } = &old.target {
            editable(
                doc,
                doc.controls.meshes.get(mesh).context("Mesh missing")?.node,
            )?;
        }
        if let Channel::PinPosition(id) = &old.target {
            for node in &doc.controls.pins.get(id).context("Pin missing")?.nodes {
                editable(doc, *node)?;
            }
        }
        let mut track = old.clone();
        match operation {
            KeyOperation::Delete => track.keys.retain(|k| !ids.contains(&k.id)),
            KeyOperation::Interpolation(interpolation) => {
                ensure!(
                    !track.target.is_discrete() || interpolation == Interpolation::Step,
                    "Visibility tracks require Step interpolation"
                );
                for key in &mut track.keys {
                    if ids.contains(&key.id) {
                        key.interpolation = interpolation;
                    }
                }
            }
            KeyOperation::Move(delta) | KeyOperation::Duplicate(delta) => {
                let duplicate = matches!(operation, KeyOperation::Duplicate(_));
                let mut moved = Vec::new();
                for key in track.keys.iter().filter(|k| ids.contains(&k.id)) {
                    let frame = key.frame as i128 + delta as i128;
                    ensure!(
                        (0..MAX_FRAME as i128).contains(&frame),
                        "Key move exceeds frame bounds"
                    );
                    let mut key = key.clone();
                    key.frame = frame as u32;
                    if duplicate {
                        key.id = doc.ids.allocate()?;
                    }
                    moved.push(key);
                }
                if !duplicate {
                    track.keys.retain(|k| !ids.contains(&k.id));
                }
                track.keys.extend(moved);
                track.keys.sort_by_key(|k| k.frame);
                ensure!(
                    track.keys.windows(2).all(|p| p[0].frame < p[1].frame),
                    "A key already exists at the destination; move cancelled"
                );
            }
        }
        patches.push(Patch::AnimationTrack(
            track.id,
            (!track.keys.is_empty()).then_some(track),
        ));
    }
    Ok(Patch::Batch(patches))
}
