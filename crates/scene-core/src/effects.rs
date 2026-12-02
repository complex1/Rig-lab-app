//! Ordered, non-destructive layer filters. Parameters use the layer's local pixel space.
use crate::*;
use anyhow::{Context, Result, ensure};
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum MaskMode {
    #[default]
    Alpha,
    Luminance,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum EffectParam {
    Enabled,
    Radius,
    Offset,
    Color,
    Opacity,
    Exposure,
    Contrast,
    Saturation,
}
impl EffectParam {
    pub fn label(self) -> &'static str {
        match self {
            Self::Enabled => "Enabled",
            Self::Radius => "Blur radius",
            Self::Offset => "Shadow offset",
            Self::Color => "Shadow color",
            Self::Opacity => "Shadow opacity",
            Self::Exposure => "Exposure",
            Self::Contrast => "Contrast",
            Self::Saturation => "Saturation",
        }
    }
    pub fn scalar_limits(self) -> Option<(f64, f64)> {
        match self {
            Self::Radius => Some((0., 64.)),
            Self::Opacity => Some((0., 1.)),
            Self::Exposure => Some((-8., 8.)),
            Self::Contrast | Self::Saturation => Some((0., 4.)),
            _ => None,
        }
    }
    pub fn valid(self, value: &AnimValue) -> bool {
        match (self, value) {
            (Self::Enabled, AnimValue::Bool(_)) => true,
            (Self::Offset, AnimValue::Vector(v)) => {
                v.iter().all(|v| v.is_finite() && v.abs() <= 1024.)
            }
            (Self::Color, AnimValue::Color(v)) => {
                v.iter().all(|v| v.is_finite() && (0. ..=1.).contains(v))
            }
            (_, AnimValue::Scalar(v)) => self
                .scalar_limits()
                .is_some_and(|(lo, hi)| v.is_finite() && (lo..=hi).contains(v)),
            _ => false,
        }
    }
}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum EffectKind {
    Blur {
        radius: f64,
    },
    Shadow {
        radius: f64,
        offset: [f64; 2],
        color: [f32; 4],
        opacity: f64,
    },
    Color {
        exposure: f64,
        contrast: f64,
        saturation: f64,
    },
}
impl EffectKind {
    pub fn label(&self) -> &'static str {
        match self {
            Self::Blur { .. } => "Gaussian blur",
            Self::Shadow { .. } => "Drop shadow",
            Self::Color { .. } => "Color adjustments",
        }
    }
    pub fn parameters(&self) -> &'static [EffectParam] {
        use EffectParam::*;
        match self {
            Self::Blur { .. } => &[Enabled, Radius],
            Self::Shadow { .. } => &[Enabled, Radius, Offset, Color, Opacity],
            Self::Color { .. } => &[Enabled, Exposure, Contrast, Saturation],
        }
    }
}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct LayerEffect {
    pub id: Id,
    pub name: String,
    pub enabled: bool,
    pub kind: EffectKind,
}
impl LayerEffect {
    pub fn value(&self, p: EffectParam) -> Result<AnimValue> {
        use EffectParam::*;
        Ok(match (p, &self.kind) {
            (Enabled, _) => AnimValue::Bool(self.enabled),
            (Radius, EffectKind::Blur { radius } | EffectKind::Shadow { radius, .. }) => {
                AnimValue::Scalar(*radius)
            }
            (Offset, EffectKind::Shadow { offset, .. }) => AnimValue::Vector(*offset),
            (Color, EffectKind::Shadow { color, .. }) => AnimValue::Color(*color),
            (Opacity, EffectKind::Shadow { opacity, .. }) => AnimValue::Scalar(*opacity),
            (Exposure, EffectKind::Color { exposure, .. }) => AnimValue::Scalar(*exposure),
            (Contrast, EffectKind::Color { contrast, .. }) => AnimValue::Scalar(*contrast),
            (Saturation, EffectKind::Color { saturation, .. }) => AnimValue::Scalar(*saturation),
            _ => anyhow::bail!("Parameter does not belong to this effect"),
        })
    }
    pub fn set(&mut self, p: EffectParam, v: AnimValue) -> Result<()> {
        ensure!(p.valid(&v), "Invalid effect parameter");
        self.value(p)?;
        use EffectParam::*;
        match (p, v, &mut self.kind) {
            (Enabled, AnimValue::Bool(v), _) => self.enabled = v,
            (
                Radius,
                AnimValue::Scalar(v),
                EffectKind::Blur { radius } | EffectKind::Shadow { radius, .. },
            ) => *radius = v,
            (Offset, AnimValue::Vector(v), EffectKind::Shadow { offset, .. }) => *offset = v,
            (Color, AnimValue::Color(v), EffectKind::Shadow { color, .. }) => *color = v,
            (Opacity, AnimValue::Scalar(v), EffectKind::Shadow { opacity, .. }) => *opacity = v,
            (Exposure, AnimValue::Scalar(v), EffectKind::Color { exposure, .. }) => *exposure = v,
            (Contrast, AnimValue::Scalar(v), EffectKind::Color { contrast, .. }) => *contrast = v,
            (Saturation, AnimValue::Scalar(v), EffectKind::Color { saturation, .. }) => {
                *saturation = v
            }
            _ => unreachable!(),
        }
        Ok(())
    }
    pub fn identity(&self) -> bool {
        !self.enabled
            || match &self.kind {
                EffectKind::Blur { radius } => *radius == 0.,
                EffectKind::Shadow { opacity, color, .. } => *opacity == 0. || color[3] == 0.,
                EffectKind::Color {
                    exposure,
                    contrast,
                    saturation,
                } => *exposure == 0. && *contrast == 1. && *saturation == 1.,
            }
    }
    pub fn validate(&self) -> Result<()> {
        ensure!(
            self.id > 0 && !self.name.trim().is_empty() && self.name.len() <= 256,
            "Invalid effect identity or name"
        );
        for p in self.kind.parameters() {
            ensure!(p.valid(&self.value(*p)?), "Invalid {}", p.label());
        }
        Ok(())
    }
}
impl Artwork {
    pub fn validate_filters(&self, doc: &Document, used: &mut BTreeSet<Id>) -> Result<()> {
        let mut count = 0;
        for (node, stack) in &self.filters {
            ensure!(
                doc.root.find(*node).is_some() && !stack.is_empty() && stack.len() <= 8,
                "Effects require an existing layer and a stack of 1–8 filters"
            );
            for effect in stack {
                effect.validate()?;
                ensure!(used.insert(effect.id), "Duplicate effect identity");
                count += 1;
            }
        }
        ensure!(count <= 256, "At most 256 layer effects are supported");
        Ok(())
    }
}
impl Document {
    pub fn layer_effect(&self, id: Id) -> Option<(Id, &LayerEffect)> {
        self.artwork
            .filters
            .iter()
            .find_map(|(node, s)| s.iter().find(|e| e.id == id).map(|e| (*node, e)))
    }
    pub fn effect_stack(&self, frame: &EvaluatedFrame, node: Id) -> Result<Vec<LayerEffect>> {
        let mut stack = self.artwork.filters.get(&node).cloned().unwrap_or_default();
        for e in &mut stack {
            for p in e.kind.parameters() {
                if let Some(v) = frame.values.get(&Channel::Effect {
                    effect: e.id,
                    param: *p,
                }) {
                    e.set(*p, v.clone())?;
                }
            }
        }
        Ok(stack.into_iter().filter(|e| !e.identity()).collect())
    }
    pub fn effect_value(&self, id: Id, p: EffectParam) -> Result<AnimValue> {
        self.layer_effect(id)
            .context("Effect is missing")?
            .1
            .value(p)
    }
}
