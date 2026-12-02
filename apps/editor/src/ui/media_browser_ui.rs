use super::*;
use crate::media_catalog::{self, Peaks};
use crate::media_jobs;
use std::collections::BTreeMap;

pub(super) enum Payload {
    Artwork(Box<Document>),
    Audio {
        name: String,
        bytes: Vec<u8>,
        peaks: Peaks,
        original: Asset,
        format: String,
        adapter: String,
    },
}
pub(super) struct Prepared {
    pub owner: String,
    pub label: String,
    pub path: Option<PathBuf>,
    pub start: u32,
    pub payload: Payload,
    image: Option<egui::ColorImage>,
    texture: Option<egui::TextureHandle>,
}
#[derive(Default)]
pub(super) struct BrowserUi {
    pub collection: usize,
    pub search: String,
    pub page: usize,
    pub selected: Option<Id>,
    pub ready: Option<Prepared>,
    worker: Option<Receiver<Result<Prepared>>>,
    cancellation: Option<super::media_expansion_ui::Cancel>,
    pub status: String,
    pub error: Option<String>,
    pub library_error: Option<String>,
    textures: BTreeMap<String, egui::TextureHandle>,
    failures: BTreeMap<String, String>,
    thumbnail: Option<(String, Receiver<Result<egui::ColorImage>>)>,
    pub peaks: BTreeMap<String, Peaks>,
    pub clip_view: bool,
    pub audio_search: String,
    pub audio_page: usize,
}
pub(super) fn prepare(path: &Path, owner: String, start: u32) -> Result<Prepared> {
    prepare_cancel(path, owner, start, &Default::default())
}
fn prepare_cancel(
    path: &Path,
    owner: String,
    start: u32,
    cancel: &std::sync::atomic::AtomicBool,
) -> Result<Prepared> {
    let label = path
        .file_name()
        .unwrap_or_default()
        .to_string_lossy()
        .into_owned();
    if crate::audio_import::supported(path) {
        let a = crate::audio_import::decode(path, cancel)?;
        let peaks = Peaks::new(&a.bytes)?;
        Ok(Prepared {
            owner,
            label: label.clone(),
            path: Some(path.into()),
            start,
            payload: Payload::Audio {
                name: a.name,
                bytes: a.bytes,
                original: a.original,
                format: a.format,
                adapter: a.adapter,
                peaks,
            },
            image: None,
            texture: None,
        })
    } else {
        let source = if path
            .extension()
            .is_some_and(|e| e.eq_ignore_ascii_case("svg"))
        {
            ensure!(
                std::fs::metadata(path)?.len() <= 32 * 1024 * 1024,
                "SVG exceeds its import limit"
            );
            import::parse(&std::fs::read_to_string(path)?, &label)?
        } else if path
            .extension()
            .is_some_and(|e| e.eq_ignore_ascii_case("riglab"))
        {
            project_io::load(path)?.document
        } else {
            media_jobs::open_media(path)?
        };
        prepared_artwork(source, owner, label, Some(path.into()), start)
    }
}
pub(super) fn prepared_artwork(
    source: Document,
    owner: String,
    label: String,
    path: Option<PathBuf>,
    start: u32,
) -> Result<Prepared> {
    source.validate()?;
    ensure!(
        source.tracking.videos.is_empty(),
        "Video references stay in projects. Import footage through Scene → Tracking."
    );
    let image = media_catalog::thumbnail(&source)?;
    Ok(Prepared {
        owner,
        label,
        path,
        start,
        payload: Payload::Artwork(Box::new(source)),
        image: Some(image),
        texture: None,
    })
}
pub(super) fn checker(painter: &egui::Painter, rect: Rect) {
    painter.rect_filled(rect, 3., design::BACKGROUND);
    let cell = 8.;
    for y in 0..(rect.height() / cell).ceil() as usize {
        for x in 0..(rect.width() / cell).ceil() as usize {
            if (x + y) % 2 == 0 {
                painter.rect_filled(
                    Rect::from_min_size(
                        rect.min + Vec2::new(x as f32 * cell, y as f32 * cell),
                        Vec2::splat(cell),
                    )
                    .intersect(rect),
                    0.,
                    design::RAISED,
                );
            }
        }
    }
}
pub(super) fn waveform(painter: &egui::Painter, rect: Rect, values: &[f32], color: Color32) {
    painter.rect_filled(rect, 3., design::BACKGROUND);
    let count = values.len().clamp(1, 256);
    for i in 0..count {
        let a = i * values.len() / count;
        let b = ((i + 1) * values.len() / count).max(a);
        let value = values[a..b].iter().copied().fold(0_f32, f32::max);
        let x = rect.left() + (i as f32 + 0.5) / count as f32 * rect.width();
        let half = (value * rect.height() * 0.45).max(0.5);
        painter.line_segment(
            [
                Pos2::new(x, rect.center().y - half),
                Pos2::new(x, rect.center().y + half),
            ],
            Stroke::new(1.4, color),
        );
    }
}
impl BrowserUi {
    pub(super) fn with_library_error(library_error: Option<String>) -> Self {
        Self {
            library_error,
            ..Default::default()
        }
    }
    pub(super) fn is_busy(&self) -> bool {
        self.worker.is_some() || self.thumbnail.is_some()
    }
    fn poll(&mut self, ctx: &egui::Context, owner: &str) {
        if let Some(receiver) = &self.worker {
            match receiver.try_recv() {
                Ok(Ok(ready)) => {
                    self.worker = None;
                    if ready.owner == owner {
                        self.ready = Some(ready);
                        self.status = "Ready to review · not imported".into();
                    }
                    ctx.request_repaint();
                }
                Ok(Err(error)) => {
                    self.worker = None;
                    self.status = "Source could not be prepared · project unchanged".into();
                    self.error = Some(format!("{error:#}"));
                    ctx.request_repaint();
                }
                Err(mpsc::TryRecvError::Disconnected) => {
                    self.worker = None;
                    self.error = Some("Media preparation stopped. Choose the file again.".into());
                }
                Err(mpsc::TryRecvError::Empty) => {
                    ctx.request_repaint_after(Duration::from_millis(40))
                }
            }
        }
        if let Some((key, receiver)) = &self.thumbnail {
            match receiver.try_recv() {
                Ok(result) => {
                    let key = key.clone();
                    self.thumbnail = None;
                    match result {
                        Ok(image) => {
                            if self.textures.len() >= 32
                                && let Some(old) = self.textures.keys().next().cloned()
                            {
                                self.textures.remove(&old);
                            }
                            self.textures.insert(
                                key.clone(),
                                ctx.load_texture(key, image, egui::TextureOptions::LINEAR),
                            );
                        }
                        Err(error) => {
                            if self.failures.len() >= 64 {
                                self.failures.clear();
                            }
                            self.failures.insert(key, error.to_string());
                        }
                    }
                    ctx.request_repaint();
                }
                Err(mpsc::TryRecvError::Disconnected) => {
                    self.thumbnail = None;
                }
                Err(mpsc::TryRecvError::Empty) => {
                    ctx.request_repaint_after(Duration::from_millis(40))
                }
            }
        }
    }
    fn request_thumbnail(
        &mut self,
        key: &str,
        create: impl FnOnce() -> Result<Document> + Send + 'static,
    ) {
        if self.textures.contains_key(key)
            || self.failures.contains_key(key)
            || self.thumbnail.is_some()
        {
            return;
        }
        let (send, receive) = mpsc::channel();
        std::thread::spawn(move || {
            let _ = send.send(create().and_then(|d| media_catalog::thumbnail(&d)));
        });
        self.thumbnail = Some((key.into(), receive));
    }
    fn card(
        &self,
        ui: &mut egui::Ui,
        key: &str,
        title: &str,
        detail: &str,
        selected: bool,
    ) -> bool {
        let response = egui::Frame::new()
            .fill(if selected {
                Color32::from_rgb(39, 73, 71)
            } else {
                design::PANEL
            })
            .stroke(Stroke::new(1., design::BORDER))
            .corner_radius(4)
            .inner_margin(8)
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    let (rect, _) = ui.allocate_exact_size(Vec2::new(72., 54.), Sense::hover());
                    checker(ui.painter(), rect);
                    if let Some(texture) = self.textures.get(key) {
                        ui.painter().image(
                            texture.id(),
                            rect,
                            Rect::from_min_max(Pos2::ZERO, Pos2::new(1., 1.)),
                            Color32::WHITE,
                        );
                    } else {
                        design::paint_icon(
                            ui.painter(),
                            rect.shrink(12.),
                            design::Icon::Image,
                            design::SUBTLE,
                        );
                    }
                    ui.vertical(|ui| {
                        ui.add(egui::Label::new(RichText::new(title).strong()).truncate())
                            .on_hover_text(title);
                        design::summary(ui, detail);
                        if self.failures.contains_key(key) {
                            ui.label(
                                RichText::new("Preview unavailable")
                                    .small()
                                    .color(design::ERROR),
                            );
                        }
                    });
                });
            })
            .response;
        let response = ui
            .interact(response.rect, ui.make_persistent_id(key), Sense::click())
            .on_hover_text(
                self.failures
                    .get(key)
                    .map_or("Click to inspect", String::as_str),
            );
        response.widget_info(|| {
            egui::WidgetInfo::labeled(egui::Role::Button, true, format!("Inspect {title}"))
        });
        response.clicked()
    }
}
impl Lab {
    pub(super) fn poll_asset_browser(&mut self, ctx: &egui::Context) {
        self.media_ui.browser.poll(ctx, &self.document.document_id);
    }
    pub(crate) fn configure_media_preview(
        &mut self,
        path: Option<&Path>,
        collection: Option<&str>,
    ) -> Result<()> {
        if let Some(collection) = collection {
            self.media_ui.browser.collection = match collection {
                "project" => 0,
                "starters" => 1,
                "library" => 2,
                _ => anyhow::bail!("--asset-collection needs project, starters, or library"),
            };
        }
        if let Some(path) = path {
            let ready = prepare(path, self.document.document_id.clone(), self.frame as u32)?;
            let audio = matches!(ready.payload, Payload::Audio { .. });
            self.navigate(
                if audio {
                    workspace::Workspace::Animate
                } else {
                    workspace::Workspace::Draw
                },
                if audio {
                    workspace::Page::Audio
                } else {
                    workspace::Page::Assets
                },
                true,
            );
            self.media_ui.tab = if audio { 0 } else { 2 };
            self.media_ui.browser.ready = Some(ready);
        }
        Ok(())
    }
    pub(super) fn start_media_preview(&mut self, path: PathBuf) {
        let owner = self.document.document_id.clone();
        let frame = self.frame as u32;
        let (send, receive) = mpsc::channel();
        self.media_ui.browser.ready = None;
        self.media_ui.browser.error = None;
        self.media_ui.browser.status = format!(
            "Reading {}…",
            path.file_name().unwrap_or_default().to_string_lossy()
        );
        let cancel = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
        let flag = cancel.clone();
        let handle = std::thread::spawn(move || {
            let _ = send.send(prepare_cancel(&path, owner, frame, &flag));
        });
        self.media_ui.browser.cancellation =
            Some(super::media_expansion_ui::Cancel(cancel, Some(handle)));
        self.media_ui.browser.worker = Some(receive);
    }
    pub(super) fn cancel_media_preview(&mut self) {
        self.media_ui.browser.ready = None;
        self.media_ui.browser.worker = None;
        self.media_ui.browser.cancellation = None;
        self.media_ui.browser.error = None;
        self.media_ui.browser.status = "Import review cancelled · project unchanged".into();
    }
    pub(super) fn choose_media_file(&mut self, audio: bool) {
        let dialog = rfd::FileDialog::new();
        let dialog = if audio {
            dialog.add_filter(
                "Audio",
                &[
                    "wav", "wave", "aif", "aiff", "mp3", "m4a", "aac", "flac", "ogg", "opus", "caf",
                ],
            )
        } else {
            dialog.add_filter("Artwork", &["png", "psd", "riglab"])
        };
        if let Some(path) = dialog.pick_file() {
            self.start_media_preview(path);
        }
    }
    pub(super) fn apply_media_preview(&mut self, new_tab: bool) -> bool {
        let Some(ready) = self.media_ui.browser.ready.as_ref() else {
            return false;
        };
        if ready.owner != self.document.document_id {
            self.media_ui.browser.error =
                Some("This review belongs to another project. Choose the source again.".into());
            return false;
        }
        let label = ready.label.clone();
        let changed = match &ready.payload {
            Payload::Artwork(source) => {
                if new_tab {
                    let source = (**source).clone();
                    if let Err(error) = self.open_import_snapshot(source) {
                        self.media_ui.browser.error = Some(error.to_string());
                        return false;
                    }
                    true
                } else {
                    self.insert_library((**source).clone())
                }
            }
            Payload::Audio {
                name,
                bytes,
                original,
                format,
                adapter,
                ..
            } => {
                if new_tab {
                    return false;
                }
                let start = ready.start;
                let changed = self.media_edit(
                    "Import audio",
                    MediaEdit::ImportDecodedAudio {
                        name: name.clone(),
                        bytes: bytes.clone(),
                        original: original.clone(),
                        format: format.clone(),
                        adapter: adapter.clone(),
                        start,
                    },
                );
                if changed {
                    self.media_ui.selected_clip =
                        self.document.media.clips.keys().next_back().copied();
                    self.media_ui.browser.clip_view = true;
                }
                changed
            }
        };
        if changed {
            self.media_ui.browser.ready = None;
            self.media_ui.browser.error = None;
            self.media_ui.browser.status = format!("Imported {label} · embedded in this project");
            self.message = self.media_ui.browser.status.clone();
        } else {
            self.media_ui.browser.error = Some(self.message.clone());
        }
        changed
    }
    pub(super) fn import_review(&mut self, ui: &mut egui::Ui) {
        self.poll_asset_browser(ui.ctx());
        if self.media_ui.browser.worker.is_some() {
            ui.spinner();
            design::summary(ui, &self.media_ui.browser.status);
            if ui.button("Cancel loading").clicked() {
                self.media_ui.browser.worker = None;
                self.media_ui.browser.status = "Import cancelled · project unchanged".into();
            }
        }
        if let Some(error) = &self.media_ui.browser.error {
            design::hint(ui, error);
        }
        let Some(ready) = self.media_ui.browser.ready.as_mut() else {
            if !self.media_ui.browser.status.is_empty() && self.media_ui.browser.worker.is_none() {
                design::summary(ui, &self.media_ui.browser.status);
            }
            return;
        };
        design::section(ui, "Import review · not imported");
        ui.add(egui::Label::new(RichText::new(&ready.label).strong()).truncate())
            .on_hover_text(
                ready
                    .path
                    .as_ref()
                    .map_or_else(|| ready.label.clone(), |p| p.display().to_string()),
            );
        let is_art = matches!(ready.payload, Payload::Artwork(_));
        match &ready.payload {
            Payload::Artwork(doc) => {
                design::summary(ui, media_catalog::artwork_summary(doc));
                if ready.texture.is_none()
                    && let Some(image) = ready.image.take()
                {
                    ready.texture = Some(ui.ctx().load_texture(
                        "import-artwork-preview",
                        image,
                        egui::TextureOptions::LINEAR,
                    ));
                }
                if let Some(texture) = &ready.texture {
                    let width = ui.available_width().min(192.);
                    let (rect, _) =
                        ui.allocate_exact_size(Vec2::new(width, width * 0.75), Sense::hover());
                    checker(ui.painter(), rect);
                    ui.painter().image(
                        texture.id(),
                        rect,
                        Rect::from_min_max(Pos2::ZERO, Pos2::new(1., 1.)),
                        Color32::WHITE,
                    );
                }
                design::advanced(
                    ui,
                    "import-diagnostics",
                    "Source details",
                    "Artwork only · rigs, animation and audio are not inserted",
                    |ui| {
                        for diagnostic in &doc.diagnostics {
                            design::summary(ui, diagnostic);
                        }
                        design::summary(
                            ui,
                            "The preview is setup artwork at the source shot start. Original placements and drawing holds are retained.",
                        );
                    },
                );
            }
            Payload::Audio {
                bytes,
                peaks,
                format,
                adapter,
                original,
                ..
            } => {
                design::summary(
                    ui,
                    format!(
                        "PCM16 WAV · {} Hz · {} channels · {:.2} s · {}",
                        peaks.info.rate,
                        peaks.info.channels,
                        peaks.info.frames as f64 / peaks.info.rate as f64,
                        media_catalog::size(bytes.len())
                    ),
                );
                design::summary(
                    ui,
                    format!(
                        "Original {format} · {} · {adapter}",
                        media_catalog::size(original.bytes.len())
                    ),
                );
                let (rect, _) =
                    ui.allocate_exact_size(Vec2::new(ui.available_width(), 64.), Sense::hover());
                waveform(ui.painter(), rect, &peaks.values, design::TEAL);
                design::summary(
                    ui,
                    format!("Import at frame {} · full source embedded", ready.start),
                );
            }
        }
        let mut apply = false;
        let mut open = false;
        let mut cancel = false;
        ui.horizontal_wrapped(|ui| {
            apply = design::button(
                ui,
                design::Icon::Plus,
                if is_art {
                    "Insert artwork"
                } else {
                    "Import audio"
                },
                true,
            )
            .clicked();
            if is_art {
                open = ui.button("Open new tab").clicked();
            }
            cancel = ui.button("Cancel review").clicked();
        });
        if cancel {
            self.cancel_media_preview();
        } else if apply || open {
            self.apply_media_preview(open);
        }
        ui.separator();
    }
    pub(super) fn asset_browser_panel(&mut self, ui: &mut egui::Ui) {
        design::section(ui, "Assets");
        if design::button(ui, design::Icon::Open, "Preview artwork file", true).clicked() {
            self.choose_media_file(false);
        }
        self.import_review(ui);
        if let Some(layer) = self.selected {
            self.original_media_panel(ui, layer);
        }
        let previous = (
            self.media_ui.browser.collection,
            self.media_ui.browser.search.clone(),
        );
        ui.horizontal_wrapped(|ui| {
            for (index, label) in ["Project", "Starters", "Library"].into_iter().enumerate() {
                ui.selectable_value(&mut self.media_ui.browser.collection, index, label);
            }
        });
        ui.add(
            egui::TextEdit::singleline(&mut self.media_ui.browser.search)
                .hint_text("Find artwork…")
                .desired_width(ui.available_width()),
        );
        if previous
            != (
                self.media_ui.browser.collection,
                self.media_ui.browser.search.clone(),
            )
        {
            self.media_ui.browser.page = 0;
        }
        let search = self.media_ui.browser.search.to_lowercase();
        match self.media_ui.browser.collection {
            0 => {
                let nodes = self
                    .document
                    .root
                    .children()
                    .unwrap()
                    .iter()
                    .filter(|n| n.name.to_lowercase().contains(&search))
                    .cloned()
                    .collect::<Vec<_>>();
                design::summary(
                    ui,
                    format!(
                        "{} artwork items · {} embedded images",
                        nodes.len(),
                        self.document.assets.len()
                    ),
                );
                for node in nodes.iter().skip(self.media_ui.browser.page * 6).take(6) {
                    let key = format!(
                        "{}:{}:{}",
                        self.document.document_id,
                        self.history.revision(),
                        node.id
                    );
                    if self.media_ui.browser.thumbnail.is_none()
                        && !self.media_ui.browser.textures.contains_key(&key)
                        && !self.media_ui.browser.failures.contains_key(&key)
                    {
                        let source = self.document.clone();
                        let id = node.id;
                        self.media_ui
                            .browser
                            .request_thumbnail(&key, move || source.artwork_fragment(id));
                    }
                    let (geometries, assets) = node.references();
                    let detail = format!(
                        "{} curves · {} images · embedded",
                        geometries.len(),
                        assets.len()
                    );
                    if self.media_ui.browser.card(
                        ui,
                        &key,
                        &node.name,
                        &detail,
                        self.selected == Some(node.id),
                    ) {
                        self.history.commit();
                        self.selected = Some(node.id);
                        self.selected_point = None;
                        self.media_ui.browser.selected = Some(node.id);
                        self.rig_tab = false;
                    }
                }
                self.asset_page_controls(ui, nodes.len());
                if let Some(node) = self
                    .media_ui
                    .browser
                    .selected
                    .and_then(|id| self.document.root.find(id))
                {
                    let (_, assets) = node.references();
                    design::advanced(
                        ui,
                        ("asset-sources", node.id),
                        "Embedded sources",
                        format!("{} image resources · stored with the project", assets.len()),
                        |ui| {
                            for key in assets {
                                if let Some(asset) = self.document.assets.get(&key) {
                                    design::summary(
                                        ui,
                                        format!(
                                            "{} · {}",
                                            asset.name,
                                            media_catalog::size(asset.bytes.len())
                                        ),
                                    );
                                }
                            }
                        },
                    );
                }
                if nodes.is_empty() {
                    design::hint(
                        ui,
                        "No matching artwork. Preview a PNG/PSD file or choose a starter.",
                    );
                }
            }
            1 => {
                for (name, svg) in media_catalog::STARTERS {
                    if !name.to_lowercase().contains(&search) {
                        continue;
                    }
                    let key = format!("starter:{name}");
                    self.media_ui
                        .browser
                        .request_thumbnail(&key, move || import::parse(svg, name));
                    if self.media_ui.browser.card(
                        ui,
                        &key,
                        name,
                        "Original vector artwork · preview before inserting",
                        false,
                    ) {
                        match import::parse(svg, name).and_then(|doc| {
                            prepared_artwork(
                                doc,
                                self.document.document_id.clone(),
                                name.into(),
                                None,
                                self.frame as u32,
                            )
                        }) {
                            Ok(ready) => {
                                self.media_ui.browser.ready = Some(ready);
                                self.media_ui.browser.error = None;
                            }
                            Err(error) => self.media_ui.browser.error = Some(error.to_string()),
                        }
                    }
                }
            }
            _ => {
                if let Some(error) = &self.media_ui.browser.library_error {
                    design::hint(ui, error);
                }
                if ui.button("Refresh library").clicked() {
                    match media_jobs::library_entries() {
                        Ok(entries) => {
                            self.media_ui.library = entries;
                            self.media_ui.browser.library_error = None;
                            self.media_ui.browser.textures.clear();
                            self.media_ui.browser.failures.clear();
                        }
                        Err(error) => self.media_ui.browser.error = Some(error.to_string()),
                    }
                }
                let paths = self
                    .media_ui
                    .library
                    .iter()
                    .filter(|p| {
                        p.file_stem()
                            .unwrap_or_default()
                            .to_string_lossy()
                            .to_lowercase()
                            .contains(&search)
                    })
                    .cloned()
                    .collect::<Vec<_>>();
                for path in paths.iter().skip(self.media_ui.browser.page * 6).take(6) {
                    let label = path
                        .file_stem()
                        .unwrap_or_default()
                        .to_string_lossy()
                        .into_owned();
                    let key = format!("library:{}", path.display());
                    let source = path.clone();
                    self.media_ui
                        .browser
                        .request_thumbnail(&key, move || Ok(project_io::load(&source)?.document));
                    if self.media_ui.browser.card(
                        ui,
                        &key,
                        &label,
                        "Local library file · click to review",
                        false,
                    ) {
                        self.start_media_preview(path.clone());
                    }
                }
                self.asset_page_controls(ui, paths.len());
                if paths.is_empty() {
                    design::hint(
                        ui,
                        "No matching library entries. Save selected setup artwork below, then refresh.",
                    );
                }
            }
        }
        ui.separator();
        if ui
            .add_enabled(
                self.selected.is_some(),
                egui::Button::new("Save selected artwork to library"),
            )
            .clicked()
        {
            match media_jobs::save_library(&self.document, self.selected.unwrap()) {
                Ok(path) => {
                    self.media_ui.browser.status = format!("Saved {}", path.display());
                    match media_jobs::library_entries() {
                        Ok(entries) => self.media_ui.library = entries,
                        Err(error) => self.media_ui.browser.error = Some(error.to_string()),
                    }
                }
                Err(error) => self.media_ui.browser.error = Some(error.to_string()),
            }
        }
        design::summary(
            ui,
            "Project images are embedded copies. Library files remain on disk; inserted artwork is independent of the library file.",
        );
        if self.media_ui.browser.thumbnail.is_some() {
            ui.ctx().request_repaint_after(Duration::from_millis(40));
        }
    }
    fn asset_page_controls(&mut self, ui: &mut egui::Ui, count: usize) {
        let pages = count.div_ceil(6).max(1);
        self.media_ui.browser.page = self.media_ui.browser.page.min(pages - 1);
        if pages > 1 {
            ui.horizontal(|ui| {
                if ui
                    .add_enabled(
                        self.media_ui.browser.page > 0,
                        egui::Button::new("Previous"),
                    )
                    .clicked()
                {
                    self.media_ui.browser.page -= 1;
                }
                ui.label(format!("{} / {pages}", self.media_ui.browser.page + 1));
                if ui
                    .add_enabled(
                        self.media_ui.browser.page + 1 < pages,
                        egui::Button::new("Next"),
                    )
                    .clicked()
                {
                    self.media_ui.browser.page += 1;
                }
            });
        }
    }
}
