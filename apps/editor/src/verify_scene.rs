use crate::{media_jobs, render, sequence};
use anyhow::{Result, ensure};
use kurbo::{Affine, Point};
use scene_core::*;
use serde_json::{Value, json};
use std::{path::Path, process::Command, sync::atomic::AtomicBool, time::Instant};
fn edit(d: &mut Document, h: &mut History, e: impl Into<Edit>) -> Result<()> {
    h.execute(d, "M8A scene", e.into())?;
    Ok(())
}
fn group(d: &mut Document, h: &mut History, name: &str) -> Result<Id> {
    let id = d.ids.next;
    let parent = d.root.id;
    edit(
        d,
        h,
        Edit::NewGroup {
            parent,
            name: name.into(),
        },
    )?;
    Ok(id)
}
fn draw(
    d: &mut Document,
    h: &mut History,
    parent: Id,
    name: &str,
    shape: DrawingShape,
    color: [f32; 4],
) -> Result<Id> {
    edit(
        d,
        h,
        ArtEdit::Draw {
            parent,
            name: name.into(),
            shape,
            fill: Some(Paint::Solid(color)),
            outline: None,
            style: None,
        },
    )?;
    Ok(d.root.find(parent).unwrap().children()?.last().unwrap().id)
}
fn key(d: &mut Document, h: &mut History, target: Channel, n: u32, value: AnimValue) -> Result<()> {
    edit(
        d,
        h,
        Edit::SetAnimationKey {
            target,
            frame: n,
            value,
            interpolation: Interpolation::Smooth,
        },
    )
}
pub fn workflow(
    dir: &Path,
    device: &eframe::wgpu::Device,
    queue: &eframe::wgpu::Queue,
) -> Result<Value> {
    let mut d = project_io::load(&dir.join("m7-motion.riglab"))?.document;
    d.document_id = uuid::Uuid::new_v4().to_string();
    d.name = "Courier · multiplane city".into();
    let mut h = History::default();
    let sky = group(&mut d, &mut h, "Sky · Z 3000")?;
    draw(
        &mut d,
        &mut h,
        sky,
        "Evening sky",
        DrawingShape::Rectangle {
            from: [-600., -400.],
            to: [1600., 1200.],
        },
        [0.77, 0.87, 0.86, 1.],
    )?;
    let far = group(&mut d, &mut h, "Distant rooftops · Z 1800")?;
    for (x, y, w) in [
        (-100., 400., 220.),
        (130., 380., 230.),
        (450., 360., 270.),
        (750., 390., 280.),
    ] {
        draw(
            &mut d,
            &mut h,
            far,
            "Distant building",
            DrawingShape::Polyline {
                points: vec![
                    [x, y + 60.],
                    [x + w * 0.5, y],
                    [x + w, y + 60.],
                    [x + w, 850.],
                    [x, 850.],
                ],
                closed: true,
                smooth: false,
            },
            [0.58, 0.75, 0.74, 1.],
        )?;
    }
    for (x, y) in [(100., 95.), (440., 58.), (835., 145.)] {
        draw(
            &mut d,
            &mut h,
            far,
            "Soft cloud",
            DrawingShape::Ellipse {
                from: [x - 70., y - 15.],
                to: [x + 70., y + 15.],
            },
            [0.89, 0.94, 0.90, 1.],
        )?;
    }
    let mid = group(&mut d, &mut h, "Street · Z 700")?;
    for (x, y, w) in [(-70., 430., 220.), (780., 410., 230.)] {
        draw(
            &mut d,
            &mut h,
            mid,
            "Street facade",
            DrawingShape::Rectangle {
                from: [x, y],
                to: [x + w, 800.],
            },
            [0.34, 0.56, 0.56, 1.],
        )?;
        for row in 0..3 {
            for col in 0..3 {
                let a = x + 22. + col as f64 * 52.;
                let b = y + 28. + row as f64 * 64.;
                draw(
                    &mut d,
                    &mut h,
                    mid,
                    "Window",
                    DrawingShape::Rectangle {
                        from: [a, b],
                        to: [a + 27., b + 36.],
                    },
                    [0.83, 0.79, 0.59, 1.],
                )?;
            }
        }
    }
    draw(
        &mut d,
        &mut h,
        mid,
        "Ground",
        DrawingShape::Rectangle {
            from: [-600., 650.],
            to: [1600., 1000.],
        },
        [0.66, 0.75, 0.65, 1.],
    )?;
    let near = group(&mut d, &mut h, "Foreground · Z -350")?;
    for points in [
        vec![
            [-100., 780.],
            [-30., 570.],
            [35., 680.],
            [78., 592.],
            [95., 735.],
            [180., 780.],
        ],
        vec![
            [830., 800.],
            [900., 650.],
            [920., 725.],
            [1000., 565.],
            [1120., 800.],
        ],
    ] {
        draw(
            &mut d,
            &mut h,
            near,
            "Foreground foliage",
            DrawingShape::Polyline {
                points,
                closed: true,
                smooth: true,
            },
            [0.15, 0.35, 0.33, 1.],
        )?;
    }
    let marker = draw(
        &mut d,
        &mut h,
        near,
        "Camera picking marker",
        DrawingShape::Ellipse {
            from: [905., 605.],
            to: [925., 625.],
        },
        [0.95, 0.72, 0.33, 1.],
    )?;
    let root = d.root.id;
    for (index, node) in [sky, far, mid].into_iter().enumerate() {
        edit(
            &mut d,
            &mut h,
            Edit::ReparentLayer {
                node,
                parent: root,
                index,
            },
        )?;
    }
    let mut settings = d.scene.clone();
    settings.camera.enabled = true;
    for (node, depth) in [(sky, 3000.), (far, 1800.), (mid, 700.), (near, -350.)] {
        settings.planes.insert(
            node,
            DepthPlane {
                depth,
                keep_size: true,
            },
        );
    }
    edit(&mut d, &mut h, SceneEdit::Set(Box::new(settings)))?;
    for (n, p, z, r, distance) in [
        (0, [0., 0.], 1., 0., 1000.),
        (60, [95., -12.], 1.12, 0.025, 950.),
        (119, [-45., 10.], 0.98, -0.02, 1080.),
    ] {
        for (c, v) in [
            (Channel::CameraPosition, AnimValue::Vector(p)),
            (Channel::CameraZoom, AnimValue::Scalar(z)),
            (Channel::CameraRoll, AnimValue::Angle(r)),
            (Channel::CameraDistance, AnimValue::Scalar(distance)),
        ] {
            key(&mut d, &mut h, c, n, v)?;
        }
    }
    key(
        &mut d,
        &mut h,
        Channel::LayerDepth(far),
        0,
        AnimValue::Scalar(1800.),
    )?;
    key(
        &mut d,
        &mut h,
        Channel::LayerDepth(far),
        119,
        AnimValue::Scalar(2200.),
    )?;
    d.validate()?;
    let original = d.clone();
    let source_ids = d.ids.next;
    let mut hashes = Vec::new();
    let mut eval = Vec::new();
    let mut picked = 0;
    for n in [0, 119, 60, 18, 88, 18, 0, 60] {
        let start = Instant::now();
        let f = d.evaluate_frame(FrameTime::frame(n))?;
        eval.push(start.elapsed().as_secs_f64() * 1000.);
        let marker_center =
            f.projection(&d, marker)? * f.root.world_transform(marker)? * Point::new(915., 615.);
        if (0. ..d.width as f64).contains(&marker_center.x)
            && (0. ..d.height as f64).contains(&marker_center.y)
        {
            ensure!(
                crate::picking::hit_frame(&d, &f, marker_center, 0.1)? == Some(marker),
                "Projected picking failed at frame {n}"
            );
            picked += 1;
        }
        let image = render::cpu(
            &render::at_frame(&d, FrameTime::frame(n))?,
            d.width,
            d.height,
            Affine::IDENTITY,
        )?;
        let hash = asset_hash(image.data_as_u8_slice());
        if let Some((_, old)) = hashes.iter().find(|(frame, _)| *frame == n) {
            ensure!(*old == hash, "Camera random seek mismatch at {n}");
        }
        hashes.push((n, hash));
    }
    let sub = d.evaluate_frame(FrameTime::new(121, 2)?)?;
    ensure!(
        sub == d.evaluate_frame(FrameTime::new(121, 2)?)?,
        "Camera subframe mismatch"
    );
    ensure!(
        d == original && d.ids.next == source_ids,
        "Camera evaluation mutated authored state"
    );
    let project = dir.join("m8a-camera.riglab");
    project_io::save(&project, &d)?;
    ensure!(
        project_io::load(&project)?.document == d,
        "Camera package mismatch"
    );
    let recovery = dir.join(format!("m8a-recovery-{}", d.document_id));
    let store = project_io::RecoveryStore::new(&recovery)?;
    store.checkpoint(&d, Some(project.clone()), h.revision())?;
    drop(store);
    let store = project_io::RecoveryStore::new(&recovery)?;
    let c = store.scan()?.candidates.remove(0);
    ensure!(
        project_io::load(&c.path)?.document == d,
        "Camera recovery mismatch"
    );
    let options = sequence::ExportOptions::for_document(&d);
    let dest = dir.join(format!("m8a-sequence-{}", &d.document_id[..8]));
    sequence::export(&d, &dest, &options, &AtomicBool::new(false), |_, _| {})?;
    let check = dir.join("m8a-preview-check.png");
    for n in 0..120 {
        render::save_png(
            &check,
            render::cpu(
                &render::at_frame(&d, FrameTime::frame(n))?,
                d.width,
                d.height,
                Affine::IDENTITY,
            )?,
        )?;
        ensure!(
            std::fs::read(&check)? == std::fs::read(dest.join(format!("frame_{n:06}.png")))?,
            "Camera export differs at {n}"
        );
    }
    std::fs::remove_file(check)?;
    let mut gpu = render::Gpu::new(device.clone(), queue.clone(), d.width, d.height);
    let mut samples = Vec::new();
    for n in [0, 18, 40, 60, 88, 119] {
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
            "Camera CPU/GPU mismatch at {n}: {metrics}"
        );
        render::save_png(&dir.join(format!("m8a-frame-{n}.png")), cpu)?;
        samples.push(json!({"frame":n,"passed":true,"metrics":metrics}));
    }
    let video_dir = dir.join(format!("m8a-video-{}", &d.document_id[..8]));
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
    ensure!(probe.status.success(), "Camera video probe failed");
    let metadata: Value = serde_json::from_slice(&probe.stdout)?;
    let streams = metadata["streams"].as_array().unwrap();
    let v = streams.iter().find(|s| s["codec_type"] == "video").unwrap();
    let a = streams.iter().find(|s| s["codec_type"] == "audio").unwrap();
    ensure!(
        v["nb_read_frames"] == "120"
            && v["r_frame_rate"] == "24/1"
            && a["sample_rate"] == "48000"
            && a["channels"] == 2,
        "Camera video timing mismatch"
    );
    std::fs::copy(video_dir.join("movie.mp4"), dir.join("m8a-preview.mp4"))?;
    ensure!(d == original, "Camera exports mutated source");
    let report = json!({"date":"2026-11-28","stage":"M8A","milestone_m8_complete":false,"project":project,"planes":d.scene.planes.len(),"camera_channels":4,"depth_channel":true,"random_seeks":hashes,"subframes":true,"projected_pick_samples":picked,"source_unchanged":true,"package_and_recovery_round_trip":true,"matching_cpu_png_frames":120,"sequence_directory":dest,"cpu_gpu_samples":samples,"video":metadata,"evaluation":crate::verify::timing(eval),"next":"M8B video references and reviewed motion tracking"});
    std::fs::write(
        dir.join("m8a-report.json"),
        serde_json::to_vec_pretty(&report)?,
    )?;
    Ok(report)
}
