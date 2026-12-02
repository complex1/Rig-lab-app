use super::*;
use art_ui::DrawMode;

fn add_text(
    d: &mut Document,
    engine: &mut crate::text_engine::TextEngine,
    source: TextSource,
    at: [f64; 2],
    color: [f32; 4],
) -> Result<Id> {
    let parent = d.root.id;
    let text = engine.shape(&source)?;
    History::default().execute(
        d,
        "Fixture text",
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
fn fixture(engine: &mut crate::text_engine::TextEngine) -> Result<(Document, Id)> {
    let mut d = Document::new("Type Studio", 960, 640)?;
    d.animation.shot.end = 48;
    let title = add_text(
        &mut d,
        engine,
        TextSource {
            text: "Type in motion".into(),
            size: 76.,
            ..Default::default()
        },
        [62., 45.],
        [0.09, 0.29, 0.28, 1.],
    )?;
    add_text(
        &mut d,
        engine,
        TextSource {
            text: "EDITABLE TEXT  /  RIG LAB".into(),
            family: "Hack".into(),
            weight: 400,
            size: 18.,
            letter_spacing: 1.5,
            ..Default::default()
        },
        [66., 147.],
        [0.37, 0.43, 0.47, 1.],
    )?;
    add_text(
        &mut d,
        engine,
        TextSource {
            text: "Draw it. Rig it.\nBring your story\nto life.".into(),
            size: 48.,
            line_height: 1.2,
            wrap_width: Some(445.),
            ..Default::default()
        },
        [64., 235.],
        [0.91, 0.39, 0.22, 1.],
    )?;
    add_text(
        &mut d,
        engine,
        TextSource {
            text: "Café · Καλημέρα\nПривет · 日本語\nمرحبا · नमस्ते".into(),
            size: 28.,
            line_height: 1.65,
            wrap_width: Some(310.),
            ..Default::default()
        },
        [570., 242.],
        [0.13, 0.35, 0.32, 1.],
    )?;
    add_text(
        &mut d,
        engine,
        TextSource {
            text: "Text stays editable.\nConvert only when you need points.".into(),
            size: 23.,
            line_height: 1.5,
            ..Default::default()
        },
        [66., 515.],
        [0.37, 0.43, 0.47, 1.],
    )?;
    d.validate()?;
    Ok((d, title))
}
fn reset(lab: &mut Lab, d: &Document, selected: Id) {
    lab.document = d.clone();
    lab.history = History::default();
    lab.art = Default::default();
    lab.art.target = Some(d.root.id);
    lab.art.mode = DrawMode::Text;
    lab.art.tab = 4;
    lab.selected = Some(selected);
    lab.selected_point = None;
    lab.setup = true;
    lab.frame = 0.;
    lab.playing = false;
    lab.tool = Tool::Drawing;
    lab.workspace.prefs.workspace = Workspace::Draw;
    lab.workspace.prefs.page = workspace::Page::Drawing;
    lab.workspace_flags();
    lab.tool = Tool::Drawing;
}
fn tick(
    lab: &mut Lab,
    ctx: &egui::Context,
    time: &mut f64,
    events: Vec<egui::Event>,
    inspector: bool,
) {
    *time += 0.03;
    let mut output = ctx.run_ui(
        egui::RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, Vec2::new(800., 1000.))),
            time: Some(*time),
            events,
            ..Default::default()
        },
        |root| {
            lab.shortcuts(root.ctx());
            egui::CentralPanel::default().show(root, |ui| {
                if inspector {
                    ui.set_max_width(420.);
                    lab.text_panel(ui);
                } else {
                    let r = ui.allocate_rect(
                        Rect::from_min_size(Pos2::ZERO, Vec2::new(800., 640.)),
                        Sense::click_and_drag(),
                    );
                    lab.drawing_input(ui, &r, |p| Point::new(p.x as f64, p.y as f64));
                }
            });
        },
    );
    output.textures_delta.clear();
}
fn click(lab: &mut Lab, ctx: &egui::Context, time: &mut f64, at: Pos2, inspector: bool) {
    tick(lab, ctx, time, vec![], inspector);
    for pressed in [true, false] {
        tick(
            lab,
            ctx,
            time,
            vec![
                egui::Event::PointerMoved(at),
                egui::Event::PointerButton {
                    pos: at,
                    button: egui::PointerButton::Primary,
                    pressed,
                    modifiers: Default::default(),
                },
            ],
            inspector,
        );
    }
}
fn key(key: egui::Key) -> egui::Event {
    egui::Event::Key {
        key,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers: Default::default(),
    }
}
fn image(d: &Document) -> Result<Vec<u8>> {
    let mut options = crate::sequence::ExportOptions::for_document(d);
    options.width = 240;
    options.height = 160;
    let ops = crate::sequence::operations(d, 0, &options)?;
    Ok(render::cpu(&ops, 240, 160, options.view(d))?
        .data_as_u8_slice()
        .to_vec())
}
impl Lab {
    pub(crate) fn configure_text_preview(&mut self) -> Result<()> {
        ensure!(
            self.smoke_path.is_some(),
            "Text preview requires smoke-test"
        );
        self.setup = true;
        self.choose_tool(Tool::Drawing);
        self.art.tab = 4;
        let id = self
            .selected
            .filter(|id| self.document.artwork.texts.contains_key(id))
            .or_else(|| self.document.artwork.texts.keys().next().copied())
            .context("Open a project with editable text")?;
        ensure!(self.begin_text_edit(id), "{}", self.message);
        self.art.text.source.text.push('!');
        self.reshape_text();
        Ok(())
    }
    pub(crate) fn audit_text(&mut self) -> Result<serde_json::Value> {
        let original = (
            self.document.clone(),
            std::mem::take(&mut self.history),
            std::mem::take(&mut self.art),
            std::mem::take(&mut self.points_ui),
            self.selected,
            self.selected_point,
            self.setup,
            self.frame,
            self.playing,
            self.tool,
            self.workspace.prefs.clone(),
            self.message.clone(),
            self.file.clone(),
            self.saved_fingerprint.clone(),
            std::mem::replace(&mut self.tabs, vec![None]),
            self.active_tab,
        );
        let result = (|| -> Result<serde_json::Value> {
            let (source, title) = fixture(&mut self.text_engine)?;
            let package = self
                .smoke_path
                .as_ref()
                .context("Text audit requires smoke-test")?
                .with_extension("text.riglab");
            ensure!(!package.exists(), "Use a new owned text audit path");
            project_io::save(&package, &source)?;
            let source_bytes = std::fs::read(&package)?;
            let mut cases = Vec::new();
            let mut pass = |name: &str| cases.push(serde_json::json!({"case":name,"passed":true}));
            let ctx = egui::Context::default();
            let mut time = 0.;
            reset(self, &source, title);
            self.art.text.source.text = "Canvas text".into();
            click(self, &ctx, &mut time, Pos2::new(90., 190.), false);
            ensure!(
                self.art.text.draft.is_some()
                    && self.document == source
                    && self.history.undo_len() == 0,
                "Text placement authored early"
            );
            pass("canvas-click-places-only-a-pending-text-preview");
            let preview = self
                .text_preview_document()
                .context("Text preview missing")?;
            ensure!(
                preview.artwork.texts.len() == source.artwork.texts.len() + 1
                    && image(&preview)? != image(&source)?,
                "Text preview does not render"
            );
            pass("text-preview-renders-as-real-vector-glyphs");
            let pending = package.with_extension("text.pending.riglab");
            project_io::save(&pending, &self.document)?;
            ensure!(
                project_io::load(&pending)?.document == source
                    && image(&self.document)? == image(&source)?,
                "Text draft leaked to persistence/export"
            );
            pass("pending-text-is-excluded-from-save-and-export");
            ensure!(self.finish_text(), "{}", self.message);
            let node = self.selected.unwrap();
            let committed = self.document.clone();
            ensure!(
                self.history.undo_len() == 1
                    && self.document.artwork.texts[&node].source.text == "Canvas text",
                "Text creation did not commit once"
            );
            self.history.undo(&mut self.document)?;
            ensure!(
                self.document.root == source.root && self.document.artwork == source.artwork,
                "Text undo incomplete"
            );
            self.history.redo(&mut self.document)?;
            ensure!(self.document == committed, "Text redo changed identities");
            pass("finish-creates-editable-text-with-one-undo-and-exact-redo");

            reset(self, &source, title);
            ensure!(self.begin_text_edit(title), "{}", self.message);
            tick(self, &ctx, &mut time, vec![], true);
            tick(self, &ctx, &mut time, vec![], true);
            let at = self
                .art
                .text
                .editor_rect
                .context("Text editor not rendered")?
                .center();
            click(self, &ctx, &mut time, at, true);
            tick(
                self,
                &ctx,
                &mut time,
                vec![egui::Event::Text("Café Ω".into())],
                true,
            );
            ensure!(
                self.art.text.source.text.contains("Café Ω") && self.document == source,
                "Unicode typing changed committed source or missed the editor"
            );
            pass("unicode-typing-edits-the-preview-through-the-real-text-field");
            tick(self, &ctx, &mut time, vec![key(egui::Key::Enter)], true);
            ensure!(
                self.art.text.source.text.contains('\n')
                    && self.art.text.draft.is_some()
                    && self.document == source,
                "Enter committed instead of adding a line"
            );
            pass("enter-in-focused-text-field-inserts-a-line-without-committing");
            tick(
                self,
                &ctx,
                &mut time,
                vec![egui::Event::Ime(egui::ImeEvent::Preedit {
                    text: "かな".into(),
                    active_range_chars: Some(0..2),
                })],
                true,
            );
            ensure!(
                self.art.text.composing && !self.finish_text() && self.document == source,
                "IME preedit committed early"
            );
            pass("ime-preedit-blocks-finish-and-keeps-authored-text-unchanged");
            tick(
                self,
                &ctx,
                &mut time,
                vec![egui::Event::Ime(egui::ImeEvent::Commit("日本語".into()))],
                true,
            );
            ensure!(
                !self.art.text.composing && self.art.text.source.text.contains("日本語"),
                "IME commit lost its Unicode candidate"
            );
            pass("ime-commit-keeps-the-complete-unicode-candidate");
            tick(self, &ctx, &mut time, vec![key(egui::Key::Backspace)], true);
            ensure!(
                self.document == source && self.art.text.draft.is_some(),
                "Backspace removed text layer or discarded draft"
            );
            pass("backspace-in-text-field-edits-content-and-preserves-the-layer");
            tick(self, &ctx, &mut time, vec![key(egui::Key::Escape)], true);
            ensure!(
                self.art.text.draft.is_none()
                    && self.document == source
                    && self.history.undo_len() == 0,
                "Escape failed to cancel text"
            );
            pass("escape-in-focused-text-field-cancels-without-history");

            reset(self, &source, title);
            ensure!(self.begin_text_edit(title), "{}", self.message);
            tick(self, &ctx, &mut time, vec![], true);
            let at = self.art.text.editor_rect.unwrap().center();
            click(self, &ctx, &mut time, at, true);
            let before_composition = self.art.text.source.text.clone();
            tick(
                self,
                &ctx,
                &mut time,
                vec![egui::Event::Ime(egui::ImeEvent::Preedit {
                    text: "かな".into(),
                    active_range_chars: Some(0..2),
                })],
                true,
            );
            click(self, &ctx, &mut time, Pos2::new(700., 900.), true);
            ensure!(
                !self.art.text.composing
                    && self.art.text.source.text == before_composition
                    && self.finish_text()
                    && self.history.undo_len() == 0,
                "Losing focus retained or committed unconfirmed IME text"
            );
            pass("leaving-text-field-cancels-unconfirmed-ime-candidate");

            reset(self, &source, title);
            ensure!(self.begin_text_edit(title), "{}", self.message);
            self.art.text.source.text = "A new headline".into();
            self.art.text.source.wrap_width = Some(350.);
            self.art.text.source.align = TextAlign::Center;
            self.reshape_text();
            ensure!(self.finish_text(), "{}", self.message);
            ensure!(
                self.document.root.find(title) == source.root.find(title)
                    && self.history.undo_len() == 1
                    && self.document.artwork.texts[&title].source.align == TextAlign::Center,
                "Text layout changed layer identity or placement"
            );
            let edited = self.document.clone();
            self.history.undo(&mut self.document)?;
            ensure!(
                self.document.artwork == source.artwork
                    && self.document.geometries == source.geometries,
                "Text update undo incomplete"
            );
            self.history.redo(&mut self.document)?;
            ensure!(
                self.document == edited,
                "Text update redo changed cache identities"
            );
            pass("text-and-layout-update-preserves-layer-identity-with-exact-undo-redo");
            let glyphs = self.document.geometries.clone();
            let bytes = image(&self.document)?;
            self.history.execute(
                &mut self.document,
                "Outlines",
                TextEdit::ConvertToOutlines { node: title }.into(),
            )?;
            ensure!(
                !self.document.artwork.texts.contains_key(&title)
                    && self.document.geometries == glyphs
                    && image(&self.document)? == bytes,
                "Outline conversion changed appearance"
            );
            self.history.undo(&mut self.document)?;
            ensure!(
                self.document.artwork.texts.contains_key(&title),
                "Conversion undo lost text source"
            );
            pass("outline-conversion-preserves-appearance-and-undo-restores-text");
            reset(self, &source, title);
            self.selected_point = Some((
                title,
                *node_geometry(&source, title)?.points.keys().next().unwrap(),
            ));
            ensure!(
                crate::drawing::point_problem(&self.document, title).is_some()
                    && !self.apply_topology(TopologyOp::Delete {
                        point: self.selected_point.unwrap().1
                    }),
                "Editable glyph cache allowed point editing"
            );
            ensure!(self.document == source, "Protected text changed");
            pass("point-tools-require-explicit-outline-conversion");
            ensure!(
                self.begin_text_edit(title) && self.finish_text() && self.history.undo_len() == 0,
                "Unchanged text added history"
            );
            pass("unchanged-text-finish-is-a-no-op");
            self.document.root.find_mut(title).unwrap().locked = true;
            ensure!(
                !self.begin_text_edit(title) && self.art.text.draft.is_none(),
                "Locked text opened an editable draft"
            );
            pass("locked-text-rejects-editing-with-a-reason");
            reset(self, &source, title);
            ensure!(self.begin_text_edit(title), "{}", self.message);
            self.art.text.source.text.push('!');
            self.reshape_text();
            self.document.root.find_mut(title).unwrap().name.push('!');
            let stale = self.document.clone();
            ensure!(
                !self.finish_text() && self.art.text.draft.is_some() && self.document == stale,
                "Stale text draft committed"
            );
            pass("changed-source-retains-preview-and-rejects-finish");

            let mut unavailable = source.clone();
            let record = unavailable.artwork.texts.get_mut(&title).unwrap();
            record.source.family = "Rig Lab missing font".into();
            for font in &mut record.fonts {
                font.family = "Rig Lab missing font".into();
            }
            unavailable.validate()?;
            ensure!(
                image(&unavailable)? == image(&source)?,
                "Missing font changed cached output"
            );
            reset(self, &unavailable, title);
            ensure!(
                !self
                    .text_engine
                    .unavailable_fonts(&unavailable.artwork.texts[&title])
                    .is_empty(),
                "Missing fonts were not reported"
            );
            ensure!(self.begin_text_edit(title), "{}", self.message);
            self.art.text.source.text.push('!');
            self.reshape_text();
            ensure!(
                !self.finish_text()
                    && self.document == unavailable
                    && self.art.text.draft.as_ref().unwrap().error.is_some(),
                "Missing fonts silently reshaped"
            );
            pass("missing-fonts-preserve-output-and-block-silent-substitution");
            self.art.text.source.family = "Ubuntu".into();
            self.art.text.draft.as_mut().unwrap().replace_fonts = true;
            self.reshape_text();
            ensure!(self.finish_text(), "{}", self.message);
            ensure!(
                self.document.artwork.texts[&title].source.family == "Ubuntu"
                    && self.history.undo_len() == 1,
                "Font replacement failed"
            );
            self.history.undo(&mut self.document)?;
            ensure!(
                self.document.artwork == unavailable.artwork
                    && self.document.geometries == unavailable.geometries,
                "Font replacement undo lost original cache"
            );
            pass("explicit-font-replacement-is-one-reversible-edit");

            reset(self, &source, title);
            ensure!(self.begin_text_edit(title), "{}", self.message);
            self.art.text.source.text.push('!');
            self.reshape_text();
            self.tabs = vec![None];
            self.active_tab = 0;
            tick(self, &ctx, &mut time, vec![], true);
            tick(self, &ctx, &mut time, vec![], true);
            let mut other = Document::new("Other text tab", 320, 240)?;
            let other_text = add_text(
                &mut other,
                &mut self.text_engine,
                TextSource {
                    text: "Other font".into(),
                    family: "Hack".into(),
                    weight: 400,
                    ..Default::default()
                },
                [10., 10.],
                [0., 0., 0., 1.],
            )?;
            self.open_import_snapshot(other)?;
            ensure!(
                self.art.text.draft.is_none(),
                "Text preview leaked to another project"
            );
            self.setup = true;
            ensure!(self.begin_text_edit(other_text), "{}", self.message);
            tick(self, &ctx, &mut time, vec![], true);
            tick(self, &ctx, &mut time, vec![], true);
            self.activate_tab(0)?;
            tick(self, &ctx, &mut time, vec![], true);
            tick(self, &ctx, &mut time, vec![], true);
            let expected_font = self
                .art
                .text
                .draft
                .as_ref()
                .unwrap()
                .prepared
                .as_ref()
                .unwrap()
                .object
                .fonts[0]
                .fingerprint
                .clone();
            let actual_font = ctx.fonts(|fonts| {
                let definitions = fonts.definitions();
                let family = egui::FontFamily::Name("Rig Lab text input".into());
                let name = &definitions.families[&family][0];
                asset_hash(definitions.font_data[name].font.as_ref().as_ref())
            });
            ensure!(
                actual_font == expected_font,
                "Text input kept another project's font"
            );
            pass("text-input-font-family-refreshes-after-project-tab-return");
            ensure!(
                self.art.text.draft.is_some()
                    && self.art.text.source.text.ends_with('!')
                    && self.finish_text(),
                "Text draft did not survive tabs"
            );
            pass("pending-text-settings-follow-project-tabs");

            reset(self, &source, title);
            self.tabs = vec![None];
            self.active_tab = 0;
            ensure!(self.begin_text_edit(title), "{}", self.message);
            tick(self, &ctx, &mut time, vec![], true);
            let at = self.art.text.editor_rect.unwrap().center();
            click(self, &ctx, &mut time, at, true);
            let before = self.art.text.source.text.clone();
            tick(
                self,
                &ctx,
                &mut time,
                vec![egui::Event::Ime(egui::ImeEvent::Preedit {
                    text: "かな".into(),
                    active_range_chars: Some(0..2),
                })],
                true,
            );
            ensure!(self.art.text.composing, "IME tab fixture did not compose");
            self.open_import_snapshot(Document::new("Composition tab", 320, 240)?)?;
            self.activate_tab(0)?;
            ensure!(
                !self.art.text.composing
                    && self.art.text.source.text == before
                    && self.finish_text()
                    && self.history.undo_len() == 0,
                "Tab change retained an unconfirmed IME candidate"
            );
            pass("tab-switch-cancels-unconfirmed-ime-and-retains-the-text-draft");
            reset(self, &source, title);
            self.setup = false;
            ensure!(
                !self.begin_text_edit(title) && !self.start_text([10., 10.]),
                "Animate mode reshaped rest text"
            );
            pass("text-authoring-requires-setup-mode");

            reset(self, &source, title);
            self.history.execute(
                &mut self.document,
                "Copy",
                Edit::DuplicateLayer {
                    node: title,
                    linked_geometry: true,
                },
            )?;
            let copy = self
                .document
                .root
                .children()?
                .iter()
                .find(|n| {
                    !source.artwork.texts.contains_key(&n.id)
                        && self.document.artwork.texts.contains_key(&n.id)
                })
                .context("Text copy missing")?
                .id;
            ensure!(
                node_geometry(&self.document, title)?.id != node_geometry(&self.document, copy)?.id
                    && self.document.artwork.texts[&copy] == source.artwork.texts[&title],
                "Text duplication shares a generated cache"
            );
            pass("text-duplication-copies-editable-source-with-independent-outlines");
            let frame = self.document.evaluate_frame(FrameTime::frame(0))?;
            let path = self.document.world_transform(title)?
                * node_geometry(&self.document, title)?.path()?;
            let b = path.bounding_box();
            let mut hit = false;
            for y in 0..20 {
                for x in 0..100 {
                    let p = Point::new(
                        b.x0 + b.width() * x as f64 / 100.,
                        b.y0 + b.height() * y as f64 / 20.,
                    );
                    if crate::picking::hit_scene(&self.document, &frame, p, 1., true)? == Some(copy)
                    {
                        hit = true;
                        break;
                    }
                }
                if hit {
                    break;
                }
            }
            ensure!(hit, "Glyph geometry cannot be picked on canvas");
            pass("canvas-picking-follows-visible-glyph-outlines");
            for width in [280., 340., 440.] {
                let form_ctx = egui::Context::default();
                let before = self.document.clone();
                let undo = self.history.undo_len();
                for _ in 0..2 {
                    let mut output = form_ctx.run_ui(
                        egui::RawInput {
                            screen_rect: Some(Rect::from_min_size(
                                Pos2::ZERO,
                                Vec2::new(width, 1200.),
                            )),
                            ..Default::default()
                        },
                        |root| {
                            egui::CentralPanel::default().show(root, |ui| {
                                self.text_panel(ui);
                            });
                        },
                    );
                    output.textures_delta.clear();
                }
                ensure!(
                    self.document == before && self.history.undo_len() == undo,
                    "Text form authored edits during layout"
                );
            }
            pass("compact-text-forms-remain-read-only-at-three-widths");

            reset(self, &source, title);
            let recovered = package.with_extension("text.roundtrip.riglab");
            project_io::save(&recovered, &self.document)?;
            ensure!(
                project_io::load(&recovered)?.document == source,
                "Text package roundtrip changed metadata or glyphs"
            );
            pass("schema14-roundtrip-keeps-text-source-font-identities-and-outline-cache");
            let mut sans_system = crate::text_engine::TextEngine::new(false);
            ensure!(
                source
                    .artwork
                    .texts
                    .values()
                    .any(|t| !sans_system.unavailable_fonts(t).is_empty())
                    && image(&source)? == image(&self.document)?,
                "Portable cached text depends on system font availability"
            );
            pass("stored-complex-script-glyphs-render-without-their-system-fonts");
            for (frame, position) in [(0, [0., 0.]), (2, [24., 0.])] {
                self.history.execute(
                    &mut self.document,
                    "Text motion",
                    Edit::SetAnimationKey {
                        target: Channel::LayerPosition(title),
                        frame,
                        value: AnimValue::Vector(position),
                        interpolation: Interpolation::Linear,
                    },
                )?;
            }
            let frames = package.with_extension("text.frames");
            let mut options = crate::sequence::ExportOptions::for_document(&self.document);
            options.start = 0;
            options.end = 3;
            options.width = 240;
            options.height = 160;
            crate::sequence::export(
                &self.document,
                &frames,
                &options,
                &std::sync::atomic::AtomicBool::new(false),
                |_, _| {},
            )?;
            let mut distinct = std::collections::BTreeSet::new();
            for frame in 0..3 {
                let ops = crate::sequence::operations(&self.document, frame, &options)?;
                let cpu = render::cpu(&ops, 240, 160, options.view(&self.document))?;
                let encoded = crate::color_io::encode(cpu, options.color)?;
                ensure!(
                    std::fs::read(frames.join(format!("frame_{frame:06}.png")))? == encoded,
                    "Text CPU export differs from preview"
                );
                distinct.insert(encoded);
            }
            ensure!(
                distinct.len() == 3,
                "Text layer animation did not affect frames"
            );
            pass("three-animated-cpu-text-exports-match-preview-bytes");
            let ops = crate::sequence::operations(&self.document, 1, &options)?;
            let cpu = render::cpu(&ops, 240, 160, options.view(&self.document))?;
            let mut gpu = render::Gpu::new(
                self.state.device.clone(),
                self.state.queue.clone(),
                240,
                160,
            );
            gpu.render(&ops, options.view(&self.document))?;
            let pixels = gpu.readback()?;
            let error = cpu
                .data_as_u8_slice()
                .iter()
                .zip(pixels.data_as_u8_slice())
                .map(|(a, b)| a.abs_diff(*b) as f64)
                .sum::<f64>()
                / (240. * 160. * 4.);
            ensure!(error < 2., "Text CPU/GPU mean error {error} exceeds 2");
            pass("cpu-and-gpu-use-the-same-cached-glyph-display-list");
            ensure!(
                std::fs::read(&package)? == source_bytes,
                "Text practice source was overwritten"
            );
            pass("practice-source-remains-unchanged");
            Ok(
                serde_json::json!({"version":env!("CARGO_PKG_VERSION"),"schema":17,"cases":cases,"practice_project":package,"source_file_unchanged":true,"synthetic_pointer_keyboard_and_ime":true,"physical_ime_tested":false,"cpu_export_frames":3,"animated_export_frames_distinct":distinct.len(),"gpu_mean_byte_error":error}),
            )
        })();
        (
            self.document,
            self.history,
            self.art,
            self.points_ui,
            self.selected,
            self.selected_point,
            self.setup,
            self.frame,
            self.playing,
            self.tool,
            self.workspace.prefs,
            self.message,
            self.file,
            self.saved_fingerprint,
            self.tabs,
            self.active_tab,
        ) = original;
        self.refresh_pose();
        result
    }
}
