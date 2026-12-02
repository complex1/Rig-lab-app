use crate::{import, model::Pose, render};
use anyhow::{Result, ensure};
use serde_json::{Value, json};
use std::{path::Path, time::Instant};
use vello_cpu::kurbo::Affine;

pub(crate) fn comparison(a: &[u8], b: &[u8]) -> Value {
    let mut total = 0u64;
    let mut covered_total = 0u64;
    let mut covered = 0usize;
    let mut errors = Vec::new();
    for (a, b) in a.chunks_exact(4).zip(b.chunks_exact(4)) {
        let differences: Vec<u16> = a
            .iter()
            .zip(b)
            .map(|(a, b)| a.abs_diff(*b) as u16)
            .collect();
        total += differences.iter().map(|v| *v as u64).sum::<u64>();
        if a[3] > 0 || b[3] > 0 {
            covered += 1;
            covered_total += differences.iter().map(|v| *v as u64).sum::<u64>();
            errors.push(*differences.iter().max().unwrap());
        }
    }
    errors.sort_unstable();
    let p95 = errors
        .get(errors.len() * 95 / 100)
        .copied()
        .unwrap_or_default();
    json!({ "mean_absolute_error_all_channels": total as f64 / a.len().max(1) as f64,
        "mean_absolute_error_covered_channels": covered_total as f64 / (covered*4).max(1) as f64,
        "covered_pixels": covered, "p95_max_channel_error_covered": p95,
        "covered_pixels_with_error_over_16": errors.iter().filter(|v| **v > 16).count() })
}

pub(crate) fn timing(mut values: Vec<f64>) -> Value {
    values.sort_by(f64::total_cmp);
    json!({ "samples":values.len(), "p50_ms":values[values.len()/2], "p95_ms":values[(values.len()*95/100).min(values.len()-1)] })
}

pub fn run(directory: &Path) -> Result<()> {
    std::fs::create_dir_all(directory)?;
    let (device, queue, adapter) = pollster::block_on(render::headless_device())?;
    let mut fidelity = Vec::new();
    let mut passed = true;
    for (name, source) in [("fidelity", import::FIDELITY), ("courier", import::DEMO)] {
        let document = import::parse(
            source,
            if name == "courier" {
                "Courier"
            } else {
                "Fidelity"
            },
        )?;
        let operations = render::evaluate(&document, Pose::default(), true)?;
        let cpu = render::cpu(
            &operations,
            document.width,
            document.height,
            Affine::IDENTITY,
        )?;
        let mut gpu = render::Gpu::new(
            device.clone(),
            queue.clone(),
            document.width,
            document.height,
        );
        gpu.render(&operations, Affine::IDENTITY)?;
        let gpu_image = gpu.readback()?;
        let tree = usvg::Tree::from_str(source, &usvg::Options::default())?;
        let mut reference =
            resvg::tiny_skia::Pixmap::new(document.width as u32, document.height as u32).unwrap();
        resvg::render(
            &tree,
            resvg::tiny_skia::Transform::identity(),
            &mut reference.as_mut(),
        );
        reference.save_png(directory.join(format!("{name}-reference.png")))?;
        let cpu_metrics = comparison(cpu.data_as_u8_slice(), reference.data());
        let gpu_metrics = comparison(gpu_image.data_as_u8_slice(), reference.data());
        let cross_metrics = comparison(cpu.data_as_u8_slice(), gpu_image.data_as_u8_slice());
        // Rasterizers may differ at antialiased edges. The covered-pixel threshold
        // keeps a mostly transparent canvas from hiding substantial mismatches.
        let case_passed = [&cpu_metrics, &gpu_metrics].iter().all(|metrics| {
            metrics["mean_absolute_error_covered_channels"]
                .as_f64()
                .unwrap()
                <= 3.0
                && metrics["p95_max_channel_error_covered"].as_u64().unwrap() <= 8
        });
        passed &= case_passed;
        fidelity.push(json!({"fixture":name,"passed":case_passed,"cpu_vs_resvg":cpu_metrics,"gpu_vs_resvg":gpu_metrics,"cpu_vs_gpu":cross_metrics,"shapes_and_points":document.stats(),"source_hierarchy_entries":document.source_nodes.len()}));
        render::save_png(&directory.join(format!("{name}-cpu.png")), cpu)?;
        render::save_png(&directory.join(format!("{name}-gpu.png")), gpu_image)?;
    }
    let document = import::parse(import::DEMO, "Courier")?;
    let authored_before = serde_json::to_vec(&document)?;
    let mut gpu = render::Gpu::new(
        device.clone(),
        queue.clone(),
        document.width,
        document.height,
    );
    for (name, pose) in [
        ("rest", Pose::default()),
        (
            "bend-90",
            Pose {
                shoulder: -0.25,
                elbow: -std::f64::consts::FRAC_PI_2,
            },
        ),
        (
            "deep-bend",
            Pose {
                shoulder: 0.15,
                elbow: -2.3,
            },
        ),
    ] {
        let ids: Vec<_> = document.skeleton.bones.keys().copied().collect();
        let angles =
            std::collections::BTreeMap::from([(ids[0], pose.shoulder), (ids[1], pose.elbow)]);
        let operations = render::evaluate_pose(&document, pose, &angles, false)?;
        render::save_png(
            &directory.join(format!("{name}-cpu.png")),
            render::cpu(
                &operations,
                document.width,
                document.height,
                Affine::IDENTITY,
            )?,
        )?;
        gpu.render(&operations, Affine::IDENTITY)?;
        render::save_png(&directory.join(format!("{name}-gpu.png")), gpu.readback()?)?;
    }
    ensure!(
        authored_before == serde_json::to_vec(&document)?,
        "Evaluation changed authored geometry"
    );
    let reopened: crate::model::Document = serde_json::from_slice(&authored_before)?;
    reopened.validate()?;
    ensure!(
        reopened == document,
        "Prototype document round trip changed authored data"
    );
    project_io::save(&directory.join("courier.riglab"), &document)?;
    ensure!(
        project_io::load(&directory.join("courier.riglab"))?.document == document,
        "Packaged project round trip changed the scene"
    );
    let foundation = foundation_workflow(directory)?;
    let rigging = crate::verify_rig::workflow(directory, &device, &queue)?;
    let rigging_workload = crate::verify_rig::workload(&device, &queue)?;
    let animation = crate::verify_animation::workflow(directory, &device, &queue)?;
    let controls = crate::verify_controls::workflow(directory, &device, &queue)?;

    let mut evaluations = Vec::new();
    let mut cpu_times = Vec::new();
    let mut gpu_times = Vec::new();
    let mut gpu = render::Gpu::new(device.clone(), queue.clone(), 1920, 1080);
    let view = Affine::translate((240., 0.)) * Affine::scale(1.5);
    for frame in 0..41 {
        let start = Instant::now();
        let operations = render::at_frame(&document, scene_core::FrameTime::new(frame * 18, 10)?)?;
        let evaluation = start.elapsed().as_secs_f64() * 1000.;
        let start = Instant::now();
        let _image = render::cpu(&operations, 1920, 1080, view)?;
        let cpu_time = start.elapsed().as_secs_f64() * 1000.;
        let start = Instant::now();
        gpu.render(&operations, view)?;
        device.poll(eframe::wgpu::PollType::wait_indefinitely())?;
        let gpu_time = start.elapsed().as_secs_f64() * 1000.;
        if frame >= 5 {
            evaluations.push(evaluation);
            cpu_times.push(cpu_time);
            gpu_times.push(gpu_time);
        }
    }
    let drawing = crate::verify_drawing::workflow(directory, &device, &queue)?;
    let media = crate::verify_media::workflow(directory, &device, &queue)?;
    let motion = crate::verify_motion::workflow(directory, &device, &queue)?;
    let camera = crate::verify_scene::workflow(directory, &device, &queue)?;
    let tracking = crate::verify_tracking::workflow(directory, &device, &queue)?;
    let color = crate::verify_color::workflow(directory, &device, &queue)?;
    let report = json!({
        "date":"2026-11-28", "stage":"M8C","color_formats":color,"video_tracking":tracking,"scene_camera":camera,"procedural_motion":motion,"production_media":media,"drawing_compositing":drawing, "adapter":adapter,"foundation":foundation,"animation":animation,"character_controls":controls,"rigging":rigging,"rigging_workload":rigging_workload,
        "toolchain":"Rust 1.95.0", "dependencies":{"eframe":"0.37.0","wgpu":"30.0.2","vello_cpu":"0.4.0","vello_gpu":"0.4.0","usvg":"0.50.0","resvg":"0.50.0"},
        "fidelity":fidelity,"fidelity_passed":passed,
        "invariants":{"authored_geometry_unchanged":true,"json_round_trip":true},
        "benchmark":{"resolution":[1920,1080],"shapes_and_authored_points":document.stats(),"bones":2,"warmup_frames":5,
            "evaluation":timing(evaluations),"cpu_raster_including_context_allocation":timing(cpu_times),"gpu_encode_submit_and_wait_without_readback":timing(gpu_times),
            "limitations":"Small two-bone fixture, not the roadmap's 100-shape and 50-bone workload. Wall-clock GPU timings include queue synchronization, not input-to-display latency."},
        "pending_manual_checks":["native IME composition","physical tablet pressure and tilt","VoiceOver workflow","trackpad gesture feel","input-to-display latency"],
        "unsupported":["SVG mask import and luminance masks","SVG filters, patterns and text","complex clip combinations","full source hierarchy reconstruction","adaptive screen-space curve error"]
    });
    std::fs::write(
        directory.join("report.json"),
        serde_json::to_vec_pretty(&report)?,
    )?;
    println!("{}", serde_json::to_string_pretty(&report)?);
    ensure!(
        passed,
        "Renderer fidelity threshold failed; inspect report.json and reference images"
    );
    Ok(())
}

pub fn screenshot(path: &Path, image: &eframe::egui::ColorImage) -> Result<()> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    let file = std::io::BufWriter::new(std::fs::File::create(path)?);
    let mut encoder = png::Encoder::new(file, image.size[0] as u32, image.size[1] as u32);
    encoder.set_color(png::ColorType::Rgba);
    encoder.set_depth(png::BitDepth::Eight);
    let data: Vec<u8> = image
        .pixels
        .iter()
        .flat_map(|pixel| pixel.to_srgba_unmultiplied())
        .collect();
    encoder.write_header()?.write_image_data(&data)?;
    Ok(())
}

fn foundation_workflow(directory: &Path) -> Result<Value> {
    use scene_core::*;
    let mut document = import::parse(import::DEMO, "Courier M1")?;
    let mut history = History::default();
    let mut node_id = 0;
    document.root.visit(0, &mut |node, _| {
        if node.source_id == "arm-sleeve" {
            node_id = node.id;
        }
    });
    let Content::Path { geometry, .. } = document.root.find(node_id).unwrap().content else {
        anyhow::bail!("Fixture sleeve is missing");
    };
    let point_id = *document.geometry(geometry)?.points.keys().next().unwrap();
    let original_ids = document.geometry(geometry)?.all_ids();
    let original = document.geometry(geometry)?.points[&point_id].position;
    history.begin("Edit sleeve curve")?;
    for delta in [2., 5., 8.] {
        history.execute(
            &mut document,
            "Move stable point",
            Edit::MovePoint {
                node: node_id,
                point: point_id,
                to: [original[0] + delta, original[1] - delta],
                follow_handles: true,
            },
        )?;
    }
    history.commit();
    ensure!(
        history.undo_len() == 1,
        "Pointer transaction was not grouped"
    );
    let root = document.root.id;
    history.execute(
        &mut document,
        "Create group",
        Edit::NewGroup {
            parent: root,
            name: "Arm artwork".into(),
        },
    )?;
    let group = document.root.children()?.last().unwrap().id;
    history.execute(
        &mut document,
        "Transform group",
        Edit::SetTransform {
            node: group,
            transform: [1., 0., 0., 1., 25., 10.],
        },
    )?;
    let before_world = document.world_transform(node_id)?;
    history.execute(
        &mut document,
        "Reparent sleeve",
        Edit::ReparentLayer {
            node: node_id,
            parent: group,
            index: 0,
        },
    )?;
    for (a, b) in before_world
        .as_coeffs()
        .iter()
        .zip(document.world_transform(node_id)?.as_coeffs())
    {
        ensure!(
            (*a - b).abs() < 1e-10,
            "Reparent changed world-space placement"
        );
    }
    history.execute(
        &mut document,
        "Linked shape",
        Edit::DuplicateLayer {
            node: node_id,
            linked_geometry: true,
        },
    )?;
    let linked = document.root.find(group).unwrap().children()?[1].id;
    history.execute(
        &mut document,
        "Hide linked shape",
        Edit::SetVisible {
            node: linked,
            visible: false,
        },
    )?;
    let expected = document.root.find(group).unwrap().clone();
    let expected_geometry = document.geometry(geometry)?.clone();
    history.execute(
        &mut document,
        "Delete group",
        Edit::DeleteLayer { node: group },
    )?;
    ensure!(
        !document.geometries.contains_key(&geometry),
        "Unreferenced geometry was not removed"
    );
    history.undo(&mut document)?;
    ensure!(
        document.root.find(group) == Some(&expected)
            && document.geometry(geometry)? == &expected_geometry,
        "Structural undo lost geometry or IDs"
    );
    let path = directory.join("m1-workflow.riglab");
    project_io::save(&path, &document)?;
    let reopened = project_io::load(&path)?.document;
    ensure!(
        reopened == document && reopened.geometry(geometry)?.all_ids() == original_ids,
        "Project reopen changed persistent IDs"
    );
    let ops = render::evaluate(&reopened, reopened.pose, false)?;
    render::save_png(
        &directory.join("m1-workflow.png"),
        render::cpu(&ops, reopened.width, reopened.height, Affine::IDENTITY)?,
    )?;
    let recovery_folder = directory
        .join("verification-recovery")
        .join(&document.document_id);
    let store = project_io::RecoveryStore::new(&recovery_folder)?;
    store.checkpoint(&document, Some(path.clone()), history.revision())?;
    drop(store);
    let observer = project_io::RecoveryStore::new(&recovery_folder)?;
    let scan = observer.scan()?;
    ensure!(scan.candidates.len() == 1, "Checkpoint was not recoverable");
    ensure!(
        project_io::load(&scan.candidates[0].path)?.document == document,
        "Recovered checkpoint changed authored data"
    );
    observer.discard(&scan.candidates[0])?;
    Ok(
        json!({"stable_point_and_segment_ids":true,"one_undo_entry_per_drag":true,"world_preserving_reparent":true,"linked_shapes_share_geometry":true,"structural_delete_undo":true,"package_round_trip":true,"crash_recovery_round_trip":true,"sample_package":path,"point_id":point_id,"geometry_id":geometry}),
    )
}
