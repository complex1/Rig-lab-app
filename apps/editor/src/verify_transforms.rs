use crate::{color_io, import, render, sequence};
use anyhow::{Result, ensure};
use scene_core::{kurbo::Affine, *};
use serde_json::{Value, json};
use std::{path::Path, sync::atomic::AtomicBool};

pub fn workflow(
    dir: &Path,
    device: &eframe::wgpu::Device,
    queue: &eframe::wgpu::Queue,
) -> Result<Value> {
    std::fs::create_dir_all(dir)?;
    let source=import::DEMO.replace("  <g id=\"character\"",r##"  <rect id="backdrop" width="960" height="720" fill="#e7eee5"/>
  <circle id="sun" cx="765" cy="155" r="65" fill="#efd8a6"/>
  <path id="horizon" d="M0 590Q240 550 480 595T960 580V720H0Z" fill="#c3d6c8"/>
  <g id="character""##).replace("</svg>",r##"  <g id="parcel" data-name="Parcel · transform me" transform="translate(690 490) rotate(-8)">
    <rect id="parcel-box" x="-90" y="-65" width="180" height="130" rx="6" fill="#d6a66a" stroke="#9d7047" stroke-width="3"/>
    <path id="parcel-tape" d="M-12-65H12V65H-12Z" fill="#f3d5a1"/>
    <rect id="parcel-label" x="-70" y="-44" width="48" height="34" rx="3" fill="#fff4db"/>
    <path id="parcel-lines" d="M-62-34H-30M-62-25H-41M40 35H67M54 22V48" fill="none" stroke="#9d7047" stroke-width="3" stroke-linecap="round"/>
  </g>
</svg>"##);
    let mut d = import::parse(&source, "Courier · Transform studio")?;
    d.color_output = ColorOutput {
        profile: OutputProfile::Srgb,
        format: ImageFormat::Png8,
    };
    let mut parcel = 0;
    d.root.visit(0, &mut |n, _| {
        if n.source_id == "parcel" {
            parcel = n.id;
        }
    });
    ensure!(parcel != 0, "Example parcel missing");
    let rest = d.root.clone();
    let geometry = d.geometries.clone();
    let p = d.root.find(parcel).unwrap().transform;
    let mut h = History::default();
    for (frame, delta, rotation, scale) in [
        (0, [0., 0.], 0., 1.),
        (30, [35., -45.], 0.24, 1.18),
        (60, [-10., -60.], -0.18, 0.86),
        (90, [-35., -10.], -0.28, 1.08),
        (119, [0., 0.], 0., 1.),
    ] {
        for (target, value) in [
            (
                Channel::LayerPosition(parcel),
                AnimValue::Vector([p[4] + delta[0], p[5] + delta[1]]),
            ),
            (Channel::LayerRotation(parcel), AnimValue::Angle(rotation)),
            (
                Channel::LayerScale(parcel),
                AnimValue::Vector([scale, scale]),
            ),
        ] {
            h.execute(
                &mut d,
                "Parcel animation",
                Edit::SetAnimationKey {
                    target,
                    frame,
                    value,
                    interpolation: Interpolation::Smooth,
                },
            )?;
        }
    }
    ensure!(
        d.root == rest && d.geometries == geometry,
        "Animation changed rest artwork"
    );
    d.validate()?;
    let project = dir.join("ux2-studio.riglab");
    project_io::save(&project, &d)?;
    ensure!(
        project_io::load(&project)?.document == d,
        "Transform project roundtrip mismatch"
    );
    let recovery_path = dir.join(format!("recovery-{}", uuid::Uuid::new_v4()));
    let recovery = project_io::RecoveryStore::new(&recovery_path)?;
    recovery.checkpoint(&d, Some(project.clone()), h.revision())?;
    drop(recovery);
    let reader = project_io::RecoveryStore::new(&recovery_path)?;
    let recovered = reader.scan()?.candidates.remove(0);
    ensure!(
        project_io::load(&recovered.path)?.document == d,
        "Transform recovery mismatch"
    );
    drop(reader);
    let sequence_dir = dir.join(format!("sequence-{}", uuid::Uuid::new_v4()));
    let options = sequence::ExportOptions::for_document(&d);
    sequence::export(
        &d,
        &sequence_dir,
        &options,
        &AtomicBool::new(false),
        |_, _| {},
    )?;
    let original = d.clone();
    let mut gpu_cases = Vec::new();
    for frame in 0..120 {
        let ops = render::at_frame(&d, FrameTime::frame(frame))?;
        let cpu = render::cpu(&ops, d.width, d.height, Affine::IDENTITY)?;
        ensure!(
            std::fs::read(sequence_dir.join(format!("frame_{frame:06}.png")))?
                == color_io::encode(cpu.clone(), d.color_output)?,
            "Transform preview/export mismatch at {frame}"
        );
        if [0, 24, 40, 60, 90, 119].contains(&frame) {
            let mut gpu = render::Gpu::new(device.clone(), queue.clone(), d.width, d.height);
            gpu.render(&ops, Affine::IDENTITY)?;
            let pixels = gpu.readback()?;
            let metrics =
                crate::verify::comparison(cpu.data_as_u8_slice(), pixels.data_as_u8_slice());
            let passed = metrics["mean_absolute_error_covered_channels"]
                .as_f64()
                .unwrap()
                < 1.
                && metrics["p95_max_channel_error_covered"].as_u64().unwrap() <= 8;
            ensure!(passed, "Transform CPU/GPU mismatch at {frame}");
            gpu_cases.push(json!({"frame":frame,"passed":passed,"metrics":metrics}));
        }
    }
    ensure!(d == original, "Rendering changed authored data");
    let report = json!({"date":"2026-11-28","stage":"UX2 selection and transforms","application_version":env!("CARGO_PKG_VERSION"),"schema":d.version,"package_version":2,"project":project,"selected_svg_id":"parcel","transform_channels":3,"matching_cpu_png_frames":120,"cpu_gpu_samples":gpu_cases,"source_preserved":true,"package_and_recovery_round_trip":true,"sequence_directory":sequence_dir,"milestone_m8_complete":false,"next":"Guided rigging and timeline usability","limits":"Positive animated scale; mirroring is retained in rest transforms. Bone-bound artwork uses Setup or pose controls; animated shear and action/procedural-driven transforms require their dedicated controls."});
    std::fs::write(
        dir.join("ux2-report.json"),
        serde_json::to_vec_pretty(&report)?,
    )?;
    Ok(report)
}
