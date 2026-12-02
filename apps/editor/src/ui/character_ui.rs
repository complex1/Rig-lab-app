use super::*;
use std::collections::BTreeMap;
#[derive(Default)]
pub(super) struct CharacterUi {
    pub rig: Option<Id>,
    pub retarget_page: bool,
    pub set: Option<Id>,
    pub name: String,
    pub new_name: String,
    pub set_name: String,
    pub draft: Option<ActionDraft>,
    pub new_action_name: String,
    pub capture_name: String,
    pub action_rename: Option<(Id, String)>,
    pub clips: bool,
    pub clip_drag: Option<ClipDrag>,
    pub clip_rects: BTreeMap<Id, Rect>,
    pub target: Option<Id>,
    pub mapping: BTreeMap<Id, Id>,
    pub bone_only: bool,
    pub clamp: bool,
    pub preview: Option<RetargetPreview>,
    pub preview_frame: u32,
    pub import_summary: Option<String>,
}
pub(super) struct ActionDraft {
    pub action: Id,
    pub name: String,
    pub owner: Option<Id>,
    pub other: Box<Document>,
    pub history: History,
    pub active: bool,
    pub shot_frame: f64,
    pub shot_setup: bool,
    pub local_frame: f64,
    pub auto_key: bool,
    pub local_auto_key: bool,
}
pub(super) struct RetargetPreview {
    pub edit: Edit,
    pub revision: u64,
    pub document: Document,
    pub texture: Option<(u32, egui::TextureHandle)>,
}
pub(super) struct ClipDrag {
    pub before: ActionClip,
    pub origin: f32,
    pub candidate: ActionClip,
    pub edge: i8,
}
impl Lab {
    pub(super) fn focused_bone_set(&self) -> Option<Id> {
        if let Some(d) = &self.art.character.draft {
            return d.owner;
        }
        if let Some(node) = self.selected {
            return self
                .document
                .characters
                .node_owner(&self.document, node)
                .map(|(_, set)| set)
                .or_else(|| {
                    self.document
                        .characters
                        .rigs
                        .values()
                        .find(|r| r.root == node)
                        .and_then(|r| {
                            self.document
                                .controls
                                .switches
                                .get(&r.root)
                                .and_then(|s| s.selected)
                        })
                });
        }
        self.art
            .character
            .set
            .filter(|id| self.document.characters.set(*id).is_some())
    }
    pub(super) fn show_character_bone(&self, frame: &EvaluatedFrame, bone: Id) -> bool {
        frame.bone_visible(&self.document, bone)
            && self
                .art
                .character
                .draft
                .as_ref()
                .and_then(|d| d.owner)
                .is_none_or(|set| {
                    self.document
                        .characters
                        .set(set)
                        .is_some_and(|(_, s)| s.bones.contains(&bone))
                })
    }
    pub(super) fn action_open(&self) -> bool {
        self.art.character.draft.is_some()
    }
    pub(super) fn begin_action(&mut self, id: Id) -> Result<()> {
        ensure!(
            !self.action_open(),
            "Apply or cancel the current action first"
        );
        ensure!(
            self.art.draft.is_empty() && !self.pending_cell_edit(),
            "Finish or cancel the pending drawing first"
        );
        self.finish_job()?;
        self.cancel_mesh_gesture();
        self.cancel_point_gesture();
        self.finish_transform();
        self.clear_timeline_gestures();
        self.history.commit();
        let working = self.document.action_document(id)?;
        let action = self.document.controls.actions[&id].clone();
        if self.history.is_dirty()
            && let Some(store) = &self.recovery
        {
            store.checkpoint(&self.document, self.file.clone(), self.history.revision())?;
            self.checkpoint_revision = Some(self.history.revision());
        }
        let original = std::mem::replace(&mut self.document, working);
        let history = std::mem::take(&mut self.history);
        self.art.character.draft = Some(ActionDraft {
            action: id,
            name: action.name,
            owner: action.owner,
            other: Box::new(original),
            history,
            active: true,
            shot_frame: self.frame,
            shot_setup: self.setup,
            local_frame: 0.,
            auto_key: self.auto_key,
            local_auto_key: true,
        });
        self.playing = false;
        self.play_clock = None;
        self.frame = 0.;
        self.setup = false;
        self.auto_key = true;
        self.show_graph = false;
        self.art.sheet.open = false;
        self.art.character.clips = false;
        self.controls_tab = 0;
        self.selected_keys.clear();
        self.active_track = self.document.animation.tracks.keys().next().copied();
        self.show_shot = false;
        self.navigate(Workspace::Animate, workspace::Page::Controls, false);
        self.overlays = true;
        self.selected_bone = action
            .owner
            .and_then(|id| self.document.characters.set(id))
            .and_then(|(_, s)| s.bones.iter().next().copied());
        self.refresh_pose();
        self.message="Action draft · local frames. Apply updates every placed clip; Cancel keeps the shot unchanged.".into();
        Ok(())
    }
    pub(super) fn pause_action(&mut self) {
        if let Some(d) = &mut self.art.character.draft
            && d.active
        {
            self.history.commit();
            d.local_frame = self.frame;
            d.local_auto_key = self.auto_key;
            std::mem::swap(&mut self.document, &mut d.other);
            std::mem::swap(&mut self.history, &mut d.history);
            self.frame = d.shot_frame;
            self.setup = d.shot_setup;
            d.active = false;
        }
    }
    pub(super) fn resume_action(&mut self) {
        if let Some(d) = &mut self.art.character.draft
            && !d.active
        {
            std::mem::swap(&mut self.document, &mut d.other);
            std::mem::swap(&mut self.history, &mut d.history);
            self.frame = d.local_frame;
            self.setup = false;
            d.active = true;
            self.auto_key = d.local_auto_key;
            self.selected_action = Some(d.action);
            self.selected_keys.clear();
            self.refresh_pose();
        }
    }
    pub(super) fn end_action(&mut self, apply: bool) -> Result<()> {
        self.cancel_mesh_gesture();
        self.cancel_point_gesture();
        self.finish_transform();
        self.clear_timeline_gestures();
        self.history.commit();
        if let Some(d) = &mut self.art.character.draft {
            d.local_frame = self.frame;
        }
        let d = self
            .art
            .character
            .draft
            .as_ref()
            .context("No action draft")?;
        let edit = if apply {
            Some(d.other.action_update(d.action, &self.document)?)
        } else {
            None
        };
        let mut draft = self.art.character.draft.take().unwrap();
        std::mem::swap(&mut self.document, &mut draft.other);
        std::mem::swap(&mut self.history, &mut draft.history);
        self.frame = draft.shot_frame;
        self.setup = draft.shot_setup;
        self.auto_key = draft.auto_key;
        self.playing = false;
        self.play_clock = None;
        self.selected_action = Some(draft.action);
        self.selected_keys.clear();
        self.active_track = None;
        if let Some(edit) = edit
            && let Err(e) = self
                .history
                .execute(&mut self.document, "Apply action draft", edit)
        {
            std::mem::swap(&mut self.document, &mut draft.other);
            std::mem::swap(&mut self.history, &mut draft.history);
            self.frame = draft.local_frame;
            self.setup = false;
            self.art.character.draft = Some(draft);
            return Err(e);
        }
        self.refresh_pose();
        self.message = if apply {
            "Action applied · placed clips now use the updated motion"
        } else {
            "Action draft cancelled"
        }
        .into();
        Ok(())
    }
    pub(super) fn action_edit_guard(&self, edit: Edit) -> Result<Edit> {
        let Some(d) = &self.art.character.draft else {
            return Ok(edit);
        };
        let in_scope = |t: &Channel| d.owner.is_none_or(|s| self.document.channel_in_set(t, s));
        Ok(match edit {
            Edit::SetAnimationKey { ref target, .. } if in_scope(target) => edit,
            Edit::KeyPose {
                frame,
                mut pose,
                create,
                only_changed,
            } => {
                pose.retain(|id, _| in_scope(&Channel::BoneAngle(*id)));
                Edit::KeyPose {
                    frame,
                    pose,
                    create,
                    only_changed,
                }
            }
            Edit::TextureMesh(ref e) if matches!(e.as_ref(),TextureMeshEdit::Pose{mesh,..} if in_scope(&Channel::MeshVertex{mesh:*mesh,vertex:0})) => {
                edit
            }
            Edit::EditAnimationKeys { .. } | Edit::SetRotationPath { .. } => edit,
            Edit::SetShot(ref shot)
                if shot.start == 0
                    && shot.end <= 10000
                    && shot.fps_num == self.document.animation.shot.fps_num
                    && shot.fps_den == self.document.animation.shot.fps_den =>
            {
                edit
            }
            Edit::TextureMesh(ref e) if matches!(e.as_ref(),TextureMeshEdit::Pose{mesh,..} if self.document.controls.meshes.get(mesh).is_some_and(|m|in_scope(&Channel::LayerPosition(m.node)))) => {
                edit
            }
            Edit::Batch(edits) => Edit::Batch(
                edits
                    .into_iter()
                    .map(|e| self.action_edit_guard(e))
                    .collect::<Result<_>>()?,
            ),
            _ => anyhow::bail!(
                "Action draft accepts animation keys for its bone set. Apply or Cancel before editing rest artwork, skeletons or shot settings."
            ),
        })
    }
    pub(super) fn action_draft_controls(&mut self, ui: &mut egui::Ui) -> bool {
        let Some(d) = &self.art.character.draft else {
            return false;
        };
        ui.strong(&d.name);
        design::summary(
            ui,
            format!("Action draft · local frame {}", self.frame as u32),
        );
        let mut duration = self.document.animation.shot.end;
        if design::number(ui, "Duration", &mut duration, " f", 1..=10000, 1.).changed() {
            let mut shot = self.document.animation.shot.clone();
            shot.end = duration;
            self.edit("Action duration", Edit::SetShot(shot));
        }
        ui.horizontal_wrapped(|ui| {
            if design::button(ui, design::Icon::Check, "Apply action", true)
                .on_hover_text("Update every clip that uses this action")
                .clicked()
                && let Err(e) = self.end_action(true)
            {
                self.message = format!("{e:#}");
            }
            if ui.button("Cancel draft").clicked()
                && let Err(e) = self.end_action(false)
            {
                self.message = format!("{e:#}");
            }
        });
        ui.separator();
        true
    }
    pub(super) fn character_export_document(&self, rig: Id) -> Result<Document> {
        ensure!(
            !self.action_open(),
            "Apply or Cancel the action draft before exporting a rig"
        );
        self.document.character_package(rig)
    }
    pub(super) fn character_panel(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            ui.selectable_value(&mut self.art.character.retarget_page, false, "Rigs");
            ui.selectable_value(&mut self.art.character.retarget_page, true, "Retarget");
        });
        ui.separator();
        if self.art.character.retarget_page {
            self.retarget_panel(ui);
            return;
        }
        design::section(ui, "Character library");
        ui.horizontal_wrapped(|ui| {
            if ui
                .add_enabled(!self.action_open(), egui::Button::new("Import rig file…"))
                .clicked()
                && let Some(path) = rfd::FileDialog::new()
                    .add_filter("Rig Lab character", &["riglab"])
                    .pick_file()
            {
                let result = (|| -> Result<()> {
                    let package = project_io::load(&path)?.document;
                    let parent = self.document.root.id;
                    ensure!(
                        self.edit(
                            "Import character",
                            CharacterEdit::Import {
                                package: Box::new(package),
                                parent,
                                offset: [0., 0.]
                            }
                            .into()
                        ),
                        "{}",
                        self.message
                    );
                    let rig = self.document.characters.rigs.values().next_back().unwrap();
                    self.art.character.rig = Some(rig.id);
                    self.art.character.name = rig.name.clone();
                    self.selected = Some(rig.root);
                    self.art.character.import_summary = Some(format!(
                        "Imported {} · independent artwork, bones, controls and resources",
                        path.file_name().unwrap_or_default().to_string_lossy()
                    ));
                    Ok(())
                })();
                if let Err(e) = result {
                    self.message = format!("{e:#}");
                }
            }
            if ui.button("Retarget motion…").clicked() {
                self.art.character.retarget_page = true;
            }
        });
        if let Some(summary) = &self.art.character.import_summary {
            design::hint(ui, summary);
        }
        let rigs: Vec<_> = self.document.characters.rigs.values().cloned().collect();
        if !rigs.iter().any(|r| Some(r.id) == self.art.character.rig) {
            self.art.character.rig = rigs.first().map(|r| r.id);
            if let Some(r) = rigs.first() {
                self.art.character.name = r.name.clone();
            }
        }
        for rig in &rigs {
            if ui
                .selectable_label(
                    self.art.character.rig == Some(rig.id),
                    format!("{} · {} bone sets", rig.name, rig.sets.len()),
                )
                .clicked()
            {
                self.art.character.rig = Some(rig.id);
                self.art.character.name = rig.name.clone();
                self.selected = Some(rig.root);
            }
        }
        if let Some(r) = self
            .art
            .character
            .rig
            .and_then(|id| self.document.characters.rigs.get(&id))
            .cloned()
        {
            ui.separator();
            ui.label(RichText::new("BONE SETS").small().color(MUTED));
            let selected = self
                .document
                .controls
                .switches
                .get(&r.root)
                .and_then(|s| s.selected);
            for (id, set) in &r.sets {
                ui.horizontal_wrapped(|ui| {
                    if ui
                        .selectable_label(
                            selected == Some(*id),
                            format!("{} · {} bones", set.name, set.bones.len()),
                        )
                        .clicked()
                    {
                        self.art.character.set = Some(*id);
                        self.art.character.set_name = set.name.clone();
                        self.selected = Some(*id);
                        self.selected_bone = set.bones.iter().next().copied();
                        if self.setup {
                            let mut c = self.document.controls.clone();
                            c.switches.get_mut(&r.root).unwrap().selected = Some(*id);
                            self.edit("Choose bone set", Edit::SetControls(Box::new(c)));
                        } else {
                            self.control_key(
                                Channel::SwitchChild(r.root),
                                AnimValue::Choice(Some(*id)),
                                false,
                            );
                        }
                    }
                    if ui.small_button("Copy set").clicked() {
                        self.edit(
                            "Copy independent bone set",
                            CharacterEdit::DuplicateSet {
                                set: *id,
                                name: format!("{} copy", set.name),
                            }
                            .into(),
                        );
                    }
                    if r.sets.len() > 1 && ui.small_button("Remove").clicked() {
                        self.edit(
                            "Remove bone set",
                            CharacterEdit::DeleteSet { set: *id }.into(),
                        );
                    }
                });
            }
            ui.label(
                RichText::new(if self.setup {
                    "Choose the default set in Setup"
                } else {
                    "Choose a set to key its switch · Auto-key applies"
                })
                .small()
                .color(MUTED),
            );
            ui.horizontal_wrapped(|ui| {
                if ui.button("Duplicate rig").clicked() {
                    let parent = self.document.parent_of(r.root).unwrap().0;
                    if self.edit(
                        "Duplicate complete character",
                        CharacterEdit::Duplicate {
                            rig: r.id,
                            parent,
                            offset: [60., 0.],
                        }
                        .into(),
                    ) {
                        let new = self.document.characters.rigs.values().next_back().unwrap();
                        self.art.character.rig = Some(new.id);
                        self.art.character.name = new.name.clone();
                        self.selected = Some(new.root);
                    }
                }
                if ui
                    .add_enabled(!self.action_open(), egui::Button::new("Export rig…"))
                    .clicked()
                {
                    let result = (|| -> Result<()> {
                        let package = self.character_export_document(r.id)?;
                        if let Some(mut path) = rfd::FileDialog::new()
                            .add_filter("Rig Lab character", &["riglab"])
                            .set_file_name(format!("{}.riglab", safe_filename(&r.name)))
                            .save_file()
                        {
                            if path.extension().is_none() {
                                path.set_extension("riglab");
                            }
                            project_io::save(&path, &package)?;
                            self.message =
                                format!("Exported complete character to {}", path.display());
                        }
                        Ok(())
                    })();
                    if let Err(e) = result {
                        self.message = format!("{e:#}");
                    }
                }
            });
            ui.collapsing("Rig name", |ui| {
                design::property(ui, "Rig name", |ui| {
                    ui.text_edit_singleline(&mut self.art.character.name)
                });
                if ui.small_button("Rename rig").clicked() {
                    self.edit(
                        "Rename character",
                        CharacterEdit::Rename {
                            rig: r.id,
                            name: self.art.character.name.clone(),
                        }
                        .into(),
                    );
                }
            });
            ui.collapsing("Bone-set name", |ui| {
                if let Some(set) = self.art.character.set.filter(|id| r.sets.contains_key(id)) {
                    if self.art.character.set_name.is_empty() {
                        self.art.character.set_name = r.sets[&set].name.clone();
                    }
                    ui.text_edit_singleline(&mut self.art.character.set_name);
                    if ui.button("Rename selected set").clicked() {
                        self.edit(
                            "Rename bone set",
                            CharacterEdit::RenameSet {
                                set,
                                name: self.art.character.set_name.clone(),
                            }
                            .into(),
                        );
                    }
                } else {
                    ui.label("Select a bone set above.");
                }
            });
        }
        ui.separator();
        egui::CollapsingHeader::new("Create a character from artwork").default_open(rigs.is_empty()).show(ui, |ui| {
            design::hint(ui, "Select an artwork group bound to its own skeleton. The character will own complete bone trees and its artwork, controls and actions.");
            design::property(ui, "Character name", |ui| ui.text_edit_singleline(&mut self.art.character.new_name));
            let selected = self.selected.filter(|id| *id != self.document.root.id && self.document.root.find(*id).is_some_and(|n| n.children().is_ok()) && self.document.characters.node_owner(&self.document, *id).is_none() && !self.document.characters.rigs.values().any(|r| r.root == *id));
            if ui.add_enabled(!self.action_open() && selected.is_some(), egui::Button::new("Create from selected group")).clicked() {
                let name = if self.art.character.new_name.trim().is_empty() { "Character".into() } else { self.art.character.new_name.clone() };
                if self.edit("Create character", CharacterEdit::Register { branch: selected.unwrap(), name }.into()) {
                    let r = self.document.characters.rigs.values().next_back().unwrap(); self.art.character.rig = Some(r.id); self.art.character.name = r.name.clone(); self.selected = Some(r.root);
                }
            }
        });
    }
    pub(super) fn new_scoped_action(&mut self, ui: &mut egui::Ui) {
        let sets: Vec<_> = self
            .document
            .characters
            .rigs
            .values()
            .flat_map(|rig| {
                rig.sets
                    .iter()
                    .map(move |(id, set)| (*id, format!("{} / {}", rig.name, set.name)))
            })
            .collect();
        let blocked = !self.art.draft.is_empty() || self.pending_cell_edit();
        let preferred = self
            .focused_bone_set()
            .filter(|id| sets.iter().any(|(set, _)| id == set))
            .or_else(|| sets.first().filter(|_| sets.len() == 1).map(|(id, _)| *id));
        if let Some(owner) = preferred {
            let target = &sets.iter().find(|(id, _)| *id == owner).unwrap().1;
            if ui
                .add_enabled_ui(!blocked, |ui| {
                    design::button(ui, design::Icon::Plus, "New action", false)
                })
                .inner
                .on_hover_text(format!("Create and edit an empty action for {target}"))
                .on_disabled_hover_text("Finish or cancel the current drawing")
                .clicked()
            {
                self.create_scoped_action(owner, "New action".into());
                return;
            }
        }
        let menu = if preferred.is_some() {
            "New options…"
        } else {
            "New action…"
        };
        ui.menu_button(menu, |ui| {
            if sets.is_empty() {
                design::summary(ui, "Create a character to make a rig action.");
                if ui.button("Open Characters").clicked() {
                    self.navigate(Workspace::Rig, workspace::Page::Characters, false);
                    ui.close();
                }
                return;
            }
            ui.add(
                egui::TextEdit::singleline(&mut self.art.character.new_action_name)
                    .hint_text("New action"),
            );
            for (owner, label) in sets {
                if ui
                    .add_enabled(!blocked, egui::Button::new(label))
                    .on_hover_text("Create an action for this bone set")
                    .on_disabled_hover_text("Finish or cancel the current drawing")
                    .clicked()
                {
                    let name = self.art.character.new_action_name.trim();
                    let name = if name.is_empty() { "New action" } else { name }.to_string();
                    if self.create_scoped_action(owner, name) {
                        self.art.character.new_action_name.clear();
                        ui.close();
                    }
                    break;
                }
            }
        });
    }

    fn create_scoped_action(&mut self, owner: Id, name: String) -> bool {
        self.history.commit();
        if !self.edit(
            "New action",
            ActionEdit::New {
                owner,
                name,
                duration: 24,
            }
            .into(),
        ) {
            return false;
        }
        let id = *self.document.controls.actions.keys().next_back().unwrap();
        self.selected_action = Some(id);
        if let Err(error) = self.begin_action(id) {
            self.message = format!("{error:#}");
        }
        true
    }
    pub(super) fn prepare_retarget_preview(&mut self) -> Result<()> {
        ensure!(
            !self.action_open(),
            "Apply or Cancel the action draft first"
        );
        let action = self.selected_action.context("Select a source action")?;
        let target = self.art.character.target.context("Choose a target set")?;
        let source = self
            .document
            .controls
            .actions
            .get(&action)
            .context("Source action missing")?;
        let edit: Edit = ActionEdit::Retarget {
            action,
            target,
            mapping: self.art.character.mapping.clone(),
            name: format!("{} · retargeted", source.name),
            bone_motion_only: self.art.character.bone_only,
            clamp_limits: self.art.character.clamp,
        }
        .into();
        let mut d = self.document.clone();
        History::default().execute(&mut d, "Preview", edit.clone())?;
        let id = *d.controls.actions.keys().next_back().unwrap();
        self.art.character.preview = Some(RetargetPreview {
            edit,
            revision: self.history.revision(),
            document: d.action_document(id)?,
            texture: None,
        });
        self.art.character.preview_frame = 0;
        Ok(())
    }
    pub(super) fn apply_retarget_preview(&mut self) -> Result<()> {
        let p = self
            .art
            .character
            .preview
            .take()
            .context("Preview a mapping first")?;
        ensure!(
            p.revision == self.history.revision(),
            "The rig changed after preview; review the mapping again"
        );
        ensure!(
            self.edit("Retarget bone motion", p.edit),
            "{}",
            self.message
        );
        self.selected_action = self.document.controls.actions.keys().next_back().copied();
        self.message =
            "Retargeted action created. Place it at the playhead or edit its keys.".into();
        Ok(())
    }
    pub(super) fn retarget_preview_ui(&mut self, ui: &mut egui::Ui) {
        ui.horizontal_wrapped(|ui| {
            if design::button(ui, design::Icon::Check, "Apply as new action", true).clicked()
                && let Err(e) = self.apply_retarget_preview()
            {
                self.message = format!("{e:#}");
            }
            if ui.button("Edit mapping").clicked() {
                self.art.character.preview = None;
            }
        });
        if let Some(p) = &mut self.art.character.preview {
            let frame = &mut self.art.character.preview_frame;
            ui.add(
                egui::Slider::new(frame, 0..=p.document.animation.shot.end - 1).text("Local frame"),
            );
            if p.texture.as_ref().is_none_or(|(f, _)| f != frame) {
                let result = (|| -> Result<egui::TextureHandle> {
                    let ops = render::at_frame(&p.document, FrameTime::frame(*frame))?;
                    let view = Affine::scale(
                        (280. / p.document.width as f64).min(175. / p.document.height as f64),
                    );
                    let image = render::cpu(&ops, 280, 175, view)?;
                    Ok(ui.ctx().load_texture(
                        "retarget-preview",
                        egui::ColorImage::from_rgba_premultiplied(
                            [280, 175],
                            image.data_as_u8_slice(),
                        ),
                        egui::TextureOptions::LINEAR,
                    ))
                })();
                match result {
                    Ok(t) => p.texture = Some((*frame, t)),
                    Err(e) => self.message = format!("Retarget preview: {e:#}"),
                }
            }
            if let Some((_, texture)) = &p.texture {
                let height = (ui.clip_rect().bottom() - ui.cursor().top() - 30.).clamp(60., 175.);
                let width = ui.available_width().min(280.).min(height * 280. / 175.);
                ui.image((texture.id(), Vec2::new(width, width * 175. / 280.)));
            }
        }
        ui.label(
            RichText::new("Preview · shot remains unchanged until Apply")
                .small()
                .color(MUTED),
        );
    }
    pub(super) fn retarget_panel(&mut self, ui: &mut egui::Ui) {
        design::section(ui, "Retarget bone motion");
        if self
            .art
            .character
            .preview
            .as_ref()
            .is_some_and(|p| p.revision != self.history.revision())
        {
            self.art.character.preview = None;
        }
        if self.art.character.preview.is_some() {
            let source = self
                .selected_action
                .and_then(|id| self.document.controls.actions.get(&id))
                .map(|a| a.name.as_str())
                .unwrap_or("Action");
            let target = self
                .art
                .character
                .target
                .and_then(|id| self.document.characters.set(id))
                .map(|(r, s)| format!("{} / {}", r.name, s.name))
                .unwrap_or_default();
            ui.label(format!("{source} to {target}"));
            self.retarget_preview_ui(ui);
            return;
        }
        design::hint(
            ui,
            "Map each animated source bone to the target. Local rotations transfer; point, mesh, IK and layer channels require explicit omission.",
        );
        let previous = (self.selected_action, self.art.character.target);
        let actions: Vec<_> = self
            .document
            .controls
            .actions
            .values()
            .map(|a| {
                (
                    a.id,
                    self.document
                        .characters
                        .set(a.owner.unwrap_or(0))
                        .map(|(r, set)| format!("{} · {}/{}", a.name, r.name, set.name))
                        .unwrap_or_else(|| a.name.clone()),
                )
            })
            .collect();
        egui::ComboBox::from_id_salt("retarget-source")
            .selected_text(
                self.selected_action
                    .and_then(|id| actions.iter().find(|(i, _)| *i == id))
                    .map_or("Source action", |(_, n)| n),
            )
            .show_ui(ui, |ui| {
                for (id, name) in &actions {
                    ui.selectable_value(&mut self.selected_action, Some(*id), name);
                }
            });
        let sets: Vec<_> = self
            .document
            .characters
            .rigs
            .values()
            .flat_map(|r| {
                r.sets
                    .iter()
                    .map(move |(id, s)| (*id, format!("{} / {}", r.name, s.name)))
            })
            .collect();
        egui::ComboBox::from_id_salt("retarget-target")
            .selected_text(
                self.art
                    .character
                    .target
                    .and_then(|id| sets.iter().find(|(i, _)| *i == id))
                    .map_or("Target bone set", |(_, n)| n),
            )
            .show_ui(ui, |ui| {
                for (id, name) in &sets {
                    ui.selectable_value(&mut self.art.character.target, Some(*id), name);
                }
            });
        let (Some(action), Some(target)) = (self.selected_action, self.art.character.target) else {
            return;
        };
        if previous != (self.selected_action, self.art.character.target) {
            self.art.character.mapping = self.document.match_retarget_bones(action, target);
            self.art.character.preview = None;
        }
        let Some(a) = self.document.controls.actions.get(&action) else {
            return;
        };
        let bones: Vec<_> = a
            .tracks
            .values()
            .filter_map(|t| {
                if let Channel::BoneAngle(id) = t.target {
                    Some(id)
                } else {
                    None
                }
            })
            .collect();
        let Some((_, set)) = self.document.characters.set(target) else {
            return;
        };
        let targets: Vec<_> = set
            .bones
            .iter()
            .map(|id| (*id, self.document.skeleton.bones[id].name.clone()))
            .collect();
        let mut changed = false;
        egui::CollapsingHeader::new("Bone mapping and limits")
            .default_open(self.art.character.preview.is_none())
            .show(ui, |ui| {
                if ui.button("Match unique bone names").clicked() {
                    self.art.character.mapping = self.document.match_retarget_bones(action, target);
                    changed = true;
                }
                for id in bones {
                    ui.horizontal(|ui| {
                        ui.label(&self.document.skeleton.bones[&id].name);
                        let mut selected = self.art.character.mapping.get(&id).copied();
                        egui::ComboBox::from_id_salt(("bone-map", id))
                            .selected_text(
                                selected
                                    .and_then(|id| targets.iter().find(|(i, _)| *i == id))
                                    .map_or("Map bone…", |(_, n)| n),
                            )
                            .show_ui(ui, |ui| {
                                changed |= ui
                                    .selectable_value(&mut selected, None, "Unmapped")
                                    .changed();
                                for (id, name) in &targets {
                                    changed |= ui
                                        .selectable_value(&mut selected, Some(*id), name)
                                        .changed();
                                }
                            });
                        if let Some(dest) = selected {
                            self.art.character.mapping.insert(id, dest);
                        } else {
                            self.art.character.mapping.remove(&id);
                        }
                    });
                }
                changed |= ui
                    .checkbox(
                        &mut self.art.character.bone_only,
                        "Bone motion only · exclude other channels",
                    )
                    .changed();
                changed |= ui
                    .checkbox(
                        &mut self.art.character.clamp,
                        "Clamp keys to target angle limits",
                    )
                    .changed();
            });
        if changed {
            self.art.character.preview = None;
        }
        let ready = match self
            .document
            .retarget_review(action, target, &self.art.character.mapping)
        {
            Ok(r) => {
                design::hint(
                    ui,
                    &format!(
                        "{} bones · {} excluded tracks · {} keys exceed limits",
                        r.bones.len(),
                        r.excluded_tracks,
                        r.clamped_keys
                    ),
                );
                (r.excluded_tracks == 0 || self.art.character.bone_only)
                    && (r.clamped_keys == 0 || self.art.character.clamp)
            }
            Err(e) => {
                design::hint(ui, &e.to_string());
                false
            }
        };
        if ui
            .add_enabled(
                ready && !self.action_open(),
                egui::Button::new("Preview retarget"),
            )
            .clicked()
            && let Err(e) = self.prepare_retarget_preview()
        {
            self.message = format!("{e:#}");
        }
        if self
            .art
            .character
            .preview
            .as_ref()
            .is_some_and(|p| p.revision != self.history.revision())
        {
            self.art.character.preview = None;
        }
    }
    pub(super) fn action_clips_timeline(&mut self, ui: &mut egui::Ui, shot: &Shot) {
        if ui.input(|i| i.key_pressed(egui::Key::Escape)) {
            self.art.character.clip_drag = None;
        }
        self.art.character.clip_rects.clear();
        let label = 150.;
        let width = (ui.available_width() - label - 20.).max(100.);
        let px = width / shot.count() as f32;
        let actions: Vec<_> = self.document.controls.actions.values().cloned().collect();
        if actions.is_empty() {
            design::hint(
                ui,
                "Create or capture an action, then place it at the playhead from Actions.",
            );
            return;
        }
        let origin = ui.cursor().min.x + label;
        ui.horizontal(|ui| {
            ui.add_space(label);
            ui.label(format!("{}", shot.start));
            ui.add_space((width - 70.).max(0.));
            ui.label(format!("{}", shot.end - 1));
        });
        for a in actions {
            let (rect, _) = ui.allocate_exact_size(Vec2::new(label + width, 34.), Sense::hover());
            let y = rect.center().y;
            let label = self
                .document
                .characters
                .set(a.owner.unwrap_or(0))
                .map(|(r, set)| format!("{} · {}\n{}", r.name, set.name, a.name))
                .unwrap_or_else(|| a.name.clone());
            let label_rect = Rect::from_min_max(rect.min, Pos2::new(origin - 6., rect.bottom()));
            ui.painter().with_clip_rect(label_rect).text(
                Pos2::new(rect.left() + 8., y),
                egui::Align2::LEFT_CENTER,
                &label,
                FontId::proportional(11.),
                MUTED,
            );
            let response = ui
                .interact(
                    label_rect,
                    egui::Id::unique(("clip-action-row", a.id)),
                    Sense::click(),
                )
                .on_hover_text(label);
            if response.clicked() {
                self.selected_action = Some(a.id);
                if self.controls_tab == super::controls_ui::PLACED_CLIPS_TAB {
                    self.controls_tab = 0;
                }
            }
            ui.painter().rect_filled(
                Rect::from_min_max(
                    Pos2::new(origin, rect.top() + 2.),
                    Pos2::new(origin + width, rect.bottom() - 2.),
                ),
                3.,
                design::BACKGROUND,
            );
            let clips: Vec<_> = self
                .document
                .controls
                .clips
                .values()
                .filter(|c| c.action == a.id)
                .cloned()
                .collect();
            for source in clips {
                let c = self
                    .art
                    .character
                    .clip_drag
                    .as_ref()
                    .filter(|g| g.before.id == source.id)
                    .map_or(&source, |g| &g.candidate)
                    .clone();
                if c.end <= shot.start || c.start >= shot.end {
                    continue;
                }
                let bar = Rect::from_min_max(
                    Pos2::new(
                        origin + (c.start.max(shot.start) - shot.start) as f32 * px,
                        rect.top() + 5.,
                    ),
                    Pos2::new(
                        origin + (c.end.min(shot.end) - shot.start) as f32 * px,
                        rect.bottom() - 5.,
                    ),
                );
                self.art.character.clip_rects.insert(c.id, bar);
                let response = ui.interact(
                    bar,
                    egui::Id::unique(("action-clip", c.id)),
                    Sense::click_and_drag(),
                );
                let color = if self.selected_clip == Some(c.id) {
                    ACCENT
                } else {
                    Color32::from_rgb(54, 100, 94)
                };
                ui.painter().rect_filled(bar, 4., color);
                ui.painter().text(
                    bar.center(),
                    egui::Align2::CENTER_CENTER,
                    format!("{}–{} · {}×", c.start, c.end - 1, c.repeats),
                    FontId::proportional(11.),
                    Color32::WHITE,
                );
                for x in [bar.left() + 3., bar.right() - 3.] {
                    ui.painter().line_segment(
                        [
                            Pos2::new(x, bar.top() + 4.),
                            Pos2::new(x, bar.bottom() - 4.),
                        ],
                        Stroke::new(1., Color32::WHITE),
                    );
                }
                if response.clicked() {
                    self.select_action_clip(a.id, c.id);
                }
                if response.drag_started()
                    && let Some(p) = response.interact_pointer_pos()
                {
                    self.history.commit();
                    self.select_action_clip(a.id, c.id);
                    let p = ui.input(|i| i.pointer.press_origin()).unwrap_or(p);
                    self.art.character.clip_drag = Some(ClipDrag {
                        before: source.clone(),
                        origin: p.x,
                        candidate: source,
                        edge: if p.x - bar.left() < 7. {
                            -1
                        } else if bar.right() - p.x < 7. {
                            1
                        } else {
                            0
                        },
                    });
                }
            }
            let x = origin + (self.frame as f32 - shot.start as f32) * px;
            ui.painter().line_segment(
                [Pos2::new(x, rect.top()), Pos2::new(x, rect.bottom())],
                Stroke::new(1., design::AMBER),
            );
        }
        if ui.input(|i| i.key_pressed(egui::Key::Escape)) {
            self.art.character.clip_drag = None;
        }
        if let Some(g) = &mut self.art.character.clip_drag
            && let Some(p) = ui.input(|i| i.pointer.interact_pos())
        {
            let delta = ((p.x - g.origin) / px).round() as i64;
            let b = &g.before;
            let c = &mut g.candidate;
            match g.edge {
                -1 => c.start = (b.start as i64 + delta).clamp(0, b.end as i64 - 1) as u32,
                1 => {
                    c.end =
                        (b.end as i64 + delta).clamp(b.start as i64 + 1, MAX_FRAME as i64) as u32
                }
                _ => {
                    let start = (b.start as i64 + delta)
                        .clamp(0, (MAX_FRAME - (b.end - b.start)) as i64)
                        as u32;
                    c.start = start;
                    c.end = start + (b.end - b.start);
                }
            }
        }
        if self.art.character.clip_drag.is_some() && ui.input(|i| i.pointer.any_released()) {
            let g = self.art.character.clip_drag.take().unwrap();
            let mut c = self.document.controls.clone();
            c.clips.insert(g.candidate.id, g.candidate);
            self.edit("Arrange action clip", Edit::SetControls(Box::new(c)));
        }
        design::hint(
            ui,
            "Drag to move · edges trim · Escape cancels · mixing and repeats in Actions",
        );
    }
}
