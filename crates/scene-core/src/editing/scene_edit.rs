use super::*;
#[derive(Clone, Debug)]
pub enum SceneEdit {
    Set(Box<SceneSettings>),
    Enable3D,
    Pose3D {
        node: Id,
        pose: Option<Pose3D>,
    },
    Geometry {
        mesh: Geometry3D,
        original: Option<Asset>,
    },
    Depth {
        node: Id,
        plane: Option<DepthPlane>,
    },
}
impl From<SceneEdit> for Edit {
    fn from(e: SceneEdit) -> Self {
        Edit::Scene(Box::new(e))
    }
}
pub(super) fn prepare_scene(doc: &mut Document, e: SceneEdit) -> Result<Patch> {
    let mut settings = doc.scene.clone();
    match e {
        SceneEdit::Enable3D => {
            settings.camera.enabled = true;
            settings.sort_depth = true;
            settings
                .spatial
                .get_or_insert_with(Default::default)
                .enabled = true;
        }
        SceneEdit::Pose3D { node, pose } => {
            editable(doc, node)?;
            ensure!(
                doc.parent_of(node).is_some_and(|p| p.0 == doc.root.id),
                "3D poses belong to root-level planes"
            );
            if let Some(pose) = pose {
                settings.planes.entry(node).or_default();
                settings
                    .spatial
                    .get_or_insert_with(Default::default)
                    .poses
                    .insert(node, pose);
            } else if let Some(s) = &mut settings.spatial {
                ensure!(
                    !s.meshes.contains_key(&node),
                    "Delete the geometry layer to remove its 3D pose"
                );
                s.poses.remove(&node);
            }
        }
        SceneEdit::Geometry { mesh, original } => {
            editable(doc, doc.root.id)?;
            mesh.validate()?;
            let mut candidate = doc.clone();
            let id = candidate.ids.allocate()?;
            let name = mesh.name.clone();
            let node = Node {
                id,
                source_id: String::new(),
                name,
                visible: true,
                locked: false,
                transform: kurbo::Affine::translate((
                    doc.width as f64 / 2.,
                    doc.height as f64 / 2.,
                ))
                .as_coeffs(),
                content: Content::Group {
                    opacity: 1.,
                    clip: None,
                    children: Vec::new(),
                },
            };
            candidate.root.children_mut()?.push(node.clone());
            candidate.scene.camera.enabled = true;
            candidate.scene.sort_depth = true;
            candidate.scene.planes.insert(
                id,
                DepthPlane {
                    depth: 0.,
                    keep_size: false,
                },
            );
            let spatial = candidate.scene.spatial.get_or_insert_with(Default::default);
            spatial.enabled = true;
            spatial.poses.insert(
                id,
                Pose3D {
                    pivot: [doc.width as f64 / 2., doc.height as f64 / 2.],
                    tilt: [-0.25, 0.4],
                    ..Default::default()
                },
            );
            spatial.meshes.insert(id, mesh);
            if let Some(original) = original {
                ensure!(
                    original.bytes.len() <= 2 * 1024 * 1024,
                    "OBJ source exceeds 2 MiB"
                );
                let hash = asset_hash(&original.bytes);
                candidate
                    .media
                    .originals
                    .entry(hash.clone())
                    .or_insert(original);
                candidate.media.sources.insert(
                    id,
                    MediaOrigin {
                        original: hash,
                        format: "OBJ geometry".into(),
                        adapter: "Rig Lab bounded OBJ v1".into(),
                    },
                );
            }
            candidate.validate()?;
            doc.ids = candidate.ids;
            return Ok(Patch::Batch(vec![
                Patch::Insert {
                    parent: doc.root.id,
                    index: doc.root.children()?.len(),
                    node: Box::new(node),
                    geometries: Vec::new(),
                    assets: BTreeMap::new(),
                },
                Patch::Scene(Box::new(candidate.scene)),
                Patch::Media(Box::new(candidate.media)),
            ]));
        }
        SceneEdit::Set(next) => {
            for id in settings.planes.keys().chain(next.planes.keys()) {
                if settings.planes.get(id) != next.planes.get(id) {
                    editable(doc, *id)?;
                }
            }
            let ids: std::collections::BTreeSet<_> = settings
                .spatial
                .iter()
                .flat_map(|s| s.poses.keys())
                .chain(next.spatial.iter().flat_map(|s| s.poses.keys()))
                .copied()
                .collect();
            for id in ids {
                if settings.spatial.as_ref().and_then(|s| s.poses.get(&id))
                    != next.spatial.as_ref().and_then(|s| s.poses.get(&id))
                    || settings.spatial.as_ref().and_then(|s| s.meshes.get(&id))
                        != next.spatial.as_ref().and_then(|s| s.meshes.get(&id))
                {
                    editable(doc, id)?;
                }
            }
            settings = *next;
        }
        SceneEdit::Depth { node, plane } => {
            editable(doc, node)?;
            ensure!(
                doc.parent_of(node).is_some_and(|p| p.0 == doc.root.id),
                "Select a root-level plane"
            );
            if let Some(p) = plane {
                settings.planes.insert(node, p);
            } else {
                ensure!(
                    !settings
                        .spatial
                        .as_ref()
                        .is_some_and(|s| s.poses.contains_key(&node)),
                    "Remove 3D pose controls before removing plane depth"
                );
                settings.planes.remove(&node);
            }
        }
    }
    let removed = doc
        .scene
        .planes
        .keys()
        .any(|id| !settings.planes.contains_key(id));
    let removed_pose = doc.scene.spatial.as_ref().is_some_and(|s| {
        s.poses.keys().any(|id| {
            settings
                .spatial
                .as_ref()
                .is_none_or(|t| !t.poses.contains_key(id))
        })
    });
    if removed || removed_pose {
        Ok(Patch::Batch(vec![
            Patch::Scene(Box::new(settings)),
            Patch::PruneControls,
        ]))
    } else {
        Ok(Patch::Scene(Box::new(settings)))
    }
}
pub(super) fn prune(doc: &mut Document) -> Patch {
    let mut next = doc.scene.clone();
    next.prune(doc);
    if next == doc.scene {
        Patch::None
    } else {
        Patch::Scene(Box::new(std::mem::replace(&mut doc.scene, next)))
    }
}
pub(super) fn duplicate(doc: &Document, mapping: &BTreeMap<Id, Id>) -> Patch {
    let mut next = doc.scene.clone();
    for (id, p) in &doc.scene.planes {
        if let Some(new) = mapping.get(id) {
            next.planes.insert(*new, p.clone());
        }
    }
    if let Some(source) = &doc.scene.spatial {
        let target = next.spatial.as_mut().unwrap();
        for (old, new) in mapping {
            if let Some(p) = source.poses.get(old) {
                target.poses.insert(*new, p.clone());
            }
            if let Some(m) = source.meshes.get(old) {
                target.meshes.insert(*new, m.clone());
            }
        }
    }
    Patch::Scene(Box::new(next))
}
