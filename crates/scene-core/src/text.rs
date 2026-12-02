//! Portable editable text metadata. Rendering uses the authored outline cache, never local fonts.
use crate::*;
use anyhow::{Result, ensure};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

pub const TEXT_BYTE_LIMIT: usize = 16384;
pub const TEXT_GLYPH_LIMIT: u32 = 8192;
pub const TEXT_COMMAND_LIMIT: usize = 65536;

#[derive(Clone, Copy, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
pub enum TextAlign {
    #[default]
    Start,
    Center,
    End,
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct TextSource {
    pub text: String,
    pub family: String,
    pub size: f32,
    pub weight: u16,
    pub italic: bool,
    pub line_height: f32,
    pub letter_spacing: f32,
    pub wrap_width: Option<f32>,
    pub align: TextAlign,
}
impl Default for TextSource {
    fn default() -> Self {
        Self {
            text: "New text".into(),
            family: "Ubuntu".into(),
            size: 48.,
            weight: 300,
            italic: false,
            line_height: 1.25,
            letter_spacing: 0.,
            wrap_width: None,
            align: TextAlign::Start,
        }
    }
}
impl TextSource {
    pub fn validate(&self) -> Result<()> {
        ensure!(
            self.text.len() <= TEXT_BYTE_LIMIT
                && self.text.chars().count() <= 4096
                && self.text.lines().count() <= 256
                && !self
                    .text
                    .chars()
                    .any(|c| c.is_control() && !['\n', '\r', '\t'].contains(&c)),
            "Text exceeds 4096 characters / 256 lines or contains unsupported control characters"
        );
        ensure!(
            !self.family.trim().is_empty() && self.family.len() <= 256,
            "Choose a font family"
        );
        ensure!(
            self.size.is_finite() && (1. ..=1024.).contains(&self.size),
            "Font size must be 1–1024 px"
        );
        ensure!(
            (1..=1000).contains(&self.weight),
            "Font weight must be 1–1000"
        );
        ensure!(
            self.line_height.is_finite() && (0.5..=4.).contains(&self.line_height),
            "Line height must be 0.5–4 em"
        );
        ensure!(
            self.letter_spacing.is_finite() && (-20. ..=100.).contains(&self.letter_spacing),
            "Letter spacing must be −20…100 px"
        );
        ensure!(
            self.wrap_width
                .is_none_or(|w| w.is_finite() && (1. ..=8192.).contains(&w)),
            "Wrap width must be 1–8192 px"
        );
        Ok(())
    }
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct TextFont {
    pub family: String,
    pub fingerprint: String,
    pub index: u32,
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct TextObject {
    pub source: TextSource,
    pub fonts: Vec<TextFont>,
    pub layout_size: [f64; 2],
    pub glyph_count: u32,
    pub missing_glyphs: u32,
    pub warnings: Vec<String>,
    pub outline_hash: String,
}
#[derive(Clone, Debug)]
pub struct PreparedText {
    pub object: TextObject,
    pub curve: Curve,
}
pub fn text_curve_hash(curve: &Curve) -> String {
    let mut hash = Sha256::new();
    for cmd in &curve.0 {
        let (tag, points): (u8, &[[f64; 2]]) = match cmd {
            CurveCommand::Move(p) => (0, std::slice::from_ref(p)),
            CurveCommand::Line(p) => (1, std::slice::from_ref(p)),
            CurveCommand::Cubic(a, b, c) => {
                hash.update([2]);
                for value in a.iter().chain(b).chain(c) {
                    hash.update(value.to_bits().to_le_bytes());
                }
                continue;
            }
            CurveCommand::Close => (3, &[]),
        };
        hash.update([tag]);
        for p in points {
            for value in p {
                hash.update(value.to_bits().to_le_bytes());
            }
        }
    }
    format!("{:x}", hash.finalize())
}
pub fn text_geometry_curve(geometry: &Geometry) -> Result<Curve> {
    let path = geometry.path()?;
    Ok(Curve(
        path.iter()
            .map(|el| match el {
                kurbo::PathEl::MoveTo(p) => CurveCommand::Move([p.x, p.y]),
                kurbo::PathEl::LineTo(p) => CurveCommand::Line([p.x, p.y]),
                kurbo::PathEl::CurveTo(a, b, c) => {
                    CurveCommand::Cubic([a.x, a.y], [b.x, b.y], [c.x, c.y])
                }
                kurbo::PathEl::ClosePath => CurveCommand::Close,
                kurbo::PathEl::QuadTo(..) => {
                    unreachable!("Geometry contains only lines and cubics")
                }
            })
            .collect(),
    ))
}
impl TextObject {
    pub fn validate(&self, curve: &Curve) -> Result<()> {
        self.source.validate()?;
        ensure!(
            self.warnings.len() <= 128 && self.warnings.iter().all(|w| w.len() <= 512),
            "Too many text layout diagnostics"
        );
        ensure!(
            self.fonts.len() <= 128 && !self.fonts.is_empty(),
            "Invalid text font inventory"
        );
        ensure!(
            self.fonts.iter().all(|f| f.family.len() <= 256
                && f.fingerprint.len() == 64
                && f.fingerprint
                    .bytes()
                    .all(|b| b.is_ascii_hexdigit() && !b.is_ascii_uppercase())),
            "Invalid font identity"
        );
        ensure!(
            self.layout_size
                .iter()
                .all(|v| v.is_finite() && (0. ..=1e7).contains(v))
                && self.glyph_count <= TEXT_GLYPH_LIMIT
                && self.missing_glyphs <= self.glyph_count,
            "Text layout exceeds bounds"
        );
        ensure!(
            curve.0.len() <= TEXT_COMMAND_LIMIT && self.outline_hash == text_curve_hash(curve),
            "Text outlines differ from their cache. Convert text to outlines before point editing"
        );
        Ok(())
    }
}
