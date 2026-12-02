use super::*;
use std::collections::BTreeSet;
#[derive(Clone, Debug)]
pub enum CharacterEdit {
    AddRoot {
        set: Id,
        head: [f64; 2],
        tip: [f64; 2],
        name: String,
    },
    DeleteTree {
        node: Id,
    },
    Register {
        branch: Id,
        name: String,
    },
    Rename {
        rig: Id,
        name: String,
    },
    RenameSet {
        set: Id,
        name: String,
    },
    Duplicate {
        rig: Id,
        parent: Id,
        offset: [f64; 2],
    },
    Import {
        package: Box<Document>,
        parent: Id,
        offset: [f64; 2],
    },
    DuplicateSet {
        set: Id,
        name: String,
    },
    Delete {
        rig: Id,
    },
    DeleteSet {
        set: Id,
    },
}
impl From<CharacterEdit> for Edit {
    fn from(e: CharacterEdit) -> Self {
        Self::Character(Box::new(e))
    }
}
pub(super) fn create(doc: &mut Document, edit: CharacterEdit) -> Result<Patch> {
    let mut d = doc.clone();
    match edit {
        CharacterEdit::AddRoot {
            set,
            head,
            tip,
            name,
        } => {
            editable(&d, set)?;
            let delta = point(tip) - point(head);
            let id = d.ids.allocate()?;
            let rig = d
                .characters
                .rigs
                .values_mut()
                .find(|r| r.sets.contains_key(&set))
                .context("Choose a character bone set")?;
            rig.sets.get_mut(&set).unwrap().bones.insert(id);
            d.skeleton.bones.insert(
                id,
                Bone {
                    id,
                    name,
                    parent: None,
                    origin: head,
                    angle: delta.y.atan2(delta.x),
                    length: delta.hypot(),
                    limits: None,
                },
            );
        }
        CharacterEdit::DeleteTree { node } => {
            editable_tree(&d, node)?;
            let (parent, index) = d
                .parent_of(node)
                .context("Cannot delete the document root")?;
            d.root
                .find_mut(parent)
                .unwrap()
                .children_mut()?
                .remove(index);
            let remove: Vec<_> = d
                .characters
                .rigs
                .values()
                .filter(|r| d.root.find(r.root).is_none())
                .cloned()
                .collect();
            for rig in remove {
                d.characters.rigs.remove(&rig.id);
                for set in rig.sets.values() {
                    for id in &set.bones {
                        d.skeleton.bones.remove(id);
                    }
                }
            }
            prune(&mut d);
        }
        CharacterEdit::Register { branch, name } => {
            editable(&d, branch)?;
            ensure!(
                d.characters.node_owner(&d, branch).is_none()
                    && !d.characters.rigs.values().any(|r| d
                        .root
                        .find(branch)
                        .unwrap()
                        .find(r.root)
                        .is_some()),
                "Choose an unregistered artwork group"
            );
            let (parent, index) = d
                .parent_of(branch)
                .context("Choose a group below the document root")?;
            d.root.find(branch).unwrap().children()?;
            let mut bones = BTreeSet::new();
            let inside = |id| d.root.find(branch).unwrap().find(id).is_some();
            for (n, b) in &d.skeleton.bindings {
                if inside(*n) {
                    bones.extend(binding_bones(b));
                }
            }
            for m in d.controls.meshes.values().filter(|m| inside(m.node)) {
                if let Some(t) = &m.texture {
                    bones.extend(t.weights.values().flatten().map(|i| i.bone));
                }
            }
            for c in d.controls.correctives.values().filter(|c| inside(c.node)) {
                bones.insert(c.bone);
            }
            ensure!(
                !bones.is_empty(),
                "Bind artwork to a skeleton before creating a character"
            );
            // Own entire root trees, including unbound control bones and descendants.
            let mut roots = BTreeSet::new();
            for id in bones.clone() {
                let mut id = id;
                while let Some(parent) = d.skeleton.bones[&id].parent {
                    id = parent;
                }
                roots.insert(id);
            }
            for id in d.skeleton.bones.keys() {
                let mut root = *id;
                while let Some(parent) = d.skeleton.bones[&root].parent {
                    root = parent;
                }
                if roots.contains(&root) {
                    bones.insert(*id);
                }
            }
            let root = d.ids.allocate()?;
            let id = d.ids.allocate()?;
            let node = d
                .root
                .find_mut(parent)
                .unwrap()
                .children_mut()?
                .remove(index);
            let wrapper = Node {
                id: root,
                name: name.clone(),
                source_id: String::new(),
                visible: true,
                locked: false,
                transform: IDENTITY,
                content: Content::Group {
                    opacity: 1.,
                    clip: None,
                    children: vec![node],
                },
            };
            d.root
                .find_mut(parent)
                .unwrap()
                .children_mut()?
                .insert(index, wrapper);
            let anchor = d.root.world_transform(root)?.as_coeffs();
            d.controls.switches.insert(
                root,
                SwitchGroup {
                    selected: Some(branch),
                },
            );
            d.characters.rigs.insert(
                id,
                CharacterRig {
                    id,
                    name,
                    root,
                    anchor,
                    sets: BTreeMap::from([(
                        branch,
                        BoneSet {
                            name: "Main".into(),
                            bones,
                        },
                    )]),
                },
            );
        }
        CharacterEdit::Rename { rig, name } => {
            let r = d
                .characters
                .rigs
                .get_mut(&rig)
                .context("Character missing")?;
            editable(doc, r.root)?;
            r.name = name.clone();
            d.root.find_mut(r.root).unwrap().name = name;
        }
        CharacterEdit::RenameSet { set, name } => {
            editable(&d, set)?;
            let r = d
                .characters
                .rigs
                .values_mut()
                .find(|r| r.sets.contains_key(&set))
                .context("Bone set missing")?;
            r.sets.get_mut(&set).unwrap().name = name.clone();
            d.root.find_mut(set).unwrap().name = name;
        }
        CharacterEdit::Duplicate {
            rig,
            parent,
            offset,
        } => {
            editable(
                &d,
                d.characters
                    .rigs
                    .get(&rig)
                    .context("Character missing")?
                    .root,
            )?;
            let p = d.character_package(rig)?;
            d.insert_character(&p, parent, offset)?;
        }
        CharacterEdit::Import {
            package,
            parent,
            offset,
        } => {
            d.insert_character(&package, parent, offset)?;
        }
        CharacterEdit::DuplicateSet { set, name } => {
            editable(&d, set)?;
            let (r, _) = d.characters.set(set).context("Bone set missing")?;
            let rig = r.id;
            let root = r.root;
            let anchor = r.anchor;
            let mut p = d.character_package(rig)?;
            let remove: Vec<_> = p.characters.rigs[&rig]
                .sets
                .keys()
                .copied()
                .filter(|id| *id != set)
                .collect();
            for id in remove {
                remove_set(&mut p, id)?;
            }
            // The temporary imported rig shares exactly the current rig placement.
            let current = d.root.world_transform(root)?;
            let packed = p.root.world_transform(p.characters.rigs[&rig].root)?;
            p.root.transform =
                (current * packed.inverse() * kurbo::Affine::new(p.root.transform)).as_coeffs();
            let parent = d.parent_of(root).unwrap().0;
            let imported = d.insert_character(&p, parent, [0., 0.])?;
            let mut copy = d.characters.rigs.remove(&imported).unwrap();
            let (copyset, mut definition) = copy.sets.pop_first().unwrap();
            definition.name = name.clone();
            let mut branch = d
                .root
                .find_mut(copy.root)
                .unwrap()
                .children_mut()?
                .pop()
                .unwrap();
            let source_world =
                d.root.world_transform(copy.root)? * kurbo::Affine::new(branch.transform);
            branch.transform = (d.root.world_transform(root)?.inverse() * source_world).as_coeffs();
            branch.name = name;
            let (parent, index) = d.parent_of(copy.root).unwrap();
            d.root
                .find_mut(parent)
                .unwrap()
                .children_mut()?
                .remove(index);
            d.controls.switches.remove(&copy.root);
            // Import preserves the source anchor; keep the destination anchor identical.
            ensure!(copy.anchor == anchor, "Bone-set anchor mismatch");
            d.root.find_mut(root).unwrap().children_mut()?.push(branch);
            d.characters
                .rigs
                .get_mut(&rig)
                .unwrap()
                .sets
                .insert(copyset, definition);
            prune(&mut d);
        }
        CharacterEdit::Delete { rig } => {
            let r = d
                .characters
                .rigs
                .get(&rig)
                .context("Character missing")?
                .clone();
            editable_tree(&d, r.root)?;
            let (parent, index) = d.parent_of(r.root).unwrap();
            d.root
                .find_mut(parent)
                .unwrap()
                .children_mut()?
                .remove(index);
            d.characters.rigs.remove(&rig);
            for s in r.sets.values() {
                for id in &s.bones {
                    d.skeleton.bones.remove(id);
                }
            }
            prune(&mut d);
        }
        CharacterEdit::DeleteSet { set } => {
            editable(&d, set)?;
            remove_set(&mut d, set)?;
        }
    }
    d.validate()?;
    Ok(Patch::CharacterDocument(Box::new(d)))
}
fn remove_set(d: &mut Document, set: Id) -> Result<()> {
    editable_tree(d, set)?;
    let (r, s) = d.characters.set(set).context("Bone set missing")?;
    ensure!(
        r.sets.len() > 1,
        "Keep at least one bone set, or delete the character"
    );
    let rig = r.id;
    let root = r.root;
    let bones = s.bones.clone();
    d.root
        .find_mut(root)
        .unwrap()
        .children_mut()?
        .retain(|n| n.id != set);
    d.characters.rigs.get_mut(&rig).unwrap().sets.remove(&set);
    if d.controls.switches[&root].selected == Some(set) {
        d.controls.switches.get_mut(&root).unwrap().selected =
            d.characters.rigs[&rig].sets.keys().next().copied();
    }
    for id in bones {
        d.skeleton.bones.remove(&id);
    }
    prune(d);
    Ok(())
}
fn prune(d: &mut Document) {
    d.skeleton
        .pose
        .retain(|id, _| d.skeleton.bones.contains_key(id));
    for k in &mut d.skeleton.keys {
        k.pose.retain(|id, _| d.skeleton.bones.contains_key(id));
    }
    d.skeleton.keys.retain(|k| !k.pose.is_empty());
    d.skeleton
        .bindings
        .retain(|id, _| d.root.find(*id).is_some());
    let c = d.clone();
    d.controls
        .actions
        .retain(|_, a| a.owner.is_none_or(|s| c.characters.set(s).is_some()));
    d.controls.prune(&c);
    d.motion.prune(&c);
    d.artwork.prune(&d.root);
    d.tracking.prune(&d.root);
    d.scene.planes.retain(|id, _| d.root.find(*id).is_some());
    d.media.cues.retain(|_, c| d.root.find(c.group).is_some());
    let c = d.clone();
    d.animation.tracks.retain(|_, t| c.channel_is_valid(t));
    let (geometries, mut assets) = d.root.references();
    assets.extend(d.tracking.asset_refs());
    d.geometries.retain(|id, _| geometries.contains(id));
    d.assets.retain(|hash, _| assets.contains(hash));
    let (g, mut a) = d.root.references();
    a.extend(d.tracking.asset_refs());
    d.geometries.retain(|id, _| g.contains(id));
    d.assets.retain(|id, _| a.contains(id));
}

fn editable_tree(d: &Document, node: Id) -> Result<()> {
    editable(d, node)?;
    let mut locked = false;
    d.root
        .find(node)
        .unwrap()
        .visit(0, &mut |n, _| locked |= n.locked);
    ensure!(!locked, "The character branch contains locked layers");
    Ok(())
}
