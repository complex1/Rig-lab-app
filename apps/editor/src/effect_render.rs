//! Shared bounded offscreen passes for both display-list consumers.
use crate::render::{self, Op};
use anyhow::{Context, Result, ensure};
use scene_core::{EffectKind, LayerEffect};
use std::sync::Arc;
use vello_cpu::{
    Image, ImageSource, Pixmap,
    kurbo::{Affine, Rect, Shape},
    peniko::Brush,
};
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Quality {
    #[default]
    Full,
    Draft,
    Bypass,
}
impl Quality {
    pub fn label(self) -> &'static str {
        match self {
            Self::Full => "Full",
            Self::Draft => "Draft · half resolution",
            Self::Bypass => "Bypass filters",
        }
    }
    fn scale(self) -> f64 {
        if self == Self::Draft { 0.5 } else { 1. }
    }
}
#[derive(Default)]
pub struct Budget {
    pixels: usize,
    resident: usize,
}
const MAX_PIXELS: usize = 4 * 1024 * 1024;
const FRAME_PIXELS: usize = 16 * 1024 * 1024;
const MEMORY: usize = 256 * 1024 * 1024;
fn scale(m: Affine) -> f64 {
    let [a, b, c, d, _, _] = m.as_coeffs();
    let x = a * a + b * b;
    let y = c * c + d * d;
    ((x + y + ((x - y).powi(2) + 4. * (a * c + b * d).powi(2)).sqrt()) * 0.5).sqrt()
}
fn is_empty(r: Rect) -> bool {
    r.width() <= 0. || r.height() <= 0.
}
fn empty() -> Rect {
    Rect::new(0., 0., 0., 0.)
}
fn union(a: Rect, b: Rect) -> Rect {
    if is_empty(a) {
        b
    } else if is_empty(b) {
        a
    } else {
        a.union(b)
    }
}
fn expand(mut r: Rect, filters: &[LayerEffect]) -> Rect {
    if is_empty(r) {
        return r;
    }
    for e in filters {
        match &e.kind {
            EffectKind::Blur { radius } => {
                r = r.inflate((3. * radius).ceil() + 2., (3. * radius).ceil() + 2.)
            }
            EffectKind::Shadow { radius, offset, .. } => {
                let p = (3. * radius).ceil() + 2.;
                r = r.union(r.inflate(p, p) + scene_core::kurbo::Vec2::new(offset[0], offset[1]));
            }
            EffectKind::Color { .. } => {}
        }
    }
    r
}
pub fn bounds(ops: &[Op]) -> Result<Rect> {
    let mut result = empty();
    let mut clip: Option<Rect> = None;
    let mut clips = Vec::new();
    for op in ops {
        let b = match op {
            Op::Push {
                clip: path,
                opacity,
                ..
            } => {
                clips.push(clip);
                if *opacity == 0. {
                    clip = Some(empty())
                } else if let Some(path) = path {
                    let b = path.bounding_box();
                    clip = Some(clip.map_or(b, |c| c.intersect(b)));
                }
                continue;
            }
            Op::Pop => {
                clip = clips.pop().context("Unbalanced effect display list")?;
                continue;
            }
            Op::Fill {
                path, transform, ..
            } => transform.transform_rect_bbox(path.bounding_box()),
            Op::Stroke {
                path,
                transform,
                stroke,
                ..
            } => {
                let p = stroke.width * 0.5 * stroke.miter_limit.max(2.);
                transform.transform_rect_bbox(path.bounding_box().inflate(p, p))
            }
            Op::Offscreen {
                ops,
                space,
                filters,
                ..
            } => {
                ensure!(
                    space.determinant().abs() > 1e-15,
                    "Effects need an invertible layer transform"
                );
                let mut local = ops.clone();
                render::project_ops(&mut local, space.inverse());
                space.transform_rect_bbox(expand(bounds(&local)?, filters))
            }
        };
        let b = clip.map_or(b, |c| b.intersect(c));
        result = union(result, b);
    }
    ensure!(clips.is_empty(), "Unbalanced effect display list");
    Ok(result)
}
pub fn prepare(
    ops: &[Op],
    view: Affine,
    quality: Quality,
    budget: &mut Budget,
    depth: usize,
) -> Result<Vec<Op>> {
    ensure!(depth <= 8, "Effects nesting exceeds eight offscreen passes");
    let mut out = Vec::new();
    for op in ops {
        let Op::Offscreen {
            ops: children,
            space,
            filters,
            luminance,
            tint,
        } = op
        else {
            out.push(op.clone());
            continue;
        };
        let active = if quality == Quality::Bypass {
            Vec::new()
        } else {
            filters.iter().filter(|e| !e.identity()).cloned().collect()
        };
        if active.is_empty() && !*luminance && tint.is_none() {
            out.extend(prepare(children, view, quality, budget, depth)?);
            continue;
        }
        ensure!(
            space.determinant().abs() > 1e-15,
            "Effects need an invertible layer transform"
        );
        let mut local = children.clone();
        render::project_ops(&mut local, space.inverse());
        let b = expand(bounds(&local)?, &active);
        if is_empty(b) {
            continue;
        }
        let resolution = (scale(view * *space) * quality.scale()).max(1. / 64.);
        let x = (b.x0 * resolution).floor();
        let y = (b.y0 * resolution).floor();
        let w = (b.x1 * resolution).ceil() - x;
        let h = (b.y1 * resolution).ceil() - y;
        ensure!(
            [x, y, w, h, resolution].iter().all(|v| v.is_finite())
                && w > 0.
                && h > 0.
                && w <= 4096.
                && h <= 4096.,
            "Effects surface exceeds 4096 pixels per side; reduce layer bounds, blur or offset, or choose Draft preview"
        );
        let (w, h) = (w as u16, h as u16);
        let pixels = w as usize * h as usize;
        ensure!(
            pixels <= MAX_PIXELS && budget.pixels + pixels <= FRAME_PIXELS,
            "Effects exceed the 4-million-pixel surface or 16-million-pixel frame budget"
        );
        budget.pixels += pixels;
        let local_view = Affine::translate((-x, -y)) * Affine::scale(resolution);
        let flat = prepare(&local, local_view, quality, budget, depth + 1)?;
        ensure!(
            budget.resident + pixels * 64 <= MEMORY,
            "Effects exceed the 256 MiB working-surface budget; simplify the stack or use Draft preview"
        );
        let image = render::cpu_flat(&flat, w, h, local_view)?;
        let mut image = process(image, &active, resolution, *luminance)?;
        if let Some(color) = tint {
            for p in image.data_as_u8_slice_mut().chunks_exact_mut(4) {
                for c in 0..3 {
                    p[c] = (color[c].clamp(0., 1.) * p[3] as f32).round() as u8;
                }
            }
        }
        budget.resident += pixels * 4;
        let transform = *space
            * Affine::translate((x / resolution, y / resolution))
            * Affine::scale(1. / resolution);
        out.push(Op::Fill {
            path: Rect::new(0., 0., w as f64, h as f64).to_path(0.1),
            transform,
            paint: Brush::Image(Image {
                image: ImageSource::Pixmap(Arc::new(image)),
                sampler: Default::default(),
            }),
            paint_transform: Affine::IDENTITY,
            even_odd: false,
        });
    }
    Ok(out)
}
fn linear(v: f32) -> f32 {
    if v <= 0.04045 {
        v / 12.92
    } else {
        ((v + 0.055) / 1.055).powf(2.4)
    }
}
fn encoded(v: f32) -> f32 {
    let v = v.clamp(0., 1.);
    if v <= 0.0031308 {
        v * 12.92
    } else {
        1.055 * v.powf(1. / 2.4) - 0.055
    }
}
fn boxes(sigma: f64) -> [usize; 3] {
    if sigma <= 0. {
        return [0; 3];
    }
    let ideal = (4. * sigma * sigma + 1.).sqrt();
    let mut low = ideal.floor() as i64;
    if low % 2 == 0 {
        low -= 1
    }
    low = low.max(1);
    let high = low + 2;
    let n = ((12. * sigma * sigma - 3. * (low * low) as f64 - 12. * low as f64 - 9.)
        / (-4. * low as f64 - 4.))
        .round()
        .clamp(0., 3.) as usize;
    std::array::from_fn(|i| ((if i < n { low } else { high }) - 1) as usize / 2)
}
fn box_pass(
    input: &[[f32; 4]],
    output: &mut [[f32; 4]],
    w: usize,
    h: usize,
    r: usize,
    horizontal: bool,
) {
    let (lines, len, step) = if horizontal { (h, w, 1) } else { (w, h, w) };
    let denom = (2 * r + 1) as f64;
    for line in 0..lines {
        let origin = if horizontal { line * w } else { line };
        let mut sum = [0f64; 4];
        for i in 0..=r.min(len - 1) {
            for (c, v) in sum.iter_mut().enumerate() {
                *v += input[origin + i * step][c] as f64;
            }
        }
        for i in 0..len {
            output[origin + i * step] = sum.map(|v| (v / denom) as f32);
            if i >= r {
                let p = input[origin + (i - r) * step];
                for c in 0..4 {
                    sum[c] -= p[c] as f64;
                }
            }
            if i + r + 1 < len {
                let p = input[origin + (i + r + 1) * step];
                for c in 0..4 {
                    sum[c] += p[c] as f64;
                }
            }
        }
    }
}
fn blur(data: &mut Vec<[f32; 4]>, scratch: &mut Vec<[f32; 4]>, w: usize, h: usize, sigma: f64) {
    for r in boxes(sigma) {
        if r == 0 {
            continue;
        }
        box_pass(data, scratch, w, h, r, true);
        std::mem::swap(data, scratch);
        box_pass(data, scratch, w, h, r, false);
        std::mem::swap(data, scratch);
    }
}
fn sample(data: &[[f32; 4]], w: usize, h: usize, x: f64, y: f64) -> [f32; 4] {
    let ix = x.floor() as i64;
    let iy = y.floor() as i64;
    let fx = (x - ix as f64) as f32;
    let fy = (y - iy as f64) as f32;
    let mut p = [0.; 4];
    for (dx, dy, weight) in [
        (0, 0, (1. - fx) * (1. - fy)),
        (1, 0, fx * (1. - fy)),
        (0, 1, (1. - fx) * fy),
        (1, 1, fx * fy),
    ] {
        let (x, y) = (ix + dx, iy + dy);
        if x >= 0 && y >= 0 && (x as usize) < w && (y as usize) < h {
            for c in 0..4 {
                p[c] += data[y as usize * w + x as usize][c] * weight;
            }
        }
    }
    p
}
pub fn process(
    mut image: Pixmap,
    filters: &[LayerEffect],
    resolution: f64,
    luminance: bool,
) -> Result<Pixmap> {
    let (w, h) = (image.width() as usize, image.height() as usize);
    let mut data: Vec<[f32; 4]> = image
        .data_as_u8_slice()
        .chunks_exact(4)
        .map(|p| {
            let a = p[3] as f32 / 255.;
            if a == 0. {
                [0.; 4]
            } else {
                [
                    linear(p[0] as f32 / 255. / a) * a,
                    linear(p[1] as f32 / 255. / a) * a,
                    linear(p[2] as f32 / 255. / a) * a,
                    a,
                ]
            }
        })
        .collect();
    let mut scratch = vec![[0.; 4]; data.len()];
    for e in filters {
        if e.identity() {
            continue;
        }
        match &e.kind {
            EffectKind::Blur { radius } => {
                blur(&mut data, &mut scratch, w, h, *radius * resolution)
            }
            EffectKind::Shadow {
                radius,
                offset,
                color,
                opacity,
            } => {
                let mut shadow = data.clone();
                blur(&mut shadow, &mut scratch, w, h, *radius * resolution);
                let rgb = [linear(color[0]), linear(color[1]), linear(color[2])];
                for y in 0..h {
                    for x in 0..w {
                        let a = sample(
                            &shadow,
                            w,
                            h,
                            x as f64 - offset[0] * resolution,
                            y as f64 - offset[1] * resolution,
                        )[3] * color[3]
                            * *opacity as f32;
                        let p = &mut data[y * w + x];
                        let remain = 1. - p[3];
                        for c in 0..3 {
                            p[c] += rgb[c] * a * remain;
                        }
                        p[3] += a * remain;
                    }
                }
            }
            EffectKind::Color {
                exposure,
                contrast,
                saturation,
            } => {
                for p in &mut data {
                    let a = p[3];
                    if a <= 0. {
                        continue;
                    }
                    let mut rgb = std::array::from_fn::<f32, 3, _>(|i| {
                        p[i] / a * 2f32.powf(*exposure as f32)
                    });
                    let l = 0.2126 * rgb[0] + 0.7152 * rgb[1] + 0.0722 * rgb[2];
                    for c in 0..3 {
                        rgb[c] = ((l + (rgb[c] - l) * *saturation as f32 - 0.18)
                            * *contrast as f32
                            + 0.18)
                            .clamp(0., 1.);
                        p[c] = rgb[c] * a;
                    }
                }
            }
        }
    }
    for (p, v) in image.data_as_u8_slice_mut().chunks_exact_mut(4).zip(data) {
        let a = v[3].clamp(0., 1.);
        if luminance {
            let l = (0.2126 * v[0] + 0.7152 * v[1] + 0.0722 * v[2]).clamp(0., a);
            let byte = (l * 255.).round() as u8;
            p.fill(byte);
        } else {
            for c in 0..3 {
                p[c] = if a == 0. {
                    0
                } else {
                    (encoded(v[c] / a) * a * 255.).round() as u8
                };
            }
            p[3] = (a * 255.).round() as u8;
        }
    }
    Ok(image)
}
/// Shared luminance conversion used by mask picking, with the same linear-light rule.
pub fn luminance_alpha(pixel: [u8; 4]) -> u8 {
    let a = pixel[3] as f32 / 255.;
    if a == 0. {
        return 0;
    }
    let rgb = std::array::from_fn::<f32, 3, _>(|i| linear(pixel[i] as f32 / 255. / a) * a);
    ((0.2126 * rgb[0] + 0.7152 * rgb[1] + 0.0722 * rgb[2]) * 255.).round() as u8
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::render;
    use scene_core::*;
    fn scene() -> (Document, History, Id) {
        let mut d = Document::new("Effects pixels", 128, 96).unwrap();
        let mut h = History::default();
        let root = d.root.id;
        h.execute(
            &mut d,
            "Shape",
            ArtEdit::Draw {
                parent: root,
                name: "Card".into(),
                shape: DrawingShape::Rectangle {
                    from: [40., 30.],
                    to: [68., 58.],
                },
                fill: Some(Paint::Solid([0.9, 0.25, 0.1, 1.])),
                outline: None,
                style: None,
            }
            .into(),
        )
        .unwrap();
        let n = d.root.children().unwrap()[0].id;
        (d, h, n)
    }
    fn add(d: &mut Document, h: &mut History, node: Id, kind: EffectKind) {
        h.execute(d, "Filter", EffectEdit::Add { node, kind }.into())
            .unwrap();
    }
    fn image(d: &Document) -> Pixmap {
        render::cpu(
            &render::at_frame(d, FrameTime::frame(0)).unwrap(),
            128,
            96,
            Affine::IDENTITY,
        )
        .unwrap()
    }
    fn pixel(p: &Pixmap, x: usize, y: usize) -> [u8; 4] {
        p.data_as_u8_slice()[(y * p.width() as usize + x) * 4..][..4]
            .try_into()
            .unwrap()
    }
    #[test]
    fn zero_and_disabled_effects_preserve_exact_source_bytes() {
        let (mut d, mut h, n) = scene();
        let original = image(&d);
        add(&mut d, &mut h, n, EffectKind::Blur { radius: 0. });
        assert_eq!(original.data_as_u8_slice(), image(&d).data_as_u8_slice());
        let mut e = d.artwork.filters[&n][0].clone();
        e.enabled = false;
        e.kind = EffectKind::Blur { radius: 12. };
        h.execute(
            &mut d,
            "Disabled",
            EffectEdit::Update { node: n, effect: e }.into(),
        )
        .unwrap();
        assert_eq!(original.data_as_u8_slice(), image(&d).data_as_u8_slice());
    }
    #[test]
    fn blur_spreads_alpha_preserves_premultiplication_and_picking_halos() {
        let (mut d, mut h, n) = scene();
        add(&mut d, &mut h, n, EffectKind::Blur { radius: 4. });
        let p = image(&d);
        assert!(pixel(&p, 35, 42)[3] > 0);
        assert_eq!(pixel(&p, 1, 1), [0; 4]);
        for p in p.data_as_u8_slice().chunks_exact(4) {
            assert!(p[..3].iter().all(|c| *c <= p[3]));
        }
        let f = d.evaluate_frame(FrameTime::frame(0)).unwrap();
        assert_eq!(
            crate::picking::hit_frame(&d, &f, kurbo::Point::new(35.5, 42.5), 0.).unwrap(),
            Some(n)
        );
        let b = crate::transform::local_bounds(&d, &f, n, false).unwrap();
        assert!(b.x0 < 30. && b.x1 > 75.);
    }
    #[test]
    fn shadow_expands_in_local_space_and_retains_source() {
        let (mut d, mut h, n) = scene();
        add(
            &mut d,
            &mut h,
            n,
            EffectKind::Shadow {
                radius: 0.,
                offset: [30., 0.],
                color: [0., 0., 1., 1.],
                opacity: 0.5,
            },
        );
        let p = image(&d);
        assert_eq!(pixel(&p, 45, 40)[3], 255);
        let s = pixel(&p, 90, 40);
        assert!(
            (127..=128).contains(&s[3]) && s[0] == 0 && s[1] == 0 && s[2].abs_diff(s[3]) <= 1,
            "shadow pixel {s:?}"
        );
    }
    #[test]
    fn effect_order_changes_final_pixels() {
        let (mut d, mut h, n) = scene();
        add(
            &mut d,
            &mut h,
            n,
            EffectKind::Shadow {
                radius: 0.,
                offset: [20., 0.],
                color: [0., 0., 0., 1.],
                opacity: 1.,
            },
        );
        let id = d.artwork.filters[&n][0].id;
        add(
            &mut d,
            &mut h,
            n,
            EffectKind::Color {
                exposure: 1.,
                contrast: 0.,
                saturation: 1.,
            },
        );
        let a = image(&d);
        h.execute(
            &mut d,
            "Reorder",
            EffectEdit::Move {
                node: n,
                effect: id,
                delta: 1,
            }
            .into(),
        )
        .unwrap();
        assert_ne!(a.data_as_u8_slice(), image(&d).data_as_u8_slice());
    }
    #[test]
    fn linear_luminance_uses_alpha_and_rec709_weights() {
        assert_eq!(luminance_alpha([255, 0, 0, 255]), 54);
        assert_eq!(luminance_alpha([0, 255, 0, 255]), 182);
        assert_eq!(luminance_alpha([0, 0, 255, 255]), 18);
        assert_eq!(luminance_alpha([128, 128, 128, 128]), 128);
        assert_eq!(luminance_alpha([128, 128, 128, 255]), 55);
        assert_eq!(luminance_alpha([0, 0, 0, 0]), 0);
    }
    #[test]
    fn luminance_masks_and_inverse_match_picking() {
        let (mut d, mut h, n) = scene();
        let root = d.root.id;
        h.execute(
            &mut d,
            "Mask shape",
            ArtEdit::Draw {
                parent: root,
                name: "Mask".into(),
                shape: DrawingShape::Rectangle {
                    from: [0., 0.],
                    to: [128., 96.],
                },
                fill: Some(Paint::Solid([0., 0., 0., 1.])),
                outline: None,
                style: None,
            }
            .into(),
        )
        .unwrap();
        let source = d.root.children().unwrap()[1].id;
        h.execute(
            &mut d,
            "Luma",
            ArtEdit::Effect {
                group: root,
                effect: Some(GroupEffect {
                    blend: LayerBlend::Normal,
                    mask: Some(AlphaMask {
                        mode: MaskMode::Luminance,
                        source,
                        inverted: false,
                    }),
                }),
            }
            .into(),
        )
        .unwrap();
        assert_eq!(pixel(&image(&d), 50, 40), [0; 4]);
        let f = d.evaluate_frame(FrameTime::frame(0)).unwrap();
        assert_eq!(
            crate::picking::hit_frame(&d, &f, kurbo::Point::new(50., 40.), 0.).unwrap(),
            None
        );
        d.artwork
            .effects
            .get_mut(&root)
            .unwrap()
            .mask
            .as_mut()
            .unwrap()
            .inverted = true;
        assert_eq!(pixel(&image(&d), 50, 40)[3], 255);
        let f = d.evaluate_frame(FrameTime::frame(0)).unwrap();
        assert_eq!(
            crate::picking::hit_frame(&d, &f, kurbo::Point::new(50., 40.), 0.).unwrap(),
            Some(n)
        );
    }
    #[test]
    fn group_opacity_is_applied_after_shadow_once() {
        let (mut d, mut h, n) = scene();
        let root = d.root.id;
        h.execute(
            &mut d,
            "Group",
            Edit::NewGroup {
                parent: root,
                name: "Group".into(),
            },
        )
        .unwrap();
        let group = d.root.children().unwrap()[1].id;
        h.execute(
            &mut d,
            "Move",
            Edit::ReparentLayer {
                node: n,
                parent: group,
                index: 0,
            },
        )
        .unwrap();
        h.execute(
            &mut d,
            "Opacity",
            Edit::SetOpacity {
                node: group,
                opacity: 0.5,
            },
        )
        .unwrap();
        add(
            &mut d,
            &mut h,
            group,
            EffectKind::Shadow {
                radius: 0.,
                offset: [30., 0.],
                color: [0., 0., 1., 1.],
                opacity: 0.5,
            },
        );
        let p = image(&d);
        assert!((127..=128).contains(&pixel(&p, 50, 40)[3]));
        assert!((63..=65).contains(&pixel(&p, 90, 40)[3]));
    }
    #[test]
    fn color_adjustment_saturates_without_creating_alpha() {
        let (mut d, mut h, n) = scene();
        add(
            &mut d,
            &mut h,
            n,
            EffectKind::Color {
                exposure: 0.,
                contrast: 1.,
                saturation: 0.,
            },
        );
        let p = image(&d);
        let c = pixel(&p, 50, 40);
        assert_eq!(c[0], c[1]);
        assert_eq!(c[1], c[2]);
        assert_eq!(c[3], 255);
        assert_eq!(pixel(&p, 0, 0), [0; 4]);
    }
    #[test]
    fn preview_quality_and_bypass_are_view_only_and_full_is_repeatable() {
        let (mut d, mut h, n) = scene();
        let original = image(&d);
        add(&mut d, &mut h, n, EffectKind::Blur { radius: 3.4 });
        let before = d.clone();
        let ops = render::at_frame(&d, FrameTime::frame(0)).unwrap();
        let full = render::cpu_quality(&ops, 128, 96, Affine::IDENTITY, Quality::Full).unwrap();
        let draft = render::cpu_quality(&ops, 128, 96, Affine::IDENTITY, Quality::Draft).unwrap();
        let bypass = render::cpu_quality(&ops, 128, 96, Affine::IDENTITY, Quality::Bypass).unwrap();
        assert_ne!(full.data_as_u8_slice(), draft.data_as_u8_slice());
        assert_eq!(original.data_as_u8_slice(), bypass.data_as_u8_slice());
        assert_eq!(d, before);
        assert_eq!(image(&d).data_as_u8_slice(), full.data_as_u8_slice());
    }
    #[test]
    fn bounds_and_budget_limits_fail_before_large_surface_allocation() {
        let (mut d, mut h, n) = scene();
        d.root.find_mut(n).unwrap().transform = Affine::scale(1000.).as_coeffs();
        add(&mut d, &mut h, n, EffectKind::Blur { radius: 3. });
        let ops = render::at_frame(&d, FrameTime::frame(0)).unwrap();
        assert!(render::cpu(&ops, 128, 96, Affine::IDENTITY).is_err());
        let (mut d, mut h, n) = scene();
        add(&mut d, &mut h, n, EffectKind::Blur { radius: 3. });
        let ops = render::at_frame(&d, FrameTime::frame(0)).unwrap();
        let mut budget = Budget {
            pixels: FRAME_PIXELS,
            resident: 0,
        };
        assert!(prepare(&ops, Affine::IDENTITY, Quality::Full, &mut budget, 0).is_err());
        let mut budget = Budget {
            pixels: 0,
            resident: MEMORY,
        };
        assert!(prepare(&ops, Affine::IDENTITY, Quality::Full, &mut budget, 0).is_err());
    }
    #[test]
    fn blur_mixes_light_in_linear_space() {
        let mut d=crate::import::parse(r##"<svg xmlns="http://www.w3.org/2000/svg" width="128" height="96"><g id="g"><path d="M10 10H60V80H10Z" fill="#000"/><path d="M60 10H110V80H60Z" fill="#fff"/></g></svg>"##,"Linear blur").unwrap();
        let n = d.root.children().unwrap()[0].id;
        add(
            &mut d,
            &mut History::default(),
            n,
            EffectKind::Blur { radius: 4. },
        );
        let p = pixel(&image(&d), 60, 40);
        assert!(p[0] > 170 && p[0] < 220 && p[3] == 255, "{p:?}");
    }
    #[test]
    fn rotated_shadow_offset_follows_the_layer() {
        let mut d=crate::import::parse(r##"<svg xmlns="http://www.w3.org/2000/svg" width="128" height="96"><path d="M0 0H10V10H0Z" fill="#fff"/></svg>"##,"Rotated effect").unwrap();
        let n = d.root.children().unwrap()[0].id;
        d.root.find_mut(n).unwrap().transform = (Affine::translate((40., 30.))
            * Affine::rotate(std::f64::consts::FRAC_PI_2))
        .as_coeffs();
        add(
            &mut d,
            &mut History::default(),
            n,
            EffectKind::Shadow {
                radius: 0.,
                offset: [20., 0.],
                color: [0., 0., 1., 1.],
                opacity: 1.,
            },
        );
        let p = image(&d);
        assert!(pixel(&p, 35, 55)[2] > 250);
        assert_eq!(pixel(&p, 60, 35)[3], 0);
    }
}
