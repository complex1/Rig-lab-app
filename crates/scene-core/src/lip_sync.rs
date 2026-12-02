//! Recognizer-independent, reviewed phonetic mouth timing.
use crate::*;
use anyhow::{Context, Result, ensure};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum Viseme {
    A,
    B,
    C,
    D,
    E,
    F,
    G,
    H,
    X,
}
impl Viseme {
    pub const ALL: [Self; 9] = [
        Self::A,
        Self::B,
        Self::C,
        Self::D,
        Self::E,
        Self::F,
        Self::G,
        Self::H,
        Self::X,
    ];
    pub fn label(self) -> &'static str {
        match self {
            Self::A => "A · closed / M B P",
            Self::B => "B · teeth / consonants",
            Self::C => "C · open / E",
            Self::D => "D · wide / A",
            Self::E => "E · rounded / O",
            Self::F => "F · puckered / U",
            Self::G => "G · lip / F V",
            Self::H => "H · tongue / L",
            Self::X => "X · rest",
        }
    }
}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct VisemeSpan {
    pub start: f64,
    pub end: f64,
    #[serde(rename = "value")]
    pub shape: Viseme,
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct MediaOrigin {
    pub original: String,
    pub format: String,
    pub adapter: String,
}
impl Media {
    pub fn retain_originals(&mut self) {
        let used: std::collections::BTreeSet<_> =
            self.sources.values().map(|s| s.original.clone()).collect();
        self.originals.retain(|h, _| used.contains(h));
    }
    pub fn lip_sync_draft(
        &self,
        doc: &Document,
        clip: Id,
        group: Id,
        spans: &[VisemeSpan],
        mapping: &BTreeMap<Viseme, Option<Id>>,
    ) -> Result<Vec<MouthCue>> {
        ensure!(
            doc.controls.switches.contains_key(&group),
            "Choose a mouth switch group"
        );
        let children = doc
            .root
            .find(group)
            .context("Mouth group missing")?
            .children()?;
        let c = self.clips.get(&clip).context("Audio clip missing")?;
        let info = wav_info(&self.audio.get(&c.asset).context("Audio missing")?.bytes)?;
        let seconds = (c.source_out - c.source_in) as f64 / info.rate as f64;
        ensure!(
            !spans.is_empty() && spans.len() <= 100000,
            "Recognizer needs 1–100000 mouth spans"
        );
        let mut previous = 0.;
        let mut result: Vec<MouthCue> = Vec::new();
        let limit =
            (self.clip_end(c, &doc.animation.shot)?.ceil() as u32).min(doc.animation.shot.end);
        for span in spans {
            ensure!(
                span.start.is_finite()
                    && span.end.is_finite()
                    && span.start >= previous - 1e-7
                    && span.start >= 0.
                    && span.end > span.start
                    && span.end <= seconds + 0.02,
                "Phonetic spans must be ordered, nonoverlapping and inside the trimmed clip"
            );
            previous = span.end;
            let child = *mapping
                .get(&span.shape)
                .with_context(|| format!("Map {} before applying", span.shape.label()))?;
            ensure!(
                child.is_none_or(|id| children.iter().any(|n| n.id == id)),
                "Mouth mapping must use direct switch children"
            );
            let a = (c.start as f64 + span.start * doc.animation.shot.fps())
                .round()
                .max(doc.animation.shot.start as f64) as u32;
            let b = (c.start as f64 + span.end * doc.animation.shot.fps())
                .round()
                .min(limit as f64) as u32;
            if a >= b {
                continue;
            }
            if let Some(last) = result.last_mut()
                && last.end == a
                && last.child == child
                && last.viseme == Some(span.shape)
            {
                last.end = b;
            } else {
                result.push(MouthCue {
                    id: 0,
                    clip,
                    start: a,
                    end: b,
                    group,
                    child,
                    viseme: Some(span.shape),
                });
            }
        }
        ensure!(!result.is_empty(), "No phonetic cues overlap the shot");
        Ok(result)
    }
    pub fn clip_wav(&self, clip: Id) -> Result<Vec<u8>> {
        let clip = self.clips.get(&clip).context("Audio clip missing")?;
        let b = &self.audio.get(&clip.asset).context("Audio missing")?.bytes;
        let w = wav_info(b)?;
        let mut samples = Vec::with_capacity((clip.source_out - clip.source_in) as usize);
        for i in clip.source_in..clip.source_out {
            let value = (0..w.channels as usize)
                .map(|c| w.sample(b, i, c))
                .sum::<f64>()
                / w.channels as f64;
            samples.push((value * 32768.).round().clamp(-32768., 32767.) as i16);
        }
        pcm16_wav(&samples, w.rate, 1)
    }
}
