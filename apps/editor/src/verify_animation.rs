use crate::{render, sequence};
use anyhow::{Result, ensure};
use kurbo::{Affine, Point};
use scene_core::*;
use serde_json::{Value, json};
use std::{collections::BTreeSet, path::Path, sync::atomic::AtomicBool};

pub fn workflow(
    directory: &Path,
    device: &eframe::wgpu::Device,
    queue: &eframe::wgpu::Queue,
) -> Result<Value> {
    let mut doc = project_io::load(&directory.join("m2-workflow.riglab"))?.document;
    doc.name = "Courier · five second shot".into();
    doc.animation.tracks.clear();
    doc.skeleton.keys.clear();
    let original_geometry = doc.geometries.clone();
    let mut history = History::default();
    history.execute(&mut doc, "Five-second shot", Edit::SetShot(Shot::default()))?;
    let bones: Vec<_> = doc.skeleton.bones.keys().copied().collect();
    ensure!(
        bones.len() == 4,
        "The animation example needs the authored arm and leg"
    );
    for (frame, a, b, target) in [
        (0, -0.18, -0.25, [328., 615.]),
        (30, -0.35, -1.0, [305., 600.]),
        (60, -0.15, -0.5, [328., 615.]),
        (90, 0.10, -1.3, [310., 610.]),
        (119, -0.18, -0.25, [328., 615.]),
    ] {
        let mut pose = doc.skeleton.solve_ik(
            bones[3],
            Point::new(target[0], target[1]),
            true,
            &BonePose::new(),
        )?;
        pose.insert(bones[0], a);
        pose.insert(bones[1], b);
        history.execute(
            &mut doc,
            "Pose key",
            Edit::KeyPose {
                frame,
                pose,
                create: true,
                only_changed: false,
            },
        )?;
    }
    let root = doc.root.id;
    let mut arm = 0;
    let mut ground = 0;
    let mut boot = 0;
    doc.root.visit(0, &mut |n, _| match n.source_id.as_str() {
        "arm" => arm = n.id,
        "ground" => ground = n.id,
        "left-boot" => boot = n.id,
        _ => {}
    });
    for (frame, position) in [(0, [0., 0.]), (60, [16., -4.]), (119, [0., 0.])] {
        history.execute(
            &mut doc,
            "Position key",
            Edit::SetAnimationKey {
                target: Channel::LayerPosition(root),
                frame,
                value: AnimValue::Vector(position),
                interpolation: Interpolation::Smooth,
            },
        )?;
    }
    for (frame, opacity) in [(0, 1.), (60, 0.85), (119, 1.)] {
        history.execute(
            &mut doc,
            "Opacity key",
            Edit::SetAnimationKey {
                target: Channel::GroupOpacity(arm),
                frame,
                value: AnimValue::Scalar(opacity),
                interpolation: Interpolation::Linear,
            },
        )?;
    }
    for (frame, visible) in [(0, true), (60, false), (90, true)] {
        history.execute(
            &mut doc,
            "Visibility key",
            Edit::SetAnimationKey {
                target: Channel::LayerVisible(ground),
                frame,
                value: AnimValue::Bool(visible),
                interpolation: Interpolation::Step,
            },
        )?;
    }
    for (frame, color) in [
        (0, [0.125, 0.188, 0.184, 1.]),
        (60, [0.16, 0.22, 0.21, 1.]),
        (119, [0.125, 0.188, 0.184, 1.]),
    ] {
        history.execute(
            &mut doc,
            "Color key",
            Edit::SetAnimationKey {
                target: Channel::FillColor(boot),
                frame,
                value: AnimValue::Color(color),
                interpolation: Interpolation::Smooth,
            },
        )?;
    }
    let track = doc
        .animation
        .track(&Channel::BoneAngle(bones[0]))
        .unwrap()
        .clone();
    let selected = BTreeSet::from([track.keys[1].id]);
    history.execute(
        &mut doc,
        "Duplicate key",
        Edit::EditAnimationKeys {
            ids: selected,
            operation: KeyOperation::Duplicate(6),
        },
    )?;
    let duplicate = doc
        .animation
        .track(&track.target)
        .unwrap()
        .keys
        .iter()
        .find(|k| k.frame == 36)
        .unwrap()
        .id;
    history.execute(
        &mut doc,
        "Move key",
        Edit::EditAnimationKeys {
            ids: BTreeSet::from([duplicate]),
            operation: KeyOperation::Move(4),
        },
    )?;
    let expected = doc.animation.clone();
    history.execute(
        &mut doc,
        "Delete key",
        Edit::EditAnimationKeys {
            ids: BTreeSet::from([duplicate]),
            operation: KeyOperation::Delete,
        },
    )?;
    history.undo(&mut doc)?;
    ensure!(
        expected == doc.animation,
        "Key deletion undo lost animation"
    );
    let path = directory.join("m3-five-second.riglab");
    project_io::save(&path, &doc)?;
    let loaded = project_io::load(&path)?.document;
    ensure!(loaded == doc, "Animation package round trip changed data");
    let authored = serde_json::to_vec(&loaded)?;
    let first = loaded.evaluate_frame(FrameTime::frame(37))?;
    for frame in [119, 0, 60, 1, 90, 30, 37] {
        let _ = loaded.evaluate_frame(FrameTime::frame(frame))?;
    }
    ensure!(
        loaded.evaluate_frame(FrameTime::new(74, 2)?)? == first,
        "Random seeking changed frame evaluation"
    );
    let options = sequence::ExportOptions::for_document(&loaded);
    let destination = directory.join(format!("m3-sequence-{}", &loaded.document_id[..8]));
    let summary = sequence::export(
        &loaded,
        &destination,
        &options,
        &AtomicBool::new(false),
        |_, _| {},
    )?;
    ensure!(
        summary.frames == 120,
        "Five-second shot did not export exactly 120 frames"
    );
    let mut verified = 0;
    for frame in 0..120 {
        let ops = render::at_frame(&loaded, FrameTime::frame(frame))?;
        let expected =
            render::cpu(&ops, loaded.width, loaded.height, Affine::IDENTITY)?.into_png()?;
        ensure!(
            std::fs::read(destination.join(format!("frame_{frame:06}.png")))? == expected,
            "Preview differs from exported frame {frame}"
        );
        verified += 1;
    }
    ensure!(
        !destination.join("frame_000120.png").exists(),
        "Export included the exclusive end frame"
    );
    let mut gpu = render::Gpu::new(device.clone(), queue.clone(), loaded.width, loaded.height);
    let mut comparisons = Vec::new();
    for frame in [0, 37, 60, 90, 119] {
        let ops = render::at_frame(&loaded, FrameTime::frame(frame))?;
        let cpu = render::cpu(&ops, loaded.width, loaded.height, Affine::IDENTITY)?;
        gpu.render(&ops, Affine::IDENTITY)?;
        let image = gpu.readback()?;
        let metrics = crate::verify::comparison(cpu.data_as_u8_slice(), image.data_as_u8_slice());
        ensure!(
            metrics["mean_absolute_error_covered_channels"]
                .as_f64()
                .unwrap()
                <= 3.
                && metrics["p95_max_channel_error_covered"].as_u64().unwrap() <= 8,
            "Animated CPU/GPU frame differs"
        );
        if frame == 60 {
            render::save_png(&directory.join("m3-frame-60.png"), image)?;
        }
        comparisons.push(json!({"frame":frame,"metrics":metrics,"passed":true}));
    }
    let mut gpu_options = options.clone();
    gpu_options.start = 37;
    gpu_options.end = 40;
    gpu_options.gpu = true;
    let gpu_destination = directory.join(format!("m3-gpu-sequence-{}", &loaded.document_id[..8]));
    sequence::export(
        &loaded,
        &gpu_destination,
        &gpu_options,
        &AtomicBool::new(false),
        |_, _| {},
    )?;
    for frame in 37..40 {
        let ops = render::at_frame(&loaded, FrameTime::frame(frame))?;
        gpu.render(&ops, Affine::IDENTITY)?;
        let expected = gpu.readback()?.into_png()?;
        ensure!(
            std::fs::read(gpu_destination.join(format!("frame_{frame:06}.png")))? == expected,
            "GPU export differs from GPU preview"
        );
    }
    ensure!(
        authored == serde_json::to_vec(&loaded)? && loaded.geometries == original_geometry,
        "Animation/export mutated authored data"
    );
    let folder = directory
        .join("animation-recovery")
        .join(&loaded.document_id);
    let store = project_io::RecoveryStore::new(&folder)?;
    store.checkpoint(&loaded, Some(path.clone()), history.revision())?;
    drop(store);
    let reader = project_io::RecoveryStore::new(&folder)?;
    let candidates = reader.scan()?.candidates;
    ensure!(
        candidates.len() == 1 && project_io::load(&candidates[0].path)?.document == loaded,
        "Animation recovery lost tracks"
    );
    reader.discard(&candidates[0])?;
    Ok(
        json!({"sample_package":path,"bones":4,"tracks":loaded.animation.tracks.len(),"keys":loaded.animation.tracks.values().map(|t|t.keys.len()).sum::<usize>(),"rational_time_and_random_seek":true,"key_edit_undo":true,"package_and_recovery_round_trip":true,"authored_geometry_unchanged":true,"cpu_export":{"directory":summary.directory,"frames":summary.frames,"preview_matching_frames":verified,"elapsed_ms":summary.elapsed_ms,"range":[0,120],"fps":[24,1]},"gpu_export_preview_matching_frames":3,"cpu_gpu_frames":comparisons}),
    )
}
