//! Shaping happens only during authoring. Portable projects carry monochrome vector glyphs.
use anyhow::{Context, Result, ensure};
use parley::{FontContext, Layout, LayoutContext, PositionedLayoutItem, StyleProperty};
use scene_core::*;
use skrifa::{
    FontRef, MetadataProvider,
    instance::Size,
    outline::{DrawSettings, OutlinePen},
    string::StringId,
};
use std::{collections::BTreeMap, sync::Arc};

pub struct TextEngine {
    pub fonts: FontContext,
    layout: LayoutContext<()>,
    pub families: Vec<String>,
    hashes: BTreeMap<u64, String>,
    availability: BTreeMap<(String, String, u32), bool>,
}
impl TextEngine {
    pub fn new(system_fonts: bool) -> Self {
        let mut fonts = FontContext {
            collection: parley::fontique::Collection::new(parley::fontique::CollectionOptions {
                system_fonts,
                ..Default::default()
            }),
            source_cache: Default::default(),
        };
        for data in [
            epaint_default_fonts::UBUNTU_LIGHT,
            epaint_default_fonts::HACK_REGULAR,
        ] {
            fonts
                .collection
                .register_fonts(parley::fontique::Blob::new(Arc::new(data.to_vec())), None);
        }
        let mut families: Vec<_> = fonts.collection.family_names().map(str::to_owned).collect();
        families.sort_by_key(|n| n.to_lowercase());
        families.dedup();
        Self {
            fonts,
            layout: LayoutContext::new(),
            families,
            hashes: BTreeMap::new(),
            availability: BTreeMap::new(),
        }
    }
    pub fn family_available(&mut self, family: &str) -> bool {
        self.fonts.collection.family_id(family).is_some()
    }
    pub fn input_fonts(&mut self, object: &TextObject) -> Vec<(parley::fontique::Blob<u8>, u32)> {
        let mut result = Vec::new();
        let mut bytes = 0;
        for expected in object.fonts.iter().take(16) {
            let Some(family) = self.fonts.collection.family_by_name(&expected.family) else {
                continue;
            };
            for info in family.fonts() {
                if info.index() != expected.index {
                    continue;
                }
                let Some(data) = info.load(Some(&mut self.fonts.source_cache)) else {
                    continue;
                };
                if bytes + data.len() > 64 * 1024 * 1024
                    || asset_hash(data.as_ref()) != expected.fingerprint
                {
                    continue;
                }
                bytes += data.len();
                result.push((data, info.index()));
                break;
            }
        }
        result
    }
    pub fn unavailable_fonts(&mut self, object: &TextObject) -> Vec<String> {
        let mut missing = Vec::new();
        for expected in &object.fonts {
            let key = (
                expected.family.clone(),
                expected.fingerprint.clone(),
                expected.index,
            );
            if let Some(available) = self.availability.get(&key) {
                if !available {
                    missing.push(expected.family.clone());
                }
                continue;
            }
            let available = self
                .fonts
                .collection
                .family_by_name(&expected.family)
                .is_some_and(|family| {
                    family.fonts().iter().any(|f| {
                        f.index() == expected.index
                            && f.load(Some(&mut self.fonts.source_cache))
                                .is_some_and(|data| {
                                    asset_hash(data.as_ref()) == expected.fingerprint
                                })
                    })
                });
            self.availability.insert(key, available);
            if !available {
                missing.push(expected.family.clone());
            }
        }
        missing.sort();
        missing.dedup();
        missing
    }
    pub fn shape(&mut self, source: &TextSource) -> Result<PreparedText> {
        source.validate()?;
        ensure!(
            self.family_available(&source.family),
            "Font family '{}' is unavailable. Choose an available replacement; saved outlines remain intact",
            source.family
        );
        let input = source.text.replace("\r\n", "\n").replace('\r', "\n");
        let mut builder = self
            .layout
            .ranged_builder(&mut self.fonts, &input, 1., false);
        builder.push_default(StyleProperty::FontFamily(
            parley::FontFamilyName::Named(source.family.as_str().into()).into(),
        ));
        builder.push_default(StyleProperty::FontSize(source.size));
        builder.push_default(StyleProperty::FontWeight(parley::FontWeight::new(
            source.weight as f32,
        )));
        builder.push_default(StyleProperty::FontStyle(if source.italic {
            parley::FontStyle::Italic
        } else {
            parley::FontStyle::Normal
        }));
        builder.push_default(StyleProperty::LineHeight(
            parley::LineHeight::FontSizeRelative(source.line_height),
        ));
        builder.push_default(StyleProperty::LetterSpacing(source.letter_spacing));
        let mut layout: Layout<()> = builder.build(&input);
        layout.set_alignment(
            match source.align {
                TextAlign::Start => parley::Alignment::Start,
                TextAlign::Center => parley::Alignment::Center,
                TextAlign::End => parley::Alignment::End,
            },
            Default::default(),
        );
        layout.break_all_lines(source.wrap_width);
        let mut curve = Curve::default();
        let mut inventory = Vec::new();
        let mut count = 0;
        let mut missing = 0;
        let mut nearest_weight = false;
        for line in layout.lines() {
            for item in line.items() {
                let PositionedLayoutItem::GlyphRun(glyphs) = item else {
                    continue;
                };
                let run = glyphs.run();
                let data = run.font();
                let font = FontRef::from_index(data.data.as_ref(), data.index)
                    .context("Font face could not be read")?;
                let family = font
                    .localized_strings(StringId::TYPOGRAPHIC_FAMILY_NAME)
                    .english_or_first()
                    .or_else(|| {
                        font.localized_strings(StringId::FAMILY_NAME)
                            .english_or_first()
                    })
                    .map(|s| s.to_string())
                    .unwrap_or_else(|| source.family.clone());
                let fingerprint = self
                    .hashes
                    .entry(data.data.id())
                    .or_insert_with(|| asset_hash(data.data.as_ref()))
                    .clone();
                let font_id = TextFont {
                    family,
                    fingerprint,
                    index: data.index,
                };
                if !inventory.contains(&font_id) {
                    inventory.push(font_id);
                }
                let outlines = font.outline_glyphs();
                let coords: Vec<_> = run
                    .normalized_coords()
                    .iter()
                    .map(|c| skrifa::instance::NormalizedCoord::from_bits(c.to_bits()))
                    .collect();
                nearest_weight |= run.synthesis().embolden();
                let skew = run
                    .synthesis()
                    .skew()
                    .map(|a| (a as f64).to_radians().tan())
                    .unwrap_or(0.);
                for g in glyphs.positioned_glyphs() {
                    count += 1;
                    ensure!(count <= TEXT_GLYPH_LIMIT, "Text exceeds 8192 shaped glyphs");
                    if g.id == 0 {
                        missing += 1;
                    }
                    if let Some(outline) = outlines.get(skrifa::GlyphId::new(g.id)) {
                        let mut pen = TextPen {
                            curve: &mut curve,
                            origin: [g.x as f64, g.y as f64],
                            last: [0., 0.],
                            skew,
                        };
                        outline
                            .draw(
                                DrawSettings::unhinted(
                                    Size::new(run.font_size()),
                                    coords.as_slice(),
                                ),
                                &mut pen,
                            )
                            .context("Glyph outline could not be drawn")?;
                    } else {
                        // Color/bitmap-only glyphs have no monochrome vector equivalent.
                        missing += u32::from(g.id != 0);
                        let x = g.x as f64;
                        let y = g.y as f64;
                        let size = run.font_size() as f64;
                        curve.0.extend([
                            CurveCommand::Move([x, y]),
                            CurveCommand::Line([x + size * 0.55, y]),
                            CurveCommand::Line([x + size * 0.55, y - size * 0.7]),
                            CurveCommand::Line([x, y - size * 0.7]),
                            CurveCommand::Close,
                        ]);
                    }
                    ensure!(
                        curve.0.len() <= TEXT_COMMAND_LIMIT,
                        "Text exceeds 65536 outline commands. Split it into shorter layers"
                    );
                }
            }
        }
        if inventory.is_empty() {
            let family = self
                .fonts
                .collection
                .family_by_name(&source.family)
                .context("Font family unavailable")?;
            let info = family.fonts().first().context("Font family has no faces")?;
            let data = info
                .load(Some(&mut self.fonts.source_cache))
                .context("Font data unavailable")?;
            inventory.push(TextFont {
                family: source.family.clone(),
                fingerprint: asset_hash(data.as_ref()),
                index: info.index(),
            });
        }
        let warnings = if nearest_weight {
            vec![
                "Some glyphs use the nearest available weight; synthetic bold is not applied."
                    .into(),
            ]
        } else {
            Vec::new()
        };
        let object = TextObject {
            source: source.clone(),
            fonts: inventory,
            layout_size: [layout.width() as f64, layout.height() as f64],
            glyph_count: count,
            missing_glyphs: missing.min(count),
            warnings,
            outline_hash: text_curve_hash(&curve),
        };
        object.validate(&curve)?;
        Ok(PreparedText { object, curve })
    }
}
struct TextPen<'a> {
    curve: &'a mut Curve,
    origin: [f64; 2],
    last: [f64; 2],
    skew: f64,
}
impl TextPen<'_> {
    fn point(&self, x: f32, y: f32) -> [f64; 2] {
        [
            self.origin[0] + x as f64 + y as f64 * self.skew,
            self.origin[1] - y as f64,
        ]
    }
}
impl OutlinePen for TextPen<'_> {
    fn move_to(&mut self, x: f32, y: f32) {
        let p = self.point(x, y);
        self.curve.0.push(CurveCommand::Move(p));
        self.last = p;
    }
    fn line_to(&mut self, x: f32, y: f32) {
        let p = self.point(x, y);
        self.curve.0.push(CurveCommand::Line(p));
        self.last = p;
    }
    fn quad_to(&mut self, cx: f32, cy: f32, x: f32, y: f32) {
        let q = self.point(cx, cy);
        let p = self.point(x, y);
        let a = [
            self.last[0] + (q[0] - self.last[0]) * 2. / 3.,
            self.last[1] + (q[1] - self.last[1]) * 2. / 3.,
        ];
        let b = [
            p[0] + (q[0] - p[0]) * 2. / 3.,
            p[1] + (q[1] - p[1]) * 2. / 3.,
        ];
        self.curve.0.push(CurveCommand::Cubic(a, b, p));
        self.last = p;
    }
    fn curve_to(&mut self, ax: f32, ay: f32, bx: f32, by: f32, x: f32, y: f32) {
        let a = self.point(ax, ay);
        let b = self.point(bx, by);
        let p = self.point(x, y);
        self.curve.0.push(CurveCommand::Cubic(a, b, p));
        self.last = p;
    }
    fn close(&mut self) {
        self.curve.0.push(CurveCommand::Close);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn inspector_input_fonts_cover_the_shaped_multilingual_source_without_copying_font_files() {
        if !cfg!(target_os = "macos") {
            return;
        }
        let mut engine = TextEngine::new(true);
        let text = "Café · Καλημέρα\nПривет · 日本語\nمرحبا · नमस्ते";
        let prepared = engine
            .shape(&TextSource {
                text: text.into(),
                ..Default::default()
            })
            .unwrap();
        let data = engine.input_fonts(&prepared.object);
        assert!(data.iter().map(|(blob, _)| blob.len()).sum::<usize>() <= 64 * 1024 * 1024);
        for ch in text.chars().filter(|c| !c.is_whitespace()) {
            assert!(
                data.iter()
                    .any(|(blob, index)| FontRef::from_index(blob.as_ref(), *index)
                        .unwrap()
                        .charmap()
                        .map(ch)
                        .is_some()),
                "Text input lacks {ch}"
            );
        }
    }
    #[test]
    fn bundled_unicode_outlines_are_deterministic_and_survive_geometry_roundtrip() {
        let mut engine = TextEngine::new(false);
        let source = TextSource {
            text: "Café Ångström\nΚαλημέρα · Привет".into(),
            ..Default::default()
        };
        let a = engine.shape(&source).unwrap();
        let b = engine.shape(&source).unwrap();
        assert_eq!(a.object, b.object);
        assert_eq!(a.curve, b.curve);
        assert_eq!(a.object.missing_glyphs, 0);
        assert!(!a.curve.0.is_empty());
        let g = Geometry::from_curve(&a.curve, &mut Ids::default()).unwrap();
        assert_eq!(
            text_curve_hash(&text_geometry_curve(&g).unwrap()),
            a.object.outline_hash
        );
        assert!(engine.unavailable_fonts(&a.object).is_empty());
    }
    #[test]
    fn wrapping_alignment_spacing_and_style_change_real_geometry() {
        let mut engine = TextEngine::new(false);
        let mut source = TextSource {
            text: "The quick brown fox jumps over the lazy dog".into(),
            ..Default::default()
        };
        let wide = engine.shape(&source).unwrap();
        source.wrap_width = Some(250.);
        let wrapped = engine.shape(&source).unwrap();
        assert!(wrapped.object.layout_size[1] > wide.object.layout_size[1]);
        source.align = TextAlign::Center;
        let centered = engine.shape(&source).unwrap();
        assert_ne!(wrapped.curve, centered.curve);
        source.italic = true;
        let italic = engine.shape(&source).unwrap();
        assert_ne!(italic.curve, centered.curve);
        source.letter_spacing = 2.;
        assert_ne!(engine.shape(&source).unwrap().curve, italic.curve);
        source.line_height = 2.;
        assert!(
            engine.shape(&source).unwrap().object.layout_size[1] > italic.object.layout_size[1]
        );
    }
    #[test]
    fn missing_fonts_unsupported_characters_and_limits_have_explicit_feedback() {
        let mut engine = TextEngine::new(false);
        let mut source = TextSource {
            family: "Rig Lab absent font".into(),
            ..Default::default()
        };
        assert!(engine.shape(&source).is_err());
        source.family = "Ubuntu".into();
        source.text = "\u{10ffff}".into();
        let text = engine.shape(&source).unwrap();
        assert!(text.object.missing_glyphs > 0);
        source.text = "a".repeat(4097);
        assert!(engine.shape(&source).is_err());
        source.text = "text".into();
        source.size = f32::NAN;
        assert!(engine.shape(&source).is_err());
    }
    #[test]
    fn macos_complex_scripts_and_combining_marks_use_shaped_fallbacks() {
        if !cfg!(target_os = "macos") {
            return;
        }
        let mut engine = TextEngine::new(true);
        for value in [
            "مرحبا بالعالم",
            "שלום עולם",
            "नमस्ते दुनिया",
            "日本語の文字",
            "e\u{301}",
        ] {
            let p = engine
                .shape(&TextSource {
                    text: value.into(),
                    ..Default::default()
                })
                .unwrap();
            assert_eq!(p.object.missing_glyphs, 0, "{value}");
            assert!(!p.curve.0.is_empty(), "{value}");
        }
    }
}
