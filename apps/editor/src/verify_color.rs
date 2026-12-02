use crate::{color_io, media_jobs, render, sequence};
use anyhow::{Result, ensure};
use kurbo::Affine;
use scene_core::*;
use serde_json::{Value, json};
use std::{io::Cursor, path::Path, process::Command, sync::atomic::AtomicBool};

pub fn workflow(
    dir: &Path,
    device: &eframe::wgpu::Device,
    queue: &eframe::wgpu::Queue,
) -> Result<Value> {
    let mut d = project_io::load(&dir.join("m8b-tracking.riglab"))?.document;
    d.document_id = uuid::Uuid::new_v4().to_string();
    d.name = "Courier · color output".into();
    let before = d.clone();
    let settings = ColorOutput {
        profile: OutputProfile::DisplayP3,
        format: ImageFormat::Png16,
    };
    let mut h = History::default();
    h.execute(&mut d, "Color defaults", Edit::SetColorOutput(settings))?;
    ensure!(
        d.root == before.root && d.ids == before.ids && d.tracking == before.tracking,
        "Output edit changed authored content"
    );
    h.undo(&mut d)?;
    ensure!(d == before, "Output undo mismatch");
    h.redo(&mut d)?;
    ensure!(
        d.tracking.drafts.values().all(|draft| draft.is_current(&d)),
        "Color output invalidated pixel analysis"
    );
    let source = d.clone();
    let suffix = uuid::Uuid::new_v4().to_string();
    let sequence_dir = dir.join(format!("m8c-png16-{suffix}"));
    let options = sequence::ExportOptions::for_document(&d);
    sequence::export(
        &d,
        &sequence_dir,
        &options,
        &AtomicBool::new(false),
        |_, _| {},
    )?;
    let mut inverse_errors = Vec::new();
    let mut gpu_cases = Vec::new();
    for frame in 0..120 {
        let ops = render::at_frame(&d, FrameTime::frame(frame))?;
        let cpu = render::cpu(&ops, d.width, d.height, Affine::IDENTITY)?;
        let bytes = std::fs::read(sequence_dir.join(format!("frame_{frame:06}.png")))?;
        ensure!(
            bytes == color_io::encode(cpu.clone(), settings)?,
            "PNG16 preview/export mismatch at {frame}"
        );
        if [0, 24, 40, 46, 71, 119].contains(&frame) {
            let reader = png::Decoder::new(Cursor::new(&bytes)).read_info()?;
            ensure!(
                reader.info().bit_depth == png::BitDepth::Sixteen
                    && reader.info().icc_profile.is_some(),
                "PNG16 profile/depth missing"
            );
            let (canonical, _) = color_io::normalize_png(&bytes)?;
            let restored = vello_cpu::Pixmap::from_png(Cursor::new(canonical))?;
            let error = cpu
                .data_as_u8_slice()
                .iter()
                .zip(restored.data_as_u8_slice())
                .map(|(a, b)| a.abs_diff(*b))
                .max()
                .unwrap();
            ensure!(
                error <= 2,
                "Color-managed PNG roundtrip exceeds tolerance at {frame}: {error}"
            );
            inverse_errors.push(json!({"frame":frame,"max_error":error}));
            let mut gpu = render::Gpu::new(device.clone(), queue.clone(), d.width, d.height);
            gpu.render(&ops, Affine::IDENTITY)?;
            let actual = gpu.readback()?;
            let metrics =
                crate::verify::comparison(cpu.data_as_u8_slice(), actual.data_as_u8_slice());
            let passed = metrics["mean_absolute_error_covered_channels"]
                .as_f64()
                .unwrap()
                < 1.
                && metrics["p95_max_channel_error_covered"].as_u64().unwrap() <= 8;
            ensure!(passed, "CPU/GPU mismatch");
            gpu_cases.push(json!({"frame":frame,"metrics":metrics,"passed":passed}));
        }
    }
    let image = render::cpu(
        &render::at_frame(&d, FrameTime::frame(46))?,
        d.width,
        d.height,
        Affine::IDENTITY,
    )?;
    color_io::save(&dir.join("m8c-p3-16.png"), image.clone(), settings)?;
    color_io::save(
        &dir.join("m8c-srgb-8.png"),
        image.clone(),
        ColorOutput {
            profile: OutputProfile::Srgb,
            format: ImageFormat::Png8,
        },
    )?;
    color_io::save(
        &dir.join("m8c-linear-p3.exr"),
        image,
        ColorOutput {
            profile: OutputProfile::DisplayP3,
            format: ImageFormat::Exr32,
        },
    )?;
    let imported = media_jobs::open_media(&dir.join("m8c-p3-16.png"))?;
    ensure!(
        imported.width == d.width && imported.height == d.height,
        "PNG import dimensions changed"
    );

    // Independent FFmpeg EXR decoder verifies channel order, linearization and associated alpha.
    let mut patch = vello_cpu::Pixmap::new(2, 2);
    patch
        .data_as_u8_slice_mut()
        .copy_from_slice(&[255, 0, 0, 255, 128, 0, 0, 128, 0, 0, 255, 255, 0, 0, 0, 0]);
    let patch_file = dir.join("m8c-alpha-patch.exr");
    color_io::save(
        &patch_file,
        patch,
        ColorOutput {
            profile: OutputProfile::DisplayP3,
            format: ImageFormat::Exr32,
        },
    )?;
    let decoded = Command::new(media_jobs::ffmpeg_path())
        .args([
            "-nostdin",
            "-hide_banner",
            "-loglevel",
            "error",
            "-apply_trc",
            "linear",
            "-i",
        ])
        .arg(&patch_file)
        .args([
            "-frames:v",
            "1",
            "-pix_fmt",
            "gbrapf32le",
            "-f",
            "rawvideo",
            "pipe:1",
        ])
        .output()?;
    ensure!(
        decoded.status.success(),
        "EXR decoder failed: {}",
        String::from_utf8_lossy(&decoded.stderr)
    );
    ensure!(
        decoded.stdout.len() == 64,
        "Decoded EXR shape/channel mismatch"
    );
    let values: Vec<f32> = decoded
        .stdout
        .chunks_exact(4)
        .map(|v| f32::from_le_bytes(v.try_into().unwrap()))
        .collect();
    let alpha = 128_f32 / 255.;
    let expected = [
        0.0331942,
        0.0331942 * alpha,
        0.,
        0.,
        0.01708263,
        0.01708263 * alpha,
        0.9105199,
        0.,
        0.82246196,
        0.82246196 * alpha,
        0.,
        0.,
        1.,
        alpha,
        1.,
        0.,
    ];
    let exr_error = values
        .iter()
        .zip(expected)
        .map(|(a, b)| (a - b).abs())
        .fold(0_f32, f32::max);
    ensure!(
        exr_error < 1e-6,
        "EXR independently decoded channels/alpha mismatch: {exr_error}"
    );

    let project = dir.join("m8c-color.riglab");
    project_io::save(&project, &d)?;
    ensure!(
        project_io::load(&project)?.document == d,
        "Color package mismatch"
    );
    let recovery = project_io::RecoveryStore::new(&dir.join(format!("m8c-recovery-{suffix}")))?;
    recovery.checkpoint(&d, Some(project.clone()), h.revision())?;
    let writer = recovery.writer();
    drop(writer);
    drop(recovery);
    let recovery = project_io::RecoveryStore::new(&dir.join(format!("m8c-recovery-{suffix}")))?;
    let scan = recovery.scan()?;
    ensure!(scan.candidates.len() == 1, "Recovery slot missing");
    ensure!(
        project_io::load(&scan.candidates[0].path)?.document == d,
        "Color recovery mismatch"
    );

    let mut small = options.clone();
    small.start = 44;
    small.end = 47;
    small.width = 160;
    small.height = 120;
    let mut exr_options = small.clone();
    exr_options.color.format = ImageFormat::Exr32;
    let mut png_options = small.clone();
    png_options.color.profile = OutputProfile::Srgb;
    let jobs = vec![
        media_jobs::SnapshotJob {
            name: "Tagged PNG16".into(),
            document: d.clone(),
            options: png_options,
            kind: media_jobs::OutputKind::Png,
        },
        media_jobs::SnapshotJob {
            name: "Linear P3 EXR".into(),
            document: d.clone(),
            options: exr_options,
            kind: media_jobs::OutputKind::Png,
        },
    ];
    let batch_dir = dir.join(format!("m8c-batch-{suffix}"));
    let batch = media_jobs::batch(&jobs, &batch_dir, &AtomicBool::new(false), |_| {})?;
    ensure!(
        batch["jobs"]
            .as_array()
            .unwrap()
            .iter()
            .all(|j| j["success"] == true),
        "Mixed image batch failed"
    );
    ensure!(
        batch_dir.join("job-001/frame_000044.png").is_file()
            && batch_dir.join("job-002/frame_000044.exr").is_file(),
        "Batch format ignored"
    );

    let video_dir = dir.join(format!("m8c-video-{suffix}"));
    media_jobs::video(&d, &video_dir, &options, &AtomicBool::new(false), |_| {})?;
    let probe = Command::new(media_jobs::ffmpeg_path().with_file_name("ffprobe"))
        .args([
            "-v",
            "error",
            "-count_frames",
            "-show_streams",
            "-show_format",
            "-of",
            "json",
        ])
        .arg(video_dir.join("movie.mp4"))
        .output()?;
    ensure!(probe.status.success(), "Video probe failed");
    let video: Value = serde_json::from_slice(&probe.stdout)?;
    let v = video["streams"]
        .as_array()
        .unwrap()
        .iter()
        .find(|v| v["codec_type"] == "video")
        .unwrap();
    ensure!(
        v["nb_read_frames"] == "120"
            && v["color_primaries"] == "bt709"
            && v["color_transfer"] == "iec61966-2-1"
            && v["color_space"] == "bt709"
            && v["color_range"] == "tv",
        "Video color metadata missing"
    );
    ensure!(
        video["streams"]
            .as_array()
            .unwrap()
            .iter()
            .any(|a| a["codec_type"] == "audio"
                && a["sample_rate"] == "48000"
                && a["channels"] == 2),
        "Existing audio was lost"
    );
    std::fs::copy(video_dir.join("movie.mp4"), dir.join("m8c-preview.mp4"))?;
    ensure!(d == source, "Export mutated source");
    let old = project_io::load(Path::new(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../fixtures/legacy-v10.riglab"
    )))?
    .document;
    let pixels = render::cpu(
        &render::at_frame(&old, FrameTime::frame(46))?,
        old.width,
        old.height,
        Affine::IDENTITY,
    )?;
    ensure!(
        pixels.into_png()? == include_bytes!("../../../fixtures/legacy-v10-frame-46.png"),
        "Schema10 output changed"
    );
    let old11 = project_io::load(Path::new(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../fixtures/legacy-v11.riglab"
    )))?
    .document;
    let pixels11 = render::cpu(
        &render::at_frame(&old11, FrameTime::frame(46))?,
        old11.width,
        old11.height,
        Affine::IDENTITY,
    )?;
    ensure!(
        color_io::encode(pixels11, old11.color_output)?
            == include_bytes!("../../../fixtures/legacy-v11-frame-46.png"),
        "Schema11 output changed"
    );
    let report = json!({"date":"2026-11-28","stage":"M8C","application_version":env!("CARGO_PKG_VERSION"),"schema":d.version,"milestone_m8_complete":false,"project":project,"matching_cpu_png16_frames":120,"output_settings":settings,"png16_inverse_round_trip":inverse_errors,"cpu_gpu_samples":gpu_cases,"independent_exr_decoder":"FFmpeg","independent_exr_linear_premultiplied_max_error":exr_error,"mixed_batch_jobs":2,"package_and_recovery_round_trip":true,"legacy_schema10_frame_byte_exact":true,"legacy_schema11_frame_byte_exact":true,"authored_source_unchanged":true,"video":video,"limitations":"8-bit encoded sRGB SDR renderer; output conversion does not add HDR precision, wide-gamut authoring, linear compositing, or calibrated display proofing","next":"M8D versioned scripting"});
    std::fs::write(
        dir.join("m8c-report.json"),
        serde_json::to_vec_pretty(&report)?,
    )?;
    Ok(report)
}
