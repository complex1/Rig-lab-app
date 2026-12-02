use super::*;
#[derive(Clone, Copy, PartialEq, Debug)]
pub(super) enum DrawMode {
    Text,
    VectorFill,
    RasterBucket,
    RasterPaint,
    RasterErase,
    Brush,
    Pencil,
    Pen,
    Rectangle,
    Ellipse,
}
impl DrawMode {
    pub(super) fn label(self) -> &'static str {
        match self {
            Self::Text => "Editable text",
            Self::VectorFill => "Vector region fill",
            Self::RasterBucket => "Raster bucket",
            Self::RasterPaint => "Raster paint",
            Self::RasterErase => "Raster eraser",
            Self::Brush => "Vector brush",
            Self::Pencil => "Pencil",
            Self::Pen => "Pen path",
            Self::Rectangle => "Rectangle",
            Self::Ellipse => "Ellipse",
        }
    }
    pub(super) fn raster(self) -> bool {
        matches!(
            self,
            Self::RasterPaint | Self::RasterErase | Self::RasterBucket
        )
    }
}
#[derive(Clone)]
pub(super) struct DraftContext {
    parent: Id,
    pub(super) world: Affine,
    pub(super) brush: Option<InkStyle>,
    pub(super) pressure: bool,
    frame: u32,
    setup: bool,
    square: bool,
    center: bool,
    pub(super) mode: DrawMode,
    closed: bool,
    smooth: bool,
    fill: Option<Paint>,
    outline: Option<Box<Outline>>,
    style: Option<Id>,
}
pub(super) struct DrawingUi {
    pub(super) media: super::media_expansion_ui::ExpansionUi,
    pub(super) effects: super::effects_ui::EffectsUi,
    pub(super) character: super::character_ui::CharacterUi,
    pub(super) mesh: super::texture_mesh_ui::TextureMeshUi,
    pub(super) sheet: super::sheet_ui::SheetUi,
    pub(super) trace: super::onion_ui::TraceUi,
    pub(super) text: super::text_ui::TextUi,
    pub(super) fill_ui: super::fill_ui::FillUi,
    pub(super) raster: super::raster_ui::RasterUi,
    pub tab: usize,
    pub mode: DrawMode,
    pub fill: bool,
    pub stroke: bool,
    pub fill_rgba: [f32; 4],
    pub stroke_rgba: [f32; 4],
    pub width: f64,
    pub brush: InkStyle,
    pub pressure: bool,
    pub forces: Vec<f64>,
    pub force: Option<f64>,
    pub limit_hit: bool,
    pub closed: bool,
    pub smooth: bool,
    pub square: bool,
    pub center: bool,
    pub draft: Vec<[f64; 2]>,
    pub context: Option<DraftContext>,
    hover: Option<[f64; 2]>,
    origin: Option<[f64; 2]>,
    pub target: Option<Id>,
    pub drawing: Option<Id>,
    pub style: Option<Id>,
    pub name: String,
    pub onion: bool,
    pub onion_count: u32,
    pub onion_spacing: u32,
    pub onion_cache: Option<([u64; 5], Vec<render::Op>)>,
}
impl Default for DrawingUi {
    fn default() -> Self {
        Self {
            media: Default::default(),
            effects: Default::default(),
            character: Default::default(),
            mesh: Default::default(),
            sheet: Default::default(),
            trace: Default::default(),
            text: Default::default(),
            fill_ui: Default::default(),
            raster: Default::default(),
            tab: 0,
            mode: DrawMode::Pencil,
            fill: false,
            stroke: true,
            fill_rgba: [0.95, 0.48, 0.24, 1.],
            stroke_rgba: [0.16, 0.35, 0.32, 1.],
            width: 4.,
            brush: InkStyle::default(),
            pressure: true,
            forces: Vec::new(),
            force: None,
            limit_hit: false,
            closed: false,
            smooth: true,
            square: false,
            center: false,
            draft: Vec::new(),
            context: None,
            hover: None,
            origin: None,
            target: None,
            drawing: None,
            style: None,
            name: "New style".into(),
            onion: false,
            onion_count: 1,
            onion_spacing: 12,
            onion_cache: None,
        }
    }
}
impl DrawingUi {
    pub(super) fn load_style(&mut self, style: &ArtStyle) {
        self.style = Some(style.id);
        self.name = style.name.clone();
        self.fill = style.fill.is_some();
        self.stroke = style.outline.is_some();
        if let Some(Paint::Solid(c)) = &style.fill {
            self.fill_rgba = *c;
        }
        if let Some(o) = &style.outline {
            self.width = o.width;
            if let Paint::Solid(c) = o.paint {
                self.stroke_rgba = c;
            }
        }
    }
}
impl Lab {
    fn art_edit(&mut self, label: &str, edit: ArtEdit) -> bool {
        self.history.commit();
        self.edit(label, edit.into())
    }
    fn brush_outline(&self) -> Option<Box<Outline>> {
        self.art.stroke.then(|| {
            Box::new(Outline {
                paint: Paint::Solid(self.art.stroke_rgba),
                width: self.art.width,
                cap: 1,
                join: 1,
                miter_limit: 4.,
                dash: Vec::new(),
                dash_offset: 0.,
            })
        })
    }
    pub(super) fn new_drawing_cell(&mut self, copy: bool) {
        if !self.art.draft.is_empty() {
            self.message = "Finish or cancel the pending path before changing cells.".into();
            return;
        }
        let Some(group) = self.art.drawing else {
            self.message = "Select a drawing layer first.".into();
            return;
        };
        let source = if copy {
            self.document
                .artwork
                .drawings
                .get(&group)
                .and_then(|d| d.sample(FrameTime::frame(self.frame as u32)))
        } else {
            None
        };
        if copy && source.is_none() {
            self.message = "The current exposure is blank. Create a new cell.".into();
            return;
        }
        if self.art_edit(
            if copy {
                "Duplicate drawing cell"
            } else {
                "New drawing cell"
            },
            ArtEdit::NewCell {
                drawing: group,
                frame: self.frame as u32,
                copy: source,
            },
        ) {
            self.art.target =
                self.document.artwork.drawings[&group].sample(FrameTime::frame(self.frame as u32));
            self.selected = self.art.target;
            self.sync_exposure_destination();
        }
    }
    pub(super) fn onion_operations(&mut self, group: Id) -> Result<Vec<render::Op>> {
        let display = crate::onion::OnionDisplay {
            rest_view: self.setup,
            ..self.art.trace.display.clone()
        };
        let key = [
            self.history.revision(),
            group,
            self.frame as u64,
            self.art.onion_count as u64,
            self.art.onion_spacing as u64
                ^ display.fingerprint()
                ^ (u64::from(!self.setup && self.scene_ui.camera_view) << 32),
        ];
        if self
            .art
            .onion_cache
            .as_ref()
            .is_none_or(|(old, _)| *old != key)
        {
            let ops = render::onion_display(
                &self.document,
                group,
                self.frame as u32,
                self.art.onion_count,
                self.art.onion_spacing,
                !self.setup && self.scene_ui.camera_view,
                &display,
            )?;
            self.art.onion_cache = Some((key, ops));
        }
        Ok(self.art.onion_cache.as_ref().unwrap().1.clone())
    }
    pub(super) fn drawing_panel(&mut self, ui: &mut egui::Ui) {
        ui.horizontal_wrapped(|ui| {
            for (i, name) in ["Draw", "Exposures", "Styles", "Compositing", "Text"]
                .into_iter()
                .enumerate()
            {
                ui.selectable_value(&mut self.art.tab, i, name);
            }
        });
        ui.separator();
        ui.scope(|ui| match self.art.tab {
            0 => self.draw_panel(ui),
            1 => self.exposure_panel(ui),
            2 => self.style_panel(ui),
            4 => self.text_panel(ui),
            _ => self.composite_panel(ui),
        });
    }
    pub(super) fn drawing_options(&mut self, ui: &mut egui::Ui) {
        let pending = !self.art.draft.is_empty();
        ui.horizontal_wrapped(|ui| {
            ui.add_enabled_ui(!pending, |ui| {
                egui::ComboBox::from_id_salt("canvas-drawing-tool")
                    .selected_text(self.art.mode.label())
                    .width(110.)
                    .show_ui(ui, |ui| {
                        for mode in [
                            DrawMode::Text,
                            DrawMode::VectorFill,
                            DrawMode::RasterBucket,
                            DrawMode::RasterPaint,
                            DrawMode::RasterErase,
                            DrawMode::Brush,
                            DrawMode::Pencil,
                            DrawMode::Pen,
                            DrawMode::Rectangle,
                            DrawMode::Ellipse,
                        ] {
                            ui.selectable_value(&mut self.art.mode, mode, mode.label());
                        }
                    });
            });
            if pending {
                ui.label(
                    RichText::new(if self.art.mode == DrawMode::Text {
                        "TEXT PREVIEW".into()
                    } else if matches!(self.art.mode, DrawMode::VectorFill | DrawMode::RasterBucket)
                    {
                        "FILL PREVIEW".to_string()
                    } else {
                        format!("DRAFT · {} points", self.art.draft.len())
                    })
                    .color(design::AMBER)
                    .small(),
                );
                if ui
                    .add_enabled(
                        (self.art.draft.len() >= 2
                            || self.art.mode == DrawMode::Brush
                            || self.art.mode == DrawMode::Text
                            || self.art.mode.raster()
                            || self.art.mode == DrawMode::VectorFill)
                            && self
                                .art
                                .raster
                                .flood
                                .as_ref()
                                .is_none_or(|d| d.flood.done())
                            && !self.art.text.composing
                            && self
                                .art
                                .text
                                .draft
                                .as_ref()
                                .is_none_or(|d| d.error.is_none()),
                        egui::Button::new("Finish"),
                    )
                    .clicked()
                {
                    self.finish_drawing();
                }
                if ui.button("Cancel").clicked() {
                    self.cancel_drawing();
                }
            } else {
                let hint = match self.art.mode {
                    DrawMode::Text => "Click to place text · edit content · Finish applies",
                    DrawMode::VectorFill => "Select a boundary · click a region · Finish applies",
                    DrawMode::RasterBucket => "Click connected pixels · review · Finish applies",
                    DrawMode::RasterPaint => "Paint pixels · release to finish · Esc cancels",
                    DrawMode::RasterErase => "Erase pixels · release to finish · Esc cancels",
                    DrawMode::Brush => "Draw pressure ink · release to finish · Esc cancels",
                    DrawMode::Pencil => "Drag to draw · release to finish",
                    DrawMode::Pen => "Click points · Enter finishes · Esc cancels",
                    _ => "Drag shape · Shift square/circle · Alt from center",
                };
                ui.add(egui::Label::new(RichText::new(hint).small().color(MUTED)).truncate())
                    .on_hover_text(hint);
            }
        });
    }
    fn draw_panel(&mut self, ui: &mut egui::Ui) {
        design::section(ui, "Drawing tool");
        self.drawing_options(ui);
        let pending = !self.art.draft.is_empty();
        if self.art.mode == DrawMode::Text {
            self.text_panel(ui);
            return;
        }
        if self.art.mode == DrawMode::VectorFill {
            self.vector_fill_controls(ui, pending);
            return;
        }
        if self.art.mode.raster() {
            self.raster_controls(ui, pending);
            return;
        }
        if self.art.mode == DrawMode::Brush {
            self.brush_controls(ui, pending);
        }
        if matches!(self.art.mode, DrawMode::Pen | DrawMode::Pencil) {
            ui.add_enabled_ui(!pending, |ui| {
                ui.checkbox(&mut self.art.closed, "Closed path");
                ui.checkbox(&mut self.art.smooth, "Smooth curve");
            });
            design::hint(
                ui,
                if self.art.mode == DrawMode::Pen {
                    "Click to add anchors. Backspace removes the last draft point. Click the first point to close, or press Enter for the chosen open/closed path."
                } else {
                    "Pencil samples a uniform-width vector path. Release finishes one undoable stroke."
                },
            );
        }
        if matches!(self.art.mode, DrawMode::Rectangle | DrawMode::Ellipse) {
            ui.add_enabled_ui(!pending, |ui| {
                ui.checkbox(
                    &mut self.art.square,
                    if self.art.mode == DrawMode::Ellipse {
                        "Circle / Shift"
                    } else {
                        "Square / Shift"
                    },
                );
                ui.checkbox(&mut self.art.center, "Draw from center / Alt");
            });
        }

        if self.tool != Tool::Drawing && ui.button("Draw on canvas · P").clicked() {
            self.choose_tool(Tool::Drawing);
        }
        if ui.button("Edit shape points · A").clicked() {
            self.setup = true;
            self.choose_tool(Tool::Points);
        }
        ui.separator();
        design::section(ui, "Destination");
        if let Some(c) = &self.art.context {
            ui.label(format!(
                "Pending at frame {} · {}",
                c.frame,
                self.document
                    .root
                    .find(c.parent)
                    .map_or("Missing destination", |n| n.name.as_str())
            ));
            design::hint(
                ui,
                "This path keeps its original destination and paints. Finish or cancel before changing drawing options. Drafts are not saved or exported.",
            );
        }
        let mut groups = Vec::new();
        self.document.root.visit(0, &mut |n, depth| {
            if matches!(n.content, Content::Group { .. })
                && !self.document.artwork.drawings.contains_key(&n.id)
            {
                groups.push((n.id, format!("{}{}", "  ".repeat(depth.min(4)), n.name)));
            }
        });
        ui.add_enabled_ui(!pending, |ui| {
            egui::ComboBox::from_id_salt("draw-parent")
                .selected_text(if self.art.drawing.is_some() {
                    "Active drawing cell"
                } else {
                    self.art
                        .target
                        .and_then(|id| self.document.root.find(id))
                        .map_or("Choose group", |n| n.name.as_str())
                })
                .width(ui.available_width() - 12.)
                .show_ui(ui, |ui| {
                    for (id, name) in groups {
                        if ui
                            .selectable_value(&mut self.art.target, Some(id), name)
                            .changed()
                        {
                            self.art.drawing = None;
                        }
                    }
                });
        });
        match self.drawing_destination() {
            Ok((parent, _)) => {
                ui.label(format!(
                    "Into: {}",
                    self.document.root.find(parent).unwrap().name
                ));
                if self.art.drawing.is_some() {
                    design::hint(
                        ui,
                        "Editing the held cell changes every exposure that uses it. Duplicate held cell in Exposures for an independent drawing.",
                    );
                }
            }
            Err(error) => design::hint(ui, &format!("{error}")),
        }
        ui.separator();
        if self.art.mode != DrawMode::Brush {
            design::section(ui, "New shape appearance");
            ui.add_enabled_ui(!pending && self.art.style.is_none(), |ui| {
                ui.horizontal(|ui| {
                    ui.checkbox(&mut self.art.fill, "Fill");
                    ui.add_enabled_ui(self.art.fill, |ui| {
                        ui.color_edit_button_rgba_unmultiplied(&mut self.art.fill_rgba);
                    });
                });
                ui.horizontal(|ui| {
                    ui.checkbox(&mut self.art.stroke, "Stroke");
                    ui.add_enabled_ui(self.art.stroke, |ui| {
                        ui.color_edit_button_rgba_unmultiplied(&mut self.art.stroke_rgba);
                    });
                });
                ui.add_enabled(
                    self.art.stroke,
                    egui::DragValue::new(&mut self.art.width)
                        .prefix("Width ")
                        .suffix(" px")
                        .range(0.1..=200.)
                        .clamp_existing_to_range(false)
                        .speed(0.2),
                );
            });
            if let Some(style) = self
                .art
                .style
                .and_then(|id| self.document.artwork.styles.get(&id))
            {
                ui.label(format!("Linked style: {}", style.name));
                if ui
                    .add_enabled(!pending, egui::Button::new("Use brush paints"))
                    .clicked()
                {
                    self.art.style = None;
                }
            } else if !self.art.fill && !self.art.stroke {
                design::hint(ui, "Enable a fill or stroke so the new shape is visible.");
            }
        }
        if pending {
            ui.horizontal_wrapped(|ui| {
                if ui.button("Remove last point").clicked() {
                    self.remove_draft_point();
                }
                if ui
                    .add_enabled(
                        self.art.mode == DrawMode::Pen && self.art.draft.len() >= 3,
                        egui::Button::new("Close & finish"),
                    )
                    .clicked()
                {
                    if let Some(c) = &mut self.art.context {
                        c.closed = true;
                    }
                    self.finish_drawing();
                }
            });
        }
        ui.separator();
        if ui
            .add_enabled(!pending, egui::Button::new("New drawing layer + cell"))
            .clicked()
        {
            self.create_drawing();
        }
        if let Some(node) = self
            .selected
            .and_then(|id| self.document.root.find(id))
            .cloned()
            && matches!(node.content, Content::Path { .. })
        {
            egui::CollapsingHeader::new("Selected shape stroke").show(ui, |ui| {
                if ui
                    .add_enabled(
                        !pending
                            && !self.document.effective_locked(node.id)
                            && !self.document.artwork.links.contains_key(&node.id),
                        egui::Button::new("Apply brush stroke"),
                    )
                    .clicked()
                {
                    self.art_edit(
                        "Set stroke",
                        ArtEdit::SetOutline {
                            node: node.id,
                            outline: self.brush_outline(),
                        },
                    );
                }
                if self.document.artwork.links.contains_key(&node.id) {
                    design::hint(
                        ui,
                        "This shape uses a linked style. Edit or detach the style in Styles first.",
                    );
                }
            });
        }
    }
    pub(super) fn create_drawing(&mut self) {
        if !self.art.draft.is_empty() {
            self.message =
                "Finish or cancel the pending path before creating a drawing layer.".into();
            return;
        }
        self.history.commit();
        self.begin("New drawing layer");
        let id = self.document.ids.next;
        if self.edit(
            "New drawing layer",
            ArtEdit::NewDrawing {
                parent: self.document.root.id,
                name: "Drawing layer".into(),
            }
            .into(),
        ) {
            self.art.drawing = Some(id);
            self.edit(
                "First cell",
                ArtEdit::NewCell {
                    drawing: id,
                    frame: self.frame as u32,
                    copy: None,
                }
                .into(),
            );
            self.art.target =
                self.document.artwork.drawings[&id].sample(FrameTime::frame(self.frame as u32));
            self.selected = self.art.target;
            self.tool = Tool::Drawing;
            self.rig_tab = false;
        }
        self.history.commit();
    }
    fn exposure_panel(&mut self, ui: &mut egui::Ui) {
        self.fbf_panel(ui);
    }
    pub(super) fn style_panel(&mut self, ui: &mut egui::Ui) {
        ui.heading("Reusable vector styles");
        ui.text_edit_singleline(&mut self.art.name);
        if ui.button("Create style from brush").clicked()
            && self.art_edit(
                "New style",
                ArtEdit::NewStyle {
                    name: self.art.name.clone(),
                    fill: self.art.fill.then_some(Paint::Solid(self.art.fill_rgba)),
                    outline: self.brush_outline(),
                },
            )
        {
            self.art.style = self.document.artwork.styles.keys().next_back().copied();
        }
        for s in self
            .document
            .artwork
            .styles
            .values()
            .cloned()
            .collect::<Vec<_>>()
        {
            if ui
                .selectable_label(self.art.style == Some(s.id), &s.name)
                .clicked()
            {
                self.art.load_style(&s);
            }
        }
        if let Some(id) = self
            .art
            .style
            .filter(|id| self.document.artwork.styles.contains_key(id))
        {
            ui.label(format!(
                "{} linked shapes",
                self.document
                    .artwork
                    .links
                    .values()
                    .filter(|v| **v == id)
                    .count()
            ));
            ui.horizontal(|ui| {
                ui.checkbox(&mut self.art.fill, "Fill");
                ui.color_edit_button_rgba_unmultiplied(&mut self.art.fill_rgba);
            });
            ui.horizontal(|ui| {
                ui.checkbox(&mut self.art.stroke, "Stroke");
                ui.color_edit_button_rgba_unmultiplied(&mut self.art.stroke_rgba);
                ui.add(egui::DragValue::new(&mut self.art.width).range(0.1..=200.));
            });
            if ui.button("Update style from these paints").clicked() {
                self.art_edit(
                    "Update style",
                    ArtEdit::UpdateStyle(ArtStyle {
                        id,
                        name: self.art.name.clone(),
                        fill: self.art.fill.then_some(Paint::Solid(self.art.fill_rgba)),
                        outline: self.brush_outline(),
                    }),
                );
            }
            if let Some(node) = self.selected.filter(|id| {
                self.document
                    .root
                    .find(*id)
                    .is_some_and(|n| matches!(n.content, Content::Path { .. }))
            }) && ui.button("Link selected shape").clicked()
            {
                self.art_edit(
                    "Link style",
                    ArtEdit::LinkStyle {
                        node,
                        style: Some(id),
                    },
                );
            }
            if ui.button("Delete unused style").clicked()
                && self.art_edit("Delete style", ArtEdit::DeleteStyle(id))
            {
                self.art.style = None;
            }
        }
        if let Some(node) = self
            .selected
            .filter(|id| self.document.artwork.links.contains_key(id))
            && ui.button("Detach selected shape, keep paints").clicked()
        {
            self.art_edit("Detach style", ArtEdit::LinkStyle { node, style: None });
        }
        ui.label(RichText::new("Style changes affect linked shapes. Animated fill keys apply after the style. Detach before editing a shape's own fill or stroke.").small().color(MUTED));
    }
    pub(super) fn composite_panel(&mut self, ui: &mut egui::Ui) {
        ui.heading("Group compositing");
        let Some(group) = self.selected.filter(|id| {
            self.document
                .root
                .find(*id)
                .is_some_and(|n| matches!(n.content, Content::Group { .. }))
        }) else {
            ui.label("Select a group in Layers.");
            return;
        };
        let node = self.document.root.find(group).unwrap().clone();
        ui.label(&node.name);
        let mut effect = self
            .document
            .artwork
            .effects
            .get(&group)
            .cloned()
            .unwrap_or_default();
        let old = effect.clone();
        egui::ComboBox::from_id_salt("group-blend")
            .selected_text(format!("{:?}", effect.blend))
            .show_ui(ui, |ui| {
                for blend in [
                    LayerBlend::Normal,
                    LayerBlend::Multiply,
                    LayerBlend::Screen,
                    LayerBlend::Overlay,
                ] {
                    ui.selectable_value(&mut effect.blend, blend, format!("{blend:?}"));
                }
            });
        let mut source = effect.mask.as_ref().map(|m| m.source);
        egui::ComboBox::from_id_salt("alpha-mask")
            .selected_text(
                source
                    .and_then(|id| self.document.root.find(id))
                    .map_or("No mask", |n| n.name.as_str()),
            )
            .show_ui(ui, |ui| {
                ui.selectable_value(&mut source, None, "No mask");
                for child in node.children().unwrap() {
                    ui.selectable_value(&mut source, Some(child.id), &child.name);
                }
            });
        effect.mask = source.map(|source| AlphaMask {
            mode: effect.mask.as_ref().map_or(MaskMode::Alpha, |m| m.mode),
            source,
            inverted: effect.mask.as_ref().is_some_and(|m| m.inverted),
        });
        if let Some(m) = &mut effect.mask {
            ui.checkbox(&mut m.inverted, "Invert alpha mask");
        }
        if effect != old {
            self.art_edit(
                "Group effect",
                ArtEdit::Effect {
                    group,
                    effect: Some(effect),
                },
            );
        }
        if ui.button("Remove group effect").clicked() {
            self.art_edit(
                "Remove effect",
                ArtEdit::Effect {
                    group,
                    effect: None,
                },
            );
        }
        ui.label(RichText::new("The mask is a direct child and is excluded from visible content. Its rendered alpha masks the other children, including gradients and animation. Use the Effects page for luminance masks and ordered filters.").small().color(MUTED));
    }
    pub(super) fn cancel_drawing(&mut self) {
        self.art.text.draft = None;
        self.art.text.focus_editor = false;
        self.art.text.composing = false;
        self.art.text.composition_source = None;
        self.art.fill_ui.vector = None;
        self.art.raster.flood = None;
        self.art.raster.draft = None;
        self.art.draft.clear();
        self.art.forces.clear();
        self.art.limit_hit = false;
        self.art.context = None;
        self.art.hover = None;
        self.art.origin = None;
        self.message = "Drawing draft cancelled. Artwork unchanged.".into();
    }
    fn remove_draft_point(&mut self) {
        self.art.draft.pop();
        self.art.forces.pop();
        if self.art.draft.is_empty() {
            self.cancel_drawing();
        }
    }
    pub(super) fn drawing_shortcuts(&mut self, ctx: &egui::Context) -> bool {
        if ctx.input(|i| i.key_pressed(egui::Key::Escape)) && self.cancel_trace_gesture() {
            return true;
        }
        if self.tool == Tool::Points
            && ctx
                .input(|i| i.key_pressed(egui::Key::Backspace) || i.key_pressed(egui::Key::Delete))
        {
            self.cancel_point_gesture();
            self.delete_topology_point();
            return true;
        }
        if self.tool == Tool::Points && ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
            self.cancel_point_gesture();
            self.selected_point = None;
            self.message = "Point selection cleared; point editor remains active.".into();
            return true;
        }
        if self.tool != Tool::Drawing {
            return false;
        }
        if ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
            self.cancel_drawing();
            return true;
        }
        if ctx.input(|i| i.key_pressed(egui::Key::Enter)) {
            self.finish_drawing();
            return true;
        }
        if ctx.input(|i| i.key_pressed(egui::Key::Backspace) || i.key_pressed(egui::Key::Delete)) {
            if self.art.mode == DrawMode::Pen {
                self.remove_draft_point();
            } else {
                self.cancel_drawing();
            }
            return true;
        }
        false
    }
    pub(super) fn drawing_destination(&self) -> Result<(Id, Affine)> {
        let parent = if let Some(group) = self.art.drawing {
            self.document
                .artwork
                .drawings
                .get(&group)
                .and_then(|d| d.sample(FrameTime::frame(self.frame as u32)))
        } else {
            self.art.target
        }
        .ok_or_else(|| {
            anyhow::anyhow!(
                "Blank exposure or no destination. Create a cell in Exposures, or choose a group."
            )
        })?;
        ensure!(
            !self.document.artwork.drawings.contains_key(&parent),
            "Draw inside a cell, not its exposure layer."
        );
        let node = self
            .document
            .root
            .find(parent)
            .context("The destination no longer exists. Choose a group.")?;
        ensure!(
            matches!(node.content, Content::Group { .. }),
            "Choose a destination group."
        );
        ensure!(
            !self.document.effective_locked(parent),
            "Unlock the destination and its parents first."
        );
        ensure!(
            self.document.effective_visible(parent),
            "Show the destination and its parents first."
        );
        ensure!(
            crate::drawing::exposed(&self.document, parent, self.frame as u32),
            "This cell is not exposed at the current frame. Choose its exposure first."
        );
        let world = if self.setup {
            self.document.world_transform(parent)?
        } else {
            self.document
                .evaluate_frame(FrameTime::frame(self.frame as u32))?
                .root
                .world_transform(parent)?
        };
        ensure!(
            crate::drawing::invertible(world),
            "The destination has a collapsed transform. Restore its scale first."
        );
        Ok((parent, world))
    }
    pub(super) fn start_drawing(&mut self, position: [f64; 2]) -> bool {
        let result = self.drawing_destination();
        let (parent, world) = match result {
            Ok(result) => result,
            Err(error) => {
                self.message = error.to_string();
                return false;
            }
        };
        if self.art.mode != DrawMode::Brush
            && self.art.style.is_none()
            && !self.art.fill
            && !self.art.stroke
        {
            self.message = "Enable a fill or stroke first.".into();
            return false;
        }
        self.art.context = Some(DraftContext {
            parent,
            world,
            brush: (self.art.mode == DrawMode::Brush).then_some(self.art.brush),
            pressure: self.art.pressure,
            frame: self.frame as u32,
            setup: self.setup,
            square: self.art.square,
            center: self.art.center,
            mode: self.art.mode,
            closed: self.art.closed,
            smooth: self.art.smooth,
            fill: if self.art.mode == DrawMode::Brush {
                Some(Paint::Solid(self.art.stroke_rgba))
            } else {
                self.art.fill.then_some(Paint::Solid(self.art.fill_rgba))
            },
            outline: if self.art.mode == DrawMode::Brush {
                None
            } else {
                self.brush_outline()
            },
            style: if self.art.mode == DrawMode::Brush {
                None
            } else {
                self.art.style
            },
        });
        self.art.limit_hit = false;
        self.art.draft = vec![position];
        self.art.forces = if self.art.mode == DrawMode::Brush {
            vec![if self.art.pressure {
                self.art.force.unwrap_or(1.)
            } else {
                1.
            }]
        } else {
            Vec::new()
        };
        self.art.origin = Some(position);
        true
    }
    pub(super) fn drawing_input(
        &mut self,
        ui: &egui::Ui,
        response: &egui::Response,
        from_screen: impl Fn(Pos2) -> Point,
    ) {
        if self.trace_input(ui, response, &from_screen) {
            return;
        }
        if self.art.mode == DrawMode::Text {
            self.text_input(ui, response, from_screen);
            return;
        }
        if self.art.mode == DrawMode::VectorFill {
            self.vector_fill_input(ui, response, from_screen);
            return;
        }
        if self.art.mode.raster() {
            self.raster_input(ui, response, from_screen);
            return;
        }
        if self.playing {
            return;
        }
        if self.art.mode == DrawMode::Brush {
            self.read_brush_force(ui);
            if ui.input(|i| {
                i.events.iter().any(|e| {
                    matches!(
                        e,
                        egui::Event::Touch {
                            phase: egui::TouchPhase::Cancel,
                            ..
                        }
                    )
                })
            }) {
                self.cancel_drawing();
                return;
            }
        }
        if ui.input(|i| {
            i.pointer.button_down(egui::PointerButton::Middle) || i.key_down(egui::Key::Space)
        }) {
            if response.dragged() {
                self.pan += ui.input(|i| i.pointer.delta());
            }
            return;
        }
        let coordinate = |p: Pos2| {
            let p = from_screen(p);
            [p.x, p.y]
        };
        self.art.hover = response.hover_pos().map(coordinate);
        if response.hovered() {
            ui.ctx().set_cursor_icon(egui::CursorIcon::Crosshair);
        }
        if self.art.mode == DrawMode::Pen {
            if response.clicked()
                && let Some(screen) = response.interact_pointer_pos()
            {
                let p = coordinate(screen);
                if self.art.draft.is_empty() {
                    self.start_drawing(p);
                } else if self.art.draft.len() >= 3
                    && (point(p) - point(self.art.draft[0])).hypot()
                        < (from_screen(screen + Vec2::new(8., 0.)) - from_screen(screen)).hypot()
                {
                    if let Some(c) = &mut self.art.context {
                        c.closed = true;
                    }
                    self.finish_drawing();
                } else if self.art.draft.len() < 4096
                    && self
                        .art
                        .draft
                        .last()
                        .is_none_or(|last| (point(*last) - point(p)).hypot() > 0.01)
                {
                    self.art.draft.push(p);
                }
            }
            if response.double_clicked() {
                self.finish_drawing();
            }
        } else {
            if self.art.mode == DrawMode::Brush
                && self.art.draft.is_empty()
                && response.is_pointer_button_down_on()
                && ui.input(|i| i.pointer.primary_pressed())
                && let Some(p) = response.interact_pointer_pos()
            {
                self.start_drawing(coordinate(p));
            }
            if response.drag_started()
                && self.art.draft.is_empty()
                && let Some(p) = ui.input(|i| i.pointer.press_origin())
            {
                self.start_drawing(coordinate(p));
            }
            if (response.dragged()
                || response.drag_stopped()
                || self.art.mode == DrawMode::Brush && response.is_pointer_button_down_on())
                && let Some(p) = response.interact_pointer_pos()
                && let Some(c) = &self.art.context
            {
                let p = coordinate(p);
                if c.mode == DrawMode::Brush {
                    let force = if c.pressure {
                        self.art
                            .force
                            .or_else(|| self.art.forces.last().copied())
                            .unwrap_or(1.)
                    } else {
                        1.
                    };
                    if self.art.draft.len() < 1024
                        && self.art.draft.last().is_none_or(|last| {
                            (point(*last) - point(p)).hypot() >= 0.5
                                || self
                                    .art
                                    .forces
                                    .last()
                                    .is_none_or(|f| (f - force).abs() >= 0.02)
                        })
                    {
                        self.art.draft.push(p);
                        self.art.forces.push(force);
                    } else if self.art.draft.len() >= 1024 {
                        self.art.limit_hit = true;
                        self.message="Brush sample limit reached. Release to finish this stroke, or press Escape to cancel.".into();
                    }
                } else if c.mode == DrawMode::Pencil {
                    if self.art.draft.len() < 4096
                        && self.art.draft.last().is_none_or(|a| {
                            (point(*a) - point(p)).hypot()
                                >= if response.drag_stopped() { 0.01 } else { 2. }
                        })
                    {
                        self.art.draft.push(p);
                    }
                } else {
                    let start = c.world.inverse() * point(self.art.origin.unwrap());
                    let end = c.world.inverse() * point(p);
                    let modifiers = ui.input(|i| i.modifiers);
                    let (from, to) = crate::drawing::shape_end(
                        start,
                        end,
                        c.square || modifiers.shift,
                        c.center || modifiers.alt,
                    );
                    self.art.draft = [from, to]
                        .into_iter()
                        .map(|p| {
                            let p = c.world * point(p);
                            [p.x, p.y]
                        })
                        .collect();
                }
            }
            if (response.drag_stopped() || self.art.mode == DrawMode::Brush && response.clicked())
                && self.art.context.is_some()
            {
                self.finish_drawing();
            }
        }
    }
    fn draft_shape(&self) -> Result<DrawingShape> {
        let c = self
            .art
            .context
            .as_ref()
            .context("No pending path. Click or drag on the canvas first.")?;
        if let Some(style) = c.brush {
            ensure!(
                self.art.draft.len() == self.art.forces.len(),
                "Brush pressure samples are incomplete; cancel this draft"
            );
            let samples = self
                .art
                .draft
                .iter()
                .zip(&self.art.forces)
                .map(|(p, force)| {
                    let p = c.world.inverse() * point(*p);
                    InkSample {
                        position: [p.x, p.y],
                        pressure: *force,
                    }
                })
                .collect();
            return Ok(DrawingShape::Brush { samples, style });
        }
        ensure!(
            self.art.draft.len() >= if c.closed { 3 } else { 2 }
                || matches!(c.mode, DrawMode::Rectangle | DrawMode::Ellipse)
                    && self.art.draft.len() >= 2,
            "Add more points, or cancel this draft."
        );
        let local: Vec<_> = self
            .art
            .draft
            .iter()
            .map(|p| {
                let p = c.world.inverse() * point(*p);
                [p.x, p.y]
            })
            .collect();
        if matches!(c.mode, DrawMode::Rectangle | DrawMode::Ellipse) {
            let delta = point(*local.last().unwrap()) - point(local[0]);
            ensure!(
                delta.x.abs() > 0.02 && delta.y.abs() > 0.02,
                "Drag a larger shape, or cancel this draft."
            );
        }
        let shape = match c.mode {
            DrawMode::Rectangle => DrawingShape::Rectangle {
                from: local[0],
                to: *local.last().unwrap(),
            },
            DrawMode::Ellipse => DrawingShape::Ellipse {
                from: local[0],
                to: *local.last().unwrap(),
            },
            _ => DrawingShape::Polyline {
                points: local,
                closed: c.closed,
                smooth: c.smooth,
            },
        };
        shape.curve()?;
        Ok(shape)
    }
    pub(super) fn finish_drawing(&mut self) -> bool {
        if self.art.text.draft.is_some() {
            return self.finish_text();
        }
        if self.art.fill_ui.vector.is_some() {
            return self.finish_vector_fill();
        }
        if self.art.raster.flood.is_some() {
            return self.finish_bucket();
        }
        if self.art.raster.draft.is_some() {
            return self.finish_raster();
        }
        let shape = match self.draft_shape() {
            Ok(shape) => shape,
            Err(error) => {
                self.message = error.to_string();
                return false;
            }
        };
        let c = self.art.context.as_ref().unwrap().clone();
        if self.document.root.find(c.parent).is_none() || self.document.effective_locked(c.parent) {
            self.message =
                "Destination missing or locked. Draft retained; restore the destination or cancel."
                    .into();
            return false;
        }
        let current_world = if c.setup {
            self.document.world_transform(c.parent).ok()
        } else {
            self.document
                .evaluate_frame(FrameTime::frame(c.frame))
                .ok()
                .and_then(|f| f.root.world_transform(c.parent).ok())
        };
        if current_world.is_none_or(|world| !crate::transform::near(world, c.world)) {
            self.message = "Destination transform changed. Draft retained; undo that transform or cancel the path.".into();
            return false;
        }
        let before = self.document.ids.next;
        if !self.art_edit(
            "Draw vector",
            ArtEdit::Draw {
                parent: c.parent,
                name: c.mode.label().into(),
                shape,
                fill: c.fill,
                outline: c.outline,
                style: c.style,
            },
        ) {
            return false;
        }
        self.selected = self
            .document
            .root
            .find(c.parent)
            .and_then(|n| n.children().ok())
            .and_then(|children| children.iter().find(|n| n.id >= before))
            .map(|n| n.id);
        self.selected_point = None;
        self.art.draft.clear();
        self.art.forces.clear();
        self.art.context = None;
        self.art.origin = None;
        self.message = if std::mem::take(&mut self.art.limit_hit) {
            "Vector brush created · 1024-sample limit reached; later pointer motion was not recorded".into()
        } else {
            format!("{} created · one undo step", c.mode.label())
        };
        true
    }
    pub(super) fn draw_draft(&self, painter: &egui::Painter, to_screen: impl Fn(Point) -> Pos2) {
        if self.tool != Tool::Drawing {
            return;
        }
        if self.art.mode.raster() {
            self.draw_raster_cursor(painter, &to_screen);
            return;
        }
        let Some(c) = &self.art.context else { return };
        if c.mode == DrawMode::Brush {
            if let Ok(shape) = self.draft_shape()
                && let Ok(curve) = shape.curve()
            {
                self.draw_ink_preview(painter, &curve, c.world, &to_screen);
            }
            return;
        }
        if let Ok(shape) = self.draft_shape()
            && let Ok(curve) = shape.curve()
        {
            let mut points = Vec::new();
            kurbo::flatten(curve.path().iter(), 0.5, |el| match el {
                kurbo::PathEl::MoveTo(p) | kurbo::PathEl::LineTo(p) => {
                    points.push(to_screen(c.world * p))
                }
                kurbo::PathEl::ClosePath => {
                    if let Some(p) = points.first().copied() {
                        points.push(p);
                    }
                }
                _ => {}
            });
            painter.add(egui::Shape::line(
                points.clone(),
                Stroke::new(4., design::BACKGROUND),
            ));
            painter.add(egui::Shape::line(points, Stroke::new(2., design::AMBER)));
        }
        for (i, p) in self.art.draft.iter().enumerate() {
            if c.mode == DrawMode::Pencil && i > 0 && i + 1 < self.art.draft.len() {
                continue;
            }
            let position = to_screen(point(*p));
            painter.rect_filled(
                Rect::from_center_size(position, Vec2::splat(6.)),
                0.,
                design::AMBER,
            );
            if i == 0 && c.mode == DrawMode::Pen {
                painter.circle_stroke(position, 8., Stroke::new(1., design::AMBER));
            }
        }
        if c.mode == DrawMode::Pen
            && let (Some(last), Some(hover)) = (self.art.draft.last(), self.art.hover)
        {
            painter.line_segment(
                [to_screen(point(*last)), to_screen(point(hover))],
                Stroke::new(1., design::AMBER.gamma_multiply(0.6)),
            );
        }
    }
}
