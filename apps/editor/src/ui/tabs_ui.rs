use super::*;
pub(super) struct ProjectTab {
    pub document: Document,
    pub history: History,
    pub file: Option<PathBuf>,
    pub fingerprint: Option<String>,
    pub recovered: Option<RecoveryCandidate>,
    pub checkpoint: Option<u64>,
    pub frame: f64,
    pub zoom: f32,
    pub fit_scale: Option<f32>,
    pub pan: Vec2,
    pub setup: bool,
    pub selected: Option<Id>,
    pub layers_ui: Option<layers_ui::LayersUi>,
    pub drawing_ui: Option<art_ui::DrawingUi>,
    pub tracking_ui: Option<tracking_ui::TrackingUi>,
    pub scene_ui: Option<scene_ui::SceneUi>,
}
impl Lab {
    pub(super) fn stash_tab(&mut self) -> Result<()> {
        ensure!(
            self.art.media.recording.recorder.is_none(),
            "Stop or cancel microphone recording before switching projects"
        );
        self.finish_job()?;
        self.cancel_mesh_gesture();
        self.cancel_text_composition();
        if let Some(g) = self.art.trace.gesture.take() {
            self.art.trace.display.placements[g.side] = g.original;
        }
        if let Some(super::sheet_ui::SheetGesture::Select { before, .. }) =
            self.art.sheet.gesture.take()
        {
            self.art.sheet.selection = before;
        }
        self.pause_action();
        self.audio_player.stop();
        self.scene_ui.focus_pick = false;
        self.scene_ui.tilt_drag = None;
        self.history.commit();
        self.tracking_ui.cancel_seed();
        self.playing = false;
        if self.history.is_dirty()
            && let Some(recovery) = &self.recovery
        {
            if let Err(e) =
                recovery.checkpoint(&self.document, self.file.clone(), self.history.revision())
            {
                self.resume_action();
                return Err(e);
            }
            self.checkpoint_revision = Some(self.history.revision());
        }
        self.tabs[self.active_tab] = Some(ProjectTab {
            document: std::mem::replace(&mut self.document, Document::new("Loading", 1, 1)?),
            history: std::mem::take(&mut self.history),
            file: self.file.take(),
            fingerprint: self.saved_fingerprint.take(),
            recovered: self.recovered_from.take(),
            checkpoint: self.checkpoint_revision.take(),
            frame: self.frame,
            zoom: self.zoom,
            fit_scale: self.desktop.fit_scale,
            pan: self.pan,
            setup: self.setup,
            selected: self.selected,
            layers_ui: Some(std::mem::take(&mut self.layers_ui)),
            drawing_ui: Some(std::mem::take(&mut self.art)),
            scene_ui: Some(std::mem::take(&mut self.scene_ui)),
            tracking_ui: Some(std::mem::replace(
                &mut self.tracking_ui,
                tracking_ui::TrackingUi::new(&self.document, 0),
            )),
        });
        Ok(())
    }
    pub(super) fn restore_tab(&mut self, index: usize) -> Result<()> {
        let tab = self
            .tabs
            .get_mut(index)
            .and_then(Option::take)
            .context("Project tab is missing")?;
        self.active_tab = index;
        self.document = tab.document;
        self.history = tab.history;
        self.file = tab.file;
        self.saved_fingerprint = tab.fingerprint;
        self.recovered_from = tab.recovered;
        self.checkpoint_revision = tab.checkpoint;
        self.frame = tab.frame;
        self.zoom = tab.zoom;
        self.pan = tab.pan;
        self.setup = tab.setup;
        self.selected = tab.selected;
        self.reset_tab_tools();
        self.desktop.fit_scale = tab.fit_scale;
        self.desktop.fit_frames = if tab.fit_scale.is_some() { 3 } else { 0 };
        if let Some(layers_ui) = tab.layers_ui {
            self.layers_ui = layers_ui;
        }
        if let Some(drawing_ui) = tab.drawing_ui {
            self.art = drawing_ui;
        }
        if let Some(tracking_ui) = tab.tracking_ui {
            self.tracking_ui = tracking_ui;
        }
        if let Some(scene_ui) = tab.scene_ui {
            self.scene_ui = scene_ui;
        }
        self.resume_action();
        Ok(())
    }
    pub(super) fn reset_tab_tools(&mut self) {
        self.desktop.active = super::tools::ToolId::SelectShape;
        self.desktop.navigation = None;
        self.desktop.fit_scale = None;
        self.media_ui.browser = Default::default();
        self.layers_ui = Default::default();
        self.points_ui = Default::default();
        self.timeline_ui = Default::default();
        self.reset_rigging_for_document();
        self.audio_player.stop();
        self.playing = false;
        self.play_clock = None;
        self.drag = None;
        self.tool = Tool::Select;
        self.rig_tab = false;
        self.weights = false;
        self.tracking_ui = tracking_ui::TrackingUi::new(&self.document, self.tracking_ui.tab);
        self.scene_ui = scene_ui::SceneUi {
            plane: self.document.scene.planes.keys().next().copied(),
            ..Default::default()
        };
        self.motion_ui = motion_ui::MotionUi::new(&self.document, self.motion_ui.tab);
        self.art = art_ui::DrawingUi::default();
        self.art.raster.width = self.document.width.min(RASTER_MAX_DIMENSION);
        self.art.raster.height = self.document.height.min(RASTER_MAX_DIMENSION);
        self.art.drawing = self.document.artwork.drawings.keys().next().copied();
        self.art.target = Some(self.document.root.id);
        if let Some(s) = self.document.artwork.styles.values().next() {
            self.art.load_style(s);
        }
        self.workspace.search.clear();
        self.initialize_tree();
        self.selected_keys.clear();
        self.key_drag = None;
        self.active_track = None;
        self.selected_point = None;
        self.transform_ui = transform_ui::TransformUi::default();
        self.selected_bone = self.document.skeleton.bones.keys().next().copied();
        self.selected_action = None;
        self.selected_clip = None;
        self.selected_corrective = None;
        self.selected_mesh = None;
        self.selected_vertex = None;
        self.selected_pin = None;
        self.selected_ik = None;
        self.ik_root = None;
        self.allowed_bones = self.document.skeleton.bones.keys().copied().collect();
        self.media_ui.options = crate::sequence::ExportOptions::for_document(&self.document);
        self.media_ui.selected_clip = self.document.media.clips.keys().next().copied();
        self.media_ui.group = self.document.controls.switches.keys().next().copied();
        self.media_ui.children = None;
        self.last_autosave = Instant::now();
        self.refresh_pose();
    }
    pub(crate) fn activate_tab(&mut self, index: usize) -> Result<()> {
        ensure!(index < self.tabs.len(), "Unknown project tab");
        if index == self.active_tab {
            return Ok(());
        }
        self.stash_tab()?;
        self.restore_tab(index)
    }
    pub(super) fn open_import_snapshot(&mut self, mut document: Document) -> Result<()> {
        document.document_id = uuid::Uuid::new_v4().to_string();
        self.install_tab(document, None, false, None)
    }
    pub(crate) fn open_tab_path(&mut self, path: PathBuf) -> Result<()> {
        let (doc, saved) = read_document(&path)?;
        self.install_tab(doc, if saved { Some(path) } else { None }, saved, None)
    }
    fn install_tab(
        &mut self,
        mut doc: Document,
        file: Option<PathBuf>,
        saved: bool,
        recovered: Option<RecoveryCandidate>,
    ) -> Result<()> {
        if recovered.is_some() {
            doc.document_id = uuid::Uuid::new_v4().to_string();
        }
        if self.document.document_id == doc.document_id {
            self.message = "This project is already open.".into();
            return Ok(());
        }
        if let Some(index) = self.tabs.iter().position(|t| {
            t.as_ref()
                .is_some_and(|t| t.document.document_id == doc.document_id)
        }) {
            return self.activate_tab(index);
        }
        ensure!(
            self.tabs.len() < 16,
            "Close a project tab before opening another (16 maximum)"
        );
        let fingerprint = file
            .as_ref()
            .map(|p| project_io::fingerprint(p))
            .transpose()?;
        self.stash_tab()?;
        let index = self.tabs.len();
        self.tabs.push(Some(ProjectTab {
            frame: doc.animation.shot.start as f64,
            document: doc,
            history: if saved {
                History::default()
            } else {
                History::unsaved()
            },
            file,
            fingerprint,
            recovered,
            checkpoint: None,
            zoom: 1.,
            fit_scale: None,
            pan: Vec2::ZERO,
            setup: false,
            selected: None,
            layers_ui: None,
            drawing_ui: None,
            tracking_ui: None,
            scene_ui: None,
        }));
        self.restore_tab(index)
    }
    pub(super) fn open_intent_tab(&mut self, intent: Intent) -> Result<()> {
        match intent {
            Intent::Open(path) => self.open_tab_path(path),
            Intent::New => {
                self.install_tab(Document::new("Untitled", 960, 720)?, None, true, None)?;
                self.setup = true;
                Ok(())
            }
            Intent::Recover(c) => {
                let doc = project_io::load(&c.path)?.document;
                self.install_tab(doc, None, false, Some(c))
            }
            _ => Ok(()),
        }
    }
    pub(super) fn close_current_tab(&mut self, close_all: bool, ctx: &egui::Context) -> Result<()> {
        self.finish_job()?;
        self.audio_player.stop();
        if let Some(recovery) = &self.recovery {
            recovery.clear(&self.document.document_id)?;
            if let Some(c) = self.recovered_from.take() {
                recovery.discard(&c)?;
            }
        }
        self.tabs.remove(self.active_tab);
        if self.tabs.is_empty() {
            self.allow_close = true;
            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
            return Ok(());
        }
        let index = self.active_tab.min(self.tabs.len() - 1);
        self.restore_tab(index)?;
        if close_all {
            self.request(Intent::Close, ctx);
        }
        Ok(())
    }
    pub(crate) fn audit_tabs(&mut self, ctx: &egui::Context) -> Result<serde_json::Value> {
        ensure!(self.tabs.len() == 1, "Tab audit starts from one project");
        let original = self.document.clone();
        let original_art = std::mem::take(&mut self.art);
        self.art.target = Some(original.root.id);
        self.art.mode = art_ui::DrawMode::Pen;
        ensure!(
            self.start_drawing([30., 30.]),
            "Tab audit draft could not start"
        );
        self.art.draft.push([80., 80.]);
        let file = self.file.clone();
        let fingerprint = file
            .as_ref()
            .map(|p| project_io::fingerprint(p))
            .transpose()?;
        self.history.execute(
            &mut self.document,
            "Audit first project",
            Edit::RenameProject("Tab audit A".into()),
        )?;
        self.media_ui.browser.ready = Some(media_browser_ui::prepared_artwork(
            import::parse(crate::media_catalog::STARTERS[0].1, "Spark")?,
            self.document.document_id.clone(),
            "Spark".into(),
            None,
            0,
        )?);
        self.open_intent_tab(Intent::New)?;
        ensure!(
            self.media_ui.browser.ready.is_none(),
            "New tab inherited import review"
        );
        ensure!(
            self.art.draft.is_empty(),
            "New tab inherited another project's draft"
        );
        let second = self.document.clone();
        self.history.execute(
            &mut self.document,
            "Audit second project",
            Edit::RenameProject("Tab audit B".into()),
        )?;
        self.activate_tab(0)?;
        ensure!(
            self.media_ui.browser.ready.is_none(),
            "Import review returned after switching projects"
        );
        ensure!(
            self.document.name == "Tab audit A" && self.history.is_dirty(),
            "Tab switching lost first project's edits"
        );
        ensure!(
            self.art.draft.len() == 2 && self.art.context.is_some(),
            "Tab switching lost pending draft"
        );
        self.request(Intent::CloseTab, ctx);
        ensure!(
            self.pending.is_none() && self.tabs.len() == 2 && self.art.draft.len() == 2,
            "Close discarded pending drawing"
        );
        self.cancel_drawing();
        self.request(Intent::CloseTab, ctx);
        ensure!(
            matches!(self.pending, Some(Intent::CloseTab)),
            "Dirty tab close did not ask to save"
        );
        self.pending = None;
        ensure!(
            self.checkpoint_revision == Some(self.history.revision()),
            "Switch did not retain its checkpoint revision"
        );
        self.history.undo(&mut self.document)?;
        ensure!(
            self.document == original && self.file == file,
            "First tab undo changed another project or file"
        );
        self.activate_tab(1)?;
        ensure!(
            self.document.name == "Tab audit B",
            "Second tab edits were lost"
        );
        self.history.undo(&mut self.document)?;
        ensure!(
            self.document == second,
            "Independent second tab undo failed"
        );
        self.close_current_tab(false, ctx)?;
        ensure!(
            self.tabs.len() == 1 && self.document == original,
            "Closing a tab damaged the remaining project"
        );
        if let Some(r) = &self.recovery {
            r.clear(&self.document.document_id)?;
        }
        ensure!(
            fingerprint
                == file
                    .as_ref()
                    .map(|p| project_io::fingerprint(p))
                    .transpose()?,
            "Tab audit modified source file"
        );
        self.art = original_art;
        self.message =
            "Native tab audit passed · independent histories, close guard and checkpointing".into();
        Ok(
            serde_json::json!({"independent_histories":true,"dirty_close_guard":true,"switch_checkpointing":true,"close_retains_other_project":true,"source_file_unchanged":true,"drawing_drafts_follow_project_tabs":true,"pending_draft_close_guard":true,"import_reviews_clear_on_tab_switch":true}),
        )
    }
    pub(super) fn project_tabs(&mut self, ui: &mut egui::Ui) {
        let mut switch = None;
        let mut close = None;
        egui::Panel::top("project-tabs")
            .exact_size(32.)
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    egui::ScrollArea::horizontal().show(ui, |ui| {
                        ui.horizontal(|ui| {
                            for (i, tab) in self.tabs.iter().enumerate() {
                                let (name, dirty) = if i == self.active_tab {
                                    (self.document.name.as_str(), self.history.is_dirty())
                                } else {
                                    let t = tab.as_ref().unwrap();
                                    (t.document.name.as_str(), t.history.is_dirty())
                                };
                                if ui
                                    .selectable_label(
                                        i == self.active_tab,
                                        format!("{}{}", name, if dirty { " *" } else { "" }),
                                    )
                                    .clicked()
                                {
                                    switch = Some(i);
                                }
                                if ui
                                    .small_button("×")
                                    .on_hover_text("Close project tab")
                                    .clicked()
                                {
                                    close = Some(i);
                                }
                            }
                        });
                    });
                });
            });
        if let Some(i) = switch
            && let Err(e) = self.activate_tab(i)
        {
            self.message = format!("{e:#}");
        }
        if let Some(i) = close {
            match self.activate_tab(i) {
                Ok(()) => self.request(Intent::CloseTab, ui.ctx()),
                Err(e) => self.message = format!("{e:#}"),
            }
        }
    }
}
