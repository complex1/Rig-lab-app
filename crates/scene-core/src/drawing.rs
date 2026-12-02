use crate::*;
use anyhow::{Context, Result, ensure};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct ArtStyle {
    pub id: Id,
    pub name: String,
    pub fill: Option<Paint>,
    pub outline: Option<Box<Outline>>,
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct Exposure {
    pub id: Id,
    pub frame: u32,
    pub cell: Option<NodeId>,
}
#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq)]
pub struct DrawingLayer {
    pub exposures: Vec<Exposure>,
}
impl DrawingLayer {
    pub fn sample(&self, time: FrameTime) -> Option<NodeId> {
        self.exposures
            .iter()
            .rev()
            .find(|e| e.frame as f64 <= time.as_f64())
            .and_then(|e| e.cell)
    }
}
#[derive(Clone, Copy, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
pub enum LayerBlend {
    #[default]
    Normal,
    Multiply,
    Screen,
    Overlay,
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct AlphaMask {
    #[serde(default)]
    pub mode: MaskMode,
    pub source: NodeId,
    pub inverted: bool,
}
#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq)]
pub struct GroupEffect {
    pub blend: LayerBlend,
    pub mask: Option<AlphaMask>,
}
#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq)]
pub struct Artwork {
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub filters: BTreeMap<Id, Vec<LayerEffect>>,
    #[serde(default)]
    pub texts: BTreeMap<NodeId, TextObject>,
    pub styles: BTreeMap<Id, ArtStyle>,
    pub links: BTreeMap<NodeId, Id>,
    pub drawings: BTreeMap<NodeId, DrawingLayer>,
    pub effects: BTreeMap<NodeId, GroupEffect>,
}
pub fn validate_outline(outline: &Outline) -> Result<()> {
    crate::document::validate_paint(&outline.paint)?;
    ensure!(
        outline.width.is_finite()
            && (0. ..=10000.).contains(&outline.width)
            && outline.miter_limit.is_finite()
            && outline.miter_limit >= 1.
            && outline.cap <= 2
            && outline.join <= 2
            && outline.dash_offset.is_finite()
            && outline.dash.len() <= 1024
            && outline.dash.iter().all(|v| v.is_finite() && *v >= 0.),
        "Invalid style stroke"
    );
    Ok(())
}
impl Artwork {
    pub fn validate(&self, doc: &Document, used: &mut BTreeSet<Id>) -> Result<()> {
        self.validate_filters(doc, used)?;
        ensure!(
            self.texts.len() <= 256,
            "At most 256 editable text layers are supported"
        );
        for (node, text) in &self.texts {
            let geometry = node_geometry(doc, *node)?;
            text.validate(&text_geometry_curve(geometry)?)?;
            let mut users = 0;
            doc.root.visit(0, &mut |n, _| {
                if matches!(n.content, Content::Path { geometry: g, .. } | Content::Group { clip: Some(g), .. } if g == geometry.id) { users += 1; }
            });
            ensure!(
                users == 1,
                "Editable text owns its glyph outlines. Convert to outlines before sharing geometry"
            );
            let impact = topology_impact(doc, *node)?;
            ensure!(
                impact.point_tracks
                    + impact.action_point_tracks
                    + impact.correctives
                    + impact.weighted_bindings
                    == 0,
                "Convert text to outlines before adding point animation, correctives or weighted bindings"
            );
            ensure!(
                !doc.motion.combinations.values().any(|c| c.output == *node),
                "A live Boolean result cannot also be editable text"
            );
        }
        ensure!(
            self.styles.len() <= 1024 && self.drawings.len() <= 256 && self.effects.len() <= 1024,
            "Artwork count limit exceeded"
        );
        for (id, s) in &self.styles {
            ensure!(
                *id == s.id && *id > 0 && used.insert(*id) && s.name.len() <= 1024,
                "Invalid style identity or name"
            );
            if let Some(p) = &s.fill {
                crate::document::validate_paint(p)?;
            }
            if let Some(o) = &s.outline {
                validate_outline(o)?;
            }
        }
        for (node, style) in &self.links {
            ensure!(
                self.styles.contains_key(style)
                    && doc
                        .root
                        .find(*node)
                        .is_some_and(|n| matches!(n.content, Content::Path { .. })),
                "Invalid style link"
            );
        }
        let mut total = 0;
        for (group, drawing) in &self.drawings {
            let children = doc
                .root
                .find(*group)
                .context("Drawing layer is missing")?
                .children()?;
            ensure!(
                children
                    .iter()
                    .all(|n| matches!(n.content, Content::Group { .. })),
                "Drawing layers contain cell groups; place artwork inside a cell"
            );
            ensure!(
                !doc.controls.switches.contains_key(group)
                    && self.effects.get(group).is_none_or(|e| e.mask.is_none()),
                "Drawing layers cannot also be switches or masked groups"
            );
            ensure!(
                drawing
                    .exposures
                    .windows(2)
                    .all(|p| p[0].frame < p[1].frame),
                "Exposure positions must be unique and sorted"
            );
            total += drawing.exposures.len();
            for e in &drawing.exposures {
                ensure!(
                    e.id > 0
                        && used.insert(e.id)
                        && e.frame < MAX_FRAME
                        && e.cell.is_none_or(|id| children
                            .iter()
                            .any(|c| c.id == id && matches!(c.content, Content::Group { .. }))),
                    "Invalid exposure identity, frame, or cell"
                );
            }
        }
        ensure!(total <= 100000, "Too many drawing exposures");
        for (group, effect) in &self.effects {
            let children = doc
                .root
                .find(*group)
                .context("Compositing group is missing")?
                .children()?;
            if let Some(mask) = &effect.mask {
                ensure!(
                    children.iter().any(|n| n.id == mask.source),
                    "Mask must reference a direct child of its group"
                );
            }
        }
        Ok(())
    }
    pub fn apply_styles(&self, root: &mut Node) {
        for (node, style) in &self.links {
            if let Some(s) = self.styles.get(style)
                && let Some(Node {
                    content: Content::Path { fill, outline, .. },
                    ..
                }) = root.find_mut(*node)
            {
                *fill = s.fill.clone();
                *outline = s.outline.clone();
            }
        }
    }
    pub fn expose(&self, root: &mut Node, time: FrameTime) -> Result<()> {
        for (group, drawing) in &self.drawings {
            let selected = drawing.sample(time);
            for child in root
                .find_mut(*group)
                .context("Drawing layer is missing")?
                .children_mut()?
            {
                child.visible &= Some(child.id) == selected;
            }
        }
        Ok(())
    }
    pub fn prune(&mut self, root: &Node) {
        self.filters.retain(|id, _| root.find(*id).is_some());
        self.texts.retain(|id, _| root.find(*id).is_some());
        self.links.retain(|id, _| root.find(*id).is_some());
        self.drawings.retain(|id, d| {
            let Some(n) = root.find(*id) else {
                return false;
            };
            let Ok(children) = n.children() else {
                return false;
            };
            for e in &mut d.exposures {
                if e.cell
                    .is_some_and(|id| !children.iter().any(|c| c.id == id))
                {
                    e.cell = None;
                }
            }
            true
        });
        self.effects.retain(|id, e| {
            let Some(n) = root.find(*id) else {
                return false;
            };
            if e.mask.as_ref().is_some_and(|m| n.find(m.source).is_none()) {
                e.mask = None;
            }
            true
        });
    }
}

#[derive(Clone, Debug)]
pub enum DrawingShape {
    Brush {
        samples: Vec<crate::InkSample>,
        style: crate::InkStyle,
    },
    Rectangle {
        from: [f64; 2],
        to: [f64; 2],
    },
    Ellipse {
        from: [f64; 2],
        to: [f64; 2],
    },
    Polyline {
        points: Vec<[f64; 2]>,
        closed: bool,
        smooth: bool,
    },
}
impl DrawingShape {
    pub fn curve(&self) -> Result<Curve> {
        let curve = match self {
            Self::Brush { samples, style } => return crate::ink_curve(samples, *style),
            Self::Rectangle { from, to } => Curve(vec![
                CurveCommand::Move(*from),
                CurveCommand::Line([to[0], from[1]]),
                CurveCommand::Line(*to),
                CurveCommand::Line([from[0], to[1]]),
                CurveCommand::Close,
            ]),
            Self::Ellipse { from, to } => {
                let (cx, cy) = ((from[0] + to[0]) / 2., (from[1] + to[1]) / 2.);
                let (rx, ry) = ((to[0] - from[0]).abs() / 2., (to[1] - from[1]).abs() / 2.);
                ensure!(rx > 0.01 && ry > 0.01, "Ellipse is too small");
                let k = 0.5522847498307936;
                Curve(vec![
                    CurveCommand::Move([cx + rx, cy]),
                    CurveCommand::Cubic(
                        [cx + rx, cy + k * ry],
                        [cx + k * rx, cy + ry],
                        [cx, cy + ry],
                    ),
                    CurveCommand::Cubic(
                        [cx - k * rx, cy + ry],
                        [cx - rx, cy + k * ry],
                        [cx - rx, cy],
                    ),
                    CurveCommand::Cubic(
                        [cx - rx, cy - k * ry],
                        [cx - k * rx, cy - ry],
                        [cx, cy - ry],
                    ),
                    CurveCommand::Cubic(
                        [cx + k * rx, cy - ry],
                        [cx + rx, cy - k * ry],
                        [cx + rx, cy],
                    ),
                    CurveCommand::Close,
                ])
            }
            Self::Polyline {
                points,
                closed,
                smooth,
            } => {
                ensure!(
                    points.len() >= 2 && points.len() <= 4096,
                    "Draw 2–4096 points"
                );
                let mut commands = vec![CurveCommand::Move(points[0])];
                if *smooth {
                    for i in 0..points.len() - 1 {
                        let a = point(points[i.saturating_sub(1)]);
                        let b = point(points[i]);
                        let c = point(points[i + 1]);
                        let d = point(points[(i + 2).min(points.len() - 1)]);
                        let h1 = b + (c - a) / 6.;
                        let h2 = c - (d - b) / 6.;
                        commands.push(CurveCommand::Cubic(
                            [h1.x, h1.y],
                            [h2.x, h2.y],
                            points[i + 1],
                        ));
                    }
                } else {
                    commands.extend(points[1..].iter().copied().map(CurveCommand::Line));
                }
                if *closed {
                    commands.push(CurveCommand::Close);
                }
                Curve(commands)
            }
        };
        ensure!(curve.0.len() <= 4100, "Drawing is too complex");
        Ok(curve)
    }
}
