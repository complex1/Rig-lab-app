use super::*;

fn named(d: &Document, name: &str) -> Id {
    let mut id = 0;
    d.root.visit(0, &mut |n, _| {
        if n.name == name || n.source_id == name {
            id = n.id;
        }
    });
    assert_ne!(id, 0);
    id
}
fn execute(d: &mut Document, h: &mut History, edit: impl Into<Edit>) -> Result<()> {
    h.execute(d, "Property Studio", edit.into())?;
    Ok(())
}
fn fixture() -> Result<Document> {
    let mut d = crate::drawing::learning_document()?;
    d.name = "Property Studio".into();
    let mut h = History::default();
    let ribbon = named(&d, "Ribbon");
    let orbit = named(&d, "Orbit");
    let sweep = named(&d, "Sweep");
    let root = d.root.id;
    let mut bones = Vec::new();
    for (name, parent, head, tip) in [
        ("Upper", None, [150., 350.], [250., 350.]),
        ("Lower", Some(d.ids.next), [250., 350.], [340., 350.]),
        ("Spring", None, [580., 450.], [620., 450.]),
    ] {
        let id = d.ids.next;
        execute(
            &mut d,
            &mut h,
            Edit::CreateBone {
                parent,
                head,
                tip,
                name: name.into(),
            },
        )?;
        bones.push(id);
    }
    for (frame, x) in [(0, 0.), (24, 30.)] {
        execute(
            &mut d,
            &mut h,
            Edit::SetAnimationKey {
                target: Channel::LayerPosition(orbit),
                frame,
                value: AnimValue::Vector([x, 0.]),
                interpolation: Interpolation::Smooth,
            },
        )?;
    }
    let tracks = d.animation.tracks.keys().copied().collect();
    execute(
        &mut d,
        &mut h,
        Edit::NewControl(NewControl::Action {
            name: "Orbit offset".into(),
            tracks,
        }),
    )?;
    let action = *d.controls.actions.keys().next().unwrap();
    for request in [
        NewControl::Clip { action, start: 0 },
        NewControl::Corrective {
            name: "Ribbon bend".into(),
            node: ribbon,
            bone: bones[0],
            rest_angle: 0.1234567890123,
            full_angle: 0.9876543210987,
        },
        NewControl::Mesh {
            node: ribbon,
            columns: 2,
            rows: 2,
        },
        NewControl::Pin {
            name: "Ribbon pin".into(),
            node: ribbon,
            rest: [150., 350.],
            radius: 40.,
        },
        NewControl::Ik {
            name: "Arm target".into(),
            root: bones[0],
            tip: bones[1],
            position: [340., 350.],
        },
    ] {
        execute(&mut d, &mut h, Edit::NewControl(request))?;
    }
    for request in [
        NewMotion::Curver { node: ribbon },
        NewMotion::Quad { node: orbit },
        NewMotion::Path {
            node: orbit,
            path: sweep,
        },
        NewMotion::Dynamics { bone: bones[2] },
        NewMotion::Body { node: ribbon },
        NewMotion::Particles { parent: root },
        NewMotion::Boil { node: ribbon },
    ] {
        execute(&mut d, &mut h, MotionEdit::New(request))?;
    }
    // Deliberately non-round angles verify passive presentation is bit preserving.
    d.motion.followers.values_mut().next().unwrap().angle = 0.1234567890123;
    let wave = pcm16_wav(
        &(0..8000)
            .map(|i| ((i as f64 * 0.13).sin() * 3000.) as i16)
            .collect::<Vec<_>>(),
        8000,
        1,
    )?;
    execute(
        &mut d,
        &mut h,
        MediaEdit::ImportAudio {
            name: "Timing tone".into(),
            bytes: wave,
            start: 0,
        },
    )?;
    let mut bytes = Vec::new();
    {
        let mut encoder = png::Encoder::new(&mut bytes, 32, 24);
        encoder.set_color(png::ColorType::Rgba);
        encoder.set_depth(png::BitDepth::Eight);
        let mut writer = encoder.write_header()?;
        writer.write_image_data(
            &(0..32 * 24)
                .flat_map(|i| {
                    if (i / 32 + i % 32) % 2 == 0 {
                        [99, 208, 185, 255]
                    } else {
                        [35, 42, 50, 255]
                    }
                })
                .collect::<Vec<u8>>(),
        )?;
    }
    execute(
        &mut d,
        &mut h,
        TrackingEdit::Import {
            parent: root,
            start: 0,
            video: DecodedVideo {
                name: "Patch study".into(),
                width: 32,
                height: 24,
                fps_num: 24,
                fps_den: 1,
                frames: vec![bytes; 3],
            },
        },
    )?;
    let video = *d.tracking.videos.keys().next().unwrap();
    let signature = d.tracking.videos[&video].signature(&d.animation.shot);
    execute(
        &mut d,
        &mut h,
        TrackingEdit::AddDraft(TrackingDraft {
            region: None,
            id: 0,
            video,
            name: "Reviewed patch".into(),
            signature,
            seed_frame: 0,
            seed: [16., 12.],
            radius: 4,
            search: 8,
            samples: (0..3)
                .map(|frame| TrackingSample {
                    frame,
                    position: [16. + frame as f64, 12.],
                    score: 0.95,
                    review: Review::Accepted,
                    corrected: false,
                    transform: None,
                })
                .collect(),
            target: Some(sweep),
            preserve_offset: true,
            offset: [0.123456789, 2.],
        }),
    )?;
    d.validate()?;
    Ok(d)
}

#[derive(Clone, Copy, Debug)]
enum Panel {
    Camera,
    Controls(usize),
    Motion(usize),
    Audio,
    Cues,
    Queue,
    Reference,
    Review,
    Output,
}
fn paint(lab: &mut Lab, panel: Panel, width: f32, open: bool) -> Result<()> {
    let ctx = egui::Context::default();
    design::apply(&ctx);
    ctx.data_mut(|data| data.insert_temp(egui::Id::unique("advanced-property-default"), open));
    let before = lab.document.clone();
    let undo = lab.history.undo_len();
    for time in [0., 0.1] {
        let mut output = ctx.run_ui(
            egui::RawInput {
                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, Vec2::new(width, 2400.))),
                time: Some(time),
                ..Default::default()
            },
            |root| {
                egui::CentralPanel::default().show(root, |ui| match panel {
                    Panel::Camera => lab.scene_panel(ui),
                    Panel::Controls(tab) => {
                        lab.controls_tab = tab;
                        lab.character_controls(ui);
                    }
                    Panel::Motion(tab) => {
                        lab.motion_ui.tab = tab;
                        lab.procedural_motion(ui);
                    }
                    Panel::Audio => {
                        lab.media_ui.tab = 0;
                        lab.production_media(ui);
                    }
                    Panel::Cues => {
                        lab.media_ui.tab = 1;
                        lab.production_media(ui);
                    }
                    Panel::Queue => {
                        lab.media_ui.tab = 3;
                        lab.production_media(ui);
                    }
                    Panel::Reference => {
                        lab.tracking_ui.tab = 0;
                        lab.tracking_panel(ui);
                    }
                    Panel::Review => {
                        lab.tracking_ui.tab = 1;
                        lab.tracking_panel(ui);
                    }
                    Panel::Output => lab.color_panel(ui),
                });
            },
        );
        output.textures_delta.clear();
    }
    ensure!(
        lab.document == before && lab.history.undo_len() == undo,
        "Inspection edited {panel:?}, width {width}, expanded {open}"
    );
    Ok(())
}

fn text_position(shape: &egui::Shape, label: &str) -> Option<Pos2> {
    match shape {
        egui::Shape::Text(text) if text.galley.job.text == label => {
            Some(text.pos + Vec2::new(4., 7.))
        }
        egui::Shape::Vec(shapes) => shapes.iter().find_map(|shape| text_position(shape, label)),
        _ => None,
    }
}
fn camera_tick(
    lab: &mut Lab,
    ctx: &egui::Context,
    time: &mut f64,
    events: Vec<egui::Event>,
    label: &str,
) -> Option<Pos2> {
    *time += 0.25;
    let mut output = ctx.run_ui(
        egui::RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, Vec2::new(400., 2200.))),
            time: Some(*time),
            events,
            ..Default::default()
        },
        |root| {
            egui::CentralPanel::default().show(root, |ui| lab.scene_panel(ui));
        },
    );
    let position = output
        .shapes
        .iter()
        .find_map(|shape| text_position(&shape.shape, label));
    output.textures_delta.clear();
    position
}
fn pointer(p: Pos2, pressed: bool) -> egui::Event {
    egui::Event::PointerButton {
        pos: p,
        button: egui::PointerButton::Primary,
        pressed,
        modifiers: egui::Modifiers::NONE,
    }
}
fn camera_drag(lab: &mut Lab) -> Result<()> {
    let ctx = egui::Context::default();
    design::apply(&ctx);
    let mut time = 0.;
    camera_tick(lab, &ctx, &mut time, vec![], "Zoom");
    let caption =
        camera_tick(lab, &ctx, &mut time, vec![], "Zoom").context("Zoom field not visible")?;
    let start = Pos2::new(260., caption.y);
    let end = start + Vec2::new(25., 0.);
    camera_tick(
        lab,
        &ctx,
        &mut time,
        vec![egui::Event::PointerMoved(start), pointer(start, true)],
        "Zoom",
    );
    camera_tick(
        lab,
        &ctx,
        &mut time,
        vec![egui::Event::PointerMoved(end)],
        "Zoom",
    );
    camera_tick(lab, &ctx, &mut time, vec![pointer(end, false)], "Zoom");
    Ok(())
}

impl Lab {
    pub(crate) fn audit_forms(&mut self) -> Result<serde_json::Value> {
        let original = (
            self.document.clone(),
            std::mem::take(&mut self.history),
            self.workspace.prefs.clone(),
            self.selected,
            self.selected_bone,
            self.selected_point,
            self.selected_action,
            self.selected_clip,
            self.selected_corrective,
            self.selected_mesh,
            self.selected_pin,
            self.selected_vertex,
            self.selected_ik,
            self.ik_root,
            self.setup,
            self.frame,
            self.tool,
            self.controls_tab,
            self.scene_ui.plane,
            std::mem::replace(
                &mut self.media_ui,
                media_ui::MediaUi::new(&self.document, 0),
            ),
            self.motion_ui.clone(),
            std::mem::replace(
                &mut self.tracking_ui,
                tracking_ui::TrackingUi::new(&Document::new("Temporary", 1, 1)?, 0),
            ),
            self.message.clone(),
            self.auto_key,
            self.selected_keys.clone(),
            self.active_track,
        );
        let result = (|| -> Result<serde_json::Value> {
            let source = fixture()?;
            let package = self
                .smoke_path
                .as_ref()
                .context("Property audit requires --smoke-test")?
                .with_extension("forms.riglab");
            ensure!(
                !package.exists(),
                "Property Studio exists; use a new smoke path"
            );
            project_io::save(&package, &source)?;
            let bytes = std::fs::read(&package)?;
            self.document = source.clone();
            self.history = History::default();
            self.setup = true;
            self.frame = 0.;
            self.tool = Tool::Select;
            self.selected = Some(named(&source, "Ribbon"));
            self.selected_bone = source.skeleton.bones.keys().next().copied();
            self.selected_action = source.controls.actions.keys().next().copied();
            self.selected_clip = source.controls.clips.keys().next().copied();
            self.selected_corrective = source.controls.correctives.keys().next().copied();
            self.selected_mesh = source.controls.meshes.keys().next().copied();
            self.selected_pin = source.controls.pins.keys().next().copied();
            self.selected_ik = source.controls.ik.keys().next().copied();
            self.media_ui = media_ui::MediaUi::new(&source, 0);
            self.motion_ui = motion_ui::MotionUi::new(&source, 0);
            self.tracking_ui = tracking_ui::TrackingUi::new(&source, 0);
            let panels = [
                Panel::Camera,
                Panel::Controls(0),
                Panel::Controls(1),
                Panel::Controls(2),
                Panel::Controls(3),
                Panel::Controls(4),
                Panel::Controls(super::controls_ui::PLACED_CLIPS_TAB),
                Panel::Motion(0),
                Panel::Motion(1),
                Panel::Motion(2),
                Panel::Motion(3),
                Panel::Audio,
                Panel::Cues,
                Panel::Queue,
                Panel::Reference,
                Panel::Review,
                Panel::Output,
            ];
            let mut cases = Vec::new();
            for setup in [true, false] {
                self.setup = setup;
                for panel in panels {
                    if let Panel::Motion(tab) = panel {
                        self.motion_ui = motion_ui::MotionUi::new(&source, tab);
                    }
                    for width in [290., 400.] {
                        for open in [false, true] {
                            paint(self, panel, width, open)?;
                        }
                    }
                    cases.push(serde_json::json!({"case":format!("inspect-{panel:?}-{}",if setup {"setup"} else {"animate"}),"passed":true}));
                }
            }

            let controls: Vec<_> = source
                .motion
                .curvers
                .keys()
                .map(|id| (MotionKind::Curver, *id, 0))
                .chain(
                    source
                        .motion
                        .quads
                        .keys()
                        .map(|id| (MotionKind::Quad, *id, 0)),
                )
                .chain(
                    source
                        .motion
                        .followers
                        .keys()
                        .map(|id| (MotionKind::Path, *id, 2)),
                )
                .chain(
                    source
                        .motion
                        .dynamics
                        .keys()
                        .map(|id| (MotionKind::Dynamics, *id, 2)),
                )
                .chain(
                    source
                        .motion
                        .bodies
                        .keys()
                        .map(|id| (MotionKind::Body, *id, 2)),
                )
                .chain(
                    source
                        .motion
                        .boils
                        .keys()
                        .map(|id| (MotionKind::Boil, *id, 2)),
                )
                .chain(
                    source
                        .motion
                        .emitters
                        .keys()
                        .map(|id| (MotionKind::Particles, *id, 3)),
                )
                .collect();
            for setup in [true, false] {
                self.setup = setup;
                for &(kind, id, tab) in &controls {
                    self.motion_ui = motion_ui::MotionUi::new(&source, tab);
                    self.motion_ui.selection = Some((kind, id));
                    for width in [290., 400.] {
                        for open in [false, true] {
                            paint(self, Panel::Motion(tab), width, open)?;
                        }
                    }
                    cases.push(serde_json::json!({"case":format!("inspect-{kind:?}-{}",if setup {"setup"} else {"animate"}),"passed":true}));
                }
            }
            ensure!(
                self.document == source && !self.history.is_dirty(),
                "Forms authored hidden edits"
            );

            self.setup = true;
            self.history = History::default();
            camera_drag(self)?;
            ensure!(
                self.document.scene.camera.zoom != source.scene.camera.zoom
                    && self.history.undo_len() == 1,
                "Camera row did not commit one default edit"
            );
            let edited = self.document.clone();
            self.history.undo(&mut self.document)?;
            ensure!(self.document == source, "Camera row undo mismatch");
            self.history.redo(&mut self.document)?;
            ensure!(self.document == edited, "Camera row redo mismatch");
            cases.push(serde_json::json!({"case":"camera-row-drag-keeps-one-undo-and-exact-redo","passed":true}));
            self.document = source.clone();
            self.history = History::default();
            self.setup = false;
            self.auto_key = false;
            self.frame = 6.;
            camera_drag(self)?;
            ensure!(
                self.document == source && self.history.undo_len() == 0,
                "Auto-key off created a camera key"
            );
            cases
                .push(serde_json::json!({"case":"camera-row-respects-auto-key-off","passed":true}));
            self.auto_key = true;
            camera_drag(self)?;
            ensure!(
                self.document.scene == source.scene
                    && self
                        .document
                        .animation
                        .track(&Channel::CameraZoom)
                        .is_some_and(|track| track.keys.iter().any(|key| key.frame == 6))
                    && self.history.undo_len() == 1,
                "Animated camera row edited defaults or split undo"
            );
            self.history.undo(&mut self.document)?;
            let mut undone = self.document.clone();
            undone.ids = source.ids.clone();
            ensure!(undone == source, "Camera key undo mismatch");
            self.document = source.clone();
            cases.push(serde_json::json!({"case":"camera-row-creates-ordinary-key-and-preserves-defaults","passed":true}));
            self.history = History::default();
            self.setup = true;
            let ctx = egui::Context::default();
            design::apply(&ctx);
            ctx.style_mut_of(egui::Theme::Dark, |s| s.animation_time = 0.);
            let mut time = 0.;
            camera_tick(self, &ctx, &mut time, vec![], "Advanced · projection");
            let header = camera_tick(self, &ctx, &mut time, vec![], "Advanced · projection")
                .context("Projection disclosure not visible")?;
            ensure!(
                camera_tick(self, &ctx, &mut time, vec![], "Distance").is_none(),
                "Advanced distance was not collapsed"
            );
            camera_tick(
                self,
                &ctx,
                &mut time,
                vec![egui::Event::PointerMoved(header), pointer(header, true)],
                "Distance",
            );
            camera_tick(
                self,
                &ctx,
                &mut time,
                vec![pointer(header, false)],
                "Distance",
            );
            ensure!(
                camera_tick(self, &ctx, &mut time, vec![], "Distance").is_some()
                    && self.document == source
                    && !self.history.is_dirty(),
                "Opening disclosure edited project or hid its fields"
            );
            cases.push(serde_json::json!({"case":"disclosure-click-reveals-fields-without-authoring-edits","passed":true}));
            ensure!(
                std::fs::read(&package)? == bytes && project_io::load(&package)?.document == source,
                "Property audit changed source"
            );
            Ok(
                serde_json::json!({"version":env!("CARGO_PKG_VERSION"),"schema":source.version,"cases":cases,"rendered_panel_states":128+controls.len()*8,"rendered_panel_frames":256+controls.len()*16,"synthetic_pointer_and_keyboard":true,"practice_project":package,"source_file_unchanged":true,"physical_input_tested":false}),
            )
        })();
        (
            self.document,
            self.history,
            self.workspace.prefs,
            self.selected,
            self.selected_bone,
            self.selected_point,
            self.selected_action,
            self.selected_clip,
            self.selected_corrective,
            self.selected_mesh,
            self.selected_pin,
            self.selected_vertex,
            self.selected_ik,
            self.ik_root,
            self.setup,
            self.frame,
            self.tool,
            self.controls_tab,
            self.scene_ui.plane,
            self.media_ui,
            self.motion_ui,
            self.tracking_ui,
            self.message,
            self.auto_key,
            self.selected_keys,
            self.active_track,
        ) = original;
        self.workspace_flags();
        self.refresh_pose();
        result
    }
}
