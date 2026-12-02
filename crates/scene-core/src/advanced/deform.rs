use super::*;
use kurbo::{Affine, BezPath, PathEl, Point, Vec2};
fn area(a: Point, b: Point, c: Point) -> f64 {
    (b - a).cross(c - a)
}
impl Mesh {
    pub fn validate_triangles(&self) -> Result<()> {
        let mut triangles = BTreeSet::new();
        for triangle in &self.triangles {
            ensure!(
                triangle.iter().all(|id| self.vertices.contains_key(id))
                    && triangle[0] != triangle[1]
                    && triangle[1] != triangle[2]
                    && triangle[0] != triangle[2]
                    && triangles.insert(*triangle),
                "Invalid or duplicate mesh triangle"
            );
            let rest = triangle.map(|id| point(self.vertices[&id].rest));
            let posed = triangle.map(|id| {
                let v = &self.vertices[&id];
                point(v.rest) + Vec2::new(v.offset[0], v.offset[1])
            });
            let original = area(rest[0], rest[1], rest[2]);
            let current = area(posed[0], posed[1], posed[2]);
            ensure!(
                original.abs() > 1e-8 && current / original > 1e-6,
                "Mesh '{}' folds or collapses a triangle",
                self.name
            );
        }
        Ok(())
    }
    pub fn has_motion(&self) -> bool {
        self.enabled && self.vertices.values().any(|v| v.offset != [0., 0.])
    }
    pub fn warp(&self, p: Point) -> Point {
        if !self.has_motion() {
            return p;
        }
        for triangle in &self.triangles {
            let vertices = triangle.map(|id| &self.vertices[&id]);
            let [a, b, c] = vertices.map(|v| point(v.rest));
            let denominator = area(a, b, c);
            let weights = [
                area(p, b, c) / denominator,
                area(p, c, a) / denominator,
                area(p, a, b) / denominator,
            ];
            if weights.iter().all(|w| *w >= -1e-8 && *w <= 1. + 1e-8) {
                return vertices
                    .iter()
                    .zip(weights)
                    .fold(Vec2::ZERO, |v, (p, w)| {
                        v + (point(p.rest) + Vec2::new(p.offset[0], p.offset[1])).to_vec2() * w
                    })
                    .to_point();
            }
        }
        p
    }
}
impl EvaluatedFrame {
    pub fn base(doc: &Document, mut root: Node, pose: BonePose) -> Self {
        doc.tracking.setup(&mut root);
        doc.characters.setup(&doc.controls, &mut root);
        Self {
            root,
            scene: doc.scene.clone(),
            pose,
            geometries: BTreeMap::new(),
            values: BTreeMap::new(),
            meshes: BTreeMap::new(),
            pins: Vec::new(),
            scales: BTreeMap::new(),
            diagnostics: Vec::new(),
            bindings: doc.skeleton.bindings.clone(),
            curvers: BTreeMap::new(),
            quads: BTreeMap::new(),
            paths: BTreeMap::new(),
            particles: BTreeMap::new(),
        }
    }
    pub fn geometry<'a>(&'a self, doc: &'a Document, node: NodeId) -> Result<&'a Geometry> {
        if let Some(g) = self.geometries.get(&node) {
            Ok(g)
        } else {
            node_geometry(doc, node)
        }
    }
    pub fn matrices(&self, doc: &Document) -> Result<BTreeMap<Id, Affine>> {
        let motion = doc.scene_motion(&self.root);
        let inverse = motion.inverse();
        let rest = doc.skeleton.rest_frames()?;
        let frames = doc.skeleton.frames_with_lengths(&self.pose, &self.scales)?;
        frames
            .into_iter()
            .map(|(id, frame)| {
                let character = self.character_matrix(doc, id)?;
                Ok((
                    id,
                    motion
                        * character
                        * frame
                        * Affine::scale_non_uniform(
                            self.scales.get(&id).copied().unwrap_or(1.),
                            1.,
                        )
                        * rest[&id].inverse()
                        * character.inverse()
                        * inverse,
                ))
            })
            .collect()
    }

    pub fn post_point(&self, doc: &Document, node: NodeId, p: Point) -> Result<Point> {
        let world = self.root.world_transform(node)?;
        let motion = doc.scene_motion(&self.root);
        let mut output = p;
        if let Some(mesh) = self.meshes.get(&node)
            && mesh.has_motion()
        {
            output = world * mesh.warp(world.inverse() * output);
        }
        if let Some(curver) = self.curvers.get(&node) {
            output = world * curver.warp(world.inverse() * output);
        }
        if let Some(quad) = self.quads.get(&node) {
            output = world * quad.warp(world.inverse() * output)?;
        }
        let source = motion.inverse() * output;
        let delta = self.pin_delta(doc, node, source)?;
        Ok(motion * (source + delta))
    }
    pub fn has_post_deformation(&self, node: NodeId) -> bool {
        self.curvers.contains_key(&node)
            || self.quads.contains_key(&node)
            || self.meshes.get(&node).is_some_and(Mesh::has_motion)
            || self
                .pins
                .iter()
                .any(|p| p.enabled && p.nodes.contains(&node) && p.position != p.rest)
    }
    pub fn post_path(&self, doc: &Document, node: NodeId, path: &BezPath) -> Result<BezPath> {
        if !self.has_post_deformation(node) {
            return Ok(path.clone());
        }
        let mut flat = Vec::new();
        kurbo::flatten(path.iter(), 0.15, |el| flat.push(el));
        let mut result = BezPath::new();
        let mut current = Point::ZERO;
        let mut start = Point::ZERO;
        for element in flat {
            match element {
                PathEl::MoveTo(p) => {
                    result.move_to(self.post_point(doc, node, p)?);
                    current = p;
                    start = p;
                }
                PathEl::LineTo(p) => {
                    let steps = (((p - current).hypot() / 2.).ceil() as usize).clamp(1, 8192);
                    for i in 1..=steps {
                        result.line_to(self.post_point(
                            doc,
                            node,
                            current.lerp(p, i as f64 / steps as f64),
                        )?);
                    }
                    current = p;
                }
                PathEl::ClosePath => {
                    let steps = (((start - current).hypot() / 2.).ceil() as usize).clamp(1, 8192);
                    for i in 1..=steps {
                        result.line_to(self.post_point(
                            doc,
                            node,
                            current.lerp(start, i as f64 / steps as f64),
                        )?);
                    }
                    result.close_path();
                    current = start;
                }
                _ => unreachable!(),
            }
        }
        Ok(result)
    }
    pub fn vector_path(&self, doc: &Document, node: NodeId) -> Result<BezPath> {
        if let Some(path) = self.paths.get(&node) {
            return Ok(path.clone());
        }
        let geometry = self.geometry(doc, node)?;
        let world = self.root.world_transform(node)?;
        let path = if let Some(binding) = self.bindings.get(&node) {
            Skin {
                geometry,
                binding,
                world,
                matrices: &self.matrices(doc)?,
            }
            .path()?
        } else {
            world * geometry.path()?
        };
        self.post_path(doc, node, &path)
    }
    pub fn outline_path(&self, doc: &Document, node: NodeId, outline: &BezPath) -> Result<BezPath> {
        let geometry = self.geometry(doc, node)?;
        let world = self.root.world_transform(node)?;
        let path = if let Some(binding) = self.bindings.get(&node) {
            Skin {
                geometry,
                binding,
                world,
                matrices: &self.matrices(doc)?,
            }
            .warped_outline(outline)?
        } else {
            world * outline
        };
        self.post_path(doc, node, &path)
    }
    pub fn control_point(&self, doc: &Document, node: NodeId, id: PointId) -> Result<Point> {
        let geometry = self.geometry(doc, node)?;
        let world = self.root.world_transform(node)?;
        let p = if let Some(binding) = self.bindings.get(&node) {
            Skin {
                geometry,
                binding,
                world,
                matrices: &self.matrices(doc)?,
            }
            .point(id)
        } else {
            world
                * point(
                    geometry
                        .points
                        .get(&id)
                        .context("Point is missing")?
                        .position,
                )
        };
        self.post_point(doc, node, p)
    }
}

impl EvaluatedFrame {
    pub fn stroke_path(&self, doc: &Document, node: Id, style: &kurbo::Stroke) -> Result<BezPath> {
        let world = self.root.world_transform(node)?;
        if let Some(path) = self.paths.get(&node) {
            let local = world.inverse() * path;
            return Ok(world * kurbo::stroke(local.iter(), style, &Default::default(), 0.15));
        }
        let local = self.geometry(doc, node)?.path()?;
        let expanded = kurbo::stroke(local.iter(), style, &Default::default(), 0.15);
        self.outline_path(doc, node, &expanded)
    }
}
