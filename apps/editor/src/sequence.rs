use crate::render;
use anyhow::{Context, Result, ensure};
use kurbo::{Affine, Rect, Shape};
use scene_core::*;
use serde::{Deserialize, Serialize};
use std::{
    path::{Path, PathBuf},
    sync::atomic::{AtomicBool, Ordering},
    time::Instant,
};

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ExportOptions {
    pub start: u32,
    pub end: u32,
    pub width: u16,
    pub height: u16,
    pub opaque: bool,
    pub gpu: bool,
    pub color: ColorOutput,
}
#[derive(Clone, Debug, Serialize)]
pub struct ExportSummary {
    pub directory: PathBuf,
    pub frames: u32,
    pub elapsed_ms: u128,
}
impl ExportOptions {
    pub fn for_document(doc: &Document) -> Self {
        Self {
            start: doc.animation.shot.start,
            end: doc.animation.shot.end,
            width: doc.width,
            height: doc.height,
            opaque: false,
            gpu: false,
            color: doc.color_output,
        }
    }
    pub fn validate(&self) -> Result<()> {
        ensure!(
            self.start < self.end && self.end <= MAX_FRAME && self.end - self.start <= 10000,
            "Export needs 1–10,000 frames in a [In, Out) range"
        );
        ensure!(
            self.width > 0 && self.height > 0 && self.width <= 4096 && self.height <= 4096,
            "Export dimensions must be 1–4096 pixels"
        );
        Ok(())
    }
    pub fn view(&self, doc: &Document) -> Affine {
        let scale =
            (self.width as f64 / doc.width as f64).min(self.height as f64 / doc.height as f64);
        Affine::translate((
            (self.width as f64 - doc.width as f64 * scale) / 2.,
            (self.height as f64 - doc.height as f64 * scale) / 2.,
        )) * Affine::scale(scale)
    }
}
pub fn operations(doc: &Document, frame: u32, options: &ExportOptions) -> Result<Vec<render::Op>> {
    let mut ops = render::at_frame(doc, FrameTime::frame(frame))?;
    if options.opaque {
        ops.insert(
            0,
            render::Op::Fill {
                path: Rect::new(0., 0., options.width as f64, options.height as f64).to_path(0.1),
                transform: options.view(doc).inverse(),
                paint: vello_cpu::peniko::Brush::Solid(vello_cpu::color::AlphaColor::<
                    vello_cpu::color::Srgb,
                >::new([1., 1., 1., 1.])),
                paint_transform: Affine::IDENTITY,
                even_odd: false,
            },
        );
    }
    Ok(ops)
}
pub fn export(
    doc: &Document,
    destination: &Path,
    options: &ExportOptions,
    cancel: &AtomicBool,
    mut progress: impl FnMut(u32, u32),
) -> Result<ExportSummary> {
    options.validate()?;
    doc.validate()?;
    ensure!(!cancel.load(Ordering::Relaxed), "Export cancelled");
    std::fs::create_dir(destination)
        .with_context(|| format!("Export folder must be new: {}", destination.display()))?;
    struct Cleanup {
        dir: PathBuf,
        files: Vec<PathBuf>,
        complete: bool,
    }
    impl Drop for Cleanup {
        fn drop(&mut self) {
            if !self.complete {
                for file in &self.files {
                    let _ = std::fs::remove_file(file);
                }
                let _ = std::fs::remove_dir(&self.dir);
            }
        }
    }
    let mut cleanup = Cleanup {
        dir: destination.into(),
        files: Vec::new(),
        complete: false,
    };
    let start = Instant::now();
    let mut gpu = if options.gpu {
        let (device, queue, _) = pollster::block_on(render::headless_device())?;
        Some(render::Gpu::new(
            device,
            queue,
            options.width,
            options.height,
        ))
    } else {
        None
    };
    let total = options.end - options.start;
    for (index, frame) in (options.start..options.end).enumerate() {
        ensure!(!cancel.load(Ordering::Relaxed), "Export cancelled");
        let ops = operations(doc, frame, options)
            .with_context(|| format!("Could not evaluate export frame {frame}"))?;
        let image = if let Some(gpu) = &mut gpu {
            gpu.render(&ops, options.view(doc))?;
            gpu.readback()?
        } else {
            render::cpu(&ops, options.width, options.height, options.view(doc))?
        };
        let path = destination.join(format!(
            "frame_{frame:06}.{}",
            options.color.format.extension()
        ));
        // The job owns a newly created directory. Track its files so cancellation removes only this job's output.
        let _ = std::fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&path)?;
        cleanup.files.push(path.clone());
        crate::color_io::save(&path, image, options.color)?;
        ensure!(!cancel.load(Ordering::Relaxed), "Export cancelled");
        progress(index as u32 + 1, total);
    }
    ensure!(!cancel.load(Ordering::Relaxed), "Export cancelled");
    let manifest = destination.join("sequence.json");
    cleanup.files.push(manifest.clone());
    let metadata = serde_json::json!({"format":if options.color.format == ImageFormat::Exr32 {"rig-lab-exr-sequence"}else{"rig-lab-png-sequence"},"color_output":options.color,"working_space":"8-bit encoded sRGB SDR","encoding":if options.color.format == ImageFormat::Exr32 {"linear associated RGBA"}else{"encoded straight RGBA"},"document_id":doc.document_id,"shot_name":doc.name,"range":{"in":options.start,"out_exclusive":options.end},"frame_count":total,"fps":{"numerator":doc.animation.shot.fps_num,"denominator":doc.animation.shot.fps_den},"width":options.width,"height":options.height,"alpha":!options.opaque,"renderer":if options.gpu {"gpu"} else {"cpu"},"filename_pattern":format!("frame_%06d.{}",options.color.format.extension())});
    std::fs::write(manifest, serde_json::to_vec_pretty(&metadata)?)?;
    cleanup.complete = true;
    Ok(ExportSummary {
        directory: destination.into(),
        frames: total,
        elapsed_ms: start.elapsed().as_millis(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn exr_sequence_metadata_and_cancellation_follow_the_selected_format() {
        let temp = Temp::new();
        let doc = crate::import::parse(crate::import::DEMO, "EXR").unwrap();
        let mut options = ExportOptions::for_document(&doc);
        options.end = 3;
        options.width = 32;
        options.height = 24;
        options.color = ColorOutput {
            profile: OutputProfile::DisplayP3,
            format: ImageFormat::Exr32,
        };
        let cancel = AtomicBool::new(false);
        let failed = temp.0.join("cancelled-exr");
        assert!(
            export(&doc, &failed, &options, &cancel, |done, _| if done == 1 {
                cancel.store(true, Ordering::Relaxed)
            })
            .is_err()
        );
        assert!(!failed.exists());
        let out = temp.0.join("exr");
        export(&doc, &out, &options, &AtomicBool::new(false), |_, _| {}).unwrap();
        assert!(out.join("frame_000002.exr").is_file());
        assert!(!out.join("frame_000000.png").exists());
        let metadata: serde_json::Value =
            serde_json::from_slice(&std::fs::read(out.join("sequence.json")).unwrap()).unwrap();
        assert_eq!(metadata["color_output"]["profile"], "DisplayP3");
        assert_eq!(metadata["color_output"]["format"], "Exr32");
        assert_eq!(metadata["encoding"], "linear associated RGBA");
    }
    struct Temp(PathBuf);
    impl Temp {
        fn new() -> Self {
            let path = std::env::temp_dir().join(format!(
                "rig-lab-export-tests-{}",
                scene_core::asset_hash(
                    format!(
                        "{:?}-{:?}",
                        std::time::SystemTime::now(),
                        std::thread::current().id()
                    )
                    .as_bytes()
                )
            ));
            std::fs::create_dir(&path).unwrap();
            Self(path)
        }
    }
    impl Drop for Temp {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }
    #[test]
    fn exported_frames_match_preview_bytes_at_each_sample_and_range_boundary() {
        let temp = Temp::new();
        let doc = crate::import::parse(crate::import::DEMO, "Export").unwrap();
        let out = temp.0.join("sequence");
        let mut options = ExportOptions::for_document(&doc);
        options.start = 3;
        options.end = 8;
        options.width = 160;
        options.height = 120;
        let mut progress_values = Vec::new();
        let summary = export(
            &doc,
            &out,
            &options,
            &AtomicBool::new(false),
            |done, total| progress_values.push((done, total)),
        )
        .unwrap();
        assert_eq!(summary.frames, 5);
        assert_eq!(progress_values.last(), Some(&(5, 5)));
        for frame in 3..8 {
            let ops = render::at_frame(&doc, FrameTime::frame(frame)).unwrap();
            let image = render::cpu(&ops, 160, 120, options.view(&doc)).unwrap();
            assert_eq!(
                std::fs::read(out.join(format!(
                    "frame_{frame:06}.{}",
                    options.color.format.extension()
                )))
                .unwrap(),
                image.into_png().unwrap()
            );
        }
        assert!(!out.join("frame_000008.png").exists());
        let metadata: serde_json::Value =
            serde_json::from_slice(&std::fs::read(out.join("sequence.json")).unwrap()).unwrap();
        assert_eq!(metadata["frame_count"], 5);
        assert_eq!(metadata["fps"]["numerator"], 24);
    }
    #[test]
    fn cancellation_cleans_only_its_new_output_and_existing_folders_are_preserved() {
        let temp = Temp::new();
        let doc = crate::import::parse(crate::import::DEMO, "Cancel").unwrap();
        let options = ExportOptions {
            start: 0,
            end: 8,
            width: 80,
            height: 60,
            opaque: false,
            gpu: false,
            color: scene_core::ColorOutput::default(),
        };
        let cancel = AtomicBool::new(false);
        let out = temp.0.join("cancelled");
        assert!(
            export(&doc, &out, &options, &cancel, |done, _| if done == 2 {
                cancel.store(true, Ordering::Relaxed)
            })
            .is_err()
        );
        assert!(!out.exists());
        let existing = temp.0.join("existing");
        std::fs::create_dir(&existing).unwrap();
        std::fs::write(existing.join("keep.txt"), "original").unwrap();
        assert!(
            export(
                &doc,
                &existing,
                &options,
                &AtomicBool::new(false),
                |_, _| {}
            )
            .is_err()
        );
        assert_eq!(
            std::fs::read_to_string(existing.join("keep.txt")).unwrap(),
            "original"
        );
    }
    #[test]
    fn opaque_and_transparent_letterboxing_preserve_dimensions_and_alpha() {
        let doc = crate::import::parse(crate::import::DEMO, "Alpha").unwrap();
        let mut options = ExportOptions {
            start: 0,
            end: 1,
            width: 240,
            height: 120,
            opaque: false,
            gpu: false,
            color: scene_core::ColorOutput::default(),
        };
        let image = render::cpu(
            &operations(&doc, 0, &options).unwrap(),
            240,
            120,
            options.view(&doc),
        )
        .unwrap();
        assert_eq!(image.data_as_u8_slice()[3], 0);
        options.opaque = true;
        let image = render::cpu(
            &operations(&doc, 0, &options).unwrap(),
            240,
            120,
            options.view(&doc),
        )
        .unwrap();
        assert!(
            image
                .data_as_u8_slice()
                .chunks_exact(4)
                .all(|p| p[3] == 255)
        );
        assert_eq!(&image.data_as_u8_slice()[..4], &[255, 255, 255, 255]);
    }
    #[test]
    fn invalid_and_pre_cancelled_exports_create_no_output() {
        let temp = Temp::new();
        let doc = crate::import::parse(crate::import::DEMO, "Invalid").unwrap();
        let out = temp.0.join("invalid");
        let mut options = ExportOptions::for_document(&doc);
        options.end = options.start;
        assert!(export(&doc, &out, &options, &AtomicBool::new(false), |_, _| {}).is_err());
        assert!(!out.exists());
        options.end = 10;
        assert!(export(&doc, &out, &options, &AtomicBool::new(true), |_, _| {}).is_err());
        assert!(!out.exists());
    }
    #[test]
    fn an_intermediate_mesh_fold_cleans_a_failed_export() {
        let temp = Temp::new();
        let mut doc=crate::import::parse(r#"<svg xmlns="http://www.w3.org/2000/svg" width="160" height="120"><path id="shape" d="M0 0H80V80H0Z" fill="red"/></svg>"#,"Fold").unwrap();
        let mut node = 0;
        doc.root.visit(0, &mut |n, _| {
            if n.source_id == "shape" {
                node = n.id
            }
        });
        let mut history = History::default();
        history
            .execute(
                &mut doc,
                "Cage",
                Edit::NewControl(NewControl::Mesh {
                    node,
                    columns: 3,
                    rows: 3,
                }),
            )
            .unwrap();
        let mesh = *doc.controls.meshes.keys().next().unwrap();
        let vertex = *doc.controls.meshes[&mesh].vertices.keys().nth(4).unwrap();
        for (frame, offset) in [(0, [0., 0.]), (10, [20., 0.])] {
            history
                .execute(
                    &mut doc,
                    "Key",
                    Edit::SetAnimationKey {
                        target: Channel::MeshVertex { mesh, vertex },
                        frame,
                        value: AnimValue::Vector(offset),
                        interpolation: Interpolation::Bezier(CurveEase {
                            first: [0.2, 4.],
                            second: [0.8, 4.],
                        }),
                    },
                )
                .unwrap();
        }
        assert!(doc.evaluate_frame(FrameTime::frame(5)).is_err());
        let output = temp.0.join("failed");
        let options = ExportOptions {
            start: 0,
            end: 11,
            width: 160,
            height: 120,
            opaque: false,
            gpu: false,
            color: scene_core::ColorOutput::default(),
        };
        assert!(export(&doc, &output, &options, &AtomicBool::new(false), |_, _| {}).is_err());
        assert!(!output.exists());
    }
    #[test]
    fn camera_near_limit_from_easing_cleans_partial_export() {
        let temp = Temp::new();
        let mut doc = crate::import::parse(crate::import::DEMO, "Camera limit").unwrap();
        let node = doc.root.children().unwrap()[0].id;
        let mut settings = doc.scene.clone();
        settings.camera.enabled = true;
        settings.planes.insert(
            node,
            DepthPlane {
                depth: -800.,
                keep_size: true,
            },
        );
        let mut history = History::default();
        history
            .execute(&mut doc, "Scene", SceneEdit::Set(Box::new(settings)).into())
            .unwrap();
        for (frame, value, interpolation) in [
            (
                0,
                1000.,
                Interpolation::Bezier(CurveEase {
                    first: [0.2, 4.],
                    second: [0.8, 4.],
                }),
            ),
            (20, 900., Interpolation::Linear),
        ] {
            history
                .execute(
                    &mut doc,
                    "Dolly",
                    Edit::SetAnimationKey {
                        target: Channel::CameraDistance,
                        frame,
                        value: AnimValue::Scalar(value),
                        interpolation,
                    },
                )
                .unwrap();
        }
        assert!(doc.evaluate_frame(FrameTime::frame(10)).is_err());
        let source = doc.clone();
        let mut options = ExportOptions::for_document(&doc);
        options.end = 21;
        options.width = 80;
        options.height = 60;
        let out = temp.0.join("camera-failed");
        assert!(export(&doc, &out, &options, &AtomicBool::new(false), |_, _| {}).is_err());
        assert!(!out.exists());
        assert_eq!(doc, source);
    }
}
