//! Standalone character documents; only typed identities are remapped on insertion.
use crate::*;
use anyhow::{Context, Result, ensure};
use std::collections::{BTreeMap, BTreeSet};

impl Document {
    /// Extract a complete character. External dependencies must be made local first.
    pub fn character_package(&self, id: Id) -> Result<Document> {
        self.validate()?;
        let rig = self
            .characters
            .rigs
            .get(&id)
            .context("Select a registered character")?;
        let mut d = self.clone();
        let mut wrapper = Document::new(&rig.name, self.width, self.height)?.root;
        wrapper.id = d.ids.allocate()?;
        let branch = self
            .root
            .find(rig.root)
            .context("Character root missing")?
            .clone();
        ensure!(
            !self
                .scene
                .spatial
                .as_ref()
                .is_some_and(|s| s.poses.keys().any(|id| branch.find(*id).is_some()
                    || self
                        .root
                        .find(*id)
                        .is_some_and(|n| n.find(rig.root).is_some()))),
            "3D scene poses/geometry stay in projects; export the character before placing it in a 3D plane"
        );
        let parent = self
            .parent_of(rig.root)
            .context("Character must be below the document root")?
            .0;
        // Preserve static ancestor placement, but never silently flatten animation or compositing.
        let mut ancestor = Some(parent);
        while let Some(id) = ancestor {
            let n = self.root.find(id).unwrap();
            ensure!(
                n.visible && !n.locked,
                "Show and unlock character ancestors before packaging"
            );
            if let Content::Group { opacity, clip, .. } = &n.content {
                ensure!(
                    *opacity == 1. && clip.is_none(),
                    "Move ancestor opacity/clips into the character before packaging"
                );
            }
            ensure!(
                !self.artwork.effects.contains_key(&id)
                    && !self.artwork.drawings.contains_key(&id)
                    && !self.controls.switches.contains_key(&id),
                "Move ancestor effects/switches into the character before packaging"
            );
            ensure!(
                !self
                    .animation
                    .tracks
                    .values()
                    .any(|t| t.target.node() == Some(id)),
                "Move animated ancestor transforms into the character before packaging"
            );
            ancestor = self.parent_of(id).map(|p| p.0);
        }
        wrapper.transform = self.root.world_transform(parent)?.as_coeffs();
        wrapper.children_mut()?.push(branch);
        d.root = wrapper;
        d.document_id = uuid::Uuid::new_v4().to_string();
        d.name = rig.name.clone();
        d.characters.rigs.retain(|key, _| *key == id);
        let bones: BTreeSet<_> = rig
            .sets
            .values()
            .flat_map(|s| s.bones.iter().copied())
            .collect();
        d.skeleton.bones.retain(|id, _| bones.contains(id));
        d.skeleton.pose.retain(|id, _| bones.contains(id));
        for k in &mut d.skeleton.keys {
            k.pose.retain(|id, _| bones.contains(id));
        }
        d.skeleton.keys.retain(|k| !k.pose.is_empty());
        d.skeleton
            .bindings
            .retain(|node, _| d.root.find(*node).is_some());
        let belongs = |t: &Channel| match t {
            Channel::BoneAngle(b) => bones.contains(b),
            Channel::ActionWeight(_) => false,
            _ => {
                let nodes = self.channel_nodes(t);
                !nodes.is_empty() && nodes.iter().all(|n| d.root.find(*n).is_some())
            }
        };
        for a in d.controls.actions.values() {
            let n = a.tracks.values().filter(|t| belongs(&t.target)).count();
            ensure!(
                n == 0 || n == a.tracks.len(),
                "Action '{}' mixes character and external channels; split it before packaging",
                a.name
            );
        }
        d.controls.actions.retain(|_, a| {
            a.owner.is_some_and(|s| rig.sets.contains_key(&s))
                || (!a.tracks.is_empty() && a.tracks.values().all(|t| belongs(&t.target)))
        });
        d.controls
            .clips
            .retain(|_, c| d.controls.actions.contains_key(&c.action));
        let clips: BTreeSet<_> = d.controls.clips.keys().copied().collect();
        d.animation.tracks.retain(|_, t| match t.target {
            Channel::ActionWeight(id) => clips.contains(&id),
            _ => belongs(&t.target),
        });
        for p in self.controls.pins.values() {
            ensure!(
                !p.nodes.iter().any(|n| d.root.find(*n).is_some())
                    || p.nodes.iter().all(|n| d.root.find(*n).is_some()),
                "Pin '{}' spans external artwork",
                p.name
            );
        }
        for f in self.motion.followers.values() {
            ensure!(
                d.root.find(f.node).is_none() || d.root.find(f.path).is_some(),
                "Character path follower depends on an external path"
            );
        }
        for c in self.motion.combinations.values() {
            ensure!(
                d.root.find(c.output).is_none()
                    || c.sources.iter().all(|n| d.root.find(*n).is_some()),
                "Character combination depends on external shapes"
            );
        }
        let context = d.clone();
        d.controls.prune(&context);
        d.motion.prune(&context);
        d.artwork.prune(&d.root);
        d.tracking.prune(&d.root);
        // Owned mouth cues carry their audio, unrelated shot audio stays in the shot.
        d.media.cues.retain(|_, c| d.root.find(c.group).is_some());
        let audio: BTreeSet<_> = d.media.cues.values().map(|c| c.clip).collect();
        d.media.clips.retain(|id, _| audio.contains(id));
        let hashes: BTreeSet<_> = d.media.clips.values().map(|c| c.asset.clone()).collect();
        d.media.audio.retain(|h, _| hashes.contains(h));
        d.media
            .sources
            .retain(|id, _| d.root.find(*id).is_some() || d.media.clips.contains_key(id));
        d.media.retain_originals();
        let (geometry, mut assets) = d.root.references();
        assets.extend(d.tracking.asset_refs());
        d.geometries.retain(|id, _| geometry.contains(id));
        d.assets.retain(|h, _| assets.contains(h));
        let styles: BTreeSet<_> = d.artwork.links.values().copied().collect();
        d.artwork.styles.retain(|id, _| styles.contains(id));
        d.scene = SceneSettings::default();
        d.source_svg.clear();
        d.source_nodes.clear();
        d.diagnostics.clear();
        d.keys.clear();
        d.validate().context(
            "Character has an external dependency; include it in the rig before exporting",
        )?;
        Ok(d)
    }
    /// Insert a package, preserving the shot identity. Every identity receives a fresh ID.
    pub fn insert_character(
        &mut self,
        package: &Document,
        parent: Id,
        offset: [f64; 2],
    ) -> Result<Id> {
        package.validate()?;
        ensure!(
            package.characters.rigs.len() == 1,
            "Choose a standalone one-character rig file"
        );
        ensure!(
            package.animation.shot.fps_num as u64 * self.animation.shot.fps_den as u64
                == self.animation.shot.fps_num as u64 * package.animation.shot.fps_den as u64,
            "Rig and shot frame rates must match before import"
        );
        ensure!(
            !self.effective_locked(parent),
            "Unlock the destination group"
        );
        self.root
            .find(parent)
            .context("Destination missing")?
            .children()?;
        ensure!(
            offset.iter().all(|v| v.is_finite() && v.abs() <= 1e6),
            "Invalid character placement"
        );
        let mut p = package.clone();
        // Checked once before remapping. ID spaces remain disjoint even through undo/redo.
        let shift = self.ids.next;
        let next = shift
            .checked_add(p.ids.next)
            .context("Character identity space exhausted")?;
        p.shift_ids(shift);
        let rig = p.characters.rigs.values().next().unwrap().clone();
        let mut node = p
            .root
            .children_mut()?
            .pop()
            .context("Rig artwork missing")?;
        ensure!(
            p.root.children()?.is_empty() && node.id == rig.root,
            "Rig package must contain exactly its character root"
        );
        let world = kurbo::Affine::translate((offset[0], offset[1]))
            * kurbo::Affine::new(p.root.transform)
            * kurbo::Affine::new(node.transform);
        node.transform = (self.root.world_transform(parent)?.inverse() * world).as_coeffs();
        let mut d = self.clone();
        d.ids.next = next;
        d.root.find_mut(parent).unwrap().children_mut()?.push(node);
        macro_rules! merge {($($field:ident).+) => {d.$($field).+.extend(p.$($field).+)};}
        merge!(geometries);
        merge!(assets);
        merge!(characters.rigs);
        merge!(skeleton.bones);
        merge!(skeleton.pose);
        merge!(skeleton.bindings);
        for key in p.skeleton.keys {
            if let Some(k) = d.skeleton.keys.iter_mut().find(|k| k.frame == key.frame) {
                k.pose.extend(key.pose)
            } else {
                d.skeleton.keys.push(key)
            }
        }
        d.skeleton.keys.sort_by_key(|k| k.frame);
        merge!(animation.tracks);
        merge!(controls.actions);
        merge!(controls.clips);
        merge!(controls.correctives);
        merge!(controls.meshes);
        merge!(controls.pins);
        merge!(controls.ik);
        merge!(controls.switches);
        merge!(artwork.filters);
        merge!(artwork.texts);
        merge!(artwork.styles);
        merge!(artwork.links);
        merge!(artwork.drawings);
        merge!(artwork.effects);
        merge!(media.audio);
        merge!(media.originals);
        merge!(media.sources);
        merge!(media.clips);
        merge!(media.cues);
        merge!(motion.curvers);
        merge!(motion.quads);
        merge!(motion.rigs);
        merge!(motion.combinations);
        merge!(motion.followers);
        merge!(motion.dynamics);
        merge!(motion.bodies);
        merge!(motion.emitters);
        merge!(motion.boils);
        merge!(tracking.videos);
        merge!(tracking.drafts);
        d.validate()?;
        *self = d;
        Ok(rig.id)
    }
    fn shift_ids(&mut self, n: Id) {
        fn map<V>(old: &mut BTreeMap<Id, V>, n: Id, mut f: impl FnMut(&mut V)) {
            *old = std::mem::take(old)
                .into_iter()
                .map(|(id, mut v)| {
                    f(&mut v);
                    (id + n, v)
                })
                .collect();
        }
        fn pose(p: &mut BonePose, n: Id) {
            map(p, n, |_| {});
        }
        fn value(v: &mut AnimValue, n: Id) {
            if let AnimValue::Choice(Some(id)) = v {
                *id += n;
            }
        }
        fn binding(b: &mut Binding, n: Id) {
            match b {
                Binding::Rigid(id) => *id += n,
                Binding::LegacySpatial { upper, lower, .. } => {
                    *upper += n;
                    *lower += n
                }
                Binding::Weighted { allowed, weights } => {
                    for id in allowed {
                        *id += n
                    }
                    map(weights, n, |w| {
                        for i in w {
                            i.bone += n
                        }
                    });
                }
            }
        }
        fn node(v: &mut Node, n: Id) {
            v.id += n;
            match &mut v.content {
                Content::Group { clip, children, .. } => {
                    if let Some(c) = clip {
                        *c += n
                    }
                    for c in children {
                        node(c, n)
                    }
                }
                Content::Path { geometry, .. } => *geometry += n,
                _ => {}
            }
        }
        fn track(t: &mut Track, n: Id) {
            t.id += n;
            shift_channel(&mut t.target, n);
            for k in &mut t.keys {
                k.id += n;
                value(&mut k.value, n)
            }
        }
        node(&mut self.root, n);
        map(&mut self.geometries, n, |g| {
            g.id += n;
            map(&mut g.points, n, |_| {});
            for c in &mut g.contours {
                c.id += n;
                c.start += n;
                for s in &mut c.segments {
                    s.id += n;
                    match &mut s.kind {
                        SegmentKind::Line { to } => *to += n,
                        SegmentKind::Cubic {
                            handle1,
                            handle2,
                            to,
                        } => {
                            *handle1 += n;
                            *handle2 += n;
                            *to += n
                        }
                        SegmentKind::Close => {}
                    }
                }
            }
        });
        map(&mut self.characters.rigs, n, |r| {
            r.id += n;
            r.root += n;
            map(&mut r.sets, n, |s| {
                s.bones = s.bones.iter().map(|id| id + n).collect()
            });
        });
        map(&mut self.skeleton.bones, n, |b| {
            b.id += n;
            if let Some(id) = &mut b.parent {
                *id += n
            }
        });
        pose(&mut self.skeleton.pose, n);
        map(&mut self.skeleton.bindings, n, |b| binding(b, n));
        for k in &mut self.skeleton.keys {
            pose(&mut k.pose, n)
        }
        map(&mut self.animation.tracks, n, |t| track(t, n));
        map(&mut self.controls.actions, n, |a| {
            a.id += n;
            if let Some(id) = &mut a.owner {
                *id += n
            }
            map(&mut a.tracks, n, |t| track(t, n));
            map(&mut a.reference, n, |v| value(v, n));
        });
        map(&mut self.controls.clips, n, |c| {
            c.id += n;
            c.action += n
        });
        map(&mut self.controls.correctives, n, |c| {
            c.id += n;
            c.node += n;
            c.bone += n;
            map(&mut c.deltas, n, |_| {});
        });
        map(&mut self.controls.meshes, n, |m| {
            m.id += n;
            m.node += n;
            map(&mut m.vertices, n, |_| {});
            for t in &mut m.triangles {
                for id in t {
                    *id += n
                }
            }
            if let Some(t) = &mut m.texture {
                map(&mut t.uv, n, |_| {});
                map(&mut t.weights, n, |w| {
                    for i in w {
                        i.bone += n
                    }
                });
            }
        });
        map(&mut self.controls.pins, n, |p| {
            p.id += n;
            for id in &mut p.nodes {
                *id += n
            }
        });
        map(&mut self.controls.ik, n, |i| {
            i.id += n;
            i.root += n;
            i.tip += n
        });
        map(&mut self.controls.switches, n, |s| {
            if let Some(id) = &mut s.selected {
                *id += n
            }
        });
        // Text glyph IDs, font bytes, raster tile coordinates, hashes and random seeds are not scene IDs.
        map(&mut self.artwork.filters, n, |stack| {
            for e in stack {
                e.id += n
            }
        });
        map(&mut self.artwork.texts, n, |_| {});
        map(&mut self.artwork.styles, n, |s| s.id += n);
        map(&mut self.artwork.links, n, |id| *id += n);
        map(&mut self.artwork.drawings, n, |d| {
            for e in &mut d.exposures {
                e.id += n;
                if let Some(id) = &mut e.cell {
                    *id += n
                }
            }
        });
        map(&mut self.artwork.effects, n, |e| {
            if let Some(m) = &mut e.mask {
                m.source += n
            }
        });
        map(&mut self.media.sources, n, |_| {});
        map(&mut self.media.clips, n, |c| c.id += n);
        map(&mut self.media.cues, n, |c| {
            c.id += n;
            c.clip += n;
            c.group += n;
            if let Some(id) = &mut c.child {
                *id += n
            }
        });
        map(&mut self.motion.curvers, n, |c| {
            c.id += n;
            c.node += n
        });
        map(&mut self.motion.quads, n, |c| {
            c.id += n;
            c.node += n
        });
        map(&mut self.motion.rigs, n, |r| {
            r.id += n;
            r.group += n;
            if let Some(id) = &mut r.selected {
                *id += n
            }
            for v in &mut r.variants {
                v.child += n;
                pose(&mut v.pose, n);
                map(&mut v.bindings, n, |b| binding(b, n));
            }
        });
        map(&mut self.motion.combinations, n, |c| {
            c.id += n;
            c.output += n;
            for id in &mut c.sources {
                *id += n
            }
        });
        map(&mut self.motion.followers, n, |c| {
            c.id += n;
            c.node += n;
            c.path += n
        });
        map(&mut self.motion.dynamics, n, |c| {
            c.id += n;
            c.bone += n
        });
        map(&mut self.motion.bodies, n, |c| {
            c.id += n;
            c.node += n
        });
        map(&mut self.motion.emitters, n, |c| {
            c.id += n;
            c.group += n
        });
        map(&mut self.motion.boils, n, |c| {
            c.id += n;
            c.node += n
        });
        map(&mut self.tracking.videos, n, |v| {
            v.id += n;
            v.group += n;
            v.image += n
        });
        map(&mut self.tracking.drafts, n, |d| {
            d.id += n;
            d.video += n;
            if let Some(id) = &mut d.target {
                *id += n
            }
        });
    }
}
fn shift_channel(c: &mut Channel, n: Id) {
    match c {
        Channel::Effect { effect, .. } => *effect += n,
        Channel::CameraPosition
        | Channel::CameraZoom
        | Channel::CameraRoll
        | Channel::CameraDistance
        | Channel::CameraFocus
        | Channel::CameraAperture => {}
        Channel::PointOffset { node, point } => {
            *node += n;
            *point += n
        }
        Channel::MeshVertex { mesh, vertex } => {
            *mesh += n;
            *vertex += n
        }
        Channel::CurverPoint { id, .. }
        | Channel::QuadCorner { id, .. }
        | Channel::LayerDepth(id)
        | Channel::LayerPitch(id)
        | Channel::LayerYaw(id)
        | Channel::LayerScaleZ(id)
        | Channel::PathProgress(id)
        | Channel::RigVariant(id)
        | Channel::BoilAmount(id)
        | Channel::BoneAngle(id)
        | Channel::LayerPosition(id)
        | Channel::LayerRotation(id)
        | Channel::LayerScale(id)
        | Channel::GroupOpacity(id)
        | Channel::LayerVisible(id)
        | Channel::FillColor(id)
        | Channel::SwitchChild(id)
        | Channel::ActionWeight(id)
        | Channel::PinPosition(id)
        | Channel::IkPosition(id) => *id += n,
    }
}
