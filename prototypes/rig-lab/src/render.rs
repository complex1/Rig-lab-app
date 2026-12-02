use crate::model::{Content, Document, Node, Outline, Paint, Pose, point};
use anyhow::{Context, Result};
use eframe::wgpu;
use std::{io::Cursor, path::Path, sync::Arc};
use vello_cpu::{
    Image, ImageSource, PaintType, Pixmap,
    color::{AlphaColor, ColorSpaceTag, Srgb},
    kurbo::{Affine, BezPath, Cap, Join, Rect, Shape, Stroke},
    peniko::{Brush, ColorStop, Extend, Fill, Gradient},
};

#[derive(Clone)]
pub enum Op {
    Push {
        opacity: f32,
        clip: Option<BezPath>,
    },
    Pop,
    Fill {
        path: BezPath,
        transform: Affine,
        paint: PaintType,
        paint_transform: Affine,
        even_odd: bool,
    },
    Stroke {
        path: BezPath,
        transform: Affine,
        paint: PaintType,
        paint_transform: Affine,
        stroke: Stroke,
    },
}

fn native_paint(paint: &Paint, extra: Affine) -> (PaintType, Affine) {
    let extend = |n| match n {
        1 => Extend::Repeat,
        2 => Extend::Reflect,
        _ => Extend::Pad,
    };
    let gradient = |gradient: Gradient, stops: &[crate::model::Stop], spread| {
        let stops: Vec<ColorStop> = stops
            .iter()
            .map(|stop| ColorStop {
                offset: stop.offset,
                color: AlphaColor::<Srgb>::new(stop.rgba).into(),
            })
            .collect();
        Brush::Gradient(
            gradient
                .with_stops(stops.as_slice())
                .with_extend(extend(spread))
                .with_interpolation_cs(ColorSpaceTag::Srgb),
        )
    };
    match paint {
        Paint::Solid(rgba) => (
            Brush::Solid(AlphaColor::<Srgb>::new(*rgba)),
            Affine::IDENTITY,
        ),
        Paint::Linear {
            start,
            end,
            stops,
            transform,
            spread,
        } => (
            gradient(
                Gradient::new_linear(point(*start), point(*end)),
                stops,
                *spread,
            ),
            extra * Affine::new(*transform),
        ),
        Paint::Radial {
            center,
            focus,
            radius,
            focal_radius,
            stops,
            transform,
            spread,
        } => (
            gradient(
                Gradient::new_two_point_radial(
                    point(*focus),
                    *focal_radius,
                    point(*center),
                    *radius,
                ),
                stops,
                *spread,
            ),
            extra * Affine::new(*transform),
        ),
    }
}

fn stroke(outline: &Outline) -> Stroke {
    let cap = match outline.cap {
        1 => Cap::Round,
        2 => Cap::Square,
        _ => Cap::Butt,
    };
    let join = match outline.join {
        1 => Join::Round,
        2 => Join::Bevel,
        _ => Join::Miter,
    };
    Stroke::new(outline.width)
        .with_caps(cap)
        .with_join(join)
        .with_miter_limit(outline.miter_limit)
        .with_dashes(outline.dash_offset, outline.dash.iter().copied())
}

pub fn evaluate(document: &Document, pose: Pose, setup: bool) -> Result<Vec<Op>> {
    let mut operations = Vec::new();
    fn walk(node: &Node, doc: &Document, pose: Pose, setup: bool, ops: &mut Vec<Op>) -> Result<()> {
        if !node.visible {
            return Ok(());
        }
        match &node.content {
            Content::Group {
                opacity,
                clip,
                children,
            } => {
                let layer = *opacity < 1. || clip.is_some();
                if layer {
                    ops.push(Op::Push {
                        opacity: *opacity,
                        clip: clip.as_ref().map(|clip| clip.path()),
                    });
                }
                for child in children {
                    walk(child, doc, pose, setup, ops)?;
                }
                if layer {
                    ops.push(Op::Pop);
                }
            }
            Content::Path {
                curve,
                transform,
                fill,
                outline,
                even_odd,
                stroke_first,
                bound,
            } => {
                let source_transform = Affine::new(*transform);
                let deformed = *bound && !setup;
                let path = if deformed {
                    doc.rig.evaluated_path(curve, source_transform, pose)
                } else {
                    curve.path()
                };
                let path_transform = if deformed {
                    Affine::IDENTITY
                } else {
                    source_transform
                };
                let paint_extra = if deformed {
                    source_transform
                } else {
                    Affine::IDENTITY
                };
                let fill_op = fill.as_ref().map(|fill| {
                    let (paint, paint_transform) = native_paint(fill, paint_extra);
                    Op::Fill {
                        path: path.clone(),
                        transform: path_transform,
                        paint,
                        paint_transform,
                        even_odd: *even_odd,
                    }
                });
                let stroke_op = outline.as_ref().map(|outline| {
                    let (paint, paint_transform) = native_paint(&outline.paint, paint_extra);
                    let mut style = stroke(outline);
                    if deformed {
                        style.width *= source_transform.determinant().abs().sqrt();
                    }
                    Op::Stroke {
                        path: path.clone(),
                        transform: path_transform,
                        paint,
                        paint_transform,
                        stroke: style,
                    }
                });
                if *stroke_first {
                    ops.extend(stroke_op);
                    ops.extend(fill_op);
                } else {
                    ops.extend(fill_op);
                    ops.extend(stroke_op);
                }
            }
            Content::Image {
                png,
                transform,
                width,
                height,
            } => {
                let pixmap =
                    Pixmap::from_png(Cursor::new(png)).context("Embedded PNG decoding failed")?;
                let paint = Brush::Image(Image {
                    image: ImageSource::Pixmap(Arc::new(pixmap)),
                    sampler: Default::default(),
                });
                ops.push(Op::Fill {
                    path: Rect::new(0., 0., *width as f64, *height as f64).to_path(0.1),
                    transform: Affine::new(*transform),
                    paint,
                    paint_transform: Affine::IDENTITY,
                    even_odd: false,
                });
            }
        }
        Ok(())
    }
    walk(&document.root, document, pose, setup, &mut operations)?;
    Ok(operations)
}

// Both backends consume the same evaluated display list and state sequence.
macro_rules! encode {
    ($canvas:expr, $ops:expr, $view:expr, $resolve:expr) => {{
        let canvas = &mut $canvas;
        let mut resolve = $resolve;
        for op in $ops {
            match op {
                Op::Push { opacity, clip } => {
                    canvas.set_transform($view);
                    canvas.set_fill_rule(Fill::NonZero);
                    canvas.push_layer(clip.as_ref(), None, Some(*opacity), None, None);
                }
                Op::Pop => canvas.pop_layer(),
                Op::Fill {
                    path,
                    transform,
                    paint,
                    paint_transform,
                    even_odd,
                } => {
                    canvas.set_transform($view * *transform);
                    canvas.set_paint_transform(*paint_transform);
                    canvas.set_fill_rule(if *even_odd {
                        Fill::EvenOdd
                    } else {
                        Fill::NonZero
                    });
                    canvas.set_paint((&mut resolve)(paint)?);
                    canvas.fill_path(path);
                }
                Op::Stroke {
                    path,
                    transform,
                    paint,
                    paint_transform,
                    stroke,
                } => {
                    canvas.set_transform($view * *transform);
                    canvas.set_paint_transform(*paint_transform);
                    canvas.set_paint((&mut resolve)(paint)?);
                    canvas.set_stroke(stroke.clone());
                    canvas.stroke_path(path);
                }
            }
        }
    }};
}

pub fn cpu(operations: &[Op], width: u16, height: u16, view: Affine) -> Result<Pixmap> {
    let mut context = vello_cpu::RenderContext::new(width, height);
    encode!(
        context,
        operations,
        view,
        |paint: &PaintType| -> Result<PaintType> { Ok(paint.clone()) }
    );
    let mut pixmap = Pixmap::new(width, height);
    context.flush();
    context.render(&mut pixmap, &mut vello_cpu::Resources::new());
    Ok(pixmap)
}

pub const FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Rgba8Unorm;

pub struct Gpu {
    pub device: wgpu::Device,
    pub queue: wgpu::Queue,
    renderer: vello_gpu::Renderer,
    resources: vello_gpu::Resources,
    pub texture: wgpu::Texture,
    pub view: wgpu::TextureView,
    pub width: u16,
    pub height: u16,
}

fn texture(device: &wgpu::Device, width: u16, height: u16) -> (wgpu::Texture, wgpu::TextureView) {
    let texture = device.create_texture(&wgpu::TextureDescriptor {
        label: Some("rig-lab-canvas"),
        size: wgpu::Extent3d {
            width: width as u32,
            height: height as u32,
            depth_or_array_layers: 1,
        },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: FORMAT,
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT
            | wgpu::TextureUsages::TEXTURE_BINDING
            | wgpu::TextureUsages::COPY_SRC,
        view_formats: &[],
    });
    let view = texture.create_view(&Default::default());
    (texture, view)
}

impl Gpu {
    pub fn new(device: wgpu::Device, queue: wgpu::Queue, width: u16, height: u16) -> Self {
        let (renderer, resources) = vello_gpu::Renderer::new(
            &device,
            &queue,
            &vello_gpu::RenderTargetConfig {
                format: FORMAT,
                width,
                height,
            },
        );
        let (texture, view) = texture(&device, width, height);
        Self {
            device,
            queue,
            renderer,
            resources,
            texture,
            view,
            width,
            height,
        }
    }

    pub fn render(&mut self, operations: &[Op], view: Affine) -> Result<()> {
        let mut scene = vello_gpu::Scene::new(self.width, self.height);
        let mut bindings = vello_gpu::TextureBindings::new();
        let mut images = std::collections::HashMap::new();
        encode!(
            scene,
            operations,
            view,
            |paint: &PaintType| -> Result<PaintType> {
                if let Brush::Image(image) = paint
                    && let ImageSource::Pixmap(pixmap) = &image.image
                {
                    let pointer = Arc::as_ptr(pixmap) as usize;
                    let id = *images.entry(pointer).or_insert_with(|| {
                        let id = vello_gpu::TextureId(pointer as u64);
                        let texture = self.device.create_texture(&wgpu::TextureDescriptor {
                            label: Some("rig-lab-image"),
                            size: wgpu::Extent3d {
                                width: pixmap.width() as u32,
                                height: pixmap.height() as u32,
                                depth_or_array_layers: 1,
                            },
                            mip_level_count: 1,
                            sample_count: 1,
                            dimension: wgpu::TextureDimension::D2,
                            format: FORMAT,
                            usage: wgpu::TextureUsages::TEXTURE_BINDING
                                | wgpu::TextureUsages::COPY_DST,
                            view_formats: &[],
                        });
                        self.queue.write_texture(
                            texture.as_image_copy(),
                            pixmap.data_as_u8_slice(),
                            wgpu::TexelCopyBufferLayout {
                                offset: 0,
                                bytes_per_row: Some(pixmap.width() as u32 * 4),
                                rows_per_image: Some(pixmap.height() as u32),
                            },
                            texture.size(),
                        );
                        bindings.insert(id, texture.create_view(&Default::default()));
                        id
                    });
                    let mut image = image.clone();
                    image.image =
                        ImageSource::external_texture(id, vello_gpu::TextureRegion::Full, true);
                    return Ok(Brush::Image(image));
                }
                Ok(paint.clone())
            }
        );
        let mut encoder = self
            .device
            .create_command_encoder(&wgpu::CommandEncoderDescriptor {
                label: Some("rig-lab-render"),
            });
        self.renderer.render(
            &scene,
            &mut self.resources,
            &mut encoder,
            vello_gpu::RenderTarget {
                view: &self.view,
                depth_view: None,
            },
            &bindings,
            vello_gpu::RenderOptions::default(),
        )?;
        self.queue.submit([encoder.finish()]);
        Ok(())
    }

    pub fn readback(&self) -> Result<Pixmap> {
        let row = (self.width as u32 * 4).div_ceil(256) * 256;
        let buffer = self.device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("rig-lab-readback"),
            size: row as u64 * self.height as u64,
            usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
            mapped_at_creation: false,
        });
        let mut encoder = self.device.create_command_encoder(&Default::default());
        encoder.copy_texture_to_buffer(
            self.texture.as_image_copy(),
            wgpu::TexelCopyBufferInfo {
                buffer: &buffer,
                layout: wgpu::TexelCopyBufferLayout {
                    offset: 0,
                    bytes_per_row: Some(row),
                    rows_per_image: Some(self.height as u32),
                },
            },
            self.texture.size(),
        );
        self.queue.submit([encoder.finish()]);
        let (sender, receiver) = std::sync::mpsc::channel();
        buffer
            .slice(..)
            .map_async(wgpu::MapMode::Read, move |result| {
                let _ = sender.send(result);
            });
        self.device.poll(wgpu::PollType::wait_indefinitely())?;
        receiver.recv()??;
        let data = buffer.slice(..).get_mapped_range()?;
        let mut pixmap = Pixmap::new(self.width, self.height);
        for (dest, source) in pixmap
            .data_as_u8_slice_mut()
            .chunks_exact_mut(self.width as usize * 4)
            .zip(data.chunks_exact(row as usize))
        {
            dest.copy_from_slice(&source[..self.width as usize * 4]);
        }
        drop(data);
        buffer.unmap();
        Ok(pixmap)
    }
}

pub fn save_png(path: &Path, pixmap: Pixmap) -> Result<()> {
    std::fs::write(path, pixmap.into_png()?)
        .with_context(|| format!("Could not write {}", path.display()))
}

pub async fn headless_device() -> Result<(wgpu::Device, wgpu::Queue, String)> {
    let mut descriptor = wgpu::InstanceDescriptor::new_without_display_handle();
    descriptor.backends = wgpu::Backends::METAL;
    let instance = wgpu::Instance::new(descriptor);
    let adapter = instance
        .request_adapter(&wgpu::RequestAdapterOptions {
            power_preference: wgpu::PowerPreference::HighPerformance,
            force_fallback_adapter: false,
            compatible_surface: None,
            ..Default::default()
        })
        .await?;
    let info = adapter.get_info();
    let (device, queue) = adapter
        .request_device(&wgpu::DeviceDescriptor {
            label: Some("rig-lab-headless"),
            ..Default::default()
        })
        .await?;
    Ok((device, queue, format!("{} / {:?}", info.name, info.backend)))
}
