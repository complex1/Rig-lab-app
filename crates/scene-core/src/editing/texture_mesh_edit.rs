use super::*;
use kurbo::{Point, Vec2};
use std::collections::BTreeSet;
#[derive(Clone, Debug)]
pub enum TextureMeshEdit {
    Create {
        node: Id,
        columns: u32,
        rows: u32,
    },
    Source {
        mesh: Id,
        positions: BTreeMap<Id, [f64; 2]>,
    },
    Insert {
        mesh: Id,
        position: [f64; 2],
    },
    RemoveVertex {
        mesh: Id,
        vertex: Id,
    },
    Flip {
        mesh: Id,
        a: Id,
        b: Id,
    },
    Weights {
        mesh: Id,
        vertices: Vec<Id>,
        weights: Vec<Influence>,
    },
    AutoWeights {
        mesh: Id,
        bones: Vec<Id>,
    },
    Pose {
        mesh: Id,
        frame: u32,
        offsets: BTreeMap<Id, [f64; 2]>,
        create: bool,
    },
}
impl From<TextureMeshEdit> for Edit {
    fn from(v: TextureMeshEdit) -> Self {
        Edit::TextureMesh(Box::new(v))
    }
}
fn source_editable(doc: &Document, mesh: Id) -> Result<()> {
    ensure!(
        !doc.animation
            .tracks
            .values()
            .chain(
                doc.controls
                    .actions
                    .values()
                    .flat_map(|a| a.tracks.values())
            )
            .any(|t| matches!(t.target,Channel::MeshVertex {mesh:id,..} if id==mesh)),
        "Mesh vertex animation exists. Keep topology fixed after keying; remove the mesh or its vertex tracks before changing source topology"
    );
    Ok(())
}
fn orient(vertices: &BTreeMap<Id, MeshVertex>, mut t: [Id; 3]) -> [Id; 3] {
    let p = t.map(|id| point(vertices[&id].rest));
    if triangle_area(p[0], p[1], p[2]) < 0. {
        t.swap(1, 2);
    }
    t
}
fn triangulate(vertices: &BTreeMap<Id, MeshVertex>, mut ring: Vec<Id>) -> Result<Vec<[Id; 3]>> {
    let mut result = Vec::new();
    while ring.len() > 3 {
        let mut found = None;
        for i in 0..ring.len() {
            let face = [
                ring[(i + ring.len() - 1) % ring.len()],
                ring[i],
                ring[(i + 1) % ring.len()],
            ];
            let p = face.map(|id| point(vertices[&id].rest));
            if triangle_area(p[0], p[1], p[2]) <= 1e-8 {
                continue;
            }
            if ring
                .iter()
                .any(|id| !face.contains(id) && barycentric(point(vertices[id].rest), p).is_some())
            {
                continue;
            }
            found = Some((i, face));
            break;
        }
        let (i, face) = found.context("Interior vertex fan cannot be safely triangulated")?;
        result.push(face);
        ring.remove(i);
    }
    ensure!(ring.len() == 3, "Invalid interior vertex fan");
    result.push(orient(vertices, [ring[0], ring[1], ring[2]]));
    Ok(result)
}
pub(super) fn create(doc: &mut Document, request: TextureMeshEdit) -> Result<Patch> {
    let mut candidate = doc.clone();
    if let TextureMeshEdit::Create {
        node,
        columns,
        rows,
    } = request
    {
        editable(doc, node)?;
        let (width, height) = texture_size(doc, node)?;
        ensure!(
            (2..=16).contains(&columns) && (2..=16).contains(&rows),
            "Raster mesh grid needs 2–16 vertices per side"
        );
        ensure!(
            doc.controls.meshes.values().all(|m| m.node != node),
            "This layer already has a mesh"
        );
        let id = candidate.ids.allocate()?;
        let mut vertices = BTreeMap::new();
        let mut uv = BTreeMap::new();
        let mut grid = Vec::new();
        for y in 0..rows {
            for x in 0..columns {
                let v = candidate.ids.allocate()?;
                let source = [
                    x as f64 / (columns - 1) as f64,
                    y as f64 / (rows - 1) as f64,
                ];
                grid.push(v);
                uv.insert(v, source);
                vertices.insert(
                    v,
                    MeshVertex {
                        rest: [source[0] * width as f64, source[1] * height as f64],
                        offset: [0., 0.],
                    },
                );
            }
        }
        let mut triangles = Vec::new();
        for y in 0..rows - 1 {
            for x in 0..columns - 1 {
                let a = (y * columns + x) as usize;
                let [a, b, c, d] = [
                    grid[a],
                    grid[a + 1],
                    grid[a + columns as usize],
                    grid[a + columns as usize + 1],
                ];
                triangles.extend([[a, b, d], [a, d, c]]);
            }
        }
        candidate.controls.meshes.insert(
            id,
            Mesh {
                id,
                node,
                name: "Raster mesh".into(),
                vertices,
                triangles,
                enabled: true,
                texture: Some(TextureMapping {
                    width,
                    height,
                    uv,
                    weights: BTreeMap::new(),
                }),
            },
        );
    } else {
        let id = match &request {
            TextureMeshEdit::Source { mesh, .. }
            | TextureMeshEdit::Insert { mesh, .. }
            | TextureMeshEdit::RemoveVertex { mesh, .. }
            | TextureMeshEdit::Flip { mesh, .. }
            | TextureMeshEdit::Weights { mesh, .. }
            | TextureMeshEdit::AutoWeights { mesh, .. }
            | TextureMeshEdit::Pose { mesh, .. } => *mesh,
            _ => unreachable!(),
        };
        let source = doc
            .controls
            .meshes
            .get(&id)
            .context("Raster mesh no longer exists")?;
        ensure!(source.texture.is_some(), "Select a raster mesh");
        editable(doc, source.node)?;
        if let TextureMeshEdit::Pose {
            frame,
            offsets,
            create,
            ..
        } = request
        {
            ensure!(
                source.enabled && !offsets.is_empty() && offsets.len() <= 256,
                "Enable the mesh and select vertices before posing"
            );
            let mut patches = Vec::new();
            for (vertex, offset) in offsets {
                ensure!(
                    source.vertices.contains_key(&vertex),
                    "Pose vertex no longer exists"
                );
                let patch = super::animation_edit::key(
                    &mut candidate,
                    Channel::MeshVertex { mesh: id, vertex },
                    frame,
                    AnimValue::Vector(offset),
                    Interpolation::Linear,
                    create,
                )?;
                apply(&mut candidate, &patch)?;
                patches.push(patch);
            }
            candidate.validate_structure()?;
            candidate.evaluate_frame(FrameTime::frame(frame))?;
            doc.ids = candidate.ids;
            return Ok(Patch::Batch(patches));
        }
        let m = candidate.controls.meshes.get_mut(&id).unwrap();
        match request {
            TextureMeshEdit::Source { positions, .. } => {
                source_editable(doc, id)?;
                ensure!(
                    !positions.is_empty() && positions.len() <= 256,
                    "Choose source vertices"
                );
                let t = m.texture.as_mut().unwrap();
                for (id, mut p) in positions {
                    ensure!(
                        p.iter().all(|x| x.is_finite()),
                        "Source coordinates must be finite"
                    );
                    let v = m
                        .vertices
                        .get_mut(&id)
                        .context("Source vertex is missing")?;
                    let uv = t.uv[&id];
                    for axis in 0..2 {
                        if uv[axis] == 0. {
                            p[axis] = 0.;
                        } else if uv[axis] == 1. {
                            p[axis] = if axis == 0 {
                                t.width as f64
                            } else {
                                t.height as f64
                            };
                        }
                    }
                    v.rest = p;
                    t.uv.insert(id, [p[0] / t.width as f64, p[1] / t.height as f64]);
                }
            }
            TextureMeshEdit::Insert { position, .. } => {
                source_editable(doc, id)?;
                ensure!(
                    m.vertices.len() < 256,
                    "Raster mesh vertex limit reached (256)"
                );
                let p = point(position);
                ensure!(
                    position.iter().all(|v| v.is_finite()),
                    "Point must be finite"
                );
                ensure!(
                    m.vertices
                        .values()
                        .all(|v| (p - point(v.rest)).hypot() > 1e-5),
                    "A source vertex already exists here"
                );
                let hits: Vec<_> = m
                    .triangles
                    .iter()
                    .enumerate()
                    .filter_map(|(i, face)| {
                        barycentric(p, face.map(|id| point(m.vertices[&id].rest)))
                            .map(|w| (i, *face, w))
                    })
                    .collect();
                ensure!(!hits.is_empty(), "Add a point inside the source mesh");
                let vertex = candidate.ids.allocate()?;
                let (_, face, w) = hits[0];
                let t = m.texture.as_mut().unwrap();
                let offset = face.iter().zip(w).fold(Vec2::ZERO, |sum, (id, w)| {
                    sum + Vec2::new(m.vertices[id].offset[0], m.vertices[id].offset[1]) * w
                });
                let uv = face.iter().zip(w).fold(Vec2::ZERO, |sum, (id, w)| {
                    sum + point(t.uv[id]).to_vec2() * w
                });
                if face.iter().all(|id| t.weights.contains_key(id)) {
                    let weights = face
                        .iter()
                        .zip(w)
                        .flat_map(|(id, w)| {
                            t.weights[id].iter().map(move |i| Influence {
                                bone: i.bone,
                                weight: i.weight * w.max(0.),
                            })
                        })
                        .collect();
                    t.weights.insert(vertex, normalize_weights(weights)?);
                }
                t.uv.insert(vertex, [uv.x, uv.y]);
                m.vertices.insert(
                    vertex,
                    MeshVertex {
                        rest: position,
                        offset: [offset.x, offset.y],
                    },
                );
                let mut remove = BTreeSet::new();
                let mut add = Vec::new();
                for (index, face, w) in hits {
                    remove.insert(index);
                    if let Some(opposite) = w.iter().position(|w| w.abs() < 1e-8) {
                        let a = face[(opposite + 1) % 3];
                        let b = face[(opposite + 2) % 3];
                        let c = face[opposite];
                        add.extend([
                            orient(&m.vertices, [a, vertex, c]),
                            orient(&m.vertices, [vertex, b, c]),
                        ]);
                    } else {
                        add.extend([
                            [face[0], face[1], vertex],
                            [face[1], face[2], vertex],
                            [face[2], face[0], vertex],
                        ]);
                    }
                }
                m.triangles = m
                    .triangles
                    .iter()
                    .enumerate()
                    .filter(|(i, _)| !remove.contains(i))
                    .map(|(_, t)| *t)
                    .chain(add)
                    .collect();
            }
            TextureMeshEdit::RemoveVertex { vertex, .. } => {
                source_editable(doc, id)?;
                ensure!(m.vertices.contains_key(&vertex), "Vertex no longer exists");
                ensure!(
                    !m.edges()
                        .iter()
                        .any(|((a, b), count)| *count == 1 && (*a == vertex || *b == vertex)),
                    "Image boundary vertices cannot be removed"
                );
                let faces: Vec<_> = m
                    .triangles
                    .iter()
                    .filter(|t| t.contains(&vertex))
                    .copied()
                    .collect();
                let mut next = BTreeMap::new();
                for face in &faces {
                    let i = face.iter().position(|id| *id == vertex).unwrap();
                    ensure!(
                        next.insert(face[(i + 1) % 3], face[(i + 2) % 3]).is_none(),
                        "Non-manifold vertex fan"
                    );
                }
                ensure!(next.len() >= 3, "Vertex has no interior triangle fan");
                let first = *next.keys().next().unwrap();
                let mut ring = vec![first];
                let mut at = next[&first];
                while at != first {
                    ensure!(ring.len() < next.len(), "Invalid vertex fan");
                    ring.push(at);
                    at = *next.get(&at).context("Open vertex fan")?;
                }
                ensure!(ring.len() == next.len(), "Disconnected vertex fan");
                let add = triangulate(&m.vertices, ring)?;
                m.triangles.retain(|t| !t.contains(&vertex));
                m.triangles.extend(add);
                m.vertices.remove(&vertex);
                let t = m.texture.as_mut().unwrap();
                t.uv.remove(&vertex);
                t.weights.remove(&vertex);
            }
            TextureMeshEdit::Flip { a, b, .. } => {
                source_editable(doc, id)?;
                ensure!(a != b, "Choose an edge");
                let faces: Vec<_> = m
                    .triangles
                    .iter()
                    .filter(|t| t.contains(&a) && t.contains(&b))
                    .copied()
                    .collect();
                ensure!(faces.len() == 2, "Only an interior edge can be flipped");
                let c = *faces[0].iter().find(|id| **id != a && **id != b).unwrap();
                let d = *faces[1].iter().find(|id| **id != a && **id != b).unwrap();
                ensure!(
                    !m.edges().contains_key(&(c.min(d), c.max(d))),
                    "The alternate edge already exists"
                );
                m.triangles.retain(|t| !faces.contains(t));
                m.triangles.extend([
                    orient(&m.vertices, [c, d, a]),
                    orient(&m.vertices, [d, c, b]),
                ]);
            }
            TextureMeshEdit::Weights {
                vertices, weights, ..
            } => {
                ensure!(
                    !vertices.is_empty() && vertices.len() <= 256,
                    "Select mesh vertices"
                );
                let weights = if weights.is_empty() {
                    weights
                } else {
                    normalize_weights(weights)?
                };
                let t = m.texture.as_mut().unwrap();
                for vertex in vertices {
                    ensure!(m.vertices.contains_key(&vertex), "Weight vertex is missing");
                    if weights.is_empty() {
                        t.weights.remove(&vertex);
                    } else {
                        t.weights.insert(vertex, weights.clone());
                    }
                }
            }
            TextureMeshEdit::AutoWeights { bones, .. } => {
                ensure!(
                    !bones.is_empty()
                        && bones.len() <= 8
                        && bones.iter().copied().collect::<BTreeSet<_>>().len() == bones.len()
                        && bones.iter().all(|id| doc.skeleton.bones.contains_key(id)),
                    "Choose 1–8 existing bones"
                );
                let frames = doc.skeleton.rest_frames()?;
                let world = doc.world_transform(m.node)?;
                let t = m.texture.as_mut().unwrap();
                for (vertex, v) in &m.vertices {
                    let p = world * point(v.rest);
                    let weights = bones
                        .iter()
                        .map(|id| {
                            let a = frames[id] * Point::ZERO;
                            let b = frames[id] * Point::new(doc.skeleton.bones[id].length, 0.);
                            let d = b - a;
                            let u = ((p - a).dot(d) / d.hypot2()).clamp(0., 1.);
                            Influence {
                                bone: *id,
                                weight: 1. / ((p - (a + d * u)).hypot2() + 4.),
                            }
                        })
                        .collect();
                    t.weights.insert(*vertex, normalize_weights(weights)?);
                }
            }
            _ => unreachable!(),
        }
    }
    candidate.validate_structure()?;
    doc.ids = candidate.ids;
    Ok(Patch::Controls(Box::new(candidate.controls)))
}
