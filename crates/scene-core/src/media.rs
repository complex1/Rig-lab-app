use crate::*;
use anyhow::{Context, Result, ensure};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct WavInfo {
    pub rate: u32,
    pub channels: u16,
    pub frames: u64,
    pub data_offset: usize,
    pub data_len: usize,
}
pub fn wav_info(bytes: &[u8]) -> Result<WavInfo> {
    ensure!(
        bytes.len() >= 12 && &bytes[..4] == b"RIFF" && &bytes[8..12] == b"WAVE",
        "Import a RIFF/WAVE PCM16 file"
    );
    let end = u32::from_le_bytes(bytes[4..8].try_into()?) as usize + 8;
    ensure!(
        end == bytes.len() && end <= 128 * 1024 * 1024,
        "WAV length is invalid or exceeds 128 MB"
    );
    let (mut pos, mut format, mut data) = (12, None, None);
    while pos < end {
        ensure!(pos + 8 <= end, "Truncated WAV chunk");
        let tag = &bytes[pos..pos + 4];
        let n = u32::from_le_bytes(bytes[pos + 4..pos + 8].try_into()?) as usize;
        pos += 8;
        ensure!(n <= end - pos, "Truncated WAV payload");
        if tag == b"fmt " {
            ensure!(format.is_none() && n >= 16, "Invalid WAV format chunk");
            let f = &bytes[pos..pos + n];
            let u16at = |i| u16::from_le_bytes([f[i], f[i + 1]]);
            let u32at = |i| u32::from_le_bytes([f[i], f[i + 1], f[i + 2], f[i + 3]]);
            let channels = u16at(2);
            let rate = u32at(4);
            ensure!(
                u16at(0) == 1
                    && (channels == 1 || channels == 2)
                    && u16at(14) == 16
                    && (8000..=192000).contains(&rate)
                    && u16at(12) == channels * 2
                    && u32at(8) == rate * channels as u32 * 2,
                "WAV needs mono/stereo PCM16 at 8–192 kHz"
            );
            format = Some((rate, channels));
        }
        if tag == b"data" {
            ensure!(data.is_none(), "Multiple WAV data chunks");
            data = Some((pos, n));
        }
        pos += n + (n % 2);
        ensure!(pos <= end, "Missing WAV chunk padding");
    }
    let (rate, channels) = format.context("Missing WAV format")?;
    let (data_offset, data_len) = data.context("Missing WAV samples")?;
    ensure!(
        data_len > 0 && data_len % (channels as usize * 2) == 0,
        "Invalid WAV block alignment"
    );
    let frames = (data_len / (channels as usize * 2)) as u64;
    ensure!(frames <= rate as u64 * 600, "WAV exceeds ten minutes");
    Ok(WavInfo {
        rate,
        channels,
        frames,
        data_offset,
        data_len,
    })
}
pub fn pcm16_wav(samples: &[i16], rate: u32, channels: u16) -> Result<Vec<u8>> {
    ensure!(
        (channels == 1 || channels == 2)
            && (8000..=192000).contains(&rate)
            && samples.len().is_multiple_of(channels as usize)
            && samples.len() * 2 <= 128 * 1024 * 1024,
        "Invalid PCM output"
    );
    let n = (samples.len() * 2) as u32;
    let mut b = Vec::with_capacity(n as usize + 44);
    b.extend(b"RIFF");
    b.extend((36 + n).to_le_bytes());
    b.extend(b"WAVEfmt ");
    b.extend(16u32.to_le_bytes());
    b.extend(1u16.to_le_bytes());
    b.extend(channels.to_le_bytes());
    b.extend(rate.to_le_bytes());
    b.extend((rate * channels as u32 * 2).to_le_bytes());
    b.extend((channels * 2).to_le_bytes());
    b.extend(16u16.to_le_bytes());
    b.extend(b"data");
    b.extend(n.to_le_bytes());
    for s in samples {
        b.extend(s.to_le_bytes());
    }
    Ok(b)
}
impl WavInfo {
    pub fn sample(self, bytes: &[u8], frame: u64, channel: usize) -> f64 {
        if frame >= self.frames {
            return 0.;
        }
        let i = self.data_offset
            + (frame as usize * self.channels as usize + channel.min(self.channels as usize - 1))
                * 2;
        i16::from_le_bytes([bytes[i], bytes[i + 1]]) as f64 / 32768.
    }
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct AudioClip {
    pub id: Id,
    pub name: String,
    pub asset: String,
    pub start: u32,
    pub source_in: u64,
    pub source_out: u64,
    pub gain: f32,
    pub muted: bool,
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct MouthCue {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub viseme: Option<Viseme>,
    pub id: Id,
    pub clip: Id,
    pub start: u32,
    pub end: u32,
    pub group: NodeId,
    pub child: Option<NodeId>,
}
#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq)]
pub struct Media {
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub originals: BTreeMap<String, Asset>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub sources: BTreeMap<Id, MediaOrigin>,
    pub audio: BTreeMap<String, Asset>,
    pub clips: BTreeMap<Id, AudioClip>,
    pub cues: BTreeMap<Id, MouthCue>,
}
impl Media {
    pub fn validate(&self, doc: &Document, used: &mut BTreeSet<Id>) -> Result<()> {
        ensure!(
            self.clips.len() <= 64 && self.cues.len() <= 100000 && self.audio.len() <= 64,
            "Media count exceeds limits"
        );
        for (id, c) in &self.clips {
            ensure!(
                *id == c.id
                    && *id > 0
                    && used.insert(*id)
                    && c.name.len() <= 1024
                    && c.start < MAX_FRAME
                    && c.source_in < c.source_out
                    && c.gain.is_finite()
                    && (0. ..=4.).contains(&c.gain)
                    && self.audio.contains_key(&c.asset),
                "Invalid audio clip"
            );
        }
        ensure!(
            self.originals.len() <= 128 && self.sources.len() <= 256,
            "Too many original media sources"
        );
        for (owner, source) in &self.sources {
            ensure!(
                (doc.root.find(*owner).is_some() || self.clips.contains_key(owner))
                    && self.originals.contains_key(&source.original)
                    && !source.format.is_empty()
                    && source.format.len() <= 32
                    && !source.adapter.is_empty()
                    && source.adapter.len() <= 256,
                "Invalid original media reference"
            );
        }
        let mut ranges: BTreeMap<Id, Vec<(u32, u32)>> = BTreeMap::new();
        for (id, c) in &self.cues {
            ensure!(
                *id == c.id
                    && *id > 0
                    && used.insert(*id)
                    && self.clips.contains_key(&c.clip)
                    && c.start < c.end
                    && c.end <= MAX_FRAME
                    && doc.controls.switches.contains_key(&c.group),
                "Invalid mouth cue"
            );
            let children = doc
                .root
                .find(c.group)
                .context("Cue group is missing")?
                .children()?;
            ensure!(
                c.child.is_none_or(|id| children.iter().any(|n| n.id == id)),
                "Mouth cue needs a direct switch child"
            );
            ranges.entry(c.group).or_default().push((c.start, c.end));
        }
        for v in ranges.values_mut() {
            v.sort_unstable();
            ensure!(
                v.windows(2).all(|p| p[0].1 <= p[1].0),
                "Mouth cues overlap on the same switch group"
            );
        }
        Ok(())
    }
    pub fn validate_assets(&self) -> Result<()> {
        let mut total = 0;
        for (id, a) in &self.audio {
            total += a.bytes.len();
            ensure!(
                a.bytes.len() <= 64 * 1024 * 1024,
                "Audio source exceeds 64 MB"
            );
            ensure!(
                *id == asset_hash(&a.bytes) && a.name.len() <= 1024,
                "Audio checksum or name is invalid"
            );
            wav_info(&a.bytes)?;
        }
        for (id, a) in &self.originals {
            ensure!(
                !a.bytes.is_empty()
                    && a.bytes.len() <= 128 * 1024 * 1024
                    && *id == asset_hash(&a.bytes)
                    && a.name.len() <= 1024,
                "Invalid original media bytes, name or checksum"
            );
            total += a.bytes.len();
        }
        ensure!(
            total <= 128 * 1024 * 1024,
            "Decoded audio and original media exceed 128 MB"
        );
        for c in self.clips.values() {
            let a = self.audio.get(&c.asset).context("Missing audio")?;
            ensure!(
                c.source_out <= wav_info(&a.bytes)?.frames,
                "Audio trim exceeds source samples"
            );
        }
        Ok(())
    }
    pub fn clip_end(&self, clip: &AudioClip, shot: &Shot) -> Result<f64> {
        let a = self.audio.get(&clip.asset).context("Missing audio")?;
        let info = wav_info(&a.bytes)?;
        Ok(clip.start as f64
            + (clip.source_out - clip.source_in) as f64 / info.rate as f64 * shot.fps_num as f64
                / shot.fps_den as f64)
    }
    pub fn apply_cues(
        &self,
        doc: &Document,
        frame: &mut EvaluatedFrame,
        time: FrameTime,
    ) -> Result<()> {
        for c in self.cues.values() {
            let t = time.as_f64();
            let clip = &self.clips[&c.clip];
            if t >= c.start as f64
                && t < c.end as f64
                && t >= clip.start as f64
                && t < self.clip_end(clip, &doc.animation.shot)?
            {
                for child in frame
                    .root
                    .find_mut(c.group)
                    .context("Mouth group missing")?
                    .children_mut()?
                {
                    let visible = match frame.values.get(&Channel::LayerVisible(child.id)) {
                        Some(AnimValue::Bool(v)) => *v,
                        _ => doc.root.find(child.id).is_some_and(|n| n.visible),
                    };
                    child.visible = Some(child.id) == c.child && visible;
                }
            }
        }
        Ok(())
    }
    pub fn mix(&self, shot: &Shot, start: u32, end: u32) -> Result<Vec<u8>> {
        ensure!(
            start < end && end <= MAX_FRAME,
            "Audio range must be [In,Out)"
        );
        let count =
            ((end - start) as u64 * shot.fps_den as u64 * 48000 / shot.fps_num as u64) as usize;
        ensure!(
            count > 0 && count <= 48000 * 600,
            "Audio mix supports up to ten minutes"
        );
        let mut samples = vec![0f64; count * 2];
        for c in self.clips.values().filter(|c| !c.muted && c.gain > 0.) {
            let bytes = &self.audio.get(&c.asset).context("Missing audio")?.bytes;
            let info = wav_info(bytes)?;
            for i in 0..count {
                let seconds = (start as f64 - c.start as f64) * shot.fps_den as f64
                    / shot.fps_num as f64
                    + i as f64 / 48000.;
                if seconds < 0. {
                    continue;
                }
                let p = c.source_in as f64 + seconds * info.rate as f64;
                if p >= c.source_out as f64 {
                    continue;
                }
                let a = p.floor() as u64;
                let t = p - a as f64;
                for ch in 0..2 {
                    let x = info.sample(bytes, a, ch);
                    let y = if a + 1 < c.source_out {
                        info.sample(bytes, a + 1, ch)
                    } else {
                        x
                    };
                    samples[i * 2 + ch] += (x + (y - x) * t) * c.gain as f64;
                }
            }
        }
        pcm16_wav(
            &samples
                .into_iter()
                .map(|s| (s.clamp(-1., 32767. / 32768.) * 32768.).round() as i16)
                .collect::<Vec<_>>(),
            48000,
            2,
        )
    }
    pub fn amplitude(&self, clip: &AudioClip, shot: &Shot, frame: u32) -> Result<f64> {
        let b = &self.audio.get(&clip.asset).context("Missing audio")?.bytes;
        let w = wav_info(b)?;
        let sec = (frame as f64 - clip.start as f64) * shot.fps_den as f64 / shot.fps_num as f64;
        if sec < 0. {
            return Ok(0.);
        }
        let a = clip.source_in + (sec * w.rate as f64) as u64;
        let end = (a + (w.rate as u64 * shot.fps_den as u64 / shot.fps_num as u64).max(1))
            .min(clip.source_out);
        if a >= end {
            return Ok(0.);
        }
        let mut sum = 0.;
        for i in a..end {
            for ch in 0..w.channels as usize {
                sum += w.sample(b, i, ch).powi(2);
            }
        }
        Ok((sum / ((end - a) * w.channels as u64) as f64).sqrt())
    }
}
impl Document {
    pub fn artwork_fragment(&self, node: Id) -> Result<Document> {
        ensure!(
            !self.tracking.videos.values().any(|v| self
                .root
                .find(node)
                .is_some_and(|n| n.find(v.group).is_some() || n.find(v.image).is_some())),
            "Video references stay in projects; export a still for the artwork library"
        );
        ensure!(
            !self.scene.spatial.as_ref().is_some_and(|s| s
                .poses
                .keys()
                .any(|id| self.root.find(node).is_some_and(|n| n.find(*id).is_some()))),
            "3D plane/geometry data stays in projects; export a 2D still for the artwork library"
        );
        ensure!(
            !self.scene.spatial.as_ref().is_some_and(|s| self
                .plane_owner(node)
                .is_ok_and(|owner| s.poses.contains_key(&owner))),
            "Capture artwork before assigning its 3D plane, or export a 2D still"
        );
        let mut root = self.root.clone();
        self.artwork.apply_styles(&mut root);
        let mut selection = root
            .find(node)
            .context("Select artwork to add to the library")?
            .clone();
        selection.transform = self.world_transform(node)?.as_coeffs();
        fn unbind(n: &mut Node) {
            n.locked = false;
            if let Content::Path { bound, .. } = &mut n.content {
                *bound = false;
            }
            if let Content::Group { children, .. } = &mut n.content {
                for c in children {
                    unbind(c);
                }
            }
        }
        unbind(&mut selection);
        let mut out = Document::new(&selection.name, self.width, self.height)?;
        out.ids = self.ids.clone();
        out.root.id = out.ids.allocate()?;
        out.root.children_mut()?.push(selection.clone());
        let (gs, assets) = selection.references();
        out.geometries = self
            .geometries
            .iter()
            .filter(|(id, _)| gs.contains(id))
            .map(|(id, g)| (*id, g.clone()))
            .collect();
        out.assets = self
            .assets
            .iter()
            .filter(|(id, _)| assets.contains(*id))
            .map(|(id, a)| (id.clone(), a.clone()))
            .collect();
        out.artwork.effects = self
            .artwork
            .effects
            .iter()
            .filter(|(id, _)| selection.find(**id).is_some())
            .map(|(id, e)| (*id, e.clone()))
            .collect();
        out.artwork.drawings = self
            .artwork
            .drawings
            .iter()
            .filter(|(id, _)| selection.find(**id).is_some())
            .map(|(id, d)| (*id, d.clone()))
            .collect();
        out.artwork.filters = self
            .artwork
            .filters
            .iter()
            .filter(|(id, _)| selection.find(**id).is_some())
            .map(|(id, s)| (*id, s.clone()))
            .collect();
        out.media.sources = self
            .media
            .sources
            .iter()
            .filter(|(id, _)| selection.find(**id).is_some())
            .map(|(id, s)| (*id, s.clone()))
            .collect();
        if !out.media.sources.contains_key(&node) {
            let mut owner = node;
            loop {
                if let Some(source) = self.media.sources.get(&owner) {
                    out.media.sources.insert(node, source.clone());
                    break;
                }
                let Some((parent, _)) = self.parent_of(owner) else {
                    break;
                };
                owner = parent;
            }
        }
        out.media.originals = self.media.originals.clone();
        out.media.retain_originals();
        out.animation.shot = self.animation.shot.clone();
        out.validate()?;
        Ok(out)
    }
}
