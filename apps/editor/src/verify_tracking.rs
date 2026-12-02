use crate::{media_jobs, render, sequence, video_io};
use anyhow::{Result, ensure};
use kurbo::{Affine, Point};
use scene_core::*;
use serde_json::{Value, json};
use std::{path::Path, process::Command, sync::atomic::AtomicBool, time::Instant};
fn edit(d: &mut Document, h: &mut History, label: &str, e: impl Into<Edit>) -> Result<()> {
    h.execute(d, label, e.into())?;
    Ok(())
}
fn truth(n: u32) -> [f64; 2] {
    [
        48. + n as f64 * 3.,
        82. + (10. * (n as f64 * 0.12).sin()).round(),
    ]
}
fn original_frame(n: u32) -> vello_cpu::Pixmap {
    let mut p = vello_cpu::Pixmap::new(320, 180);
    let [cx, cy] = truth(n);
    let (cx, cy) = (cx as i32, cy as i32);
    for y in 0..180_i32 {
        for x in 0..320_i32 {
            let mut color = if x % 40 == 0 || y % 30 == 0 {
                [197, 216, 215, 255]
            } else {
                [224, 235, 230, 255]
            };
            if (x - cx).abs() <= 26 && (y - cy).abs() <= 20 {
                color = [224, 161, 86, 255];
                if (x - cx).abs() >= 24 || (y - cy).abs() >= 18 {
                    color = [79, 97, 88, 255];
                }
            }
            if (x - cx).abs() <= 8 && (y - cy).abs() <= 8 && !(20..=24).contains(&n) {
                let a = (x - cx + 8) as u32;
                let b = (y - cy + 8) as u32;
                let gray = (((a * 173 + b * 67 + a * b * 31 + 19) % 251) + 2) as u8;
                color = [gray, gray, gray, 255];
            }
            p.data_as_u8_slice_mut()[((y * 320 + x) * 4) as usize..][..4].copy_from_slice(&color);
        }
    }
    p
}
pub fn workflow(
    dir: &Path,
    device: &eframe::wgpu::Device,
    queue: &eframe::wgpu::Queue,
) -> Result<Value> {
    let mut d = project_io::load(&dir.join("m8a-camera.riglab"))?.document;
    d.document_id = uuid::Uuid::new_v4().to_string();
    d.name = "Courier · reviewed tracking".into();
    let mut h = History::default();
    let procedural = d
        .root
        .children()?
        .iter()
        .find(|n| n.name.starts_with("M7 · motion studies"))
        .map(|n| n.id);
    if let Some(node) = procedural {
        edit(
            &mut d,
            &mut h,
            "Hide unrelated procedural studies",
            Edit::SetVisible {
                node,
                visible: false,
            },
        )?;
    }
    let source_dir = dir.join(format!("m8b-source-{}", uuid::Uuid::new_v4()));
    std::fs::create_dir(&source_dir)?;
    for n in 0..48 {
        render::save_png(
            &source_dir.join(format!("frame_{n:06}.png")),
            original_frame(n),
        )?;
    }
    let original = source_dir.join("original-reference.mp4");
    let result = Command::new(media_jobs::ffmpeg_path())
        .args([
            "-nostdin",
            "-hide_banner",
            "-loglevel",
            "error",
            "-framerate",
            "24",
            "-i",
        ])
        .arg(source_dir.join("frame_%06d.png"))
        .args([
            "-frames:v",
            "48",
            "-c:v",
            "libx264",
            "-crf",
            "12",
            "-pix_fmt",
            "yuv420p",
            "-movflags",
            "+faststart",
        ])
        .arg(&original)
        .output()?;
    ensure!(
        result.status.success(),
        "Original video creation failed: {}",
        String::from_utf8_lossy(&result.stderr)
    );
    std::fs::copy(&original, dir.join("m8b-original-reference.mp4"))?;
    let original_hash = project_io::fingerprint(&original)?;
    let decoded = video_io::decode(
        &original,
        &video_io::ImportVideoOptions {
            source_in: 0.,
            seconds: 2.,
            fps_num: 24,
            fps_den: 1,
            max_width: 320,
            max_height: 180,
        },
        &AtomicBool::new(false),
        |_| {},
    )?;
    ensure!(
        decoded.frames.len() == 48 && (decoded.width, decoded.height) == (320, 180),
        "Decoded video dimensions/rate mismatch"
    );
    let parent = d.root.id;
    edit(
        &mut d,
        &mut h,
        "Import original reference",
        TrackingEdit::Import {
            parent,
            start: 24,
            video: decoded,
        },
    )?;
    let video = *d.tracking.videos.keys().next().unwrap();
    let v = d.tracking.videos[&video].clone();
    edit(
        &mut d,
        &mut h,
        "Reference placement",
        Edit::SetTransform {
            node: v.group,
            transform: Affine::translate((565., 355.)).as_coeffs(),
        },
    )?;
    let f = d.evaluate_frame(FrameTime::frame(24))?;
    let preview = render::cpu(
        &render::evaluate_preview(&d, &f, d.pose, false)?,
        d.width,
        d.height,
        Affine::IDENTITY,
    )?;
    let output = render::cpu(
        &render::at_frame(&d, FrameTime::frame(24))?,
        d.width,
        d.height,
        Affine::IDENTITY,
    )?;
    ensure!(
        preview.data_as_u8_slice() != output.data_as_u8_slice(),
        "Preview-only reference leaked into export or disappeared from preview"
    );
    let mut v = v;
    v.preview_only = false;
    v.name = "Original parcel motion".into();
    edit(
        &mut d,
        &mut h,
        "Include reference in demonstration output",
        TrackingEdit::UpdateVideo(v.clone()),
    )?;
    let mut settings = d.scene.clone();
    settings.planes.insert(
        v.group,
        DepthPlane {
            depth: 450.,
            keep_size: true,
        },
    );
    edit(
        &mut d,
        &mut h,
        "Reference depth",
        SceneEdit::Set(Box::new(settings)),
    )?;
    edit(
        &mut d,
        &mut h,
        "Perspective reference",
        MotionEdit::New(NewMotion::Quad { node: v.image }),
    )?;
    let mut motion = d.motion.clone();
    let quad = motion
        .quads
        .values_mut()
        .find(|q| q.node == v.image)
        .unwrap();
    quad.corners = [[0., 0.], [320., 9.], [306., 180.], [12., 174.]];
    edit(
        &mut d,
        &mut h,
        "Set reference quad",
        MotionEdit::Set(Box::new(motion)),
    )?;
    let actor = d.ids.next;
    edit(
        &mut d,
        &mut h,
        "Tracked graphic",
        Edit::NewGroup {
            parent,
            name: "Tracked marker · baked position".into(),
        },
    )?;
    let outline = Outline {
        paint: Paint::Solid([0.07, 0.53, 0.36, 1.]),
        width: 3.,
        cap: 1,
        join: 1,
        miter_limit: 4.,
        dash: vec![],
        dash_offset: 0.,
    };
    edit(
        &mut d,
        &mut h,
        "Marker ring",
        ArtEdit::Draw {
            parent: actor,
            name: "Marker ring".into(),
            shape: DrawingShape::Ellipse {
                from: [-13., -13.],
                to: [13., 13.],
            },
            fill: None,
            outline: Some(Box::new(outline)),
            style: None,
        },
    )?;
    edit(
        &mut d,
        &mut h,
        "Marker arrow",
        ArtEdit::Draw {
            parent: actor,
            name: "Marker arrow".into(),
            shape: DrawingShape::Polyline {
                points: vec![[0., -18.], [-5., -28.], [5., -28.]],
                closed: true,
                smooth: false,
            },
            fill: Some(Paint::Solid([0.07, 0.53, 0.36, 1.])),
            outline: None,
            style: None,
        },
    )?;
    let begin = Instant::now();
    let raw = video_io::analyze(
        &d,
        &video_io::AnalyzeOptions {
            video,
            start: 24,
            end: 72,
            seed_frame: 24,
            seed: truth(0),
            radius: 8,
            search: 24,
        },
        &AtomicBool::new(false),
        |_| {},
    )?;
    let analysis_ms = begin.elapsed().as_secs_f64() * 1000.;
    ensure!(
        raw.samples.iter().all(|s| s.review == Review::Pending),
        "Analysis accepted points automatically"
    );
    let mut errors = Vec::new();
    let mut low = 0;
    for s in &raw.samples {
        let n = s.frame - 24;
        if (20..=24).contains(&n) {
            if s.score < 0.85 {
                low += 1;
            }
        } else {
            let expected = point(truth(n));
            let e = (point(s.position) - expected).hypot();
            ensure!(
                e <= 1.1,
                "Visible synthetic track missed at {}: {} pixels (score {})",
                s.frame,
                e,
                s.score
            );
            errors.push(e);
        }
    }
    ensure!(low >= 3, "Occlusion did not reduce confidence");
    let mut reviewed = raw.clone();
    reviewed.name = "Reviewed parcel attachment".into();
    reviewed.target = Some(actor);
    reviewed.preserve_offset = false;
    for s in &mut reviewed.samples {
        if (44..=48).contains(&s.frame) {
            s.position = truth(s.frame - 24);
            s.corrected = true;
        }
    }
    edit(
        &mut d,
        &mut h,
        "Review draft with manual occlusion corrections",
        TrackingEdit::AddDraft(reviewed),
    )?;
    let reviewed = *d.tracking.drafts.keys().next().unwrap();
    let before = d.clone();
    ensure!(
        h.execute(
            &mut d,
            "Reject unreviewed bake",
            TrackingEdit::Bake {
                draft: reviewed,
                start: 24,
                end: 72
            }
            .into()
        )
        .is_err(),
        "Unreviewed bake was allowed"
    );
    ensure!(d == before, "Failed review gate changed source");
    let mut accepted = d.tracking.drafts[&reviewed].clone();
    for s in &mut accepted.samples {
        s.review = Review::Accepted;
    }
    edit(
        &mut d,
        &mut h,
        "Accept reviewed synthetic points",
        TrackingEdit::UpdateDraft(accepted),
    )?;
    let before_bake = d.clone();
    edit(
        &mut d,
        &mut h,
        "Bake reviewed positions",
        TrackingEdit::Bake {
            draft: reviewed,
            start: 24,
            end: 72,
        },
    )?;
    let mut matched = 0;
    for s in &d.tracking.drafts[&reviewed].samples {
        let frame = d.evaluate_frame(FrameTime::frame(s.frame))?;
        let expected =
            frame.projection(&d, v.image)? * frame.video_point(&d, video, point(s.position))?;
        let actual =
            frame.projection(&d, actor)? * frame.root.world_transform(actor)? * Point::ZERO;
        ensure!(
            (expected - actual).hypot() < 1e-7,
            "Camera/depth/quad attachment mismatch at {}",
            s.frame
        );
        matched += 1;
    }
    h.undo(&mut d)?;
    let mut expected = before_bake;
    expected.ids.next = d.ids.next;
    ensure!(d == expected, "Tracking bake undo changed source");
    h.redo(&mut d)?;
    for (n, visible) in [(0, false), (24, true), (72, false)] {
        edit(
            &mut d,
            &mut h,
            "Marker visibility",
            Edit::SetAnimationKey {
                target: Channel::LayerVisible(actor),
                frame: n,
                value: AnimValue::Bool(visible),
                interpolation: Interpolation::Step,
            },
        )?;
    }
    let mut unreviewed = raw;
    unreviewed.name = "Unreviewed analysis · occlusion pending".into();
    edit(
        &mut d,
        &mut h,
        "Keep raw analysis for review",
        TrackingEdit::AddDraft(unreviewed),
    )?;
    let source = d.clone();
    let mut altered = v.clone();
    altered.start = 25;
    edit(
        &mut d,
        &mut h,
        "Move reference timing",
        TrackingEdit::UpdateVideo(altered),
    )?;
    ensure!(
        !d.tracking.drafts[&reviewed].is_current(&d),
        "Timing change left review current"
    );
    ensure!(
        h.execute(
            &mut d,
            "Block stale bake",
            TrackingEdit::Bake {
                draft: reviewed,
                start: 24,
                end: 72
            }
            .into()
        )
        .is_err(),
        "Stale review was baked"
    );
    h.undo(&mut d)?;
    ensure!(d == source, "Timing undo changed source");
    video_io::write_csv(
        &dir.join("m8b-reviewed-track.csv"),
        &d.tracking.drafts[&reviewed],
    )?;
    let project = dir.join("m8b-tracking.riglab");
    project_io::save(&project, &d)?;
    ensure!(
        project_io::load(&project)?.document == d,
        "Tracking project roundtrip mismatch"
    );
    ensure!(
        project_io::fingerprint(&original)? == original_hash,
        "Import changed original video"
    );
    std::fs::rename(&original, original.with_extension("offline"))?;
    let reopened = project_io::load(&project)?.document;
    render::at_frame(&reopened, FrameTime::frame(46))?;
    let recovery_dir = dir.join(format!("m8b-recovery-{}", d.document_id));
    let store = project_io::RecoveryStore::new(&recovery_dir)?;
    store.checkpoint(&d, Some(project.clone()), h.revision())?;
    drop(store);
    let store = project_io::RecoveryStore::new(&recovery_dir)?;
    let c = store.scan()?.candidates.remove(0);
    ensure!(
        project_io::load(&c.path)?.document == d,
        "Tracking recovery mismatch"
    );
    let original_doc = d.clone();
    let mut hashes = Vec::new();
    for n in [46, 0, 71, 24, 119, 46, 24] {
        let image = render::cpu(
            &render::at_frame(&d, FrameTime::frame(n))?,
            d.width,
            d.height,
            Affine::IDENTITY,
        )?;
        let hash = asset_hash(image.data_as_u8_slice());
        if let Some((_, old)) = hashes.iter().find(|(frame, _)| *frame == n) {
            ensure!(*old == hash, "Tracking seek mismatch");
        }
        hashes.push((n, hash));
    }
    let options = sequence::ExportOptions::for_document(&d);
    let sequence_dir = dir.join(format!("m8b-sequence-{}", &d.document_id[..8]));
    sequence::export(
        &d,
        &sequence_dir,
        &options,
        &AtomicBool::new(false),
        |_, _| {},
    )?;
    let temp = dir.join("m8b-preview-check.png");
    for n in 0..120 {
        render::save_png(
            &temp,
            render::cpu(
                &render::at_frame(&d, FrameTime::frame(n))?,
                d.width,
                d.height,
                Affine::IDENTITY,
            )?,
        )?;
        ensure!(
            std::fs::read(&temp)? == std::fs::read(sequence_dir.join(format!("frame_{n:06}.png")))?,
            "Tracking preview/export mismatch {n}"
        );
    }
    std::fs::remove_file(temp)?;
    let mut gpu = render::Gpu::new(device.clone(), queue.clone(), d.width, d.height);
    let mut pixels = Vec::new();
    for n in [0, 24, 40, 46, 71, 119] {
        let ops = render::at_frame(&d, FrameTime::frame(n))?;
        let cpu = render::cpu(&ops, d.width, d.height, Affine::IDENTITY)?;
        gpu.render(&ops, Affine::IDENTITY)?;
        let image = gpu.readback()?;
        let metrics = crate::verify::comparison(cpu.data_as_u8_slice(), image.data_as_u8_slice());
        ensure!(
            metrics["mean_absolute_error_covered_channels"]
                .as_f64()
                .unwrap()
                < 1.
                && metrics["p95_max_channel_error_covered"].as_u64().unwrap() <= 8,
            "Tracking CPU/GPU mismatch {n}: {metrics}"
        );
        render::save_png(&dir.join(format!("m8b-frame-{n}.png")), cpu)?;
        pixels.push(json!({"frame":n,"passed":true,"metrics":metrics}));
    }
    let video_dir = dir.join(format!("m8b-video-{}", &d.document_id[..8]));
    media_jobs::video(&d, &video_dir, &options, &AtomicBool::new(false), |_| {})?;
    let probe = Command::new("/opt/homebrew/bin/ffprobe")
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
    ensure!(probe.status.success(), "Tracking video probe failed");
    let metadata: Value = serde_json::from_slice(&probe.stdout)?;
    let streams = metadata["streams"].as_array().unwrap();
    let video_stream = streams.iter().find(|s| s["codec_type"] == "video").unwrap();
    let audio = streams.iter().find(|s| s["codec_type"] == "audio").unwrap();
    ensure!(
        video_stream["nb_read_frames"] == "120"
            && video_stream["r_frame_rate"] == "24/1"
            && audio["sample_rate"] == "48000"
            && audio["channels"] == 2,
        "Tracking video timing mismatch"
    );
    std::fs::copy(video_dir.join("movie.mp4"), dir.join("m8b-preview.mp4"))?;
    ensure!(
        d == original_doc,
        "Preview/export mutated authored tracking"
    );
    let report = json!({"date":"2026-11-28","stage":"M8B","milestone_m8_complete":false,"project":project,"decoded_frames":48,"decoded_dimensions":[320,180],"analysis_ms":analysis_ms,"visible_patch_mean_error_px":errors.iter().sum::<f64>()/errors.len()as f64,"visible_patch_max_error_px":errors.into_iter().fold(0_f64,f64::max),"low_confidence_occlusion_frames":low,"manually_corrected_frames":5,"review_gate_blocks_unaccepted":true,"stale_source_blocks_bake":true,"attachment_samples_camera_depth_quad":matched,"preview_only_omitted_from_export":true,"bake_undo_redo":true,"package_and_recovery_round_trip":true,"reopen_without_original_video":true,"original_video_unchanged":true,"source_unchanged_by_evaluation_and_export":true,"random_seeks":hashes,"matching_cpu_png_frames":120,"sequence_directory":sequence_dir,"cpu_gpu_samples":pixels,"video":metadata,"next":"M8C color and format extensions"});
    std::fs::write(
        dir.join("m8b-report.json"),
        serde_json::to_vec_pretty(&report)?,
    )?;
    Ok(report)
}
