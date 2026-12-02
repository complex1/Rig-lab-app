//! Raster mesh coordinates are local pixels; UVs address the unchanged source image.
use crate::*;
use anyhow::{Context, Result, ensure};
use kurbo::{Point, Vec2};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct TextureMapping {
    pub width: u16,
    pub height: u16,
    pub uv: BTreeMap<Id, [f64; 2]>,
    pub weights: BTreeMap<Id, Vec<Influence>>,
}
pub fn texture_size(doc: &Document, node: Id) -> Result<(u16, u16)> {
    match &doc
        .root
        .find(node)
        .context("Texture layer is missing")?
        .content
    {
        Content::Image { width, height, .. } => Ok((*width, *height)),
        Content::Raster { surface } => Ok((surface.width, surface.height)),
        _ => anyhow::bail!("Select a raster paint layer or imported image"),
    }
}
pub fn triangle_area(a: Point, b: Point, c: Point) -> f64 {
    (b - a).cross(c - a)
}
pub fn barycentric(p: Point, t: [Point; 3]) -> Option<[f64; 3]> {
    let den = triangle_area(t[0], t[1], t[2]);
    if den.abs() < 1e-10 {
        return None;
    }
    let weights = [
        triangle_area(p, t[1], t[2]) / den,
        triangle_area(p, t[2], t[0]) / den,
        triangle_area(p, t[0], t[1]) / den,
    ];
    weights
        .iter()
        .all(|w| *w >= -1e-9 && *w <= 1. + 1e-9)
        .then_some(weights)
}
fn crossing(a: Point, b: Point, c: Point, d: Point) -> bool {
    let side = |a, b, p| triangle_area(a, b, p);
    let (ac, ad, ca, cb) = (side(a, b, c), side(a, b, d), side(c, d, a), side(c, d, b));
    if ac * ad < -1e-12 && ca * cb < -1e-12 {
        return true;
    }
    let on = |a: Point, b: Point, p: Point, v: f64| {
        v.abs() < 1e-9
            && p.x >= a.x.min(b.x) - 1e-9
            && p.x <= a.x.max(b.x) + 1e-9
            && p.y >= a.y.min(b.y) - 1e-9
            && p.y <= a.y.max(b.y) + 1e-9
    };
    on(a, b, c, ac) || on(a, b, d, ad) || on(c, d, a, ca) || on(c, d, b, cb)
}
impl Mesh {
    pub fn edges(&self) -> BTreeMap<(Id, Id), usize> {
        let mut edges = BTreeMap::new();
        for [a, b, c] in &self.triangles {
            for (a, b) in [(*a, *b), (*b, *c), (*c, *a)] {
                *edges.entry((a.min(b), a.max(b))).or_default() += 1;
            }
        }
        edges
    }
    fn no_crossings(&self, points: &BTreeMap<Id, Point>) -> Result<()> {
        let edges: Vec<_> = self.edges().into_keys().collect();
        for (i, &(a, b)) in edges.iter().enumerate() {
            for &(c, d) in &edges[i + 1..] {
                if [a, b].contains(&c) || [a, b].contains(&d) {
                    continue;
                }
                ensure!(
                    !crossing(points[&a], points[&b], points[&c], points[&d]),
                    "Raster mesh '{}' has crossing edges; reduce the deformation",
                    self.name
                );
            }
        }
        Ok(())
    }
    pub fn validate_texture(&self, doc: &Document) -> Result<()> {
        let Some(t) = &self.texture else {
            return Ok(());
        };
        ensure!(
            self.vertices.len() <= 256 && self.triangles.len() <= 512,
            "Raster meshes allow 256 vertices / 512 triangles"
        );
        ensure!(
            texture_size(doc, self.node)? == (t.width, t.height),
            "Raster mesh source dimensions changed"
        );
        ensure!(
            t.uv.len() == self.vertices.len()
                && self.vertices.keys().all(|id| t.uv.contains_key(id)),
            "Raster mesh UV identities do not match vertices"
        );
        ensure!(
            doc.motion.quads.values().all(|q| q.node != self.node)
                && doc.motion.curvers.values().all(|q| q.node != self.node),
            "Remove the four-corner/curve warp before using a raster mesh"
        );
        let points: BTreeMap<_, _> = t.uv.iter().map(|(id, p)| (*id, point(*p))).collect();
        ensure!(
            points.values().all(|p| p.x.is_finite()
                && p.y.is_finite()
                && (0. ..=1.).contains(&p.x)
                && (0. ..=1.).contains(&p.y)),
            "UV coordinates must be finite within the source image"
        );
        ensure!(
            self.vertices
                .iter()
                .all(
                    |(id, v)| (t.uv[id][0] * t.width as f64 - v.rest[0]).abs() < 1e-7
                        && (t.uv[id][1] * t.height as f64 - v.rest[1]).abs() < 1e-7
                ),
            "Raster UVs must match their source pixel coordinates"
        );
        let mut area = 0.;
        let mut used = BTreeSet::new();
        let mut faces = BTreeSet::new();
        for face in &self.triangles {
            let mut canonical = *face;
            canonical.sort();
            ensure!(faces.insert(canonical), "Duplicate raster mesh face");
            let p = face.map(|id| points[&id]);
            let a = triangle_area(p[0], p[1], p[2]);
            ensure!(a > 1e-10, "Raster mesh UV triangle folds or collapses");
            area += a;
            used.extend(face.iter().copied());
        }
        ensure!(
            used.len() == self.vertices.len() && (area - 2.).abs() < 1e-7,
            "Raster mesh must cover the complete source image without unused vertices"
        );
        for ((a, b), count) in self.edges() {
            ensure!(count <= 2, "Non-manifold raster mesh edge");
            if count == 1 {
                let a = points[&a];
                let b = points[&b];
                ensure!(
                    (a.x == 0. && b.x == 0.)
                        || (a.x == 1. && b.x == 1.)
                        || (a.y == 0. && b.y == 0.)
                        || (a.y == 1. && b.y == 1.),
                    "Source boundary vertices must stay on their image edge"
                );
            }
        }
        self.no_crossings(&points)?;
        for (id, weights) in &t.weights {
            ensure!(
                self.vertices.contains_key(id) && !weights.is_empty() && weights.len() <= 8,
                "Invalid raster vertex weight inventory"
            );
            let mut bones = BTreeSet::new();
            ensure!(
                weights
                    .iter()
                    .all(|i| doc.skeleton.bones.contains_key(&i.bone)
                        && bones.insert(i.bone)
                        && i.weight.is_finite()
                        && i.weight > 0.)
                    && (weights.iter().map(|i| i.weight).sum::<f64>() - 1.).abs() < 1e-8,
                "Raster vertex weights must use existing bones and sum to 1"
            );
        }
        Ok(())
    }
    pub fn validate_texture_pose(&self) -> Result<()> {
        self.validate_triangles()?;
        if self.texture_identity() {
            return Ok(());
        }
        let points: BTreeMap<_, _> = self
            .vertices
            .iter()
            .map(|(id, v)| (*id, point(v.rest) + Vec2::new(v.offset[0], v.offset[1])))
            .collect();
        self.no_crossings(&points)?;
        let bounds = points
            .values()
            .fold(None, |b: Option<kurbo::Rect>, p| {
                Some(b.map_or(kurbo::Rect::from_points(*p, *p), |b| b.union_pt(*p)))
            })
            .unwrap();
        let bounds = kurbo::Rect::new(
            bounds.x0.floor(),
            bounds.y0.floor(),
            bounds.x1.ceil(),
            bounds.y1.ceil(),
        );
        ensure!(
            bounds.width() > 0.
                && bounds.height() > 0.
                && bounds.width() <= 4096.
                && bounds.height() <= 4096.
                && bounds.area() <= 4_194_304.,
            "Raster mesh output exceeds 4096 px per side / 4 megapixels"
        );
        let mut work = 0.;
        for face in &self.triangles {
            let p = face.map(|id| points[&id]);
            let b = p
                .iter()
                .fold(kurbo::Rect::from_points(p[0], p[0]), |b, p| b.union_pt(*p));
            work += (b.x1.ceil() - b.x0.floor()) * (b.y1.ceil() - b.y0.floor()) * 4.;
        }
        ensure!(
            work <= 134_217_728.,
            "Raster mesh resampling exceeds 128 million subpixel candidates"
        );
        Ok(())
    }
    pub fn texture_identity(&self) -> bool {
        self.texture.as_ref().is_some_and(|t| {
            self.vertices.iter().all(|(id, v)| {
                v.offset == [0., 0.]
                    && (t.uv[id][0] * t.width as f64 - v.rest[0]).abs() < 1e-9
                    && (t.uv[id][1] * t.height as f64 - v.rest[1]).abs() < 1e-9
            })
        })
    }
    pub fn texture_source(&self, p: Point) -> Option<Point> {
        let t = self.texture.as_ref()?;
        for face in &self.triangles {
            let tri = face.map(|id| {
                let v = &self.vertices[&id];
                point(v.rest) + Vec2::new(v.offset[0], v.offset[1])
            });
            if let Some(w) = barycentric(p, tri) {
                let uv = face.iter().zip(w).fold(Vec2::ZERO, |sum, (id, w)| {
                    sum + point(t.uv[id]).to_vec2() * w
                });
                return Some(Point::new(uv.x * t.width as f64, uv.y * t.height as f64));
            }
        }
        None
    }
}
impl EvaluatedFrame {
    pub fn texture_vertex_position(
        &self,
        doc: &Document,
        mesh: &Mesh,
        vertex: Id,
        offset: [f64; 2],
    ) -> Result<Point> {
        let world = self.root.world_transform(mesh.node)?;
        let v = mesh
            .vertices
            .get(&vertex)
            .context("Texture vertex missing")?;
        let original = world * (point(v.rest) + Vec2::new(offset[0], offset[1]));
        let t = mesh.texture.as_ref().context("Texture mapping missing")?;
        let posed = if let Some(weights) = t.weights.get(&vertex) {
            let matrices = self.matrices(doc)?;
            weights
                .iter()
                .fold(Vec2::ZERO, |sum, i| {
                    sum + (matrices[&i.bone] * original).to_vec2() * i.weight
                })
                .to_point()
        } else {
            original
        };
        let motion = doc.scene_motion(&self.root);
        let base = motion.inverse() * posed;
        let delta = self.pin_delta(doc, mesh.node, base)?;
        Ok(motion * (base + delta))
    }
    pub fn finish_texture_meshes(&mut self, doc: &Document) -> Result<()> {
        let ids: Vec<_> = self
            .meshes
            .iter()
            .filter(|(_, m)| m.texture.is_some())
            .map(|(id, _)| *id)
            .collect();
        let mut warped_pixels = 0.;
        for node in ids {
            let world = self.root.world_transform(node)?;
            let inverse = world.inverse();
            let source = self.meshes[&node].clone();
            let mut updates = Vec::new();
            for (id, v) in &source.vertices {
                let local = inverse * self.texture_vertex_position(doc, &source, *id, v.offset)?;
                let mut offset = [local.x - v.rest[0], local.y - v.rest[1]];
                for c in &mut offset {
                    if c.abs() < 1e-10 {
                        *c = 0.;
                    }
                }
                updates.push((*id, offset));
            }
            let mesh = self.meshes.get_mut(&node).unwrap();
            for (id, offset) in updates {
                mesh.vertices.get_mut(&id).unwrap().offset = offset;
            }
            mesh.validate_texture_pose()?;
            if !mesh.texture_identity() {
                let bounds = mesh
                    .vertices
                    .values()
                    .fold(None, |b: Option<kurbo::Rect>, v| {
                        let p = point(v.rest) + Vec2::new(v.offset[0], v.offset[1]);
                        Some(b.map_or(kurbo::Rect::from_points(p, p), |b| b.union_pt(p)))
                    })
                    .unwrap();
                warped_pixels +=
                    (bounds.x1.ceil() - bounds.x0.floor()) * (bounds.y1.ceil() - bounds.y0.floor());
                ensure!(
                    warped_pixels <= 16_777_216.,
                    "Raster mesh frame exceeds the combined 16 megapixel deformation budget"
                );
            }
        }
        Ok(())
    }
}
