use anyhow::{Result, ensure};
use scene_core::*;
use serde::Deserialize;

#[derive(Deserialize)]
struct V1Document {
    version: u32,
    name: String,
    width: u16,
    height: u16,
    root: V1Node,
    source_svg: String,
    source_nodes: Vec<SourceNode>,
    diagnostics: Vec<String>,
    rig: Rig,
    pose: Pose,
    keys: Vec<Key>,
}
#[derive(Deserialize)]
struct V1Node {
    id: u64,
    source_id: String,
    name: String,
    visible: bool,
    content: V1Content,
}
#[derive(Deserialize)]
enum V1Content {
    Group {
        opacity: f32,
        clip: Option<Curve>,
        children: Vec<V1Node>,
    },
    Path {
        curve: Curve,
        transform: Matrix,
        fill: Option<Paint>,
        outline: Option<Box<Outline>>,
        even_odd: bool,
        stroke_first: bool,
        bound: bool,
    },
    Image {
        png: Vec<u8>,
        transform: Matrix,
        width: u16,
        height: u16,
    },
}

pub fn migrate_json(bytes: &[u8]) -> Result<(Document, bool)> {
    let value: serde_json::Value = serde_json::from_slice(bytes)?;
    match value.get("version").and_then(|v| v.as_u64()) {
        Some(2..=20) => {
            let mut doc: Document = serde_json::from_value(value)?;
            let migrated = upgrade_document(&mut doc)?;
            doc.validate()?;
            Ok((doc, migrated))
        }
        Some(1) => {
            let old: V1Document = serde_json::from_value(value)?;
            ensure!(old.version == 1, "Not a version 1 project");
            fn highest(node: &V1Node) -> u64 {
                let mut id = node.id;
                if let V1Content::Group { children, .. } = &node.content {
                    for child in children {
                        id = id.max(highest(child));
                    }
                }
                id
            }
            let next = highest(&old.root)
                .checked_add(1)
                .ok_or_else(|| anyhow::anyhow!("Legacy IDs exceed supported range"))?;
            let mut doc = Document::new(&old.name, old.width, old.height)?;
            doc.ids.next = next;
            fn convert(old: V1Node, doc: &mut Document) -> Result<Node> {
                let mut transform = IDENTITY;
                let content = match old.content {
                    V1Content::Group {
                        opacity,
                        clip,
                        children,
                    } => Content::Group {
                        opacity,
                        clip: clip.map(|c| doc.add_geometry(&c)).transpose()?,
                        children: children
                            .into_iter()
                            .map(|c| convert(c, doc))
                            .collect::<Result<_>>()?,
                    },
                    V1Content::Path {
                        curve,
                        transform: t,
                        fill,
                        outline,
                        even_odd,
                        stroke_first,
                        bound,
                    } => {
                        transform = t;
                        Content::Path {
                            geometry: doc.add_geometry(&curve)?,
                            fill,
                            outline,
                            even_odd,
                            stroke_first,
                            bound,
                        }
                    }
                    V1Content::Image {
                        png,
                        transform: t,
                        width,
                        height,
                    } => {
                        transform = t;
                        Content::Image {
                            asset: doc.add_png(&old.name, png)?,
                            width,
                            height,
                        }
                    }
                };
                Ok(Node {
                    id: old.id,
                    source_id: old.source_id,
                    name: old.name,
                    visible: old.visible,
                    locked: false,
                    transform,
                    content,
                })
            }
            doc.root = convert(old.root, &mut doc)?;
            doc.source_svg = old.source_svg;
            doc.source_nodes = old.source_nodes;
            doc.diagnostics = old.diagnostics;
            doc.rig = old.rig;
            doc.pose = old.pose;
            doc.keys = old.keys;
            doc.diagnostics.push("Migrated from the M0 JSON schema. Save as a .riglab package to retain persistent geometry identities.".into());
            doc.adopt_legacy_rig_exact()?;
            doc.promote_pose_keys()?;
            doc.validate()?;
            Ok((doc, true))
        }
        _ => anyhow::bail!("Unsupported project schema; the original file has not been changed"),
    }
}

pub fn upgrade_document(doc: &mut Document) -> Result<bool> {
    if doc.version < 20 {
        ensure!(
            doc.scene.spatial.is_none()
                && doc.animation.tracks.values().all(|t| !matches!(
                    t.target,
                    Channel::LayerPitch(_)
                        | Channel::LayerYaw(_)
                        | Channel::LayerScaleZ(_)
                        | Channel::CameraFocus
                        | Channel::CameraAperture
                ))
                && doc
                    .controls
                    .actions
                    .values()
                    .all(|a| a.tracks.values().all(|t| !matches!(
                        t.target,
                        Channel::LayerPitch(_)
                            | Channel::LayerYaw(_)
                            | Channel::LayerScaleZ(_)
                            | Channel::CameraFocus
                            | Channel::CameraAperture
                    ))),
            "3D data/channels require schema 20"
        );
    }

    if doc.version < 19 {
        ensure!(
            doc.tracking
                .drafts
                .values()
                .all(|d| d.region.is_none() && d.samples.iter().all(|s| s.transform.is_none())),
            "Transform tracking requires schema 19"
        );
    }
    if doc.version < 18 {
        ensure!(
            doc.media.originals.is_empty()
                && doc.media.sources.is_empty()
                && doc.media.cues.values().all(|c| c.viseme.is_none()),
            "Original media and phonetic labels require schema 18"
        );
    }
    if doc.version < 17 {
        ensure!(
            doc.artwork.filters.is_empty()
                && doc
                    .artwork
                    .effects
                    .values()
                    .all(|e| e.mask.as_ref().is_none_or(|m| m.mode == MaskMode::Alpha)),
            "Layer filters and luminance masks require schema 17"
        );
    }
    if doc.version < 16 {
        ensure!(
            doc.characters.rigs.is_empty()
                && doc.controls.actions.values().all(|a| a.owner.is_none()),
            "Character ownership requires schema 16"
        );
    }
    match doc.version {
        2..=13 => {
            let mut raster = false;
            doc.root.visit(0, &mut |node, _| {
                raster |= matches!(node.content, Content::Raster { .. })
            });
            ensure!(
                !raster || doc.version == 13,
                "Raster paint layers require document schema 13"
            );
            ensure!(
                doc.artwork.texts.is_empty(),
                "Editable text requires document schema 14"
            );
            if doc.version == 2 {
                doc.adopt_legacy_rig_exact()?;
            }
            ensure!(
                doc.controls.meshes.values().all(|m| m.texture.is_none()),
                "Raster mesh data requires schema 15"
            );
            doc.version = 20;
            doc.promote_pose_keys()?;
            Ok(true)
        }
        14 => {
            ensure!(
                doc.controls.meshes.values().all(|m| m.texture.is_none()),
                "Raster mesh data requires schema 15"
            );
            doc.version = 20;
            Ok(true)
        }
        15 => {
            ensure!(
                doc.characters.rigs.is_empty()
                    && doc.controls.actions.values().all(|a| a.owner.is_none()),
                "Character ownership requires schema 16"
            );
            doc.version = 20;
            Ok(true)
        }
        16 => {
            doc.version = 20;
            Ok(true)
        }
        17 => {
            doc.version = 20;
            Ok(true)
        }
        18 => {
            doc.version = 20;
            Ok(true)
        }
        19 => {
            doc.version = 20;
            Ok(true)
        }
        20 => Ok(false),
        _ => anyhow::bail!("Unsupported document schema; the original file has not been changed"),
    }
}
