//! Versioned, bounded 3D scene data and shared camera geometry.
use crate::*;
use anyhow::{Context, Result, ensure};
use kurbo::Point;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
pub type Vec3 = [f64; 3];
pub fn cross3(a: Vec3, b: Vec3) -> Vec3 {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}
pub fn sub3(a: Vec3, b: Vec3) -> Vec3 {
    std::array::from_fn(|i| a[i] - b[i])
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct Pose3D {
    pub tilt: [f64; 2],
    pub pivot: [f64; 2],
    pub z_scale: f64,
    pub double_sided: bool,
}
impl Default for Pose3D {
    fn default() -> Self {
        Self {
            tilt: [0.; 2],
            pivot: [0.; 2],
            z_scale: 1.,
            double_sided: true,
        }
    }
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct Geometry3D {
    pub name: String,
    pub vertices: Vec<Vec3>,
    pub triangles: Vec<[u32; 3]>,
    pub color: [f32; 4],
    pub double_sided: bool,
}
impl Geometry3D {
    pub fn cube(size: f64) -> Result<Self> {
        ensure!(
            size.is_finite() && (1. ..=2000.).contains(&size),
            "Cube size must be 1–2000 scene units"
        );
        let s = size / 2.;
        Ok(Self {
            name: "Cube".into(),
            vertices: vec![
                [-s, -s, -s],
                [s, -s, -s],
                [s, s, -s],
                [-s, s, -s],
                [-s, -s, s],
                [s, -s, s],
                [s, s, s],
                [-s, s, s],
            ],
            triangles: vec![
                [0, 2, 1],
                [0, 3, 2],
                [4, 5, 6],
                [4, 6, 7],
                [0, 1, 5],
                [0, 5, 4],
                [3, 7, 6],
                [3, 6, 2],
                [0, 4, 7],
                [0, 7, 3],
                [1, 2, 6],
                [1, 6, 5],
            ],
            color: [0.08, 0.65, 0.57, 1.],
            double_sided: false,
        })
    }
    pub fn validate(&self) -> Result<()> {
        ensure!(
            self.name.len() <= 1024
                && (3..=4096).contains(&self.vertices.len())
                && (1..=8192).contains(&self.triangles.len()),
            "Geometry supports 3–4096 vertices / 1–8192 triangles"
        );
        ensure!(
            self.vertices
                .iter()
                .flatten()
                .all(|v| v.is_finite() && v.abs() <= 10000.),
            "Geometry coordinates must be finite and within 10,000 units"
        );
        ensure!(
            self.color
                .iter()
                .all(|v| v.is_finite() && (0. ..=1.).contains(v))
                && self.color[3] == 1.,
            "3D materials require opaque sRGB colors"
        );
        for t in &self.triangles {
            ensure!(
                t.iter().all(|i| (*i as usize) < self.vertices.len()),
                "Geometry face index is out of bounds"
            );
            let n = cross3(
                sub3(self.vertices[t[1] as usize], self.vertices[t[0] as usize]),
                sub3(self.vertices[t[2] as usize], self.vertices[t[0] as usize]),
            );
            ensure!(
                n.iter().map(|v| v * v).sum::<f64>() > 1e-12,
                "Geometry contains a collapsed triangle"
            );
        }
        Ok(())
    }
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct Focus3D {
    pub enabled: bool,
    pub distance: f64,
    pub aperture: f64,
}
impl Default for Focus3D {
    fn default() -> Self {
        Self {
            enabled: false,
            distance: 1000.,
            aperture: 0.,
        }
    }
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct Scene3D {
    pub version: u32,
    pub enabled: bool,
    pub near: f64,
    pub far: f64,
    pub poses: BTreeMap<Id, Pose3D>,
    pub meshes: BTreeMap<Id, Geometry3D>,
    pub focus: Focus3D,
}
impl Default for Scene3D {
    fn default() -> Self {
        Self {
            version: 1,
            enabled: true,
            near: 10.,
            far: 20000.,
            poses: BTreeMap::new(),
            meshes: BTreeMap::new(),
            focus: Focus3D::default(),
        }
    }
}
impl Scene3D {
    pub fn validate(&self, doc: &Document) -> Result<()> {
        ensure!(self.version == 1, "Unsupported 3D scene version");
        ensure!(
            self.near.is_finite()
                && self.far.is_finite()
                && (1. ..=1000.).contains(&self.near)
                && self.far > self.near + 1.
                && self.far <= 30000.,
            "Choose valid near/far clipping distances"
        );
        ensure!(
            self.poses.len() <= 64 && self.meshes.len() <= 16,
            "3D supports 64 poses / 16 geometry objects"
        );
        ensure!(
            self.focus.distance.is_finite()
                && (1. ..=30000.).contains(&self.focus.distance)
                && self.focus.aperture.is_finite()
                && (0. ..=64.).contains(&self.focus.aperture),
            "Invalid focus distance/aperture"
        );
        for (id, p) in &self.poses {
            ensure!(
                doc.parent_of(*id).is_some_and(|p| p.0 == doc.root.id)
                    && doc.scene.planes.contains_key(id),
                "3D poses require a configured root-level depth plane"
            );
            ensure!(
                p.tilt.iter().all(|v| v.is_finite() && v.abs() <= 1e6)
                    && p.pivot.iter().all(|v| v.is_finite() && v.abs() <= 1e6)
                    && p.z_scale.is_finite()
                    && (0.001..=1000.).contains(&p.z_scale),
                "Invalid 3D rotation/pivot/scale"
            );
        }
        let mut triangles = 0;
        for (id, m) in &self.meshes {
            m.validate()?;
            triangles += m.triangles.len();
            let n = doc.root.find(*id).context("3D geometry owner missing")?;
            ensure!(
                self.poses.contains_key(id)
                    && matches!(&n.content,Content::Group{children,clip:None,..}if children.is_empty()),
                "3D geometry needs its own empty root group"
            );
            ensure!(
                !doc.artwork.effects.contains_key(id)
                    && doc.artwork.filters.get(id).is_none_or(Vec::is_empty),
                "3D geometry does not support layer masks/blends/filters; use its material and focus controls"
            );
        }
        ensure!(triangles <= 16384, "3D scene exceeds 16,384 triangles");
        if self.enabled {
            ensure!(
                matches!(&doc.root.content, Content::Group { clip: None, .. })
                    && doc
                        .artwork
                        .effects
                        .get(&doc.root.id)
                        .is_none_or(|e| e.mask.is_none()),
                "Put root clips/masks inside individual planes for 3D"
            );
            ensure!(
                doc.root.children()?.len() <= 64,
                "3D compositing supports at most 64 root planes; group artwork into planes"
            );
            ensure!(
                doc.width <= 2048 && doc.height <= 2048,
                "3D raster canvas supports up to 2048 × 2048; resize the scene first"
            );
            ensure!(
                doc.scene.sort_depth,
                "Enable depth sorting for the 3D renderer"
            );
            ensure!(
                doc.artwork
                    .filters
                    .get(&doc.root.id)
                    .is_none_or(Vec::is_empty),
                "Put document-root filters inside individual planes for 3D"
            );
            for root in doc.root.children()? {
                ensure!(
                    doc.artwork
                        .effects
                        .get(&root.id)
                        .is_none_or(|e| e.blend == LayerBlend::Normal),
                    "3D root planes use Normal blend; put other blend modes inside a plane group"
                );
            }
            for c in doc.motion.combinations.values().filter(|c| c.enabled) {
                for source in &c.sources {
                    ensure!(
                        self.poses.get(&doc.plane_owner(*source)?)
                            == self.poses.get(&doc.plane_owner(c.output)?),
                        "Boolean sources/output must share a 3D pose"
                    );
                }
            }
        }
        Ok(())
    }
}
/// Camera coordinates use X right, Y down, positive Z away. Perspective divides by depth.
#[derive(Clone, Debug)]
pub struct PlaneProjection {
    pub matrix: [f64; 12],
    pub camera: Camera,
    pub center: [f64; 2],
    pub near: f64,
    pub far: f64,
}
impl PlaneProjection {
    pub fn camera_point(&self, p: Vec3) -> Vec3 {
        let m = self.matrix;
        [
            m[0] * p[0] + m[1] * p[1] + m[2] * p[2] + m[3],
            m[4] * p[0] + m[5] * p[1] + m[6] * p[2] + m[7],
            m[8] * p[0] + m[9] * p[1] + m[10] * p[2] + m[11],
        ]
    }
    pub fn screen(&self, p: Vec3) -> Point {
        let factor = if self.camera.enabled {
            self.camera.zoom * FOCAL_LENGTH / p[2]
        } else {
            1.
        };
        Point::new(
            self.center[0] + p[0] * factor,
            self.center[1] + p[1] * factor,
        )
    }
    pub fn project(&self, p: Point) -> Result<Point> {
        let p = self.camera_point([p.x, p.y, 0.]);
        ensure!(
            !self.camera.enabled || (p[2] >= self.near && p[2] <= self.far),
            "Point is outside the camera clipping interval"
        );
        Ok(self.screen(p))
    }
    pub fn unproject(&self, p: Point) -> Result<Point> {
        let m = self.matrix;
        let (x, y) = if self.camera.enabled {
            (
                (p.x - self.center[0]) / (self.camera.zoom * FOCAL_LENGTH),
                (p.y - self.center[1]) / (self.camera.zoom * FOCAL_LENGTH),
            )
        } else {
            (p.x - self.center[0], p.y - self.center[1])
        };
        let (a, b, c, d, e, f) = if self.camera.enabled {
            (
                m[0] - x * m[8],
                m[1] - x * m[9],
                x * m[11] - m[3],
                m[4] - y * m[8],
                m[5] - y * m[9],
                y * m[11] - m[7],
            )
        } else {
            (m[0], m[1], x - m[3], m[4], m[5], y - m[7])
        };
        let det = a * e - b * d;
        ensure!(
            det.is_finite() && det.abs() > 1e-10,
            "Plane is edge-on to the camera"
        );
        let p = Point::new((c * e - b * f) / det, (a * f - c * d) / det);
        self.project(p)?;
        Ok(p)
    }
}
impl EvaluatedFrame {
    pub fn spatial_active(&self) -> bool {
        self.scene.spatial.as_ref().is_some_and(|s| s.enabled)
    }
    pub fn plane_projection(&self, doc: &Document, node: Id) -> Result<PlaneProjection> {
        let owner = doc.plane_owner(node)?;
        let depth = self.scene.planes.get(&owner).cloned().unwrap_or_default();
        let scene = self.scene.spatial.as_ref();
        let mesh = scene.is_some_and(|s| s.meshes.contains_key(&owner));
        let pose = scene
            .and_then(|s| s.poses.get(&owner))
            .cloned()
            .unwrap_or_default();
        // World editing leaves 2D artwork flat; geometry remains an orthographic 3D preview.
        let [rx, ry] = if self.scene.camera.enabled || mesh {
            pose.tilt
        } else {
            [0., 0.]
        };
        let (sx, cx) = rx.sin_cos();
        let (sy, cy) = ry.sin_cos();
        let rotate = |p: Vec3| -> Vec3 {
            let [x, y, z] = p;
            let (y, z) = (cx * y - sx * z, sx * y + cx * z);
            [cy * x + sy * z, y, -sy * x + cy * z]
        };
        let k = if self.scene.camera.enabled && depth.keep_size {
            (FOCAL_LENGTH + depth.depth) / FOCAL_LENGTH
        } else {
            1.
        };
        let center = [doc.width as f64 / 2., doc.height as f64 / 2.];
        let camera = &self.scene.camera;
        let roll = if camera.enabled { -camera.roll } else { 0. };
        let (sin, cos) = roll.sin_cos();
        let basis = |p: Vec3| {
            let p = rotate(p);
            [cos * p[0] - sin * p[1], sin * p[0] + cos * p[1], p[2]]
        };
        let a = basis([k, 0., 0.]);
        let b = basis([0., k, 0.]);
        let c = basis([0., 0., pose.z_scale]);
        let translate = basis([-k * pose.pivot[0], -k * pose.pivot[1], 0.]);
        let pan = if camera.enabled {
            camera.position
        } else {
            [0., 0.]
        };
        let origin = [
            k * (pose.pivot[0] - center[0]) - pan[0],
            k * (pose.pivot[1] - center[1]) - pan[1],
        ];
        let tx = cos * origin[0] - sin * origin[1] + translate[0];
        let ty = sin * origin[0] + cos * origin[1] + translate[1];
        let (near, far) = scene.map_or((10., 20000.), |s| (s.near, s.far));
        Ok(PlaneProjection {
            matrix: [
                a[0],
                b[0],
                c[0],
                tx,
                a[1],
                b[1],
                c[1],
                ty,
                a[2],
                b[2],
                c[2],
                camera.distance + depth.depth + translate[2],
            ],
            camera: camera.clone(),
            center,
            near,
            far,
        })
    }
    pub fn unprojected_point(&self, doc: &Document, node: Id, p: Point) -> Result<Point> {
        if self.spatial_active() {
            self.plane_projection(doc, node)?.unproject(p)
        } else {
            Ok(self.projection(doc, node)?.inverse() * p)
        }
    }
}
