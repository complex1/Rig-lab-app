mod animation_ui;
mod commands;
mod design;
mod desktop;
mod documentation;
pub(crate) use documentation::manifest as documentation_manifest;
mod layout_audit;
mod layout_ui;
mod panels;
mod tools;
mod workflow_audit;
mod workspace;
pub(crate) use workspace::Workspace;
mod art_ui;
mod assets_audit;
mod audio_browser_ui;
mod brush_audit;
mod brush_ui;
mod character_audit;
mod character_ui;
mod color_ui;
mod controls_ui;
mod delivery_audit;
mod delivery_ui;
mod drawing_audit;
mod effects_audit;
mod effects_ui;
mod fbf_audit;
mod fill_ui;
mod forms_audit;
mod graph_ui;
mod layers_audit;
mod layers_ui;
mod media_browser_ui;
mod media_expansion_audit;
mod media_expansion_ui;
mod media_ui;
mod motion_ui;
mod onion_ui;
mod points_ui;
mod raster_audit;
mod raster_ui;
mod rig_audit;
mod rig_ui;
mod rig_workflow_ui;
mod scene_ui;
mod sheet_ui;
mod shell;
mod spatial_audit;
mod spatial_ui;
mod tabs_ui;
mod text_audit;
mod text_ui;
mod texture_mesh_audit;
mod texture_mesh_ui;
mod timeline_audit;
mod timeline_ui;
mod topology_audit;
mod topology_ui;
mod tracking_audit;
mod tracking_ui;
mod transform_ui;
use crate::{import, picking, render, verify};
use animation_ui::{ExportJob, KeyDrag};
use anyhow::{Context, Result, ensure};
use eframe::{
    egui::{self, Color32, FontId, Pos2, Rect, RichText, Sense, Stroke, Vec2},
    egui_wgpu,
};
use project_io::{RecoveryCandidate, RecoveryStore};
use scene_core::kurbo::{Affine, Point, Shape};
use scene_core::*;
use std::{
    path::{Path, PathBuf},
    sync::mpsc::{self, Receiver},
    time::{Duration, Instant},
};

const ACCENT: Color32 = design::TEAL;
const MUTED: Color32 = design::SUBTLE;
#[derive(Clone, Copy, PartialEq)]
enum Backend {
    Gpu,
    Cpu,
}
#[derive(Clone, Copy)]
enum Drag {
    CameraPan {
        start: [f64; 2],
        position: [f64; 2],
        roll: f64,
        factor: f64,
    },
    CurveKnot(Id, u8),
    QuadCorner(Id, u8),
    EmitterCenter(Id),
    BoneTip(BoneId),
    MeshVertex(Id, Id),
    Pin(Id),
    IkGoal(Id),
    CorrectivePoint(Id, PointId),
    BoneHead(BoneId),
    NewBone {
        parent: Option<BoneId>,
        head: [f64; 2],
    },
    Pan,
}
#[derive(Clone, Copy, PartialEq)]
enum Tool {
    Select,
    Move,
    Rotate,
    Scale,
    Points,
    Bone,
    Weight,
    Corrective,
    Drawing,
}
#[derive(Clone)]
enum Intent {
    Open(PathBuf),
    New,
    Close,
    CloseTab,
    Recover(RecoveryCandidate),
}
struct SaveJob {
    document_id: String,
    revision: u64,
    result: Receiver<Result<()>>,
}

pub struct LaunchOptions {
    pub workspace: Option<workspace::Workspace>,
    pub style_guide: bool,
    pub path: Option<PathBuf>,
    pub smoke_path: Option<PathBuf>,
    pub recovery_directory: Option<PathBuf>,
    pub start_setup: bool,
    pub start_weights: bool,
    pub start_frame: Option<u32>,
    pub controls: bool,
    pub control_tab: usize,
    pub graph: bool,
    pub drawing: bool,
    pub art_tab: usize,
    pub onion: bool,
    pub media: bool,
    pub media_tab: usize,
    pub motion: bool,
    pub motion_tab: usize,
    pub scene: bool,
    pub world_view: bool,
    pub color: bool,
    pub tracking: bool,
    pub tracking_tab: usize,
}
pub struct Lab {
    text_engine: crate::text_engine::TextEngine,
    points_ui: points_ui::PointsUi,
    timeline_ui: timeline_ui::TimelineUi,
    rigging_ui: rig_workflow_ui::RiggingUi,
    transform_ui: transform_ui::TransformUi,
    workspace: workspace::WorkspaceUi,
    desktop: desktop::DesktopUi,
    document: Document,
    history: History,
    tabs: Vec<Option<tabs_ui::ProjectTab>>,
    active_tab: usize,
    audio_player: crate::audio_playback::AudioPlayer,
    show_color: bool,
    show_tracking: bool,
    tracking_ui: tracking_ui::TrackingUi,
    video_worker: Option<tracking_ui::VideoWorker>,
    close_after_tracking: bool,
    show_scene: bool,
    scene_ui: scene_ui::SceneUi,
    show_motion: bool,
    motion_ui: motion_ui::MotionUi,
    show_media: bool,
    media_ui: media_ui::MediaUi,
    state: egui_wgpu::RenderState,
    gpu: Option<render::Gpu>,
    gpu_id: Option<egui::TextureId>,
    cpu_image: Option<egui::TextureHandle>,
    backend: Backend,
    selected: Option<NodeId>,
    layers_ui: layers_ui::LayersUi,
    selected_bone: Option<BoneId>,
    show_controls: bool,
    show_art: bool,
    art: art_ui::DrawingUi,
    tablet: crate::tablet::TabletInput,
    controls_tab: usize,
    selected_action: Option<Id>,
    selected_clip: Option<Id>,
    selected_corrective: Option<Id>,
    selected_mesh: Option<Id>,
    selected_vertex: Option<Id>,
    selected_pin: Option<Id>,
    selected_ik: Option<Id>,
    ik_root: Option<Id>,
    show_cages: bool,
    show_graph: bool,
    graph_component: usize,
    selected_point: Option<(NodeId, PointId)>,
    bone_pose: BonePose,
    tool: Tool,
    rig_tab: bool,
    ik: bool,
    follow_weight_handles: bool,
    allowed_bones: std::collections::BTreeSet<BoneId>,
    setup: bool,
    overlays: bool,
    weights: bool,
    playing: bool,
    frame: f64,
    auto_key: bool,
    looping: bool,
    play_clock: Option<(Instant, u32)>,
    selected_keys: std::collections::BTreeSet<Id>,
    active_track: Option<Id>,
    key_drag: Option<KeyDrag>,
    key_offset: i64,
    key_snap: u32,
    key_interpolation: Interpolation,
    show_shot: bool,
    shot_draft: Shot,
    canvas_draft: [u16; 2],
    show_export: bool,
    export_options: crate::sequence::ExportOptions,
    export_job: Option<ExportJob>,
    delivery: delivery_ui::DeliveryUi,
    close_after_export: bool,
    pose: Pose,
    zoom: f32,
    pan: Vec2,
    bend_positive: bool,
    drag: Option<Drag>,
    file: Option<PathBuf>,
    saved_fingerprint: Option<String>,
    message: String,
    render_ms: f64,

    recovery: Option<RecoveryStore>,
    recovery_candidates: Vec<RecoveryCandidate>,
    recovery_problems: Vec<String>,
    show_recovery: bool,
    last_autosave: Instant,
    checkpoint_revision: Option<u64>,
    save_job: Option<SaveJob>,
    pending: Option<Intent>,
    recovered_from: Option<RecoveryCandidate>,
    allow_close: bool,
    smoke_path: Option<PathBuf>,
    smoke_requested: bool,
    smoke_started: Instant,
    paint_count: usize,
}

impl Lab {
    pub fn configure_canvas(&mut self, tool: Option<&str>, selection: Option<&str>) -> Result<()> {
        if let Some(selection) = selection {
            let mut matches = Vec::new();
            self.document.root.visit(0, &mut |n, _| {
                if n.name == selection || n.source_id == selection {
                    matches.push(n.id);
                }
            });
            ensure!(
                matches.len() == 1,
                "--select-layer needs one exact layer name or SVG ID"
            );
            self.selected = Some(matches[0]);
            self.selected_point = None;
        }
        if let Some(tool) = tool {
            self.choose_tool(match tool {
                "select" => Tool::Select,
                "move" => Tool::Move,
                "rotate" => Tool::Rotate,
                "scale" => Tool::Scale,
                "points" => Tool::Points,
                _ => anyhow::bail!("--tool needs select, move, rotate, scale, or points"),
            });
        }
        Ok(())
    }
    pub fn new(cc: &eframe::CreationContext<'_>, options: LaunchOptions) -> Result<Self> {
        let workspace_ui = workspace::WorkspaceUi::new(&options);
        let initial_setup =
            workspace_ui.prefs.setup || workspace_ui.prefs.page == workspace::Page::RigTest;
        let LaunchOptions {
            workspace: _,
            style_guide: _,
            path,
            smoke_path,
            recovery_directory,
            start_setup: _,
            start_weights,
            start_frame,
            controls,
            control_tab,
            graph,
            drawing,
            art_tab,
            onion,
            media,
            media_tab,
            motion,
            motion_tab,
            scene,
            world_view,
            color,
            tracking,
            tracking_tab,
        } = options;
        design::apply(&cc.egui_ctx);
        let (document, saved) = if let Some(path) = &path {
            read_document(path)?
        } else {
            (import::parse(import::DEMO, "Courier")?, true)
        };
        let file = path.filter(|path| saved && path.extension().is_some_and(|e| e == "riglab"));
        let saved_fingerprint = file
            .as_ref()
            .map(|p| project_io::fingerprint(p))
            .transpose()?;
        let mut selected = None;
        document.root.visit(0, &mut |node, _| {
            if node.source_id == "arm-sleeve" {
                selected = Some(node.id);
            }
        });
        if drawing {
            selected = if art_tab == 3 {
                document.artwork.effects.keys().next().copied()
            } else {
                document.artwork.drawings.iter().next().and_then(|(_, d)| {
                    d.sample(FrameTime::frame(
                        start_frame.unwrap_or(document.animation.shot.start),
                    ))
                })
            }
            .or(selected);
        }
        let selected_bone = selected
            .and_then(|id| document.skeleton.bindings.get(&id))
            .and_then(|binding| match binding {
                Binding::Rigid(id) => Some(*id),
                Binding::Weighted { allowed, .. } => allowed.last().copied(),
                Binding::LegacySpatial { lower, .. } => Some(*lower),
            })
            .or_else(|| document.skeleton.bones.keys().next().copied());
        let selected_point = if start_weights {
            selected
                .and_then(|id| document.root.find(id))
                .and_then(|node| {
                    let Content::Path { geometry, .. } = node.content else {
                        return None;
                    };
                    let g = &document.geometries[&geometry];
                    g.contours.first().map(|c| {
                        (
                            node.id,
                            c.segments
                                .first()
                                .and_then(|s| {
                                    if let SegmentKind::Cubic { to, .. } = s.kind {
                                        Some(to)
                                    } else {
                                        None
                                    }
                                })
                                .unwrap_or(c.start),
                        )
                    })
                })
        } else {
            None
        };
        let state = cc
            .wgpu_render_state
            .clone()
            .context("The editor requires the wgpu integration")?;
        let (recovery, message) = match RecoveryStore::new(
            &recovery_directory.unwrap_or_else(project_io::default_recovery_directory),
        ) {
            Ok(store) => (
                Some(store),
                "Workspace ready. Select a layer, or choose a workspace to begin.".into(),
            ),
            Err(error) => (
                None,
                format!("Recovery unavailable: {error:#}. Save your project normally."),
            ),
        };
        let scan = recovery
            .as_ref()
            .map(|store| store.scan())
            .transpose()?
            .unwrap_or_default();
        let show_recovery = !scan.candidates.is_empty() && smoke_path.is_none();
        let initial_frame = start_frame.unwrap_or(document.animation.shot.start).clamp(
            document.animation.shot.start,
            document.animation.shot.end - 1,
        );
        let pose = document.pose;
        let mut lab = Self {
            points_ui: Default::default(),
            tablet: crate::tablet::TabletInput::new(cc),
            layers_ui: Default::default(),
            timeline_ui: Default::default(),
            rigging_ui: Default::default(),
            transform_ui: transform_ui::TransformUi::default(),
            workspace: workspace_ui,
            desktop: Default::default(),
            tabs: vec![None],
            active_tab: 0,
            audio_player: Default::default(),
            show_color: color,
            show_tracking: tracking,
            tracking_ui: tracking_ui::TrackingUi::new(&document, tracking_tab),
            video_worker: None,
            close_after_tracking: false,
            show_scene: scene,
            scene_ui: scene_ui::SceneUi {
                camera_view: !world_view,
                plane: document.scene.planes.keys().next().copied(),
                ..Default::default()
            },
            show_motion: motion,
            motion_ui: motion_ui::MotionUi::new(&document, motion_tab),
            show_media: media,
            media_ui: media_ui::MediaUi::new(&document, media_tab),
            show_art: drawing,
            text_engine: crate::text_engine::TextEngine::new(true),
            art: {
                let mut a = art_ui::DrawingUi::default();
                a.raster.width = document.width.min(RASTER_MAX_DIMENSION);
                a.raster.height = document.height.min(RASTER_MAX_DIMENSION);
                a.tab = art_tab;
                a.onion = onion;
                a.drawing = document.artwork.drawings.keys().next().copied();
                a.target = a
                    .drawing
                    .and_then(|id| {
                        document.artwork.drawings[&id].sample(FrameTime::frame(initial_frame))
                    })
                    .or(Some(document.root.id));
                if let Some(style) = document.artwork.styles.values().next() {
                    a.load_style(style);
                }
                a
            },
            history: if saved {
                History::default()
            } else {
                History::unsaved()
            },
            state,
            gpu: None,
            gpu_id: None,
            cpu_image: None,
            backend: Backend::Gpu,
            selected_bone,
            show_controls: controls,
            controls_tab: control_tab.min(4),
            selected_action: document.controls.actions.keys().next().copied(),
            selected_clip: document.controls.clips.keys().next().copied(),
            selected_corrective: document.controls.correctives.keys().next().copied(),
            selected_mesh: document.controls.meshes.keys().next().copied(),
            selected_vertex: document
                .controls
                .meshes
                .values()
                .next()
                .and_then(|m| m.vertices.keys().nth(m.vertices.len() / 2).copied()),
            selected_pin: document.controls.pins.keys().next().copied(),
            selected_ik: document.controls.ik.keys().next().copied(),
            ik_root: None,
            show_cages: !drawing
                && !media
                && !motion
                && !scene
                && !tracking
                && !document.controls.meshes.is_empty(),
            show_graph: graph,
            graph_component: 0,
            bone_pose: document
                .evaluate_frame(FrameTime::frame(initial_frame))?
                .pose,
            allowed_bones: document.skeleton.bones.keys().copied().collect(),
            selected_point,
            tool: if drawing && art_tab == 0 {
                Tool::Drawing
            } else if start_weights {
                Tool::Weight
            } else {
                Tool::Select
            },
            rig_tab: !start_weights && !drawing && !media && !motion && !scene && !tracking,
            ik: true,
            follow_weight_handles: true,
            selected,
            setup: initial_setup,
            overlays: !drawing && !media && !motion && !scene && !tracking,
            weights: start_weights,
            playing: false,
            frame: initial_frame as f64,
            auto_key: true,
            looping: true,
            play_clock: None,
            selected_keys: if graph {
                document
                    .animation
                    .tracks
                    .values()
                    .filter(|t| {
                        matches!(
                            t.target,
                            Channel::IkPosition(_) | Channel::MeshVertex { .. }
                        )
                    })
                    .flat_map(|t| t.keys.iter())
                    .find(|k| matches!(k.interpolation, Interpolation::Bezier(_)))
                    .map(|k| std::collections::BTreeSet::from([k.id]))
                    .unwrap_or_default()
            } else {
                Default::default()
            },
            active_track: if graph {
                document
                    .animation
                    .tracks
                    .values()
                    .find(|t| {
                        matches!(
                            t.target,
                            Channel::IkPosition(_) | Channel::MeshVertex { .. }
                        ) && t
                            .keys
                            .iter()
                            .any(|k| matches!(k.interpolation, Interpolation::Bezier(_)))
                    })
                    .map(|t| t.id)
            } else {
                selected_bone
                    .and_then(|id| {
                        document
                            .animation
                            .track(&Channel::BoneAngle(id))
                            .map(|t| t.id)
                    })
                    .or_else(|| document.animation.tracks.keys().next().copied())
            },
            key_drag: None,
            key_offset: 1,
            key_snap: 1,
            key_interpolation: Interpolation::Smooth,
            show_shot: false,
            shot_draft: document.animation.shot.clone(),
            canvas_draft: [document.width, document.height],
            show_export: false,
            export_options: crate::sequence::ExportOptions::for_document(&document),
            export_job: None,
            delivery: delivery_ui::DeliveryUi::new(smoke_path.is_none()),
            close_after_export: false,
            pose,
            zoom: 1.,
            pan: Vec2::ZERO,
            bend_positive: false,
            drag: None,
            file,
            saved_fingerprint,
            message,
            render_ms: 0.,

            recovery,
            recovery_candidates: scan.candidates,
            recovery_problems: scan.problems,
            show_recovery,
            last_autosave: Instant::now(),
            checkpoint_revision: None,
            save_job: None,
            pending: None,
            recovered_from: None,
            allow_close: false,
            smoke_path,
            smoke_requested: false,
            smoke_started: Instant::now(),
            paint_count: 0,
            document,
        };
        lab.workspace_flags();
        lab.overlays = lab.workspace.prefs.workspace == Workspace::Rig;
        lab.show_cages = lab.workspace.prefs.page == workspace::Page::Controls;
        lab.initialize_tree();
        if lab.workspace.prefs.page == workspace::Page::Drawing {
            lab.tool = Tool::Drawing;
        }
        Ok(lab)
    }
    pub(crate) fn reset_launch_capture_clock(&mut self) {
        self.smoke_started = Instant::now();
        self.paint_count = 0;
        self.smoke_requested = false;
    }
    fn edit(&mut self, label: &str, edit: Edit) -> bool {
        if self.rig_test_active() {
            self.message =
                "Test pose is temporary. Return to Skeleton or Binding before editing the project."
                    .into();
            return false;
        }
        let channel = if self.setup {
            None
        } else {
            match &edit {
                Edit::SetVisible { node, visible } => {
                    Some((Channel::LayerVisible(*node), AnimValue::Bool(*visible)))
                }
                Edit::SetOpacity { node, opacity } => Some((
                    Channel::GroupOpacity(*node),
                    AnimValue::Scalar(*opacity as f64),
                )),
                Edit::SetFill {
                    node,
                    fill: Some(Paint::Solid(color)),
                } => Some((Channel::FillColor(*node), AnimValue::Color(*color))),
                _ => None,
            }
        };
        let edit = if let Some((target, value)) = channel {
            if !self.auto_key
                && !self
                    .document
                    .animation
                    .track(&target)
                    .is_some_and(|t| t.keys.iter().any(|k| k.frame == self.frame as u32))
            {
                self.message = "Insert a channel key here or enable Auto-key.".into();
                self.refresh_pose();
                return false;
            }
            Edit::SetAnimationKey {
                target,
                frame: self.frame as u32,
                value,
                interpolation: Interpolation::Smooth,
            }
        } else {
            edit
        };
        let edit = match edit {
            Edit::SetBonePose(pose) if !self.setup => Edit::KeyPose {
                frame: self.frame as u32,
                pose,
                create: self.auto_key,
                only_changed: true,
            },
            edit => edit,
        };
        let edit = match self.action_edit_guard(edit) {
            Ok(e) => e,
            Err(e) => {
                self.message = format!("{e:#}");
                return false;
            }
        };
        let result = match self.history.execute(&mut self.document, label, edit) {
            Ok(changed) => changed,
            Err(error) => {
                self.message = format!("{error:#}");
                false
            }
        };
        self.refresh_pose();
        result
    }
    fn begin(&mut self, label: &str) {
        self.history.commit();
        if let Err(error) = self.history.begin(label) {
            self.message = format!("{error:#}");
        }
    }
    fn finish_job(&mut self) -> Result<()> {
        if let Some(job) = self.save_job.take() {
            job.result.recv().context("Recovery worker stopped")??;
            if job.document_id == self.document.document_id {
                self.checkpoint_revision = Some(job.revision);
            }
        }
        Ok(())
    }
    fn save(&mut self, save_as: bool) -> Result<bool> {
        ensure!(
            !self.action_open(),
            "Apply or Cancel the action draft before saving the project"
        );
        self.history.commit();
        if let Err(error) = self.finish_job() {
            self.message = format!("Recovery checkpoint failed: {error:#}");
        }
        let path = if save_as { None } else { self.file.clone() }.or_else(|| {
            rfd::FileDialog::new()
                .add_filter("Rig Lab project", &["riglab"])
                .set_file_name(format!("{}.riglab", safe_filename(&self.document.name)))
                .save_file()
        });
        let Some(mut path) = path else {
            return Ok(false);
        };
        if path.extension().is_none() {
            path.set_extension("riglab");
        }
        ensure!(
            path.extension().is_some_and(|e| e == "riglab"),
            "Save the project with a .riglab extension"
        );
        if self.file.as_ref() == Some(&path)
            && let Some(expected) = &self.saved_fingerprint
        {
            ensure!(
                project_io::fingerprint(&path)? == *expected,
                "This project changed on disk. Use Save As to preserve both versions."
            );
        }
        project_io::save(&path, &self.document)?;
        self.saved_fingerprint = Some(project_io::fingerprint(&path)?);
        self.file = Some(path.clone());
        self.history.mark_saved();
        if let Some(recovery) = &self.recovery
            && let Err(error) = recovery.clear(&self.document.document_id)
        {
            self.message = format!("Saved project; recovery cleanup is pending: {error:#}");
            return Ok(true);
        }
        if let Some(candidate) = self.recovered_from.take()
            && let Some(recovery) = &self.recovery
            && let Err(error) = recovery.discard(&candidate)
        {
            self.message = format!("Saved project; recovery cleanup is pending: {error:#}");
            return Ok(true);
        }
        self.checkpoint_revision = None;
        self.message = format!("Saved {}", path.display());
        Ok(true)
    }
    fn request(&mut self, intent: Intent, ctx: &egui::Context) {
        if matches!(intent, Intent::Close | Intent::CloseTab)
            && (self.art.media.recording.recorder.is_some()
                || self.art.media.recording.take.is_some())
        {
            self.message = "Stop and insert or discard the voice take in Animate → Audio → Record before closing.".into();
            return;
        }
        if matches!(intent, Intent::Close | Intent::CloseTab)
            && self.art.media.speech.review.is_some()
        {
            self.message =
                "Apply or discard the phonetic draft in Animate / Audio / Lip sync before closing."
                    .into();
            return;
        }
        if self.action_open() && matches!(intent, Intent::Close | Intent::CloseTab) {
            self.message = "Apply or Cancel the action draft before closing this tab.".into();
            return;
        }
        if matches!(intent, Intent::Close | Intent::CloseTab) && !self.art.draft.is_empty() {
            self.choose_tool(Tool::Drawing);
            self.message =
                "Finish or cancel the pending drawing path before closing this project.".into();
            return;
        }
        if matches!(intent, Intent::Close) {
            if let Some(job) = &self.video_worker {
                job.cancel.store(true, std::sync::atomic::Ordering::Relaxed);
                self.close_after_tracking = true;
                return;
            }
            if let Some(job) = &self.media_ui.worker {
                job.cancel.store(true, std::sync::atomic::Ordering::Relaxed);
                self.media_ui.close_after = true;
                return;
            }
            if let Some(job) = &self.export_job {
                job.cancel.store(true, std::sync::atomic::Ordering::Relaxed);
                self.close_after_export = true;
                return;
            }
        }
        if matches!(intent, Intent::Open(_) | Intent::New | Intent::Recover(_)) {
            if let Err(e) = self.open_intent_tab(intent) {
                self.message = format!("{e:#}");
            }
            return;
        }
        self.history.commit();
        self.playing = false;
        if self.history.is_dirty() {
            self.pending = Some(intent);
        } else if let Err(error) = self.perform(intent, false, ctx) {
            self.message = format!("{error:#}");
        }
    }
    fn perform(&mut self, intent: Intent, _discard: bool, ctx: &egui::Context) -> Result<()> {
        if matches!(intent, Intent::Close | Intent::CloseTab) {
            self.close_current_tab(matches!(intent, Intent::Close), ctx)
        } else {
            self.open_intent_tab(intent)
        }
    }
    fn open_dialog(&mut self, ctx: &egui::Context) {
        if let Some(path) = rfd::FileDialog::new()
            .add_filter(
                "Animation project or artwork",
                &["riglab", "svg", "json", "psd", "png"],
            )
            .pick_file()
        {
            self.request(Intent::Open(path), ctx);
        }
    }
    fn undo(&mut self, redo: bool) {
        if self.rig_test_active() {
            self.navigate(Workspace::Rig, workspace::Page::Properties, true);
        }
        self.cancel_point_gesture();
        self.finish_transform();
        self.clear_timeline_gestures();
        self.drag = None;
        let result = if redo {
            self.history.redo(&mut self.document)
        } else {
            self.history.undo(&mut self.document)
        };
        if let Err(error) = result {
            self.message = format!("{error:#}");
        }
        self.pose = self.document.pose;
        self.bone_pose = self.document.skeleton.pose.clone();
        if self
            .selected_bone
            .is_some_and(|id| !self.document.skeleton.bones.contains_key(&id))
        {
            self.selected_bone = None;
        }
        self.selected_point = None;
        self.refresh_pose();
        let present: std::collections::BTreeSet<_> = self
            .document
            .animation
            .tracks
            .values()
            .flat_map(|t| t.keys.iter().map(|k| k.id))
            .collect();
        self.selected_keys.retain(|id| present.contains(id));
        self.allowed_bones
            .retain(|id| self.document.skeleton.bones.contains_key(id));
        self.playing = false;
        if self
            .selected
            .is_some_and(|id| self.document.root.find(id).is_none())
        {
            self.selected = None;
        }
    }
    fn key(&mut self) {
        self.playing = false;
        self.play_clock = None;
        self.history.commit();
        self.edit(
            "Set pose keys",
            Edit::KeyPose {
                frame: self.frame as u32,
                pose: self
                    .bone_pose
                    .iter()
                    .filter(|(id, _)| {
                        self.focused_bone_set().is_none_or(|s| {
                            self.document
                                .characters
                                .set(s)
                                .is_some_and(|(_, s)| s.bones.contains(id))
                        })
                    })
                    .map(|(id, v)| (*id, *v))
                    .collect(),
                create: true,
                only_changed: false,
            },
        );
    }
    fn export(&mut self) -> Result<()> {
        let Some(path) = rfd::FileDialog::new()
            .add_filter(
                self.document.color_output.format.label(),
                &[self.document.color_output.format.extension()],
            )
            .set_file_name(format!(
                "frame.{}",
                self.document.color_output.format.extension()
            ))
            .save_file()
        else {
            return Ok(());
        };
        self.export_frame_to(path)
    }
    pub(super) fn export_frame_to(&mut self, path: PathBuf) -> Result<()> {
        let path = delivery_ui::absolute(&path)?;
        self.history.commit();
        let mut options = crate::sequence::ExportOptions::for_document(&self.document);
        options.start = if self.setup {
            self.document.animation.shot.start
        } else {
            self.frame as u32
        };
        options.end = options.start + 1;
        options.gpu = self.backend == Backend::Gpu;
        let mut record = self.capture_delivery(options, crate::delivery::Kind::Frame);
        record.setup = self.setup;
        record.output = path.clone();
        record.start();
        self.delivery.update(record.clone());
        record = self
            .delivery
            .records
            .iter()
            .find(|r| r.id == record.id)
            .unwrap()
            .clone();
        self.delivery.selected = Some(record.id.clone());
        let result = (|| -> Result<()> {
            let ops = if self.setup {
                render::evaluate_pose(&self.document, Pose::default(), &self.bone_pose, true)?
            } else {
                render::at_frame(&self.document, FrameTime::frame(self.frame as u32))?
            };
            let image = if self.backend == Backend::Gpu {
                let mut gpu = render::Gpu::new(
                    self.state.device.clone(),
                    self.state.queue.clone(),
                    self.document.width,
                    self.document.height,
                );
                gpu.render(&ops, Affine::IDENTITY)?;
                gpu.readback()?
            } else {
                render::cpu(
                    &ops,
                    self.document.width,
                    self.document.height,
                    Affine::IDENTITY,
                )?
            };
            crate::color_io::save(&path, image, self.document.color_output)?;
            self.message = format!(
                "Exported {} × {} {}",
                self.document.width,
                self.document.height,
                self.document.color_output.format.label()
            );
            Ok(())
        })();
        record.finish(&result, false);
        self.delivery.update(record);
        result
    }

    fn autosave(&mut self, ctx: &egui::Context) {
        if let Some(job) = &self.save_job {
            match job.result.try_recv() {
                Ok(result) => {
                    let job = self.save_job.take().unwrap();
                    match result {
                        Ok(()) => {
                            if job.document_id == self.document.document_id {
                                self.checkpoint_revision = Some(job.revision);
                                self.message = "Recovery checkpoint saved".into();
                            }
                        }
                        Err(error) => self.message = format!("Recovery write failed: {error:#}"),
                    }
                }
                Err(mpsc::TryRecvError::Disconnected) => {
                    self.save_job = None;
                    self.message =
                        "Recovery worker stopped before completing its checkpoint".into();
                }
                Err(mpsc::TryRecvError::Empty) => {}
            }
        }
        if !self.action_open()
            && self.save_job.is_none()
            && !self.history.is_dirty()
            && self.checkpoint_revision.is_some()
            && let Some(store) = &self.recovery
        {
            match store.clear(&self.document.document_id) {
                Ok(()) => self.checkpoint_revision = None,
                Err(error) => self.message = format!("Recovery cleanup pending: {error:#}"),
            }
        }
        if !self.action_open()
            && self.smoke_path.is_none()
            && self.save_job.is_none()
            && self.history.is_dirty()
            && self.checkpoint_revision != Some(self.history.revision())
            && self.last_autosave.elapsed() >= Duration::from_secs(15)
            && let Some(store) = &self.recovery
        {
            let document = self.document.clone();
            let document_id = document.document_id.clone();
            let revision = self.history.revision();
            let writer = store.writer();
            let original = self.file.clone();
            let (sender, result) = mpsc::channel();
            std::thread::spawn(move || {
                let _ = sender.send(writer.checkpoint(&document, original, revision));
            });
            self.save_job = Some(SaveJob {
                document_id,
                revision,
                result,
            });
            self.last_autosave = Instant::now();
        }
        ctx.request_repaint_after(Duration::from_secs(1));
    }
    fn shortcuts(&mut self, ctx: &egui::Context) {
        if self.desktop.enabled {
            self.desktop_shortcuts(ctx);
            return;
        }
        if self.pending.is_some() || self.show_recovery || self.show_shot || self.show_export {
            return;
        }
        let input = ctx.input(|i| {
            (
                i.modifiers.command,
                i.modifiers.shift,
                i.key_pressed(egui::Key::O),
                i.key_pressed(egui::Key::S),
                i.key_pressed(egui::Key::Z),
                i.key_pressed(egui::Key::Space),
                i.key_pressed(egui::Key::K),
                i.key_pressed(egui::Key::F),
                i.key_pressed(egui::Key::Escape),
                i.key_pressed(egui::Key::Delete) || i.key_pressed(egui::Key::Backspace),
            )
        });
        if input.0 && ctx.input(|i| i.key_pressed(egui::Key::N)) {
            self.request(Intent::New, ctx);
        }
        if input.0 && input.2 {
            self.open_dialog(ctx);
        }
        if input.0
            && input.3
            && let Err(error) = self.save(input.1)
        {
            self.message = format!("{error:#}");
        }
        if ctx.text_edit_focused() {
            return;
        }
        if self.raster_mesh_shortcuts(ctx) {
            return;
        }
        if self.sheet_shortcuts(ctx) {
            return;
        }
        if self.layer_shortcuts(ctx) {
            return;
        }
        if self.timeline_shortcuts(ctx) {
            return;
        }
        if self.drawing_shortcuts(ctx) {
            return;
        }
        self.frame_shortcuts(ctx);
        if input.0 && input.4 {
            self.undo(input.1);
        }
        if !input.0 && input.5 && !self.setup {
            self.playing = !self.playing;
        }
        if !input.0 && input.6 && !self.setup {
            self.key();
        }
        if input.7 {
            self.zoom = 1.;
            self.pan = Vec2::ZERO;
        }
        if input.8 {
            self.scene_ui.focus_pick = false;
            self.scene_ui.tilt_drag = None;
            if self.rig_test_active() {
                if let Some((_, pose)) = self.rigging_ui.test_drag.take() {
                    self.rigging_ui.test_pose = pose;
                } else {
                    self.rigging_ui.test_pose.clear();
                }
            }
            self.tracking_ui.cancel_seed();
            if let Err(error) = self.history.cancel(&mut self.document) {
                self.message = format!("{error:#}");
            }
            self.drag = None;
            self.transform_ui = transform_ui::TransformUi::default();
            self.key_drag = None;
            self.clear_timeline_gestures();
            self.refresh_pose();
            self.pose = self.document.pose;
            self.refresh_pose();
            self.tool = Tool::Select;
            self.cancel_drawing();
            self.playing = false;
        }
        if input.9 && self.setup && self.rig_tab {
            self.delete_bone();
        } else if input.9
            && self.setup
            && let Some(node) = self.selected
        {
            self.history.commit();
            self.edit("Delete layer", Edit::DeleteLayer { node });
            if self.document.root.find(node).is_none() {
                self.selected = None;
            }
        }
    }
    fn timeline(&mut self, ui: &mut egui::Ui) {
        self.animation_timeline(ui);
    }
    fn text_edit(
        &mut self,
        ui: &mut egui::Ui,
        label: &str,
        value: &mut String,
        edit: impl FnOnce(String) -> Edit,
    ) {
        let response = ui.text_edit_singleline(value);
        if response.gained_focus() {
            self.begin(label);
        }
        if response.changed() {
            self.edit(label, edit(value.clone()));
        }
        if response.lost_focus() {
            self.history.commit();
        }
    }
    fn properties(&mut self, ui: &mut egui::Ui) {
        if self.selected.is_some() && ui.button("Layer effects…").clicked() {
            self.navigate(Workspace::Scene, workspace::Page::Effects, false);
        }
        if !self.desktop.enabled
            && let Some(node) = self
                .selected
                .filter(|id| self.document.artwork.texts.contains_key(id))
        {
            self.text_summary(ui, node);
            ui.separator();
        }
        if self.layers_ui.selection.len() > 1 && !self.rig_tab {
            design::hint(
                ui,
                &format!(
                    "{} layers selected. Properties edit the active layer; use Layers to move or delete the selection.",
                    self.layers_ui.selection.len()
                ),
            );
        }
        if !self.desktop.enabled && self.tool == Tool::Points && self.setup {
            self.point_inspector(ui);
            ui.separator();
        }
        if self.selected.is_none()
            && self.selected_bone.is_none()
            && (self.active_track.is_none() || self.setup)
        {
            design::hint(
                ui,
                "Select a layer on the canvas or in Layers. Its editable properties appear here.",
            );
        }
        if self.rig_tab && !self.desktop.enabled {
            self.rig_inspector(ui);
            ui.separator();
        }
        if (!self.rig_tab || self.desktop.enabled)
            && let Some(node) = self.selected.and_then(|id| {
                if self.setup {
                    self.document.root.find(id).cloned()
                } else {
                    self.document
                        .evaluate_frame(FrameTime::frame(self.frame as u32))
                        .ok()
                        .and_then(|f| f.root.find(id).cloned())
                }
            })
        {
            let editable = !self.document.effective_locked(node.id);
            design::section(ui, "Selected layer");
            let mut name = node.name.clone();
            if self.desktop.enabled {
                ui.strong(&node.name);
            } else {
                ui.add_enabled_ui(editable, |ui| {
                    self.text_edit(ui, "Rename layer", &mut name, |name| Edit::RenameLayer {
                        node: node.id,
                        name,
                    })
                });
            }
            let (mut visible, mut locked) = (
                self.layer_visibility_value(node.id).unwrap_or(node.visible),
                node.locked,
            );
            ui.horizontal(|ui| {
                if ui.checkbox(&mut visible, "Visible").changed() {
                    self.history.commit();
                    self.edit(
                        "Visibility",
                        Edit::SetVisible {
                            node: node.id,
                            visible,
                        },
                    );
                }
                if ui.checkbox(&mut locked, "Locked").changed() {
                    self.history.commit();
                    self.edit(
                        "Lock",
                        Edit::SetLocked {
                            node: node.id,
                            locked,
                        },
                    );
                }
            });
            if self.setup && editable {
                egui::CollapsingHeader::new("Parent group")
                    .default_open(!self.desktop.enabled)
                    .show(ui, |ui| {
                        let old = self.document.parent_of(node.id).map(|p| p.0);
                        let mut parent = old;
                        let mut groups = Vec::new();
                        self.document.root.visit(0, &mut |n, _| {
                            if matches!(n.content, Content::Group { .. })
                                && node.find(n.id).is_none()
                            {
                                groups.push((n.id, n.name.clone()));
                            }
                        });
                        egui::ComboBox::from_id_salt("layer-parent")
                            .selected_text(
                                old.and_then(|id| self.document.root.find(id))
                                    .map_or("Root", |n| n.name.as_str()),
                            )
                            .show_ui(ui, |ui| {
                                for (id, name) in groups {
                                    ui.selectable_value(&mut parent, Some(id), name);
                                }
                            });
                        if old != parent
                            && let Some(parent) = parent
                        {
                            let index = self
                                .document
                                .root
                                .find(parent)
                                .unwrap()
                                .children()
                                .unwrap()
                                .len();
                            self.history.commit();
                            self.edit(
                                "Reparent layer",
                                Edit::ReparentLayer {
                                    node: node.id,
                                    parent,
                                    index,
                                },
                            );
                        }
                    });
            }
            if !self.desktop.enabled {
                self.transform_properties(ui, node.id);
            } else if self.document.artwork.texts.contains_key(&node.id) {
                ui.collapsing("Text details", |ui| self.text_summary(ui, node.id));
            }
            if !self.desktop.enabled {
                match node.content {
                    Content::Path { geometry, fill, .. } => {
                        ui.label(
                            RichText::new(format!(
                                "{} editable points",
                                self.document.geometries[&geometry].points.len()
                            ))
                            .small()
                            .color(MUTED),
                        );
                        if let Some(Paint::Solid(mut color)) = fill {
                            let r = ui
                                .add_enabled_ui(editable, |ui| {
                                    ui.color_edit_button_rgba_unmultiplied(&mut color)
                                })
                                .inner;
                            if r.changed() {
                                if self.history.transaction_label() != Some("Change fill") {
                                    self.begin("Change fill");
                                }
                                self.edit(
                                    "Change fill",
                                    Edit::SetFill {
                                        node: node.id,
                                        fill: Some(Paint::Solid(color)),
                                    },
                                );
                            }
                            if self.history.transaction_label() == Some("Change fill")
                                && !ui.input(|i| i.pointer.any_down())
                            {
                                self.history.commit();
                            }
                        }
                        ui.separator();
                        if self.workspace.prefs.workspace == workspace::Workspace::Rig {
                            self.binding_inspector(ui, node.id, editable);
                        }
                    }
                    Content::Group { mut opacity, .. } => {
                        ui.add_enabled_ui(editable, |ui| {
                            let r =
                                ui.add(egui::Slider::new(&mut opacity, 0. ..=1.).text("Opacity"));
                            self.control_change(
                                &[r],
                                "Group opacity",
                                Edit::SetOpacity {
                                    node: node.id,
                                    opacity,
                                },
                            );
                        });
                    }
                    Content::Image { .. } => {
                        ui.label("Packaged PNG");
                        if ui.button("Rig raster mesh").clicked() {
                            self.open_raster_mesh(node.id);
                        }
                    }
                    Content::Raster { surface } => {
                        ui.label(format!(
                            "Raster paint · {} × {} px · {} tiles",
                            surface.width,
                            surface.height,
                            surface.tiles.len()
                        ));
                        if ui.button("Rig raster mesh").clicked() {
                            self.open_raster_mesh(node.id);
                        }
                        design::hint(
                            ui,
                            "Use Draw → Drawing → Raster paint or Raster eraser. Paint edits pixels in the layer's setup space; layer transforms animate normally.",
                        );
                    }
                }
            }
        }
        if !self.setup {
            if self.desktop.enabled {
                ui.collapsing("Animation channels", |ui| self.animation_inspector(ui));
            } else {
                self.animation_inspector(ui);
                ui.separator();
            }
        }
        if !self.desktop.enabled
            && !self.rig_tab
            && self.workspace.prefs.workspace == workspace::Workspace::Animate
        {
            ui.separator();
            egui::CollapsingHeader::new("Selected bone").show(ui, |ui| self.rig_inspector(ui));
        }
    }
    fn control_change(&mut self, responses: &[egui::Response], label: &str, edit: Edit) {
        if responses
            .iter()
            .any(|r| r.drag_started() || r.gained_focus())
        {
            self.begin(label);
        }
        if responses.iter().any(|r| r.changed()) {
            self.edit(label, edit);
        }
        if responses.iter().any(|r| r.drag_stopped() || r.lost_focus()) {
            self.history.commit();
        }
    }
    fn duplicate_selected(&mut self, linked_geometry: bool) {
        self.duplicate_layer_selection(linked_geometry);
    }
    fn canvas(&mut self, ui: &mut egui::Ui) -> Result<()> {
        let area = ui.available_rect_before_wrap();
        let response = ui.allocate_rect(area, Sense::click_and_drag());
        if response.clicked() || response.drag_started() {
            self.art.sheet.focused = false;
            if self.desktop.enabled {
                self.timeline_ui.focused = false;
                self.layers_ui.focused = false;
            }
        }
        self.desktop.canvas = Some(area);
        let navigating = self.desktop_navigation_input(ui, &response);
        let ppp = ui.ctx().pixels_per_point();
        if response.hovered() {
            let (scroll, pinch, command) =
                ui.input(|i| (i.smooth_scroll_delta, i.zoom_delta(), i.modifiers.command));
            if command || (pinch - 1.).abs() > 0.0001 {
                self.zoom = (self.zoom * pinch * (scroll.y * 0.002).exp()).clamp(0.2, 5.);
            } else {
                self.pan += scroll;
            }
        }
        let (stage, scale) = self.canvas_stage(area);
        self.art.mesh.canvas_basis = Some((stage.min, scale));
        let to_screen = |p: Point| stage.min + Vec2::new(p.x as f32, p.y as f32) * scale;
        let from_screen = |p: Pos2| {
            Point::new(
                ((p.x - stage.min.x) / scale) as f64,
                ((p.y - stage.min.y) / scale) as f64,
            )
        };
        let rig_test = self.rig_test_active();
        let rest_view = self.setup && !rig_test;
        let mut preview = if rig_test {
            crate::rigging::test_frame(
                &self.document,
                FrameTime::frame(self.frame as u32),
                &self.rigging_ui.test_pose,
            )?
        } else if self.setup {
            let mut f = EvaluatedFrame::base(
                &self.document,
                self.document.root.clone(),
                self.document.skeleton.pose.clone(),
            );
            self.document.artwork.apply_styles(&mut f.root);
            self.document
                .artwork
                .expose(&mut f.root, FrameTime::frame(self.frame as u32))?;
            f
        } else {
            self.document
                .evaluate_frame(FrameTime::frame(self.frame as u32))?
        };
        preview.scene.camera.enabled &= !self.setup && self.scene_ui.camera_view;
        let camera_active = preview.scene.camera.enabled;
        let shown_root = preview.root.clone();
        let bone_frames = if rig_test {
            self.document.skeleton.frames(&preview.pose)?
        } else if self.setup {
            self.document.skeleton.rest_frames()?
        } else {
            self.document
                .skeleton
                .frames_with_lengths(&self.bone_pose, &preview.scales)?
        };
        if navigating
            || self.raster_mesh_input(ui, &response, &preview, &to_screen, &from_screen)?
            || self.trace_input(ui, &response, &from_screen)
        {
        } else if rig_test {
            self.rig_test_input(ui, &response, to_screen, from_screen)?;
        } else if self.tracking_input(&response, &preview, from_screen)?
            || self.transform_input(ui, &response, &preview, from_screen, to_screen, scale)?
            || self.point_input(ui, &response, &preview, from_screen, to_screen)?
        {
        } else if camera_active {
            self.camera_input(ui, &response, &preview, from_screen, scale)?;
        } else if self.tool != Tool::Drawing {
            if response.drag_started() {
                self.playing = false;
                let pointer = response.interact_pointer_pos().unwrap();
                let pan = ui.input(|i| {
                    i.pointer.button_down(egui::PointerButton::Middle)
                        || i.key_down(egui::Key::Space)
                });
                self.drag = pan.then_some(Drag::Pan);
                if !pan && self.tool != Tool::Corrective {
                    self.drag = self
                        .motion_hit(&preview, to_screen, pointer)
                        .or_else(|| self.control_hit(&preview, to_screen, pointer));
                }
                if self.drag.is_none() && !pan && self.setup && self.tool == Tool::Bone {
                    let parent = if ui.input(|i| i.modifiers.alt) {
                        None
                    } else {
                        self.selected_bone
                    };
                    let head = parent
                        .map(|id| {
                            bone_frames[&id]
                                * Point::new(self.document.skeleton.bones[&id].length, 0.)
                        })
                        .unwrap_or_else(|| {
                            let owner = self
                                .focused_bone_set()
                                .and_then(|s| self.document.characters.set(s))
                                .and_then(|(_, s)| s.bones.iter().next().copied());
                            let view = owner
                                .and_then(|id| preview.bone_view(&self.document, id).ok())
                                .unwrap_or(Affine::IDENTITY);
                            view.inverse()
                                * from_screen(
                                    ui.input(|i| i.pointer.press_origin()).unwrap_or(pointer),
                                )
                        });
                    self.drag = Some(Drag::NewBone {
                        parent,
                        head: [head.x, head.y],
                    });
                } else if self.drag.is_none()
                    && !pan
                    && !matches!(self.tool, Tool::Weight | Tool::Corrective)
                    && self.overlays
                    && (self.rig_tab || !self.setup)
                {
                    for (id, frame) in &bone_frames {
                        if !self.show_character_bone(&preview, *id) {
                            continue;
                        }
                        let bone_view = preview.bone_view(&self.document, *id)?;
                        let bone = &self.document.skeleton.bones[id];
                        if to_screen(
                            bone_view
                                * *frame
                                * Point::new(
                                    bone.length
                                        * if self.setup {
                                            1.
                                        } else {
                                            preview.scales.get(&bone.id).copied().unwrap_or(1.)
                                        },
                                    0.,
                                ),
                        )
                        .distance(pointer)
                            < 15.
                        {
                            self.selected_bone = Some(*id);
                            self.drag = if !self.setup {
                                self.document
                                    .controls
                                    .ik
                                    .values()
                                    .find(|t| t.enabled && t.tip == *id)
                                    .map(|t| Drag::IkGoal(t.id))
                                    .or(Some(Drag::BoneTip(*id)))
                            } else {
                                Some(Drag::BoneTip(*id))
                            };
                            break;
                        }
                        if self.setup
                            && to_screen(bone_view * *frame * Point::ZERO).distance(pointer) < 10.
                        {
                            self.selected_bone = Some(*id);
                            self.drag = Some(Drag::BoneHead(*id));
                        }
                    }
                }
                if !pan
                    && !self.setup
                    && self.tool == Tool::Corrective
                    && let Some(corrective) = self
                        .selected_corrective
                        .and_then(|id| self.document.controls.correctives.get(&id))
                        .cloned()
                {
                    let g = preview.geometry(&self.document, corrective.node)?;
                    let nearest = g
                        .points
                        .keys()
                        .filter_map(|id| {
                            preview
                                .control_point(&self.document, corrective.node, *id)
                                .ok()
                                .map(|p| (*id, to_screen(p).distance(pointer)))
                        })
                        .filter(|(_, d)| *d < 12.)
                        .min_by(|a, b| a.1.total_cmp(&b.1));
                    if let Some((point, _)) = nearest {
                        self.selected_point = Some((corrective.node, point));
                        self.drag = Some(Drag::CorrectivePoint(corrective.id, point));
                    }
                }
                if matches!(
                    self.drag,
                    Some(
                        Drag::CurveKnot(..)
                            | Drag::QuadCorner(..)
                            | Drag::EmitterCenter(..)
                            | Drag::BoneTip(..)
                            | Drag::BoneHead(..)
                            | Drag::MeshVertex(..)
                            | Drag::Pin(..)
                            | Drag::IkGoal(..)
                            | Drag::CorrectivePoint(..)
                    )
                ) {
                    self.begin(if self.setup {
                        "Edit setup"
                    } else {
                        "Pose skeleton"
                    });
                }
            }
            if response.dragged()
                && let Some(pointer) = response.interact_pointer_pos()
            {
                let handled = self.drag.is_some_and(|drag| {
                    self.drag_motion(&preview, drag, from_screen(pointer))
                        || self.drag_control(&preview, drag, from_screen(pointer))
                });
                if !handled {
                    match self.drag {
                        Some(Drag::Pan) => self.pan += ui.input(|i| i.pointer.delta()),
                        Some(Drag::BoneTip(id)) => {
                            let target = preview.bone_view(&self.document, id)?.inverse()
                                * from_screen(pointer);
                            if self.setup {
                                let mut bone = self.document.skeleton.bones[&id].clone();
                                let parent =
                                    bone.parent.map_or(Affine::IDENTITY, |id| bone_frames[&id]);
                                let delta = parent.inverse() * target - point(bone.origin);
                                bone.angle = delta.y.atan2(delta.x);
                                bone.length = delta.hypot().max(0.01);
                                self.edit("Edit setup", Edit::UpdateBone(bone));
                            } else {
                                let next = if self.ik
                                    && self.document.skeleton.bones[&id].parent.is_some()
                                {
                                    self.document.skeleton.solve_ik(
                                        id,
                                        target,
                                        self.bend_positive,
                                        &self.bone_pose,
                                    )
                                } else {
                                    let bone = &self.document.skeleton.bones[&id];
                                    let head = bone_frames[&id] * Point::ZERO;
                                    let delta = target - head;
                                    let parent_angle = bone.parent.map_or(0., |id| {
                                        let m = bone_frames[&id].as_coeffs();
                                        m[1].atan2(m[0])
                                    });
                                    let mut pose = self.bone_pose.clone();
                                    let a = (delta.y.atan2(delta.x) - parent_angle - bone.angle
                                        + std::f64::consts::PI)
                                        .rem_euclid(std::f64::consts::TAU)
                                        - std::f64::consts::PI;
                                    pose.insert(id, bone.clamped(a));
                                    Ok(pose)
                                };
                                match next {
                                    Ok(pose) => {
                                        self.bone_pose = pose.clone();
                                        self.edit("Pose skeleton", Edit::SetBonePose(pose));
                                    }
                                    Err(e) => self.message = format!("{e:#}"),
                                }
                            }
                        }
                        Some(Drag::BoneHead(id)) => {
                            let mut b = self.document.skeleton.bones[&id].clone();
                            let parent = b.parent.map_or(Affine::IDENTITY, |id| bone_frames[&id]);
                            let p = parent.inverse()
                                * preview.bone_view(&self.document, id)?.inverse()
                                * from_screen(pointer);
                            b.origin = [p.x, p.y];
                            self.edit("Edit setup", Edit::UpdateBone(b));
                        }
                        _ => {}
                    }
                }
            }
            if response.drag_stopped() {
                if let Some(Drag::NewBone { parent, head }) = self.drag
                    && let Some(pointer) = response.interact_pointer_pos()
                {
                    let view_bone = parent.or_else(|| {
                        self.focused_bone_set()
                            .and_then(|s| self.document.characters.set(s))
                            .and_then(|(_, s)| s.bones.iter().next().copied())
                    });
                    let tip = view_bone
                        .map(|id| preview.bone_view(&self.document, id))
                        .transpose()?
                        .unwrap_or(Affine::IDENTITY)
                        .inverse()
                        * from_screen(pointer);
                    if (tip - point(head)).hypot() > 2. {
                        self.history.commit();
                        let name = format!("Bone {}", self.document.skeleton.bones.len() + 1);
                        let edit = if parent.is_none()
                            && let Some(set) = self.focused_bone_set()
                        {
                            CharacterEdit::AddRoot {
                                set,
                                head,
                                tip: [tip.x, tip.y],
                                name,
                            }
                            .into()
                        } else {
                            Edit::CreateBone {
                                parent,
                                head,
                                tip: [tip.x, tip.y],
                                name,
                            }
                        };
                        if self.edit("Draw bone", edit) {
                            self.selected_bone =
                                self.document.skeleton.bones.keys().next_back().copied();
                            if let Some(id) = self.selected_bone {
                                self.allowed_bones.insert(id);
                            }
                        }
                    }
                }
                self.history.commit();
                self.drag = None;
            }
            if response.clicked()
                && let Some(pointer) = response.interact_pointer_pos()
            {
                self.history.commit();
                let mut handled = false;
                if matches!(self.tool, Tool::Weight | Tool::Corrective)
                    && let Some(node) = self.selected.and_then(|id| self.document.root.find(id))
                    && let Content::Path { geometry, .. } = node.content
                {
                    let world = shown_root.world_transform(node.id)?;
                    let g = if self.setup {
                        self.document.geometry(geometry)?
                    } else {
                        preview.geometry(&self.document, node.id)?
                    };
                    let nearest = g
                        .points
                        .iter()
                        .map(|(id, p)| {
                            let shown = if self.setup {
                                world * point(p.position)
                            } else {
                                preview
                                    .control_point(&self.document, node.id, *id)
                                    .unwrap_or(world * point(p.position))
                            };
                            (*id, to_screen(shown).distance(pointer))
                        })
                        .filter(|(_, d)| *d < 14.)
                        .min_by(|a, b| a.1.total_cmp(&b.1));
                    if let Some((id, _)) = nearest {
                        self.selected_point = Some((node.id, id));
                        handled = true;
                    }
                }
                if !handled && self.overlays && self.tool != Tool::Weight {
                    let mut nearest = None;
                    for (id, frame) in &bone_frames {
                        if !self.show_character_bone(&preview, *id) {
                            continue;
                        }
                        let bone_view = preview.bone_view(&self.document, *id)?;
                        let a = to_screen(bone_view * *frame * Point::ZERO);
                        let b = to_screen(
                            bone_view
                                * *frame
                                * Point::new(self.document.skeleton.bones[id].length, 0.),
                        );
                        let delta = b - a;
                        let t =
                            ((pointer - a).dot(delta) / delta.length_sq().max(1.)).clamp(0., 1.);
                        let d = pointer.distance(a + delta * t);
                        if d < 9. && nearest.is_none_or(|(_, distance)| d < distance) {
                            nearest = Some((*id, d));
                        }
                    }
                    if let Some((id, _)) = nearest {
                        self.selected_bone = Some(id);
                        self.rig_tab = true;
                        self.tool = Tool::Select;
                        handled = true;
                    }
                }
                if !handled {
                    self.selected = if self.setup {
                        picking::hit_scene(
                            &self.document,
                            &preview,
                            from_screen(pointer),
                            3. / scale as f64,
                            true,
                        )?
                    } else {
                        picking::hit_frame(
                            &self.document,
                            &preview,
                            from_screen(pointer),
                            3. / scale as f64,
                        )?
                    };
                    self.selected_point = None;
                    self.layers_ui.selection.clear();
                    self.layers_ui.primary = None;
                    self.layers_ui.focused = false;
                }
            }
        } else {
            self.drawing_input(ui, &response, from_screen);
        }
        let pose = if self.setup {
            Pose::default()
        } else {
            self.pose
        };
        let painter = ui.painter_at(area);
        painter.rect_filled(area, 0., design::BACKGROUND);
        painter.rect_filled(
            stage.translate(Vec2::new(0., 5.)).expand(2.),
            3.,
            Color32::from_black_alpha(40),
        );
        painter.rect_filled(stage, 1., Color32::WHITE);
        let width = (area.width() * ppp).round().clamp(1., 4096.) as u16;
        let height = (area.height() * ppp).round().clamp(1., 4096.) as u16;
        let view = Affine::translate((
            ((stage.left() - area.left()) * ppp) as f64,
            ((stage.top() - area.top()) * ppp) as f64,
        )) * Affine::scale((scale * ppp) as f64);
        let point_preview = self
            .tracking_preview_document()
            .or_else(|| self.point_preview_document())
            .or_else(|| {
                self.art
                    .mesh
                    .gesture
                    .as_ref()
                    .and_then(|g| g.preview.clone())
            })
            .or_else(|| self.vector_fill_preview_document())
            .or_else(|| self.text_preview_document())
            .or_else(|| self.lip_preview_document());
        let start = Instant::now();
        let mut operations = Vec::new();
        if self.art.onion
            && !self.playing
            && let Some(group) = self
                .art
                .drawing
                .filter(|id| self.document.artwork.drawings.contains_key(id))
        {
            operations.extend(self.onion_operations(group)?);
        }
        let drawing_document = point_preview.as_ref().unwrap_or(&self.document);
        if (self.art.fill_ui.vector.is_some() || self.art.text.draft.is_some())
            && point_preview.is_some()
            && self.setup
        {
            preview = EvaluatedFrame::base(
                drawing_document,
                drawing_document.root.clone(),
                drawing_document.skeleton.pose.clone(),
            );
            drawing_document.artwork.apply_styles(&mut preview.root);
            drawing_document
                .artwork
                .expose(&mut preview.root, FrameTime::frame(self.frame as u32))?;
            preview.scene.camera.enabled = false;
        }
        if self
            .art
            .mesh
            .gesture
            .as_ref()
            .is_some_and(|g| g.preview.is_some())
        {
            preview = if self.setup {
                let mut f = EvaluatedFrame::base(
                    drawing_document,
                    drawing_document.root.clone(),
                    drawing_document.skeleton.pose.clone(),
                );
                drawing_document.artwork.apply_styles(&mut f.root);
                drawing_document
                    .artwork
                    .expose(&mut f.root, FrameTime::frame(self.frame as u32))?;
                f
            } else {
                drawing_document.evaluate_frame(FrameTime::frame(self.frame as u32))?
            };
            preview.scene.camera.enabled &= !self.setup && self.scene_ui.camera_view;
        }
        if self.art.media.speech.preview && !self.setup && point_preview.is_some() {
            preview = drawing_document.evaluate_frame(FrameTime::frame(self.frame as u32))?;
            preview.scene.camera.enabled &= !self.setup && self.scene_ui.camera_view;
        }
        self.apply_raster_preview(&mut preview);
        operations.extend(render::evaluate_preview(
            drawing_document,
            &preview,
            pose,
            rest_view,
        )?);
        let preview_quality = if drawing_document
            .scene
            .spatial
            .as_ref()
            .is_some_and(|s| s.enabled)
        {
            crate::effect_render::Quality::Full
        } else {
            self.art.effects.quality
        };
        let texture = if self.backend == Backend::Gpu {
            if self
                .gpu
                .as_ref()
                .is_none_or(|g| g.width != width || g.height != height)
            {
                if let Some(id) = self.gpu_id.take() {
                    self.state.renderer.write().free_texture(&id);
                }
                let gpu = render::Gpu::new(
                    self.state.device.clone(),
                    self.state.queue.clone(),
                    width,
                    height,
                );
                self.gpu_id = Some(self.state.renderer.write().register_native_texture(
                    &self.state.device,
                    &gpu.view,
                    eframe::wgpu::FilterMode::Linear,
                ));
                self.gpu = Some(gpu);
            }
            self.gpu
                .as_mut()
                .unwrap()
                .render_quality(&operations, view, preview_quality)?;
            self.gpu_id.unwrap()
        } else {
            let image = render::cpu_quality(&operations, width, height, view, preview_quality)?;
            let image = egui::ColorImage::from_rgba_premultiplied(
                [width as usize, height as usize],
                image.data_as_u8_slice(),
            );
            if let Some(texture) = &mut self.cpu_image {
                texture.set(image, egui::TextureOptions::LINEAR);
            } else {
                self.cpu_image = Some(ui.ctx().load_texture(
                    "cpu-canvas",
                    image,
                    egui::TextureOptions::LINEAR,
                ));
            }
            self.cpu_image.as_ref().unwrap().id()
        };
        self.render_ms = start.elapsed().as_secs_f64() * 1000.;
        painter.image(
            texture,
            area,
            Rect::from_min_max(Pos2::ZERO, Pos2::new(1., 1.)),
            Color32::WHITE,
        );
        if !self.document.artwork.filters.is_empty() {
            painter.text(
                area.left_bottom() + Vec2::new(12., -9.),
                egui::Align2::LEFT_BOTTOM,
                format!("Effects preview · {}", preview_quality.label()),
                FontId::proportional(11.),
                if preview_quality == crate::effect_render::Quality::Full {
                    MUTED
                } else {
                    design::AMBER
                },
            );
        }
        if !camera_active {
            self.draw_draft(&painter, to_screen);
        }
        if self.overlays && !camera_active {
            let frames = if rig_test {
                self.document.skeleton.frames(&self.rigging_ui.test_pose)?
            } else if self.setup {
                self.document.skeleton.rest_frames()?
            } else {
                self.document
                    .skeleton
                    .frames_with_lengths(&self.bone_pose, &preview.scales)?
            };
            for (id, frame) in frames {
                if !self.show_character_bone(&preview, id) {
                    continue;
                }
                let bone_view = preview.bone_view(&self.document, id)?;
                let bone = &self.document.skeleton.bones[&id];
                let a = to_screen(bone_view * frame * Point::ZERO);
                let b = to_screen(
                    bone_view
                        * frame
                        * Point::new(
                            bone.length
                                * if self.setup {
                                    1.
                                } else {
                                    preview.scales.get(&bone.id).copied().unwrap_or(1.)
                                },
                            0.,
                        ),
                );
                let delta = b - a;
                let normal = Vec2::new(-delta.y, delta.x).normalized() * 6.;
                let selected = self.selected_bone == Some(id);
                let excluded = self.workspace.prefs.workspace == Workspace::Rig
                    && self.workspace.prefs.page == workspace::Page::Properties
                    && self
                        .selected
                        .and_then(|node| self.document.skeleton.bindings.get(&node))
                        .is_some_and(|binding| {
                            !crate::rigging::binding_bones(Some(binding)).contains(&id)
                        });
                let color = if selected {
                    design::AMBER
                } else if excluded {
                    MUTED.gamma_multiply(0.6)
                } else {
                    ACCENT
                };
                painter.add(egui::Shape::convex_polygon(
                    vec![a, a + delta * 0.18 + normal, b, a + delta * 0.18 - normal],
                    Color32::from_rgba_unmultiplied(61, 154, 143, 100),
                    Stroke::new(if selected { 2. } else { 1.2 }, color),
                ));
                painter.circle_filled(a, 4., color);
                painter.circle_filled(b, 4., color);
                painter.circle_stroke(b, if selected { 12. } else { 6. }, Stroke::new(1., color));
                if selected || self.document.characters.bone_owner(id).is_none() {
                    painter.text(
                        a + Vec2::new(10., -16.),
                        egui::Align2::LEFT_CENTER,
                        &bone.name,
                        FontId::monospace(10.),
                        Color32::from_rgb(32, 83, 78),
                    );
                }
            }
        }
        if let Some(Drag::NewBone { head, .. }) = self.drag
            && let Some(pointer) = response.interact_pointer_pos()
        {
            let view_bone = match self.drag {
                Some(Drag::NewBone { parent, .. }) => parent,
                _ => None,
            }
            .or_else(|| {
                self.focused_bone_set()
                    .and_then(|s| self.document.characters.set(s))
                    .and_then(|(_, s)| s.bones.iter().next().copied())
            });
            let view = view_bone
                .map(|id| preview.bone_view(&self.document, id))
                .transpose()?
                .unwrap_or(Affine::IDENTITY);
            painter.line_segment(
                [to_screen(view * point(head)), pointer],
                Stroke::new(2., ACCENT),
            );
        }
        self.draw_tracking(&painter, &preview, to_screen);
        if !camera_active {
            self.draw_controls(&painter, &preview, to_screen);
            self.draw_motion(&painter, &preview, to_screen);
        } else {
            self.draw_camera_selection(&painter, &preview, to_screen);
        }
        if !rig_test && self.art.text.draft.is_none() {
            self.draw_layer_selection(&painter, &preview, to_screen);
        }
        self.draw_raster_mesh(&painter, &preview, to_screen);
        self.draw_text_feedback(&painter, to_screen);
        self.draw_trace_feedback(&painter, to_screen);
        self.draw_point_feedback(ui, &painter, to_screen, drawing_document)?;
        if let Some(node) = self.selected.and_then(|id| self.document.root.find(id))
            && self.art.text.draft.is_none()
            && self.tool != Tool::Points
            && self.document.effective_visible(node.id)
            && !camera_active
            && !matches!(
                self.tool,
                Tool::Select | Tool::Move | Tool::Rotate | Tool::Scale
            )
        {
            if let Content::Path { geometry, .. } = node.content
                && (self.setup || self.weights)
                && (!self.rig_tab || self.weights)
                && matches!(self.tool, Tool::Points | Tool::Weight | Tool::Corrective)
            {
                let world = shown_root.world_transform(node.id)?;
                let geometry = if self.setup {
                    self.document.geometry(geometry)?
                } else {
                    preview.geometry(&self.document, node.id)?
                };
                for (id, p) in &geometry.points {
                    let rest = world * point(p.position);
                    let binding = self.document.skeleton.bindings.get(&node.id);
                    let shown = if self.setup {
                        rest
                    } else {
                        preview.control_point(&self.document, node.id, *id)?
                    };
                    let weight = match binding {
                        Some(Binding::LegacySpatial { upper, lower, rig }) => {
                            let w = rig.weight(rest) as f32;
                            if self.selected_bone == Some(*lower) {
                                w
                            } else if self.selected_bone == Some(*upper) {
                                1. - w
                            } else {
                                0.
                            }
                        }
                        Some(Binding::Rigid(bone)) => f32::from(self.selected_bone == Some(*bone)),
                        Some(Binding::Weighted { weights, .. }) => weights[id]
                            .iter()
                            .filter(|i| self.selected_bone == Some(i.bone))
                            .map(|i| i.weight as f32)
                            .sum(),
                        None => 0.,
                    };
                    let color = if self.selected_point == Some((node.id, *id)) {
                        Color32::from_rgb(245, 188, 100)
                    } else if self.weights {
                        Color32::from_rgb(
                            (240. * (1. - weight)) as u8,
                            (120. + 90. * weight) as u8,
                            (100. + 110. * weight) as u8,
                        )
                    } else if self.document.effective_locked(node.id) {
                        MUTED
                    } else {
                        Color32::WHITE
                    };
                    let screen = to_screen(shown);
                    if p.role == PointRole::Anchor {
                        painter.rect_filled(
                            Rect::from_center_size(screen, Vec2::splat(7.)),
                            0.,
                            color,
                        );
                        painter.rect_stroke(
                            Rect::from_center_size(screen, Vec2::splat(7.)),
                            0.,
                            Stroke::new(1., Color32::from_rgb(36, 90, 86)),
                            egui::StrokeKind::Middle,
                        );
                    } else {
                        painter.circle_filled(screen, 3., color);
                        painter.circle_stroke(
                            screen,
                            3.,
                            Stroke::new(1., Color32::from_rgb(36, 90, 86)),
                        );
                    }
                    if self.setup && ui.input(|i| i.modifiers.alt) {
                        painter.text(
                            screen + Vec2::new(5., -5.),
                            egui::Align2::LEFT_BOTTOM,
                            id.to_string(),
                            FontId::monospace(9.),
                            Color32::from_rgb(32, 83, 78),
                        );
                    }
                }
            } else if !self.overlays
                && let Ok(path) = if self.setup {
                    picking::shape_path_scene(
                        &self.document,
                        &shown_root,
                        node,
                        pose,
                        &self.bone_pose,
                        true,
                    )
                } else {
                    preview.vector_path(&self.document, node.id)
                }
            {
                let b = path.bounding_box();
                let r = Rect::from_min_max(
                    to_screen(Point::new(b.x0, b.y0)),
                    to_screen(Point::new(b.x1, b.y1)),
                );
                painter.rect_stroke(
                    r.expand(3.),
                    0.,
                    Stroke::new(1., ACCENT),
                    egui::StrokeKind::Middle,
                );
            }
        }
        painter.text(
            area.left_top() + Vec2::new(16., 14.),
            egui::Align2::LEFT_TOP,
            format!(
                "{} / {} × {}",
                if self.setup {
                    "SETUP"
                } else if self.document.scene.camera.enabled && !camera_active {
                    "WORLD EDIT VIEW · EXPORT USES CAMERA"
                } else {
                    "CAMERA VIEW"
                },
                self.document.width,
                self.document.height
            ),
            FontId::monospace(10.),
            MUTED,
        );
        painter.text(
            area.right_top() + Vec2::new(-16., 14.),
            egui::Align2::RIGHT_TOP,
            format!("{:.0}%", scale * 100.),
            FontId::monospace(10.),
            MUTED,
        );
        Ok(())
    }
    fn dialogs(&mut self, ctx: &egui::Context) {
        if self.pending.is_some() {
            let mut decision = None;
            egui::Window::new("Save changes before continuing")
                .collapsible(false)
                .resizable(false)
                .anchor(egui::Align2::CENTER_CENTER, Vec2::ZERO)
                .show(ctx, |ui| {
                    ui.label(format!("{} has unsaved changes.", self.document.name));
                    ui.horizontal(|ui| {
                        if ui.button("Save and continue").clicked() {
                            decision = Some(0);
                        }
                        if ui.button("Discard changes").clicked() {
                            decision = Some(1);
                        }
                        if ui.button("Cancel").clicked() {
                            decision = Some(2);
                        }
                    });
                });
            match decision {
                Some(0) => match self.save(false) {
                    Ok(true) => {
                        let intent = self.pending.take().unwrap();
                        if let Err(e) = self.perform(intent, false, ctx) {
                            self.message = format!("{e:#}");
                        }
                    }
                    Ok(false) => {}
                    Err(e) => self.message = format!("{e:#}"),
                },
                Some(1) => {
                    let intent = self.pending.take().unwrap();
                    if let Err(e) = self.perform(intent, true, ctx) {
                        self.message = format!("{e:#}");
                    }
                }
                Some(2) => self.pending = None,
                _ => {}
            }
        }
        if self.show_recovery && self.pending.is_none() {
            let candidates = self.recovery_candidates.clone();
            let mut choice = None;
            egui::Window::new("Recover unsaved projects").default_width(480.).collapsible(false).resizable(true).anchor(egui::Align2::CENTER_CENTER,Vec2::ZERO).show(ctx,|ui| {
                ui.label("These checkpoints belong to editor sessions that are no longer running. Recovery opens an unsaved copy.");
                egui::ScrollArea::vertical().max_height(360.).show(ui,|ui|for (index,candidate) in candidates.iter().enumerate() { ui.group(|ui| { ui.label(RichText::new(&candidate.name).strong());if let Some(path)=&candidate.metadata.original_path { ui.label(RichText::new(path.display().to_string()).small().color(MUTED)); }ui.label(format!("Revision {}{}",candidate.metadata.revision,if candidate.used_previous { " · previous valid generation" } else { "" }));ui.horizontal(|ui| { if ui.button("Recover as new project").clicked() { choice=Some((index,true)); }
if ui.button("Discard checkpoint").clicked() { choice=Some((index,false)); } }); }); });
                if !self.recovery_problems.is_empty() { egui::CollapsingHeader::new("Unreadable checkpoints kept on disk").show(ui,|ui|for problem in &self.recovery_problems { ui.label(problem); }); }
                if ui.button("Later").clicked() { self.show_recovery=false; }
            });
            if let Some((index, recover)) = choice {
                let candidate = candidates[index].clone();
                if recover {
                    self.show_recovery = false;
                    self.request(Intent::Recover(candidate), ctx);
                } else if let Some(store) = &self.recovery {
                    if let Err(error) = store.discard(&candidate) {
                        self.message = format!("{error:#}");
                    } else {
                        self.recovery_candidates
                            .retain(|c| c.path != candidate.path);
                    }
                }
            }
        }
    }
}

impl eframe::App for Lab {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        ui.set_style(ctx.style_of(egui::Theme::Dark));
        if ctx.input(|i| i.viewport().close_requested())
            && !self.allow_close
            && self.smoke_path.is_none()
        {
            ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
            if let Some(job) = &self.video_worker {
                job.cancel.store(true, std::sync::atomic::Ordering::Relaxed);
                self.close_after_tracking = true;
            } else if let Some(job) = &self.media_ui.worker {
                job.cancel.store(true, std::sync::atomic::Ordering::Relaxed);
                self.media_ui.close_after = true;
            } else if let Some(job) = &self.export_job {
                job.cancel.store(true, std::sync::atomic::Ordering::Relaxed);
                self.close_after_export = true;
            } else {
                self.request(Intent::Close, &ctx);
            }
        }
        self.poll_asset_browser(&ctx);
        self.poll_export(&ctx);
        self.poll_tracking(&ctx);
        if self.pending.is_none()
            && !self.show_recovery
            && !self.show_shot
            && !self.show_export
            && !self.workspace.guide
        {
            self.shortcuts(&ctx);
            if !self.desktop.enabled {
                self.workspace_shortcuts(&ctx);
            }
        }
        self.autosave(&ctx);
        if self.playing {
            let (anchor, start_frame) = *self
                .play_clock
                .get_or_insert_with(|| (Instant::now(), self.frame as u32));
            let shot = &self.document.animation.shot;
            self.frame =
                shot.playback_frame(start_frame, anchor.elapsed().as_nanos(), self.looping) as f64;
            if !self.looping
                && anchor.elapsed().as_nanos() * shot.fps_num as u128
                    >= (shot.end - start_frame) as u128 * shot.fps_den as u128 * 1_000_000_000
            {
                self.playing = false;
                self.play_clock = None;
            }
            ctx.request_repaint();
        } else {
            self.play_clock = None;
        }
        if let Err(e) = self.sync_audio() {
            self.message = format!("Audio preview: {e:#}");
        }
        self.refresh_pose();
        self.sync_tree_selection();
        ctx.send_viewport_cmd(egui::ViewportCommand::Title(format!(
            "{}{} · Rig Lab Editor",
            self.document.name,
            if self.history.is_dirty() { " *" } else { "" }
        )));
        let enabled =
            self.pending.is_none() && !self.show_recovery && !self.show_shot && !self.show_export;
        ui.add_enabled_ui(enabled, |ui| {
            if self.desktop.enabled {
                ui.spacing_mut().item_spacing = Vec2::new(5., 3.);
                ui.spacing_mut().button_padding = Vec2::new(6., 3.);
                ui.spacing_mut().interact_size = Vec2::new(22., 22.);
                self.desktop_menu(ui);
                self.project_tabs(ui);
                self.desktop_context_bar(ui);
                self.desktop_status(ui);
                self.desktop_docks(ui);
                self.desktop_sync_flags();
                egui::CentralPanel::no_frame().show(ui, |ui| {
                    if let Err(e) = self.canvas(ui) {
                        self.message = format!("Canvas: {e:#}");
                    }
                });
                self.desktop_floating(&ctx);
                self.desktop_drop_targets(&ctx);
            } else {
                self.toolbar(ui);
                self.project_tabs(ui);
                self.workspace_bar(ui);
                self.status_bar(ui);
                self.timeline(ui);
                self.inspector_dock(ui);
                self.layers(ui);
                self.tool_rail(ui);
                egui::CentralPanel::no_frame().show(ui, |ui| {
                    self.canvas_header(ui);
                    if let Err(e) = self.canvas(ui) {
                        self.message = format!("Canvas frame {}: {e:#}", self.frame as u32);
                    }
                });
            }
        });
        self.dialogs(&ctx);
        self.animation_dialogs(&ctx);
        self.interface_guide(&ctx);
        self.poll_media(&ctx);
        self.workspace.prefs.setup = self.setup;
        self.paint_count += 1;
        if let Some(path) = self.smoke_path.clone() {
            ctx.request_repaint();
            if self.paint_count >= 8
                && self.smoke_started.elapsed() >= Duration::from_millis(350)
                && !self.smoke_requested
                && (!self.media_ui.browser.is_busy()
                    || self.smoke_started.elapsed() >= Duration::from_secs(5))
            {
                self.smoke_requested = true;
                let layout = self.capture_layout(&ctx);
                if let Err(e) = std::fs::write(
                    path.with_extension("viewport.json"),
                    serde_json::to_vec_pretty(&layout).unwrap_or_default(),
                ) {
                    eprintln!("Capture geometry: {e:#}");
                }
                let ctx = ctx.clone();
                ui.ctx().request_screenshot(move |image| {
                    if let Err(e) = verify::screenshot(&path, &image) {
                        eprintln!("Screenshot failed: {e:#}");
                    } else {
                        println!(
                            "Rig Lab viewport captured: {} ({} × {})",
                            path.display(),
                            image.size[0],
                            image.size[1]
                        );
                    }
                    ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                });
            }
            if self.smoke_started.elapsed() > Duration::from_secs(10) {
                ctx.send_viewport_cmd(egui::ViewportCommand::Close);
            }
        }
    }
}
fn safe_filename(name: &str) -> String {
    let value: String = name
        .chars()
        .map(|c| {
            if c.is_alphanumeric() || c == ' ' || c == '-' || c == '_' {
                c
            } else {
                '_'
            }
        })
        .take(80)
        .collect();
    if value.trim().is_empty() {
        "Untitled".into()
    } else {
        value
    }
}
fn read_document(path: &Path) -> Result<(Document, bool)> {
    if path
        .extension()
        .is_some_and(|e| e.eq_ignore_ascii_case("psd") || e.eq_ignore_ascii_case("png"))
    {
        return Ok((crate::media_jobs::open_media(path)?, false));
    }

    if path.extension().is_some_and(|e| e == "svg") {
        ensure!(
            std::fs::metadata(path)?.len() <= 8 * 1024 * 1024,
            "SVG exceeds 8 MB"
        );
        Ok((
            import::parse(
                &std::fs::read_to_string(path)?,
                path.file_stem()
                    .and_then(|s| s.to_str())
                    .unwrap_or("Imported artwork"),
            )?,
            false,
        ))
    } else {
        let loaded = project_io::load(path)?;
        Ok((
            loaded.document,
            !loaded.migrated
                && loaded.recovery.is_none()
                && path.extension().is_some_and(|e| e == "riglab"),
        ))
    }
}
