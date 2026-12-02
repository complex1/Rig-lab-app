use crate::{import, model::Pose, render};
use anyhow::{Result, ensure};
use serde_json::{Value, json};
use std::{path::Path, time::Instant};
use vello_cpu::kurbo::Affine;

fn comparison(a: &[u8], b: &[u8]) -> Value {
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

fn timing(mut values: Vec<f64>) -> Value {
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
        let operations = render::evaluate(&document, pose, false)?;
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
    std::fs::write(
        directory.join("courier.riglab.json"),
        serde_json::to_vec_pretty(&document)?,
    )?;

    let mut evaluations = Vec::new();
    let mut cpu_times = Vec::new();
    let mut gpu_times = Vec::new();
    let mut gpu = render::Gpu::new(device.clone(), queue, 1920, 1080);
    let view = Affine::translate((240., 0.)) * Affine::scale(1.5);
    for frame in 0..41 {
        let start = Instant::now();
        let operations = render::evaluate(&document, document.sample(frame as f64 * 1.8), false)?;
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
    let report = json!({
        "date":"2026-11-27", "adapter":adapter,
        "toolchain":"Rust 1.95.0", "dependencies":{"eframe":"0.37.0","wgpu":"30.0.2","vello_cpu":"0.4.0","vello_gpu":"0.4.0","usvg":"0.50.0","resvg":"0.50.0"},
        "fidelity":fidelity,"fidelity_passed":passed,
        "invariants":{"authored_geometry_unchanged":true,"json_round_trip":true},
        "benchmark":{"resolution":[1920,1080],"shapes_and_authored_points":document.stats(),"bones":2,"warmup_frames":5,
            "evaluation":timing(evaluations),"cpu_raster_including_context_allocation":timing(cpu_times),"gpu_encode_submit_and_wait_without_readback":timing(gpu_times),
            "limitations":"Small two-bone fixture, not the roadmap's 100-shape and 50-bone workload. Wall-clock GPU timings include queue synchronization, not input-to-display latency."},
        "pending_manual_checks":["native IME composition","physical tablet pressure and tilt","VoiceOver workflow","trackpad gesture feel","input-to-display latency"],
        "unsupported":["alpha and luminance masks","SVG filters, patterns and text","complex clip combinations","full source hierarchy reconstruction","arbitrary bone counts","adaptive screen-space curve error","nonuniformly transformed skinned strokes"]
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
