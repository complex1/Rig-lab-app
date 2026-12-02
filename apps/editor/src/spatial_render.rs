//! Shared CPU 3D prepass. Both Vello consumers receive the same resolved image.
use crate::render::{self, Op};
use anyhow::{Context, Result, ensure};
use kurbo::{Affine, Point, Rect, Shape};
use scene_core::*;
use std::sync::Arc;
use vello_cpu::{Image, ImageSource, Pixmap, peniko::Brush};
#[derive(Clone, Copy)]
struct Fragment {
    depth: f32,
    color: [u8; 4],
    owner: u16,
}
const EMPTY: Fragment = Fragment {
    depth: f32::INFINITY,
    color: [0; 4],
    owner: 0,
};
#[derive(Clone, Copy)]
struct Vertex {
    p: Vec3,
    uv: [f64; 2],
}
struct Raster {
    width: usize,
    height: usize,
    samples: usize,
    buckets: Vec<[Fragment; 4]>,
    work: u64,
}
pub struct Surface {
    pub pixels: Pixmap,
    pub owners: Vec<Id>,
    pub depth: Vec<f32>,
}
fn clip(mut vertices: Vec<Vertex>, near: f64, far: f64) -> Vec<Vertex> {
    for (limit, lower) in [(near, true), (far, false)] {
        let old = std::mem::take(&mut vertices);
        if old.is_empty() {
            break;
        }
        for (a, b) in old.iter().zip(old.iter().cycle().skip(1)).take(old.len()) {
            let inside = |p: &Vertex| {
                if lower {
                    p.p[2] >= limit
                } else {
                    p.p[2] <= limit
                }
            };
            if inside(a) {
                vertices.push(*a);
            }
            if inside(a) != inside(b) {
                let t = (limit - a.p[2]) / (b.p[2] - a.p[2]);
                vertices.push(Vertex {
                    p: std::array::from_fn(|i| a.p[i] + t * (b.p[i] - a.p[i])),
                    uv: std::array::from_fn(|i| a.uv[i] + t * (b.uv[i] - a.uv[i])),
                });
            }
        }
    }
    vertices
}
impl Raster {
    fn fragment(&mut self, index: usize, f: Fragment) -> Result<()> {
        if f.color[3] == 0 {
            return Ok(());
        }
        let slots = &mut self.buckets[index];
        // A mesh's layer opacity applies to its nearest surface, not its hidden back faces.
        if let Some(old) = slots.iter_mut().find(|s| s.owner == f.owner) {
            if f.depth < old.depth - 1e-4 {
                *old = f;
                slots.sort_by(|a, b| a.depth.total_cmp(&b.depth).then(b.owner.cmp(&a.owner)));
            }
            return Ok(());
        }
        if slots.iter().any(|s| {
            s.color[3] == 255
                && (s.depth < f.depth - 1e-4
                    || ((s.depth - f.depth).abs() <= 1e-4 && s.owner > f.owner))
        }) {
            return Ok(());
        }
        if f.color[3] == 255
            && (f.depth < slots[0].depth - 1e-4
                || ((f.depth - slots[0].depth).abs() <= 1e-4 && f.owner > slots[0].owner))
        {
            *slots = [f, EMPTY, EMPTY, EMPTY];
            return Ok(());
        }
        let mut list = [EMPTY; 5];
        let mut count = 0;
        for s in slots.iter().copied().filter(|s| {
            s.owner != 0
                && !(f.color[3] == 255
                    && (s.depth > f.depth + 1e-4
                        || ((s.depth - f.depth).abs() <= 1e-4 && s.owner < f.owner)))
        }) {
            list[count] = s;
            count += 1;
        }
        list[count] = f;
        count += 1;
        list[..count].sort_by(|a, b| {
            if (a.depth - b.depth).abs() <= 1e-4 {
                b.owner.cmp(&a.owner)
            } else {
                a.depth.total_cmp(&b.depth)
            }
        });
        if let Some(index) = list[..count].iter().position(|s| s.color[3] == 255) {
            count = index + 1;
        }
        ensure!(
            count <= 4,
            "3D transparency exceeds four visible layers at one pixel; flatten/group overlapping artwork"
        );
        *slots = [EMPTY; 4];
        slots[..count].copy_from_slice(&list[..count]);
        Ok(())
    }
    fn triangle(
        &mut self,
        vertices: [Vertex; 3],
        projection: &PlaneProjection,
        texture: Option<&Pixmap>,
        color: [u8; 4],
        order: usize,
    ) -> Result<()> {
        let polygon = if projection.camera.enabled {
            clip(vertices.to_vec(), projection.near, projection.far)
        } else {
            vertices.to_vec()
        };
        for i in 1..polygon.len().saturating_sub(1) {
            let v = [polygon[0], polygon[i], polygon[i + 1]];
            let p = v.map(|v| {
                let p = projection.screen(v.p);
                [p.x * self.samples as f64, p.y * self.samples as f64]
            });
            let edge = |a: [f64; 2], b: [f64; 2], x: f64, y: f64| {
                (b[0] - a[0]) * (y - a[1]) - (b[1] - a[1]) * (x - a[0])
            };
            let area = edge(p[0], p[1], p[2][0], p[2][1]);
            if !area.is_finite() || area.abs() < 1e-8 {
                continue;
            }
            let lo = [
                p.iter()
                    .map(|p| p[0])
                    .fold(f64::INFINITY, f64::min)
                    .floor()
                    .clamp(0., self.width as f64) as usize,
                p.iter()
                    .map(|p| p[1])
                    .fold(f64::INFINITY, f64::min)
                    .floor()
                    .clamp(0., self.height as f64) as usize,
            ];
            let hi = [
                p.iter()
                    .map(|p| p[0])
                    .fold(f64::NEG_INFINITY, f64::max)
                    .ceil()
                    .clamp(0., self.width as f64) as usize,
                p.iter()
                    .map(|p| p[1])
                    .fold(f64::NEG_INFINITY, f64::max)
                    .ceil()
                    .clamp(0., self.height as f64) as usize,
            ];
            self.work += ((hi[0] - lo[0]) * (hi[1] - lo[1])) as u64;
            ensure!(
                self.work <= 100_000_000,
                "3D frame exceeds its raster work budget; reduce geometry or canvas size"
            );
            for y in lo[1]..hi[1] {
                for x in lo[0]..hi[0] {
                    let w = [
                        edge(p[1], p[2], x as f64 + 0.5, y as f64 + 0.5) / area,
                        edge(p[2], p[0], x as f64 + 0.5, y as f64 + 0.5) / area,
                        edge(p[0], p[1], x as f64 + 0.5, y as f64 + 0.5) / area,
                    ];
                    if w.iter().any(|w| *w < -1e-9) {
                        continue;
                    }
                    let reciprocal = if projection.camera.enabled {
                        v.map(|v| 1. / v.p[2])
                    } else {
                        [1.; 3]
                    };
                    let den = (0..3).map(|i| w[i] * reciprocal[i]).sum::<f64>();
                    let depth = if projection.camera.enabled {
                        1. / den
                    } else {
                        (0..3).map(|i| w[i] * v[i].p[2]).sum()
                    };
                    let mut rgba = color;
                    if let Some(texture) = texture {
                        let uv: [f64; 2] = std::array::from_fn(|axis| {
                            (0..3)
                                .map(|i| w[i] * v[i].uv[axis] * reciprocal[i])
                                .sum::<f64>()
                                / den
                        });
                        rgba = sample(texture, uv);
                    }
                    self.fragment(
                        y * self.width + x,
                        Fragment {
                            depth: depth as f32,
                            color: rgba,
                            owner: (order + 1) as u16,
                        },
                    )?;
                }
            }
        }
        Ok(())
    }
}
fn sample(texture: &Pixmap, uv: [f64; 2]) -> [u8; 4] {
    let x = (uv[0] * texture.width() as f64 - 0.5).clamp(0., texture.width() as f64 - 1.);
    let y = (uv[1] * texture.height() as f64 - 0.5).clamp(0., texture.height() as f64 - 1.);
    let (ix, iy) = (x.floor() as usize, y.floor() as usize);
    let (dx, dy) = (x - ix as f64, y - iy as f64);
    let mut result = [0.; 4];
    for j in 0..2 {
        for i in 0..2 {
            let weight = if i == 0 { 1. - dx } else { dx } * if j == 0 { 1. - dy } else { dy };
            let k = ((iy + j).min(texture.height() as usize - 1) * texture.width() as usize
                + (ix + i).min(texture.width() as usize - 1))
                * 4;
            for (channel, value) in result.iter_mut().enumerate() {
                *value += texture.data_as_u8_slice()[k + channel] as f64 * weight;
            }
        }
    }
    result.map(|v| v.round().clamp(0., 255.) as u8)
}
fn blur(source: &Pixmap, radius: usize) -> Pixmap {
    // Three box passes approximate a Gaussian; filtering uses linear associated RGBA.
    let w = source.width() as usize;
    let h = source.height() as usize;
    let mut data = source
        .data_as_u8_slice()
        .chunks_exact(4)
        .map(|c| {
            let a = c[3] as f64 / 255.;
            let mut p = [0.; 4];
            p[3] = a;
            for i in 0..3 {
                let s = if a > 0. {
                    (c[i] as f64 / 255. / a).clamp(0., 1.)
                } else {
                    0.
                };
                p[i] = if s <= 0.04045 {
                    s / 12.92
                } else {
                    ((s + 0.055) / 1.055).powf(2.4)
                } * a;
            }
            p
        })
        .collect::<Vec<_>>();
    let mut temp = vec![[0.; 4]; data.len()];
    let r = (radius as f64 * 0.58).round().max(1.) as isize;
    for _ in 0..3 {
        for horizontal in [true, false] {
            let (rows, cols) = if horizontal { (h, w) } else { (w, h) };
            for row in 0..rows {
                let idx = |col: usize| {
                    if horizontal {
                        row * w + col
                    } else {
                        col * w + row
                    }
                };
                let mut sum = [0.; 4];
                for col in -r..=r {
                    for (k, v) in sum.iter_mut().enumerate() {
                        *v += data[idx(col.clamp(0, cols as isize - 1) as usize)][k];
                    }
                }
                for col in 0..cols {
                    temp[idx(col)] = sum.map(|v| v / (2 * r + 1) as f64);
                    let remove = col as isize - r;
                    let add = col as isize + r + 1;
                    for (k, v) in sum.iter_mut().enumerate() {
                        *v -= data[idx(remove.clamp(0, cols as isize - 1) as usize)][k];
                        *v += data[idx(add.clamp(0, cols as isize - 1) as usize)][k];
                    }
                }
            }
            std::mem::swap(&mut data, &mut temp);
        }
    }
    let mut out = Pixmap::new(source.width(), source.height());
    for (c, p) in out.data_as_u8_slice_mut().chunks_exact_mut(4).zip(data) {
        let a = p[3].clamp(0., 1.);
        c[3] = (a * 255.).round() as u8;
        for i in 0..3 {
            let s = if a > 1e-8 {
                (p[i] / a).clamp(0., 1.)
            } else {
                0.
            };
            let s = if s <= 0.0031308 {
                s * 12.92
            } else {
                1.055 * s.powf(1. / 2.4) - 0.055
            };
            c[i] = (s * a * 255.).round() as u8;
        }
    }
    out
}
fn resolve_impl(
    doc: &Document,
    frame: &EvaluatedFrame,
    setup: bool,
    references: bool,
    focus: bool,
) -> Result<Surface> {
    let settings = frame.scene.spatial.as_ref().context("3D scene missing")?;
    let samples = if (doc.width as usize) * (doc.height as usize) <= 1024 * 1024 {
        2
    } else {
        1
    };
    let (w, h) = (doc.width as usize * samples, doc.height as usize * samples);
    ensure!(
        w * h <= 4 * 1024 * 1024,
        "3D surface exceeds four million samples"
    );
    let mut raster = Raster {
        width: w,
        height: h,
        samples,
        buckets: vec![[EMPTY; 4]; w * h],
        work: 0,
    };
    let root_opacity = if let Content::Group { opacity, .. } = frame.root.content {
        opacity
    } else {
        1.
    };
    if !frame.root.visible || root_opacity == 0. {
        return Ok(Surface {
            pixels: Pixmap::new(doc.width, doc.height),
            owners: vec![0; doc.width as usize * doc.height as usize],
            depth: vec![f32::INFINITY; doc.width as usize * doc.height as usize],
        });
    }
    let mut texture_pixels = 0usize;
    for (order, node) in frame.root.children()?.iter().enumerate() {
        if !node.visible
            || (!references
                && doc
                    .tracking
                    .videos
                    .values()
                    .any(|v| v.group == node.id && v.preview_only))
        {
            continue;
        }
        let projection = frame.plane_projection(doc, node.id)?;
        if let Some(mesh) = settings.meshes.get(&node.id) {
            let world = frame.root.world_transform(node.id)?;
            let opacity = if let Content::Group { opacity, .. } = node.content {
                opacity
            } else {
                1.
            };
            let vertices = mesh
                .vertices
                .iter()
                .map(|p| {
                    let xy = world * Point::new(p[0], p[1]);
                    projection.camera_point([xy.x, xy.y, p[2]])
                })
                .collect::<Vec<_>>();
            for face in &mesh.triangles {
                let v = face.map(|i| vertices[i as usize]);
                let n = cross3(sub3(v[1], v[0]), sub3(v[2], v[0])).map(|value| {
                    if world.determinant() < 0. {
                        -value
                    } else {
                        value
                    }
                });
                let length = n.iter().map(|v| v * v).sum::<f64>().sqrt();
                let facing = if projection.camera.enabled {
                    (0..3).map(|i| n[i] * v[0][i]).sum::<f64>()
                } else {
                    n[2]
                };
                if !mesh.double_sided && facing >= 0. {
                    continue;
                }
                let light = [-0.35, -0.55, -0.7582875444];
                let dot = (0..3).map(|i| n[i] / length * light[i]).sum::<f64>();
                let lighting = 0.3
                    + 0.7
                        * if mesh.double_sided {
                            dot.abs()
                        } else {
                            dot.max(0.)
                        };
                let mut color = [0u8; 4];
                color[3] = (255. * opacity).round() as u8;
                for i in 0..3 {
                    color[i] = (mesh.color[i] as f64 * lighting * color[3] as f64)
                        .round()
                        .clamp(0., 255.) as u8;
                }
                raster.triangle(
                    v.map(|p| Vertex { p, uv: [0.; 2] }),
                    &projection,
                    None,
                    color,
                    order,
                )?;
            }
        } else {
            let ops = render::spatial_part(doc, frame, setup, node.id, references)?;
            let b = crate::effect_render::bounds(&ops)?;
            if b.width() <= 0. || b.height() <= 0. {
                continue;
            }
            let rect = Rect::new(
                b.x0.floor() - 1.,
                b.y0.floor() - 1.,
                b.x1.ceil() + 1.,
                b.y1.ceil() + 1.,
            );
            ensure!(
                rect.width() <= 4096.
                    && rect.height() <= 4096.
                    && rect.area() <= 4. * 1024. * 1024.,
                "3D plane texture exceeds its 4096-side / four-million-pixel budget"
            );
            texture_pixels += rect.area() as usize;
            ensure!(
                texture_pixels <= 16 * 1024 * 1024,
                "3D frame exceeds sixteen million source texture pixels"
            );
            let image = render::cpu(
                &ops,
                rect.width() as u16,
                rect.height() as u16,
                Affine::translate((-rect.x0, -rect.y0)),
            )?;
            let p = [
                [rect.x0, rect.y0],
                [rect.x1, rect.y0],
                [rect.x1, rect.y1],
                [rect.x0, rect.y1],
            ];
            let uv = [[0., 0.], [1., 0.], [1., 1.], [0., 1.]];
            let vertices: [Vertex; 4] = std::array::from_fn(|i| Vertex {
                p: projection.camera_point([p[i][0], p[i][1], 0.]),
                uv: uv[i],
            });
            let double_sided = settings.poses.get(&node.id).is_none_or(|p| p.double_sided);
            let normal = cross3(
                sub3(vertices[1].p, vertices[0].p),
                sub3(vertices[2].p, vertices[0].p),
            );
            let facing = if projection.camera.enabled {
                (0..3).map(|i| normal[i] * vertices[0].p[i]).sum::<f64>()
            } else {
                normal[2]
            };
            if !double_sided && facing < 0. {
                continue;
            }
            for indices in [[0, 1, 2], [0, 2, 3]] {
                raster.triangle(
                    indices.map(|i| vertices[i]),
                    &projection,
                    Some(&image),
                    [255; 4],
                    order,
                )?;
            }
        }
    }
    let mut output = Pixmap::new(doc.width, doc.height);
    let count = doc.width as usize * doc.height as usize;
    let mut owners = vec![0; count];
    let mut depth = vec![f32::INFINITY; count];
    for y in 0..doc.height as usize {
        for x in 0..doc.width as usize {
            let mut sum = [0.; 4];
            let index = y * doc.width as usize + x;
            for j in 0..samples {
                for i in 0..samples {
                    let slots = &raster.buckets[(y * samples + j) * w + x * samples + i];
                    let mut color = [0.; 4];
                    for f in slots.iter().rev().filter(|s| s.owner != 0) {
                        let a = f.color[3] as f64 / 255.;
                        for (k, value) in color.iter_mut().enumerate() {
                            *value = f.color[k] as f64 + *value * (1. - a);
                        }
                    }
                    for k in 0..4 {
                        sum[k] += color[k] / (samples * samples) as f64;
                    }
                    if slots[0].owner != 0 && slots[0].depth < depth[index] {
                        owners[index] = frame.root.children()?[slots[0].owner as usize - 1].id;
                        depth[index] = slots[0].depth;
                    }
                }
            }
            output.data_as_u8_slice_mut()[index * 4..index * 4 + 4]
                .copy_from_slice(&sum.map(|v| v.round().clamp(0., 255.) as u8));
        }
    }
    drop(raster);
    if focus
        && settings.focus.enabled
        && settings.focus.aperture > 0.
        && frame.scene.camera.enabled
        && !setup
    {
        let original = output.clone();
        let radii = [0., 2., 4., 8., 16., 24.];
        let coc = depth
            .iter()
            .map(|z| {
                if z.is_finite() {
                    (settings.focus.aperture * (1. - settings.focus.distance / (*z as f64)).abs())
                        .min(24.)
                } else {
                    0.
                }
            })
            .collect::<Vec<_>>();
        let mut low = original.clone();
        for pair in radii.windows(2) {
            let high = blur(&original, pair[1] as usize);
            for (i, r) in coc.iter().enumerate() {
                if *r >= pair[0] && *r <= pair[1] {
                    let t = (r - pair[0]) / (pair[1] - pair[0]);
                    for k in 0..4 {
                        output.data_as_u8_slice_mut()[i * 4 + k] =
                            ((1. - t) * low.data_as_u8_slice()[i * 4 + k] as f64
                                + t * high.data_as_u8_slice()[i * 4 + k] as f64)
                                .round() as u8;
                    }
                }
            }
            low = high;
        }
    }
    if root_opacity < 1. {
        for (i, pixel) in output
            .data_as_u8_slice_mut()
            .chunks_exact_mut(4)
            .enumerate()
        {
            for value in pixel.iter_mut() {
                *value = (*value as f32 * root_opacity).round() as u8;
            }
            if pixel[3] == 0 {
                owners[i] = 0;
            }
        }
    }
    Ok(Surface {
        pixels: output,
        owners,
        depth,
    })
}
pub fn resolve(
    doc: &Document,
    frame: &EvaluatedFrame,
    setup: bool,
    references: bool,
) -> Result<Surface> {
    resolve_impl(doc, frame, setup, references, true)
}
pub fn geometry_buffer(
    doc: &Document,
    frame: &EvaluatedFrame,
    setup: bool,
    references: bool,
) -> Result<Surface> {
    resolve_impl(doc, frame, setup, references, false)
}
pub fn operations(
    doc: &Document,
    frame: &EvaluatedFrame,
    setup: bool,
    references: bool,
) -> Result<Vec<Op>> {
    let surface = resolve(doc, frame, setup, references)?;
    let rect = Rect::new(0., 0., doc.width as f64, doc.height as f64);
    Ok(vec![Op::Fill {
        path: rect.to_path(0.1),
        transform: Affine::IDENTITY,
        paint: Brush::Image(Image {
            image: ImageSource::Pixmap(Arc::new(surface.pixels)),
            sampler: Default::default(),
        }),
        paint_transform: Affine::IDENTITY,
        even_odd: false,
    }])
}

pub fn selection_bounds(doc: &Document, frame: &EvaluatedFrame, id: Id) -> Result<Rect> {
    let projection = frame.plane_projection(doc, id)?;
    let mut points = Vec::new();
    if let Some(mesh) = frame.scene.spatial.as_ref().and_then(|s| s.meshes.get(&id)) {
        let world = frame.root.world_transform(id)?;
        for face in &mesh.triangles {
            let vertices = face.map(|i| {
                let p = mesh.vertices[i as usize];
                let xy = world * Point::new(p[0], p[1]);
                Vertex {
                    p: projection.camera_point([xy.x, xy.y, p[2]]),
                    uv: [0.; 2],
                }
            });
            let polygon = if projection.camera.enabled {
                clip(vertices.to_vec(), projection.near, projection.far)
            } else {
                vertices.to_vec()
            };
            points.extend(polygon.into_iter().map(|v| projection.screen(v.p)));
        }
    } else {
        let local = crate::transform::local_bounds(doc, frame, id, false)?;
        let world = frame.root.world_transform(id)?;
        let polygon = [
            [local.x0, local.y0],
            [local.x1, local.y0],
            [local.x1, local.y1],
            [local.x0, local.y1],
        ]
        .map(|p| {
            let p = world * Point::new(p[0], p[1]);
            Vertex {
                p: projection.camera_point([p.x, p.y, 0.]),
                uv: [0.; 2],
            }
        });
        let polygon = if projection.camera.enabled {
            clip(polygon.to_vec(), projection.near, projection.far)
        } else {
            polygon.to_vec()
        };
        points.extend(polygon.into_iter().map(|v| projection.screen(v.p)));
    }
    ensure!(!points.is_empty(), "Selected object is clipped");
    let mut r = Rect::new(points[0].x, points[0].y, points[0].x, points[0].y);
    for p in points {
        r = r.union_pt(p);
    }
    Ok(r)
}

#[cfg(test)]
mod tests {
    use super::*;
    fn scene() -> (Document, Id) {
        let mut d = Document::new("Depth", 160, 120).unwrap();
        History::default()
            .execute(
                &mut d,
                "Cube",
                SceneEdit::Geometry {
                    mesh: Geometry3D::cube(80.).unwrap(),
                    original: None,
                }
                .into(),
            )
            .unwrap();
        let id = *d
            .scene
            .spatial
            .as_ref()
            .unwrap()
            .meshes
            .keys()
            .next()
            .unwrap();
        d.scene
            .spatial
            .as_mut()
            .unwrap()
            .poses
            .get_mut(&id)
            .unwrap()
            .tilt = [0., 0.];
        (d, id)
    }
    #[test]
    fn shared_depth_resolves_intersecting_plane_and_mesh_instead_of_layer_order() {
        let (mut d, cube) = scene();
        let root = d.root.id;
        History::default()
            .execute(
                &mut d,
                "Plane",
                ArtEdit::Draw {
                    parent: root,
                    name: "Tilted plane".into(),
                    shape: DrawingShape::Rectangle {
                        from: [20., -40.],
                        to: [140., 160.],
                    },
                    fill: Some(Paint::Solid([0.8, 0.2, 0.1, 1.])),
                    outline: None,
                    style: None,
                }
                .into(),
            )
            .unwrap();
        let plane = d.root.children().unwrap().last().unwrap().id;
        d.scene.planes.insert(
            plane,
            DepthPlane {
                depth: -35.,
                keep_size: false,
            },
        );
        d.scene.spatial.as_mut().unwrap().poses.insert(
            plane,
            Pose3D {
                tilt: [1., 0.],
                pivot: [80., 60.],
                ..Default::default()
            },
        );
        d.validate().unwrap();
        let e = d.evaluate_frame(FrameTime::frame(0)).unwrap();
        let surface = resolve(&d, &e, false, true).unwrap();
        assert_eq!(surface.owners[35 * 160 + 80], plane);
        assert_eq!(surface.owners[85 * 160 + 80], cube);
        assert!(surface.depth[35 * 160 + 80] < 960.);
        assert!((surface.depth[85 * 160 + 80] - 960.).abs() < 0.01);
    }
    #[test]
    fn clipped_triangle_never_writes_depth_outside_near_far() {
        let mut d = Document::new("Clip", 96, 64).unwrap();
        let mesh = Geometry3D {
            name: "Triangle".into(),
            vertices: vec![[-1., -1., -15.], [1., -1., 10.], [0., 1., 10.]],
            triangles: vec![[0, 2, 1]],
            color: [0., 0.7, 0.6, 1.],
            double_sided: true,
        };
        History::default()
            .execute(
                &mut d,
                "Triangle",
                SceneEdit::Geometry {
                    mesh,
                    original: None,
                }
                .into(),
            )
            .unwrap();
        let id = *d
            .scene
            .spatial
            .as_ref()
            .unwrap()
            .meshes
            .keys()
            .next()
            .unwrap();
        d.scene.camera.distance = 100.;
        d.scene.planes.get_mut(&id).unwrap().depth = -80.;
        let s = d.scene.spatial.as_mut().unwrap();
        s.poses.get_mut(&id).unwrap().tilt = [0., 0.];
        s.near = 10.;
        s.far = 25.;
        let e = d.evaluate_frame(FrameTime::frame(0)).unwrap();
        let surface = resolve(&d, &e, false, true).unwrap();
        assert!(surface.owners.iter().any(|id| *id != 0));
        assert!(
            surface
                .depth
                .iter()
                .filter(|v| v.is_finite())
                .all(|v| *v >= 10. - 1e-3 && *v <= 25. + 1e-3)
        );
    }
    #[test]
    fn focal_plane_is_byte_exact_and_defocus_changes_rendered_detail() {
        let (mut d, cube) = scene();
        d.scene
            .spatial
            .as_mut()
            .unwrap()
            .poses
            .get_mut(&cube)
            .unwrap()
            .tilt = [0.2, 0.3];
        let e = d.evaluate_frame(FrameTime::frame(0)).unwrap();
        let sharp = resolve(&d, &e, false, true).unwrap();
        let s = d.scene.spatial.as_mut().unwrap();
        s.focus.enabled = true;
        s.focus.aperture = 32.;
        s.focus.distance = 1800.;
        let e = d.evaluate_frame(FrameTime::frame(0)).unwrap();
        let blurred = resolve(&d, &e, false, true).unwrap();
        assert_ne!(
            sharp.pixels.data_as_u8_slice(),
            blurred.pixels.data_as_u8_slice()
        );
        d.scene.spatial.as_mut().unwrap().focus.aperture = 0.;
        let e = d.evaluate_frame(FrameTime::frame(0)).unwrap();
        assert_eq!(
            resolve(&d, &e, false, true)
                .unwrap()
                .pixels
                .data_as_u8_slice(),
            sharp.pixels.data_as_u8_slice()
        );
    }
    #[test]
    fn camera_pick_and_export_use_the_same_visible_geometry() {
        let (d, id) = scene();
        let e = d.evaluate_frame(FrameTime::frame(0)).unwrap();
        assert_eq!(
            crate::picking::hit_frame(&d, &e, Point::new(80., 60.), 0.5).unwrap(),
            Some(id)
        );
        assert_eq!(
            crate::picking::hit_frame(&d, &e, Point::new(1., 1.), 0.5).unwrap(),
            None
        );
        let ops = operations(&d, &e, false, true).unwrap();
        let output = render::cpu(&ops, 160, 120, Affine::IDENTITY).unwrap();
        assert!(output.data_as_u8_slice()[((60 * 160 + 80) * 4) + 3] > 0);
    }
    #[test]
    fn root_visibility_and_opacity_apply_to_the_resolved_scene() {
        let (mut d, _) = scene();
        let e = d.evaluate_frame(FrameTime::frame(0)).unwrap();
        let full = resolve(&d, &e, false, true).unwrap();
        if let Content::Group { opacity, .. } = &mut d.root.content {
            *opacity = 0.5;
        }
        let e = d.evaluate_frame(FrameTime::frame(0)).unwrap();
        let half = resolve(&d, &e, false, true).unwrap();
        let i = (60 * 160 + 80) * 4;
        assert_eq!(half.pixels.data_as_u8_slice()[i + 3], 128);
        assert!(full.pixels.data_as_u8_slice()[i + 3] > half.pixels.data_as_u8_slice()[i + 3]);
        d.root.visible = false;
        let e = d.evaluate_frame(FrameTime::frame(0)).unwrap();
        let hidden = resolve(&d, &e, false, true).unwrap();
        assert!(hidden.owners.iter().all(|id| *id == 0));
        assert!(hidden.pixels.data_as_u8_slice().iter().all(|v| *v == 0));
    }
    #[test]
    fn constant_opaque_focus_blur_keeps_canvas_edges_opaque() {
        let mut p = Pixmap::new(24, 16);
        for pixel in p.data_as_u8_slice_mut().chunks_exact_mut(4) {
            pixel.copy_from_slice(&[224, 210, 180, 255]);
        }
        let filtered = blur(&p, 8);
        assert_eq!(filtered.data_as_u8_slice(), p.data_as_u8_slice());
    }
    #[test]
    fn reflected_geometry_keeps_outward_faces_and_material_shading() {
        let (mut d, id) = scene();
        let e = d.evaluate_frame(FrameTime::frame(0)).unwrap();
        let original = resolve(&d, &e, false, true).unwrap();
        d.root.find_mut(id).unwrap().transform =
            (Affine::translate((80., 60.)) * Affine::scale_non_uniform(-1., 1.)).as_coeffs();
        let e = d.evaluate_frame(FrameTime::frame(0)).unwrap();
        let reflected = resolve(&d, &e, false, true).unwrap();
        assert_eq!(
            reflected.pixels.data_as_u8_slice(),
            original.pixels.data_as_u8_slice()
        );
    }
    #[test]
    fn transparency_budget_reports_excess_instead_of_losing_fragments() {
        let mut r = Raster {
            width: 1,
            height: 1,
            samples: 1,
            buckets: vec![[EMPTY; 4]],
            work: 0,
        };
        for owner in 1..=4 {
            r.fragment(
                0,
                Fragment {
                    depth: owner as f32,
                    color: [50, 50, 50, 100],
                    owner,
                },
            )
            .unwrap();
        }
        assert!(
            r.fragment(
                0,
                Fragment {
                    depth: 5.,
                    color: [50, 50, 50, 100],
                    owner: 5
                }
            )
            .is_err()
        );
        r.fragment(
            0,
            Fragment {
                depth: 0.5,
                color: [255; 4],
                owner: 6,
            },
        )
        .unwrap();
        assert_eq!(r.buckets[0][0].owner, 6);
        assert_eq!(r.buckets[0][1].owner, 0);
    }
}
