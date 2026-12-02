use crate::*;
use anyhow::{Context, Result, ensure};
use kurbo::{Affine, Point};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
pub const FOCAL_LENGTH: f64 = 1000.;
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct Camera {
    pub enabled: bool,
    pub position: [f64; 2],
    pub zoom: f64,
    pub roll: f64,
    pub distance: f64,
}
impl Default for Camera {
    fn default() -> Self {
        Self {
            enabled: false,
            position: [0., 0.],
            zoom: 1.,
            roll: 0.,
            distance: FOCAL_LENGTH,
        }
    }
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct DepthPlane {
    pub depth: f64,
    pub keep_size: bool,
}
impl Default for DepthPlane {
    fn default() -> Self {
        Self {
            depth: 0.,
            keep_size: true,
        }
    }
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct SceneSettings {
    pub camera: Camera,
    pub planes: BTreeMap<Id, DepthPlane>,
    pub sort_depth: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub spatial: Option<Scene3D>,
}
impl Default for SceneSettings {
    fn default() -> Self {
        Self {
            camera: Camera::default(),
            planes: BTreeMap::new(),
            sort_depth: true,
            spatial: None,
        }
    }
}
impl Camera {
    pub fn validate(&self) -> Result<()> {
        ensure!(
            valid_value(&Channel::CameraPosition, &AnimValue::Vector(self.position))
                && valid_value(&Channel::CameraZoom, &AnimValue::Scalar(self.zoom))
                && valid_value(&Channel::CameraRoll, &AnimValue::Angle(self.roll))
                && valid_value(&Channel::CameraDistance, &AnimValue::Scalar(self.distance)),
            "Invalid camera settings"
        );
        Ok(())
    }
    pub fn projection(&self, width: u16, height: u16, plane: &DepthPlane) -> Result<Affine> {
        if !self.enabled {
            return Ok(Affine::IDENTITY);
        }
        self.validate()?;
        ensure!(
            self.distance + plane.depth >= 10.,
            "A plane crosses the camera near limit (distance + depth must be at least 10)"
        );
        let center = (width as f64 / 2., height as f64 / 2.);
        let perspective = self.zoom * FOCAL_LENGTH / (self.distance + plane.depth);
        let compensation = if plane.keep_size {
            (FOCAL_LENGTH + plane.depth) / FOCAL_LENGTH
        } else {
            1.
        };
        Ok(Affine::translate(center)
            * Affine::scale(perspective)
            * Affine::rotate(-self.roll)
            * Affine::translate((-self.position[0], -self.position[1]))
            * Affine::scale(compensation)
            * Affine::translate((-center.0, -center.1)))
    }
}
impl Document {
    pub fn plane_owner(&self, node: Id) -> Result<Id> {
        self.root
            .children()?
            .iter()
            .find(|n| n.find(node).is_some())
            .map(|n| n.id)
            .context("Choose a layer inside a root-level plane")
    }
}
impl SceneSettings {
    pub fn validate(&self, doc: &Document) -> Result<()> {
        self.camera.validate()?;
        ensure!(
            self.planes.len() <= 1024,
            "At most 1024 depth planes are supported"
        );
        for (node, p) in &self.planes {
            ensure!(
                doc.parent_of(*node).is_some_and(|p| p.0 == doc.root.id),
                "Depth belongs to root-level layers; remove depth before reparenting"
            );
            ensure!(
                valid_value(&Channel::LayerDepth(*node), &AnimValue::Scalar(p.depth)),
                "Invalid plane depth"
            );
            if self.camera.enabled && !self.spatial.as_ref().is_some_and(|s| s.enabled) {
                self.camera.projection(doc.width, doc.height, p)?;
            }
        }
        if let Some(spatial) = &self.spatial {
            spatial.validate(doc)?;
        }
        self.validate_compositing(doc)
    }
    fn validate_compositing(&self, doc: &Document) -> Result<()> {
        if !self.camera.enabled {
            return Ok(());
        }
        ensure!(
            !matches!(doc.root.content, Content::Group { clip: Some(_), .. })
                && doc
                    .artwork
                    .effects
                    .get(&doc.root.id)
                    .is_none_or(|e| e.mask.is_none()),
            "Place root clips/masks inside a depth-plane group before enabling the camera"
        );
        ensure!(
            !doc.motion
                .emitters
                .values()
                .any(|e| e.enabled && e.group == doc.root.id),
            "Place root particles inside their own depth-plane group"
        );
        for c in doc.motion.combinations.values().filter(|c| c.enabled) {
            let plane = |id| -> Result<DepthPlane> {
                Ok(self
                    .planes
                    .get(&doc.plane_owner(id)?)
                    .cloned()
                    .unwrap_or_default())
            };
            let output = plane(c.output)?;
            for source in &c.sources {
                ensure!(
                    plane(*source)? == output,
                    "Boolean inputs and output must share depth; group them in one plane"
                );
            }
        }
        Ok(())
    }
    pub fn evaluate(&self, doc: &Document, frame: &mut EvaluatedFrame) -> Result<()> {
        let mut settings = self.clone();
        for (c, v) in &frame.values {
            match (c, v) {
                (Channel::CameraPosition, AnimValue::Vector(p)) => settings.camera.position = *p,
                (Channel::CameraZoom, AnimValue::Scalar(v)) => settings.camera.zoom = *v,
                (Channel::CameraRoll, AnimValue::Angle(v)) => settings.camera.roll = *v,
                (Channel::CameraDistance, AnimValue::Scalar(v)) => settings.camera.distance = *v,
                (Channel::CameraFocus, AnimValue::Scalar(v)) => {
                    settings
                        .spatial
                        .as_mut()
                        .context("3D camera missing")?
                        .focus
                        .distance = *v;
                }
                (Channel::CameraAperture, AnimValue::Scalar(v)) => {
                    settings
                        .spatial
                        .as_mut()
                        .context("3D camera missing")?
                        .focus
                        .aperture = *v;
                }
                (Channel::LayerPitch(id), AnimValue::Angle(v))
                | (Channel::LayerYaw(id), AnimValue::Angle(v)) => {
                    let p = settings
                        .spatial
                        .as_mut()
                        .and_then(|s| s.poses.get_mut(id))
                        .context("3D pose missing")?;
                    p.tilt[usize::from(matches!(c, Channel::LayerYaw(_)))] = *v;
                }
                (Channel::LayerScaleZ(id), AnimValue::Scalar(v)) => {
                    settings
                        .spatial
                        .as_mut()
                        .and_then(|s| s.poses.get_mut(id))
                        .context("3D pose missing")?
                        .z_scale = *v;
                }
                (Channel::LayerDepth(id), AnimValue::Scalar(v)) => {
                    settings
                        .planes
                        .get_mut(id)
                        .context("Depth plane missing")?
                        .depth = *v
                }
                _ => {}
            }
        }
        settings.validate(doc)?;
        frame.scene = settings;
        Ok(())
    }
    pub fn prune(&mut self, doc: &Document) {
        self.planes
            .retain(|id, _| doc.parent_of(*id).is_some_and(|p| p.0 == doc.root.id));
        if let Some(s) = &mut self.spatial {
            s.poses.retain(|id, _| self.planes.contains_key(id));
            s.meshes.retain(|id, _| s.poses.contains_key(id));
        }
    }
}
impl EvaluatedFrame {
    pub fn projection(&self, doc: &Document, node: Id) -> Result<Affine> {
        if !self.scene.camera.enabled {
            return Ok(Affine::IDENTITY);
        }
        let plane = if node == doc.root.id {
            DepthPlane::default()
        } else {
            self.scene
                .planes
                .get(&doc.plane_owner(node)?)
                .cloned()
                .unwrap_or_default()
        };
        self.scene.camera.projection(doc.width, doc.height, &plane)
    }
    pub fn projected_point(&self, doc: &Document, node: Id, p: Point) -> Result<Point> {
        if self.spatial_active() {
            self.plane_projection(doc, node)?.project(p)
        } else {
            Ok(self.projection(doc, node)? * p)
        }
    }
    pub fn ordered_children<'a>(&self, doc: &Document, node: &'a Node) -> Result<Vec<&'a Node>> {
        let mut children: Vec<_> = node.children()?.iter().collect();
        if self.scene.camera.enabled && self.scene.sort_depth && node.id == doc.root.id {
            children.sort_by(|a, b| {
                let depth = |id| self.scene.planes.get(&id).map_or(0., |p| p.depth);
                let (a, b) = (depth(a.id), depth(b.id));
                if a == b {
                    std::cmp::Ordering::Equal
                } else {
                    b.total_cmp(&a)
                }
            });
        }
        Ok(children)
    }
}
