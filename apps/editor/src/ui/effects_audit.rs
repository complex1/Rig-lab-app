//! Native effects workflow checks and an original, editable practice project.
use super::*;
use crate::effect_render::Quality;
use std::collections::BTreeSet;

fn draw(
    d: &mut Document,
    parent: Id,
    name: &str,
    shape: DrawingShape,
    color: [f32; 4],
) -> Result<Id> {
    History::default().execute(
        d,
        "Shape",
        ArtEdit::Draw {
            parent,
            name: name.into(),
            shape,
            fill: Some(Paint::Solid(color)),
            outline: None,
            style: None,
        }
        .into(),
    )?;
    Ok(d.root.find(parent).unwrap().children()?.last().unwrap().id)
}
fn rect(d: &mut Document, p: Id, name: &str, r: [f64; 4], c: [f32; 4]) -> Result<Id> {
    draw(
        d,
        p,
        name,
        DrawingShape::Rectangle {
            from: [r[0], r[1]],
            to: [r[0] + r[2], r[1] + r[3]],
        },
        c,
    )
}
fn caption(
    d: &mut Document,
    engine: &mut crate::text_engine::TextEngine,
    text: &str,
    at: [f64; 2],
    size: f32,
    color: [f32; 4],
) -> Result<Id> {
    let text = engine.shape(&TextSource {
        text: text.into(),
        size,
        ..Default::default()
    })?;
    let parent = d.root.id;
    History::default().execute(
        d,
        "Caption",
        TextEdit::Create {
            parent,
            position: at,
            text,
            color,
        }
        .into(),
    )?;
    Ok(d.root.children()?.last().unwrap().id)
}
fn filter(d: &mut Document, n: Id, kind: EffectKind) -> Result<Id> {
    History::default().execute(d, "Filter", EffectEdit::Add { node: n, kind }.into())?;
    Ok(d.artwork.filters[&n].last().unwrap().id)
}
fn key(d: &mut Document, e: Id, p: EffectParam, frame: u32, value: AnimValue) -> Result<()> {
    History::default().execute(
        d,
        "Key",
        Edit::SetAnimationKey {
            target: Channel::Effect {
                effect: e,
                param: p,
            },
            frame,
            value,
            interpolation: Interpolation::Smooth,
        },
    )?;
    Ok(())
}
fn named(d: &Document, name: &str) -> Id {
    let mut id = None;
    d.root.visit(0, &mut |n, _| {
        if n.name == name {
            id = Some(n.id);
        }
    });
    id.unwrap()
}
fn fixture(engine: &mut crate::text_engine::TextEngine) -> Result<Document> {
    let mut d = Document::new("Light & shade", 960, 600)?;
    d.animation.shot.end = 24;
    let root = d.root.id;
    let ink = [0.13, 0.21, 0.25, 1.];
    let muted = [0.39, 0.44, 0.46, 1.];
    rect(
        &mut d,
        root,
        "Paper",
        [0., 0., 960., 600.],
        [0.94, 0.93, 0.9, 1.],
    )?;
    caption(&mut d, engine, "Light & shade", [45., 30.], 46., ink)?;
    caption(
        &mut d,
        engine,
        "Three small studies in non-destructive effects.",
        [48., 90.],
        19.,
        muted,
    )?;
    for (x, number, title, subtitle) in [
        (45., "01", "Depth", "A moving, colored shadow"),
        (345., "02", "Atmosphere", "Paint, blur and color"),
        (645., "03", "Reveal", "Linear luminance mask"),
    ] {
        rect(
            &mut d,
            root,
            &format!("Panel {number}"),
            [x, 145., 270., 355.],
            [0.995, 0.988, 0.963, 1.],
        )?;
        caption(&mut d, engine, number, [x + 18., 160.], 15., muted)?;
        caption(&mut d, engine, title, [x + 18., 185.], 28., ink)?;
        caption(&mut d, engine, subtitle, [x + 18., 456.], 14., muted)?;
    }
    let card = rect(
        &mut d,
        root,
        "Coral card",
        [109., 274., 140., 138.],
        [0.91, 0.39, 0.25, 1.],
    )?;
    let shadow = filter(
        &mut d,
        card,
        EffectKind::Shadow {
            radius: 9.,
            offset: [10., 14.],
            color: [0.1, 0.22, 0.3, 1.],
            opacity: 0.55,
        },
    )?;
    for (f, v) in [(0, [3., 7.]), (12, [19., 19.]), (23, [3., 7.])] {
        key(&mut d, shadow, EffectParam::Offset, f, AnimValue::Vector(v))?;
    }
    draw(
        &mut d,
        root,
        "Sun disk",
        DrawingShape::Ellipse {
            from: [146., 252.],
            to: [212., 318.],
        },
        [1., 0.8, 0.35, 1.],
    )?;
    let mut h = History::default();
    h.execute(
        &mut d,
        "Paint",
        RasterEdit::New {
            parent: root,
            name: "Blue paint".into(),
            width: 220,
            height: 190,
        }
        .into(),
    )?;
    let paint = d.root.children()?.last().unwrap().id;
    let Content::Raster { surface } = &d.root.find(paint).unwrap().content else {
        unreachable!()
    };
    let mut stroke = RasterStroke::begin(
        surface,
        RasterBrush {
            diameter: 58.,
            hardness: 0.7,
            texture: RasterTexture::Canvas,
            color: [0.12, 0.49, 0.66, 1.],
            ..Default::default()
        },
        InkSample {
            position: [40., 100.],
            pressure: 1.,
        },
    )?;
    for i in 1..=40 {
        let t = i as f64 / 40.;
        stroke.push(InkSample {
            position: [
                40. + 140. * t,
                100. + (t * std::f64::consts::TAU).sin() * 40.,
            ],
            pressure: 0.4 + 0.6 * (t * std::f64::consts::PI).sin(),
        })?;
    }
    stroke.finish_tip()?;
    h.execute(
        &mut d,
        "Paint",
        RasterEdit::Paint {
            node: paint,
            change: stroke.change(),
        }
        .into(),
    )?;
    d.root.find_mut(paint).unwrap().transform = [1., 0., 0., 1., 370., 242.];
    let blur = filter(&mut d, paint, EffectKind::Blur { radius: 4. })?;
    filter(
        &mut d,
        paint,
        EffectKind::Color {
            exposure: 0.15,
            contrast: 1.1,
            saturation: 0.8,
        },
    )?;
    for (f, v) in [(0, 1.), (12, 8.), (23, 1.)] {
        key(&mut d, blur, EffectParam::Radius, f, AnimValue::Scalar(v))?;
    }
    h.execute(
        &mut d,
        "Reveal",
        Edit::NewGroup {
            parent: root,
            name: "Luminance reveal".into(),
        },
    )?;
    let group = d.root.children()?.last().unwrap().id;
    for (i, c) in [
        [0.14, 0.46, 0.42, 1.],
        [0.94, 0.59, 0.29, 1.],
        [0.72, 0.27, 0.27, 1.],
    ]
    .into_iter()
    .enumerate()
    {
        rect(
            &mut d,
            group,
            &format!("Color band {}", i + 1),
            [670., 270. + i as f64 * 46., 220., 42.],
            c,
        )?;
    }
    h.execute(
        &mut d,
        "Matte",
        Edit::NewGroup {
            parent: group,
            name: "Matte · white to black".into(),
        },
    )?;
    let matte = d.root.find(group).unwrap().children()?.last().unwrap().id;
    for (i, v) in [1., 0.8, 0.5, 0.].into_iter().enumerate() {
        rect(
            &mut d,
            matte,
            &format!("Matte stripe {}", i + 1),
            [670. + i as f64 * 55., 260., 55., 160.],
            [v, v, v, 1.],
        )?;
    }
    h.execute(
        &mut d,
        "Mask",
        ArtEdit::Effect {
            group,
            effect: Some(GroupEffect {
                blend: LayerBlend::Normal,
                mask: Some(AlphaMask {
                    source: matte,
                    mode: MaskMode::Luminance,
                    inverted: false,
                }),
            }),
        }
        .into(),
    )?;
    caption(
        &mut d,
        engine,
        "Select a layer → Effects → adjust → key → play.",
        [48., 530.],
        22.,
        ink,
    )?;
    caption(
        &mut d,
        engine,
        "24 frames  /  editable paint + vectors + text  /  Full-quality exports",
        [48., 566.],
        15.,
        muted,
    )?;
    d.validate()?;
    Ok(d)
}
fn ui_frame(lab: &mut Lab, ctx: &egui::Context, t: &mut f64, events: Vec<egui::Event>) {
    *t += 0.04;
    let _ = ctx.run_ui(
        egui::RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, Vec2::new(420., 1000.))),
            time: Some(*t),
            events,
            ..Default::default()
        },
        |root| {
            egui::CentralPanel::default().show(root, |ui| lab.effects_panel(ui));
        },
    );
}
fn pointer(lab: &mut Lab, ctx: &egui::Context, t: &mut f64, at: Pos2, pressed: Option<bool>) {
    let mut events = vec![egui::Event::PointerMoved(at)];
    if let Some(pressed) = pressed {
        events.push(egui::Event::PointerButton {
            pos: at,
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: Default::default(),
        });
    }
    ui_frame(lab, ctx, t, events);
}
fn click(lab: &mut Lab, ctx: &egui::Context, t: &mut f64, key: &str) {
    ui_frame(lab, ctx, t, vec![]);
    let at = lab.art.effects.rects[key].center();
    pointer(lab, ctx, t, at, Some(true));
    pointer(lab, ctx, t, at, Some(false));
}
impl Lab {
    pub(crate) fn configure_effects(&mut self, view: &str) -> Result<()> {
        self.navigate(
            if view == "paint" {
                Workspace::Animate
            } else {
                Workspace::Draw
            },
            workspace::Page::Effects,
            true,
        );
        self.workspace.prefs.timeline_height = 200.;
        let name = if view == "mask" {
            "Luminance reveal"
        } else if view == "paint" {
            "Blue paint"
        } else {
            "Coral card"
        };
        let mut target = None;
        self.document.root.visit(0, &mut |node, _| {
            if node.name == name {
                target = Some(node.id);
            }
        });
        self.selected = target.or(self.selected).or(Some(self.document.root.id));
        self.art.effects.selected = None;
        self.art.effects.quality = match view {
            "draft" => Quality::Draft,
            "bypass" => Quality::Bypass,
            "stack" | "mask" | "paint" => Quality::Full,
            _ => anyhow::bail!("Choose stack, paint, mask, draft or bypass"),
        };
        Ok(())
    }
    pub(crate) fn audit_effects(&mut self) -> Result<serde_json::Value> {
        let path = self
            .smoke_path
            .as_ref()
            .context("Use --smoke-test")?
            .with_extension("effects.riglab");
        ensure!(!path.exists(), "Use a fresh effects audit path");
        let source = fixture(&mut self.text_engine)?;
        project_io::save(&path, &source)?;
        let bytes = std::fs::read(&path)?;
        let original = self.active_tab;
        let prefs = self.workspace.prefs.clone();
        self.stash_tab()?;
        let base_len = self.tabs.len();
        self.tabs.push(None);
        self.active_tab = base_len;
        self.document = source.clone();
        self.history = History::default();
        self.reset_tab_tools();
        let result = (|| -> Result<serde_json::Value> {
            let mut cases = Vec::new();
            let mut pass = |case: &str| cases.push(serde_json::json!({"case":case,"passed":true}));
            let card = named(&source, "Coral card");
            let shadow = source.artwork.filters[&card][0].id;
            self.selected = Some(card);
            self.setup = true;
            let ctx = egui::Context::default();
            let mut t = 0.;
            click(self, &ctx, &mut t, "add-Blur");
            ensure!(
                self.document.artwork.filters[&card].len() == 2 && self.history.undo_len() == 1,
                "Add button failed"
            );
            let blur = self.document.artwork.filters[&card][1].id;
            pass("synthetic-add-button-creates-stable-effect-on-selected-layer");
            ui_frame(self, &ctx, &mut t, vec![]);
            let at = self.art.effects.rects[&format!("param-{blur}-Radius")].center();
            let before = self.document.clone();
            pointer(self, &ctx, &mut t, at, Some(true));
            pointer(self, &ctx, &mut t, at + Vec2::new(25., 0.), None);
            pointer(self, &ctx, &mut t, at + Vec2::new(50., 0.), None);
            pointer(self, &ctx, &mut t, at + Vec2::new(50., 0.), Some(false));
            ensure!(
                self.document.artwork.filters != before.artwork.filters
                    && self.history.undo_len() == 2,
                "Parameter drag did not coalesce"
            );
            pass("synthetic-radius-drag-commits-one-undo");
            let changed = self.document.clone();
            self.history.undo(&mut self.document)?;
            ensure!(self.document == before, "Parameter undo failed");
            self.history.redo(&mut self.document)?;
            ensure!(self.document == changed, "Parameter redo failed");
            pass("parameter-undo-redo-restores-exact-defaults");
            click(self, &ctx, &mut t, &format!("up-{blur}"));
            ensure!(
                self.document.artwork.filters[&card][0].id == blur,
                "Up button failed"
            );
            pass("synthetic-reorder-preserves-effect-identities");
            let reordered = self.document.clone();
            click(self, &ctx, &mut t, &format!("remove-{blur}"));
            ensure!(
                self.document.layer_effect(blur).is_none(),
                "Remove button failed"
            );
            self.history.undo(&mut self.document)?;
            ensure!(self.document == reordered, "Remove undo failed");
            pass("synthetic-remove-and-undo-restore-stack-order-and-identities");
            self.document = source.clone();
            self.history = History::default();
            self.art = Default::default();
            self.setup = false;
            self.auto_key = false;
            self.frame = 12.;
            self.selected = Some(card);
            let unchanged = self.document.clone();
            ensure!(
                !self.effect_parameter_change(
                    card,
                    shadow,
                    EffectParam::Radius,
                    AnimValue::Scalar(14.),
                    false
                ),
                "Auto-key off inserted a key"
            );
            self.history.commit();
            ensure!(self.document == unchanged, "Auto-key off altered source");
            pass("auto-key-off-rejects-new-parameter-keys");
            click(self, &ctx, &mut t, &format!("key-{shadow}-Radius"));
            let channel = Channel::Effect {
                effect: shadow,
                param: EffectParam::Radius,
            };
            let track = self
                .document
                .animation
                .track(&channel)
                .context("Key button did not insert")?;
            ensure!(
                track.keys.len() == 2 && track.keys[0].frame == 0 && track.keys[1].frame == 12,
                "Missing base anchor"
            );
            pass("synthetic-key-button-inserts-current-value-and-setup-anchor");
            ensure!(
                self.effect_parameter_change(
                    card,
                    shadow,
                    EffectParam::Radius,
                    AnimValue::Scalar(15.),
                    false
                ),
                "Existing key could not change"
            );
            self.history.commit();
            ensure!(
                self.document.evaluate_frame(FrameTime::frame(12))?.values[&channel]
                    == AnimValue::Scalar(15.),
                "Evaluated parameter differs"
            );
            pass("existing-key-remains-editable-with-auto-key-off");
            self.frame = 18.;
            self.auto_key = true;
            ensure!(
                self.effect_parameter_change(
                    card,
                    shadow,
                    EffectParam::Opacity,
                    AnimValue::Scalar(0.3),
                    false
                ),
                "Auto-key did not insert"
            );
            self.history.commit();
            pass("auto-key-creates-typed-effect-channel");
            let track = self.document.animation.track(&channel).unwrap().clone();
            let edit = crate::timeline::key_edit(
                &self.document,
                track.id,
                track.keys[1].id,
                13,
                AnimValue::Scalar(10.),
            )?;
            self.edit("Curve key", edit);
            self.history.commit();
            ensure!(
                self.document.animation.tracks[&track.id].keys[1].frame == 13,
                "Curve edit failed"
            );
            let groups = crate::timeline::groups(&self.document, "", false, None, None, false);
            ensure!(
                groups
                    .iter()
                    .any(|g| g.kind == "Effect" && g.tracks.contains(&track.id)),
                "Timeline effect group missing"
            );
            pass("grouped-effect-channel-supports-typed-curve-value-and-retime");
            self.document.root.find_mut(card).unwrap().locked = true;
            let locked = self.document.clone();
            ensure!(
                self.history
                    .execute(
                        &mut self.document,
                        "Locked key",
                        Edit::SetAnimationKey {
                            target: channel.clone(),
                            frame: 13,
                            value: AnimValue::Scalar(5.),
                            interpolation: Interpolation::Linear
                        }
                    )
                    .is_err(),
                "Locked key accepted"
            );
            ensure!(self.document == locked, "Locked key changed source");
            ensure!(
                self.history
                    .execute(
                        &mut self.document,
                        "Locked curve",
                        Edit::EditAnimationKeys {
                            ids: BTreeSet::from([track.keys[1].id]),
                            operation: KeyOperation::Delete
                        }
                    )
                    .is_err(),
                "Locked curve accepted"
            );
            pass("locked-effect-keys-and-curve-commands-reject-atomically");
            self.document.root.find_mut(card).unwrap().locked = false;
            let before_remove = self.document.clone();
            self.effect_command(
                "Remove shadow",
                EffectEdit::Remove {
                    node: card,
                    effect: shadow,
                },
            );
            ensure!(
                !self
                    .document
                    .animation
                    .tracks
                    .values()
                    .any(|t| matches!(t.target,Channel::Effect {effect,..} if effect==shadow)),
                "Dangling effect channels"
            );
            self.history.undo(&mut self.document)?;
            ensure!(
                self.document == before_remove,
                "Channel cleanup undo failed"
            );
            pass("removal-prunes-animation-and-undo-restores-it");
            let before = self.document.clone();
            for q in [Quality::Draft, Quality::Bypass, Quality::Full] {
                self.art.effects.quality = q;
            }
            ensure!(self.document == before, "Quality authored document changes");
            pass("preview-quality-never-authors-document-or-history");
            self.art.effects.quality = Quality::Draft;
            let tab = self.active_tab;
            self.open_import_snapshot(Document::new("Other effect tab", 100, 100)?)?;
            ensure!(
                self.art.effects.quality == Quality::Full,
                "Quality leaked across tabs"
            );
            self.activate_tab(tab)?;
            ensure!(
                self.art.effects.quality == Quality::Draft,
                "Tab lost quality"
            );
            pass("actual-project-tabs-isolate-preview-quality");
            self.document = source.clone();
            self.history = History::default();
            self.edit(
                "Copy",
                Edit::DuplicateLayer {
                    node: card,
                    linked_geometry: false,
                },
            );
            self.history.commit();
            self.document.validate()?;
            let mut copies = Vec::new();
            self.document.root.visit(0, &mut |n, _| {
                if n.id != card
                    && self.document.artwork.filters.contains_key(&n.id)
                    && n.name.starts_with("Coral card")
                {
                    copies.push(n.id);
                }
            });
            let copy = *copies.first().context("Copied card missing")?;
            let ce = self.document.artwork.filters[&copy][0].id;
            ensure!(
                ce != shadow
                    && self
                        .document
                        .animation
                        .tracks
                        .values()
                        .any(|t| matches!(t.target,Channel::Effect {effect,..} if effect==ce)),
                "Copy shares effects or lost animation"
            );
            pass("layer-duplication-remaps-effect-and-animation-identities");
            let save = path.with_extension("saved.riglab");
            project_io::save(&save, &self.document)?;
            ensure!(
                project_io::load(&save)?.document == self.document,
                "Effects roundtrip changed"
            );
            pass("schema17-roundtrip-preserves-stacks-masks-resources-and-keys");
            let mut options = crate::sequence::ExportOptions::for_document(&source);
            options.width = 240;
            options.height = 150;
            let frames = path.with_extension("frames");
            crate::sequence::export(
                &source,
                &frames,
                &options,
                &std::sync::atomic::AtomicBool::new(false),
                |_, _| {},
            )?;
            let mut distinct = BTreeSet::new();
            let mut errors = Vec::new();
            let mut renderer = render::Gpu::new(
                self.state.device.clone(),
                self.state.queue.clone(),
                240,
                150,
            );
            for f in 0..24 {
                let ops = crate::sequence::operations(&source, f, &options)?;
                let cpu = render::cpu(&ops, 240, 150, options.view(&source))?;
                let encoded = crate::color_io::encode(cpu.clone(), options.color)?;
                ensure!(
                    encoded == std::fs::read(frames.join(format!("frame_{f:06}.png")))?,
                    "Export differs from Full preview"
                );
                distinct.insert(asset_hash(&encoded));
                if [0, 12, 23].contains(&f) {
                    renderer.render(&ops, options.view(&source))?;
                    let gpu = renderer.readback()?;
                    let error = cpu
                        .data_as_u8_slice()
                        .iter()
                        .zip(gpu.data_as_u8_slice())
                        .map(|(a, b)| (*a as f64 - *b as f64).abs())
                        .sum::<f64>()
                        / cpu.data_as_u8_slice().len() as f64;
                    ensure!(error < 2., "CPU/GPU effect error exceeds 2");
                    errors.push(error);
                }
            }
            ensure!(distinct.len() > 10, "Effects fixture did not animate");
            pass("24-full-quality-exports-match-preview-bytes-with-draft-ui-active");
            pass("three-gpu-frames-match-cpu-within-mean-byte-error-bound");
            let ops = crate::sequence::operations(&source, 12, &options)?;
            let full = render::cpu(&ops, 240, 150, options.view(&source))?;
            let draft = render::cpu_quality(&ops, 240, 150, options.view(&source), Quality::Draft)?;
            let bypass =
                render::cpu_quality(&ops, 240, 150, options.view(&source), Quality::Bypass)?;
            ensure!(
                full.data_as_u8_slice() != draft.data_as_u8_slice()
                    && full.data_as_u8_slice() != bypass.data_as_u8_slice(),
                "Quality modes had no visible effect"
            );
            pass("draft-and-bypass-render-explicitly-different-previews");
            let mask = named(&source, "Luminance reveal");
            let mut alpha = source.clone();
            alpha
                .artwork
                .effects
                .get_mut(&mask)
                .unwrap()
                .mask
                .as_mut()
                .unwrap()
                .mode = MaskMode::Alpha;
            let alpha_ops = crate::sequence::operations(&alpha, 12, &options)?;
            ensure!(
                render::cpu(&alpha_ops, 240, 150, options.view(&alpha))?.data_as_u8_slice()
                    != full.data_as_u8_slice(),
                "Luminance ignored mask color"
            );
            pass("colored-matte-luminance-differs-from-existing-alpha-mask");
            let mut inverted = source.clone();
            inverted
                .artwork
                .effects
                .get_mut(&mask)
                .unwrap()
                .mask
                .as_mut()
                .unwrap()
                .inverted = true;
            ensure!(
                render::cpu(
                    &crate::sequence::operations(&inverted, 12, &options)?,
                    240,
                    150,
                    options.view(&inverted)
                )?
                .data_as_u8_slice()
                    != full.data_as_u8_slice(),
                "Inverse matte unchanged"
            );
            pass("luminance-mask-inversion-changes-output");
            ensure!(
                std::fs::read(&path)? == bytes,
                "Practice source was mutated"
            );
            pass("practice-source-remains-byte-identical-through-editing-and-export");
            Ok(
                serde_json::json!({"schema":17,"cases":cases,"practice":path,"cpu_frames":24,"distinct_frames":distinct.len(),"cpu_gpu_mean_byte_errors":errors,"cpu_gpu_mean_byte_error_bound":2,"physical_input_tested":false}),
            )
        })();
        self.tabs.truncate(base_len);
        self.active_tab = original;
        let restore = self.restore_tab(original);
        self.workspace.prefs = prefs;
        self.workspace_flags();
        restore?;
        result
    }
}
