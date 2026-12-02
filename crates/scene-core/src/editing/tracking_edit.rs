use super::*;
use kurbo::Affine;
#[derive(Clone, Debug)]
pub struct DecodedVideo {
    pub name: String,
    pub width: u16,
    pub height: u16,
    pub fps_num: u32,
    pub fps_den: u32,
    pub frames: Vec<Vec<u8>>,
}
#[derive(Clone, Debug)]
pub enum TrackingEdit {
    Import {
        parent: Id,
        start: u32,
        video: DecodedVideo,
    },
    UpdateVideo(VideoReference),
    AddDraft(TrackingDraft),
    UpdateDraft(TrackingDraft),
    DeleteDraft(Id),
    Bake {
        draft: Id,
        start: u32,
        end: u32,
    },
}
impl From<TrackingEdit> for Edit {
    fn from(e: TrackingEdit) -> Self {
        Edit::Tracking(Box::new(e))
    }
}
pub(super) fn prepare_tracking(doc: &mut Document, e: TrackingEdit) -> Result<Patch> {
    let mut tracking = doc.tracking.clone();
    match e {
        TrackingEdit::Import {
            parent,
            start,
            video,
        } => {
            editable(doc, parent)?;
            ensure!(
                !video.frames.is_empty() && video.frames.len() <= VIDEO_FRAME_LIMIT,
                "Import needs 1–240 frames"
            );
            ensure!(
                video.frames.iter().map(Vec::len).sum::<usize>() <= 64 * 1024 * 1024,
                "Video frames exceed 64 MB"
            );
            let mut assets = BTreeMap::new();
            let mut frames = Vec::new();
            for bytes in video.frames {
                ensure!(
                    png_size(&bytes)? == (video.width, video.height),
                    "Video frame dimensions changed"
                );
                let hash = asset_hash(&bytes);
                if !doc.assets.contains_key(&hash) {
                    assets.entry(hash.clone()).or_insert(Asset {
                        name: video.name.clone(),
                        bytes,
                    });
                }
                frames.push(hash);
            }
            let mut video_assets = doc.tracking.asset_refs();
            video_assets.extend(frames.iter().cloned());
            let referenced_bytes: usize = video_assets
                .iter()
                .map(|id| {
                    doc.assets
                        .get(id)
                        .or_else(|| assets.get(id))
                        .unwrap()
                        .bytes
                        .len()
                })
                .sum();
            ensure!(
                referenced_bytes <= 64 * 1024 * 1024,
                "Packaged video references exceed 64 MB; remove or shorten a reference"
            );
            let all_image_bytes: usize = doc
                .assets
                .values()
                .chain(assets.values())
                .map(|a| a.bytes.len())
                .sum();
            ensure!(
                all_image_bytes <= 128 * 1024 * 1024,
                "Project image assets exceed 128 MB"
            );
            let audio_bytes: usize = doc.media.audio.values().map(|a| a.bytes.len()).sum();
            ensure!(
                all_image_bytes + audio_bytes + doc.source_svg.len() <= 140 * 1024 * 1024,
                "Reference import exceeds the project resource budget; shorten the segment"
            );
            let group = doc.ids.allocate()?;
            let image = doc.ids.allocate()?;
            let id = doc.ids.allocate()?;
            let scale = (doc.width as f64 / video.width as f64)
                .min(doc.height as f64 / video.height as f64)
                .min(1.);
            let transform = doc.world_transform(parent)?.inverse()
                * Affine::translate((
                    (doc.width as f64 - video.width as f64 * scale) / 2.,
                    (doc.height as f64 - video.height as f64 * scale) / 2.,
                ))
                * Affine::scale(scale);
            let node = Node {
                id: group,
                source_id: String::new(),
                name: format!("Video · {}", video.name),
                visible: true,
                locked: false,
                transform: transform.as_coeffs(),
                content: Content::Group {
                    opacity: 1.,
                    clip: None,
                    children: vec![Node {
                        id: image,
                        source_id: String::new(),
                        name: "Reference frames".into(),
                        visible: true,
                        locked: false,
                        transform: IDENTITY,
                        content: Content::Image {
                            asset: frames[0].clone(),
                            width: video.width,
                            height: video.height,
                        },
                    }],
                },
            };
            let source_out = frames.len() as u32;
            tracking.videos.insert(
                id,
                VideoReference {
                    id,
                    name: video.name,
                    group,
                    image,
                    width: video.width,
                    height: video.height,
                    fps_num: video.fps_num,
                    fps_den: video.fps_den,
                    frames,
                    start,
                    source_in: 0,
                    source_out,
                    preview_only: true,
                },
            );
            return Ok(Patch::Batch(vec![
                Patch::Insert {
                    parent,
                    index: doc.root.find(parent).unwrap().children()?.len(),
                    node: Box::new(node),
                    geometries: vec![],
                    assets,
                },
                Patch::Tracking(Box::new(tracking)),
            ]));
        }
        TrackingEdit::UpdateVideo(v) => {
            let old = tracking.videos.get(&v.id).context("Video missing")?;
            editable(doc, old.group)?;
            ensure!(
                old.group == v.group
                    && old.image == v.image
                    && old.frames == v.frames
                    && old.width == v.width
                    && old.height == v.height
                    && old.fps_num == v.fps_num
                    && old.fps_den == v.fps_den,
                "Source frames/rate cannot change in place; import a new reference"
            );
            tracking.videos.insert(v.id, v);
        }
        TrackingEdit::AddDraft(mut d) => {
            editable(
                doc,
                tracking
                    .videos
                    .get(&d.video)
                    .context("Video missing")?
                    .group,
            )?;
            ensure!(
                d.is_current(doc),
                "Reference timing/source changed; track it again"
            );
            let mut candidate = doc.clone();
            d.id = candidate.ids.allocate()?;
            candidate.tracking.drafts.insert(d.id, d.clone());
            candidate.validate_structure()?;
            doc.ids = candidate.ids;
            tracking.drafts.insert(d.id, d);
        }
        TrackingEdit::UpdateDraft(d) => {
            let old = tracking.drafts.get(&d.id).context("Track missing")?;
            editable(doc, tracking.videos[&old.video].group)?;
            ensure!(
                old.video == d.video
                    && old.signature == d.signature
                    && old.seed_frame == d.seed_frame
                    && old.seed == d.seed
                    && old.radius == d.radius
                    && old.search == d.search
                    && old.region == d.region
                    && old.samples.len() == d.samples.len()
                    && old
                        .samples
                        .iter()
                        .zip(&d.samples)
                        .all(|(a, b)| a.frame == b.frame),
                "Reanalyze to change source, timing, or tracking settings"
            );
            for (a, b) in old.samples.iter().zip(&d.samples) {
                ensure!(
                    a.score == b.score,
                    "Analysis scores are immutable; correct the geometry instead"
                );
                if let (Some(a), Some(b)) = (&a.transform, &b.transform) {
                    ensure!(
                        a.signal == b.signal
                            && a.features == b.features
                            && a.inliers == b.inliers
                            && a.residual == b.residual,
                        "Analysis diagnostics are immutable"
                    );
                }
                if a.position != b.position
                    || a.transform.as_ref().map(|t| t.corners)
                        != b.transform.as_ref().map(|t| t.corners)
                {
                    ensure!(
                        b.corrected && b.review == Review::Pending,
                        "Corrections must reset the sample to Pending"
                    );
                }
            }
            tracking.drafts.insert(d.id, d);
        }
        TrackingEdit::DeleteDraft(id) => {
            if let Some(d) = tracking.drafts.get(&id) {
                editable(doc, tracking.videos[&d.video].group)?;
            }
            tracking.drafts.remove(&id);
        }
        TrackingEdit::Bake { draft, start, end } => return bake(doc, draft, start, end),
    }
    Ok(Patch::Tracking(Box::new(tracking)))
}
fn bake(doc: &mut Document, id: Id, start: u32, end: u32) -> Result<Patch> {
    let d = doc.tracking.drafts.get(&id).context("Track missing")?;
    ensure!(
        d.is_current(doc),
        "Reference timing/source changed; track it again before baking"
    );
    ensure!(
        start < end && (end - start) as usize <= VIDEO_FRAME_LIMIT,
        "Bake 1–240 reviewed frames in [In,Out)"
    );
    let target = d.target.context("Choose a target layer")?;
    editable(doc, target)?;
    let v = &doc.tracking.videos[&d.video];
    let n = doc.root.find(target).context("Target missing")?;
    ensure!(
        target != doc.root.id && n.find(v.image).is_none() && n.find(v.group).is_none(),
        "Target cannot contain the reference"
    );
    ensure!(
        !v.preview_only || doc.root.find(v.group).unwrap().find(target).is_none(),
        "Put the target outside the preview-only reference group"
    );
    ensure!(
        !doc.motion
            .bodies
            .values()
            .any(|b| b.enabled && b.node == target)
            && !doc
                .motion
                .followers
                .values()
                .any(|f| f.enabled && f.node == target),
        "Disable or bake the target's procedural position driver first"
    );
    ensure!(
        !doc.motion
            .combinations
            .values()
            .any(|c| c.enabled && c.output == target),
        "Convert the generated Boolean result before attaching it"
    );
    ensure!(
        !doc.controls.clips.values().any(|clip| clip.enabled
            && clip.start < end
            && clip.end > start
            && doc.controls.actions.get(&clip.action).is_some_and(|a| a
                .tracks
                .values()
                .any(|t| t.target == Channel::LayerPosition(target)))),
        "Disable action clips controlling the target position before baking"
    );
    if d.region.is_some() {
        return bake_transform(doc, id, start, end);
    }
    let mut values = Vec::new();
    let mut offset = None;
    for frame in start..end {
        let s = d
            .samples
            .iter()
            .find(|s| s.frame == frame)
            .context("Every bake frame needs a reviewed sample; narrow the range")?;
        ensure!(
            s.review == Review::Accepted,
            "Accept or correct every sample in the bake range; gaps are not bridged"
        );
        ensure!(
            v.frame_at(&doc.animation.shot, FrameTime::frame(frame))
                .is_some(),
            "Bake frames must be inside the reference"
        );
        let evaluated = doc.evaluate_frame(FrameTime::frame(frame))?;
        ensure!(
            !evaluated.bindings.contains_key(&target)
                && !matches!(n.content, Content::Path { bound: true, .. }),
            "Choose an unbound layer or group for the tracked origin"
        );
        let p = evaluated.tracked_target_position(doc, d.video, target, s.position)?;
        let offset = *offset.get_or_insert_with(|| {
            let m = evaluated.root.find(target).unwrap().transform;
            if d.preserve_offset {
                [m[4] - p.x + d.offset[0], m[5] - p.y + d.offset[1]]
            } else {
                d.offset
            }
        });
        values.push((frame, [p.x + offset[0], p.y + offset[1]]));
    }
    let mut scratch = doc.clone();
    for a in scratch.assets.values_mut() {
        a.bytes.clear();
    }
    for a in scratch.media.audio.values_mut() {
        a.bytes.clear();
    }
    let mut history = History::default();
    for (frame, p) in values {
        history.execute(
            &mut scratch,
            "Tracked position",
            Edit::SetAnimationKey {
                target: Channel::LayerPosition(target),
                frame,
                value: AnimValue::Vector(p),
                interpolation: Interpolation::Linear,
            },
        )?;
    }
    doc.ids.next = doc.ids.next.max(scratch.ids.next);
    let ids: std::collections::BTreeSet<_> = doc
        .animation
        .tracks
        .keys()
        .chain(scratch.animation.tracks.keys())
        .copied()
        .collect();
    let patches = ids
        .into_iter()
        .filter(|id| doc.animation.tracks.get(id) != scratch.animation.tracks.get(id))
        .map(|id| Patch::AnimationTrack(id, scratch.animation.tracks.get(&id).cloned()))
        .collect();
    Ok(Patch::Batch(patches))
}
pub(super) fn prune(doc: &mut Document) -> Patch {
    let mut next = doc.tracking.clone();
    next.prune(&doc.root);
    if next == doc.tracking {
        Patch::None
    } else {
        Patch::Tracking(Box::new(std::mem::replace(&mut doc.tracking, next)))
    }
}
pub(super) fn duplicate(doc: &mut Document, mapping: &BTreeMap<Id, Id>) -> Result<Patch> {
    let mut next = doc.tracking.clone();
    let mut refs = BTreeMap::new();
    for v in doc.tracking.videos.values() {
        if let (Some(group), Some(image)) = (mapping.get(&v.group), mapping.get(&v.image)) {
            let mut copy = v.clone();
            copy.id = doc.ids.allocate()?;
            refs.insert(v.id, copy.id);
            copy.group = *group;
            copy.image = *image;
            next.videos.insert(copy.id, copy);
        }
    }
    for d in doc.tracking.drafts.values() {
        if let Some(video) = refs.get(&d.video) {
            let mut copy = d.clone();
            copy.id = doc.ids.allocate()?;
            copy.video = *video;
            copy.target = copy.target.and_then(|id| mapping.get(&id).copied());
            next.drafts.insert(copy.id, copy);
        }
    }
    Ok(Patch::Tracking(Box::new(next)))
}

fn bake_transform(doc: &mut Document, id: Id, start: u32, end: u32) -> Result<Patch> {
    let d = &doc.tracking.drafts[&id];
    let region = d.region.as_ref().unwrap();
    let target = d.target.unwrap();
    let v = &doc.tracking.videos[&d.video];
    ensure!(
        !doc.motion
            .curvers
            .values()
            .any(|c| c.enabled && c.node == target)
            && !doc
                .controls
                .meshes
                .values()
                .any(|m| m.enabled && m.node == target),
        "Remove the target's other deformer before attaching tracked motion"
    );
    let planar = region.model == TrackingModel::Planar;
    let existing_quad = doc.motion.quads.values().find(|q| q.node == target);
    ensure!(
        planar || existing_quad.is_none(),
        "Use planar mode for a perspective-warped target"
    );
    if let Some(q) = existing_quad {
        ensure!(
            q.enabled,
            "Enable or remove the target perspective warp first"
        );
    }
    let controlled = |ch: &Channel| {
        ch.node() == Some(target)
            || matches!(ch, Channel::QuadCorner { id, .. } if existing_quad.is_some_and(|q| q.id == *id))
    };
    ensure!(
        !doc.controls.clips.values().any(|clip| clip.enabled
            && clip.start < end
            && clip.end > start
            && doc
                .controls
                .actions
                .get(&clip.action)
                .is_some_and(|a| a.tracks.values().any(|t| controlled(&t.target)))),
        "Disable overlapping action clips controlling the target before baking"
    );
    let mut scratch = doc.clone();
    let mut history = History::default();
    if planar && existing_quad.is_none() {
        history.execute(
            &mut scratch,
            "Attachment perspective",
            MotionEdit::New(NewMotion::Quad { node: target }).into(),
        )?;
    }
    let quad = scratch
        .motion
        .quads
        .values()
        .find(|q| q.node == target)
        .cloned();
    let first = doc.evaluate_frame(FrameTime::frame(start))?;
    let first_sample = d
        .samples
        .iter()
        .find(|s| s.frame == start)
        .context("Bake In needs a reviewed sample")?;
    let first_map = ProjectiveMap::new(
        first_sample
            .transform
            .as_ref()
            .context("Transform sample missing")?
            .corners,
    )?;
    let initial = Affine::new(first.root.find(target).unwrap().transform);
    let mut initial_linear = initial.as_coeffs();
    initial_linear[4] = 0.;
    initial_linear[5] = 0.;
    let initial_point =
        first.tracked_target_position(doc, d.video, target, first_sample.position)?;
    let initial_attachment = if d.preserve_offset {
        initial
    } else {
        Affine::translate((initial_point.x, initial_point.y)) * Affine::new(initial_linear)
    };
    let basis = |e: &EvaluatedFrame, corners: [[f64; 2]; 4]| -> Result<Affine> {
        let a = e.tracked_target_position(doc, d.video, target, corners[0])?;
        let b = e.tracked_target_position(doc, d.video, target, corners[1])?;
        let c = e.tracked_target_position(doc, d.video, target, corners[3])?;
        if !planar {
            let fourth = e.tracked_target_position(doc, d.video, target, corners[2])?;
            ensure!(
                (fourth - (b + (c - a))).hypot() < 1e-5,
                "Reference perspective requires a planar attachment"
            );
        }
        Ok(Affine::new([
            b.x - a.x,
            b.y - a.y,
            c.x - a.x,
            c.y - a.y,
            a.x,
            a.y,
        ]))
    };
    let initial_basis = basis(&first, first_map.corners)?;
    let mut uv = [[0., 0.], [1., 0.], [1., 1.], [0., 1.]];
    if planar && d.preserve_offset {
        let q = quad.as_ref().unwrap();
        let [x0, y0, x1, y1] = q.rect;
        for (i, p) in [[x0, y0], [x1, y0], [x1, y1], [x0, y1]]
            .into_iter()
            .enumerate()
        {
            let local = first
                .quads
                .get(&target)
                .map_or(Ok(point(p)), |q| q.warp(point(p)))?;
            let screen =
                first.projected_point(doc, target, first.root.world_transform(target)? * local)?;
            let pixel =
                first.video_pixel(doc, d.video, first.unprojected_point(doc, v.image, screen)?)?;
            let p = first_map.unproject(pixel)?;
            uv[i] = [p.x, p.y];
        }
    }
    let base = doc.root.find(target).unwrap().transform;
    let base_linear = Affine::new([base[0], base[1], base[2], base[3], 0., 0.]);
    ensure!(
        base_linear.determinant().abs() > 1e-10,
        "Target transform is singular"
    );
    let mut last_angle: Option<f64> = None;
    for frame in start..end {
        let s = d
            .samples
            .iter()
            .find(|s| s.frame == frame)
            .context("Every bake frame needs a reviewed sample; narrow the range")?;
        ensure!(
            s.review == Review::Accepted && d.can_accept(s),
            "Correct and accept every sample; unreviewed or occluded gaps are not bridged"
        );
        ensure!(
            v.frame_at(&doc.animation.shot, FrameTime::frame(frame))
                .is_some(),
            "Bake range extends outside the reference"
        );
        let e = doc.evaluate_frame(FrameTime::frame(frame))?;
        ensure!(
            !e.bindings.contains_key(&target)
                && !matches!(
                    doc.root.find(target).unwrap().content,
                    Content::Path { bound: true, .. }
                ),
            "Choose an unbound attachment layer/group"
        );
        let t = s.transform.as_ref().context("Transform sample missing")?;
        let mut keys = Vec::new();
        if planar {
            let map = ProjectiveMap::new(t.corners)?;
            let local = Affine::new(e.root.find(target).unwrap().transform).inverse();
            let mut corners = [[0.; 2]; 4];
            for i in 0..4 {
                let p = map.project(point(uv[i]))?;
                let p = e.tracked_target_position(doc, d.video, target, [p.x, p.y])?;
                let p = local * kurbo::Point::new(p.x + d.offset[0], p.y + d.offset[1]);
                corners[i] = [p.x, p.y];
                keys.push((
                    Channel::QuadCorner {
                        id: quad.as_ref().unwrap().id,
                        index: i as u8,
                    },
                    AnimValue::Vector(corners[i]),
                ));
            }
            ProjectiveMap::new(corners)?;
        } else {
            let desired = Affine::translate((d.offset[0], d.offset[1]))
                * basis(&e, t.corners)?
                * initial_basis.inverse()
                * initial_attachment;
            let m = desired.as_coeffs();
            let relative =
                (base_linear.inverse() * Affine::new([m[0], m[1], m[2], m[3], 0., 0.])).as_coeffs();
            let sx = relative[0].hypot(relative[1]);
            let sy = relative[2].hypot(relative[3]);
            ensure!(
                relative[0] * relative[3] - relative[1] * relative[2] > 1e-10
                    && (relative[0] * relative[2] + relative[1] * relative[3]).abs()
                        <= 1e-5 * sx * sy,
                "Attachment would require shear/reflection; use an unscaled attachment group or planar artwork"
            );
            let mut angle = relative[1].atan2(relative[0]);
            if let Some(last) = last_angle {
                while angle - last > std::f64::consts::PI {
                    angle -= std::f64::consts::TAU;
                }
                while angle - last < -std::f64::consts::PI {
                    angle += std::f64::consts::TAU;
                }
            }
            last_angle = Some(angle);
            keys.push((
                Channel::LayerPosition(target),
                AnimValue::Vector([m[4], m[5]]),
            ));
            keys.push((Channel::LayerRotation(target), AnimValue::Angle(angle)));
            keys.push((Channel::LayerScale(target), AnimValue::Vector([sx, sy])));
        }
        history.execute(
            &mut scratch,
            "Tracked attachment",
            Edit::Batch(
                keys.into_iter()
                    .map(|(target, value)| Edit::SetAnimationKey {
                        target,
                        frame,
                        value,
                        interpolation: Interpolation::Linear,
                    })
                    .collect(),
            ),
        )?;
    }
    // Validate the complete candidate before advancing the authored allocator.
    scratch.validate_structure()?;
    for frame in start..end {
        scratch.evaluate_frame(FrameTime::frame(frame))?;
    }
    let mut patches = Vec::new();
    if scratch.motion != doc.motion {
        patches.push(Patch::Motion(Box::new(scratch.motion.clone())));
    }
    let ids: std::collections::BTreeSet<_> = doc
        .animation
        .tracks
        .keys()
        .chain(scratch.animation.tracks.keys())
        .copied()
        .collect();
    for id in ids {
        if doc.animation.tracks.get(&id) != scratch.animation.tracks.get(&id) {
            patches.push(Patch::AnimationTrack(
                id,
                scratch.animation.tracks.get(&id).cloned(),
            ));
        }
    }
    doc.ids = scratch.ids;
    Ok(Patch::Batch(patches))
}
