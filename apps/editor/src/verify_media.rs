use crate::{
    media_jobs::{self, OutputKind, SnapshotJob},
    render, sequence,
};
use anyhow::{Result, ensure};
use kurbo::Affine;
use scene_core::*;
use serde_json::{Value, json};
use std::{path::Path, process::Command, sync::atomic::AtomicBool};
pub fn workflow(
    dir: &Path,
    device: &eframe::wgpu::Device,
    queue: &eframe::wgpu::Queue,
) -> Result<Value> {
    let mut d = project_io::load(&dir.join("m5-drawing.riglab"))?.document;
    d.name = "Courier · production media".into();
    let mut h = History::default();
    let rate = 48000;
    let samples: Vec<i16> = (0..rate * 5)
        .map(|i| {
            let t = i as f64 / rate as f64;
            let local = (t * 2.).fract();
            let envelope = if local < 0.25 {
                (local * 4. * std::f64::consts::PI).sin().max(0.)
            } else {
                0.
            };
            (0.22 * envelope * (t * std::f64::consts::TAU * 220.).sin() * 32767.) as i16
        })
        .collect();
    let wave = pcm16_wav(&samples, rate, 1)?;
    h.execute(
        &mut d,
        "Import timing reference",
        MediaEdit::ImportAudio {
            name: "Original synthesized timing reference".into(),
            bytes: wave,
            start: 0,
        }
        .into(),
    )?;
    let clip = *d.media.clips.keys().next().unwrap();
    let group = *d.controls.switches.keys().next().unwrap();
    let children = d.root.find(group).unwrap().children()?;
    let open = children[0].id;
    let closed = children[1].id;
    h.execute(
        &mut d,
        "Draft mouth timing",
        MediaEdit::DraftLip {
            clip,
            group,
            open,
            closed,
            threshold: 0.045,
            step: 2,
        }
        .into(),
    )?;
    let mut c = d.media.clips[&clip].clone();
    c.gain = 0.7;
    h.execute(&mut d, "Reference level", MediaEdit::UpdateClip(c).into())?;
    let mut prop = crate::psd::parse(
        include_bytes!("../../../fixtures/media/layered-prop-rle.psd"),
        "Layered PSD prop",
    )?;
    prop.root.transform = [1., 0., 0., 1., 620., 250.];
    let root = d.root.id;
    h.execute(
        &mut d,
        "Layered prop",
        MediaEdit::InsertArtwork {
            parent: root,
            source: Box::new(prop),
        }
        .into(),
    )?;
    let imported = d.root.children()?.last().unwrap().id;
    let fragment = d.artwork_fragment(imported)?;
    project_io::save(&dir.join("m6-library-prop.riglab"), &fragment)?;
    let before = d.root.clone();
    h.execute(
        &mut d,
        "Reuse library artwork",
        MediaEdit::InsertArtwork {
            parent: root,
            source: Box::new(fragment),
        }
        .into(),
    )?;
    h.undo(&mut d)?;
    ensure!(d.root == before, "Library insertion undo lost artwork");
    let before = d.media.clone();
    h.execute(&mut d, "Remove audio", MediaEdit::DeleteClip(clip).into())?;
    h.undo(&mut d)?;
    ensure!(
        d.media == before,
        "Audio deletion undo lost cues or source bytes"
    );
    let path = dir.join("m6-media.riglab");
    project_io::save(&path, &d)?;
    ensure!(
        project_io::load(&path)?.document == d,
        "M6 package changed data on reopen"
    );
    let recovery_dir = dir.join(format!("m6-recovery-{}", d.document_id));
    let store = project_io::RecoveryStore::new(&recovery_dir)?;
    store.checkpoint(&d, Some(path.clone()), h.revision())?;
    drop(store);
    let scanner = project_io::RecoveryStore::new(&recovery_dir)?;
    let candidate = scanner.scan()?.candidates.remove(0);
    ensure!(
        project_io::load(&candidate.path)?.document == d,
        "Audio recovery failed"
    );
    scanner.discard(&candidate)?;
    let authored = serde_json::to_vec(&d)?;
    let expected = d.evaluate_frame(FrameTime::frame(18))?;
    for frame in [119, 0, 30, 60, 18, 7, 90] {
        d.evaluate_frame(FrameTime::frame(frame))?;
    }
    ensure!(
        d.evaluate_frame(FrameTime::new(180, 10)?)?.root == expected.root,
        "Mouth cues depend on seek order"
    );
    let mix = d.media.mix(&d.animation.shot, 0, 120)?;
    let info = wav_info(&mix)?;
    ensure!(
        info.frames == 240000 && info.rate == 48000 && info.channels == 2,
        "Mixed audio duration or format mismatch"
    );
    std::fs::write(dir.join("m6-mix.wav"), mix)?;
    let options = sequence::ExportOptions::for_document(&d);
    let output = dir.join(format!("m6-sequence-{}", &d.document_id[..8]));
    let summary = sequence::export(&d, &output, &options, &AtomicBool::new(false), |_, _| {})?;
    let temp = dir.join("m6-preview-check.png");
    let mut matched = 0;
    for frame in 0..120 {
        let image = render::cpu(
            &render::at_frame(&d, FrameTime::frame(frame))?,
            d.width,
            d.height,
            Affine::IDENTITY,
        )?;
        render::save_png(&temp, image)?;
        ensure!(
            std::fs::read(&temp)? == std::fs::read(output.join(format!("frame_{frame:06}.png")))?,
            "M6 PNG export differs at frame {frame}"
        );
        matched += 1;
    }
    std::fs::remove_file(temp)?;
    let mut gpu = render::Gpu::new(device.clone(), queue.clone(), d.width, d.height);
    let mut pixels = Vec::new();
    for frame in [0, 6, 18, 24, 60, 119] {
        let ops = render::at_frame(&d, FrameTime::frame(frame))?;
        let cpu = render::cpu(&ops, d.width, d.height, Affine::IDENTITY)?;
        gpu.render(&ops, Affine::IDENTITY)?;
        let image = gpu.readback()?;
        let metrics = crate::verify::comparison(cpu.data_as_u8_slice(), image.data_as_u8_slice());
        let passed = metrics["mean_absolute_error_covered_channels"]
            .as_f64()
            .unwrap()
            < 1.
            && metrics["p95_max_channel_error_covered"].as_u64().unwrap() <= 8;
        ensure!(passed, "M6 CPU/GPU mismatch");
        if frame == 18 {
            render::save_png(&dir.join("m6-frame-18.png"), cpu)?;
        }
        pixels.push(json!({"frame":frame,"passed":passed,"metrics":metrics}));
    }
    let video_dir = dir.join(format!("m6-video-{}", &d.document_id[..8]));
    media_jobs::video(&d, &video_dir, &options, &AtomicBool::new(false), |_| {})?;
    let probe = if Path::new("/opt/homebrew/bin/ffprobe").exists() {
        "/opt/homebrew/bin/ffprobe"
    } else {
        "ffprobe"
    };
    let result = Command::new(probe)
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
    ensure!(result.status.success(), "Video probe failed");
    let metadata: Value = serde_json::from_slice(&result.stdout)?;
    let streams = metadata["streams"].as_array().unwrap();
    let video = streams.iter().find(|s| s["codec_type"] == "video").unwrap();
    let audio = streams.iter().find(|s| s["codec_type"] == "audio").unwrap();
    ensure!(
        video["nb_read_frames"] == "120"
            && video["r_frame_rate"] == "24/1"
            && video["width"] == d.width
            && video["height"] == d.height,
        "Encoded video timing or size mismatch: {video}"
    );
    ensure!(
        audio["sample_rate"] == "48000" && audio["channels"] == 2 && audio["codec_name"] == "aac",
        "Encoded audio stream mismatch"
    );
    let duration = metadata["format"]["duration"]
        .as_str()
        .unwrap()
        .parse::<f64>()?;
    ensure!((duration - 5.).abs() < 0.1, "MP4 duration mismatch");
    std::fs::write(
        video_dir.join("probe.json"),
        serde_json::to_vec_pretty(&metadata)?,
    )?;
    let mut short = options.clone();
    short.start = 17;
    short.end = 20;
    short.width = 480;
    short.height = 360;
    let jobs = vec![
        SnapshotJob {
            name: "M6 PNG detail".into(),
            document: d.clone(),
            options: short.clone(),
            kind: OutputKind::Png,
        },
        SnapshotJob {
            name: "M6 MP4 detail".into(),
            document: d.clone(),
            options: short,
            kind: OutputKind::Mp4,
        },
    ];
    let batch_dir = dir.join(format!("m6-batch-{}", &d.document_id[..8]));
    let batch = media_jobs::batch(&jobs, &batch_dir, &AtomicBool::new(false), |_| {})?;
    ensure!(
        batch["jobs"]
            .as_array()
            .unwrap()
            .iter()
            .all(|j| j["success"] == true),
        "M6 batch failed: {batch}"
    );
    let batch_file = media_jobs::BatchFile {
        jobs: vec![
            media_jobs::BatchInput {
                color: None,
                project: "m6-media.riglab".into(),
                kind: OutputKind::Png,
                range: Some([17, 20]),
                size: Some([480, 360]),
                gpu: false,
            },
            media_jobs::BatchInput {
                color: None,
                project: "m6-media.riglab".into(),
                kind: OutputKind::Mp4,
                range: Some([30, 54]),
                size: Some([480, 360]),
                gpu: false,
            },
        ],
    };
    std::fs::write(
        dir.join("m6-batch.json"),
        serde_json::to_vec_pretty(&batch_file)?,
    )?;
    ensure!(
        serde_json::to_vec(&d)? == authored,
        "Media evaluation mutated authored data"
    );
    Ok(
        json!({"sample_package":path,"audio_sources":d.media.audio.len(),"audio_clips":d.media.clips.len(),"mouth_cues":d.media.cues.len(),"sample_rate":48000,"mixed_audio_frames":240000,"psd_layers":2,"library_insert_undo":true,"audio_delete_undo":true,"package_and_recovery_round_trip":true,"random_seek_and_subframe_equivalence":true,"authored_data_unchanged":true,"cpu_export":{"directory":output,"frames":summary.frames,"preview_matching_frames":matched,"elapsed_ms":summary.elapsed_ms},"cpu_gpu_samples":pixels,"video":{"directory":video_dir,"frames":120,"fps":[24,1],"duration_seconds":duration,"audio_codec":"aac","video_codec":video["codec_name"]},"batch_directory":batch_dir,"batch_jobs_passed":2}),
    )
}
