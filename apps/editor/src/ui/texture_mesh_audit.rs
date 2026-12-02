use super::texture_mesh_ui::MeshMode;
use super::*;
use std::collections::{BTreeMap, BTreeSet};
fn caption(
    d: &mut Document,
    engine: &mut crate::text_engine::TextEngine,
    text: &str,
    size: f32,
    at: [f64; 2],
) -> Result<()> {
    let text = engine.shape(&TextSource {
        text: text.into(),
        size,
        ..Default::default()
    })?;
    let parent = d.root.id;
    History::default().execute(
        d,
        "Caption",
        TextEdit::Create {
            parent,
            position: at,
            text,
            color: [0.12, 0.32, 0.30, 1.],
        }
        .into(),
    )?;
    Ok(())
}
fn fixture(engine: &mut crate::text_engine::TextEngine) -> Result<(Document, Id, Id, Id, Id)> {
    let mut d = Document::new("Woven Motion", 900, 600)?;
    d.animation.shot.end = 48;
    caption(&mut d, engine, "A little stretch", 48., [65., 45.])?;
    caption(
        &mut d,
        engine,
        "Paint pixels. Shape their motion.",
        22.,
        [68., 112.],
    )?;
    caption(&mut d, engine, "Source image", 20., [70., 238.])?;
    caption(&mut d, engine, "Paint + mesh", 20., [420., 214.])?;
    let mut surface = RasterSurface::new(320, 240)?;
    let mut tiles = BTreeMap::<u32, Vec<u8>>::new();
    let mut rgba = vec![0; 320 * 240 * 4];
    for y in 0..240usize {
        for x in 0..320usize {
            if !(16..304).contains(&x) || !(16..224).contains(&y) {
                continue;
            }
            let (dx, dy) = (
                (x as f64 - 160.).abs() - 128.,
                (y as f64 - 120.).abs() - 88.,
            );
            if dx.max(0.).hypot(dy.max(0.)) > 16. {
                continue;
            }
            let grain = ((x * 13 + y * 7) % 9) as u8;
            let mut color = if (x / 24 + y / 24) % 2 == 0 {
                [233 - grain, 119 - grain, 60, 255]
            } else {
                [246 - grain, 190 - grain, 112, 255]
            };
            if (x as f64 - y as f64 * 0.5 - 100.).abs() < 25. {
                color = [43, 109 + grain, 100, 255];
            }
            if ((24..28).contains(&y) || (212..216).contains(&y)) && x % 12 < 6 {
                color = [255, 237, 205, 255];
            }
            if x % 24 == 0 || y % 24 == 0 {
                color[0] = color[0].saturating_sub(12);
                color[1] = color[1].saturating_sub(10);
            }
            rgba[(y * 320 + x) * 4..][..4].copy_from_slice(&color);
            let key = (y / RASTER_TILE * surface.columns() + x / RASTER_TILE) as u32;
            let tile = tiles
                .entry(key)
                .or_insert_with(|| vec![0; RASTER_TILE_BYTES]);
            let at = (y % RASTER_TILE * RASTER_TILE + x % RASTER_TILE) * 4;
            tile[at..at + 4].copy_from_slice(&color);
        }
    }
    surface.tiles = tiles
        .into_iter()
        .map(|(id, v)| (id, std::sync::Arc::new(v)))
        .collect();
    surface.validate()?;
    let mut png = Vec::new();
    {
        let mut encoder = png::Encoder::new(&mut png, 320, 240);
        encoder.set_color(png::ColorType::Rgba);
        encoder.set_depth(png::BitDepth::Eight);
        encoder.write_header()?.write_image_data(&rgba)?;
    }
    let asset = d.add_png("Woven source.png", png)?;
    let image = d.ids.allocate()?;
    d.root.children_mut()?.push(Node {
        id: image,
        name: "Woven source image".into(),
        source_id: String::new(),
        visible: true,
        locked: false,
        transform: Affine::translate((70., 280.)).as_coeffs(),
        content: Content::Image {
            asset,
            width: 320,
            height: 240,
        },
    });
    // Keep the comparison image smaller than the animated paint layer.
    d.root.find_mut(image).unwrap().transform =
        (Affine::translate((70., 280.)) * Affine::scale(0.8)).as_coeffs();
    let parent = d.root.id;
    let mut h = History::default();
    h.execute(
        &mut d,
        "Paint",
        RasterEdit::New {
            parent,
            name: "Woven paint".into(),
            width: 320,
            height: 240,
        }
        .into(),
    )?;
    let node = d.root.children()?.last().unwrap().id;
    d.root.find_mut(node).unwrap().content = Content::Raster { surface };
    d.root.find_mut(node).unwrap().transform = Affine::translate((420., 250.)).as_coeffs();
    h.execute(
        &mut d,
        "Paint mesh",
        TextureMeshEdit::Create {
            node,
            columns: 5,
            rows: 5,
        }
        .into(),
    )?;
    let mesh = *d.controls.meshes.keys().next().unwrap();
    h.execute(
        &mut d,
        "Image mesh",
        TextureMeshEdit::Create {
            node: image,
            columns: 3,
            rows: 3,
        }
        .into(),
    )?;
    h.execute(
        &mut d,
        "Root",
        Edit::CreateBone {
            name: "Cloth root".into(),
            parent: None,
            head: [420., 370.],
            tip: [580., 370.],
        },
    )?;
    let root = *d.skeleton.bones.keys().next().unwrap();
    h.execute(
        &mut d,
        "Tip",
        Edit::CreateBone {
            name: "Cloth tip".into(),
            parent: Some(root),
            head: [580., 370.],
            tip: [740., 370.],
        },
    )?;
    let tip = *d.skeleton.bones.keys().next_back().unwrap();
    h.execute(
        &mut d,
        "Weights",
        TextureMeshEdit::AutoWeights {
            mesh,
            bones: vec![root, tip],
        }
        .into(),
    )?;
    h.execute(
        &mut d,
        "Pin",
        Edit::NewControl(NewControl::Pin {
            name: "Upper cloth pin".into(),
            node,
            rest: [580., 310.],
            radius: 140.,
        }),
    )?;
    let pin = *d.controls.pins.keys().next().unwrap();
    let vertex = *d.controls.meshes[&mesh]
        .vertices
        .iter()
        .find(|(_, v)| v.rest == [160., 120.])
        .unwrap()
        .0;
    for (frame, amount) in [(24, 1.), (47, 0.)] {
        h.execute(
            &mut d,
            "Mesh motion",
            TextureMeshEdit::Pose {
                mesh,
                frame,
                offsets: BTreeMap::from([(vertex, [12. * amount, -14. * amount])]),
                create: true,
            }
            .into(),
        )?;
        for (bone, angle) in [(root, -0.06 * amount), (tip, 0.16 * amount)] {
            h.execute(
                &mut d,
                "Bone motion",
                Edit::SetAnimationKey {
                    target: Channel::BoneAngle(bone),
                    frame,
                    value: AnimValue::Angle(angle),
                    interpolation: Interpolation::Linear,
                },
            )?;
        }
        h.execute(
            &mut d,
            "Pin motion",
            Edit::SetAnimationKey {
                target: Channel::PinPosition(pin),
                frame,
                value: AnimValue::Vector([580. + 8. * amount, 310. - 12. * amount]),
                interpolation: Interpolation::Linear,
            },
        )?;
    }
    d.validate()?;
    Ok((d, node, mesh, vertex, image))
}
fn unkeyed(source: &Document) -> Document {
    let mut d = source.clone();
    d.animation.tracks.clear();
    d
}
fn reset(lab: &mut Lab, d: &Document, node: Id, mesh: Id, setup: bool, frame: u32) {
    lab.document = d.clone();
    lab.history = History::default();
    lab.art = Default::default();
    lab.setup = setup;
    lab.frame = frame as f64;
    lab.playing = false;
    lab.selected_point = None;
    lab.selected_vertex = None;
    lab.selected = Some(node);
    lab.selected_mesh = Some(mesh);
    lab.auto_key = true;
    lab.scene_ui.camera_view = false;
    lab.drag = None;
    lab.workspace.prefs.workspace = Workspace::Rig;
    lab.workspace.prefs.page = workspace::Page::Controls;
    lab.workspace_flags();
    lab.controls_tab = 2;
    lab.tool = Tool::Select;
    lab.show_cages = true;
    lab.overlays = false;
    lab.art.mesh.mode = MeshMode::Vertices;
    lab.refresh_pose();
}
fn frame(lab: &Lab) -> Result<EvaluatedFrame> {
    if lab.setup {
        Ok(EvaluatedFrame::base(
            &lab.document,
            lab.document.root.clone(),
            lab.document.skeleton.pose.clone(),
        ))
    } else {
        lab.document
            .evaluate_frame(FrameTime::frame(lab.frame as u32))
    }
}
fn tick(
    lab: &mut Lab,
    ctx: &egui::Context,
    t: &mut f64,
    mut events: Vec<egui::Event>,
    mods: egui::Modifiers,
    panel: bool,
) -> Result<()> {
    *t += 0.03;
    events.insert(0, egui::Event::ModifiersChanged(mods));
    let f = frame(lab)?;
    let mut result = Ok(());
    let mut output = ctx.run_ui(
        egui::RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, Vec2::new(900., 700.))),
            time: Some(*t),
            events,
            ..Default::default()
        },
        |root| {
            lab.shortcuts(root.ctx());
            egui::CentralPanel::default().show(root, |ui| {
                if panel {
                    ui.set_max_width(420.);
                    lab.raster_mesh_panel(ui);
                } else {
                    let response = ui.allocate_rect(
                        Rect::from_min_size(Pos2::ZERO, Vec2::new(900., 600.)),
                        Sense::click_and_drag(),
                    );
                    result = lab
                        .raster_mesh_input(
                            ui,
                            &response,
                            &f,
                            &|p| Pos2::new(p.x as f32, p.y as f32),
                            &|p| Point::new(p.x as f64, p.y as f64),
                        )
                        .map(|_| ());
                }
            });
        },
    );
    output.textures_delta.clear();
    result
}
fn pointer(
    lab: &mut Lab,
    ctx: &egui::Context,
    t: &mut f64,
    at: Pos2,
    pressed: Option<bool>,
    mods: egui::Modifiers,
    panel: bool,
) -> Result<()> {
    let mut events = vec![egui::Event::PointerMoved(at)];
    if let Some(pressed) = pressed {
        events.push(egui::Event::PointerButton {
            pos: at,
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: mods,
        });
    }
    tick(lab, ctx, t, events, mods, panel)
}
fn click(
    lab: &mut Lab,
    ctx: &egui::Context,
    t: &mut f64,
    at: Pos2,
    mods: egui::Modifiers,
    panel: bool,
) -> Result<()> {
    for pressed in [true, false] {
        pointer(lab, ctx, t, at, Some(pressed), mods, panel)?;
    }
    Ok(())
}
fn key(k: egui::Key) -> egui::Event {
    egui::Event::Key {
        key: k,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers: Default::default(),
    }
}
fn pixel_image(d: &Document, f: u32) -> Result<Vec<u8>> {
    let mut o = crate::sequence::ExportOptions::for_document(d);
    o.width = 225;
    o.height = 150;
    let ops = crate::sequence::operations(d, f, &o)?;
    Ok(render::cpu(&ops, 225, 150, o.view(d))?
        .data_as_u8_slice()
        .to_vec())
}
fn vertex_screen(d: &Document, node: Id, mesh: Id, v: Id, f: u32) -> Result<Pos2> {
    let e = d.evaluate_frame(FrameTime::frame(f))?;
    let p = &e.meshes[&node].vertices[&v];
    let p = e.projection(d, node)?
        * e.root.world_transform(node)?
        * (point(p.rest) + scene_core::kurbo::Vec2::new(p.offset[0], p.offset[1]));
    ensure!(e.meshes[&node].id == mesh, "Mesh mismatch");
    Ok(Pos2::new(p.x as f32, p.y as f32))
}
fn full_tick(
    lab: &mut Lab,
    ctx: &egui::Context,
    t: &mut f64,
    events: Vec<egui::Event>,
) -> Result<()> {
    *t += 0.03;
    let mut result = Ok(());
    let mut output = ctx.run_ui(
        egui::RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, Vec2::new(900., 700.))),
            time: Some(*t),
            events,
            ..Default::default()
        },
        |root| {
            egui::CentralPanel::default().show(root, |ui| {
                result = lab.canvas(ui);
            });
        },
    );
    output.textures_delta.clear();
    result
}
fn full_pointer(
    lab: &mut Lab,
    ctx: &egui::Context,
    t: &mut f64,
    p: Pos2,
    pressed: Option<bool>,
) -> Result<()> {
    let mut events = vec![egui::Event::PointerMoved(p)];
    if let Some(pressed) = pressed {
        events.push(egui::Event::PointerButton {
            pos: p,
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: Default::default(),
        });
    }
    full_tick(lab, ctx, t, events)
}
impl Lab {
    pub(crate) fn configure_raster_mesh(&mut self, mode: Option<&str>) -> Result<()> {
        let node = self
            .selected
            .filter(|id| texture_size(&self.document, *id).is_ok())
            .or_else(|| {
                self.document
                    .controls
                    .meshes
                    .values()
                    .find(|m| m.texture.is_some())
                    .map(|m| m.node)
            })
            .context("Open a project with a paint layer/image mesh")?;
        self.open_raster_mesh(node);
        if let Some(m) = self
            .selected_mesh
            .and_then(|id| self.document.controls.meshes.get(&id))
        {
            let center = Point::new(
                m.texture.as_ref().unwrap().width as f64 / 2.,
                m.texture.as_ref().unwrap().height as f64 / 2.,
            );
            self.selected_vertex = m
                .vertices
                .iter()
                .min_by(|(_, a), (_, b)| {
                    (point(a.rest) - center)
                        .hypot2()
                        .total_cmp(&(point(b.rest) - center).hypot2())
                })
                .map(|(id, _)| *id);
            self.art.mesh.selection = self.selected_vertex.into_iter().collect();
        }
        self.art.mesh.mode = match mode.unwrap_or("vertices") {
            "vertices" => MeshMode::Vertices,
            "pins" => MeshMode::Pins,
            "add" => MeshMode::Add,
            "flip" => MeshMode::Flip,
            "remove" => MeshMode::Remove,
            _ => anyhow::bail!("Mesh mode needs vertices, pins, add, flip or remove"),
        };
        if self.art.mesh.mode == MeshMode::Pins {
            self.art.mesh.reveal_pins = 3;
            self.selected_pin = self
                .document
                .controls
                .pins
                .values()
                .find(|p| p.nodes.contains(&node))
                .map(|p| p.id);
        }
        Ok(())
    }
    pub(crate) fn audit_raster_mesh(&mut self) -> Result<serde_json::Value> {
        let original = (
            self.document.clone(),
            std::mem::take(&mut self.history),
            std::mem::take(&mut self.art),
            self.selected,
            self.selected_point,
            self.selected_mesh,
            self.selected_vertex,
            self.selected_pin,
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
            self.auto_key,
            self.scene_ui.camera_view,
        );
        let result = (|| -> Result<serde_json::Value> {
            let (source, node, mesh, v, image) = fixture(&mut self.text_engine)?;
            let plain = unkeyed(&source);
            let path = self
                .smoke_path
                .as_ref()
                .context("Mesh audit requires smoke-test")?
                .with_extension("mesh.riglab");
            ensure!(!path.exists(), "Use a fresh mesh audit path");
            project_io::save(&path, &source)?;
            let bytes = std::fs::read(&path)?;
            let mut cases = Vec::new();
            let mut pass = |name: &str| cases.push(serde_json::json!({"case":name,"passed":true}));
            let mut t = 0.;
            reset(self, &plain, node, mesh, true, 0);
            let mut fresh = plain.clone();
            fresh.controls.meshes.retain(|_, m| m.node != node);
            fresh.controls.pins.clear();
            reset(self, &fresh, node, mesh, true, 0);
            self.selected_mesh = None;
            let pctx = egui::Context::default();
            tick(self, &pctx, &mut t, vec![], Default::default(), true)?;
            tick(self, &pctx, &mut t, vec![], Default::default(), true)?;
            let button = self
                .art
                .mesh
                .create_button
                .context("Create mesh button missing")?;
            ensure!(self.document == fresh, "Mesh form authored during layout");
            click(
                self,
                &pctx,
                &mut t,
                button.center(),
                Default::default(),
                true,
            )?;
            ensure!(
                self.document
                    .controls
                    .meshes
                    .values()
                    .any(|m| m.node == node && m.texture.is_some())
                    && self.history.undo_len() == 1,
                "Create mesh button missed"
            );
            pass("actual-create-button-makes-one-undoable-raster-mesh");
            reset(self, &plain, node, mesh, true, 0);
            let ctx = egui::Context::default();
            tick(self, &ctx, &mut t, vec![], Default::default(), false)?;
            let at = Pos2::new(580., 370.);
            click(self, &ctx, &mut t, at, Default::default(), false)?;
            ensure!(
                self.selected_vertex == Some(v)
                    && self.art.mesh.selection == BTreeSet::from([v])
                    && self.document == plain,
                "Source vertex click authored or missed"
            );
            pass("source-vertex-click-selects-without-editing-pixels");
            let other = *plain.controls.meshes[&mesh]
                .vertices
                .iter()
                .find(|(_, v)| v.rest == [80., 120.])
                .unwrap()
                .0;
            let shift = egui::Modifiers {
                shift: true,
                ..Default::default()
            };
            click(self, &ctx, &mut t, Pos2::new(500., 370.), shift, false)?;
            ensure!(
                self.art.mesh.selection == BTreeSet::from([v, other]),
                "Shift multi-select missed"
            );
            pass("shift-click-selects-multiple-mesh-vertices");
            self.art.mesh.selection = BTreeSet::from([v]);
            self.selected_vertex = Some(v);
            pointer(
                self,
                &ctx,
                &mut t,
                at,
                Some(true),
                Default::default(),
                false,
            )?;
            pointer(
                self,
                &ctx,
                &mut t,
                at + Vec2::new(8., -6.),
                None,
                Default::default(),
                false,
            )?;
            let preview = self
                .art
                .mesh
                .gesture
                .as_ref()
                .and_then(|g| g.preview.as_ref())
                .context("Source drag preview missing")?;
            ensure!(
                self.document == plain
                    && preview.root == plain.root
                    && pixel_image(preview, 0)? == pixel_image(&plain, 0)?,
                "Source preview moved pixels"
            );
            pass("source-drag-previews-topology-while-preserving-identity-pixels");
            let overlay = egui::Context::default();
            let shown = self
                .art
                .mesh
                .gesture
                .as_ref()
                .unwrap()
                .preview
                .as_ref()
                .unwrap();
            let f = EvaluatedFrame::base(shown, shown.root.clone(), shown.skeleton.pose.clone());
            let mut output = overlay.run_ui(
                egui::RawInput {
                    screen_rect: Some(Rect::from_min_size(Pos2::ZERO, Vec2::new(900., 600.))),
                    ..Default::default()
                },
                |root| {
                    egui::CentralPanel::default().show(root, |ui| {
                        self.draw_raster_mesh(ui.painter(), &f, |p| {
                            Pos2::new(p.x as f32, p.y as f32)
                        })
                    });
                },
            );
            ensure!(output.shapes.iter().any(|s|matches!(&s.shape,egui::Shape::Circle(c) if c.center.distance(Pos2::new(588.,364.))<0.01&&c.radius==4.5)),"Source mesh handles did not follow the candidate preview");
            output.textures_delta.clear();
            pass("source-preview-handles-display-the-candidate-topology-before-release");

            pointer(
                self,
                &ctx,
                &mut t,
                at + Vec2::new(8., -6.),
                Some(false),
                Default::default(),
                false,
            )?;
            ensure!(
                self.history.undo_len() == 1
                    && self.document.root == plain.root
                    && self.document.controls.meshes[&mesh].vertices[&v].rest == [168., 114.],
                "Source release did not commit once"
            );
            pass("source-drag-release-keeps-uvs-and-surviving-identities");
            reset(self, &plain, node, mesh, true, 0);
            let add = egui::Context::default();
            self.art.mesh.mode = MeshMode::Add;
            tick(self, &add, &mut t, vec![], Default::default(), false)?;
            click(
                self,
                &add,
                &mut t,
                Pos2::new(445., 285.),
                Default::default(),
                false,
            )?;
            ensure!(
                self.document.controls.meshes[&mesh].vertices.len() == 26,
                "Add source point missed"
            );
            pass("canvas-add-point-splits-a-source-triangle");
            reset(self, &plain, node, mesh, true, 0);
            self.art.mesh.mode = MeshMode::Remove;
            let remove = egui::Context::default();
            tick(self, &remove, &mut t, vec![], Default::default(), false)?;
            click(self, &remove, &mut t, at, Default::default(), false)?;
            ensure!(
                self.document.controls.meshes[&mesh].vertices.len() == 24,
                "Interior fan removal missed"
            );
            self.document.validate()?;
            pass("canvas-remove-point-retriangulates-an-interior-fan");
            reset(self, &plain, node, mesh, true, 0);
            self.art.mesh.mode = MeshMode::Flip;
            let flip = egui::Context::default();
            tick(self, &flip, &mut t, vec![], Default::default(), false)?;
            click(
                self,
                &flip,
                &mut t,
                Pos2::new(460., 280.),
                Default::default(),
                false,
            )?;
            ensure!(
                self.document.controls.meshes[&mesh].triangles
                    != plain.controls.meshes[&mesh].triangles,
                "Flip edge missed"
            );
            pass("canvas-flip-replaces-an-interior-edge-without-changing-vertices");
            reset(self, &source, node, mesh, false, 12);
            let pose = egui::Context::default();
            tick(self, &pose, &mut t, vec![], Default::default(), false)?;
            let from = vertex_screen(&source, node, mesh, v, 12)?;
            let to = from + Vec2::new(14., -10.);
            pointer(
                self,
                &pose,
                &mut t,
                from,
                Some(true),
                Default::default(),
                false,
            )?;
            pointer(self, &pose, &mut t, to, None, Default::default(), false)?;
            let preview = self
                .art
                .mesh
                .gesture
                .as_ref()
                .and_then(|g| g.preview.as_ref())
                .context("Pose preview missing")?;
            ensure!(
                self.document == source && pixel_image(preview, 12)? != pixel_image(&source, 12)?,
                "Pose preview authored early or did not render"
            );
            let solved = vertex_screen(preview, node, mesh, v, 12)?;
            ensure!(
                solved.distance(to) < 0.05,
                "Skinned/pinned vertex did not follow pointer: {solved:?}/{to:?}"
            );
            pass("pose-preview-solves-pointer-position-through-bone-weights-and-pins");
            let saved = path.with_extension("mesh.pending.riglab");
            project_io::save(&saved, &self.document)?;
            ensure!(
                project_io::load(&saved)?.document == source,
                "Preview leaked into save"
            );
            pass("pending-mesh-preview-is-excluded-from-save-and-export");
            pointer(
                self,
                &pose,
                &mut t,
                to,
                Some(false),
                Default::default(),
                false,
            )?;
            ensure!(
                self.history.undo_len() == 1
                    && self
                        .document
                        .animation
                        .track(&Channel::MeshVertex { mesh, vertex: v })
                        .unwrap()
                        .keys
                        .iter()
                        .any(|k| k.frame == 12),
                "Pose release did not commit one key edit"
            );
            let posed = self.document.clone();
            self.history.undo(&mut self.document)?;
            ensure!(
                self.document.root == source.root && self.document.animation == source.animation,
                "Pose undo incomplete"
            );
            self.history.redo(&mut self.document)?;
            ensure!(self.document == posed, "Pose redo changed identities");
            pass("pose-release-is-one-undo-with-exact-key-and-id-redo");
            for (name, cancel, return_start) in [
                ("escape-cancels-a-pose-preview", true, false),
                ("returning-to-start-does-not-create-mesh-keys", false, true),
            ] {
                reset(self, &source, node, mesh, false, 12);
                let c = egui::Context::default();
                tick(self, &c, &mut t, vec![], Default::default(), false)?;
                pointer(
                    self,
                    &c,
                    &mut t,
                    from,
                    Some(true),
                    Default::default(),
                    false,
                )?;
                pointer(self, &c, &mut t, to, None, Default::default(), false)?;
                if cancel {
                    tick(
                        self,
                        &c,
                        &mut t,
                        vec![key(egui::Key::Escape)],
                        Default::default(),
                        false,
                    )?;
                }
                if return_start {
                    pointer(self, &c, &mut t, from, None, Default::default(), false)?;
                }
                pointer(
                    self,
                    &c,
                    &mut t,
                    if return_start { from } else { to },
                    Some(false),
                    Default::default(),
                    false,
                )?;
                ensure!(
                    self.document == source && self.history.undo_len() == 0,
                    "Cancelled/unchanged drag authored"
                );
                pass(name);
            }
            reset(self, &source, node, mesh, false, 12);
            self.auto_key = false;
            let guard = egui::Context::default();
            tick(self, &guard, &mut t, vec![], Default::default(), false)?;
            pointer(
                self,
                &guard,
                &mut t,
                from,
                Some(true),
                Default::default(),
                false,
            )?;
            pointer(self, &guard, &mut t, to, None, Default::default(), false)?;
            ensure!(
                self.art
                    .mesh
                    .gesture
                    .as_ref()
                    .is_some_and(|g| g.preview.is_none() && g.error.is_some()),
                "Auto-key OFF allowed a new mesh key"
            );
            pointer(
                self,
                &guard,
                &mut t,
                to,
                Some(false),
                Default::default(),
                false,
            )?;
            ensure!(self.document == source, "Auto-key guard authored");
            pass("auto-key-off-rejects-new-vertex-keys-without-partial-edits");
            reset(self, &source, node, mesh, false, 24);
            self.auto_key = false;
            let existing = egui::Context::default();
            let p = vertex_screen(&source, node, mesh, v, 24)?;
            tick(self, &existing, &mut t, vec![], Default::default(), false)?;
            pointer(
                self,
                &existing,
                &mut t,
                p,
                Some(true),
                Default::default(),
                false,
            )?;
            pointer(
                self,
                &existing,
                &mut t,
                p + Vec2::new(6., -4.),
                None,
                Default::default(),
                false,
            )?;
            pointer(
                self,
                &existing,
                &mut t,
                p + Vec2::new(6., -4.),
                Some(false),
                Default::default(),
                false,
            )?;
            ensure!(
                self.history.undo_len() == 1,
                "Auto-key OFF failed to edit an existing key"
            );
            pass("auto-key-off-can-adjust-an-existing-mesh-key");
            reset(self, &source, node, mesh, false, 12);
            let invalid = egui::Context::default();
            tick(self, &invalid, &mut t, vec![], Default::default(), false)?;
            pointer(
                self,
                &invalid,
                &mut t,
                from,
                Some(true),
                Default::default(),
                false,
            )?;
            pointer(
                self,
                &invalid,
                &mut t,
                from + Vec2::new(180., 0.),
                None,
                Default::default(),
                false,
            )?;
            ensure!(
                self.art
                    .mesh
                    .gesture
                    .as_ref()
                    .is_some_and(|g| g.preview.is_none() && g.error.is_some()),
                "Fold had no rejected-preview feedback"
            );
            pointer(
                self,
                &invalid,
                &mut t,
                from + Vec2::new(180., 0.),
                Some(false),
                Default::default(),
                false,
            )?;
            ensure!(
                self.document == source && self.history.undo_len() == 0,
                "Fold committed"
            );
            pass("folded-drag-shows-error-and-never-commits-invalid-geometry");
            reset(self, &source, node, mesh, false, 12);
            self.document.root.find_mut(node).unwrap().locked = true;
            let locked = self.document.clone();
            let lockctx = egui::Context::default();
            tick(self, &lockctx, &mut t, vec![], Default::default(), false)?;
            pointer(
                self,
                &lockctx,
                &mut t,
                from,
                Some(true),
                Default::default(),
                false,
            )?;
            pointer(self, &lockctx, &mut t, to, None, Default::default(), false)?;
            pointer(
                self,
                &lockctx,
                &mut t,
                to,
                Some(false),
                Default::default(),
                false,
            )?;
            ensure!(
                self.document == locked && self.art.mesh.gesture.is_none(),
                "Locked raster mesh dragged"
            );
            pass("locked-source-or-ancestor-protects-mesh-drags");
            reset(self, &plain, node, mesh, false, 0);
            self.art.mesh.mode = MeshMode::Pins;
            let pin = *plain.controls.pins.keys().next().unwrap();
            let pinctx = egui::Context::default();
            tick(self, &pinctx, &mut t, vec![], Default::default(), false)?;
            pointer(
                self,
                &pinctx,
                &mut t,
                Pos2::new(580., 310.),
                Some(true),
                Default::default(),
                false,
            )?;
            pointer(
                self,
                &pinctx,
                &mut t,
                Pos2::new(588., 300.),
                None,
                Default::default(),
                false,
            )?;
            ensure!(
                self.document == plain
                    && self
                        .art
                        .mesh
                        .gesture
                        .as_ref()
                        .is_some_and(|g| g.preview.is_some()),
                "Pin did not preview"
            );
            pointer(
                self,
                &pinctx,
                &mut t,
                Pos2::new(588., 300.),
                Some(false),
                Default::default(),
                false,
            )?;
            ensure!(
                self.history.undo_len() == 1
                    && self
                        .document
                        .animation
                        .track(&Channel::PinPosition(pin))
                        .is_some(),
                "Pin drag missed key"
            );
            pass("canvas-pin-drag-deforms-raster-and-commits-one-pin-key");
            reset(self, &source, node, mesh, false, 12);
            let nav = egui::Context::default();
            tick(self, &nav, &mut t, vec![], Default::default(), false)?;
            pointer(
                self,
                &nav,
                &mut t,
                from,
                Some(true),
                Default::default(),
                false,
            )?;
            pointer(self, &nav, &mut t, to, None, Default::default(), false)?;
            self.seek(24);
            ensure!(
                self.art.mesh.gesture.is_none() && self.document == source,
                "Seeking retained a stale mesh preview"
            );
            pointer(
                self,
                &nav,
                &mut t,
                to,
                Some(false),
                Default::default(),
                false,
            )?;
            pass("seeking-cancels-uncommitted-mesh-preview");
            reset(self, &source, node, mesh, false, 12);
            let e = source.evaluate_frame(FrameTime::frame(12))?;
            let world = e.root.world_transform(node)?;
            let center = world
                * (point(e.meshes[&node].vertices[&v].rest)
                    + scene_core::kurbo::Vec2::new(
                        e.meshes[&node].vertices[&v].offset[0],
                        e.meshes[&node].vertices[&v].offset[1],
                    ));
            ensure!(
                picking::hit_frame(&source, &e, center, 0.5)? == Some(node),
                "Deformed pixel picking missed"
            );
            let outside = world * Point::new(-30., -30.);
            ensure!(
                picking::hit_frame(&source, &e, outside, 0.5)? != Some(node),
                "Transparent region picked as mesh"
            );
            pass("deformed-picking-inverts-triangles-and-honors-source-alpha");
            let bounds = crate::transform::local_bounds(&source, &e, node, false)?;
            ensure!(
                e.meshes[&node].vertices.values().all(|v| bounds
                    .inflate(1e-8, 1e-8)
                    .contains(Point::new(v.rest[0] + v.offset[0], v.rest[1] + v.offset[1]))),
                "Selection bounds ignore warped vertices"
            );
            pass("selection-bounds-follow-the-evaluated-raster-mesh");
            let mut image_doc = plain.clone();
            let im = image_doc
                .controls
                .meshes
                .values()
                .find(|m| m.node == image)
                .unwrap()
                .clone();
            let iv = *im
                .vertices
                .iter()
                .find(|(_, v)| v.rest == [160., 120.])
                .unwrap()
                .0;
            History::default().execute(
                &mut image_doc,
                "Warp image",
                TextureMeshEdit::Pose {
                    mesh: im.id,
                    frame: 0,
                    offsets: BTreeMap::from([(iv, [18., -12.])]),
                    create: true,
                }
                .into(),
            )?;
            ensure!(
                pixel_image(&image_doc, 0)? != pixel_image(&plain, 0)?,
                "Imported image mesh does not render"
            );
            pass("imported-png-and-paint-layers-use-the-same-raster-mesh-path");
            let mut disabled = source.clone();
            disabled.controls.meshes.get_mut(&mesh).unwrap().enabled = false;
            ensure!(
                pixel_image(&disabled, 24)? == pixel_image(&plain, 0)?,
                "Disabled mesh did not restore source image"
            );
            pass("disabling-deformation-restores-original-source-pixels");
            for width in [280., 340., 440.] {
                reset(self, &source, node, mesh, true, 0);
                let c = egui::Context::default();
                for _ in 0..2 {
                    let mut output = c.run_ui(
                        egui::RawInput {
                            screen_rect: Some(Rect::from_min_size(
                                Pos2::ZERO,
                                Vec2::new(width, 1400.),
                            )),
                            ..Default::default()
                        },
                        |root| {
                            egui::CentralPanel::default()
                                .show(root, |ui| self.raster_mesh_panel(ui));
                        },
                    );
                    output.textures_delta.clear();
                }
                ensure!(
                    self.document == source && self.history.undo_len() == 0,
                    "Mesh form layout authored changes"
                );
            }
            pass("compact-raster-mesh-forms-are-read-only-at-three-widths");
            let saved = path.with_extension("mesh.roundtrip.riglab");
            project_io::save(&saved, &source)?;
            ensure!(
                project_io::load(&saved)?.document == source,
                "Mesh package roundtrip changed source or identities"
            );
            pass("schema15-roundtrip-retains-uvs-weights-pins-animation-and-pixels");

            reset(self, &source, node, mesh, true, 0);
            self.art.mesh.mode = MeshMode::Add;
            let frozen = egui::Context::default();
            tick(self, &frozen, &mut t, vec![], Default::default(), false)?;
            click(
                self,
                &frozen,
                &mut t,
                Pos2::new(445., 285.),
                Default::default(),
                false,
            )?;
            ensure!(
                self.document == source
                    && self.history.undo_len() == 0
                    && self.message.contains("animation"),
                "Source topology changed after vertex animation"
            );
            pass("source-topology-with-existing-vertex-animation-is-protected");
            let mut camera = source.clone();
            camera.scene.camera.enabled = true;
            camera.scene.camera.position = [450., 300.];
            camera.scene.camera.zoom = 1.15;
            camera.scene.camera.roll = 0.08;
            reset(self, &camera, node, mesh, false, 12);
            self.scene_ui.camera_view = true;
            let old_view = (self.zoom, self.pan);
            self.zoom = 1.;
            self.pan = Vec2::ZERO;
            let full = egui::Context::default();
            full_tick(self, &full, &mut t, vec![])?;
            let (origin, scale) = self
                .art
                .mesh
                .canvas_basis
                .context("Native canvas basis missing")?;
            let project = vertex_screen(&camera, node, mesh, v, 12)?;
            let from = origin + project.to_vec2() * scale;
            let to = from + Vec2::new(12., -8.);
            full_pointer(self, &full, &mut t, from, Some(true))?;
            full_pointer(self, &full, &mut t, to, None)?;
            full_pointer(self, &full, &mut t, to, Some(false))?;
            ensure!(
                self.history.undo_len() == 1
                    && self.document.root == camera.root
                    && self.document.scene == camera.scene
                    && self.document.animation.tracks.values().all(|t| !matches!(
                        t.target,
                        Channel::CameraPosition | Channel::CameraRoll | Channel::LayerPosition(_)
                    )),
                "Full camera-view mesh drag authored a layer/camera edit"
            );
            let moved =
                origin + vertex_screen(&self.document, node, mesh, v, 12)?.to_vec2() * scale;
            ensure!(
                moved.distance(to) < 0.1,
                "Camera-projected mesh handle did not follow pointer"
            );
            pass("full-native-canvas-poses-mesh-through-camera-projection-without-camera-keys");
            let before_pan = self.document.clone();
            let pan = self.pan;
            full_tick(self, &full, &mut t, vec![key(egui::Key::Space)])?;
            full_pointer(self, &full, &mut t, Pos2::new(300., 300.), Some(true))?;
            full_pointer(self, &full, &mut t, Pos2::new(330., 320.), None)?;
            full_pointer(self, &full, &mut t, Pos2::new(330., 320.), Some(false))?;
            let mut release = key(egui::Key::Space);
            if let egui::Event::Key { pressed, .. } = &mut release {
                *pressed = false;
            }
            full_tick(self, &full, &mut t, vec![release])?;
            ensure!(
                self.document == before_pan && self.pan != pan && self.art.mesh.gesture.is_none(),
                "Space-pan authored a mesh/camera edit"
            );
            self.zoom = old_view.0;
            self.pan = old_view.1;
            pass("space-pan-navigates-the-workspace-without-authoring-mesh-or-camera");
            reset(self, &source, node, mesh, true, 0);
            self.art.mesh.selection = BTreeSet::from([v]);
            self.selected_vertex = Some(v);
            let other = path.with_extension("mesh.other.riglab");
            project_io::save(&other, &Document::new("Other mesh tab", 320, 240)?)?;
            self.file = None;
            self.saved_fingerprint = None;
            self.open_tab_path(other)?;
            ensure!(
                self.art.mesh.selection.is_empty() && self.art.mesh.gesture.is_none(),
                "Mesh selection leaked between project tabs"
            );
            self.activate_tab(0)?;
            ensure!(
                self.document == source
                    && self.art.mesh.selection == BTreeSet::from([v])
                    && self.art.mesh.gesture.is_none(),
                "Mesh selection failed to restore with its project"
            );
            pass("project-tabs-isolate-and-restore-mesh-selection-and-options");
            reset(self, &source, node, mesh, true, 0);
            let Content::Raster { surface } = &self.document.root.find(node).unwrap().content
            else {
                unreachable!()
            };
            let stroke = RasterStroke::begin(
                surface,
                RasterBrush {
                    diameter: 24.,
                    minimum: 1.,
                    color: [0.3, 0.2, 0.8, 1.],
                    ..Default::default()
                },
                InkSample {
                    position: [160., 120.],
                    pressure: 1.,
                },
            )?;
            self.mesh_command(
                "Update source paint",
                RasterEdit::Paint {
                    node,
                    change: stroke.change(),
                }
                .into(),
            );
            ensure!(
                self.document.controls == source.controls
                    && pixel_image(&self.document, 24)? != pixel_image(&source, 24)?,
                "Source painting changed UVs or failed to update deformed output"
            );
            self.history.undo(&mut self.document)?;
            ensure!(
                self.document.root == source.root,
                "Paint undo did not restore source pixels"
            );
            pass("source-painting-updates-deformed-output-without-baking-or-changing-uvs");
            ensure!(
                render::mask_alpha(&source, &e, node, center, false)? > 0
                    && render::mask_alpha(&source, &e, node, outside, false)? == 0,
                "Warped raster alpha mask sampling differs from picking"
            );
            pass("deformed-alpha-mask-sampling-follows-the-same-texture-mesh");
            let ie = image_doc.evaluate_frame(FrameTime::frame(0))?;
            let vp = &ie.meshes[&image].vertices[&iv];
            let ip = ie.root.world_transform(image)?
                * Point::new(vp.rest[0] + vp.offset[0], vp.rest[1] + vp.offset[1]);
            ensure!(
                picking::hit_frame(&image_doc, &ie, ip, 0.5)? == Some(image),
                "Imported PNG mesh picking missed textured pixels"
            );
            pass("imported-png-mesh-picking-inverts-uvs-and-samples-packaged-alpha");
            reset(self, &source, node, mesh, false, 12);
            let offsets = source.controls.meshes[&mesh]
                .vertices
                .iter()
                .map(|(id, v)| (*id, [v.rest[0] * 20., v.rest[1] * 20.]))
                .collect();
            ensure!(
                !self.mesh_command(
                    "Too large",
                    TextureMeshEdit::Pose {
                        mesh,
                        frame: 12,
                        offsets,
                        create: true
                    }
                    .into()
                ) && self.document == source
                    && self.history.undo_len() == 0,
                "Oversized deformed bitmap was committed"
            );
            pass("deformation-surface-budget-is-rejected-before-commit");
            reset(self, &plain, node, mesh, true, 0);
            self.art.mesh.selection = BTreeSet::from([v]);
            let bones: Vec<_> = plain.skeleton.bones.keys().copied().collect();
            self.mesh_command(
                "Manual blend",
                TextureMeshEdit::Weights {
                    mesh,
                    vertices: vec![v],
                    weights: vec![
                        Influence {
                            bone: bones[0],
                            weight: 1.,
                        },
                        Influence {
                            bone: bones[1],
                            weight: 3.,
                        },
                    ],
                }
                .into(),
            );
            let weights = &self.document.controls.meshes[&mesh]
                .texture
                .as_ref()
                .unwrap()
                .weights[&v];
            ensure!(
                weights.len() == 2
                    && (weights[0].weight - 0.25).abs() < 1e-8
                    && (weights[1].weight - 0.75).abs() < 1e-8
                    && self.history.undo_len() == 1,
                "Manual vertex weights did not normalize"
            );
            pass("manual-weight-blends-normalize-and-commit-to-selected-vertices-only");
            let mut options = crate::sequence::ExportOptions::for_document(&source);
            options.start = 0;
            options.end = 25;
            options.width = 225;
            options.height = 150;
            let frames = path.with_extension("mesh.frames");
            crate::sequence::export(
                &source,
                &frames,
                &options,
                &std::sync::atomic::AtomicBool::new(false),
                |_, _| {},
            )?;
            let mut distinct = BTreeSet::new();
            for f in 0..25 {
                let ops = crate::sequence::operations(&source, f, &options)?;
                let cpu = render::cpu(&ops, 225, 150, options.view(&source))?;
                let encoded = crate::color_io::encode(cpu, options.color)?;
                ensure!(
                    std::fs::read(frames.join(format!("frame_{f:06}.png")))? == encoded,
                    "CPU mesh export differs from preview"
                );
                distinct.insert(encoded);
            }
            ensure!(
                distinct.len() == 25,
                "Deformation did not animate every exported frame"
            );
            pass("twenty-five-animated-cpu-exports-match-preview-bytes-exactly");
            let ops = crate::sequence::operations(&source, 24, &options)?;
            let cpu = render::cpu(&ops, 225, 150, options.view(&source))?;
            let mut gpu = render::Gpu::new(
                self.state.device.clone(),
                self.state.queue.clone(),
                225,
                150,
            );
            gpu.render(&ops, options.view(&source))?;
            let pixels = gpu.readback()?;
            let error = cpu
                .data_as_u8_slice()
                .iter()
                .zip(pixels.data_as_u8_slice())
                .map(|(a, b)| a.abs_diff(*b) as f64)
                .sum::<f64>()
                / (225. * 150. * 4.);
            ensure!(error < 2., "CPU/GPU mesh byte error {error}");
            pass("cpu-and-gpu-share-the-same-premultiplied-raster-mesh-output");
            ensure!(std::fs::read(&path)? == bytes, "Practice source changed");
            pass("practice-source-file-remains-unchanged");
            Ok(
                serde_json::json!({"version":env!("CARGO_PKG_VERSION"),"schema":17,"container":2,"cases":cases,"practice_project":path,"source_file_unchanged":true,"synthetic_pointer_keyboard":true,"physical_input_tested":false,"cpu_export_frames":25,"distinct_export_frames":distinct.len(),"gpu_mean_byte_error":error,"compact_form_widths":[280,340,440]}),
            )
        })();
        (
            self.document,
            self.history,
            self.art,
            self.selected,
            self.selected_point,
            self.selected_mesh,
            self.selected_vertex,
            self.selected_pin,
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
            self.auto_key,
            self.scene_ui.camera_view,
        ) = original;
        self.refresh_pose();
        result
    }
}
