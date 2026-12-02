use crate::{media_jobs, render, sequence};
use anyhow::{Result, ensure};
use kurbo::Affine;
use scene_core::*;
use serde_json::{Value, json};
use std::{path::Path, process::Command, sync::atomic::AtomicBool, time::Instant};
fn run(d: &mut Document, h: &mut History, e: impl Into<Edit>) -> Result<()> {
    h.execute(d, "M7 workflow", e.into())?;
    Ok(())
}
fn draw(
    d: &mut Document,
    h: &mut History,
    parent: Id,
    name: &str,
    shape: DrawingShape,
    color: [f32; 4],
) -> Result<Id> {
    run(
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
fn group(d: &mut Document, h: &mut History, parent: Id, name: &str) -> Result<Id> {
    let id = d.ids.next;
    run(
        d,
        h,
        Edit::NewGroup {
            parent,
            name: name.into(),
        },
    )?;
    Ok(id)
}
fn new(d: &mut Document, h: &mut History, e: NewMotion) -> Result<Id> {
    let id = d.ids.next;
    run(d, h, MotionEdit::New(e))?;
    Ok(id)
}
fn key(
    d: &mut Document,
    h: &mut History,
    target: Channel,
    frame: u32,
    value: AnimValue,
) -> Result<()> {
    let interpolation = if target.is_discrete() {
        Interpolation::Step
    } else {
        Interpolation::Smooth
    };
    run(
        d,
        h,
        Edit::SetAnimationKey {
            target,
            frame,
            value,
            interpolation,
        },
    )
}
fn bone(
    d: &mut Document,
    h: &mut History,
    name: &str,
    head: [f64; 2],
    tip: [f64; 2],
) -> Result<Id> {
    let id = d.ids.next;
    run(
        d,
        h,
        Edit::CreateBone {
            parent: None,
            head,
            tip,
            name: name.into(),
        },
    )?;
    Ok(id)
}
pub fn workflow(
    dir: &Path,
    device: &eframe::wgpu::Device,
    queue: &eframe::wgpu::Queue,
) -> Result<Value> {
    let mut d = project_io::load(&dir.join("m6-media.riglab"))?.document;
    d.document_id = uuid::Uuid::new_v4().to_string();
    d.name = "Courier · procedural motion".into();
    let mut h = History::default();
    let root = d.root.id;
    let hidden: Vec<_> = d.root.children()?.iter().skip(1).map(|n| n.id).collect();
    for node in hidden {
        run(
            &mut d,
            &mut h,
            Edit::SetVisible {
                node,
                visible: false,
            },
        )?;
    }
    let gallery = group(&mut d, &mut h, root, "M7 · motion studies")?;
    let ribbon = draw(
        &mut d,
        &mut h,
        gallery,
        "Curve ribbon",
        DrawingShape::Rectangle {
            from: [640., 90.],
            to: [890., 112.],
        },
        [0.35, 0.79, 0.68, 1.],
    )?;
    let curver = new(&mut d, &mut h, NewMotion::Curver { node: ribbon })?;
    for (n, delta) in [(0, 0.), (30, -55.), (60, 42.), (90, -30.), (119, 0.)] {
        for (i, p) in [(1, [723., 101. + delta]), (2, [807., 101. - delta])] {
            key(
                &mut d,
                &mut h,
                Channel::CurverPoint {
                    id: curver,
                    index: i,
                },
                n,
                AnimValue::Vector(p),
            )?;
        }
    }
    let boil = new(&mut d, &mut h, NewMotion::Boil { node: ribbon })?;
    let mut m = d.motion.clone();
    m.boils.get_mut(&boil).unwrap().amplitude = 0.65;
    run(&mut d, &mut h, MotionEdit::Set(Box::new(m)))?;
    let mut tile = vello_cpu::Pixmap::new(128, 80);
    for y in 0..80usize {
        for x in 0..128usize {
            let c = if !(5..123).contains(&x) || !(5..75).contains(&y) {
                [42, 82, 77, 255]
            } else if (x / 16 + y / 16) % 2 == 0 {
                [246, 172, 92, 255]
            } else {
                [241, 222, 174, 255]
            };
            tile.data_as_u8_slice_mut()[(y * 128 + x) * 4..][..4].copy_from_slice(&c);
        }
    }
    let image_path = dir.join("m7-original-card.png");
    render::save_png(&image_path, tile)?;
    let hash = d.add_png("Original checker card", std::fs::read(&image_path)?)?;
    let image = d.ids.allocate()?;
    d.root
        .find_mut(gallery)
        .unwrap()
        .children_mut()?
        .push(Node {
            id: image,
            source_id: String::new(),
            name: "Perspective card".into(),
            visible: true,
            locked: false,
            transform: Affine::translate((655., 200.)).as_coeffs(),
            content: Content::Image {
                asset: hash,
                width: 128,
                height: 80,
            },
        });
    let quad = new(&mut d, &mut h, NewMotion::Quad { node: image })?;
    for (n, corners) in [
        (0, [[0., 0.], [145., 12.], [120., 88.], [8., 70.]]),
        (60, [[15., 5.], [130., -10.], [150., 65.], [0., 90.]]),
        (119, [[0., 0.], [145., 12.], [120., 88.], [8., 70.]]),
    ] {
        for (i, p) in corners.into_iter().enumerate() {
            key(
                &mut d,
                &mut h,
                Channel::QuadCorner {
                    id: quad,
                    index: i as u8,
                },
                n,
                AnimValue::Vector(p),
            )?;
        }
    }
    let a = draw(
        &mut d,
        &mut h,
        gallery,
        "Crescent source A",
        DrawingShape::Ellipse {
            from: [665., 340.],
            to: [770., 445.],
        },
        [0.96, 0.65, 0.28, 1.],
    )?;
    let b = draw(
        &mut d,
        &mut h,
        gallery,
        "Crescent source B",
        DrawingShape::Ellipse {
            from: [700., 320.],
            to: [790., 410.],
        },
        [0.4, 0.8, 0.7, 1.],
    )?;
    new(
        &mut d,
        &mut h,
        NewMotion::Combination {
            sources: vec![a, b],
            operation: CombineOp::Difference,
        },
    )?;
    let guide = draw(
        &mut d,
        &mut h,
        gallery,
        "Flight guide (unfilled)",
        DrawingShape::Polyline {
            points: vec![[635., 500.], [730., 460.], [825., 535.], [900., 490.]],
            closed: false,
            smooth: true,
        },
        [0., 0., 0., 0.],
    )?;
    let actor = draw(
        &mut d,
        &mut h,
        gallery,
        "Path arrow",
        DrawingShape::Polyline {
            points: vec![[15., 0.], [-9., -8.], [-4., 0.], [-9., 8.]],
            closed: true,
            smooth: false,
        },
        [0.45, 0.79, 0.85, 1.],
    )?;
    let follower = new(
        &mut d,
        &mut h,
        NewMotion::Path {
            node: actor,
            path: guide,
        },
    )?;
    key(
        &mut d,
        &mut h,
        Channel::PathProgress(follower),
        0,
        AnimValue::Scalar(0.),
    )?;
    key(
        &mut d,
        &mut h,
        Channel::PathProgress(follower),
        119,
        AnimValue::Scalar(1.),
    )?;
    let ball = draw(
        &mut d,
        &mut h,
        gallery,
        "Bouncing prop",
        DrawingShape::Ellipse {
            from: [-13., -13.],
            to: [13., 13.],
        },
        [0.97, 0.51, 0.34, 1.],
    )?;
    run(
        &mut d,
        &mut h,
        Edit::SetTransform {
            node: ball,
            transform: Affine::translate((830., 560.)).as_coeffs(),
        },
    )?;
    let body = new(&mut d, &mut h, NewMotion::Body { node: ball })?;
    let mut m = d.motion.clone();
    let c = m.bodies.get_mut(&body).unwrap();
    c.velocity = [12., -150.];
    c.gravity = [0., 240.];
    c.floor = Some(655.);
    c.bounce = 0.8;
    c.radius = 13.;
    run(&mut d, &mut h, MotionEdit::Set(Box::new(m)))?;
    new(&mut d, &mut h, NewMotion::Particles { parent: gallery })?;
    let emitter = *d.motion.emitters.keys().next_back().unwrap();
    let mut m = d.motion.clone();
    let e = m.emitters.get_mut(&emitter).unwrap();
    e.origin = [855., 365.];
    e.rate = 9;
    e.life = 1.7;
    e.spread = [18., 12.];
    e.velocity = [-4., -65.];
    e.gravity = [0., 65.];
    e.wind = [2., 0.];
    e.radius = 3.5;
    e.seed = 20261128;
    run(&mut d, &mut h, MotionEdit::Set(Box::new(m)))?;
    let leaf = draw(
        &mut d,
        &mut h,
        gallery,
        "Dynamic leaf",
        DrawingShape::Polyline {
            points: vec![[65., 425.], [125., 407.], [178., 432.], [120., 446.]],
            closed: true,
            smooth: true,
        },
        [0.25, 0.64, 0.57, 1.],
    )?;
    let spring_bone = bone(&mut d, &mut h, "Leaf spring", [65., 430.], [177., 430.])?;
    run(
        &mut d,
        &mut h,
        Edit::SetSkinBinding {
            node: leaf,
            binding: Some(Binding::Rigid(spring_bone)),
        },
    )?;
    let spring = new(&mut d, &mut h, NewMotion::Dynamics { bone: spring_bone })?;
    for (n, a) in [(0, 0.), (20, -0.5), (50, 0.4), (80, -0.25), (119, 0.)] {
        key(
            &mut d,
            &mut h,
            Channel::BoneAngle(spring_bone),
            n,
            AnimValue::Angle(a),
        )?;
    }
    let rig_group = group(&mut d, &mut h, gallery, "Alternate badge rig")?;
    let front = draw(
        &mut d,
        &mut h,
        rig_group,
        "Front badge",
        DrawingShape::Ellipse {
            from: [75., 560.],
            to: [160., 615.],
        },
        [0.95, 0.71, 0.36, 1.],
    )?;
    let side = draw(
        &mut d,
        &mut h,
        rig_group,
        "Profile badge",
        DrawingShape::Rectangle {
            from: [95., 558.],
            to: [140., 618.],
        },
        [0.46, 0.75, 0.81, 1.],
    )?;
    let badge_bone = bone(
        &mut d,
        &mut h,
        "Badge variant bone",
        [115., 590.],
        [155., 590.],
    )?;
    for node in [front, side] {
        run(
            &mut d,
            &mut h,
            Edit::SetSkinBinding {
                node,
                binding: Some(Binding::Rigid(badge_bone)),
            },
        )?;
    }
    let rig = new(
        &mut d,
        &mut h,
        NewMotion::Rig {
            group: rig_group,
            child: front,
            pose: Some([(badge_bone, -0.12)].into()),
        },
    )?;
    new(
        &mut d,
        &mut h,
        NewMotion::Variant {
            rig,
            child: side,
            pose: Some([(badge_bone, 0.28)].into()),
        },
    )?;
    for (n, child) in [(0, front), (40, side), (88, front)] {
        key(
            &mut d,
            &mut h,
            Channel::RigVariant(rig),
            n,
            AnimValue::Choice(Some(child)),
        )?;
    }
    d.validate()?;
    let original = d.clone();
    let ids = d.ids.next;
    let mut seek = Vec::new();
    let mut times = Vec::new();
    for n in [0, 119, 18, 60, 4, 18, 119, 30] {
        let begin = Instant::now();
        let f = d.evaluate_frame(FrameTime::frame(n))?;
        times.push(begin.elapsed().as_secs_f64() * 1000.);
        let image = render::cpu(
            &render::evaluate_evaluated(&d, &f, d.pose, false)?,
            d.width,
            d.height,
            Affine::IDENTITY,
        )?;
        let hash = asset_hash(image.data_as_u8_slice());
        if let Some((_, old)) = seek.iter().find(|(frame, _)| *frame == n) {
            ensure!(*old == hash, "Random seek changed frame {n}");
        }
        seek.push((n, hash));
    }
    let sub = d.evaluate_frame(FrameTime::new(37, 2)?)?;
    ensure!(
        sub == d.evaluate_frame(FrameTime::new(37, 2)?)?,
        "Subframe replay mismatch"
    );
    ensure!(
        d == original && d.ids.next == ids,
        "Evaluator mutated source"
    );
    let path = dir.join("m7-motion.riglab");
    project_io::save(&path, &d)?;
    ensure!(
        project_io::load(&path)?.document == d,
        "M7 package roundtrip changed controls"
    );
    let recovery = dir.join(format!("m7-recovery-{}", d.document_id));
    let store = project_io::RecoveryStore::new(&recovery)?;
    store.checkpoint(&d, Some(path.clone()), h.revision())?;
    drop(store);
    let store = project_io::RecoveryStore::new(&recovery)?;
    let candidate = store.scan()?.candidates.remove(0);
    ensure!(
        project_io::load(&candidate.path)?.document == d,
        "M7 recovery mismatch"
    );
    let mut baked = Vec::new();
    for (kind, id) in [
        (MotionKind::Dynamics, spring),
        (MotionKind::Body, body),
        (MotionKind::Path, follower),
        (MotionKind::Boil, boil),
        (MotionKind::Particles, emitter),
    ] {
        let mut copy = d.clone();
        let mut history = History::default();
        run(
            &mut copy,
            &mut history,
            MotionEdit::Bake {
                kind,
                id,
                start: 0,
                end: 24,
            },
        )?;
        for n in [0, 6, 18, 23] {
            let a = render::cpu(
                &render::at_frame(&d, FrameTime::frame(n))?,
                d.width,
                d.height,
                Affine::IDENTITY,
            )?;
            let b = render::cpu(
                &render::at_frame(&copy, FrameTime::frame(n))?,
                copy.width,
                copy.height,
                Affine::IDENTITY,
            )?;
            let metrics = crate::verify::comparison(a.data_as_u8_slice(), b.data_as_u8_slice());
            ensure!(
                metrics["mean_absolute_error_covered_channels"]
                    .as_f64()
                    .unwrap()
                    < 0.15,
                "Bake mismatch {kind:?} at {n}: {metrics}"
            );
        }
        history.undo(&mut copy)?;
        copy.ids.next = ids;
        ensure!(copy == d, "Bake undo changed authored data");
        baked.push(format!("{kind:?}"));
    }
    let options = sequence::ExportOptions::for_document(&d);
    let sequence = dir.join(format!("m7-sequence-{}", &d.document_id[..8]));
    sequence::export(&d, &sequence, &options, &AtomicBool::new(false), |_, _| {})?;
    let temp = dir.join("m7-preview-check.png");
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
            std::fs::read(&temp)? == std::fs::read(sequence.join(format!("frame_{n:06}.png")))?,
            "M7 preview/export mismatch {n}"
        );
    }
    std::fs::remove_file(temp)?;
    let mut gpu = render::Gpu::new(device.clone(), queue.clone(), d.width, d.height);
    let mut comparisons = Vec::new();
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
            "M7 CPU/GPU mismatch {n}: {metrics}"
        );
        render::save_png(&dir.join(format!("m7-frame-{n}.png")), cpu)?;
        comparisons.push(json!({"frame":n,"metrics":metrics,"passed":true}));
    }
    let video = dir.join(format!("m7-video-{}", &d.document_id[..8]));
    media_jobs::video(&d, &video, &options, &AtomicBool::new(false), |_| {})?;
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
        .arg(video.join("movie.mp4"))
        .output()?;
    ensure!(probe.status.success(), "M7 ffprobe failed");
    let metadata: Value = serde_json::from_slice(&probe.stdout)?;
    let streams = metadata["streams"].as_array().unwrap();
    let v = streams.iter().find(|s| s["codec_type"] == "video").unwrap();
    let a = streams.iter().find(|s| s["codec_type"] == "audio").unwrap();
    ensure!(
        v["nb_read_frames"] == "120"
            && v["r_frame_rate"] == "24/1"
            && a["sample_rate"] == "48000"
            && a["channels"] == 2,
        "M7 encoded timing mismatch"
    );
    std::fs::copy(video.join("movie.mp4"), dir.join("m7-preview.mp4"))?;
    std::fs::write(
        video.join("probe.json"),
        serde_json::to_vec_pretty(&metadata)?,
    )?;
    ensure!(d == original, "Export modified source");
    let report = json!({"date":"2026-11-28","stage":"M7","sample_project":path,"all_nine_control_families":true,"random_seeks":seek,"subframes_deterministic":true,"source_unchanged":true,"package_and_recovery_round_trip":true,"bake_and_undo":baked,"matching_cpu_png_frames":120,"sequence_directory":sequence,"cpu_gpu":comparisons,"preview_video":dir.join("m7-preview.mp4"),"video_streams":metadata,"evaluation":crate::verify::timing(times),"limits":"Small fixture; simulation is fixed 120 Hz, point-mass floor physics and circle particles. Physical input and AV sync remain manual."});
    std::fs::write(
        dir.join("m7-report.json"),
        serde_json::to_vec_pretty(&report)?,
    )?;
    Ok(report)
}
