use super::*;
use crate::effect_render::Quality;
use std::collections::BTreeMap;
#[derive(Default)]
pub(super) struct EffectsUi {
    pub selected: Option<Id>,
    pub rename: Option<(Id, String)>,
    pub quality: Quality,
    pub rects: BTreeMap<String, Rect>,
}
impl Lab {
    pub(super) fn effect_command(&mut self, label: &str, edit: EffectEdit) -> bool {
        self.history.commit();
        let changed = self.edit(label, edit.into());
        self.history.commit();
        changed
    }
    pub(super) fn effect_parameter_change(
        &mut self,
        node: Id,
        effect: Id,
        param: EffectParam,
        value: AnimValue,
        explicit: bool,
    ) -> bool {
        if self.setup {
            let Some((_, e)) = self.document.layer_effect(effect) else {
                return false;
            };
            let mut e = e.clone();
            if let Err(err) = e.set(param, value) {
                self.message = err.to_string();
                return false;
            }
            self.edit(
                "Change effect parameter",
                EffectEdit::Update { node, effect: e }.into(),
            )
        } else {
            self.control_key(Channel::Effect { effect, param }, value, explicit)
        }
    }
    pub(super) fn effects_panel(&mut self, ui: &mut egui::Ui) {
        self.art.effects.rects.clear();
        design::section(ui, "Layer effects");
        if self
            .document
            .scene
            .spatial
            .as_ref()
            .is_some_and(|s| s.enabled)
        {
            ui.label("Preview · Full quality / 3D scene");
        } else {
            ui.horizontal(|ui| {
                ui.label("Preview");
                egui::ComboBox::from_id_salt("effects-quality")
                    .selected_text(self.art.effects.quality.label())
                    .show_ui(ui, |ui| {
                        for q in [Quality::Full, Quality::Draft, Quality::Bypass] {
                            let r =
                                ui.selectable_value(&mut self.art.effects.quality, q, q.label());
                            self.art
                                .effects
                                .rects
                                .insert(format!("quality-{q:?}"), r.rect);
                        }
                    });
            });
        }
        ui.label(
            RichText::new("View only · exports always use Full quality")
                .small()
                .color(MUTED),
        );
        let Some(node) = self
            .selected
            .and_then(|id| self.document.root.find(id))
            .cloned()
        else {
            design::hint(
                ui,
                "Choose a layer in Layers to add filters or a group to edit its mask.",
            );
            return;
        };
        ui.label(RichText::new(&node.name).strong().color(ACCENT));
        design::summary(
            ui,
            if self.setup {
                "Setup · edit effect defaults"
            } else {
                "Animate · edit current-frame keys; Auto-key applies"
            },
        );
        let stack = self
            .document
            .artwork
            .filters
            .get(&node.id)
            .cloned()
            .unwrap_or_default();
        let locked = self.document.effective_locked(node.id);
        if self
            .art
            .effects
            .selected
            .is_none_or(|id| !stack.iter().any(|e| e.id == id))
        {
            self.art.effects.selected = stack.first().map(|e| e.id);
        }
        for (index, e) in stack.iter().enumerate() {
            ui.push_id(e.id, |ui| {
                ui.horizontal_wrapped(|ui| {
                    let label = ui.selectable_label(
                        self.art.effects.selected == Some(e.id),
                        format!("{}. {}", index + 1, e.name),
                    );
                    self.art
                        .effects
                        .rects
                        .insert(format!("select-{}", e.id), label.rect);
                    if label.clicked() {
                        self.history.commit();
                        self.art.effects.selected = Some(e.id);
                    }
                    let up = ui.add_enabled(
                        !locked && !self.action_open() && index > 0,
                        egui::Button::new("Up").small(),
                    );
                    self.art
                        .effects
                        .rects
                        .insert(format!("up-{}", e.id), up.rect);
                    if up.clicked() {
                        self.effect_command(
                            "Reorder effect",
                            EffectEdit::Move {
                                node: node.id,
                                effect: e.id,
                                delta: -1,
                            },
                        );
                    }
                    if ui
                        .add_enabled(
                            !locked && !self.action_open() && index + 1 < stack.len(),
                            egui::Button::new("Down").small(),
                        )
                        .clicked()
                    {
                        self.effect_command(
                            "Reorder effect",
                            EffectEdit::Move {
                                node: node.id,
                                effect: e.id,
                                delta: 1,
                            },
                        );
                    }
                    let remove = ui.add_enabled(
                        !locked && !self.action_open(),
                        egui::Button::new("Remove").small(),
                    );
                    self.art
                        .effects
                        .rects
                        .insert(format!("remove-{}", e.id), remove.rect);
                    if remove.clicked() {
                        self.effect_command(
                            "Remove layer effect",
                            EffectEdit::Remove {
                                node: node.id,
                                effect: e.id,
                            },
                        );
                    }
                });
            });
        }
        ui.horizontal_wrapped(|ui| {
            for (label, kind) in [
                ("Blur", EffectKind::Blur { radius: 6. }),
                (
                    "Shadow",
                    EffectKind::Shadow {
                        radius: 8.,
                        offset: [8., 10.],
                        color: [0.05, 0.08, 0.12, 1.],
                        opacity: 0.55,
                    },
                ),
                (
                    "Color",
                    EffectKind::Color {
                        exposure: 0.,
                        contrast: 1.,
                        saturation: 1.,
                    },
                ),
            ] {
                let r = ui.add_enabled(
                    !locked && !self.action_open() && stack.len() < 8,
                    egui::Button::new(format!("+ {label}")),
                );
                self.art
                    .effects
                    .rects
                    .insert(format!("add-{label}"), r.rect);
                if r.clicked()
                    && self.effect_command(
                        "Add layer effect",
                        EffectEdit::Add {
                            node: node.id,
                            kind,
                        },
                    )
                {
                    self.art.effects.selected =
                        self.document.artwork.filters[&node.id].last().map(|e| e.id);
                }
            }
        });
        if let Some(e) = self
            .art
            .effects
            .selected
            .and_then(|id| self.document.layer_effect(id).map(|(_, e)| e.clone()))
        {
            ui.separator();
            let frame = self
                .document
                .evaluate_frame(FrameTime::frame(self.frame as u32))
                .ok();
            for param in e.kind.parameters() {
                let target = Channel::Effect {
                    effect: e.id,
                    param: *param,
                };
                let mut value = if self.setup {
                    e.value(*param).unwrap()
                } else {
                    frame
                        .as_ref()
                        .and_then(|f| f.values.get(&target).cloned())
                        .unwrap_or(e.value(*param).unwrap())
                };
                ui.push_id((e.id, *param), |ui| {
                    ui.horizontal(|ui| {
                        let width =
                            (ui.available_width() - if self.setup { 0. } else { 62. }).max(180.);
                        let response = ui
                            .allocate_ui_with_layout(
                                Vec2::new(width, 28.),
                                egui::Layout::top_down(egui::Align::Min),
                                |ui| {
                                    ui.add_enabled_ui(!locked, |ui| match &mut value {
                                        AnimValue::Bool(v) => ui.checkbox(v, param.label()),
                                        AnimValue::Scalar(v) => {
                                            let (lo, hi) = param.scalar_limits().unwrap();
                                            let suffix = match param {
                                                EffectParam::Radius => " px",
                                                EffectParam::Exposure => " EV",
                                                EffectParam::Opacity => "",
                                                _ => "×",
                                            };
                                            design::number(
                                                ui,
                                                param.label(),
                                                v,
                                                suffix,
                                                lo..=hi,
                                                if *param == EffectParam::Radius {
                                                    0.2
                                                } else {
                                                    0.01
                                                },
                                            )
                                        }
                                        AnimValue::Vector(v) => {
                                            design::property(ui, param.label(), |ui| {
                                                ui.horizontal(|ui| {
                                                    let a = ui.add(
                                                        egui::DragValue::new(&mut v[0])
                                                            .prefix("X ")
                                                            .suffix(" px")
                                                            .range(-1024. ..=1024.)
                                                            .speed(0.3),
                                                    );
                                                    let b = ui.add(
                                                        egui::DragValue::new(&mut v[1])
                                                            .prefix("Y ")
                                                            .suffix(" px")
                                                            .range(-1024. ..=1024.)
                                                            .speed(0.3),
                                                    );
                                                    a.union(b)
                                                })
                                                .inner
                                            })
                                        }
                                        AnimValue::Color(v) => {
                                            design::property(ui, param.label(), |ui| {
                                                // egui's floating-point picker expects linear RGB;
                                                // document colors use unpremultiplied sRGB.
                                                let mut rgba = *v;
                                                for c in &mut rgba[..3] {
                                                    *c = crate::color_io::linear(*c as f64) as f32;
                                                }
                                                let response = ui
                                                    .color_edit_button_rgba_unmultiplied(&mut rgba);
                                                if response.changed() {
                                                    for c in &mut rgba[..3] {
                                                        *c = crate::color_io::encoded(*c as f64)
                                                            as f32;
                                                    }
                                                    *v = rgba;
                                                }
                                                response
                                            })
                                        }
                                        _ => unreachable!(),
                                    })
                                    .inner
                                },
                            )
                            .inner;
                        self.art
                            .effects
                            .rects
                            .insert(format!("param-{}-{param:?}", e.id), response.rect);
                        if response.changed() {
                            if !self.history.in_transaction() {
                                self.begin("Change effect parameter");
                            }
                            self.effect_parameter_change(
                                node.id,
                                e.id,
                                *param,
                                value.clone(),
                                false,
                            );
                        }
                        if response.drag_stopped() || response.lost_focus() {
                            self.history.commit();
                        }
                        if !self.setup {
                            let button = design::key_button(ui, !locked, "Key")
                                .on_hover_text("Key this effect parameter at the current frame");
                            self.art
                                .effects
                                .rects
                                .insert(format!("key-{}-{param:?}", e.id), button.rect);
                            if button.clicked() {
                                self.history.commit();
                                self.effect_parameter_change(node.id, e.id, *param, value, true);
                                self.history.commit();
                            }
                        }
                    });
                });
            }
            ui.collapsing("Effect name", |ui| {
                if self
                    .art
                    .effects
                    .rename
                    .as_ref()
                    .is_none_or(|(id, _)| *id != e.id)
                {
                    self.art.effects.rename = Some((e.id, e.name.clone()));
                }
                let (_, name) = self.art.effects.rename.as_mut().unwrap();
                ui.text_edit_singleline(name);
                let name = name.clone();
                if ui
                    .add_enabled(
                        !locked && !self.action_open() && name != e.name,
                        egui::Button::new("Apply name"),
                    )
                    .clicked()
                {
                    let mut e = e.clone();
                    e.name = name;
                    self.effect_command(
                        "Rename effect",
                        EffectEdit::Update {
                            node: node.id,
                            effect: e,
                        },
                    );
                }
            });
        }
        if ui.input(|i| i.pointer.any_released()) && !ui.ctx().text_edit_focused() {
            self.history.commit();
        }
        if matches!(node.content, Content::Group { .. }) {
            ui.separator();
            ui.add_enabled_ui(!locked && !self.action_open(), |ui| {
                self.effect_mask_panel(ui, node.id);
            });
        }
        ui.collapsing("How effects compose",|ui|{design::hint(ui,"Filters run from top to bottom after the layer's drawing, clip and mask. Group opacity and blend apply afterward. Radius and offset use local layer pixels and follow layer transforms. Blur uses three variance-matched box passes in linear light. Alpha/luminance masks use a direct child as their source.");});
    }
    fn effect_mask_panel(&mut self, ui: &mut egui::Ui, group: Id) {
        design::section(ui, "Group compositing");
        let mut effect = self
            .document
            .artwork
            .effects
            .get(&group)
            .cloned()
            .unwrap_or_default();
        let before = effect.clone();
        design::property(ui, "Blend mode", |ui| {
            egui::ComboBox::from_id_salt("effects-blend")
                .width(ui.available_width())
                .truncate()
                .selected_text(format!("{:?}", effect.blend))
                .show_ui(ui, |ui| {
                    for b in [
                        LayerBlend::Normal,
                        LayerBlend::Multiply,
                        LayerBlend::Screen,
                        LayerBlend::Overlay,
                    ] {
                        ui.selectable_value(&mut effect.blend, b, format!("{b:?}"));
                    }
                })
                .response
        });
        let children: Vec<_> = self
            .document
            .root
            .find(group)
            .unwrap()
            .children()
            .unwrap()
            .iter()
            .map(|c| (c.id, c.name.clone()))
            .collect();
        let mut source = effect.mask.as_ref().map(|m| m.source);
        design::property(ui, "Mask source", |ui| {
            egui::ComboBox::from_id_salt("effects-mask-source")
                .width(ui.available_width())
                .truncate()
                .selected_text(
                    source
                        .and_then(|id| children.iter().find(|(i, _)| *i == id))
                        .map_or("No mask", |(_, n)| n),
                )
                .show_ui(ui, |ui| {
                    ui.selectable_value(&mut source, None, "No mask");
                    for (id, name) in &children {
                        ui.selectable_value(&mut source, Some(*id), name);
                    }
                })
                .response
        });
        effect.mask = source.map(|source| AlphaMask {
            source,
            mode: before.mask.as_ref().map_or(MaskMode::Alpha, |m| m.mode),
            inverted: before.mask.as_ref().is_some_and(|m| m.inverted),
        });
        if let Some(mask) = &mut effect.mask {
            design::property(ui, "Mask mode", |ui| {
                egui::ComboBox::from_id_salt("effects-mask-mode")
                    .width(ui.available_width())
                    .truncate()
                    .selected_text(format!("{:?}", mask.mode))
                    .show_ui(ui, |ui| {
                        ui.selectable_value(&mut mask.mode, MaskMode::Alpha, "Alpha");
                        ui.selectable_value(
                            &mut mask.mode,
                            MaskMode::Luminance,
                            "Luminance · linear light",
                        );
                    })
                    .response
            });
            ui.checkbox(&mut mask.inverted, "Invert mask");
        }
        if before != effect {
            self.history.commit();
            self.edit(
                "Group compositing",
                ArtEdit::Effect {
                    group,
                    effect: Some(effect),
                }
                .into(),
            );
            self.history.commit();
        }
    }
}
