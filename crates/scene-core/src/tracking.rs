use crate::*;
use anyhow::{Context, Result, ensure};
use kurbo::Point;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};
pub const VIDEO_FRAME_LIMIT: usize = 240;
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct VideoReference {
    pub id: Id,
    pub name: String,
    pub group: Id,
    pub image: Id,
    pub width: u16,
    pub height: u16,
    pub fps_num: u32,
    pub fps_den: u32,
    pub frames: Vec<String>,
    pub start: u32,
    pub source_in: u32,
    pub source_out: u32,
    pub preview_only: bool,
}
impl VideoReference {
    pub fn frame_at(&self, shot: &Shot, time: FrameTime) -> Option<usize> {
        let elapsed = time.numerator as i128 - self.start as i128 * time.denominator as i128;
        if elapsed < 0 {
            return None;
        }
        let index = self.source_in as i128
            + elapsed * self.fps_num as i128 * shot.fps_den as i128
                / (time.denominator as i128 * self.fps_den as i128 * shot.fps_num as i128);
        (index < self.source_out as i128).then_some(index as usize)
    }
    pub fn end_frame(&self, shot: &Shot) -> Result<u32> {
        let n = (self.source_out as u128).saturating_sub(self.source_in as u128)
            * self.fps_den as u128
            * shot.fps_num as u128;
        let d = self.fps_num as u128 * shot.fps_den as u128;
        ensure!(d > 0, "Invalid video rate");
        let end = self.start as u128 + n.div_ceil(d);
        ensure!(
            end <= MAX_FRAME as u128,
            "Video timing exceeds frame bounds"
        );
        Ok(end as u32)
    }
    pub fn signature(&self, shot: &Shot) -> String {
        asset_hash(
            format!(
                "{}:{}:{}:{}:{}:{}:{}:{}:{}:{}",
                self.width,
                self.height,
                self.start,
                self.source_in,
                self.source_out,
                self.fps_num,
                self.fps_den,
                shot.fps_num,
                shot.fps_den,
                self.frames.join(",")
            )
            .as_bytes(),
        )
    }
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub enum Review {
    Pending,
    Accepted,
    Rejected,
}
#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub enum TrackingModel {
    Similarity,
    Planar,
}
#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub enum TrackingSignal {
    Tracked,
    Uncertain,
    Occluded,
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct TrackingRegion {
    pub version: u32,
    pub model: TrackingModel,
    /// Clockwise source pixels: upper-left, upper-right, lower-right, lower-left.
    pub corners: [[f64; 2]; 4],
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct TrackingTransform {
    pub corners: [[f64; 2]; 4],
    pub signal: TrackingSignal,
    pub features: u16,
    pub inliers: u16,
    pub residual: f64,
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct TrackingSample {
    pub frame: u32,
    pub position: [f64; 2],
    pub score: f64,
    pub review: Review,
    pub corrected: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub transform: Option<TrackingTransform>,
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct TrackingDraft {
    pub id: Id,
    pub video: Id,
    pub name: String,
    pub signature: String,
    pub seed_frame: u32,
    pub seed: [f64; 2],
    pub radius: u8,
    pub search: u8,
    pub samples: Vec<TrackingSample>,
    pub target: Option<Id>,
    pub preserve_offset: bool,
    pub offset: [f64; 2],
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub region: Option<TrackingRegion>,
}
impl TrackingDraft {
    pub fn can_accept(&self, sample: &TrackingSample) -> bool {
        sample.corrected
            || sample
                .transform
                .as_ref()
                .is_none_or(|t| t.signal == TrackingSignal::Tracked)
    }
    pub fn is_current(&self, doc: &Document) -> bool {
        doc.tracking
            .videos
            .get(&self.video)
            .is_some_and(|v| v.signature(&doc.animation.shot) == self.signature)
    }
}
#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq)]
pub struct Tracking {
    pub videos: BTreeMap<Id, VideoReference>,
    pub drafts: BTreeMap<Id, TrackingDraft>,
}
impl Tracking {
    pub fn asset_refs(&self) -> BTreeSet<String> {
        self.videos
            .values()
            .flat_map(|v| v.frames.iter().cloned())
            .collect()
    }
    pub fn validate(&self, doc: &Document, used: &mut BTreeSet<Id>) -> Result<()> {
        ensure!(
            self.videos.len() <= 16 && self.drafts.len() <= 64,
            "Reference/track limit exceeded (16 videos, 64 drafts)"
        );
        let mut owners = BTreeSet::new();
        for (id, v) in &self.videos {
            ensure!(
                *id == v.id && *id > 0 && used.insert(*id),
                "Duplicate video identity"
            );
            let group = doc.root.find(v.group).context("Reference group missing")?;
            ensure!(
                v.group != doc.root.id
                    && owners.insert(v.group)
                    && owners.insert(v.image)
                    && doc.parent_of(v.image).is_some_and(|p| p.0 == v.group)
                    && group.children().is_ok(),
                "Invalid video owner hierarchy"
            );
            ensure!(
                !doc.artwork.drawings.contains_key(&v.group)
                    && !doc.controls.switches.contains_key(&v.group)
                    && !doc.motion.rigs.values().any(|r| r.group == v.group),
                "A video group cannot also own drawings, switches, or alternate rigs"
            );
            ensure!(
                v.width > 0
                    && v.height > 0
                    && v.width <= 1280
                    && v.height <= 720
                    && v.fps_den > 0
                    && v.fps_num > 0
                    && v.fps_num as u64 >= v.fps_den as u64
                    && v.fps_num as u64 <= 60 * v.fps_den as u64
                    && v.fps_den <= 1000000,
                "Video reference supports 1–60 fps, up to 1280 × 720"
            );
            ensure!(
                v.name.len() <= 1024
                    && !v.frames.is_empty()
                    && v.frames.len() <= VIDEO_FRAME_LIMIT
                    && v.source_in < v.source_out
                    && v.source_out as usize <= v.frames.len(),
                "Invalid video frames or source trim"
            );
            v.end_frame(&doc.animation.shot)?;
            ensure!(
                v.frames
                    .iter()
                    .all(|h| h.len() == 64 && doc.assets.contains_key(h)),
                "Missing packaged video frame"
            );
            ensure!(
                matches!(&doc.root.find(v.image).context("Video image missing")?.content,Content::Image{asset,width,height}if asset==&v.frames[0]&&*width==v.width&&*height==v.height),
                "Reference image must retain its first source frame and dimensions"
            );
            ensure!(
                !v.preview_only
                    || !doc
                        .artwork
                        .effects
                        .values()
                        .any(|e| e.mask.as_ref().is_some_and(|m| m.source == v.group
                            || group.find(m.source).is_some()
                            || doc
                                .root
                                .find(m.source)
                                .is_some_and(|n| n.find(v.group).is_some()))),
                "Preview-only video cannot be an export mask source; include it in output or remove the mask"
            );
        }
        for (id, d) in &self.drafts {
            ensure!(
                *id == d.id && *id > 0 && used.insert(*id),
                "Duplicate tracking identity"
            );
            let v = self
                .videos
                .get(&d.video)
                .context("Tracking video missing")?;
            ensure!(
                d.name.len() <= 1024
                    && d.signature.len() == 64
                    && (4..=16).contains(&d.radius)
                    && (2..=64).contains(&d.search)
                    && !d.samples.is_empty()
                    && d.samples.len() <= VIDEO_FRAME_LIMIT
                    && d.samples.windows(2).all(|p| p[0].frame < p[1].frame),
                "Invalid tracking settings or sample order"
            );
            let inside = |p: [f64; 2]| {
                p[0].is_finite()
                    && p[1].is_finite()
                    && p[0] >= 0.
                    && p[1] >= 0.
                    && p[0] < v.width as f64
                    && p[1] < v.height as f64
            };
            if let Some(region) = &d.region {
                ensure!(
                    region.version == 1,
                    "Unsupported tracking transform version"
                );
                ProjectiveMap::new(region.corners)?;
                let [[x0, y0], [x1, y1], [x2, y2], [x3, y3]] = region.corners;
                ensure!(
                    (x0 - x3).abs() < 1e-8
                        && (x1 - x2).abs() < 1e-8
                        && (y0 - y1).abs() < 1e-8
                        && (y2 - y3).abs() < 1e-8
                        && x1 - x0 >= 32.
                        && y3 - y0 >= 32.
                        && (d.seed[0] - (x0 + x1) / 2.).abs() < 1e-8
                        && (d.seed[1] - (y0 + y3) / 2.).abs() < 1e-8,
                    "Tracking seed region must be a rectangle centered on its seed"
                );
                ensure!(
                    region.corners.iter().all(|p| inside(*p)),
                    "Tracking region must be inside the reference"
                );
                for s in &d.samples {
                    let t = s.transform.as_ref().context("Transform sample missing")?;
                    let map = ProjectiveMap::new(t.corners)?;
                    let center = map.project(Point::new(0.5, 0.5))?;
                    ensure!(
                        t.corners.iter().all(|p| inside(*p))
                            && (center - point(s.position)).hypot() < 1e-5,
                        "Transform sample center or bounds are invalid"
                    );
                    ensure!(
                        t.inliers <= t.features
                            && t.features <= 64
                            && t.residual.is_finite()
                            && (0. ..=1000.).contains(&t.residual),
                        "Invalid tracking diagnostics"
                    );
                    if region.model == TrackingModel::Similarity {
                        let a = point(t.corners[1]) - point(t.corners[0]);
                        let b = point(t.corners[3]) - point(t.corners[0]);
                        let sa = (point(region.corners[1]) - point(region.corners[0])).hypot();
                        let sb = (point(region.corners[3]) - point(region.corners[0])).hypot();
                        ensure!(
                            a.dot(b).abs() < 1e-5 * a.hypot() * b.hypot()
                                && (a.hypot() / sa - b.hypot() / sb).abs() < 1e-5
                                && (point(t.corners[2]) - (point(t.corners[1]) + b)).hypot() < 1e-5,
                            "Similarity samples must preserve aspect and right angles"
                        );
                    }
                    ensure!(
                        s.review != Review::Accepted || d.can_accept(s),
                        "Correct uncertain/occluded samples before accepting them"
                    );
                }
            } else {
                ensure!(
                    d.samples.iter().all(|s| s.transform.is_none()),
                    "Transform samples require a tracking region"
                );
            }
            ensure!(
                inside(d.seed)
                    && d.samples.iter().any(|s| s.frame == d.seed_frame)
                    && d.samples.iter().all(|s| s.frame < MAX_FRAME
                        && inside(s.position)
                        && s.score.is_finite()
                        && (-1. ..=1.).contains(&s.score)),
                "Invalid track point or confidence"
            );
            ensure!(
                d.target.is_none_or(|id| doc.root.find(id).is_some())
                    && d.offset.iter().all(|v| v.is_finite() && v.abs() <= 1e6),
                "Invalid tracking target/offset"
            );
        }
        Ok(())
    }
    pub fn validate_assets(&self, doc: &Document) -> Result<()> {
        let assets = self.asset_refs();
        let mut total = 0;
        for h in &assets {
            let bytes = &doc.assets[h].bytes;
            total += bytes.len();
        }
        ensure!(
            total <= 64 * 1024 * 1024,
            "Packaged video frames exceed 64 MB total"
        );
        for v in self.videos.values() {
            for h in &v.frames {
                ensure!(
                    png_size(&doc.assets[h].bytes)? == (v.width, v.height),
                    "Video frame dimensions changed"
                );
            }
        }
        Ok(())
    }
    pub fn setup(&self, root: &mut Node) {
        for v in self.videos.values() {
            if let Some(n) = root.find_mut(v.image)
                && let Content::Image { asset, .. } = &mut n.content
                && let Some(h) = v.frames.get(v.source_in as usize)
            {
                *asset = h.clone();
            }
        }
    }
    pub fn evaluate(
        &self,
        doc: &Document,
        frame: &mut EvaluatedFrame,
        time: FrameTime,
    ) -> Result<()> {
        for v in self.videos.values() {
            let sample = v.frame_at(&doc.animation.shot, time);
            frame
                .root
                .find_mut(v.group)
                .context("Reference group missing")?
                .visible &= sample.is_some();
            if let Some(index) = sample
                && let Content::Image { asset, .. } = &mut frame
                    .root
                    .find_mut(v.image)
                    .context("Reference image missing")?
                    .content
            {
                *asset = v.frames[index].clone();
            }
        }
        Ok(())
    }
    pub fn prune(&mut self, root: &Node) {
        self.videos.retain(|_, v| {
            root.find(v.group).is_some_and(|g| {
                g.children()
                    .is_ok_and(|c| c.iter().any(|n| n.id == v.image))
            })
        });
        self.drafts
            .retain(|_, d| self.videos.contains_key(&d.video));
        for d in self.drafts.values_mut() {
            if d.target.is_some_and(|id| root.find(id).is_none()) {
                d.target = None;
            }
        }
    }
}
impl EvaluatedFrame {
    pub fn video_point(&self, doc: &Document, video: Id, p: Point) -> Result<Point> {
        let v = doc.tracking.videos.get(&video).context("Video missing")?;
        let p = if let Some(q) = self.quads.get(&v.image) {
            q.warp(p)?
        } else {
            p
        };
        Ok(self.root.world_transform(v.image)? * p)
    }
    pub fn video_pixel(&self, doc: &Document, video: Id, p: Point) -> Result<Point> {
        let v = doc.tracking.videos.get(&video).context("Video missing")?;
        let local = self.root.world_transform(v.image)?.inverse() * p;
        if let Some(q) = self.quads.get(&v.image) {
            let uv = q.map.unproject(local)?;
            let [x0, y0, x1, y1] = q.source.rect;
            Ok(Point::new(x0 + uv.x * (x1 - x0), y0 + uv.y * (y1 - y0)))
        } else {
            Ok(local)
        }
    }
    pub fn tracked_target_position(
        &self,
        doc: &Document,
        video: Id,
        target: Id,
        p: [f64; 2],
    ) -> Result<Point> {
        let v = &doc.tracking.videos[&video];
        let world = self.video_point(doc, video, point(p))?;
        let camera = self.projected_point(doc, v.image, world)?;
        let world = self.unprojected_point(doc, target, camera)?;
        let parent = doc.parent_of(target).context("Target cannot be root")?.0;
        Ok(self.root.world_transform(parent)?.inverse() * world)
    }
}
