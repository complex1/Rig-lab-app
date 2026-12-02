use crate::model::{Content, Document, Node, Outline, Paint, Pose, point};
use anyhow::{Context, Result};
use eframe::wgpu;
use std::{io::Cursor, path::Path, sync::Arc};
use vello_cpu::{
    Image, ImageSource, PaintType, Pixmap,
    color::{AlphaColor, ColorSpaceTag, Srgb},
    kurbo::{Affine, BezPath, Cap, Join, Rect, Shape, Stroke},
    peniko::{BlendMode, Brush, ColorStop, Compose, Extend, Fill, Gradient, Mix},
};

#[derive(Clone)]
pub enum Op {
    Offscreen {
        ops: Vec<Op>,
        space: Affine,
        filters: Vec<scene_core::LayerEffect>,
        luminance: bool,
        tint: Option<[f32; 4]>,
    },
    Push {
        opacity: f32,
        clip: Option<BezPath>,
        blend: Option<BlendMode>,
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

pub fn stroke(outline: &Outline) -> Stroke {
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
    evaluate_pose(document, pose, &document.skeleton.pose, setup)
}
pub fn evaluate_pose(
    document: &Document,
    pose: Pose,
    bone_pose: &scene_core::BonePose,
    setup: bool,
) -> Result<Vec<Op>> {
    evaluate_scene(document, &document.root, pose, bone_pose, setup)
}
pub fn at_frame(document: &Document, time: scene_core::FrameTime) -> Result<Vec<Op>> {
    let frame = document.evaluate_frame(time)?;
    evaluate_evaluated(document, &frame, document.pose, false)
}
pub fn evaluate_scene(
    document: &Document,
    root: &Node,
    pose: Pose,
    bone_pose: &scene_core::BonePose,
    setup: bool,
) -> Result<Vec<Op>> {
    let mut frame = scene_core::EvaluatedFrame::base(document, root.clone(), bone_pose.clone());
    frame.scene.camera.enabled &= !setup;
    document.artwork.apply_styles(&mut frame.root);
    document.artwork.expose(
        &mut frame.root,
        scene_core::FrameTime::frame(document.animation.shot.start),
    )?;
    evaluate_evaluated(document, &frame, pose, setup)
}
pub fn evaluate_evaluated(
    document: &Document,
    evaluated: &scene_core::EvaluatedFrame,
    pose: Pose,
    setup: bool,
) -> Result<Vec<Op>> {
    evaluate_part(document, evaluated, pose, setup, None)
}
pub fn evaluate_preview(
    document: &Document,
    evaluated: &scene_core::EvaluatedFrame,
    pose: Pose,
    setup: bool,
) -> Result<Vec<Op>> {
    evaluate_part_impl(document, evaluated, pose, setup, None, true, true)
}
pub fn evaluate_part(
    document: &Document,
    evaluated: &scene_core::EvaluatedFrame,
    pose: Pose,
    setup: bool,
    only: Option<scene_core::Id>,
) -> Result<Vec<Op>> {
    evaluate_part_impl(document, evaluated, pose, setup, only, true, false)
}
pub(crate) fn spatial_part(
    doc: &Document,
    frame: &scene_core::EvaluatedFrame,
    setup: bool,
    node: scene_core::Id,
    references: bool,
) -> Result<Vec<Op>> {
    evaluate_part_impl(doc, frame, doc.pose, setup, Some(node), false, references)
}
pub(crate) fn project_ops(ops: &mut [Op], projection: Affine) {
    for op in ops {
        match op {
            Op::Offscreen { ops, space, .. } => {
                project_ops(ops, projection);
                *space = projection * *space;
            }
            Op::Push {
                clip: Some(path), ..
            } => *path = projection * path.clone(),
            Op::Fill { transform, .. } | Op::Stroke { transform, .. } => {
                *transform = projection * *transform
            }
            _ => {}
        }
    }
}
fn evaluate_part_impl(
    document: &Document,
    evaluated: &scene_core::EvaluatedFrame,
    pose: Pose,
    setup: bool,
    only: Option<scene_core::Id>,
    camera: bool,
    references: bool,
) -> Result<Vec<Op>> {
    if evaluated.spatial_active() && only.is_none() && camera {
        return crate::spatial_render::operations(document, evaluated, setup, references);
    }
    struct Scene<'a> {
        frame: &'a scene_core::EvaluatedFrame,
        camera: bool,
        references: bool,
        matrices: std::collections::BTreeMap<u64, Affine>,
        pose: Pose,
        setup: bool,
    }
    let scene = Scene {
        frame: evaluated,
        camera,
        references,
        matrices: evaluated.matrices(document)?,
        pose,
        setup,
    };
    let mut operations = Vec::new();
    fn finish_filters(
        node: &Node,
        doc: &Document,
        world: Affine,
        ops: &mut Vec<Op>,
        start: usize,
        frame: &scene_core::EvaluatedFrame,
    ) -> Result<()> {
        let filters = doc.effect_stack(frame, node.id)?;
        if !filters.is_empty() {
            let mut children = ops.split_off(start);
            if matches!(node.content,Content::Group{opacity,clip,..} if opacity<1.||clip.is_some()||doc.artwork.effects.contains_key(&node.id))
                && matches!(children.first(), Some(Op::Push { .. }))
                && matches!(children.last(), Some(Op::Pop))
            {
                let mut outer = children.remove(0);
                children.pop();
                if let Op::Push { clip, .. } = &mut outer
                    && let Some(clip) = clip.take()
                {
                    children.insert(
                        0,
                        Op::Push {
                            opacity: 1.,
                            clip: Some(clip),
                            blend: None,
                        },
                    );
                    children.push(Op::Pop);
                }
                ops.push(outer);
                ops.push(Op::Offscreen {
                    ops: children,
                    space: world,
                    filters,
                    luminance: false,
                    tint: None,
                });
                ops.push(Op::Pop);
            } else {
                ops.push(Op::Offscreen {
                    ops: children,
                    space: world,
                    filters,
                    luminance: false,
                    tint: None,
                });
            }
        }
        Ok(())
    }
    fn walk(
        node: &Node,
        doc: &Document,
        parent: Affine,
        ops: &mut Vec<Op>,
        scene: &Scene<'_>,
    ) -> Result<()> {
        let frame = scene.frame;
        let matrices = &scene.matrices;
        let pose = scene.pose;
        let setup = scene.setup;
        if !node.visible
            || (!scene.references
                && doc
                    .tracking
                    .videos
                    .values()
                    .any(|v| v.group == node.id && v.preview_only))
        {
            return Ok(());
        }
        let start = ops.len();
        let world = parent * Affine::new(node.transform);
        match &node.content {
            Content::Group {
                opacity,
                clip,
                children,
            } => {
                let effect = doc.artwork.effects.get(&node.id);
                let mask = effect.and_then(|e| e.mask.as_ref());
                let mix = match effect.map(|e| e.blend).unwrap_or_default() {
                    scene_core::LayerBlend::Normal => Mix::Normal,
                    scene_core::LayerBlend::Multiply => Mix::Multiply,
                    scene_core::LayerBlend::Screen => Mix::Screen,
                    scene_core::LayerBlend::Overlay => Mix::Overlay,
                };
                let layer = *opacity < 1. || clip.is_some() || effect.is_some();
                if layer {
                    ops.push(Op::Push {
                        opacity: *opacity,
                        blend: Some(BlendMode::new(mix, Compose::SrcOver)),
                        clip: clip
                            .map(|id| doc.geometry(id)?.path().map(|path| world * path))
                            .transpose()?,
                    });
                }
                let ordered = if scene.camera {
                    frame.ordered_children(doc, node)?
                } else {
                    children.iter().collect()
                };
                for child in ordered {
                    if mask.is_none_or(|m| m.source != child.id) {
                        let start = ops.len();
                        walk(child, doc, world, ops, scene)?;
                        if scene.camera && frame.scene.camera.enabled && node.id == doc.root.id {
                            project_ops(&mut ops[start..], frame.projection(doc, child.id)?);
                        }
                    }
                }
                if !setup && let Some(particles) = frame.particles.get(&node.id) {
                    for p in particles {
                        ops.push(Op::Fill {
                            path: scene_core::kurbo::Circle::new(
                                (p.center[0], p.center[1]),
                                p.radius,
                            )
                            .to_path(0.1),
                            transform: world,
                            paint: AlphaColor::<Srgb>::new(p.color).into(),
                            paint_transform: Affine::IDENTITY,
                            even_odd: false,
                        });
                    }
                }
                if let Some(mask) = mask {
                    ops.push(Op::Push {
                        opacity: 1.,
                        clip: None,
                        blend: Some(BlendMode::new(
                            Mix::Normal,
                            if mask.inverted {
                                Compose::DestOut
                            } else {
                                Compose::DestIn
                            },
                        )),
                    });
                    let source = children
                        .iter()
                        .find(|c| c.id == mask.source)
                        .context("Mask source is missing")?;
                    let mask_start = ops.len();
                    walk(source, doc, world, ops, scene)?;
                    if mask.mode == scene_core::MaskMode::Luminance {
                        let children = ops.split_off(mask_start);
                        ops.push(Op::Offscreen {
                            ops: children,
                            space: world,
                            filters: Vec::new(),
                            luminance: true,
                            tint: None,
                        });
                    }
                    ops.push(Op::Pop);
                }
                if layer {
                    ops.push(Op::Pop);
                }
            }
            Content::Path {
                geometry,
                fill,
                outline,
                even_odd,
                stroke_first,
                bound,
            } => {
                let source_transform = world;
                let geometry_data = if setup {
                    doc.geometry(*geometry)?
                } else {
                    frame.geometry(doc, node.id)?
                };
                let curve = geometry_data.path()?;
                if !setup
                    && (frame.paths.contains_key(&node.id)
                        || frame.geometries.contains_key(&node.id)
                        || frame.has_post_deformation(node.id))
                {
                    let path = frame.vector_path(doc, node.id)?;
                    let extra = match frame.bindings.get(&node.id) {
                        Some(scene_core::Binding::Rigid(bone)) => matrices[bone] * world,
                        _ => world,
                    };
                    let fill_op = fill.as_ref().map(|fill| {
                        let (paint, paint_transform) = native_paint(fill, extra);
                        Op::Fill {
                            path: path.clone(),
                            transform: Affine::IDENTITY,
                            paint,
                            paint_transform,
                            even_odd: *even_odd,
                        }
                    });
                    let stroke_op = outline
                        .as_ref()
                        .map(|outline| -> Result<Op> {
                            let (paint, paint_transform) = native_paint(&outline.paint, extra);
                            Ok(Op::Fill {
                                path: frame.stroke_path(doc, node.id, &stroke(outline))?,
                                transform: Affine::IDENTITY,
                                paint,
                                paint_transform,
                                even_odd: false,
                            })
                        })
                        .transpose()?;
                    if *stroke_first {
                        ops.extend(stroke_op);
                        ops.extend(fill_op);
                    } else {
                        ops.extend(fill_op);
                        ops.extend(stroke_op);
                    }
                    return finish_filters(node, doc, world, ops, start, frame);
                }
                if !setup && let Some(binding) = frame.bindings.get(&node.id) {
                    let skin = scene_core::Skin {
                        geometry: geometry_data,
                        binding,
                        world,
                        matrices,
                    };
                    let rigid = if let scene_core::Binding::Rigid(bone) = binding {
                        Some(matrices[bone] * world)
                    } else {
                        None
                    };
                    let path = if rigid.is_some() {
                        curve.clone()
                    } else {
                        skin.path()?
                    };
                    let transform = rigid.unwrap_or(Affine::IDENTITY);
                    let extra = if rigid.is_some() {
                        Affine::IDENTITY
                    } else {
                        world
                    };
                    let fill_op = fill.as_ref().map(|fill| {
                        let (paint, paint_transform) = native_paint(fill, extra);
                        Op::Fill {
                            path: path.clone(),
                            transform,
                            paint,
                            paint_transform,
                            even_odd: *even_odd,
                        }
                    });
                    let stroke_op = outline
                        .as_ref()
                        .map(|outline| -> Result<Op> {
                            let (paint, paint_transform) = native_paint(&outline.paint, extra);
                            if rigid.is_some() {
                                Ok(Op::Stroke {
                                    path: curve.clone(),
                                    transform,
                                    paint,
                                    paint_transform,
                                    stroke: stroke(outline),
                                })
                            } else {
                                let expanded = scene_core::kurbo::stroke(
                                    curve.iter(),
                                    &stroke(outline),
                                    &Default::default(),
                                    0.15,
                                );
                                Ok(Op::Fill {
                                    path: skin.warped_outline(&expanded)?,
                                    transform: Affine::IDENTITY,
                                    paint,
                                    paint_transform,
                                    even_odd: false,
                                })
                            }
                        })
                        .transpose()?;
                    if *stroke_first {
                        ops.extend(stroke_op);
                        ops.extend(fill_op);
                    } else {
                        ops.extend(fill_op);
                        ops.extend(stroke_op);
                    }
                    return finish_filters(node, doc, world, ops, start, frame);
                }
                let deformed = *bound && !setup;
                let path = if deformed {
                    doc.rig.evaluated_path(&curve, source_transform, pose)
                } else {
                    curve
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
                asset,
                width,
                height,
            } => {
                let png = &doc
                    .assets
                    .get(asset)
                    .context("Image asset is missing")?
                    .bytes;
                let pixmap =
                    Pixmap::from_png(Cursor::new(png)).context("Embedded PNG decoding failed")?;
                let (pixmap, bounds, paint_transform) = if !setup
                    && let Some(mesh) = frame.meshes.get(&node.id).filter(|m| m.texture.is_some())
                {
                    crate::texture_warp::raster(pixmap, mesh)?
                } else if !setup && let Some(quad) = frame.quads.get(&node.id) {
                    project_raster(&pixmap, quad)?
                } else {
                    (
                        pixmap,
                        Rect::new(0., 0., *width as f64, *height as f64),
                        Affine::IDENTITY,
                    )
                };
                let paint = Brush::Image(Image {
                    image: ImageSource::Pixmap(Arc::new(pixmap)),
                    sampler: Default::default(),
                });
                ops.push(Op::Fill {
                    path: bounds.to_path(0.1),
                    transform: world,
                    paint,
                    paint_transform,
                    even_odd: false,
                });
            }
            Content::Raster { surface } => {
                if surface.tiles.is_empty() {
                    return Ok(());
                }
                let mut pixmap = Pixmap::new(surface.width, surface.height);
                for (key, tile) in &surface.tiles {
                    let (ox, oy) = surface.tile_origin(*key);
                    for y in 0..scene_core::RASTER_TILE.min(surface.height as usize - oy) {
                        for x in 0..scene_core::RASTER_TILE.min(surface.width as usize - ox) {
                            let i = (y * scene_core::RASTER_TILE + x) * 4;
                            let dest = ((oy + y) * surface.width as usize + ox + x) * 4;
                            let out = &mut pixmap.data_as_u8_slice_mut()[dest..dest + 4];
                            let a = tile[i + 3] as u16;
                            for c in 0..3 {
                                out[c] = ((tile[i + c] as u16 * a + 127) / 255) as u8;
                            }
                            out[3] = a as u8;
                        }
                    }
                }
                let (pixmap, bounds, paint_transform) = if !setup
                    && let Some(mesh) = frame.meshes.get(&node.id).filter(|m| m.texture.is_some())
                {
                    crate::texture_warp::raster(pixmap, mesh)?
                } else if !setup && let Some(quad) = frame.quads.get(&node.id) {
                    project_raster(&pixmap, quad)?
                } else {
                    (
                        pixmap,
                        Rect::new(0., 0., surface.width as f64, surface.height as f64),
                        Affine::IDENTITY,
                    )
                };
                ops.push(Op::Fill {
                    path: bounds.to_path(0.1),
                    transform: world,
                    paint: Brush::Image(Image {
                        image: ImageSource::Pixmap(Arc::new(pixmap)),
                        sampler: Default::default(),
                    }),
                    paint_transform,
                    even_odd: false,
                });
            }
        }
        finish_filters(node, doc, world, ops, start, frame)?;
        Ok(())
    }
    let node = only
        .and_then(|id| evaluated.root.find(id))
        .unwrap_or(&evaluated.root);
    let parent = if only.is_some() {
        evaluated.root.world_transform(node.id)? * Affine::new(node.transform).inverse()
    } else {
        Affine::IDENTITY
    };
    walk(node, document, parent, &mut operations, &scene)?;
    if camera && evaluated.scene.camera.enabled {
        if node.id != document.root.id {
            project_ops(&mut operations, evaluated.projection(document, node.id)?);
        }
        if only.is_none() {
            operations.insert(
                0,
                Op::Push {
                    opacity: 1.,
                    clip: Some(
                        Rect::new(0., 0., document.width as f64, document.height as f64)
                            .to_path(0.1),
                    ),
                    blend: None,
                },
            );
            operations.push(Op::Pop);
        }
    }
    Ok(operations)
}

// Both backends consume the same evaluated display list and state sequence.
macro_rules! encode {
    ($canvas:expr, $ops:expr, $view:expr, $resolve:expr) => {{
        let canvas = &mut $canvas;
        let mut resolve = $resolve;
        for op in $ops {
            match op {
                Op::Offscreen { .. } => anyhow::bail!("Unprepared offscreen display operation"),
                Op::Push {
                    opacity,
                    clip,
                    blend,
                } => {
                    canvas.set_transform($view);
                    canvas.set_fill_rule(Fill::NonZero);
                    canvas.push_layer(clip.as_ref(), *blend, Some(*opacity), None, None);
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
    cpu_quality(
        operations,
        width,
        height,
        view,
        crate::effect_render::Quality::Full,
    )
}
pub fn cpu_quality(
    operations: &[Op],
    width: u16,
    height: u16,
    view: Affine,
    quality: crate::effect_render::Quality,
) -> Result<Pixmap> {
    let flat =
        crate::effect_render::prepare(operations, view, quality, &mut Default::default(), 0)?;
    cpu_flat(&flat, width, height, view)
}
pub(crate) fn cpu_flat(operations: &[Op], width: u16, height: u16, view: Affine) -> Result<Pixmap> {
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
        self.render_quality(operations, view, crate::effect_render::Quality::Full)
    }
    pub fn render_quality(
        &mut self,
        operations: &[Op],
        view: Affine,
        quality: crate::effect_render::Quality,
    ) -> Result<()> {
        let flat =
            crate::effect_render::prepare(operations, view, quality, &mut Default::default(), 0)?;
        let operations = &flat;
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

// Editor-only onion views preserve the same geometry, masks and layer hierarchy.
pub fn onion(
    document: &Document,
    group: scene_core::Id,
    frame: u32,
    count: u32,
    spacing: u32,
) -> Result<Vec<Op>> {
    onion_view(document, group, frame, count, spacing, true)
}
pub fn onion_view(
    document: &Document,
    group: scene_core::Id,
    frame: u32,
    count: u32,
    spacing: u32,
    camera: bool,
) -> Result<Vec<Op>> {
    let display = crate::onion::OnionDisplay {
        magnetic: false,
        colors: [[0.95, 0.32, 0.34, 0.22], [0.25, 0.58, 1., 0.22]],
        ..Default::default()
    };
    onion_display(document, group, frame, count, spacing, camera, &display)
}
pub fn onion_display(
    document: &Document,
    group: scene_core::Id,
    frame: u32,
    count: u32,
    spacing: u32,
    camera: bool,
    display: &crate::onion::OnionDisplay,
) -> Result<Vec<Op>> {
    let mut output = Vec::new();
    anyhow::ensure!(
        display.placements.iter().all(|p| p.valid())
            && display
                .colors
                .iter()
                .flatten()
                .all(|v| v.is_finite() && (0. ..=1.).contains(v)),
        "Invalid onion display settings"
    );
    let shot = &document.animation.shot;
    let (past, future) = if display.magnetic {
        scene_core::magnetic_exposure_frames(
            document
                .artwork
                .drawings
                .get(&group)
                .context("Select a drawing layer for onion skins")?,
            frame,
            count,
            shot.start,
            shot.end,
        )
    } else {
        let samples = |before| -> Vec<u32> {
            (1..=count.min(3))
                .filter_map(|d| {
                    if before {
                        frame.checked_sub(d * spacing.clamp(1, scene_core::MAX_FRAME))
                    } else {
                        frame.checked_add(d * spacing.clamp(1, scene_core::MAX_FRAME))
                    }
                })
                .filter(|t| *t >= shot.start && *t < shot.end)
                .collect()
        };
        (samples(true), samples(false))
    };
    for distance in (1..=count.min(3)).rev() {
        for (side, samples) in [&past, &future].into_iter().enumerate() {
            let Some(&time) = samples.get(distance as usize - 1) else {
                continue;
            };
            let color = display.colors[side];
            let placement = display.placements[side].affine();
            let mut sampled = if display.rest_view {
                let mut sampled = scene_core::EvaluatedFrame::base(
                    document,
                    document.root.clone(),
                    document.skeleton.pose.clone(),
                );
                document.artwork.apply_styles(&mut sampled.root);
                document
                    .artwork
                    .expose(&mut sampled.root, scene_core::FrameTime::frame(time))?;
                sampled
            } else {
                document.evaluate_frame(scene_core::FrameTime::frame(time))?
            };
            sampled.scene.camera.enabled &= camera;
            let mut ops = evaluate_part(
                document,
                &sampled,
                document.pose,
                display.rest_view,
                Some(group),
            )?;
            for op in &mut ops {
                match op {
                    Op::Offscreen {
                        ops, space, tint, ..
                    } => {
                        project_ops(ops, placement);
                        *space = placement * *space;
                        *tint = Some(color);
                    }
                    Op::Fill { transform, .. } | Op::Stroke { transform, .. } => {
                        *transform = placement * *transform
                    }
                    Op::Push {
                        clip: Some(path), ..
                    } => *path = placement * path.clone(),
                    _ => {}
                }
                if let Op::Fill { paint, .. } | Op::Stroke { paint, .. } = op {
                    match paint {
                        Brush::Solid(c) => {
                            *c = AlphaColor::<Srgb>::new([
                                color[0],
                                color[1],
                                color[2],
                                c.components[3],
                            ])
                        }
                        Brush::Gradient(g) => {
                            for stop in g.stops.iter_mut() {
                                stop.color = AlphaColor::<Srgb>::new([
                                    color[0],
                                    color[1],
                                    color[2],
                                    stop.color.components[3],
                                ])
                                .into();
                            }
                        }
                        Brush::Image(img) => {
                            if let ImageSource::Pixmap(source) = &img.image {
                                let mut pixmap = (**source).clone();
                                for p in pixmap.data_as_u8_slice_mut().chunks_exact_mut(4) {
                                    for i in 0..3 {
                                        p[i] = (p[3] as f32 * color[i]).round() as u8;
                                    }
                                }
                                img.image = ImageSource::Pixmap(Arc::new(pixmap));
                            }
                        }
                    }
                }
            }
            output.push(Op::Push {
                opacity: color[3].clamp(0., 1.) / distance as f32,
                clip: None,
                blend: None,
            });
            output.extend(ops);
            output.push(Op::Pop);
        }
    }
    Ok(output)
}
pub fn mask_alpha(
    document: &Document,
    frame: &scene_core::EvaluatedFrame,
    source: scene_core::Id,
    p: scene_core::kurbo::Point,
    setup: bool,
) -> Result<u8> {
    let ops = evaluate_part_impl(
        document,
        frame,
        document.pose,
        setup,
        Some(source),
        false,
        true,
    )?;
    let pixel = cpu(&ops, 1, 1, Affine::translate((0.5 - p.x, 0.5 - p.y)))?;
    Ok(pixel.data_as_u8_slice()[3])
}

pub fn unprojected_part(
    doc: &Document,
    frame: &scene_core::EvaluatedFrame,
    node: scene_core::Id,
    setup: bool,
) -> Result<Vec<Op>> {
    evaluate_part_impl(doc, frame, doc.pose, setup, Some(node), false, true)
}
pub fn mask_value(
    document: &Document,
    frame: &scene_core::EvaluatedFrame,
    mask: &scene_core::AlphaMask,
    p: scene_core::kurbo::Point,
    setup: bool,
) -> Result<u8> {
    if mask.mode == scene_core::MaskMode::Alpha {
        return mask_alpha(document, frame, mask.source, p, setup);
    }
    let ops = evaluate_part_impl(
        document,
        frame,
        document.pose,
        setup,
        Some(mask.source),
        false,
        true,
    )?;
    let pixel = cpu(&ops, 1, 1, Affine::translate((0.5 - p.x, 0.5 - p.y)))?;
    Ok(crate::effect_render::luminance_alpha(
        pixel.data_as_u8_slice()[..4].try_into()?,
    ))
}
pub fn filtered_alpha(
    document: &Document,
    frame: &scene_core::EvaluatedFrame,
    node: scene_core::Id,
    p: scene_core::kurbo::Point,
    setup: bool,
) -> Result<u8> {
    mask_alpha(document, frame, node, p, setup)
}

#[cfg(test)]
mod drawing_tests {
    use super::*;
    use scene_core::*;
    fn draw(
        d: &mut Document,
        h: &mut History,
        parent: Id,
        from: [f64; 2],
        to: [f64; 2],
        color: [f32; 4],
    ) -> Id {
        h.execute(
            d,
            "Draw",
            ArtEdit::Draw {
                parent,
                name: "Rectangle".into(),
                shape: DrawingShape::Rectangle { from, to },
                fill: Some(Paint::Solid(color)),
                outline: None,
                style: None,
            }
            .into(),
        )
        .unwrap();
        d.root
            .find(parent)
            .unwrap()
            .children()
            .unwrap()
            .last()
            .unwrap()
            .id
    }
    pub(super) fn mask_fixture(inverted: bool) -> (Document, Id, Id) {
        let mut d = Document::new("Mask", 64, 64).unwrap();
        let mut h = History::default();
        let root = d.root.id;
        let group = d.ids.next;
        h.execute(
            &mut d,
            "Group",
            Edit::NewGroup {
                parent: root,
                name: "Masked".into(),
            },
        )
        .unwrap();
        let body = draw(
            &mut d,
            &mut h,
            group,
            [0., 0.],
            [64., 64.],
            [1., 0., 0., 1.],
        );
        let mask = draw(
            &mut d,
            &mut h,
            group,
            [0., 0.],
            [32., 64.],
            [0., 1., 0., 0.5],
        );
        h.execute(
            &mut d,
            "Mask",
            ArtEdit::Effect {
                group,
                effect: Some(GroupEffect {
                    blend: LayerBlend::Normal,
                    mask: Some(AlphaMask {
                        mode: scene_core::MaskMode::Alpha,
                        source: mask,
                        inverted,
                    }),
                }),
            }
            .into(),
        )
        .unwrap();
        (d, group, body)
    }
    #[test]
    fn alpha_masks_clear_outside_source_and_inverse_keeps_the_complement() {
        for inverse in [false, true] {
            let (d, _, _) = mask_fixture(inverse);
            let ops = at_frame(&d, FrameTime::frame(0)).unwrap();
            let image = cpu(&ops, 64, 64, Affine::IDENTITY).unwrap();
            let bytes = image.data_as_u8_slice();
            let left = &bytes[(10 * 64 + 10) * 4..][..4];
            let right = &bytes[(10 * 64 + 50) * 4..][..4];
            assert!((left[3] as i16 - 128).abs() <= 1, "{left:?}");
            assert_eq!(left[1], 0);
            assert_eq!(right[3], if inverse { 255 } else { 0 });
        }
    }
    #[test]
    fn masks_are_isolated_and_picking_ignores_mask_source_and_hidden_artwork() {
        let (d, group, body) = mask_fixture(false);
        let f = d.evaluate_frame(FrameTime::frame(0)).unwrap();
        assert_eq!(
            crate::picking::hit_frame(&d, &f, scene_core::kurbo::Point::new(10., 10.), 0.1)
                .unwrap(),
            Some(body)
        );
        assert_eq!(
            crate::picking::hit_frame(&d, &f, scene_core::kurbo::Point::new(50., 10.), 0.1)
                .unwrap(),
            None
        );
        let mut d = d;
        let mut h = History::default();
        h.execute(
            &mut d,
            "Opacity",
            Edit::SetOpacity {
                node: group,
                opacity: 0.5,
            },
        )
        .unwrap();
        let image = cpu(
            &at_frame(&d, FrameTime::frame(0)).unwrap(),
            64,
            64,
            Affine::IDENTITY,
        )
        .unwrap();
        assert!((image.data_as_u8_slice()[(10 * 64 + 10) * 4 + 3] as i16 - 64).abs() <= 1);
    }
    #[test]
    fn blend_modes_composite_against_prior_siblings() {
        let mut d = Document::new("Blend", 64, 64).unwrap();
        let mut h = History::default();
        let root = d.root.id;
        draw(
            &mut d,
            &mut h,
            root,
            [0., 0.],
            [64., 64.],
            [0.8, 0.4, 0.2, 1.],
        );
        let group = d.ids.next;
        h.execute(
            &mut d,
            "Group",
            Edit::NewGroup {
                parent: root,
                name: "Blend".into(),
            },
        )
        .unwrap();
        draw(
            &mut d,
            &mut h,
            group,
            [0., 0.],
            [64., 64.],
            [0.5, 0.5, 0.5, 1.],
        );
        h.execute(
            &mut d,
            "Multiply",
            ArtEdit::Effect {
                group,
                effect: Some(GroupEffect {
                    blend: LayerBlend::Multiply,
                    mask: None,
                }),
            }
            .into(),
        )
        .unwrap();
        let image = cpu(
            &at_frame(&d, FrameTime::frame(0)).unwrap(),
            64,
            64,
            Affine::IDENTITY,
        )
        .unwrap();
        let p = &image.data_as_u8_slice()[0..4];
        assert!(
            (p[0] as i16 - 102).abs() <= 1 && (p[1] as i16 - 51).abs() <= 1,
            "{p:?}"
        );
    }
    #[test]
    fn onion_images_are_separate_from_export_and_sample_held_cells() {
        let mut d = Document::new("Onion", 64, 64).unwrap();
        let mut h = History::default();
        let root = d.root.id;
        let group = d.ids.next;
        h.execute(
            &mut d,
            "Drawing",
            ArtEdit::NewDrawing {
                parent: root,
                name: "Drawing".into(),
            }
            .into(),
        )
        .unwrap();
        h.execute(
            &mut d,
            "Cell",
            ArtEdit::NewCell {
                drawing: group,
                frame: 0,
                copy: None,
            }
            .into(),
        )
        .unwrap();
        let cell = d.artwork.drawings[&group]
            .sample(FrameTime::frame(0))
            .unwrap();
        draw(&mut d, &mut h, cell, [0., 0.], [20., 20.], [1., 0., 0., 1.]);
        h.execute(
            &mut d,
            "Blank",
            ArtEdit::SetExposure {
                drawing: group,
                frame: 6,
                cell: None,
            }
            .into(),
        )
        .unwrap();
        let before = d.clone();
        let export = cpu(
            &at_frame(&d, FrameTime::frame(6)).unwrap(),
            64,
            64,
            Affine::IDENTITY,
        )
        .unwrap();
        assert!(export.data_as_u8_slice().iter().all(|b| *b == 0));
        let onions = cpu(
            &onion(&d, group, 6, 1, 6).unwrap(),
            64,
            64,
            Affine::IDENTITY,
        )
        .unwrap();
        assert!(onions.data_as_u8_slice()[3] > 0);
        assert_eq!(d, before);
    }
}

fn project_raster(source: &Pixmap, quad: &scene_core::QuadMap) -> Result<(Pixmap, Rect, Affine)> {
    let corners = quad.source.corners;
    let minx = corners
        .iter()
        .map(|p| p[0])
        .fold(f64::INFINITY, f64::min)
        .floor();
    let miny = corners
        .iter()
        .map(|p| p[1])
        .fold(f64::INFINITY, f64::min)
        .floor();
    let maxx = corners
        .iter()
        .map(|p| p[0])
        .fold(f64::NEG_INFINITY, f64::max)
        .ceil();
    let maxy = corners
        .iter()
        .map(|p| p[1])
        .fold(f64::NEG_INFINITY, f64::max)
        .ceil();
    anyhow::ensure!(
        maxx - minx <= 4096. && maxy - miny <= 4096. && maxx > minx && maxy > miny,
        "Projected raster exceeds 4096 layer pixels per side"
    );
    let w = (maxx - minx) as u16;
    let h = (maxy - miny) as u16;
    let mut output = Pixmap::new(w, h);
    let pixels = source.data_as_u8_slice();
    let inside = |p: scene_core::kurbo::Point| {
        quad.map
            .unproject(p)
            .ok()
            .filter(|p| (0. ..=1.).contains(&p.x) && (0. ..=1.).contains(&p.y))
    };
    for y in 0..h as usize {
        for x in 0..w as usize {
            let coverage = [(0.25, 0.25), (0.75, 0.25), (0.25, 0.75), (0.75, 0.75)]
                .into_iter()
                .filter(|(dx, dy)| {
                    inside(scene_core::kurbo::Point::new(
                        minx + x as f64 + dx,
                        miny + y as f64 + dy,
                    ))
                    .is_some()
                })
                .count() as f64
                / 4.;
            if coverage == 0. {
                continue;
            }
            let center =
                scene_core::kurbo::Point::new(minx + x as f64 + 0.5, miny + y as f64 + 0.5);
            let uv = quad.map.unproject(center).or_else(|_| {
                [(0.25, 0.25), (0.75, 0.25), (0.25, 0.75), (0.75, 0.75)]
                    .into_iter()
                    .find_map(|(dx, dy)| {
                        inside(scene_core::kurbo::Point::new(
                            minx + x as f64 + dx,
                            miny + y as f64 + dy,
                        ))
                    })
                    .ok_or_else(|| anyhow::anyhow!("Projected pixel has no valid inverse"))
            })?;
            let sx = (uv.x * source.width() as f64 - 0.5).clamp(0., source.width() as f64 - 1.);
            let sy = (uv.y * source.height() as f64 - 0.5).clamp(0., source.height() as f64 - 1.);
            let (ix, iy) = (sx.floor() as usize, sy.floor() as usize);
            let (nx, ny) = (
                (ix + 1).min(source.width() as usize - 1),
                (iy + 1).min(source.height() as usize - 1),
            );
            let (tx, ty) = (sx - ix as f64, sy - iy as f64);
            let sample = |x: usize, y: usize, ch: usize| {
                pixels[(y * source.width() as usize + x) * 4 + ch] as f64
            };
            let out = &mut output.data_as_u8_slice_mut()[(y * w as usize + x) * 4..][..4];
            for (ch, component) in out.iter_mut().enumerate() {
                let a = sample(ix, iy, ch) * (1. - tx) + sample(nx, iy, ch) * tx;
                let b = sample(ix, ny, ch) * (1. - tx) + sample(nx, ny, ch) * tx;
                *component = ((a * (1. - ty) + b * ty) * coverage)
                    .round()
                    .clamp(0., 255.) as u8;
            }
        }
    }
    Ok((
        output,
        Rect::new(minx, miny, maxx, maxy),
        Affine::translate((minx, miny)),
    ))
}

#[cfg(test)]
mod motion_tests {
    use super::*;
    use scene_core::*;
    #[test]
    fn raster_identity_quad_is_pixel_exact_and_skewed_quad_uses_same_picking_bounds() {
        let mut d = Document::new("Quad raster", 64, 64).unwrap();
        let hash = d
            .add_png(
                "Tile",
                include_bytes!("../../../fixtures/tile.png").to_vec(),
            )
            .unwrap();
        let node = d.ids.allocate().unwrap();
        d.root.children_mut().unwrap().push(Node {
            id: node,
            source_id: String::new(),
            name: "Tile".into(),
            visible: true,
            locked: false,
            transform: Affine::translate((20., 20.)).as_coeffs(),
            content: Content::Image {
                asset: hash,
                width: 8,
                height: 8,
            },
        });
        let original = cpu(
            &at_frame(&d, FrameTime::frame(0)).unwrap(),
            64,
            64,
            Affine::IDENTITY,
        )
        .unwrap();
        let mut h = History::default();
        h.execute(
            &mut d,
            "Quad",
            MotionEdit::New(NewMotion::Quad { node }).into(),
        )
        .unwrap();
        let identity = cpu(
            &at_frame(&d, FrameTime::frame(0)).unwrap(),
            64,
            64,
            Affine::IDENTITY,
        )
        .unwrap();
        assert_eq!(original.data_as_u8_slice(), identity.data_as_u8_slice());
        let mut m = d.motion.clone();
        let q = m.quads.values_mut().next().unwrap();
        q.corners = [[0., 0.], [30., 5.], [26., 25.], [8., 20.]];
        h.execute(&mut d, "Skew", MotionEdit::Set(Box::new(m)).into())
            .unwrap();
        let f = d.evaluate_frame(FrameTime::frame(0)).unwrap();
        let p = cpu(
            &at_frame(&d, FrameTime::frame(0)).unwrap(),
            64,
            64,
            Affine::IDENTITY,
        )
        .unwrap();
        assert!(p.data_as_u8_slice()[(32 * 64 + 35) * 4 + 3] > 0);
        assert_eq!(
            crate::picking::hit_frame(&d, &f, scene_core::point([35., 32.]), 0.1).unwrap(),
            Some(node)
        );
        assert_eq!(
            crate::picking::hit_frame(&d, &f, scene_core::point([21., 43.]), 0.1).unwrap(),
            None
        );
    }
    #[test]
    fn boolean_difference_keeps_holes_in_render_and_picking() {
        let mut d = Document::new("Hole", 64, 64).unwrap();
        let mut h = History::default();
        let root = d.root.id;
        let mut nodes = Vec::new();
        for (a, b) in [([5., 5.], [55., 55.]), ([20., 20.], [40., 40.])] {
            h.execute(
                &mut d,
                "Shape",
                ArtEdit::Draw {
                    parent: root,
                    name: "Source".into(),
                    shape: DrawingShape::Rectangle { from: a, to: b },
                    fill: Some(Paint::Solid([1., 0.4, 0.2, 1.])),
                    outline: None,
                    style: None,
                }
                .into(),
            )
            .unwrap();
            nodes.push(d.root.children().unwrap().last().unwrap().id);
        }
        h.execute(
            &mut d,
            "Difference",
            MotionEdit::New(NewMotion::Combination {
                sources: nodes,
                operation: CombineOp::Difference,
            })
            .into(),
        )
        .unwrap();
        let output = d.motion.combinations.values().next().unwrap().output;
        let f = d.evaluate_frame(FrameTime::frame(0)).unwrap();
        let p = cpu(
            &at_frame(&d, FrameTime::frame(0)).unwrap(),
            64,
            64,
            Affine::IDENTITY,
        )
        .unwrap();
        assert_eq!(p.data_as_u8_slice()[(30 * 64 + 30) * 4 + 3], 0);
        assert_eq!(p.data_as_u8_slice()[(10 * 64 + 10) * 4 + 3], 255);
        assert_eq!(
            crate::picking::hit_frame(&d, &f, scene_core::point([30., 30.]), 0.1).unwrap(),
            None
        );
        assert_eq!(
            crate::picking::hit_frame(&d, &f, scene_core::point([10., 10.]), 0.1).unwrap(),
            Some(output)
        );
    }
}

#[cfg(test)]
mod scene_tests {
    use super::*;
    use scene_core::*;
    #[test]
    fn uniform_camera_matches_render_view_for_gradients_images_clips_and_strokes() {
        let mut d = crate::import::parse(crate::import::FIDELITY, "Camera fidelity").unwrap();
        let frame = d.evaluate_frame(FrameTime::frame(0)).unwrap();
        let original = evaluate_evaluated(&d, &frame, d.pose, false).unwrap();
        d.scene.camera = Camera {
            enabled: true,
            position: [20., -12.],
            zoom: 0.9,
            roll: 0.05,
            distance: 1050.,
        };
        let projection = d
            .scene
            .camera
            .projection(d.width, d.height, &DepthPlane::default())
            .unwrap();
        let expected = cpu(&original, d.width, d.height, projection).unwrap();
        let actual = cpu(
            &at_frame(&d, FrameTime::frame(0)).unwrap(),
            d.width,
            d.height,
            Affine::IDENTITY,
        )
        .unwrap();
        assert_eq!(expected.data_as_u8_slice(), actual.data_as_u8_slice());
        let setup = cpu(
            &evaluate_pose(&d, Pose::default(), &d.skeleton.pose, true).unwrap(),
            d.width,
            d.height,
            Affine::IDENTITY,
        )
        .unwrap();
        let world = cpu(&original, d.width, d.height, Affine::IDENTITY).unwrap();
        assert_eq!(setup.data_as_u8_slice(), world.data_as_u8_slice());
    }
    #[test]
    fn depth_sort_and_projected_picking_agree_and_camera_clips_letterboxing() {
        let mut d = Document::new("Planes", 100, 100).unwrap();
        let root = d.root.id;
        let mut h = History::default();
        let mut nodes = Vec::new();
        for color in [[1., 0., 0., 1.], [0., 0., 1., 1.]] {
            h.execute(
                &mut d,
                "Shape",
                ArtEdit::Draw {
                    parent: root,
                    name: "Plane".into(),
                    shape: DrawingShape::Rectangle {
                        from: [-50., 10.],
                        to: [150., 90.],
                    },
                    fill: Some(Paint::Solid(color)),
                    outline: None,
                    style: None,
                }
                .into(),
            )
            .unwrap();
            nodes.push(d.root.children().unwrap().last().unwrap().id);
        }
        d.scene.camera.enabled = true;
        d.scene.camera.position = [5., 0.];
        d.scene.planes.insert(
            nodes[0],
            DepthPlane {
                depth: -200.,
                keep_size: true,
            },
        );
        d.scene.planes.insert(
            nodes[1],
            DepthPlane {
                depth: 200.,
                keep_size: true,
            },
        );
        let frame = d.evaluate_frame(FrameTime::frame(0)).unwrap();
        let actual = cpu(
            &at_frame(&d, FrameTime::frame(0)).unwrap(),
            100,
            100,
            Affine::IDENTITY,
        )
        .unwrap();
        assert_eq!(
            &actual.data_as_u8_slice()[(50 * 100 + 50) * 4..][..4],
            &[255, 0, 0, 255]
        );
        assert_eq!(
            crate::picking::hit_frame(&d, &frame, point([50., 50.]), 0.1).unwrap(),
            Some(nodes[0])
        );
        assert_eq!(
            crate::picking::hit_frame(&d, &frame, point([-5., 50.]), 0.1).unwrap(),
            None
        );
        let mut opts = crate::sequence::ExportOptions::for_document(&d);
        opts.width = 200;
        opts.height = 100;
        let image = cpu(
            &crate::sequence::operations(&d, 0, &opts).unwrap(),
            200,
            100,
            opts.view(&d),
        )
        .unwrap();
        assert_eq!(image.data_as_u8_slice()[(50 * 200 + 25) * 4 + 3], 0);
        assert_eq!(image.data_as_u8_slice()[(50 * 200 + 175) * 4 + 3], 0);
        assert_eq!(image.data_as_u8_slice()[(50 * 200 + 75) * 4 + 3], 255);
    }
    #[test]
    fn legacy_m7_frame_is_byte_exact_with_camera_disabled() {
        let base = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../fixtures");
        let d = project_io::load(&base.join("legacy-v8.riglab"))
            .unwrap()
            .document;
        let image = cpu(
            &at_frame(&d, FrameTime::frame(40)).unwrap(),
            d.width,
            d.height,
            Affine::IDENTITY,
        )
        .unwrap();
        assert_eq!(
            image.into_png().unwrap(),
            std::fs::read(base.join("legacy-v8-frame-40.png")).unwrap()
        );
    }
    #[test]
    fn camera_alpha_mask_picking_uses_unprojected_mask_coordinates() {
        let (mut d, group, body) = super::drawing_tests::mask_fixture(false);
        d.scene.camera.enabled = true;
        d.scene.camera.position = [8., 0.];
        d.scene.camera.zoom = 0.8;
        d.scene.planes.insert(
            group,
            DepthPlane {
                depth: 500.,
                keep_size: true,
            },
        );
        let frame = d.evaluate_frame(FrameTime::frame(0)).unwrap();
        let projection = frame.projection(&d, body).unwrap();
        assert_eq!(
            crate::picking::hit_frame(&d, &frame, projection * point([12., 30.]), 0.1).unwrap(),
            Some(body)
        );
        assert_eq!(
            crate::picking::hit_frame(&d, &frame, projection * point([45., 30.]), 0.1).unwrap(),
            None
        );
    }
}

#[cfg(test)]
mod tracking_tests {
    use super::*;
    use scene_core::*;
    #[test]
    fn preview_only_footage_is_visible_in_preview_and_omitted_from_frame_export() {
        let mut d = Document::new("Reference", 16, 16).unwrap();
        let mut h = History::default();
        let parent = d.root.id;
        h.execute(
            &mut d,
            "Import",
            TrackingEdit::Import {
                parent,
                start: 0,
                video: DecodedVideo {
                    name: "Video".into(),
                    width: 8,
                    height: 8,
                    fps_num: 24,
                    fps_den: 1,
                    frames: vec![
                        include_bytes!("../../../fixtures/tracking/red.png").to_vec(),
                        include_bytes!("../../../fixtures/tracking/blue.png").to_vec(),
                    ],
                },
            }
            .into(),
        )
        .unwrap();
        let f = d.evaluate_frame(FrameTime::frame(1)).unwrap();
        let preview = cpu(
            &evaluate_preview(&d, &f, d.pose, false).unwrap(),
            16,
            16,
            Affine::IDENTITY,
        )
        .unwrap();
        let export = cpu(
            &at_frame(&d, FrameTime::frame(1)).unwrap(),
            16,
            16,
            Affine::IDENTITY,
        )
        .unwrap();
        assert!(export.data_as_u8_slice().iter().all(|v| *v == 0));
        assert!(preview.data_as_u8_slice()[(8 * 16 + 8) * 4 + 2] > 180);
        let mut video = d.tracking.videos.values().next().unwrap().clone();
        video.preview_only = false;
        h.execute(&mut d, "Include", TrackingEdit::UpdateVideo(video).into())
            .unwrap();
        let export = cpu(
            &at_frame(&d, FrameTime::frame(1)).unwrap(),
            16,
            16,
            Affine::IDENTITY,
        )
        .unwrap();
        assert_eq!(export.data_as_u8_slice(), preview.data_as_u8_slice());
    }
    #[test]
    fn migrated_camera_frame_remains_pixel_exact_without_video_references() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../fixtures");
        let d = project_io::load(&root.join("legacy-v9.riglab"))
            .unwrap()
            .document;
        let pixels = cpu(
            &at_frame(&d, FrameTime::frame(60)).unwrap(),
            d.width,
            d.height,
            Affine::IDENTITY,
        )
        .unwrap();
        assert_eq!(
            pixels.into_png().unwrap(),
            std::fs::read(root.join("legacy-v9-frame-60.png")).unwrap()
        );
    }
}

#[cfg(test)]
mod fbf_tests {
    use super::*;
    use scene_core::*;
    fn scene(raster: bool) -> (Document, Id) {
        let mut d = Document::new("Ghosts", 160, 120).unwrap();
        d.animation.shot.end = 24;
        let mut h = History::default();
        let root = d.root.id;
        h.execute(
            &mut d,
            "Drawing",
            ArtEdit::NewDrawing {
                parent: root,
                name: "Actor".into(),
            }
            .into(),
        )
        .unwrap();
        let group = *d.artwork.drawings.keys().next().unwrap();
        h.execute(
            &mut d,
            "Cell",
            ArtEdit::NewCell {
                drawing: group,
                frame: 0,
                copy: None,
            }
            .into(),
        )
        .unwrap();
        let cell = d.artwork.drawings[&group]
            .sample(FrameTime::frame(0))
            .unwrap();
        if raster {
            h.execute(
                &mut d,
                "Pixels",
                RasterEdit::New {
                    parent: cell,
                    name: "Paint".into(),
                    width: 64,
                    height: 64,
                }
                .into(),
            )
            .unwrap();
            let node = d.root.find(cell).unwrap().children().unwrap()[0].id;
            let Content::Raster { surface } = &d.root.find(node).unwrap().content else {
                panic!()
            };
            let stroke = RasterStroke::begin(
                surface,
                RasterBrush {
                    diameter: 18.,
                    hardness: 1.,
                    ..Default::default()
                },
                InkSample {
                    position: [30., 30.],
                    pressure: 1.,
                },
            )
            .unwrap();
            h.execute(
                &mut d,
                "Dot",
                RasterEdit::Paint {
                    node,
                    change: stroke.change(),
                }
                .into(),
            )
            .unwrap();
        } else {
            h.execute(
                &mut d,
                "Shape",
                ArtEdit::Draw {
                    parent: cell,
                    name: "Body".into(),
                    shape: DrawingShape::Rectangle {
                        from: [20., 20.],
                        to: [50., 35.],
                    },
                    fill: Some(Paint::Solid([0.2, 0.5, 0.8, 1.])),
                    outline: None,
                    style: None,
                }
                .into(),
            )
            .unwrap();
        }
        h.execute(
            &mut d,
            "Next",
            ArtEdit::NewCell {
                drawing: group,
                frame: 8,
                copy: None,
            }
            .into(),
        )
        .unwrap();
        (d, group)
    }
    fn bounds(image: &Pixmap) -> (u32, u32, u32, u32) {
        let (mut x0, mut y0, mut x1, mut y1) = (u32::MAX, u32::MAX, 0, 0);
        for (y, row) in image.data_as_u8_slice().chunks_exact(160 * 4).enumerate() {
            for (x, p) in row.chunks_exact(4).enumerate() {
                if p[3] > 0 {
                    x0 = x0.min(x as u32);
                    y0 = y0.min(y as u32);
                    x1 = x1.max(x as u32);
                    y1 = y1.max(y as u32);
                }
            }
        }
        (x0, y0, x1, y1)
    }
    #[test]
    fn vector_and_raster_ghost_placements_change_only_the_display() {
        for raster in [false, true] {
            let (d, group) = scene(raster);
            let saved = d.clone();
            let mut display = crate::onion::OnionDisplay::default();
            display.colors[1][3] = 0.;
            let original = cpu(
                &onion_display(&d, group, 8, 1, 1, false, &display).unwrap(),
                160,
                120,
                Affine::IDENTITY,
            )
            .unwrap();
            let a = bounds(&original);
            assert_ne!(a.0, u32::MAX);
            display.placements[0].offset = [40., 15.];
            let shifted = cpu(
                &onion_display(&d, group, 8, 1, 1, false, &display).unwrap(),
                160,
                120,
                Affine::IDENTITY,
            )
            .unwrap();
            let b = bounds(&shifted);
            assert_eq!(
                (b.0, b.1, b.2, b.3),
                (a.0 + 40, a.1 + 15, a.2 + 40, a.3 + 15)
            );
            assert_eq!(d, saved);
            display.placements[0].scale = 1.5;
            display.placements[0].rotation = 15.;
            let transformed = cpu(
                &onion_display(&d, group, 8, 1, 1, false, &display).unwrap(),
                160,
                120,
                Affine::IDENTITY,
            )
            .unwrap();
            assert_ne!(bounds(&transformed), b);
            assert_eq!(d, saved);
        }
    }
    #[test]
    fn setup_ghosts_use_rest_placement_and_magnetic_frames_skip_the_active_hold() {
        let (mut d, group) = scene(false);
        let mut h = History::default();
        h.execute(
            &mut d,
            "Position",
            Edit::SetAnimationKey {
                target: Channel::LayerPosition(group),
                frame: 0,
                value: AnimValue::Vector([50., 0.]),
                interpolation: Interpolation::Linear,
            },
        )
        .unwrap();
        let mut settings = crate::onion::OnionDisplay::default();
        settings.colors[1][3] = 0.;
        let animated = cpu(
            &onion_display(&d, group, 8, 1, 1, false, &settings).unwrap(),
            160,
            120,
            Affine::IDENTITY,
        )
        .unwrap();
        settings.rest_view = true;
        let rest = cpu(
            &onion_display(&d, group, 8, 1, 1, false, &settings).unwrap(),
            160,
            120,
            Affine::IDENTITY,
        )
        .unwrap();
        assert_eq!(bounds(&animated).0, bounds(&rest).0 + 50);
        let empty = cpu(
            &onion_display(&d, group, 4, 1, 1, false, &settings).unwrap(),
            160,
            120,
            Affine::IDENTITY,
        )
        .unwrap();
        assert_eq!(bounds(&empty).0, u32::MAX);
    }
}

pub fn texture_alpha(
    doc: &Document,
    node: scene_core::Id,
    p: scene_core::kurbo::Point,
) -> Result<u8> {
    match &doc.root.find(node).context("Texture missing")?.content {
        Content::Raster { surface } => Ok(
            if p.x >= 0. && p.y >= 0. && p.x < surface.width as f64 && p.y < surface.height as f64 {
                surface.pixel(p.x.floor() as u16, p.y.floor() as u16)[3]
            } else {
                0
            },
        ),
        Content::Image {
            asset,
            width,
            height,
        } => {
            if p.x < 0. || p.y < 0. || p.x >= *width as f64 || p.y >= *height as f64 {
                return Ok(0);
            }
            let pixmap = Pixmap::from_png(Cursor::new(
                &doc.assets
                    .get(asset)
                    .context("Texture asset missing")?
                    .bytes,
            ))?;
            let x = (p.x / *width as f64 * pixmap.width() as f64).floor() as usize;
            let y = (p.y / *height as f64 * pixmap.height() as f64).floor() as usize;
            Ok(pixmap.data_as_u8_slice()[(y * pixmap.width() as usize + x) * 4 + 3])
        }
        _ => Ok(0),
    }
}
