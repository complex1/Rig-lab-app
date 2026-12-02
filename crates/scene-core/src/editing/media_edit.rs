use super::*;
#[derive(Clone, Debug)]
pub enum MediaEdit {
    ImportDecodedAudio {
        name: String,
        bytes: Vec<u8>,
        original: Asset,
        format: String,
        adapter: String,
        start: u32,
    },
    ApplyLipSync {
        clip: Id,
        group: Id,
        cues: Vec<MouthCue>,
        replace: bool,
    },
    ImportAudio {
        name: String,
        bytes: Vec<u8>,
        start: u32,
    },
    UpdateClip(AudioClip),
    DeleteClip(Id),
    Cue(MouthCue),
    DeleteCue(Id),
    DraftLip {
        clip: Id,
        group: Id,
        open: Id,
        closed: Id,
        threshold: f64,
        step: u32,
    },
    InsertArtwork {
        parent: Id,
        source: Box<Document>,
    },
}
impl From<MediaEdit> for Edit {
    fn from(e: MediaEdit) -> Self {
        Edit::Media(Box::new(e))
    }
}
pub(super) fn prepare_media(doc: &mut Document, e: MediaEdit) -> Result<Patch> {
    let mut media = doc.media.clone();
    match e {
        MediaEdit::ImportDecodedAudio {
            name,
            bytes,
            original,
            format,
            adapter,
            start,
        } => {
            let mut ids = doc.ids.clone();
            let info = wav_info(&bytes)?;
            let asset = asset_hash(&bytes);
            let original_hash = asset_hash(&original.bytes);
            let id = ids.allocate()?;
            media.audio.entry(asset.clone()).or_insert(Asset {
                name: name.clone(),
                bytes,
            });
            media
                .originals
                .entry(original_hash.clone())
                .or_insert(original);
            media.sources.insert(
                id,
                MediaOrigin {
                    original: original_hash,
                    format,
                    adapter,
                },
            );
            media.clips.insert(
                id,
                AudioClip {
                    id,
                    name,
                    asset,
                    start,
                    source_in: 0,
                    source_out: info.frames,
                    gain: 1.,
                    muted: false,
                },
            );
            return validated_media(doc, media, ids, true);
        }
        MediaEdit::ApplyLipSync {
            clip,
            group,
            cues,
            replace,
        } => {
            let mut ids = doc.ids.clone();
            editable(doc, group)?;
            ensure!(
                media.clips.contains_key(&clip)
                    && doc.controls.switches.contains_key(&group)
                    && !cues.is_empty()
                    && cues.len() <= 100000,
                "Choose audio, mouth group and reviewed cues"
            );
            ensure!(
                cues.iter()
                    .all(|c| c.id == 0 && c.clip == clip && c.group == group),
                "Reviewed cues belong to another clip/group"
            );
            if replace {
                media.cues.retain(|_, c| c.clip != clip || c.group != group);
            }
            for mut cue in cues {
                cue.id = ids.allocate()?;
                media.cues.insert(cue.id, cue);
            }
            return validated_media(doc, media, ids, false);
        }
        MediaEdit::ImportAudio { name, bytes, start } => {
            ensure!(
                bytes.len() <= 64 * 1024 * 1024,
                "Audio source exceeds 64 MB"
            );
            let info = wav_info(&bytes)?;
            let hash = asset_hash(&bytes);
            media.audio.entry(hash.clone()).or_insert(Asset {
                name: name.clone(),
                bytes,
            });
            let id = doc.ids.allocate()?;
            media.clips.insert(
                id,
                AudioClip {
                    id,
                    name,
                    asset: hash,
                    start,
                    source_in: 0,
                    source_out: info.frames,
                    gain: 1.,
                    muted: false,
                },
            );
        }
        MediaEdit::UpdateClip(c) => {
            let old = media.clips.get(&c.id).context("Audio clip is missing")?;
            ensure!(
                c.asset == old.asset,
                "Audio source cannot be changed in place"
            );
            ensure!(
                c.source_out <= wav_info(&media.audio[&c.asset].bytes)?.frames,
                "Trim exceeds source audio"
            );
            let delta = c.start as i64 - old.start as i64;
            for cue in media.cues.values_mut().filter(|x| x.clip == c.id) {
                let start = cue.start as i64 + delta;
                let end = cue.end as i64 + delta;
                ensure!(
                    start >= 0 && end <= MAX_FRAME as i64,
                    "Moving audio would move a cue outside frame bounds"
                );
                cue.start = start as u32;
                cue.end = end as u32;
            }
            media.clips.insert(c.id, c);
        }
        MediaEdit::DeleteClip(id) => {
            media.clips.remove(&id);
            media.sources.remove(&id);
            media.retain_originals();
            media.cues.retain(|_, c| c.clip != id);
            let used: std::collections::BTreeSet<_> =
                media.clips.values().map(|c| c.asset.clone()).collect();
            media.audio.retain(|id, _| used.contains(id));
        }
        MediaEdit::Cue(mut c) => {
            editable(doc, c.group)?;
            if c.id == 0 {
                c.id = doc.ids.allocate()?;
            } else {
                ensure!(media.cues.contains_key(&c.id), "Cue no longer exists");
            }
            media.cues.insert(c.id, c);
        }
        MediaEdit::DeleteCue(id) => {
            if let Some(c) = media.cues.get(&id) {
                editable(doc, c.group)?;
            }
            media.cues.remove(&id);
        }
        MediaEdit::DraftLip {
            clip,
            group,
            open,
            closed,
            threshold,
            step,
        } => {
            editable(doc, group)?;
            ensure!(
                threshold.is_finite()
                    && (0. ..=1.).contains(&threshold)
                    && (1..=24).contains(&step),
                "Invalid draft lip-sync settings"
            );
            let c = media
                .clips
                .get(&clip)
                .context("Select an audio clip")?
                .clone();
            let children = doc
                .root
                .find(group)
                .context("Switch group is missing")?
                .children()?;
            ensure!(
                children.iter().any(|n| n.id == open) && children.iter().any(|n| n.id == closed),
                "Choose open and closed mouth drawings"
            );
            let start = c.start.max(doc.animation.shot.start);
            let end = (media.clip_end(&c, &doc.animation.shot)?.ceil() as u32)
                .min(doc.animation.shot.end);
            ensure!(start < end, "Audio does not overlap the shot");
            ensure!(
                !media
                    .cues
                    .values()
                    .any(|q| q.group == group && q.start < end && q.end > start),
                "Remove overlapping cues before generating a draft"
            );
            let mut entries: Vec<(u32, u32, Id)> = Vec::new();
            for frame in (start..end).step_by(step as usize) {
                let child = if media.amplitude(&c, &doc.animation.shot, frame)? >= threshold {
                    open
                } else {
                    closed
                };
                let next = (frame + step).min(end);
                if let Some(last) = entries.last_mut()
                    && last.2 == child
                {
                    last.1 = next;
                } else {
                    entries.push((frame, next, child));
                }
            }
            for (start, end, child) in entries {
                let id = doc.ids.allocate()?;
                media.cues.insert(
                    id,
                    MouthCue {
                        viseme: None,
                        id,
                        clip,
                        start,
                        end,
                        group,
                        child: Some(child),
                    },
                );
            }
        }
        MediaEdit::InsertArtwork { parent, source } => return insert_art(doc, parent, *source),
    }
    Ok(Patch::Media(Box::new(media)))
}
fn validated_media(doc: &mut Document, media: Media, ids: Ids, resources: bool) -> Result<Patch> {
    let mut candidate = doc.clone();
    candidate.media = media;
    candidate.ids = ids;
    if resources {
        candidate.validate()?;
    } else {
        candidate.validate_structure()?;
    }
    doc.ids = candidate.ids;
    Ok(Patch::Media(Box::new(candidate.media)))
}
pub(super) fn prune(doc: &mut Document) -> Patch {
    let invalid: Vec<_> = doc
        .media
        .cues
        .iter()
        .filter(|(_, c)| {
            !doc.controls.switches.contains_key(&c.group)
                || doc.root.find(c.group).is_none_or(|n| {
                    c.child
                        .is_some_and(|id| !n.children().unwrap_or(&[]).iter().any(|x| x.id == id))
                })
        })
        .map(|(id, _)| *id)
        .collect();
    let old = doc.media.clone();
    for id in invalid {
        doc.media.cues.remove(&id);
    }
    doc.media
        .sources
        .retain(|id, _| doc.root.find(*id).is_some() || doc.media.clips.contains_key(id));
    doc.media.retain_originals();
    if doc.media == old {
        Patch::None
    } else {
        Patch::Media(Box::new(old))
    }
}
fn insert_art(doc: &mut Document, parent: Id, mut source: Document) -> Result<Patch> {
    editable(doc, parent)?;
    source.validate()?;
    ensure!(
        source.tracking.videos.is_empty(),
        "Import footage through Video / tracking; the artwork library stores static artwork"
    );
    source.artwork.apply_styles(&mut source.root);
    let index = doc.root.find(parent).unwrap().children()?.len();
    let mut geometries = Vec::new();
    let mut geometry_map = BTreeMap::new();
    for id in source.root.references().0 {
        let g = source.geometry(id)?.clone().remapped(&mut doc.ids)?;
        geometry_map.insert(id, g.id);
        geometries.push(g);
    }
    let mut mapping = BTreeMap::new();
    fn remap(
        n: &mut Node,
        ids: &mut Ids,
        map: &mut BTreeMap<Id, Id>,
        geometry: &BTreeMap<Id, Id>,
    ) -> Result<()> {
        let old = n.id;
        n.id = ids.allocate()?;
        map.insert(old, n.id);
        n.source_id.clear();
        n.locked = false;
        match &mut n.content {
            Content::Group { clip, children, .. } => {
                if let Some(g) = clip {
                    *g = geometry[g];
                }
                for c in children {
                    remap(c, ids, map, geometry)?;
                }
            }
            Content::Path {
                geometry: g, bound, ..
            } => {
                *g = geometry[g];
                *bound = false;
            }
            _ => {}
        }
        Ok(())
    }
    remap(&mut source.root, &mut doc.ids, &mut mapping, &geometry_map)?;
    let mut artwork = doc.artwork.clone();
    for (node, stack) in &source.artwork.filters {
        if let Some(new) = mapping.get(node) {
            let mut stack = stack.clone();
            for e in &mut stack {
                e.id = doc.ids.allocate()?;
            }
            artwork.filters.insert(*new, stack);
        }
    }
    for (id, e) in &source.artwork.effects {
        let Some(new) = mapping.get(id) else {
            continue;
        };
        let mut e = e.clone();
        if let Some(m) = &mut e.mask {
            m.source = mapping[&m.source];
        }
        artwork.effects.insert(*new, e);
    }
    for (id, d) in &source.artwork.drawings {
        let Some(new) = mapping.get(id) else {
            continue;
        };
        let mut d = d.clone();
        for e in &mut d.exposures {
            e.id = doc.ids.allocate()?;
            e.cell = e.cell.map(|id| mapping[&id]);
        }
        artwork.drawings.insert(*new, d);
    }
    let assets = source
        .assets
        .into_iter()
        .filter(|(id, _)| !doc.assets.contains_key(id))
        .collect();
    let mut media = doc.media.clone();
    for (owner, origin) in &source.media.sources {
        if let Some(new) = mapping.get(owner) {
            media.sources.insert(*new, origin.clone());
        }
    }
    media.originals.extend(source.media.originals);
    media.retain_originals();
    Ok(Patch::Batch(vec![
        Patch::Media(Box::new(media)),
        Patch::Insert {
            parent,
            index,
            node: Box::new(source.root),
            geometries,
            assets,
        },
        Patch::Artwork(Box::new(artwork)),
    ]))
}
