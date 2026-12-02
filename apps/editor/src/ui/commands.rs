//! Shared menu/shortcut availability and invocation. Mutations use existing engine commands.
use super::*;
use panels::PanelId;

enum BrushSize {
    Raster,
    Ink,
    Stroke,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Command {
    New,
    Open,
    Save,
    SaveAs,
    CloseTab,
    Undo,
    Redo,
    Duplicate,
    Delete,
    NewGroup,
    NewDrawing,
    NewRaster,
    Brush,
    DecreaseBrushSize,
    IncreaseBrushSize,
    Import,
    Export,
    Shot,
    Play,
    KeyPose,
    Fit,
    Setup,
    Animate,
    Channels,
    Graph,
    Exposures,
    ActionClips,
    Bones,
    Weights,
    Cages,
    Panel(PanelId),
    ResetLayout,
    Guide,
    Academy,
    Shortcuts,
    SearchCommands,
    Recovery,
    Information,
    GpuPreview,
    CpuPreview,
}
impl Command {
    pub fn label(self) -> &'static str {
        match self {
            Self::New => "New",
            Self::Open => "Open…",
            Self::Save => "Save",
            Self::SaveAs => "Save As…",
            Self::CloseTab => "Close Document",
            Self::Undo => "Undo",
            Self::Redo => "Redo",
            Self::Duplicate => "Duplicate Layers",
            Self::Delete => "Delete Selection",
            Self::NewGroup => "New Group",
            Self::NewDrawing => "New Drawing Layer",
            Self::NewRaster => "New Paint Layer",
            Self::Brush => "Brush",
            Self::DecreaseBrushSize => "Decrease Brush or Stroke Size",
            Self::IncreaseBrushSize => "Increase Brush or Stroke Size",
            Self::Import => "Import…",
            Self::Export => "Export Animation…",
            Self::Shot => "Project Settings…",
            Self::Play => "Play / Stop",
            Self::KeyPose => "Insert Pose Keys",
            Self::Fit => "Fit Canvas",
            Self::Setup => "Setup",
            Self::Animate => "Animate",
            Self::Channels => "Channels",
            Self::Graph => "Motion Graph",
            Self::Exposures => "Exposures",
            Self::ActionClips => "Action Clips",
            Self::Bones => "Show Bones",
            Self::Weights => "Show Weights",
            Self::Cages => "Show Deformers",
            Self::Panel(p) => p.label(),
            Self::ResetLayout => "Restore Default Layout",
            Self::Guide => "Workflow Guide",
            Self::Academy => "Learning Academy…",
            Self::Shortcuts => "Keyboard Shortcuts",
            Self::SearchCommands => "Find a Command…",
            Self::Recovery => "Recovery Files…",
            Self::Information => "Project Information…",
            Self::GpuPreview => "GPU Preview",
            Self::CpuPreview => "CPU Preview",
        }
    }
    pub fn shortcut(self) -> Option<egui::KeyboardShortcut> {
        use egui::{Key, Modifiers as M};
        let (m, k) = match self {
            Self::New => (M::COMMAND, Key::N),
            Self::Open => (M::COMMAND, Key::O),
            Self::Save => (M::COMMAND, Key::S),
            Self::SaveAs => (M::COMMAND | M::SHIFT, Key::S),
            Self::CloseTab => (M::COMMAND, Key::W),
            Self::Undo => (M::COMMAND, Key::Z),
            Self::Redo => (M::COMMAND | M::SHIFT, Key::Z),
            Self::Duplicate => (M::COMMAND, Key::D),
            Self::Brush => (M::NONE, Key::B),
            Self::DecreaseBrushSize => (M::NONE, Key::OpenBracket),
            Self::IncreaseBrushSize => (M::NONE, Key::CloseBracket),
            Self::Export => (M::COMMAND, Key::E),
            Self::Shot => (M::COMMAND | M::SHIFT, Key::P),
            Self::Import => (M::COMMAND | M::SHIFT, Key::Y),
            Self::Panel(PanelId::Actions) => (M::COMMAND, Key::K),
            Self::Panel(PanelId::Tools) => (M::COMMAND | M::SHIFT, Key::E),
            Self::Panel(PanelId::Layers) => (M::COMMAND | M::SHIFT, Key::K),
            Self::Panel(PanelId::Library) => (M::COMMAND | M::SHIFT, Key::L),
            Self::Play => (M::NONE, Key::Space),
            Self::KeyPose => (M::NONE, Key::K),
            Self::Fit => (M::NONE, Key::Home),
            Self::SearchCommands => (M::COMMAND, Key::Slash),
            Self::Shortcuts => (M::NONE, Key::F1),
            _ => return None,
        };
        Some(egui::KeyboardShortcut::new(m, k))
    }
    pub fn repeats(self) -> bool {
        matches!(
            self,
            Self::DecreaseBrushSize | Self::IncreaseBrushSize | Self::Undo | Self::Redo
        )
    }
}

/// Match the requested chord exactly so a tool letter cannot fire with another modifier.
pub(super) fn consume_binding(
    ctx: &egui::Context,
    binding: egui::KeyboardShortcut,
    repeats: bool,
) -> bool {
    ctx.input_mut(|input| {
        let mut pressed = false;
        input.events.retain(|event| {
            let matches = matches!(event, egui::Event::Key {
                key,
                pressed: true,
                repeat,
                modifiers,
                ..
            } if *key == binding.logical_key
                && (repeats || !repeat)
                && modifiers.matches_exact(binding.modifiers));
            pressed |= matches;
            !matches
        });
        pressed
    })
}
pub(super) const SHORTCUTS: &[Command] = &[
    Command::SaveAs,
    Command::Redo,
    Command::New,
    Command::Open,
    Command::Save,
    Command::CloseTab,
    Command::Undo,
    Command::Duplicate,
    Command::Panel(PanelId::Tools),
    Command::Panel(PanelId::Layers),
    Command::Panel(PanelId::Library),
    Command::Shot,
    Command::Import,
    Command::Export,
    Command::Panel(PanelId::Actions),
    Command::Play,
    Command::KeyPose,
    Command::Fit,
    Command::Brush,
    Command::DecreaseBrushSize,
    Command::IncreaseBrushSize,
    Command::SearchCommands,
    Command::Shortcuts,
];
/// The desktop and offline documentation consume the same menu definitions.
pub(super) const MENUS: &[(&str, &[Command])] = &[
    (
        "File",
        &[
            Command::New,
            Command::Open,
            Command::CloseTab,
            Command::Save,
            Command::SaveAs,
            Command::Import,
            Command::Shot,
            Command::Export,
            Command::Information,
        ],
    ),
    (
        "Edit",
        &[
            Command::Undo,
            Command::Redo,
            Command::Duplicate,
            Command::Delete,
        ],
    ),
    (
        "Draw",
        &[
            Command::NewGroup,
            Command::NewDrawing,
            Command::NewRaster,
            Command::Brush,
            Command::DecreaseBrushSize,
            Command::IncreaseBrushSize,
            Command::Panel(PanelId::Style),
            Command::Panel(PanelId::Library),
        ],
    ),
    (
        "Bone",
        &[
            Command::Panel(PanelId::Actions),
            Command::Panel(PanelId::Characters),
            Command::Bones,
            Command::Weights,
            Command::Cages,
        ],
    ),
    (
        "Animation",
        &[
            Command::Play,
            Command::KeyPose,
            Command::Setup,
            Command::Animate,
            Command::Channels,
            Command::Graph,
            Command::Exposures,
            Command::ActionClips,
        ],
    ),
    (
        "View",
        &[
            Command::Fit,
            Command::GpuPreview,
            Command::CpuPreview,
            Command::Bones,
            Command::Weights,
            Command::Cages,
        ],
    ),
];
pub(super) const HELP: &[Command] = &[
    Command::SearchCommands,
    Command::Academy,
    Command::Guide,
    Command::Shortcuts,
    Command::Recovery,
];

#[derive(Clone, Copy, PartialEq, Eq)]
enum PickerEntry {
    Command(Command),
    Tool(tools::ToolId),
}

impl PickerEntry {
    fn label(self) -> &'static str {
        match self {
            Self::Command(c) => c.label(),
            Self::Tool(id) => tools::definition(id).name,
        }
    }

    fn shortcut(self, ctx: &egui::Context) -> String {
        match self {
            Self::Command(c) => c.shortcut().map(|key| ctx.format_shortcut(&key)),
            Self::Tool(id) => tools::definition(id).key.map(|key| key.name().to_owned()),
        }
        .unwrap_or_default()
    }
}

impl Lab {
    pub(super) fn command_picker(&mut self, ctx: &egui::Context) {
        let Some(mut query) = self.desktop.command_query.take() else {
            return;
        };
        let mut entries = Vec::new();
        for c in MENUS
            .iter()
            .flat_map(|(_, items)| items.iter().copied())
            .chain(PanelId::ALL.map(Command::Panel))
            .chain([Command::ResetLayout])
            .chain(HELP.iter().copied())
            .filter(|c| *c != Command::SearchCommands)
        {
            let entry = PickerEntry::Command(c);
            if !entries.contains(&entry) {
                entries.push(entry);
            }
        }
        entries.extend(tools::TOOLS.iter().map(|tool| PickerEntry::Tool(tool.id)));
        let response = egui::Modal::new(egui::Id::unique("find-command")).show(ctx, |ui| {
            ui.set_width(460.);
            ui.heading("Find a Command");
            let enter = ui.input(|input| input.key_pressed(egui::Key::Enter));
            let search = ui.add(
                egui::TextEdit::singleline(&mut query)
                    .desired_width(f32::INFINITY)
                    .hint_text("Search for a tool, command or shortcut"),
            );
            if std::mem::take(&mut self.desktop.focus_command_query) {
                search.request_focus();
            }
            let use_first = enter && (search.has_focus() || search.lost_focus());
            let query = query.trim().to_lowercase();
            let mut matches = entries
                .into_iter()
                .filter_map(|entry| {
                    let label = entry.label().to_lowercase();
                    let shortcut = entry.shortcut(ctx);
                    let key = shortcut.to_lowercase();
                    let combined = format!("{label} {key}");
                    query
                        .split_whitespace()
                        .all(|part| combined.contains(part))
                        .then(|| {
                            let rank = if query == label || query == key {
                                0
                            } else if label.starts_with(&query) {
                                1
                            } else {
                                2
                            };
                            (rank, entry, shortcut)
                        })
                })
                .collect::<Vec<_>>();
            matches.sort_by_key(|(rank, _, _)| *rank);
            let mut chosen = None;
            egui::ScrollArea::vertical()
                .max_height(320.)
                .show(ui, |ui| {
                    if matches.is_empty() {
                        ui.label("No matching commands");
                    }
                    for (_, entry, shortcut) in matches {
                        let reason = match entry {
                            PickerEntry::Command(c) => self.command_reason(c).map(str::to_owned),
                            PickerEntry::Tool(id) => self.desktop_tool_reason(id),
                        };
                        let button = egui::Button::new(entry.label())
                            .shortcut_text(shortcut)
                            .min_size(Vec2::new(ui.available_width(), 25.));
                        let row = ui.add_enabled(reason.is_none(), button);
                        if let Some(reason) = reason {
                            row.on_disabled_hover_text(reason);
                        } else if row.clicked()
                            || (use_first && chosen.is_none() && !query.is_empty())
                        {
                            chosen = Some(entry);
                        }
                    }
                });
            chosen
        });
        if let Some(entry) = response.inner {
            match entry {
                PickerEntry::Command(c) => self.invoke_command(c, ctx),
                PickerEntry::Tool(id) => self.activate_desktop_tool(id),
            };
        } else if !response.should_close() {
            self.desktop.command_query = Some(query);
        }
    }

    fn brush_size(&self) -> Option<BrushSize> {
        use tools::ToolId;
        match self.current_desktop_tool() {
            ToolId::RasterPaint | ToolId::RasterErase => Some(BrushSize::Raster),
            ToolId::Ink => Some(BrushSize::Ink),
            ToolId::Freehand | ToolId::Pen | ToolId::Rectangle | ToolId::Ellipse => {
                Some(BrushSize::Stroke)
            }
            _ => None,
        }
    }

    fn adjust_brush_size(&mut self, increase: bool) {
        let (size, limit) = match self.brush_size() {
            Some(BrushSize::Raster) => (&mut self.art.raster.brush.diameter, 512.),
            Some(BrushSize::Ink) => (&mut self.art.brush.diameter, 200.),
            Some(BrushSize::Stroke) => (&mut self.art.width, 200.),
            None => return,
        };
        let step = (*size * 0.15).max(1.);
        *size = (*size + if increase { step } else { -step }).clamp(0.1, limit);
        self.message = format!("Size {:.1} px", *size);
    }

    fn brush_tool(&self) -> tools::ToolId {
        if self
            .selected
            .and_then(|id| self.document.root.find(id))
            .is_some_and(|node| matches!(node.content, Content::Raster { .. }))
        {
            tools::ToolId::RasterPaint
        } else {
            tools::ToolId::Ink
        }
    }

    pub(super) fn command_reason(&self, c: Command) -> Option<&'static str> {
        use Command::*;
        match c {
            Undo if self.history.undo_label().is_none() => Some("Nothing to undo"),
            Redo if self.history.redo_label().is_none() => Some("Nothing to redo"),
            Delete
                if self.selected.is_none()
                    && self.selected_bone.is_none()
                    && self.selected_keys.is_empty() =>
            {
                Some("Select an item first")
            }
            Duplicate if self.selected.is_none() => Some("Select a layer or group first"),
            Duplicate if self.selected == Some(self.document.root.id) => {
                Some("The document root cannot be duplicated")
            }
            Play if self.setup && !self.art.sheet.open => Some("Switch to Animate"),
            Play if self.pending_cell_edit() => Some("Finish or cancel the drawing first"),
            KeyPose if self.action_open() && self.setup => {
                Some("Action drafts use animation frames")
            }
            KeyPose if self.setup => Some("Switch to Animate"),
            KeyPose if self.bone_pose.is_empty() => Some("Add bones before inserting pose keys"),
            Brush | DecreaseBrushSize | IncreaseBrushSize | Duplicate | KeyPose
                if self.pending_cell_edit() =>
            {
                Some("Finish or cancel the drawing first")
            }
            DecreaseBrushSize | IncreaseBrushSize if self.brush_size().is_none() => {
                Some("Choose a drawing, paint or eraser tool")
            }
            Export if self.export_job.is_some() || self.media_ui.worker.is_some() => {
                Some("An output job is running")
            }
            NewGroup | NewDrawing if self.action_open() => {
                Some("Finish or cancel the action draft first")
            }
            NewRaster if !self.setup => Some("Switch to Setup to create a paint layer"),
            NewRaster if self.action_open() || self.pending_cell_edit() => {
                Some("Finish the active draft first")
            }
            NewDrawing if !self.art.draft.is_empty() => {
                Some("Finish or cancel the current drawing")
            }
            Setup if self.action_open() => Some("Setup is unavailable inside an action draft"),
            Exposures | ActionClips if self.action_open() => {
                Some("Finish or cancel the action draft first")
            }
            _ => None,
        }
    }
    pub(super) fn command_checked(&self, c: Command) -> bool {
        use Command::*;
        match c {
            Setup => self.setup,
            Animate => !self.setup,
            GpuPreview => self.backend == Backend::Gpu,
            CpuPreview => self.backend == Backend::Cpu,
            Bones => self.overlays,
            Weights => self.weights,
            Cages => self.show_cages,
            Channels => !self.show_graph && !self.art.sheet.open && !self.art.character.clips,
            Graph => self.show_graph,
            Exposures => self.art.sheet.open,
            ActionClips => self.art.character.clips,
            Panel(p) => {
                self.workspace.prefs.desktop.state(p).placement != panels::Placement::Hidden
            }
            _ => false,
        }
    }
    pub(super) fn invoke_command(&mut self, c: Command, ctx: &egui::Context) -> bool {
        if let Some(reason) = self.command_reason(c) {
            self.message = reason.into();
            return false;
        }
        use Command::*;
        match c {
            New => self.request(Intent::New, ctx),
            Open => self.open_dialog(ctx),
            Save | SaveAs => {
                if let Err(e) = self.save(c == SaveAs) {
                    self.message = format!("{e:#}");
                }
            }
            CloseTab => self.request(Intent::CloseTab, ctx),
            Undo => self.undo(false),
            Redo => self.undo(true),
            Duplicate => self.duplicate_layer_selection(false),
            Delete => {
                if self.timeline_ui.focused && !self.selected_keys.is_empty() {
                    self.change_keys(KeyOperation::Delete);
                } else if self.rig_tab && self.selected_bone.is_some() {
                    self.delete_bone();
                } else {
                    self.delete_layer_selection();
                }
            }
            NewGroup => {
                self.history.commit();
                let parent = self
                    .selected
                    .filter(|id| {
                        self.document
                            .root
                            .find(*id)
                            .is_some_and(|n| n.children().is_ok())
                    })
                    .or_else(|| {
                        self.selected
                            .and_then(|n| self.document.parent_of(n).map(|p| p.0))
                    })
                    .unwrap_or(self.document.root.id);
                if self.edit(
                    "New group",
                    Edit::NewGroup {
                        parent,
                        name: "Group".into(),
                    },
                ) {
                    self.selected = self
                        .document
                        .root
                        .find(parent)
                        .and_then(|n| n.children().ok())
                        .and_then(|c| c.last())
                        .map(|n| n.id);
                    self.workspace.collapsed.remove(&parent);
                    self.art.target = self.selected;
                    self.sync_layer_selection();
                }
            }
            NewDrawing => self.create_drawing(),
            NewRaster => {
                if self.create_raster_layer() {
                    self.activate_desktop_tool(tools::ToolId::RasterPaint);
                }
            }
            Brush => return self.activate_desktop_tool(self.brush_tool()),
            DecreaseBrushSize | IncreaseBrushSize => {
                self.adjust_brush_size(c == IncreaseBrushSize);
            }
            Import => {
                self.workspace.prefs.desktop.open(PanelId::Library);
                if let Some(path) = rfd::FileDialog::new()
                    .add_filter(
                        "Artwork / Media",
                        &[
                            "svg", "png", "psd", "riglab", "wav", "aif", "aiff", "mp3", "m4a",
                            "aac", "flac", "ogg", "opus", "caf",
                        ],
                    )
                    .pick_file()
                {
                    self.start_media_preview(path);
                }
            }
            Export => {
                self.export_options = crate::sequence::ExportOptions::for_document(&self.document);
                self.show_export = true;
            }
            Shot => {
                self.shot_draft = self.document.animation.shot.clone();
                self.canvas_draft = [self.document.width, self.document.height];
                self.show_shot = true;
            }
            Play => {
                self.history.commit();
                if self.art.sheet.open {
                    self.setup = false;
                    self.art.trace.mode = super::onion_ui::TraceMode::Off;
                }
                self.playing = !self.playing;
                self.play_clock = None;
            }
            KeyPose => self.key(),
            Fit => {
                self.desktop.fit_scale = None;
                self.zoom = 1.;
                self.pan = Vec2::ZERO;
            }
            Setup | Animate => {
                self.cancel_point_gesture();
                self.cancel_mesh_gesture();
                self.finish_transform();
                self.history.commit();
                self.rigging_ui.test_pose.clear();
                self.rigging_ui.test_drag = None;
                if self.rig_test_active() {
                    self.workspace.prefs.page = workspace::Page::Properties;
                }
                self.setup = c == Setup;
                self.playing = false;
                self.play_clock = None;
                self.desktop.active = tools::ToolId::SelectShape;
                self.tool = Tool::Select;
                self.scene_ui.pan_camera = false;
            }
            Channels | Graph | Exposures | ActionClips => {
                self.history.commit();
                self.clear_timeline_gestures();
                self.show_graph = c == Graph;
                self.art.character.clips = c == ActionClips;
                self.art.sheet.open = c == Exposures;
                self.art.sheet.focused = false;
                if c == Exposures {
                    self.open_sheet();
                }
                self.workspace.prefs.desktop.open(PanelId::Timeline);
            }
            GpuPreview => self.backend = Backend::Gpu,
            CpuPreview => self.backend = Backend::Cpu,
            Bones => self.overlays = !self.overlays,
            Weights => self.weights = !self.weights,
            Cages => self.show_cages = !self.show_cages,
            Panel(id) => {
                self.workspace.prefs.desktop.open(id);
                self.focus_layout_panel(id);
            }
            ResetLayout => {
                self.workspace.prefs.desktop = Default::default();
                self.workspace.prefs.timeline_height = 220.;
                self.workspace.layout_epoch += 1;
            }
            Guide | Shortcuts | Information => {
                self.workspace.guide = true;
                self.workspace.guide_tab = if c == Shortcuts {
                    2
                } else if c == Information {
                    3
                } else {
                    0
                };
            }
            SearchCommands => {
                self.desktop.command_query = Some(String::new());
                self.desktop.focus_command_query = true;
            }
            Academy => {
                self.message = match super::documentation::open_academy() {
                    Ok(()) => "Opened the offline Learning Academy".into(),
                    Err(e) => format!("Learning Academy: {e:#}"),
                };
            }
            Recovery => {
                if let Some(store) = &self.recovery {
                    match store.scan() {
                        Ok(scan) => {
                            self.recovery_candidates = scan.candidates;
                            self.recovery_problems = scan.problems;
                            self.show_recovery = true;
                        }
                        Err(e) => self.message = format!("{e:#}"),
                    }
                }
            }
        }
        true
    }
    pub(super) fn command_item(&mut self, ui: &mut egui::Ui, c: Command) {
        let reason = self.command_reason(c);
        let mut label = c.label().to_owned();
        if matches!(c, Command::Undo) {
            label = format!("Undo {}", self.history.undo_label().unwrap_or(""));
        }
        let shortcut = c
            .shortcut()
            .map(|s| ui.ctx().format_shortcut(&s))
            .unwrap_or_default();
        let button = egui::Button::new(label)
            .shortcut_text(shortcut)
            .selected(self.command_checked(c));
        let response = ui.add_enabled(reason.is_none(), button);
        if let Some(reason) = reason {
            response.clone().on_disabled_hover_text(reason);
        }
        self.desktop
            .commands
            .insert(format!("{c:?}"), response.rect);
        if response.clicked() {
            self.invoke_command(c, ui.ctx());
            ui.close();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn verified_menu_bindings_are_distinct_and_keep_file_conventions() {
        let bindings = SHORTCUTS
            .iter()
            .filter_map(|c| c.shortcut())
            .collect::<Vec<_>>();
        for (i, b) in bindings.iter().enumerate() {
            assert!(!bindings[..i].contains(b));
        }
        assert_eq!(
            Command::Export.shortcut().unwrap(),
            egui::KeyboardShortcut::new(egui::Modifiers::COMMAND, egui::Key::E)
        );
        assert_eq!(
            Command::Shot.shortcut().unwrap(),
            egui::KeyboardShortcut::new(
                egui::Modifiers::COMMAND | egui::Modifiers::SHIFT,
                egui::Key::P
            )
        );
        assert_eq!(
            Command::Fit.shortcut().unwrap().logical_key,
            egui::Key::Home
        );
        assert_eq!(
            Command::Duplicate.shortcut(),
            Some(egui::KeyboardShortcut::new(
                egui::Modifiers::COMMAND,
                egui::Key::D
            ))
        );
        for tool in tools::TOOLS {
            if let Some(key) = tool.key {
                assert!(
                    !bindings.contains(&egui::KeyboardShortcut::new(egui::Modifiers::NONE, key))
                );
            }
        }
    }
}
