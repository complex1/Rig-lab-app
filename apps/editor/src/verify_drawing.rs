use crate::{render, sequence};
use anyhow::{Result, ensure};
use kurbo::Affine;
use scene_core::*;
use serde_json::{Value, json};
use std::{path::Path, sync::atomic::AtomicBool};
fn edit(d: &mut Document, h: &mut History, e: ArtEdit) -> Result<()> {
    h.execute(d, "Drawing workflow", e.into())?;
    Ok(())
}
fn group(d: &mut Document, h: &mut History, parent: Id, name: &str) -> Result<Id> {
    let id = d.ids.next;
    h.execute(
        d,
        "Group",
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
    paints: (Option<Paint>, Option<Box<Outline>>, Option<Id>),
) -> Result<Id> {
    let (fill, outline, style) = paints;
    edit(
        d,
        h,
        ArtEdit::Draw {
            parent,
            name: name.into(),
            shape,
            fill,
            outline,
            style,
        },
    )?;
    Ok(d.root.find(parent).unwrap().children()?.last().unwrap().id)
}
fn ink(color: [f32; 4], width: f64) -> Box<Outline> {
    Box::new(Outline {
        paint: Paint::Solid(color),
        width,
        cap: 1,
        join: 1,
        miter_limit: 4.,
        dash: vec![],
        dash_offset: 0.,
    })
}
pub fn workflow(
    directory: &Path,
    device: &eframe::wgpu::Device,
    queue: &eframe::wgpu::Queue,
) -> Result<Value> {
    let mut d = project_io::load(&directory.join("m4-character.riglab"))?.document;
    d.name = "Courier · drawing and compositing".into();
    let mut h = History::default();
    let root = d.root.id;
    edit(
        &mut d,
        &mut h,
        ArtEdit::NewStyle {
            name: "Paper plane · coral ink".into(),
            fill: Some(Paint::Solid([1., 0.56, 0.31, 1.])),
            outline: Some(ink([0.13, 0.37, 0.34, 1.], 2.5)),
        },
    )?;
    let style = *d.artwork.styles.keys().next().unwrap();
    let drawing = d.ids.next;
    edit(
        &mut d,
        &mut h,
        ArtEdit::NewDrawing {
            parent: root,
            name: "Paper plane · drawings".into(),
        },
    )?;
    let mut cells = Vec::new();
    for (frame, x, y) in [
        (0, 115., 210.),
        (12, 175., 180.),
        (24, 235., 155.),
        (36, 195., 225.),
    ] {
        edit(
            &mut d,
            &mut h,
            ArtEdit::NewCell {
                drawing,
                frame,
                copy: None,
            },
        )?;
        let cell = d.artwork.drawings[&drawing]
            .sample(FrameTime::frame(frame))
            .unwrap();
        cells.push(cell);
        draw(
            &mut d,
            &mut h,
            cell,
            "Paper plane",
            DrawingShape::Polyline {
                points: vec![
                    [x, y],
                    [x + 55., y - 20.],
                    [x + 25., y + 35.],
                    [x + 14., y + 4.],
                ],
                closed: true,
                smooth: false,
            },
            (None, None, Some(style)),
        )?;
        draw(
            &mut d,
            &mut h,
            cell,
            "Fold",
            DrawingShape::Polyline {
                points: vec![[x + 14., y + 4.], [x + 55., y - 20.]],
                closed: false,
                smooth: false,
            },
            (None, Some(ink([0.13, 0.37, 0.34, 1.], 2.)), None),
        )?;
        draw(
            &mut d,
            &mut h,
            cell,
            "Pencil motion trail",
            DrawingShape::Polyline {
                points: vec![
                    [x - 65., y + 40.],
                    [x - 48., y + 28.],
                    [x - 35., y + 42.],
                    [x - 22., y + 32.],
                    [x - 16., y + 18.],
                ],
                closed: false,
                smooth: true,
            },
            (None, Some(ink([0.95, 0.5, 0.31, 0.8], 2.)), None),
        )?;
    }
    for (frame, cell) in [
        (48, None),
        (60, Some(cells[0])),
        (72, Some(cells[1])),
        (84, Some(cells[2])),
        (96, Some(cells[3])),
        (108, None),
    ] {
        edit(
            &mut d,
            &mut h,
            ArtEdit::SetExposure {
                drawing,
                frame,
                cell,
            },
        )?;
    }
    // Preserve independent cell identities and linked styles through duplication and undo.
    let before = d.clone();
    edit(
        &mut d,
        &mut h,
        ArtEdit::NewCell {
            drawing,
            frame: 42,
            copy: Some(cells[0]),
        },
    )?;
    h.undo(&mut d)?;
    ensure!(
        d.root == before.root && d.artwork == before.artwork && d.geometries == before.geometries,
        "Cell duplication undo lost source data"
    );
    let panel = group(&mut d, &mut h, root, "Alpha mask · color study")?;
    draw(
        &mut d,
        &mut h,
        panel,
        "Coral rectangle",
        DrawingShape::Rectangle {
            from: [790., 75.],
            to: [915., 205.],
        },
        (Some(Paint::Solid([0.98, 0.55, 0.32, 1.])), None, None),
    )?;
    draw(
        &mut d,
        &mut h,
        panel,
        "Teal ellipse",
        DrawingShape::Ellipse {
            from: [800., 140.],
            to: [930., 245.],
        },
        (Some(Paint::Solid([0.18, 0.53, 0.49, 1.])), None, None),
    )?;
    let mask = draw(
        &mut d,
        &mut h,
        panel,
        "Circle alpha mask",
        DrawingShape::Ellipse {
            from: [785., 85.],
            to: [920., 220.],
        },
        (Some(Paint::Solid([1., 1., 1., 0.85])), None, None),
    )?;
    edit(
        &mut d,
        &mut h,
        ArtEdit::Effect {
            group: panel,
            effect: Some(GroupEffect {
                blend: LayerBlend::Normal,
                mask: Some(AlphaMask {
                    mode: scene_core::MaskMode::Alpha,
                    source: mask,
                    inverted: false,
                }),
            }),
        },
    )?;
    h.execute(
        &mut d,
        "Animated mask",
        Edit::SetAnimationKey {
            target: Channel::LayerPosition(mask),
            frame: 60,
            value: AnimValue::Vector([0., 12.]),
            interpolation: Interpolation::Smooth,
        },
    )?;
    let backdrop = group(&mut d, &mut h, root, "Blend study")?;
    draw(
        &mut d,
        &mut h,
        backdrop,
        "Blue swatch",
        DrawingShape::Rectangle {
            from: [805., 530.],
            to: [910., 605.],
        },
        (Some(Paint::Solid([0.44, 0.75, 0.82, 1.])), None, None),
    )?;
    let multiply = group(&mut d, &mut h, backdrop, "Multiply swatch")?;
    draw(
        &mut d,
        &mut h,
        multiply,
        "Coral over blue",
        DrawingShape::Ellipse {
            from: [830., 510.],
            to: [920., 600.],
        },
        (Some(Paint::Solid([1., 0.62, 0.38, 1.])), None, None),
    )?;
    edit(
        &mut d,
        &mut h,
        ArtEdit::Effect {
            group: multiply,
            effect: Some(GroupEffect {
                blend: LayerBlend::Multiply,
                mask: None,
            }),
        },
    )?;
    let old_style = d.artwork.styles[&style].clone();
    let mut update = old_style.clone();
    update.fill = Some(Paint::Solid([0.9, 0.3, 0.2, 1.]));
    edit(&mut d, &mut h, ArtEdit::UpdateStyle(update))?;
    h.undo(&mut d)?;
    ensure!(
        d.artwork.styles[&style] == old_style,
        "Style update undo failed"
    );
    let path = directory.join("m5-drawing.riglab");
    project_io::save(&path, &d)?;
    let loaded = project_io::load(&path)?.document;
    ensure!(d == loaded, "M5 package did not reopen exactly");
    let recovery_dir = directory.join(format!("m5-recovery-{}", d.document_id));
    let store = project_io::RecoveryStore::new(&recovery_dir)?;
    store.checkpoint(&d, Some(path.clone()), h.revision())?;
    drop(store);
    let scanner = project_io::RecoveryStore::new(&recovery_dir)?;
    let candidate = scanner.scan()?.candidates.remove(0);
    ensure!(
        project_io::load(&candidate.path)?.document == d,
        "M5 recovery changed artwork"
    );
    scanner.discard(&candidate)?;
    let authored = serde_json::to_vec(&d)?;
    let expected = d.evaluate_frame(FrameTime::frame(18))?;
    for frame in [119, 0, 48, 24, 60, 12, 18] {
        d.evaluate_frame(FrameTime::frame(frame))?;
    }
    ensure!(
        expected.root == d.evaluate_frame(FrameTime::new(180, 10)?)?.root,
        "Exposure seeking is not deterministic"
    );
    let onion_ops = render::onion(&d, drawing, 18, 1, 6)?;
    ensure!(!onion_ops.is_empty(), "Onion view is empty");
    let export_dir = directory.join(format!("m5-sequence-{}", &d.document_id[..8]));
    let options = sequence::ExportOptions::for_document(&d);
    let summary = sequence::export(
        &d,
        &export_dir,
        &options,
        &AtomicBool::new(false),
        |_, _| {},
    )?;
    let preview = directory.join("m5-preview-check.png");
    let mut matched = 0;
    for frame in 0..120 {
        let ops = render::at_frame(&d, FrameTime::frame(frame))?;
        render::save_png(
            &preview,
            render::cpu(&ops, d.width, d.height, Affine::IDENTITY)?,
        )?;
        ensure!(
            std::fs::read(&preview)?
                == std::fs::read(export_dir.join(format!("frame_{frame:06}.png")))?,
            "M5 export differs at frame {frame}"
        );
        matched += 1;
    }
    std::fs::remove_file(preview)?;
    let mut samples = Vec::new();
    let mut gpu = render::Gpu::new(device.clone(), queue.clone(), d.width, d.height);
    for frame in [0, 18, 24, 48, 60, 119] {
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
        ensure!(passed, "M5 CPU/GPU mismatch at frame {frame}: {metrics}");
        if frame == 18 {
            render::save_png(&directory.join("m5-frame-18.png"), cpu)?;
        }
        samples.push(json!({"frame":frame,"passed":passed,"metrics":metrics}));
    }
    let mut composite_cases = Vec::new();
    for blend in [
        LayerBlend::Normal,
        LayerBlend::Multiply,
        LayerBlend::Screen,
        LayerBlend::Overlay,
    ] {
        for inverted in [false, true] {
            let mut variant = d.clone();
            let effect = variant.artwork.effects.get_mut(&panel).unwrap();
            effect.blend = blend;
            effect.mask.as_mut().unwrap().inverted = inverted;
            let ops = render::at_frame(&variant, FrameTime::frame(18))?;
            let cpu = render::cpu(&ops, d.width, d.height, Affine::IDENTITY)?;
            gpu.render(&ops, Affine::IDENTITY)?;
            let image = gpu.readback()?;
            let metrics =
                crate::verify::comparison(cpu.data_as_u8_slice(), image.data_as_u8_slice());
            let passed = metrics["mean_absolute_error_covered_channels"]
                .as_f64()
                .unwrap()
                < 1.
                && metrics["p95_max_channel_error_covered"].as_u64().unwrap() <= 8;
            ensure!(
                passed,
                "CPU/GPU effect mismatch: {blend:?}, inverted={inverted}: {metrics}"
            );
            composite_cases.push(json!({"blend":format!("{blend:?}"),"inverted":inverted,"passed":passed,"metrics":metrics}));
        }
    }
    let gpu_dir = directory.join(format!("m5-gpu-sequence-{}", &d.document_id[..8]));
    let mut gpu_options = options.clone();
    gpu_options.start = 17;
    gpu_options.end = 20;
    gpu_options.gpu = true;
    sequence::export(
        &d,
        &gpu_dir,
        &gpu_options,
        &AtomicBool::new(false),
        |_, _| {},
    )?;
    let gpu_preview = directory.join("m5-gpu-preview-check.png");
    let mut gpu_matches = 0;
    for frame in 17..20 {
        gpu.render(
            &render::at_frame(&d, FrameTime::frame(frame))?,
            Affine::IDENTITY,
        )?;
        render::save_png(&gpu_preview, gpu.readback()?)?;
        ensure!(
            std::fs::read(&gpu_preview)?
                == std::fs::read(gpu_dir.join(format!("frame_{frame:06}.png")))?,
            "GPU export differs from preview at frame {frame}"
        );
        gpu_matches += 1;
    }
    std::fs::remove_file(gpu_preview)?;
    ensure!(
        serde_json::to_vec(&d)? == authored,
        "M5 evaluation mutated authored data"
    );
    Ok(
        json!({"sample_package":path,"drawing_layers":d.artwork.drawings.len(),"cells":cells.len(),"exposures":d.artwork.drawings[&drawing].exposures.len(),"styles":d.artwork.styles.len(),"linked_shapes":d.artwork.links.len(),"effect_groups":d.artwork.effects.len(),"cell_duplicate_undo":true,"style_edit_undo":true,"package_and_recovery_round_trip":true,"random_seek_and_subframe_equivalence":true,"authored_data_unchanged":true,"onion_editor_only":true,"cpu_export":{"directory":export_dir,"frames":summary.frames,"elapsed_ms":summary.elapsed_ms,"preview_matching_frames":matched},"cpu_gpu_samples":samples,"compositing_cpu_gpu_cases":composite_cases,"gpu_export_preview_matching_frames":gpu_matches}),
    )
}
