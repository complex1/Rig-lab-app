use crate::model::*;
use anyhow::{Context, Result, bail, ensure};
use std::collections::{HashMap, HashSet};
use vello_cpu::kurbo::Affine;

pub const DEMO: &str = include_str!("../../../fixtures/courier.svg");
pub const FIDELITY: &str = include_str!("../../../fixtures/fidelity.svg");

pub fn affine(t: usvg::Transform) -> Affine {
    Affine::new([
        t.sx as f64,
        t.ky as f64,
        t.kx as f64,
        t.sy as f64,
        t.tx as f64,
        t.ty as f64,
    ])
}

pub fn curve(path: &usvg::tiny_skia_path::Path) -> Curve {
    use usvg::tiny_skia_path::PathSegment;
    let mut result = Vec::new();
    let mut current = [0., 0.];
    for segment in path.segments() {
        let point = |p: usvg::tiny_skia_path::Point| [p.x as f64, p.y as f64];
        match segment {
            PathSegment::MoveTo(p) => {
                current = point(p);
                result.push(Command::Move(current));
            }
            PathSegment::LineTo(p) => {
                current = point(p);
                result.push(Command::Line(current));
            }
            PathSegment::QuadTo(a, p) => {
                let (a, p) = (point(a), point(p));
                let c1 = [
                    current[0] + (a[0] - current[0]) * 2. / 3.,
                    current[1] + (a[1] - current[1]) * 2. / 3.,
                ];
                let c2 = [
                    p[0] + (a[0] - p[0]) * 2. / 3.,
                    p[1] + (a[1] - p[1]) * 2. / 3.,
                ];
                result.push(Command::Cubic(c1, c2, p));
                current = p;
            }
            PathSegment::CubicTo(a, b, p) => {
                result.push(Command::Cubic(point(a), point(b), point(p)));
                current = point(p);
            }
            PathSegment::Close => result.push(Command::Close),
        }
    }
    Curve(result)
}

fn transformed(curve: Curve, transform: Affine) -> Curve {
    let point = |p| {
        let p = transform * crate::model::point(p);
        [p.x, p.y]
    };
    Curve(
        curve
            .0
            .into_iter()
            .map(|command| match command {
                Command::Move(p) => Command::Move(point(p)),
                Command::Line(p) => Command::Line(point(p)),
                Command::Cubic(a, b, p) => Command::Cubic(point(a), point(b), point(p)),
                Command::Close => Command::Close,
            })
            .collect(),
    )
}

fn rgba(color: usvg::Color, opacity: f32) -> [f32; 4] {
    [
        color.red as f32 / 255.,
        color.green as f32 / 255.,
        color.blue as f32 / 255.,
        opacity,
    ]
}

fn stops(base: &usvg::BaseGradient, opacity: f32) -> Vec<Stop> {
    base.stops()
        .iter()
        .map(|stop| Stop {
            offset: stop.offset().get(),
            rgba: rgba(stop.color(), stop.opacity().get() * opacity),
        })
        .collect()
}

fn spread(method: usvg::SpreadMethod) -> u8 {
    match method {
        usvg::SpreadMethod::Pad => 0,
        usvg::SpreadMethod::Repeat => 1,
        usvg::SpreadMethod::Reflect => 2,
    }
}

fn paint(paint: &usvg::Paint, opacity: f32) -> Result<Paint> {
    Ok(match paint {
        usvg::Paint::Color(color) => Paint::Solid(rgba(*color, opacity)),
        usvg::Paint::LinearGradient(g) => Paint::Linear {
            start: [g.x1() as f64, g.y1() as f64],
            end: [g.x2() as f64, g.y2() as f64],
            stops: stops(g, opacity),
            transform: affine(g.transform()).as_coeffs(),
            spread: spread(g.spread_method()),
        },
        usvg::Paint::RadialGradient(g) => Paint::Radial {
            center: [g.cx() as f64, g.cy() as f64],
            focus: [g.fx() as f64, g.fy() as f64],
            radius: g.r().get(),
            focal_radius: g.fr().get(),
            stops: stops(g, opacity),
            transform: affine(g.transform()).as_coeffs(),
            spread: spread(g.spread_method()),
        },
        usvg::Paint::Pattern(_) => bail!("Pattern paint is outside the prototype import subset"),
    })
}

struct Importer {
    document: Document,
    labels: HashMap<String, String>,
    bound: HashSet<String>,
}

impl Importer {
    fn node(&mut self, source_id: &str, visible: bool, content: Content) -> Node {
        let id = self
            .document
            .ids
            .allocate()
            .expect("fresh SVG import IDs stay within the parser limit");
        let name = self.labels.get(source_id).cloned().unwrap_or_else(|| {
            if source_id.is_empty() {
                format!("Item {}", id)
            } else {
                source_id.to_string()
            }
        });
        Node {
            id,
            source_id: source_id.into(),
            name,
            visible,
            locked: false,
            transform: IDENTITY,
            content,
        }
    }

    fn group(&mut self, group: &usvg::Group) -> Result<Node> {
        ensure!(
            group.mask().is_none() && group.filters().is_empty(),
            "Masks and filters are outside this prototype's editable subset"
        );
        ensure!(
            group.blend_mode() == usvg::BlendMode::Normal,
            "Non-normal blend modes are not implemented in this prototype"
        );
        let clip = if let Some(clip) = group.clip_path() {
            ensure!(
                clip.clip_path().is_none(),
                "Nested clip references are not supported yet"
            );
            let mut paths = Vec::new();
            collect_clip(clip.root(), &mut paths)?;
            ensure!(
                paths.len() == 1,
                "Prototype clip paths must contain exactly one visible path"
            );
            let path = paths[0];
            ensure!(
                path.fill()
                    .is_none_or(|fill| fill.rule() == usvg::FillRule::NonZero),
                "Even-odd clipping is not supported yet"
            );
            Some(self.document.add_geometry(&transformed(
                curve(path.data()),
                affine(clip.transform()) * affine(path.abs_transform()),
            ))?)
        } else {
            None
        };
        let mut children = Vec::new();
        for node in group.children() {
            children.push(match node {
                usvg::Node::Group(child) => self.group(child)?,
                usvg::Node::Path(path) => {
                    let fill = path
                        .fill()
                        .map(|fill| paint(fill.paint(), fill.opacity().get()))
                        .transpose()?;
                    let outline = path
                        .stroke()
                        .map(|stroke| -> Result<Outline> {
                            ensure!(
                                stroke.linejoin() != usvg::LineJoin::MiterClip,
                                "Miter-clip strokes are not supported yet"
                            );
                            Ok(Outline {
                                paint: paint(stroke.paint(), stroke.opacity().get())?,
                                width: stroke.width().get() as f64,
                                cap: match stroke.linecap() {
                                    usvg::LineCap::Butt => 0,
                                    usvg::LineCap::Round => 1,
                                    usvg::LineCap::Square => 2,
                                },
                                join: match stroke.linejoin() {
                                    usvg::LineJoin::Round => 1,
                                    usvg::LineJoin::Bevel => 2,
                                    _ => 0,
                                },
                                miter_limit: stroke.miterlimit().get() as f64,
                                dash: stroke
                                    .dasharray()
                                    .unwrap_or_default()
                                    .iter()
                                    .map(|v| *v as f64)
                                    .collect(),
                                dash_offset: stroke.dashoffset() as f64,
                            })
                        })
                        .transpose()?;
                    let geometry = self.document.add_geometry(&curve(path.data()))?;
                    let mut node = self.node(
                        path.id(),
                        path.is_visible(),
                        Content::Path {
                            geometry,
                            fill,
                            outline: outline.map(Box::new),
                            even_odd: path
                                .fill()
                                .is_some_and(|fill| fill.rule() == usvg::FillRule::EvenOdd),
                            stroke_first: path.paint_order() == usvg::PaintOrder::StrokeAndFill,
                            bound: self.bound.contains(path.id()),
                        },
                    );
                    node.transform = (affine(group.abs_transform()).inverse()
                        * affine(path.abs_transform()))
                    .as_coeffs();
                    node
                }
                usvg::Node::Image(image) => {
                    let usvg::ImageKind::PNG(data) = image.kind() else {
                        bail!("Only embedded PNG images are supported in this prototype");
                    };
                    ensure!(
                        image.size().width() <= 4096. && image.size().height() <= 4096.,
                        "Image exceeds 4096 pixels"
                    );
                    let asset = self.document.add_png(image.id(), data.as_ref().to_vec())?;
                    let mut node = self.node(
                        image.id(),
                        image.is_visible(),
                        Content::Image {
                            asset,
                            width: image.size().width() as u16,
                            height: image.size().height() as u16,
                        },
                    );
                    node.transform = (affine(group.abs_transform()).inverse()
                        * affine(image.abs_transform()))
                    .as_coeffs();
                    node
                }
                _ => {
                    bail!("This prototype requires text to be converted to outlines before import")
                }
            });
        }
        let mut node = self.node(
            group.id(),
            true,
            Content::Group {
                opacity: group.opacity().get(),
                clip,
                children,
            },
        );
        node.transform = affine(group.transform()).as_coeffs();
        Ok(node)
    }
}

fn collect_clip<'a>(group: &'a usvg::Group, paths: &mut Vec<&'a usvg::Path>) -> Result<()> {
    ensure!(
        group.clip_path().is_none() && group.mask().is_none() && group.filters().is_empty(),
        "Clipping the contents of another clip is not supported yet"
    );
    for node in group.children() {
        match node {
            usvg::Node::Path(path) if path.is_visible() => paths.push(path),
            usvg::Node::Group(group) => collect_clip(group, paths)?,
            _ => {}
        }
    }
    Ok(())
}

pub fn parse(source: &str, name: &str) -> Result<Document> {
    ensure!(
        source.len() <= 8 * 1024 * 1024,
        "SVG exceeds the 8 MB prototype limit"
    );
    let xml = usvg::roxmltree::Document::parse(source).context("SVG XML could not be parsed")?;
    let mut source_nodes = Vec::new();
    let mut labels = HashMap::new();
    let mut bound = HashSet::new();
    let mut ids = HashSet::new();
    let unsupported = [
        "mask",
        "filter",
        "pattern",
        "text",
        "foreignObject",
        "script",
        "animate",
        "animateTransform",
        "animateMotion",
        "set",
        "marker",
    ];
    let elements: Vec<_> = xml.descendants().filter(|node| node.is_element()).collect();
    let element_indices: HashMap<_, _> = elements
        .iter()
        .enumerate()
        .map(|(index, node)| (node.id(), index as u32))
        .collect();
    for (index, node) in elements.into_iter().enumerate() {
        ensure!(
            source_nodes.len() < 25_000 && node.ancestors().count() <= 64,
            "SVG exceeds prototype hierarchy limits"
        );
        let tag = node.tag_name().name();
        let allowed = [
            "svg",
            "g",
            "defs",
            "path",
            "rect",
            "circle",
            "ellipse",
            "line",
            "polyline",
            "polygon",
            "linearGradient",
            "radialGradient",
            "stop",
            "clipPath",
            "use",
            "symbol",
            "title",
            "desc",
            "metadata",
            "style",
            "image",
            "switch",
        ];
        let metadata = node
            .ancestors()
            .any(|ancestor| ancestor.tag_name().name() == "metadata");
        ensure!(
            allowed.contains(&tag) || metadata,
            "Unsupported SVG element <{tag}> in the prototype import subset"
        );
        ensure!(
            !unsupported.contains(&tag),
            "Unsupported SVG element <{tag}>. Convert it to paths or simplify it before editable import."
        );
        if let Some(href) = node
            .attribute("href")
            .or_else(|| node.attribute(("http://www.w3.org/1999/xlink", "href")))
        {
            ensure!(
                href.starts_with('#') || href.starts_with("data:image/png;base64,"),
                "External assets and non-PNG data URLs are outside this prototype's subset"
            );
        }
        for attribute in node.attributes() {
            ensure!(
                !["filter", "mask", "vector-effect"].contains(&attribute.name()),
                "Unsupported SVG attribute {}",
                attribute.name()
            );
        }
        let id = node.attribute("id").unwrap_or_default().to_string();
        if !id.is_empty() {
            ensure!(ids.insert(id.clone()), "Duplicate SVG id: {id}");
        }
        let label = node
            .attribute(("http://www.inkscape.org/namespaces/inkscape", "label"))
            .or_else(|| node.attribute("data-name"))
            .unwrap_or(&id)
            .to_string();
        if !id.is_empty() {
            labels.insert(id.clone(), label.clone());
        }
        if node
            .ancestors()
            .any(|n| n.attribute("data-bind") == Some("skin"))
            && !id.is_empty()
        {
            bound.insert(id.clone());
        }
        source_nodes.push(SourceNode {
            index: index as u32,
            parent_index: node
                .parent_element()
                .and_then(|parent| element_indices.get(&parent.id()).copied()),
            id,
            parent: node
                .parent_element()
                .and_then(|parent| parent.attribute("id").map(str::to_string)),
            tag: tag.into(),
            label,
        });
    }
    let tree = usvg::Tree::from_str(source, &usvg::Options::default())
        .context("SVG normalization failed")?;
    ensure!(
        tree.size().width() <= 4096. && tree.size().height() <= 4096.,
        "Canvas exceeds the 4096-pixel prototype limit"
    );
    let width = tree.size().width().ceil() as u16;
    let height = tree.size().height().ceil() as u16;
    let mut importer = Importer {
        document: Document::new(name, width, height)?,
        labels,
        bound,
    };
    let mut root = importer.group(tree.root())?;
    root.name = "Artwork".into();
    importer.document.root = root;
    let mut document = importer.document;
    document.source_svg = source.into();
    document.source_nodes = source_nodes;
    document.diagnostics=vec!["Editable SVG subset: paths, gradients, simple clips, opacity groups, embedded PNG. Unsupported elements are rejected.".into(),"Shapes reference stable geometry IDs. Original SVG and provenance are retained in the project package.".into()];
    if source == DEMO {
        document.rig = Rig {
            origin: [460., 330.],
            upper: 145.,
            lower: 145.,
            blend: 45.,
        };
        document.keys = vec![
            Key {
                frame: 0,
                pose: Pose {
                    shoulder: -0.18,
                    elbow: -0.25,
                },
            },
            Key {
                frame: 24,
                pose: Pose {
                    shoulder: -0.42,
                    elbow: -1.35,
                },
            },
            Key {
                frame: 48,
                pose: Pose {
                    shoulder: -0.2,
                    elbow: -0.55,
                },
            },
            Key {
                frame: 72,
                pose: Pose {
                    shoulder: -0.18,
                    elbow: -0.25,
                },
            },
        ];
        document.pose = document.sample(0.);
    }
    document.adopt_legacy_rig()?;
    document.promote_pose_keys()?;
    document.validate()?;
    Ok(document)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn demo_import_keeps_source_hierarchy_and_editable_curves() {
        let doc = parse(DEMO, "Courier").unwrap();
        assert!(doc.stats().0 >= 15);
        let gradient = doc
            .source_nodes
            .iter()
            .find(|node| node.id == "jacket")
            .unwrap();
        assert_eq!(
            doc.source_nodes[gradient.parent_index.unwrap() as usize].tag,
            "defs"
        );
        assert_eq!(doc.source_svg, DEMO);
        assert!(
            doc.source_nodes
                .iter()
                .any(|node| node.id == "arm" && node.parent.as_deref() == Some("character"))
        );
        assert!(doc.skeleton.bindings.len() >= 3);
        assert_eq!(doc.skeleton.bones.len(), 2);
    }
    #[test]
    fn unsupported_content_is_rejected_explicitly() {
        for source in [
            r#"<svg xmlns="http://www.w3.org/2000/svg" width="10" height="10"><text>Hi</text></svg>"#,
            r#"<svg xmlns="http://www.w3.org/2000/svg" width="10" height="10"><image href="https://example.com/a.png"/></svg>"#,
        ] {
            assert!(parse(source, "Test").is_err());
        }
    }
    #[test]
    fn document_round_trip_preserves_geometry_rig_and_animation() {
        let doc = parse(DEMO, "Courier").unwrap();
        let saved = serde_json::to_vec(&doc).unwrap();
        let reopened: Document = serde_json::from_slice(&saved).unwrap();
        reopened.validate().unwrap();
        assert!(
            doc == reopened,
            "Authored data changed during JSON round trip"
        );
        assert_eq!(doc.sample(18.), reopened.sample(18.));
    }
}
