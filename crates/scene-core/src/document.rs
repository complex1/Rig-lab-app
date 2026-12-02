use crate::*;
use anyhow::{Context, Result, ensure};
use kurbo::Affine;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct Stop {
    pub offset: f32,
    pub rgba: [f32; 4],
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub enum Paint {
    Solid([f32; 4]),
    Linear {
        start: [f64; 2],
        end: [f64; 2],
        stops: Vec<Stop>,
        transform: Matrix,
        spread: u8,
    },
    Radial {
        center: [f64; 2],
        focus: [f64; 2],
        radius: f32,
        focal_radius: f32,
        stops: Vec<Stop>,
        transform: Matrix,
        spread: u8,
    },
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct Outline {
    pub paint: Paint,
    pub width: f64,
    pub cap: u8,
    pub join: u8,
    pub miter_limit: f64,
    pub dash: Vec<f64>,
    pub dash_offset: f64,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct SourceNode {
    pub index: u32,
    pub parent_index: Option<u32>,
    pub id: String,
    pub parent: Option<String>,
    pub tag: String,
    pub label: String,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct Asset {
    pub name: String,
    pub bytes: Vec<u8>,
}
pub fn asset_hash(bytes: &[u8]) -> String {
    format!("{:x}", Sha256::digest(bytes))
}
pub fn png_size(bytes: &[u8]) -> Result<(u16, u16)> {
    ensure!(
        bytes.len() >= 24 && &bytes[..8] == b"\x89PNG\r\n\x1a\n" && &bytes[12..16] == b"IHDR",
        "Asset is not a PNG image"
    );
    let width = u32::from_be_bytes(bytes[16..20].try_into()?);
    let height = u32::from_be_bytes(bytes[20..24].try_into()?);
    ensure!(
        width > 0 && height > 0 && width <= 4096 && height <= 4096,
        "PNG dimensions exceed 4096 pixels"
    );
    Ok((width as u16, height as u16))
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub enum Content {
    Raster {
        surface: RasterSurface,
    },
    Group {
        opacity: f32,
        clip: Option<GeometryId>,
        children: Vec<Node>,
    },
    Path {
        geometry: GeometryId,
        fill: Option<Paint>,
        outline: Option<Box<Outline>>,
        even_odd: bool,
        stroke_first: bool,
        bound: bool,
    },
    Image {
        asset: String,
        width: u16,
        height: u16,
    },
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct Node {
    pub id: NodeId,
    pub source_id: String,
    pub name: String,
    pub visible: bool,
    pub locked: bool,
    pub transform: Matrix,
    pub content: Content,
}
impl Node {
    pub fn world_transform(&self, id: NodeId) -> Result<Affine> {
        fn find(node: &Node, id: Id, parent: Affine) -> Option<Affine> {
            let world = parent * Affine::new(node.transform);
            if node.id == id {
                return Some(world);
            }
            if let Content::Group { children, .. } = &node.content {
                for child in children {
                    if let Some(world) = find(child, id, world) {
                        return Some(world);
                    }
                }
            }
            None
        }
        find(self, id, Affine::IDENTITY).context("Layer no longer exists")
    }

    pub fn visit(&self, depth: usize, f: &mut impl FnMut(&Node, usize)) {
        f(self, depth);
        if let Content::Group { children, .. } = &self.content {
            for child in children {
                child.visit(depth + 1, f);
            }
        }
    }
    pub fn find(&self, id: NodeId) -> Option<&Node> {
        if self.id == id {
            return Some(self);
        }
        if let Content::Group { children, .. } = &self.content {
            for child in children {
                if let Some(node) = child.find(id) {
                    return Some(node);
                }
            }
        }
        None
    }
    pub fn find_mut(&mut self, id: NodeId) -> Option<&mut Node> {
        if self.id == id {
            return Some(self);
        }
        if let Content::Group { children, .. } = &mut self.content {
            for child in children {
                if let Some(node) = child.find_mut(id) {
                    return Some(node);
                }
            }
        }
        None
    }
    pub fn children(&self) -> Result<&[Node]> {
        if let Content::Group { children, .. } = &self.content {
            Ok(children)
        } else {
            anyhow::bail!("Destination layer is not a group")
        }
    }
    pub fn children_mut(&mut self) -> Result<&mut Vec<Node>> {
        if let Content::Group { children, .. } = &mut self.content {
            Ok(children)
        } else {
            anyhow::bail!("Destination layer is not a group")
        }
    }
    pub fn references(&self) -> (BTreeSet<GeometryId>, BTreeSet<String>) {
        let mut geometries = BTreeSet::new();
        let mut assets = BTreeSet::new();
        self.visit(0, &mut |node, _| match &node.content {
            Content::Group { clip: Some(id), .. } => {
                geometries.insert(*id);
            }
            Content::Path { geometry, .. } => {
                geometries.insert(*geometry);
            }
            Content::Image { asset, .. } => {
                assets.insert(asset.clone());
            }
            _ => {}
        });
        (geometries, assets)
    }
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct Document {
    pub version: u32,
    pub document_id: String,
    pub ids: Ids,
    pub name: String,
    pub width: u16,
    pub height: u16,
    pub root: Node,
    pub geometries: BTreeMap<GeometryId, Geometry>,
    pub assets: BTreeMap<String, Asset>,
    pub source_svg: String,
    pub source_nodes: Vec<SourceNode>,
    pub diagnostics: Vec<String>,
    #[serde(default)]
    pub skeleton: Skeleton,
    #[serde(default)]
    pub characters: Characters,
    #[serde(default)]
    pub animation: Animation,
    #[serde(default)]
    pub controls: CharacterControls,
    #[serde(default)]
    pub artwork: Artwork,
    #[serde(default)]
    pub media: Media,
    #[serde(default)]
    pub motion: Motion,
    #[serde(default)]
    pub scene: SceneSettings,
    #[serde(default)]
    pub tracking: Tracking,
    #[serde(default)]
    pub color_output: crate::ColorOutput,
    pub rig: Rig,
    pub pose: Pose,
    pub keys: Vec<Key>,
}

impl Document {
    pub fn new(name: &str, width: u16, height: u16) -> Result<Self> {
        let mut ids = Ids::default();
        let root = Node {
            id: ids.allocate()?,
            source_id: String::new(),
            name: "Artwork".into(),
            visible: true,
            locked: false,
            transform: IDENTITY,
            content: Content::Group {
                opacity: 1.,
                clip: None,
                children: Vec::new(),
            },
        };
        Ok(Self {
            version: 20,
            document_id: uuid::Uuid::new_v4().to_string(),
            ids,
            name: name.into(),
            width,
            height,
            root,
            geometries: BTreeMap::new(),
            assets: BTreeMap::new(),
            source_svg: String::new(),
            source_nodes: Vec::new(),
            diagnostics: Vec::new(),
            skeleton: Skeleton::default(),
            characters: Characters::default(),
            animation: Animation::default(),
            controls: CharacterControls::default(),
            artwork: Artwork::default(),
            media: Media::default(),
            motion: Motion::default(),
            scene: SceneSettings::default(),
            tracking: Tracking::default(),
            color_output: crate::ColorOutput::default(),
            rig: Rig {
                origin: [width as f64 * 0.48, height as f64 * 0.46],
                upper: width as f64 * 0.15,
                lower: width as f64 * 0.15,
                blend: width as f64 * 0.035,
            },
            pose: Pose::default(),
            keys: Vec::new(),
        })
    }
    pub fn add_geometry(&mut self, curve: &Curve) -> Result<GeometryId> {
        let geometry = Geometry::from_curve(curve, &mut self.ids)?;
        let id = geometry.id;
        self.geometries.insert(id, geometry);
        Ok(id)
    }
    pub fn add_png(&mut self, name: &str, bytes: Vec<u8>) -> Result<String> {
        png_size(&bytes)?;
        let hash = asset_hash(&bytes);
        self.assets.entry(hash.clone()).or_insert(Asset {
            name: name.into(),
            bytes,
        });
        Ok(hash)
    }
    pub fn geometry(&self, id: GeometryId) -> Result<&Geometry> {
        self.geometries
            .get(&id)
            .with_context(|| format!("Missing geometry {id}"))
    }
    pub fn parent_of(&self, id: NodeId) -> Option<(NodeId, usize)> {
        let mut result = None;
        self.root.visit(0, &mut |node, _| {
            if let Content::Group { children, .. } = &node.content
                && let Some(index) = children.iter().position(|n| n.id == id)
            {
                result = Some((node.id, index));
            }
        });
        result
    }
    pub fn world_transform(&self, id: NodeId) -> Result<Affine> {
        self.root.world_transform(id)
    }
    pub fn effective_locked(&self, id: NodeId) -> bool {
        self.inherited_flag(id, true)
    }
    pub fn effective_visible(&self, id: NodeId) -> bool {
        self.inherited_flag(id, false)
    }
    fn inherited_flag(&self, id: NodeId, lock: bool) -> bool {
        fn find(node: &Node, id: Id, inherited: bool, lock: bool) -> Option<bool> {
            let value = if lock {
                inherited || node.locked
            } else {
                inherited && node.visible
            };
            if node.id == id {
                return Some(value);
            }
            if let Content::Group { children, .. } = &node.content {
                for child in children {
                    if let Some(v) = find(child, id, value, lock) {
                        return Some(v);
                    }
                }
            }
            None
        }
        find(&self.root, id, !lock, lock).unwrap_or(lock)
    }
    pub fn sample(&self, frame: f64) -> Pose {
        let Some(first) = self.keys.first() else {
            return self.pose;
        };
        if frame <= first.frame as f64 {
            return first.pose;
        }
        for pair in self.keys.windows(2) {
            if frame <= pair[1].frame as f64 {
                let t = (frame - pair[0].frame as f64) / (pair[1].frame - pair[0].frame) as f64;
                let t = t * t * (3. - 2. * t);
                return Pose {
                    shoulder: pair[0].pose.shoulder * (1. - t) + pair[1].pose.shoulder * t,
                    elbow: pair[0].pose.elbow * (1. - t) + pair[1].pose.elbow * t,
                };
            }
        }
        self.keys.last().unwrap().pose
    }
    pub fn stats(&self) -> (usize, usize) {
        let mut shapes = 0;
        self.root.visit(0, &mut |node, _| {
            if matches!(node.content, Content::Path { .. }) {
                shapes += 1;
            }
        });
        (
            shapes,
            self.geometries.values().map(|g| g.points.len()).sum(),
        )
    }
    pub fn validate(&self) -> Result<()> {
        self.validate_structure()?;
        self.media.validate_assets()?;
        self.tracking.validate_assets(self)?;
        let mut total = 0;
        for (id, asset) in &self.assets {
            total += asset.bytes.len();
            ensure!(
                asset.bytes.len() <= 32 * 1024 * 1024,
                "Image asset exceeds 32 MB"
            );
            ensure!(
                *id == asset_hash(&asset.bytes),
                "Asset checksum mismatch: {id}"
            );
            png_size(&asset.bytes)?;
        }
        ensure!(
            total <= 128 * 1024 * 1024,
            "Project image assets exceed 128 MB"
        );
        Ok(())
    }
    pub fn validate_structure(&self) -> Result<()> {
        ensure!(
            self.version == 20,
            "Unsupported document schema {}",
            self.version
        );
        uuid::Uuid::parse_str(&self.document_id).context("Invalid project identity")?;
        ensure!(
            self.width > 0 && self.height > 0 && self.width <= 4096 && self.height <= 4096,
            "Canvas dimensions must be 1–4096 pixels"
        );
        ensure!(
            self.name.len() <= 1024
                && self.source_svg.len() <= 8 * 1024 * 1024
                && self.source_nodes.len() <= 25_000,
            "Project metadata exceeds limits"
        );
        self.rig.validate()?;
        ensure!(
            self.pose.shoulder.is_finite() && self.pose.elbow.is_finite(),
            "Invalid pose"
        );
        ensure!(
            self.keys.windows(2).all(|p| p[0].frame < p[1].frame)
                && self
                    .keys
                    .iter()
                    .all(|k| k.pose.shoulder.is_finite() && k.pose.elbow.is_finite()),
            "Invalid keyframes"
        );
        ensure!(
            matches!(self.root.content, Content::Group { .. }),
            "Document root must be a group"
        );
        let mut used = BTreeSet::new();
        for (id, geometry) in &self.geometries {
            ensure!(*id == geometry.id, "Geometry key mismatch");
            geometry.validate()?;
            for id in geometry.all_ids() {
                ensure!(used.insert(id), "Duplicate entity ID {id}");
            }
        }
        fn validate_node(
            node: &Node,
            doc: &Document,
            depth: usize,
            parent: Affine,
            used: &mut BTreeSet<Id>,
        ) -> Result<()> {
            ensure!(
                depth <= 64 && node.id > 0 && used.insert(node.id),
                "Layer hierarchy or ID is invalid"
            );
            ensure!(node.name.len() <= 1024, "Layer name exceeds limit");
            validate_matrix(node.transform)?;
            let world = parent * Affine::new(node.transform);
            ensure!(
                world
                    .as_coeffs()
                    .iter()
                    .all(|v| v.is_finite() && v.abs() <= 1e12),
                "Combined layer transform exceeds bounds"
            );
            match &node.content {
                Content::Raster { surface } => surface.validate()?,
                Content::Group {
                    opacity,
                    clip,
                    children,
                } => {
                    ensure!(
                        opacity.is_finite() && (0. ..=1.).contains(opacity),
                        "Invalid group opacity"
                    );
                    if let Some(id) = clip {
                        doc.geometry(*id)?;
                    }
                    for child in children {
                        validate_node(child, doc, depth + 1, world, used)?;
                    }
                }
                Content::Path {
                    geometry,
                    fill,
                    outline,
                    ..
                } => {
                    doc.geometry(*geometry)?;
                    if let Some(paint) = fill {
                        validate_paint(paint)?;
                    }
                    if let Some(outline) = outline {
                        validate_paint(&outline.paint)?;
                        ensure!(
                            outline.width.is_finite()
                                && outline.width >= 0.
                                && outline.width <= 10000.
                                && outline.miter_limit.is_finite()
                                && outline.miter_limit >= 1.
                                && outline.dash_offset.is_finite()
                                && outline.dash.len() <= 1024
                                && outline.dash.iter().all(|v| v.is_finite() && *v >= 0.),
                            "Invalid stroke"
                        );
                    }
                }
                Content::Image {
                    asset,
                    width,
                    height,
                } => {
                    ensure!(
                        *width > 0 && *height > 0 && *width <= 4096 && *height <= 4096,
                        "Invalid image dimensions"
                    );
                    ensure!(
                        asset.len() == 64
                            && asset
                                .bytes()
                                .all(|b| b.is_ascii_hexdigit() && !b.is_ascii_uppercase())
                            && doc.assets.contains_key(asset),
                        "Missing image asset {asset}"
                    );
                }
            }
            Ok(())
        }
        validate_node(&self.root, self, 0, Affine::IDENTITY, &mut used)?;
        let mut raster_bytes = 0usize;
        let mut raster_layers = 0usize;
        self.root.visit(0, &mut |node, _| {
            if let Content::Raster { surface } = &node.content {
                raster_bytes += surface.canvas_bytes();
                raster_layers += 1;
            }
        });
        ensure!(
            raster_bytes <= RASTER_PROJECT_BYTES && raster_layers <= 64,
            "Raster canvases exceed the 64 MiB / 64-layer project budget"
        );
        self.skeleton.validate(self, &mut used)?;
        self.characters.validate(self, &mut used)?;
        self.controls.validate(self, &mut used)?;
        self.artwork.validate(self, &mut used)?;
        self.media.validate(self, &mut used)?;
        self.motion.validate(self, &mut used)?;
        self.scene.validate(self)?;
        self.tracking.validate(self, &mut used)?;
        self.animation.validate(self, &mut used)?;
        ensure!(
            used.len() <= 500_000
                && self.ids.next > *used.last().unwrap_or(&0)
                && self.ids.next < u64::MAX,
            "ID allocator or project complexity is invalid"
        );
        for (index, node) in self.source_nodes.iter().enumerate() {
            ensure!(
                node.index == index as u32
                    && node.parent_index.is_none_or(|parent| parent < node.index),
                "Invalid source provenance hierarchy"
            );
        }
        Ok(())
    }
}

pub fn validate_matrix(matrix: Matrix) -> Result<()> {
    ensure!(
        matrix
            .iter()
            .all(|v| v.is_finite() && v.abs() <= 1_000_000.)
            && Affine::new(matrix).determinant().abs() > 1e-12,
        "Singular or nonfinite layer transform"
    );
    Ok(())
}
pub(crate) fn validate_paint(paint: &Paint) -> Result<()> {
    let rgba = |v: &[f32; 4]| v.iter().all(|v| v.is_finite() && (0. ..=1.).contains(v));
    let check = |stops: &[Stop], matrix: Matrix, spread: u8| -> Result<()> {
        validate_matrix(matrix)?;
        ensure!(
            !stops.is_empty()
                && stops.len() <= 4096
                && spread <= 2
                && stops.iter().all(|s| s.offset.is_finite()
                    && (0. ..=1.).contains(&s.offset)
                    && rgba(&s.rgba))
                && stops.windows(2).all(|s| s[0].offset <= s[1].offset),
            "Invalid gradient"
        );
        Ok(())
    };
    match paint {
        Paint::Solid(v) => ensure!(rgba(v), "Invalid color"),
        Paint::Linear {
            start,
            end,
            stops,
            transform,
            spread,
        } => {
            ensure!(
                start
                    .iter()
                    .chain(end)
                    .all(|v| v.is_finite() && v.abs() <= 1e6),
                "Invalid linear gradient"
            );
            check(stops, *transform, *spread)?;
        }
        Paint::Radial {
            center,
            focus,
            radius,
            focal_radius,
            stops,
            transform,
            spread,
        } => {
            ensure!(
                center
                    .iter()
                    .chain(focus)
                    .all(|v| v.is_finite() && v.abs() <= 1e6)
                    && radius.is_finite()
                    && *radius > 0.
                    && *radius <= 1e6
                    && focal_radius.is_finite()
                    && *focal_radius >= 0.
                    && *focal_radius <= 1e6,
                "Invalid radial gradient"
            );
            check(stops, *transform, *spread)?;
        }
    }
    Ok(())
}
