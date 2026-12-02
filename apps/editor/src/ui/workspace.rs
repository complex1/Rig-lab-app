use super::*;
use design::Icon;
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub(crate) enum Workspace {
    Draw,
    Rig,
    Animate,
    Scene,
    Deliver,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub(super) enum Page {
    Drawing,
    Effects,
    Assets,
    Properties,
    Rigging,
    RigTest,
    Controls,
    Characters,
    Motion,
    Audio,
    Camera,
    Tracking,
    Output,
    Queue,
}
impl Workspace {
    pub const ALL: [Self; 5] = [
        Self::Draw,
        Self::Rig,
        Self::Animate,
        Self::Scene,
        Self::Deliver,
    ];
    pub fn label(self) -> &'static str {
        match self {
            Self::Draw => "Draw",
            Self::Rig => "Rig",
            Self::Animate => "Animate",
            Self::Scene => "Scene",
            Self::Deliver => "Deliver",
        }
    }
    pub fn icon(self) -> Icon {
        match self {
            Self::Draw => Icon::Pen,
            Self::Rig => Icon::Bone,
            Self::Animate => Icon::Key,
            Self::Scene => Icon::Camera,
            Self::Deliver => Icon::Export,
        }
    }
    pub(super) fn pages(self) -> &'static [(Page, &'static str)] {
        match self {
            Self::Draw => &[
                (Page::Drawing, "Drawing"),
                (Page::Effects, "Effects"),
                (Page::Assets, "Assets"),
                (Page::Properties, "Properties"),
            ],
            Self::Rig => &[
                (Page::Rigging, "Skeleton"),
                (Page::Properties, "Binding"),
                (Page::RigTest, "Test pose"),
                (Page::Characters, "Characters"),
                (Page::Controls, "Controls"),
                (Page::Motion, "Deform"),
            ],
            Self::Animate => &[
                (Page::Properties, "Properties"),
                (Page::Effects, "Effects"),
                (Page::Controls, "Actions"),
                (Page::Motion, "Motion"),
                (Page::Audio, "Audio"),
            ],
            Self::Scene => &[
                (Page::Camera, "Camera"),
                (Page::Effects, "Effects"),
                (Page::Tracking, "Tracking"),
            ],
            Self::Deliver => &[(Page::Output, "Output"), (Page::Queue, "Render queue")],
        }
    }
    pub fn hint(self) -> &'static str {
        match self {
            Self::Draw => "Import or draw artwork / organize layers / refine styles",
            Self::Rig => "Build the skeleton / bind artwork / test controls",
            Self::Animate => "Choose a frame / pose or edit / insert keys / play",
            Self::Scene => "Frame the shot / arrange depth / review tracking",
            Self::Deliver => "Choose output / review range / render a snapshot",
        }
    }
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub(super) struct Preferences {
    pub version: u8,
    #[serde(default)]
    pub setup: bool,
    pub workspace: Workspace,
    pub page: Page,
    pub left_width: f32,
    pub right_width: f32,
    pub timeline_height: f32,
    #[serde(default)]
    pub desktop: super::panels::Layout,
    #[serde(default)]
    pub saved_layouts: std::collections::BTreeMap<String, super::panels::SavedLayout>,
}
impl Default for Preferences {
    fn default() -> Self {
        Self {
            version: 1,
            setup: false,
            workspace: Workspace::Animate,
            page: Page::Properties,
            left_width: 220.,
            right_width: 340.,
            timeline_height: 220.,
            desktop: Default::default(),
            saved_layouts: Default::default(),
        }
    }
}
impl Preferences {
    pub fn valid(&self) -> bool {
        self.desktop.valid()
            && self.saved_layouts.len() <= 16
            && self.saved_layouts.iter().all(|(name, s)| {
                !name.trim().is_empty()
                    && name.len() <= 80
                    && s.layout.valid()
                    && s.timeline_height.is_finite()
                    && (170. ..=480.).contains(&s.timeline_height)
            })
            && self.version == 1
            && self.workspace.pages().iter().any(|p| p.0 == self.page)
            && self.left_width.is_finite()
            && (180. ..=320.).contains(&self.left_width)
            && self.right_width.is_finite()
            && (290. ..=440.).contains(&self.right_width)
            && self.timeline_height.is_finite()
            && (170. ..=480.).contains(&self.timeline_height)
    }
    fn path() -> PathBuf {
        project_io::default_recovery_directory()
            .parent()
            .unwrap()
            .join("Preferences/workspace-v1.json")
    }
    fn load() -> Self {
        Self::load_at(&Self::path())
    }
    fn load_at(path: &Path) -> Self {
        std::fs::read(path)
            .ok()
            .and_then(|b| serde_json::from_slice::<Self>(&b).ok())
            .map(|mut p| {
                p.desktop.migrate();
                for s in p.saved_layouts.values_mut() {
                    s.layout.migrate();
                }
                p
            })
            .filter(Self::valid)
            .unwrap_or_default()
    }
    pub(super) fn save(&self) -> Result<()> {
        self.save_at(&Self::path())
    }
    fn save_at(&self, path: &Path) -> Result<()> {
        ensure!(self.valid(), "Invalid workspace preferences");
        std::fs::create_dir_all(path.parent().unwrap())?;
        let temp = path.with_extension(format!("{}.tmp", uuid::Uuid::new_v4()));
        use std::io::Write;
        let mut f = std::fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&temp)?;
        let result = (|| -> Result<()> {
            f.write_all(&serde_json::to_vec_pretty(self)?)?;
            f.sync_all()?;
            drop(f);
            std::fs::rename(&temp, path)?;
            Ok(())
        })();
        if result.is_err() {
            let _ = std::fs::remove_file(temp);
        }
        result
    }
}
pub(super) struct WorkspaceUi {
    pub prefs: Preferences,
    pub search: String,
    pub last_selection: Option<Id>,
    pub reveal_selection: bool,
    pub collapsed: std::collections::BTreeSet<Id>,
    pub selected_tracks: bool,
    pub guide: bool,
    pub guide_tab: usize,
    pub sample: f32,
    pub sample_toggle: bool,
    pub persist: bool,
    pub layout_epoch: u32,
}
impl WorkspaceUi {
    pub fn new(options: &LaunchOptions) -> Self {
        let mut prefs = if options.smoke_path.is_some() {
            Preferences::default()
        } else {
            Preferences::load()
        };
        let explicit = options.start_setup
            || options.start_weights
            || options.controls
            || options.drawing
            || options.media
            || options.motion
            || options.scene
            || options.tracking
            || options.color
            || options.workspace.is_some();
        if explicit {
            prefs.setup = options.start_setup;
        }
        if options.start_setup {
            prefs.workspace = Workspace::Rig;
            prefs.page = Page::Rigging;
        }
        for (enabled, workspace, page) in [
            (
                options.controls,
                if options.start_setup {
                    Workspace::Rig
                } else {
                    Workspace::Animate
                },
                Page::Controls,
            ),
            (options.start_weights, Workspace::Rig, Page::Properties),
            (options.drawing, Workspace::Draw, Page::Drawing),
            (
                options.media,
                match options.media_tab {
                    2 => Workspace::Draw,
                    3 => Workspace::Deliver,
                    _ => Workspace::Animate,
                },
                match options.media_tab {
                    2 => Page::Assets,
                    3 => Page::Queue,
                    _ => Page::Audio,
                },
            ),
            (
                options.motion,
                if options.start_setup {
                    Workspace::Rig
                } else {
                    Workspace::Animate
                },
                Page::Motion,
            ),
            (options.scene, Workspace::Scene, Page::Camera),
            (options.tracking, Workspace::Scene, Page::Tracking),
            (options.color, Workspace::Deliver, Page::Output),
        ] {
            if enabled {
                prefs.workspace = workspace;
                prefs.page = page;
            }
        }
        if let Some(w) = options.workspace {
            prefs.workspace = w;
            prefs.page = w.pages()[0].0;
            prefs.setup = matches!(w, Workspace::Draw | Workspace::Rig);
        }
        Self {
            prefs,
            search: String::new(),
            last_selection: None,
            reveal_selection: false,
            collapsed: Default::default(),
            selected_tracks: false,
            guide: options.style_guide,
            guide_tab: if options.style_guide { 1 } else { 0 },
            sample: 0.65,
            sample_toggle: true,
            persist: options.smoke_path.is_none(),
            layout_epoch: 0,
        }
    }
}
impl Drop for WorkspaceUi {
    fn drop(&mut self) {
        if self.persist {
            let _ = self.prefs.save();
        }
    }
}

impl Lab {
    pub(crate) fn audit_workspaces(&mut self) -> Result<serde_json::Value> {
        let before = self.document.clone();
        let dirty = self.history.is_dirty();
        let undo = self.history.undo_label().map(str::to_owned);
        let original = (
            self.workspace.prefs.clone(),
            self.setup,
            self.tool,
            self.rig_tab,
            self.overlays,
            self.media_ui.tab,
            self.motion_ui.tab,
            self.message.clone(),
        );
        let mut routes = Vec::new();
        for w in Workspace::ALL {
            for &(page, _) in w.pages() {
                self.navigate(w, page, true);
                ensure!(
                    self.workspace.prefs.workspace == w && self.workspace.prefs.page == page,
                    "Workspace route mismatch"
                );
                let count = [
                    self.show_art,
                    self.show_controls,
                    self.show_motion,
                    self.show_media,
                    self.show_scene,
                    self.show_tracking,
                    self.show_color,
                ]
                .into_iter()
                .filter(|v| *v)
                .count();
                ensure!(
                    count
                        == if matches!(page, Page::Properties | Page::Rigging | Page::RigTest) {
                            0
                        } else {
                            1
                        },
                    "Multiple feature docks became active"
                );
                ensure!(
                    self.document == before
                        && self.history.is_dirty() == dirty
                        && self.history.undo_label().map(str::to_owned) == undo,
                    "Workspace navigation changed the project"
                );
                routes.push(serde_json::json!({"workspace":w.label(),"page":format!("{page:?}"),"single_dock":true,"project_unchanged":true}));
            }
        }
        self.workspace.prefs = original.0;
        self.setup = original.1;
        self.tool = original.2;
        self.rig_tab = original.3;
        self.overlays = original.4;
        self.media_ui.tab = original.5;
        self.motion_ui.tab = original.6;
        self.message = original.7;
        self.workspace_flags();
        Ok(
            serde_json::json!({"routes":routes,"navigation_preserves_document_history_and_ids":true,"physical_input_tested":false,"layout":"docked workspaces"}),
        )
    }
    pub(super) fn workspace_flags(&mut self) {
        let p = self.workspace.prefs.page;
        self.rig_tab = p == Page::Rigging;
        self.show_art = matches!(p, Page::Drawing | Page::Effects);
        self.show_controls = matches!(p, Page::Controls | Page::Characters);
        self.show_motion = p == Page::Motion;
        self.show_media = matches!(p, Page::Audio | Page::Assets | Page::Queue);
        self.show_scene = p == Page::Camera;
        self.show_tracking = p == Page::Tracking;
        self.show_color = p == Page::Output;
        if !self.show_art && self.tool == Tool::Drawing {
            self.tool = Tool::Select;
        }
        match p {
            Page::Assets => self.media_ui.tab = 2,
            Page::Queue => self.media_ui.tab = 3,
            Page::Audio if self.media_ui.tab > 1 && self.media_ui.tab != 4 => self.media_ui.tab = 0,
            _ => {}
        }
    }
    pub(super) fn navigate(&mut self, workspace: Workspace, page: Page, change_mode: bool) {
        if !workspace.pages().iter().any(|p| p.0 == page) {
            return;
        }
        if self.desktop.enabled {
            use super::panels::PanelId;
            let panel = match page {
                Page::Drawing | Page::Properties | Page::Rigging | Page::RigTest => PanelId::Style,
                Page::Effects => PanelId::Effects,
                Page::Assets => PanelId::Library,
                Page::Controls => PanelId::Actions,
                Page::Characters => PanelId::Characters,
                Page::Motion => PanelId::Deformation,
                Page::Audio => PanelId::Audio,
                Page::Camera => PanelId::Camera,
                Page::Tracking => PanelId::Tracking,
                Page::Output => PanelId::Output,
                Page::Queue => PanelId::Delivery,
            };
            self.workspace.prefs.desktop.open(panel);
        }
        self.scene_ui.focus_pick = false;
        self.scene_ui.tilt_drag = None;
        self.cancel_mesh_gesture();
        self.art.mesh.focused = false;
        self.cancel_point_gesture();
        self.finish_transform();
        self.clear_timeline_gestures();
        self.rigging_ui.test_drag = None;
        self.rigging_ui.test_pose.clear();
        self.history.commit();
        if change_mode || self.workspace.prefs.workspace != workspace {
            self.playing = false;
            self.play_clock = None;
        }
        if page != Page::Tracking {
            self.tracking_ui.cancel_seed();
        }
        self.workspace.prefs.workspace = workspace;
        self.workspace.prefs.page = page;
        if change_mode {
            self.setup = matches!(workspace, Workspace::Draw | Workspace::Rig);
        }
        if self.action_open() {
            self.setup = false;
        }
        if page == Page::RigTest && !self.action_open() {
            self.setup = true;
            self.playing = false;
            self.play_clock = None;
        }
        self.tool = if page == Page::Drawing {
            Tool::Drawing
        } else {
            Tool::Select
        };
        self.rig_tab = page == Page::Rigging;
        self.overlays = matches!(workspace, Workspace::Rig);
        self.show_cages = page == Page::Controls;
        if workspace == Workspace::Rig && page == Page::Motion {
            self.motion_ui.tab = 0;
        }
        self.workspace_flags();
        self.message = workspace.hint().into();
    }
    pub(super) fn inspector_dock(&mut self, ui: &mut egui::Ui) {
        let width = self
            .workspace
            .prefs
            .right_width
            .min((ui.available_width() * 0.31).max(290.));
        let panel = egui::Panel::right(("workspace-inspector", self.workspace.layout_epoch))
            .default_size(width)
            .size_range(290. ..=440.)
            .resizable(true)
            .frame(egui::Frame::new().fill(design::PANEL).inner_margin(12))
            .show(ui, |ui| {
                let workspace = self.workspace.prefs.workspace;
                ui.horizontal(|ui| {
                    let rect = ui.allocate_space(Vec2::splat(18.)).1;
                    design::paint_icon(ui.painter(), rect, workspace.icon(), design::TEAL);
                    ui.label(RichText::new(workspace.label()).strong().size(14.));
                });
                ui.horizontal_wrapped(|ui| {
                    for &(page, name) in workspace.pages() {
                        if ui
                            .selectable_label(self.workspace.prefs.page == page, name)
                            .clicked()
                        {
                            self.navigate(workspace, page, false);
                        }
                    }
                });
                ui.separator();
                egui::ScrollArea::vertical()
                    .id_salt(("workspace-scroll", self.workspace.prefs.page))
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        ui.push_id(self.document.document_id.clone(), |ui| {
                            match self.workspace.prefs.page {
                                Page::Properties if workspace == Workspace::Rig => {
                                    self.rig_binding_panel(ui)
                                }
                                Page::Properties => self.properties(ui),
                                Page::Rigging => {
                                    self.rig_setup_summary(ui);
                                    self.rig_inspector(ui);
                                }
                                Page::RigTest => self.rig_test_panel(ui),
                                Page::Drawing => self.drawing_panel(ui),
                                Page::Effects => self.effects_panel(ui),
                                Page::Controls => self.character_controls(ui),
                                Page::Characters => self.character_panel(ui),
                                Page::Motion => self.procedural_motion(ui),
                                Page::Audio | Page::Assets | Page::Queue => {
                                    self.production_media(ui)
                                }
                                Page::Camera => self.scene_panel(ui),
                                Page::Tracking => self.tracking_panel(ui),
                                Page::Output => self.color_panel(ui),
                            }
                        });
                    });
            });
        self.workspace.prefs.right_width = panel.response.rect.width().clamp(290., 440.);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn preferences_roundtrip_and_failed_replace_leave_existing_data_intact() {
        let dir = std::env::temp_dir().join(format!("rig-lab-ui-prefs-{}", uuid::Uuid::new_v4()));
        std::fs::create_dir(&dir).unwrap();
        let path = dir.join("workspace.json");
        let prefs = Preferences {
            workspace: Workspace::Rig,
            page: Page::Properties,
            setup: true,
            left_width: 210.,
            right_width: 330.,
            timeline_height: 250.,
            ..Default::default()
        };
        prefs.save_at(&path).unwrap();
        let read = Preferences::load_at(&path);
        assert!(
            read.valid()
                && read.workspace == Workspace::Rig
                && read.page == Page::Properties
                && read.setup
        );
        assert_eq!(read.right_width, 330.);
        let folder = dir.join("existing");
        std::fs::create_dir(&folder).unwrap();
        std::fs::write(folder.join("keep"), b"keep").unwrap();
        assert!(prefs.save_at(&folder).is_err());
        assert_eq!(std::fs::read(folder.join("keep")).unwrap(), b"keep");
        assert_eq!(std::fs::read_dir(&dir).unwrap().count(), 2);
        std::fs::write(&path, b"corrupt").unwrap();
        assert!(Preferences::load_at(&path).valid());
        std::fs::remove_dir_all(dir).unwrap();
    }
    #[test]
    fn every_workspace_has_a_valid_default_and_rejects_cross_workflow_pages() {
        for workspace in Workspace::ALL {
            let mut p = Preferences {
                workspace,
                page: workspace.pages()[0].0,
                ..Default::default()
            };
            assert!(p.valid());
            p.page = if workspace == Workspace::Deliver {
                Page::Rigging
            } else {
                Page::Queue
            };
            assert!(!p.valid());
        }
    }
    #[test]
    fn older_workspace_preferences_preserve_sizes_and_gain_default_panels() {
        let prefs = Preferences {
            left_width: 215.,
            right_width: 325.,
            timeline_height: 240.,
            ..Default::default()
        };
        let mut json = serde_json::to_value(&prefs).unwrap();
        json.as_object_mut().unwrap().remove("desktop");
        let read: Preferences = serde_json::from_value(json).unwrap();
        assert!(read.valid());
        assert_eq!(read.left_width, 215.);
        assert_eq!(read.right_width, 325.);
        assert_eq!(read.timeline_height, 240.);
        assert_eq!(
            read.desktop
                .state(super::super::panels::PanelId::Layers)
                .placement,
            super::super::panels::Placement::Docked
        );
    }
    #[test]
    fn w1_file_migrates_without_losing_bounds_or_collapsed_groups() {
        let dir = std::env::temp_dir().join(format!("w2-old-prefs-{}", uuid::Uuid::new_v4()));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("workspace.json");
        let mut value = serde_json::to_value(Preferences::default()).unwrap();
        value["desktop"]["version"] = 1.into();
        value["desktop"]["dock_width"] = 410.into();
        value["desktop"]["panels"]["Style"]["collapsed"] = true.into();
        for name in ["active", "collapsed", "order", "preset"] {
            value["desktop"].as_object_mut().unwrap().remove(name);
        }
        for state in value["desktop"]["panels"]
            .as_object_mut()
            .unwrap()
            .values_mut()
        {
            state.as_object_mut().unwrap().remove("slot");
        }
        value.as_object_mut().unwrap().remove("saved_layouts");
        std::fs::write(&path, serde_json::to_vec(&value).unwrap()).unwrap();
        let read = Preferences::load_at(&path);
        assert_eq!(read.desktop.version, 2);
        assert_eq!(read.desktop.dock_width, 410.);
        assert!(
            read.desktop
                .collapsed
                .contains(&super::super::panels::DockSlot::Inspector)
        );
        assert!(read.valid());
        std::fs::remove_dir_all(dir).unwrap();
    }
    #[test]
    fn named_layouts_roundtrip_with_their_active_tabs_and_requested_dimensions() {
        let dir = std::env::temp_dir().join(format!("w2-custom-prefs-{}", uuid::Uuid::new_v4()));
        let path = dir.join("workspace.json");
        let mut prefs = Preferences::default();
        let mut layout =
            super::super::panels::Layout::for_preset(super::super::panels::LayoutPreset::Animation);
        layout.dock_width = 415.;
        layout.style_height = 315.;
        prefs.saved_layouts.insert(
            "My animation desk".into(),
            super::super::panels::SavedLayout {
                layout,
                timeline_height: 330.,
            },
        );
        prefs.save_at(&path).unwrap();
        let read = Preferences::load_at(&path);
        let saved = &read.saved_layouts["My animation desk"];
        assert_eq!(saved.layout.dock_width, 415.);
        assert_eq!(saved.timeline_height, 330.);
        assert_eq!(
            saved
                .layout
                .selected(super::super::panels::DockSlot::Inspector),
            Some(super::super::panels::PanelId::Actions)
        );
        assert!(read.valid());
        std::fs::remove_dir_all(dir).unwrap();
    }
    #[test]
    fn malformed_and_future_preferences_cannot_break_layout() {
        let mut p = Preferences {
            right_width: f32::NAN,
            ..Default::default()
        };
        assert!(!p.valid());
        p.right_width = 10000.;
        assert!(!p.valid());
        p.right_width = 340.;
        p.version = 2;
        assert!(!p.valid());
    }
}
