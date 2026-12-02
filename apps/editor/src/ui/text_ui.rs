use super::*;

pub(super) struct TextDraft {
    pub existing: Option<(Node, Geometry, TextObject)>,
    pub parent: Id,
    pub world: Affine,
    pub frame: u32,
    pub position: [f64; 2],
    pub color: [f32; 4],
    pub prepared: Option<PreparedText>,
    pub error: Option<String>,
    pub replace_fonts: bool,
}
#[derive(Default)]
pub(super) struct TextUi {
    pub source: TextSource,
    pub draft: Option<TextDraft>,
    query: String,
    pub composing: bool,
    pub composition_source: Option<String>,
    pub editor_rect: Option<Rect>,
    pub focus_editor: bool,
}
impl Lab {
    pub(super) fn cancel_text_composition(&mut self) {
        if self.art.text.composing {
            if let Some(source) = self.art.text.composition_source.take() {
                self.art.text.source.text = source;
            }
            self.art.text.composing = false;
            self.reshape_text();
        }
    }
    pub(super) fn text_summary(&mut self, ui: &mut egui::Ui, node: Id) {
        let Some(text) = self.document.artwork.texts.get(&node).cloned() else {
            return;
        };
        design::section(ui, "Editable text");
        ui.label(format!(
            "{} · {:.0} px · {} glyphs",
            text.source.family, text.source.size, text.glyph_count
        ));
        let missing = self.text_engine.unavailable_fonts(&text);
        if !missing.is_empty() {
            design::hint(
                ui,
                &format!(
                    "Missing or changed fonts: {}. Saved outlines still render exactly. Choose replacements explicitly before reshaping.",
                    missing.join(", ")
                ),
            );
        }
        if text.missing_glyphs > 0 {
            design::hint(
                ui,
                &format!(
                    "{} missing or unsupported glyphs. Choose a font with monochrome outlines for this text.",
                    text.missing_glyphs
                ),
            );
        }
        ui.horizontal_wrapped(|ui| {
            if ui.button("Edit text").clicked() {
                self.begin_text_edit(node);
            }
            if ui
                .add_enabled(
                    self.setup
                        && !self.document.effective_locked(node)
                        && self.art.draft.is_empty(),
                    egui::Button::new("Convert to outlines"),
                )
                .clicked()
            {
                self.history.commit();
                if self.edit(
                    "Convert text to outlines",
                    TextEdit::ConvertToOutlines { node }.into(),
                ) {
                    self.selected_point = None;
                    self.message =
                        "Converted to ordinary vector outlines. Undo restores editable text."
                            .into();
                }
            }
        });
        design::hint(
            ui,
            "Move, rotate and animate the whole text layer. Convert to outlines before point editing or weighted rigging.",
        );
    }
    pub(super) fn begin_text_edit(&mut self, node: Id) -> bool {
        let result = (|| -> Result<TextDraft> {
            ensure!(self.setup, "Switch to Setup to edit text");
            ensure!(
                self.art.draft.is_empty(),
                "Finish or cancel the pending drawing first"
            );
            let text = self
                .document
                .artwork
                .texts
                .get(&node)
                .context("Select an editable text layer")?
                .clone();
            let layer = self
                .document
                .root
                .find(node)
                .context("Text layer missing")?
                .clone();
            ensure!(
                !self.document.effective_locked(node) && self.document.effective_visible(node),
                "Show and unlock the text layer and its parents first"
            );
            ensure!(
                crate::drawing::exposed(&self.document, node, self.frame as u32),
                "Choose an exposed text cell first"
            );
            let (parent, _) = self
                .document
                .parent_of(node)
                .context("Text parent missing")?;
            let geometry = node_geometry(&self.document, node)?.clone();
            let prepared = PreparedText {
                object: text.clone(),
                curve: text_geometry_curve(&geometry)?,
            };
            Ok(TextDraft {
                existing: Some((layer, geometry, text)),
                parent,
                world: self.document.world_transform(parent)?,
                frame: self.frame as u32,
                position: [0., 0.],
                color: self.art.fill_rgba,
                prepared: Some(prepared),
                error: None,
                replace_fonts: false,
            })
        })();
        match result {
            Ok(draft) => {
                self.art.text.source = draft.prepared.as_ref().unwrap().object.source.clone();
                self.art.text.draft = Some(draft);
                self.art.draft = vec![[0., 0.]];
                self.art.mode = art_ui::DrawMode::Text;
                self.art.tab = 4;
                self.choose_tool(Tool::Drawing);
                self.focus_text_editor();
                self.message = "Editing text preview. Finish applies once; Escape cancels. Enter adds a line in the text field.".into();
                true
            }
            Err(error) => {
                self.message = error.to_string();
                false
            }
        }
    }
    pub(super) fn start_text(&mut self, world_position: [f64; 2]) -> bool {
        let result = (|| -> Result<TextDraft> {
            ensure!(self.setup, "Switch to Setup to create text");
            ensure!(
                self.art.draft.is_empty(),
                "Finish or cancel the pending drawing first"
            );
            let (parent, world) = self.drawing_destination()?;
            let p = world.inverse() * point(world_position);
            let prepared = self.text_engine.shape(&self.art.text.source)?;
            Ok(TextDraft {
                existing: None,
                parent,
                world,
                frame: self.frame as u32,
                position: [p.x, p.y],
                color: self.art.fill_rgba,
                prepared: Some(prepared),
                error: None,
                replace_fonts: true,
            })
        })();
        match result {
            Ok(draft) => {
                self.art.text.draft = Some(draft);
                self.art.draft = vec![world_position];
                self.art.tab = 4;
                self.focus_text_editor();
                self.message =
                    "Text preview placed. Edit its content and layout, then Finish.".into();
                true
            }
            Err(error) => {
                self.message = error.to_string();
                false
            }
        }
    }
    fn focus_text_editor(&mut self) {
        if self.desktop.enabled {
            self.workspace
                .prefs
                .desktop
                .open(super::panels::PanelId::Style);
            self.art.text.focus_editor = true;
        }
    }
    pub(super) fn reshape_text(&mut self) {
        let Some(draft) = self.art.text.draft.as_mut() else {
            return;
        };
        if let Some((_, _, original)) = &draft.existing
            && !draft.replace_fonts
            && !self.text_engine.unavailable_fonts(original).is_empty()
        {
            draft.error = Some("Missing or changed fonts. Choose a new family or enable available-font replacement before reshaping.".into());
            return;
        }
        match self.text_engine.shape(&self.art.text.source) {
            Ok(prepared) => {
                draft.prepared = Some(prepared);
                draft.error = None;
            }
            Err(error) => {
                draft.error = Some(error.to_string());
            }
        }
    }
    fn text_draft_edit(&self) -> Result<TextEdit> {
        let draft = self
            .art
            .text
            .draft
            .as_ref()
            .context("Click the canvas to place text first")?;
        ensure!(
            self.setup && self.frame as u32 == draft.frame,
            "Return to Setup and the original frame. Text preview retained"
        );
        ensure!(
            !self.art.text.composing,
            "Finish the input-method composition before applying text"
        );
        ensure!(
            draft.error.is_none(),
            "{}",
            draft.error.as_deref().unwrap_or("Invalid text")
        );
        ensure!(
            self.document.effective_visible(draft.parent)
                && !self.document.effective_locked(draft.parent)
                && crate::drawing::exposed(&self.document, draft.parent, draft.frame),
            "Text destination hidden, locked or unexposed. Preview retained"
        );
        ensure!(
            self.document.world_transform(draft.parent)? == draft.world,
            "Text destination moved. Restore it or cancel the preview"
        );
        let text = draft
            .prepared
            .clone()
            .context("Text layout is unavailable")?;
        if let Some((node, geometry, original)) = &draft.existing {
            ensure!(
                self.document.root.find(node.id) == Some(node)
                    && node_geometry(&self.document, node.id)? == geometry
                    && self.document.artwork.texts.get(&node.id) == Some(original)
                    && self.document.parent_of(node.id).map(|v| v.0) == Some(draft.parent),
                "Text source changed. Restore it or cancel the preview"
            );
            ensure!(
                !self.document.effective_locked(node.id)
                    && self.document.effective_visible(node.id),
                "Show and unlock the text layer before finishing"
            );
            Ok(TextEdit::Update {
                node: node.id,
                text,
            })
        } else {
            Ok(TextEdit::Create {
                parent: draft.parent,
                position: draft.position,
                text,
                color: draft.color,
            })
        }
    }
    pub(super) fn text_preview_document(&self) -> Option<Document> {
        self.art.text.draft.as_ref()?;
        let edit = self.text_draft_edit().ok()?;
        let mut doc = self.document.clone();
        History::default()
            .execute(&mut doc, "Text preview", edit.into())
            .ok()?;
        Some(doc)
    }
    pub(super) fn finish_text(&mut self) -> bool {
        let edit = match self.text_draft_edit() {
            Ok(edit) => edit,
            Err(error) => {
                self.message = error.to_string();
                return false;
            }
        };
        let existing = self
            .art
            .text
            .draft
            .as_ref()
            .unwrap()
            .existing
            .as_ref()
            .map(|v| v.0.id);
        if let Some(node) = existing
            && self.document.artwork.texts[&node]
                == self
                    .art
                    .text
                    .draft
                    .as_ref()
                    .unwrap()
                    .prepared
                    .as_ref()
                    .unwrap()
                    .object
        {
            self.cancel_drawing();
            self.message = "Text unchanged · history unchanged".into();
            return true;
        }
        let old: std::collections::BTreeSet<_> =
            self.document.artwork.texts.keys().copied().collect();
        self.history.commit();
        if !self.edit(
            if existing.is_some() {
                "Edit text"
            } else {
                "Create text"
            },
            edit.into(),
        ) {
            return false;
        }
        self.selected = existing.or_else(|| {
            self.document
                .artwork
                .texts
                .keys()
                .find(|id| !old.contains(id))
                .copied()
        });
        self.selected_point = None;
        self.cancel_drawing();
        self.message = "Text applied as one undoable edit. Content remains editable; saved outlines drive preview and export.".into();
        true
    }
    pub(super) fn text_input(
        &mut self,
        ui: &egui::Ui,
        response: &egui::Response,
        from_screen: impl Fn(Pos2) -> Point,
    ) {
        if self.playing || !self.art.draft.is_empty() {
            return;
        }
        if response.clicked()
            && let Some(pos) = response.interact_pointer_pos()
        {
            let p = from_screen(pos);
            self.start_text([p.x, p.y]);
            ui.ctx().request_repaint();
        }
    }
    pub(super) fn draw_text_feedback(
        &self,
        painter: &egui::Painter,
        to_screen: impl Fn(Point) -> Pos2,
    ) {
        let Some(draft) = &self.art.text.draft else {
            return;
        };
        let Some(prepared) = &draft.prepared else {
            return;
        };
        if !self.setup || self.frame as u32 != draft.frame {
            return;
        }
        let placement = draft.existing.as_ref().map_or_else(
            || Affine::translate((draft.position[0], draft.position[1])),
            |(node, _, _)| Affine::new(node.transform),
        );
        let world = draft.world * placement;
        let bounds = prepared.curve.path().bounding_box();
        let corners = [
            Point::new(bounds.x0, bounds.y0),
            Point::new(bounds.x1, bounds.y0),
            Point::new(bounds.x1, bounds.y1),
            Point::new(bounds.x0, bounds.y1),
            Point::new(bounds.x0, bounds.y0),
        ];
        painter.add(egui::Shape::line(
            corners.into_iter().map(|p| to_screen(world * p)).collect(),
            Stroke::new(1., design::AMBER),
        ));
    }
    pub(super) fn text_panel(&mut self, ui: &mut egui::Ui) {
        design::section(ui, "Text");
        if self.art.text.draft.is_none() {
            if !self.art.draft.is_empty() {
                design::hint(
                    ui,
                    "Finish or cancel the pending drawing before editing text.",
                );
                return;
            }
            if let Some(node) = self
                .selected
                .filter(|id| self.document.artwork.texts.contains_key(id))
            {
                self.text_summary(ui, node);
                ui.separator();
            }
            if !self.desktop.enabled
                && design::button(ui, design::Icon::Text, "New text · place on canvas", false)
                    .clicked()
            {
                self.art.text.source = TextSource::default();
                self.art.mode = art_ui::DrawMode::Text;
                self.choose_tool(Tool::Drawing);
                self.art.tab = 4;
                self.message = "Click the canvas to place text. Work in Setup.".into();
            }
            if self.art.mode != art_ui::DrawMode::Text {
                return;
            }
            ui.label(RichText::new("New text settings").small().color(MUTED));
        } else {
            self.drawing_options(ui);
            ui.label(
                self.art
                    .text
                    .draft
                    .as_ref()
                    .and_then(|d| d.existing.as_ref())
                    .map_or("New text preview".into(), |(n, _, _)| {
                        format!("Editing {}", n.name)
                    }),
            );
        }
        let before = self.art.text.source.clone();
        let mut input_font = egui::FontFamily::Proportional;
        if let Some(object) = self
            .art
            .text
            .draft
            .as_ref()
            .and_then(|d| d.prepared.as_ref())
            .map(|p| p.object.clone())
        {
            let key = object
                .fonts
                .iter()
                .map(|f| format!("{}:{}", f.fingerprint, f.index))
                .collect::<Vec<_>>()
                .join(";");
            input_font = egui::FontFamily::Name("Rig Lab text input".into());
            let font_key_id = egui::Id::unique("rig-lab-text-input-font-key");
            if ui
                .ctx()
                .data(|data| data.get_temp::<String>(font_key_id))
                .as_ref()
                != Some(&key)
                || !ui
                    .ctx()
                    .fonts(|f| f.definitions().families.contains_key(&input_font))
            {
                let mut definitions = ui.ctx().fonts(|f| f.definitions().clone());
                definitions
                    .font_data
                    .retain(|name, _| !name.starts_with("rig-lab-text-"));
                let mut names = Vec::new();
                for (i, (bytes, index)) in self
                    .text_engine
                    .input_fonts(&object)
                    .into_iter()
                    .enumerate()
                {
                    let name = format!("rig-lab-text-{i}");
                    let data = egui::FontData::from_blob(std::sync::Arc::new(bytes), index);
                    definitions
                        .font_data
                        .insert(name.clone(), std::sync::Arc::new(data));
                    names.push(name);
                }
                names.extend(definitions.families[&egui::FontFamily::Proportional].clone());
                definitions.families.insert(input_font.clone(), names);
                ui.ctx().set_fonts(definitions);
                ui.ctx().data_mut(|data| data.insert_temp(font_key_id, key));
                input_font = egui::FontFamily::Proportional;
            }
        }
        let response = ui.add(
            egui::TextEdit::multiline(&mut self.art.text.source.text)
                .font(FontId::new(14., input_font))
                .desired_rows(4)
                .desired_width(f32::INFINITY)
                .char_limit(4096)
                .hint_text("Type text · Enter adds a line")
                .id_salt("editable-text-content"),
        );
        self.art.text.editor_rect = Some(response.rect);
        if std::mem::take(&mut self.art.text.focus_editor) {
            response.request_focus();
            if self
                .art
                .text
                .draft
                .as_ref()
                .is_some_and(|draft| draft.existing.is_none())
            {
                let mut state =
                    egui::text_edit::TextEditState::load(ui.ctx(), response.id).unwrap_or_default();
                state
                    .cursor
                    .set_char_range(Some(egui::text::CCursorRange::two(
                        egui::text::CCursor::new(0),
                        egui::text::CCursor::new(self.art.text.source.text.chars().count()),
                    )));
                state.store(ui.ctx(), response.id);
            }
        }
        if response.has_focus() || response.lost_focus() {
            for event in ui.input(|i| i.events.clone()) {
                if let egui::Event::Ime(event) = event {
                    match event {
                        egui::ImeEvent::Preedit { text, .. } => {
                            if !text.is_empty() && !self.art.text.composing {
                                self.art.text.composition_source = Some(before.text.clone());
                            }
                            self.art.text.composing = !text.is_empty();
                            if text.is_empty() {
                                self.art.text.composition_source = None;
                            }
                        }
                        egui::ImeEvent::Commit(_) => {
                            self.art.text.composing = false;
                            self.art.text.composition_source = None;
                        }
                        _ => {}
                    }
                }
            }
        }
        if response.lost_focus() {
            if self.art.text.composing
                && let Some(source) = self.art.text.composition_source.take()
            {
                self.art.text.source.text = source;
                egui::text_edit::TextEditState::default().store(ui.ctx(), response.id);
            }
            self.art.text.composing = false;
        }
        if response.has_focus() && ui.input(|i| i.key_pressed(egui::Key::Escape)) {
            ui.memory_mut(|m| m.surrender_focus(response.id));
            self.cancel_drawing();
            return;
        }
        let mut new_family = false;
        egui::ComboBox::from_id_salt("text-family")
            .selected_text(&self.art.text.source.family)
            .width(ui.available_width().min(280.))
            .show_ui(ui, |ui| {
                ui.text_edit_singleline(&mut self.art.text.query);
                let query = self.art.text.query.to_lowercase();
                egui::ScrollArea::vertical()
                    .max_height(240.)
                    .show(ui, |ui| {
                        for family in &self.text_engine.families {
                            if family.to_lowercase().contains(&query)
                                && ui
                                    .selectable_value(
                                        &mut self.art.text.source.family,
                                        family.clone(),
                                        family,
                                    )
                                    .changed()
                            {
                                new_family = true;
                            }
                        }
                    });
            });
        if new_family && let Some(draft) = &mut self.art.text.draft {
            draft.replace_fonts = true;
        }
        if self
            .art
            .text
            .draft
            .as_ref()
            .is_none_or(|d| d.existing.is_none())
        {
            ui.add_enabled_ui(self.art.text.draft.is_none(), |ui| {
                design::property(ui, "New text color", |ui| {
                    ui.color_edit_button_rgba_unmultiplied(&mut self.art.fill_rgba)
                });
            });
        }
        ui.horizontal_wrapped(|ui| {
            ui.label("Size");
            ui.add(
                egui::DragValue::new(&mut self.art.text.source.size)
                    .range(1. ..=1024.)
                    .suffix(" px"),
            );
            ui.label("Weight");
            ui.add(
                egui::DragValue::new(&mut self.art.text.source.weight)
                    .range(1..=1000)
                    .speed(100.),
            );
            ui.checkbox(&mut self.art.text.source.italic, "Italic");
        });
        ui.horizontal_wrapped(|ui| {
            ui.label("Align");
            for (align, label) in [
                (TextAlign::Start, "Start"),
                (TextAlign::Center, "Center"),
                (TextAlign::End, "End"),
            ] {
                ui.selectable_value(&mut self.art.text.source.align, align, label);
            }
        });
        design::advanced(
            ui,
            "text-spacing",
            "Layout and fonts",
            "Wrap, spacing and font sources",
            |ui| {
                let mut wrap = self.art.text.source.wrap_width.is_some();
                if ui.checkbox(&mut wrap, "Wrap to width").changed() {
                    self.art.text.source.wrap_width = wrap.then_some(360.);
                }
                if let Some(width) = &mut self.art.text.source.wrap_width {
                    ui.add(egui::DragValue::new(width).range(1. ..=8192.).suffix(" px"));
                }
                ui.horizontal_wrapped(|ui| {
                    ui.label("Line height");
                    ui.add(
                        egui::DragValue::new(&mut self.art.text.source.line_height)
                            .range(0.5..=4.)
                            .speed(0.05)
                            .suffix(" em"),
                    );
                });
                ui.horizontal_wrapped(|ui| {
                    ui.label("Letter spacing");
                    ui.add(
                        egui::DragValue::new(&mut self.art.text.source.letter_spacing)
                            .range(-20. ..=100.)
                            .speed(0.1)
                            .suffix(" px"),
                    );
                });
                if ui.button("Refresh installed fonts").clicked() {
                    self.text_engine = crate::text_engine::TextEngine::new(true);
                }
                if let Some(draft) = &mut self.art.text.draft
                    && ui
                        .checkbox(&mut draft.replace_fonts, "Allow available-font replacement")
                        .changed()
                {
                    new_family = true;
                }
                design::hint(
                    ui,
                    "Ubuntu Light and Hack are bundled. Other fonts come from this Mac. Projects store glyph outlines and font fingerprints, without embedding local font files. Weights use installed faces or the nearest available weight; italic can use a synthetic slant.",
                );
            },
        );
        if before != self.art.text.source || new_family {
            self.reshape_text();
        }
        if let Some(draft) = &self.art.text.draft {
            if let Some(error) = &draft.error {
                design::hint(ui, error);
            }
            if let Some(prepared) = &draft.prepared {
                ui.label(format!(
                    "{:.1} × {:.1} px · {} glyphs",
                    prepared.object.layout_size[0],
                    prepared.object.layout_size[1],
                    prepared.object.glyph_count
                ));
                if prepared.object.missing_glyphs > 0 {
                    design::hint(
                        ui,
                        &format!(
                            "{} missing or unsupported glyphs. Review the preview or choose another font.",
                            prepared.object.missing_glyphs
                        ),
                    );
                }
                for warning in &prepared.object.warnings {
                    design::hint(ui, warning);
                }
            }
            if self.art.text.composing {
                design::hint(
                    ui,
                    "Input method composition in progress. Commit the candidate before Finish.",
                );
            }
        } else {
            let name = self
                .drawing_destination()
                .ok()
                .and_then(|(id, _)| self.document.root.find(id))
                .map_or("Choose an exposed destination group", |n| n.name.as_str())
                .to_owned();
            let mut groups = Vec::new();
            self.document.root.visit(0, &mut |n, depth| {
                if matches!(n.content, Content::Group { .. })
                    && !self.document.artwork.drawings.contains_key(&n.id)
                {
                    groups.push((n.id, depth, n.name.clone()));
                }
            });
            egui::ComboBox::from_id_salt("text-destination")
                .selected_text(name)
                .width(ui.available_width().min(280.))
                .show_ui(ui, |ui| {
                    for (id, depth, name) in groups {
                        if ui
                            .selectable_label(
                                self.art.target == Some(id),
                                format!("{}{}", "  ".repeat(depth), name),
                            )
                            .clicked()
                        {
                            self.art.target = Some(id);
                            self.art.drawing = None;
                        }
                    }
                });
            if !self.setup && ui.button("Switch to Setup").clicked() {
                self.setup = true;
            }
            design::hint(
                ui,
                "Click the canvas to place text, then type. Finish applies the preview.",
            );
        }
    }
}
