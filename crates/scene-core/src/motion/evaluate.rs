use super::warp::{CurveMap, QuadMap, polyline_sample};
use super::*;
use i_overlay::{
    core::{fill_rule::FillRule, overlay_rule::OverlayRule},
    float::{simplify::SimplifyShape, single::SingleFloatOverlay},
};
use kurbo::{Affine, BezPath};
impl Motion {
    pub fn apply_variants(&self, _doc: &Document, frame: &mut EvaluatedFrame) -> Result<()> {
        for rig in self.rigs.values().filter(|r| r.enabled) {
            let child = match frame.values.get(&Channel::RigVariant(rig.id)) {
                Some(AnimValue::Choice(id)) => *id,
                _ => rig.selected,
            };
            if let Some(variant) = rig.variants.iter().find(|v| Some(v.child) == child) {
                frame.pose.extend(variant.pose.clone());
                if let Some(child) = frame.root.find(variant.child) {
                    frame.bindings.retain(|node, _| child.find(*node).is_none());
                }
                frame.bindings.extend(variant.bindings.clone());
            }
        }
        Ok(())
    }
    pub fn apply_boils(
        &self,
        doc: &Document,
        frame: &mut EvaluatedFrame,
        time: FrameTime,
    ) -> Result<()> {
        for b in self.boils.values().filter(|b| b.enabled) {
            let weight = match frame.values.get(&Channel::BoilAmount(b.id)) {
                Some(AnimValue::Scalar(x)) => *x,
                _ => 1.,
            };
            let source = node_geometry(doc, b.node)?;
            let offsets = super::simulation::boil_offsets(source, b, time);
            let geometry = frame
                .geometries
                .entry(b.node)
                .or_insert_with(|| source.clone());
            for (id, delta) in offsets {
                let p = &mut geometry.points.get_mut(&id).unwrap().position;
                p[0] += delta[0] * weight;
                p[1] += delta[1] * weight;
            }
        }
        Ok(())
    }
    pub fn finish(
        &self,
        doc: &Document,
        frame: &mut EvaluatedFrame,
        time: FrameTime,
    ) -> Result<()> {
        for c in self.curvers.values().filter(|c| c.enabled) {
            let mut c = c.clone();
            for i in 0..4 {
                if let Some(AnimValue::Vector(p)) = frame
                    .values
                    .get(&Channel::CurverPoint { id: c.id, index: i })
                {
                    c.curve[i as usize] = *p;
                }
            }
            frame.curvers.insert(c.node, CurveMap::new(c)?);
        }
        for q in self.quads.values().filter(|q| q.enabled) {
            let mut q = q.clone();
            for i in 0..4 {
                if let Some(AnimValue::Vector(p)) = frame
                    .values
                    .get(&Channel::QuadCorner { id: q.id, index: i })
                {
                    q.corners[i as usize] = *p;
                }
            }
            frame.quads.insert(q.node, QuadMap::new(q)?);
        }
        for f in self.followers.values().filter(|f| f.enabled) {
            let progress = match frame.values.get(&Channel::PathProgress(f.id)) {
                Some(AnimValue::Scalar(p)) => *p,
                _ => f.progress,
            };
            let path = frame.vector_path(doc, f.path)?;
            let (p, tangent) = polyline_sample(
                &path,
                if f.looping {
                    progress.rem_euclid(1.)
                } else {
                    progress
                },
            )?;
            let parent = doc.parent_of(f.node).unwrap().0;
            let parent_inverse = frame.root.world_transform(parent)?.inverse();
            let p = parent_inverse * p;
            let vector = parent_inverse * tangent.to_point();
            let origin = parent_inverse * kurbo::Point::ZERO;
            let tangent = vector - origin;
            let node = frame.root.find_mut(f.node).context("Path target missing")?;
            let mut matrix = node.transform;
            matrix[4] = 0.;
            matrix[5] = 0.;
            let linear = Affine::new(matrix);
            let rotation = if f.align {
                let v = linear.inverse() * tangent.to_point();
                v.y.atan2(v.x) + f.angle
            } else {
                f.angle
            };
            let linear = linear * Affine::rotate(rotation);
            node.transform = linear.as_coeffs();
            node.transform[4] = p.x + f.offset[0];
            node.transform[5] = p.y + f.offset[1];
        }
        for c in self.combinations.values().filter(|c| c.enabled) {
            let mut result: Vec<Vec<Vec<[f64; 2]>>> = Vec::new();
            for (i, source) in c.sources.iter().enumerate() {
                let path = frame.vector_path(doc, *source)?;
                let contours = flatten_contours(&path);
                ensure!(
                    contours.iter().map(Vec::len).sum::<usize>() <= 20000,
                    "Shape combination input exceeds 20,000 flattened vertices"
                );
                let even_odd = matches!(
                    doc.root.find(*source).unwrap().content,
                    Content::Path { even_odd: true, .. }
                );
                let normalized = contours.simplify_shape(if even_odd {
                    FillRule::EvenOdd
                } else {
                    FillRule::NonZero
                });
                if i == 0 {
                    result = normalized;
                } else {
                    let rule = match c.operation {
                        CombineOp::Union => OverlayRule::Union,
                        CombineOp::Intersection => OverlayRule::Intersect,
                        CombineOp::Difference => OverlayRule::Difference,
                        CombineOp::Xor => OverlayRule::Xor,
                    };
                    result = result.overlay(&normalized, rule, FillRule::NonZero);
                }
            }
            ensure!(
                result.iter().flatten().map(Vec::len).sum::<usize>() <= 50000,
                "Shape combination output exceeds 50,000 vertices"
            );
            let mut path = BezPath::new();
            for contour in result.into_iter().flatten() {
                if let Some(first) = contour.first() {
                    path.move_to(point(*first));
                    for p in &contour[1..] {
                        path.line_to(point(*p));
                    }
                    path.close_path();
                }
            }
            frame.paths.insert(c.output, path);
            if c.hide_sources {
                for source in &c.sources {
                    frame.root.find_mut(*source).unwrap().visible = false;
                }
            }
        }
        for c in self.combinations.values().filter(|c| !c.enabled) {
            if let Some(n) = frame.root.find_mut(c.output) {
                n.visible = false;
            }
        }
        frame.particles = self.particles_at(doc, time)?;
        for r in self.rigs.values().filter(|r| r.enabled) {
            let selected = match frame.values.get(&Channel::RigVariant(r.id)) {
                Some(AnimValue::Choice(id)) => *id,
                _ => r.selected,
            };
            for child in frame.root.find_mut(r.group).unwrap().children_mut()? {
                child.visible &= Some(child.id) == selected;
            }
        }
        Ok(())
    }
}
