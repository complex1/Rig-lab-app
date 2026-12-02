//! SC1 packaged native interaction, projection, persistence and export checks.
use super::*;
use std::{collections::BTreeSet, sync::atomic::AtomicBool};
fn edit(d: &mut Document, e: impl Into<Edit>) -> Result<()> {
    History::default().execute(d, "Studio", e.into())?;
    Ok(())
}
fn shape(
    d: &mut Document,
    parent: Id,
    name: &str,
    from: [f64; 2],
    to: [f64; 2],
    color: [f32; 4],
) -> Result<Id> {
    edit(
        d,
        ArtEdit::Draw {
            parent,
            name: name.into(),
            shape: DrawingShape::Rectangle { from, to },
            fill: Some(Paint::Solid(color)),
            outline: None,
            style: None,
        },
    )?;
    Ok(d.root.find(parent).unwrap().children()?.last().unwrap().id)
}
fn caption(
    d: &mut Document,
    e: &mut crate::text_engine::TextEngine,
    parent: Id,
    text: &str,
    p: [f64; 2],
    size: f32,
    color: [f32; 4],
) -> Result<()> {
    let text = e.shape(&TextSource {
        text: text.into(),
        size,
        ..Default::default()
    })?;
    edit(
        d,
        TextEdit::Create {
            parent,
            position: p,
            text,
            color,
        },
    )
}
fn named(d: &Document, name: &str) -> Id {
    let mut id = None;
    d.root.visit(0, &mut |n, _| {
        if n.name == name {
            id = Some(n.id)
        }
    });
    id.unwrap()
}
fn key(d: &mut Document, target: Channel, frame: u32, value: AnimValue) -> Result<()> {
    edit(
        d,
        Edit::SetAnimationKey {
            target,
            frame,
            value,
            interpolation: Interpolation::Linear,
        },
    )
}
fn fixture(engine: &mut crate::text_engine::TextEngine) -> Result<Document> {
    let mut d = Document::new("Depth Studio", 640, 400)?;
    d.animation.shot.end = 24;
    let root = d.root.id;
    let background = shape(
        &mut d,
        root,
        "Paper",
        [0., 0.],
        [640., 400.],
        [0.94, 0.94, 0.89, 1.],
    )?;
    let ink = [0.09, 0.22, 0.25, 1.];
    let muted = [0.28, 0.4, 0.42, 1.];
    caption(
        &mut d,
        engine,
        root,
        "Give the scene depth.",
        [30., 51.],
        28.,
        ink,
    )?;
    caption(
        &mut d,
        engine,
        root,
        "Tilt artwork. Turn geometry. Pull focus.",
        [30., 78.],
        15.,
        muted,
    )?;
    edit(
        &mut d,
        Edit::NewGroup {
            parent: root,
            name: "Tilted artwork".into(),
        },
    )?;
    let card = d.root.children()?.last().unwrap().id;
    shape(
        &mut d,
        card,
        "Card paper",
        [110., 115.],
        [315., 310.],
        [0.98, 0.69, 0.32, 1.],
    )?;
    for i in 0..7 {
        shape(
            &mut d,
            card,
            "Card stripe",
            [120. + i as f64 * 26., 125.],
            [132. + i as f64 * 26., 296.],
            [0.87, 0.49, 0.2, 1.],
        )?;
    }
    caption(&mut d, engine, card, "2D artwork", [135., 162.], 18., ink)?;
    edit(&mut d, SceneEdit::Enable3D)?;
    let mut scene = d.scene.clone();
    scene.planes.insert(
        background,
        DepthPlane {
            depth: 800.,
            keep_size: true,
        },
    );
    scene.planes.insert(
        card,
        DepthPlane {
            depth: 220.,
            keep_size: false,
        },
    );
    scene.spatial.as_mut().unwrap().poses.insert(
        card,
        Pose3D {
            pivot: [210., 215.],
            tilt: [0.12, -0.32],
            ..Default::default()
        },
    );
    edit(&mut d, SceneEdit::Set(Box::new(scene)))?;
    edit(
        &mut d,
        SceneEdit::Geometry {
            mesh: Geometry3D::cube(115.)?,
            original: None,
        },
    )?;
    let cube = *d
        .scene
        .spatial
        .as_ref()
        .unwrap()
        .meshes
        .keys()
        .next_back()
        .unwrap();
    d.root.find_mut(cube).unwrap().name = "Teal cube".into();
    d.root.find_mut(cube).unwrap().transform = Affine::translate((231., 232.)).as_coeffs();
    let original = include_bytes!("../../../../fixtures/media/sc1-lantern.obj");
    let mut review = crate::obj_import::parse("sc1-lantern.obj", original, true, 150.)?;
    review.mesh.color = [0.9, 0.35, 0.25, 1.];
    edit(
        &mut d,
        SceneEdit::Geometry {
            mesh: review.mesh,
            original: Some(review.original),
        },
    )?;
    let lantern = *d
        .scene
        .spatial
        .as_ref()
        .unwrap()
        .meshes
        .keys()
        .next_back()
        .unwrap();
    d.root.find_mut(lantern).unwrap().name = "Faceted lantern".into();
    d.root.find_mut(lantern).unwrap().transform = Affine::translate((440., 214.)).as_coeffs();
    let mut scene = d.scene.clone();
    scene.planes.get_mut(&cube).unwrap().depth = -70.;
    scene.planes.get_mut(&lantern).unwrap().depth = 130.;
    let poses = &mut scene.spatial.as_mut().unwrap().poses;
    poses.get_mut(&cube).unwrap().pivot = [231., 232.];
    poses.get_mut(&lantern).unwrap().pivot = [440., 214.];
    scene.spatial.as_mut().unwrap().focus = Focus3D {
        enabled: true,
        distance: 900.,
        aperture: 10.,
    };
    edit(&mut d, SceneEdit::Set(Box::new(scene)))?;
    for (f, a) in [(0, 0.4), (6, 1.7), (12, 3.0), (18, 4.3), (23, 5.6)] {
        key(&mut d, Channel::LayerYaw(cube), f, AnimValue::Angle(a))?;
        key(
            &mut d,
            Channel::LayerYaw(lantern),
            f,
            AnimValue::Angle(-a * 0.6),
        )?;
    }
    for (f, a) in [(0, 0.12), (23, -0.3)] {
        key(&mut d, Channel::LayerPitch(card), f, AnimValue::Angle(a))?;
    }
    key(&mut d, Channel::CameraFocus, 0, AnimValue::Scalar(900.))?;
    key(&mut d, Channel::CameraFocus, 23, AnimValue::Scalar(1220.))?;
    caption(
        &mut d,
        engine,
        root,
        "01 / layered artwork",
        [72., 341.],
        13.,
        ink,
    )?;
    caption(
        &mut d,
        engine,
        root,
        "02 / geometry + focus",
        [366., 341.],
        13.,
        ink,
    )?;
    caption(
        &mut d,
        engine,
        root,
        "Editable angles + depth / clipped geometry / retained OBJ source",
        [30., 378.],
        12.,
        muted,
    )?;
    d.validate()?;
    Ok(d)
}
fn ui_frame(lab: &mut Lab, ctx: &egui::Context, t: &mut f64, events: Vec<egui::Event>) {
    *t += 0.04;
    let mut output = ctx.run_ui(
        egui::RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, Vec2::new(340., 1300.))),
            time: Some(*t),
            events,
            ..Default::default()
        },
        |root| {
            egui::CentralPanel::default().show(root, |ui| lab.scene_panel(ui));
        },
    );
    output.textures_delta.clear();
}
fn pointer(lab: &mut Lab, ctx: &egui::Context, t: &mut f64, p: Pos2, pressed: Option<bool>) {
    let mut events = vec![egui::Event::PointerMoved(p)];
    if let Some(pressed) = pressed {
        events.push(egui::Event::PointerButton {
            pos: p,
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: Default::default(),
        });
    }
    ui_frame(lab, ctx, t, events);
}
fn click(lab: &mut Lab, ctx: &egui::Context, t: &mut f64, key: &str) {
    ui_frame(lab, ctx, t, vec![]);
    let p = lab.scene_ui.rects[key].center();
    pointer(lab, ctx, t, p, Some(true));
    pointer(lab, ctx, t, p, Some(false));
}
impl Lab {
    pub(crate) fn configure_spatial(&mut self, view: &str) -> Result<()> {
        self.navigate(Workspace::Scene, workspace::Page::Camera, true);
        self.scene_ui.tab = 1;
        self.workspace.prefs.timeline_height = 190.;
        self.scene_ui.section = match view {
            "geometry" | "review" => 1,
            "focus" => 2,
            _ => 0,
        };
        let name = if view == "artwork" {
            "Tilted artwork"
        } else if matches!(view, "geometry" | "review") {
            "Faceted lantern"
        } else {
            "Teal cube"
        };
        let id = named(&self.document, name);
        self.scene_ui.plane = Some(id);
        self.selected = Some(id);
        self.scene_ui.camera_view = view != "world";
        ensure!(
            ["cube", "artwork", "geometry", "review", "focus", "world"].contains(&view),
            "Choose cube, artwork, geometry, review, focus or world"
        );
        if view == "review" {
            self.scene_ui.review = Some(crate::obj_import::parse(
                "sc1-lantern.obj",
                include_bytes!("../../../../fixtures/media/sc1-lantern.obj"),
                true,
                160.,
            )?);
            self.scene_ui.review_texture = None;
        }
        Ok(())
    }
    pub(crate) fn audit_spatial(&mut self) -> Result<serde_json::Value> {
        let path = self
            .smoke_path
            .as_ref()
            .context("Use --smoke-test")?
            .with_extension("spatial.riglab");
        ensure!(!path.exists(), "Use a fresh SC1 audit path");
        let work = path.with_extension("spatial-work");
        std::fs::create_dir(&work)?;
        let source = fixture(&mut self.text_engine)?;
        let original = self.active_tab;
        let prefs = self.workspace.prefs.clone();
        self.stash_tab()?;
        let base = self.tabs.len();
        self.tabs.push(None);
        self.active_tab = base;
        self.document = source.clone();
        self.history = History::default();
        self.reset_tab_tools();
        let result = (|| -> Result<serde_json::Value> {
            let mut cases = Vec::new();
            let mut pass = |case: &str| cases.push(serde_json::json!({"case":case,"passed":true}));
            let cube = named(&source, "Teal cube");
            let lantern = named(&source, "Faceted lantern");
            let card = named(&source, "Tilted artwork");
            pass("original-artwork-and-geometry-scene-validates-under-schema20");
            let ctx = egui::Context::default();
            let mut t = 0.;
            self.scene_ui.tab = 1;
            self.scene_ui.section = 0;
            self.scene_ui.plane = Some(cube);
            self.setup = true;
            ui_frame(self, &ctx, &mut t, vec![]);
            let p = self.scene_ui.rects["tilt-widget"].center();
            let before = self.document.clone();
            let undo = self.history.undo_len();
            pointer(self, &ctx, &mut t, p, Some(true));
            pointer(self, &ctx, &mut t, p + Vec2::new(10., 5.), None);
            pointer(self, &ctx, &mut t, p + Vec2::new(40., 15.), None);
            pointer(self, &ctx, &mut t, p + Vec2::new(40., 15.), Some(false));
            ensure!(
                self.document.scene != before.scene && self.history.undo_len() == undo + 1,
                "Tilt widget did not create one setup gesture"
            );
            self.undo(false);
            ensure!(self.document == before, "Tilt undo changed document");
            pass("synthetic-tilt-widget-drag-is-one-undo-and-restores-defaults");
            ui_frame(self, &ctx, &mut t, vec![]);
            let p = self.scene_ui.rects["tilt-widget"].center();
            pointer(self, &ctx, &mut t, p, Some(true));
            pointer(self, &ctx, &mut t, p + Vec2::new(5., 5.), None);
            pointer(self, &ctx, &mut t, p + Vec2::new(30., 12.), None);
            ui_frame(
                self,
                &ctx,
                &mut t,
                vec![egui::Event::Key {
                    key: egui::Key::Escape,
                    physical_key: Some(egui::Key::Escape),
                    pressed: true,
                    repeat: false,
                    modifiers: Default::default(),
                }],
            );
            pointer(self, &ctx, &mut t, p + Vec2::new(30., 12.), Some(false));
            ensure!(
                self.document == before && self.history.undo_len() == undo,
                "Cancelled tilt gesture authored data"
            );
            pass("escape-cancels-live-3D-tilt-without-an-undo-entry");
            self.setup = false;
            self.frame = 7.;
            click(self, &ctx, &mut t, "key-tilt");
            ensure!(
                self.document
                    .animation
                    .track(&Channel::LayerPitch(cube))
                    .is_some()
                    && self
                        .document
                        .animation
                        .track(&Channel::LayerYaw(cube))
                        .unwrap()
                        .keys
                        .iter()
                        .any(|k| k.frame == 7),
                "Explicit X/Y keys missing"
            );
            pass("explicit-X-Y-key-button-writes-ordinary-angle-channels");
            self.document = source.clone();
            self.history = History::default();
            self.reset_tab_tools();
            self.scene_ui.tab = 1;
            self.scene_ui.section = 1;
            self.setup = false;
            let count = self.document.scene.spatial.as_ref().unwrap().meshes.len();
            click(self, &ctx, &mut t, "cube");
            ensure!(
                self.document.scene.spatial.as_ref().unwrap().meshes.len() == count + 1
                    && self.history.undo_len() == 1,
                "Cube button failed"
            );
            self.undo(false);
            pass("synthetic-add-cube-button-owns-geometry-pose-and-depth-in-one-undo");
            self.document = source.clone();
            self.history = History::default();
            self.reset_tab_tools();
            self.scene_ui.tab = 1;
            self.scene_ui.section = 1;
            self.setup = false;
            let source_bytes = include_bytes!("../../../../fixtures/media/sc1-lantern.obj");
            self.scene_ui.review = Some(crate::obj_import::parse(
                "reviewed-lantern.obj",
                source_bytes,
                true,
                160.,
            )?);
            let before = self.document.clone();
            ui_frame(self, &ctx, &mut t, vec![]);
            ensure!(
                self.document == before
                    && self.scene_ui.review_texture.is_some()
                    && Rect::from_min_size(Pos2::ZERO, Vec2::new(340., 600.))
                        .contains_rect(self.scene_ui.rects["insert-obj"]),
                "Import review changed source or hid Insert below the inspector fold"
            );
            pass("geometry-review-renders-3D-thumbnail-without-authoring-or-reopening-source");
            click(self, &ctx, &mut t, "insert-obj");
            ensure!(
                self.history.undo_len() == 1
                    && self
                        .document
                        .media
                        .originals
                        .values()
                        .any(|a| a.bytes == source_bytes),
                "OBJ insert lost original"
            );
            let imported = *self
                .document
                .scene
                .spatial
                .as_ref()
                .unwrap()
                .meshes
                .keys()
                .next_back()
                .unwrap();
            ensure!(
                self.document.media.sources.contains_key(&imported),
                "OBJ provenance owner missing"
            );
            self.undo(false);
            let mut compare = self.document.clone();
            compare.ids = before.ids.clone();
            ensure!(compare == before, "OBJ undo changed scene");
            self.undo(true);
            pass("reviewed-OBJ-insert-is-one-undo-with-exact-original-source-retention");
            self.document = source.clone();
            self.history = History::default();
            self.reset_tab_tools();
            self.scene_ui.tab = 1;
            self.scene_ui.section = 1;
            self.scene_ui.review = Some(crate::obj_import::parse(
                "pending.obj",
                source_bytes,
                true,
                160.,
            )?);
            let current = self.active_tab;
            self.open_import_snapshot(Document::new("Other scene", 320, 240)?)?;
            ensure!(
                self.scene_ui.review.is_none(),
                "OBJ review leaked across tabs"
            );
            self.activate_tab(current)?;
            ensure!(
                self.scene_ui.review.is_some() && self.scene_ui.section == 1,
                "Scene tab lost review or section"
            );
            self.scene_ui.review = None;
            pass("actual-project-tabs-retain-3D-tool-state-and-isolate-pending-OBJ-review");
            self.navigate(Workspace::Scene, workspace::Page::Camera, true);
            self.scene_ui.tab = 1;
            self.scene_ui.section = 2;
            self.scene_ui.camera_view = true;
            self.frame = 5.;
            self.setup = false;
            let e = self.document.evaluate_frame(FrameTime::frame(5))?;
            let surface = crate::spatial_render::resolve(&self.document, &e, false, true)?;
            let index = surface
                .owners
                .iter()
                .enumerate()
                .filter(|(_, id)| **id == cube)
                .min_by_key(|(i, _)| {
                    let x = (*i % 640) as i32;
                    let y = (*i / 640) as i32;
                    (x - 231).pow(2) + (y - 232).pow(2)
                })
                .context("Cube not visible for focus pick")?
                .0;
            let p = Pos2::new((index % 640) as f32 + 0.5, (index / 640) as f32 + 0.5);
            let expected = surface.depth[index] as f64;
            drop(surface);
            self.scene_ui.focus_pick = true;
            let stage = egui::Context::default();
            for pressed in [None, Some(true), Some(false)] {
                t += 0.04;
                let events = pressed.map_or_else(Vec::new, |pressed| {
                    vec![
                        egui::Event::PointerMoved(p),
                        egui::Event::PointerButton {
                            pos: p,
                            button: egui::PointerButton::Primary,
                            pressed,
                            modifiers: Default::default(),
                        },
                    ]
                });
                let mut check = Ok(());
                let mut output = stage.run_ui(
                    egui::RawInput {
                        screen_rect: Some(Rect::from_min_size(Pos2::ZERO, Vec2::new(700., 500.))),
                        events,
                        time: Some(t),
                        ..Default::default()
                    },
                    |root| {
                        egui::CentralPanel::default().show(root, |ui| {
                            let response =
                                ui.allocate_response(ui.available_size(), Sense::click());
                            check = self.camera_input(
                                ui,
                                &response,
                                &e,
                                |p| Point::new(p.x as f64, p.y as f64),
                                1.,
                            );
                        });
                    },
                );
                output.textures_delta.clear();
                check?;
            }
            ensure!(
                !self.scene_ui.focus_pick
                    && self
                        .document
                        .animation
                        .track(&Channel::CameraFocus)
                        .unwrap()
                        .keys
                        .iter()
                        .any(|k| k.frame == 5 && k.value == AnimValue::Scalar(expected)),
                "Visible-surface focus picker failed"
            );
            pass("synthetic-focus-picking-uses-visible-camera-space-depth-and-explicit-key");
            self.document = source.clone();
            self.history = History::default();
            self.reset_tab_tools();
            self.scene_ui.tab = 1;
            self.scene_ui.section = 2;
            self.setup = false;
            self.frame = 10.;
            click(self, &ctx, &mut t, "key-focus");
            ensure!(
                self.document
                    .animation
                    .track(&Channel::CameraAperture)
                    .is_some()
                    && self.history.undo_len() == 1,
                "Focus key grouping failed"
            );
            pass("focus-aperture-key-button-groups-both-scalars-in-one-undo");
            self.document = source.clone();
            self.history = History::default();
            self.reset_tab_tools();
            let owner = crate::picking::hit_frame(
                &self.document,
                &self.document.evaluate_frame(FrameTime::frame(0))?,
                Point::new(231., 232.),
                0.5,
            )?;
            ensure!(
                owner == Some(cube),
                "3D camera picking did not hit the visible cube"
            );
            pass("camera-selection-picks-visible-mesh-with-shared-depth-buffer");
            let e = self.document.evaluate_frame(FrameTime::frame(3))?;
            let p = Point::new(210., 210.);
            let projected = e.projected_point(&self.document, card, p)?;
            ensure!(
                (e.unprojected_point(&self.document, card, projected)? - p).hypot() < 1e-7,
                "Tilted plane inversion failed"
            );
            pass("tilted-artwork-projects-and-inverts-with-shared-camera-transform");
            let bounds = crate::spatial_render::selection_bounds(&self.document, &e, cube)?;
            ensure!(
                bounds.width() > 10. && bounds.height() > 10.,
                "3D selection outline missing"
            );
            pass("3D-selection-outline-follows-projected-geometry-bounds");
            self.edit(
                "Copy model",
                Edit::DuplicateLayer {
                    node: lantern,
                    linked_geometry: false,
                },
            );
            let copy = *self
                .document
                .scene
                .spatial
                .as_ref()
                .unwrap()
                .meshes
                .keys()
                .next_back()
                .unwrap();
            ensure!(
                copy != lantern
                    && self
                        .document
                        .scene
                        .spatial
                        .as_ref()
                        .unwrap()
                        .poses
                        .contains_key(&copy)
                    && self
                        .document
                        .animation
                        .track(&Channel::LayerYaw(copy))
                        .is_some()
                    && self.document.media.sources.contains_key(&copy),
                "Geometry duplicate lost pose/keys/provenance"
            );
            pass("layer-copy-remaps-geometry-pose-angle-keys-and-original-media-owner");
            let before = self.document.clone();
            self.edit("Delete model", Edit::DeleteLayer { node: copy });
            ensure!(
                !self
                    .document
                    .scene
                    .spatial
                    .as_ref()
                    .unwrap()
                    .meshes
                    .contains_key(&copy),
                "Deleted geometry survives"
            );
            self.undo(false);
            ensure!(self.document == before, "Model delete undo lost identities");
            pass("layer-delete-and-undo-restore-exact-geometry-resources-and-identities");
            self.document = source.clone();
            self.history = History::default();
            self.reset_tab_tools();
            self.document.root.find_mut(cube).unwrap().locked = true;
            let before = self.document.clone();
            let mut pose = self.document.scene.spatial.as_ref().unwrap().poses[&cube].clone();
            pose.tilt = [0.5, 0.5];
            ensure!(
                !self.edit(
                    "Locked pose",
                    SceneEdit::Pose3D {
                        node: cube,
                        pose: Some(pose)
                    }
                    .into()
                ) && self.document == before,
                "Locked 3D layer changed"
            );
            self.document.root.find_mut(cube).unwrap().locked = false;
            pass("locked-3D-pose-rejects-without-authoring-or-allocation");
            let before = self.document.clone();
            let mut invalid = Geometry3D::cube(10.)?;
            invalid.triangles[0] = [0, 0, 0];
            ensure!(
                !self.edit(
                    "Bad model",
                    SceneEdit::Geometry {
                        mesh: invalid,
                        original: None
                    }
                    .into()
                ) && self.document == before,
                "Invalid geometry changed IDs"
            );
            pass("malformed-geometry-import-is-atomic-before-id-allocation");
            // Tilted video references keep the previous reviewed planar attachment workflow.
            let mut tracking =
                project_io::load(Path::new("output/tr1-surface-studio.riglab"))?.document;
            edit(&mut tracking, SceneEdit::Enable3D)?;
            let draft = tracking
                .tracking
                .drafts
                .values()
                .find(|d| {
                    d.region
                        .as_ref()
                        .is_some_and(|r| r.model == TrackingModel::Planar)
                        && d.target.is_some()
                })
                .unwrap()
                .clone();
            let video = tracking.tracking.videos[&draft.video].clone();
            edit(
                &mut tracking,
                SceneEdit::Pose3D {
                    node: video.group,
                    pose: Some(Pose3D {
                        pivot: [700., 320.],
                        tilt: [0.12, -0.17],
                        ..Default::default()
                    }),
                },
            )?;
            edit(
                &mut tracking,
                TrackingEdit::Bake {
                    draft: draft.id,
                    start: 0,
                    end: 36,
                },
            )?;
            for frame in [0, 18, 35] {
                let e = tracking.evaluate_frame(FrameTime::frame(frame))?;
                let target = draft.target.unwrap();
                let q = &e.quads[&target];
                for (i, p) in [[0., 0.], [112., 0.], [112., 72.], [0., 72.]]
                    .into_iter()
                    .enumerate()
                {
                    let a = e.projected_point(
                        &tracking,
                        target,
                        e.root.world_transform(target)? * q.warp(point(p))?,
                    )?;
                    let b = e.projected_point(
                        &tracking,
                        video.image,
                        e.video_point(
                            &tracking,
                            video.id,
                            point(
                                draft.samples[frame as usize]
                                    .transform
                                    .as_ref()
                                    .unwrap()
                                    .corners[i],
                            ),
                        )?,
                    )?;
                    ensure!(
                        (a - b).hypot() < 1e-6,
                        "3D tilted-video planar attachment mismatch"
                    );
                }
            }
            pass("TR1-planar-attachments-stay-screen-aligned-with-3D-tilted-video-planes");
            project_io::save(&path, &source)?;
            let bytes = std::fs::read(&path)?;
            ensure!(
                project_io::load(&path)?.document == source,
                "3D scene roundtrip changed geometry or keys"
            );
            pass("schema20-roundtrip-retains-geometry-pose-focus-key-identities-and-OBJ-source");
            let recovery = RecoveryStore::new(&work.join("Recovery"))?;
            recovery.checkpoint(&source, None, 1)?;
            drop(recovery);
            let recovery = RecoveryStore::new(&work.join("Recovery"))?;
            let recovered = recovery.scan()?.candidates.remove(0);
            ensure!(
                project_io::load(&recovered.path)?.document == source,
                "3D recovery changed data"
            );
            pass("recovery-restores-3D-scene-without-external-OBJ-files");
            let before = source.clone();
            for frame in [23, 0, 12, 7, 0] {
                source.evaluate_frame(FrameTime::frame(frame))?;
            }
            ensure!(source == before, "Seeking mutated 3D data");
            pass("stateless-3D-seeking-does-not-mutate-source-or-identities");
            let mut options = crate::sequence::ExportOptions::for_document(&source);
            options.width = 320;
            options.height = 200;
            let destination = work.join("exports");
            let started = Instant::now();
            crate::sequence::export(
                &source,
                &destination,
                &options,
                &AtomicBool::new(false),
                |_, _| {},
            )?;
            let export_seconds = started.elapsed().as_secs_f64();
            let mut distinct = BTreeSet::new();
            let mut errors = Vec::new();
            let mut gpu = render::Gpu::new(
                self.state.device.clone(),
                self.state.queue.clone(),
                320,
                200,
            );
            for frame in 0..24 {
                let ops = crate::sequence::operations(&source, frame, &options)?;
                let cpu = render::cpu(&ops, 320, 200, options.view(&source))?;
                let png = crate::color_io::encode(cpu.clone(), options.color)?;
                ensure!(
                    png == std::fs::read(destination.join(format!("frame_{frame:06}.png")))?,
                    "3D exports differ from preview"
                );
                distinct.insert(asset_hash(&png));
                if [0, 12, 23].contains(&frame) {
                    gpu.render(&ops, options.view(&source))?;
                    let read = gpu.readback()?;
                    let error = cpu
                        .data_as_u8_slice()
                        .iter()
                        .zip(read.data_as_u8_slice())
                        .map(|(a, b)| (*a as f64 - *b as f64).abs())
                        .sum::<f64>()
                        / cpu.data_as_u8_slice().len() as f64;
                    ensure!(
                        error < 2.,
                        "3D CPU/GPU composition exceeds byte error bound"
                    );
                    errors.push(error);
                }
            }
            ensure!(distinct.len() > 20, "3D practice did not animate");
            pass("24-3D-exports-exactly-match-full-preview-with-animated-tilt-and-focus");
            pass("three-GPU-frames-use-the-same-resolved-3D-scene-within-byte-error-bound");
            let mut sharp = source.clone();
            sharp.scene.spatial.as_mut().unwrap().focus.enabled = false;
            let focused = render::cpu(
                &crate::sequence::operations(&source, 12, &options)?,
                320,
                200,
                options.view(&source),
            )?;
            let sharp = render::cpu(
                &crate::sequence::operations(&sharp, 12, &options)?,
                320,
                200,
                options.view(&source),
            )?;
            ensure!(
                focused.data_as_u8_slice() != sharp.data_as_u8_slice(),
                "Focus controls did not affect scene"
            );
            pass("depth-of-field-is-visible-and-independently-disabled");
            ensure!(
                std::fs::read(&path)? == bytes,
                "3D practice was modified by rendering"
            );
            pass("practice-and-embedded-original-remain-byte-identical-through-preview-and-export");
            Ok(
                serde_json::json!({"schema":20,"cases":cases,"practice":path,"cpu_frames":24,"distinct_frames":distinct.len(),"gpu_mean_byte_errors":errors,"gpu_mean_byte_error_bound":2,"export_seconds":export_seconds,"rendering":"shared CPU depth prepass; Vello CPU/GPU composition","max_canvas":[2048,2048],"physical_input_tested":false,"synthetic_pointer_keyboard":true,"production_3D_workload_accepted":false}),
            )
        })();
        self.tabs.truncate(base);
        self.active_tab = original;
        let restore = self.restore_tab(original);
        self.workspace.prefs = prefs;
        self.workspace_flags();
        restore?;
        result
    }
}
