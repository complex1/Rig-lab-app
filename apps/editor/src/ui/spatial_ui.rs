use super::*;
impl Lab {
    pub(super) fn spatial_panel(&mut self, ui: &mut egui::Ui) {
        design::section(ui, "3D scene");
        ui.horizontal_wrapped(|ui| {
            ui.selectable_value(&mut self.scene_ui.section, 0, "Transform");
            ui.selectable_value(&mut self.scene_ui.section, 1, "Geometry");
            ui.selectable_value(&mut self.scene_ui.section, 2, "Focus / clip");
        });
        if self.document.scene.spatial.is_none() {
            ui.label("Add X/Y rotation to artwork, create geometry and animate focus.");
            let enable = design::button(ui, design::Icon::Camera, "Enable 3D scene", true);
            self.scene_ui.rects.insert("enable".into(), enable.rect);
            if enable.clicked() {
                self.history.commit();
                self.edit("Enable 3D scene", SceneEdit::Enable3D.into());
                self.scene_ui.camera_view = true;
            }
            self.geometry_panel(ui);
            return;
        }
        let mut settings = self.document.scene.clone();
        let enabled = ui.checkbox(
            &mut settings.spatial.as_mut().unwrap().enabled,
            "Enable 3D renderer",
        );
        if enabled.changed() {
            if settings.spatial.as_ref().unwrap().enabled {
                settings.sort_depth = true;
            }
            self.scene_settings(settings);
        }
        if self.scene_ui.section == 1 {
            self.geometry_panel(ui);
            return;
        }
        if self.scene_ui.section == 2 {
            self.focus_panel(ui);
            return;
        }
        if let Some(selected) = self
            .selected
            .and_then(|id| self.document.plane_owner(id).ok())
            && ui.button("Use selected layer's plane").clicked()
        {
            self.scene_ui.plane = Some(selected);
        }
        let choices = self
            .document
            .root
            .children()
            .unwrap()
            .iter()
            .map(|n| (n.id, n.name.clone()))
            .collect::<Vec<_>>();
        egui::ComboBox::from_id_salt("spatial-owner")
            .selected_text(
                choices
                    .iter()
                    .find(|p| Some(p.0) == self.scene_ui.plane)
                    .map_or("Choose root plane", |p| p.1.as_str()),
            )
            .show_ui(ui, |ui| {
                for (id, name) in &choices {
                    ui.selectable_value(&mut self.scene_ui.plane, Some(*id), name);
                }
            });
        let Some(id) = self
            .scene_ui
            .plane
            .filter(|id| self.document.root.find(*id).is_some())
        else {
            return;
        };
        let sampled = self
            .document
            .evaluate_frame(FrameTime::frame(self.frame as u32))
            .ok();
        let Some(base) = self
            .document
            .scene
            .spatial
            .as_ref()
            .and_then(|s| s.poses.get(&id))
            .cloned()
        else {
            let add = ui.button("Add X/Y rotation controls");
            self.scene_ui.rects.insert("add-pose".into(), add.rect);
            if add.clicked() {
                let frame = sampled.as_ref();
                let pivot = frame
                    .and_then(|f| {
                        crate::transform::local_bounds(&self.document, f, id, true)
                            .ok()
                            .and_then(|b| f.root.world_transform(id).ok().map(|m| m * b.center()))
                    })
                    .unwrap_or(Point::new(
                        self.document.width as f64 / 2.,
                        self.document.height as f64 / 2.,
                    ));
                self.history.commit();
                self.edit(
                    "Add 3D pose",
                    SceneEdit::Pose3D {
                        node: id,
                        pose: Some(Pose3D {
                            pivot: [pivot.x, pivot.y],
                            ..Default::default()
                        }),
                    }
                    .into(),
                );
            }
            return;
        };
        let mut pose = if self.setup {
            base.clone()
        } else {
            sampled
                .as_ref()
                .and_then(|f| f.scene.spatial.as_ref()?.poses.get(&id))
                .cloned()
                .unwrap_or(base.clone())
        };
        let old = pose.clone();
        design::summary(
            ui,
            if self.setup {
                "Setup · edit default orientation"
            } else {
                "Animate · current-frame values / Auto-key"
            },
        );
        self.tilt_widget(ui, id, pose.tilt);
        for (axis, label) in ["Rotation X", "Rotation Y"].iter().enumerate() {
            let mut degrees = pose.tilt[axis].to_degrees();
            let r = design::number(ui, label, &mut degrees, " deg", -36000. ..=36000., 0.25);
            self.scene_ui.rects.insert(format!("tilt-{axis}"), r.rect);
            if r.changed() {
                pose.tilt[axis] = degrees.to_radians();
            }
        }
        let mut z = sampled
            .as_ref()
            .and_then(|f| f.scene.planes.get(&id))
            .map_or(0., |p| p.depth);
        if self.setup {
            z = self.document.scene.planes[&id].depth;
        }
        if design::number(ui, "Depth Z", &mut z, " scene u", -900. ..=10000., 1.).changed() {
            if self.setup {
                let mut s = self.document.scene.clone();
                s.planes.get_mut(&id).unwrap().depth = z;
                self.scene_settings(s);
            } else {
                self.scene_key(Channel::LayerDepth(id), AnimValue::Scalar(z), false);
            }
        }
        let key = ui.add_enabled(
            !self.setup,
            egui::Button::new("Key X/Y rotation at this frame"),
        );
        self.scene_ui.rects.insert("key-tilt".into(), key.rect);
        if key.clicked() {
            self.history.commit();
            self.begin("Key 3D rotation");
            for (channel, value) in [
                (Channel::LayerPitch(id), pose.tilt[0]),
                (Channel::LayerYaw(id), pose.tilt[1]),
            ] {
                self.control_key(channel, AnimValue::Angle(value), true);
            }
            self.history.commit();
        }
        design::advanced(
            ui,
            ("spatial-advanced", id),
            "Position / scale / pivot",
            "X/Y artwork transforms and 3D Z scale",
            |ui| {
                if let Some(e) = &sampled {
                    let node = if self.setup {
                        self.document.root.find(id)
                    } else {
                        e.root.find(id)
                    }
                    .unwrap();
                    let mut position = [node.transform[4], node.transform[5]];
                    if design::xy(ui, "Position XY", &mut position, " scene u", 1.)
                        .iter()
                        .any(egui::Response::changed)
                    {
                        if self.setup {
                            let mut m = node.transform;
                            m[4] = position[0];
                            m[5] = position[1];
                            self.edit(
                                "3D position",
                                Edit::SetTransform {
                                    node: id,
                                    transform: m,
                                },
                            );
                        } else {
                            self.scene_key(
                                Channel::LayerPosition(id),
                                AnimValue::Vector(position),
                                false,
                            );
                        }
                    }
                }
                design::number(ui, "Scale Z", &mut pose.z_scale, " x", 0.001..=1000., 0.01);
                design::xy(ui, "Pivot XY", &mut pose.pivot, " scene u", 1.);
                ui.checkbox(&mut pose.double_sided, "Show both sides of artwork");
                ui.label("Z rotation and X/Y scale use the ordinary layer transform controls. Pivot and sidedness are setup settings.");
            },
        );
        if pose != old {
            if self.setup {
                self.history.commit();
                self.edit(
                    "3D pose defaults",
                    SceneEdit::Pose3D {
                        node: id,
                        pose: Some(pose),
                    }
                    .into(),
                );
            } else {
                for (c, a, b) in [
                    (Channel::LayerPitch(id), old.tilt[0], pose.tilt[0]),
                    (Channel::LayerYaw(id), old.tilt[1], pose.tilt[1]),
                ] {
                    if a != b {
                        self.scene_key(c, AnimValue::Angle(b), false);
                    }
                }
                if old.z_scale != pose.z_scale {
                    self.scene_key(
                        Channel::LayerScaleZ(id),
                        AnimValue::Scalar(pose.z_scale),
                        false,
                    );
                }
                if old.pivot != pose.pivot || old.double_sided != pose.double_sided {
                    let mut p = base;
                    p.pivot = pose.pivot;
                    p.double_sided = pose.double_sided;
                    self.history.commit();
                    self.edit(
                        "3D pose settings",
                        SceneEdit::Pose3D {
                            node: id,
                            pose: Some(p),
                        }
                        .into(),
                    );
                }
            }
        }
        if !self
            .document
            .scene
            .spatial
            .as_ref()
            .unwrap()
            .meshes
            .contains_key(&id)
            && ui.button("Remove X/Y controls and keys").clicked()
        {
            self.history.commit();
            self.edit(
                "Remove 3D pose",
                SceneEdit::Pose3D {
                    node: id,
                    pose: None,
                }
                .into(),
            );
        }
        if !self.scene_ui.camera_view || self.setup {
            ui.label("Switch to Animate / Camera view to inspect perspective and artwork tilt.");
        }
    }
    fn geometry_panel(&mut self, ui: &mut egui::Ui) {
        if self.scene_ui.review.is_none() {
            self.geometry_material(ui);
        }
        design::section(ui, "Create geometry");
        let cube = design::button(ui, design::Icon::Plus, "Add cube", true);
        self.scene_ui.rects.insert("cube".into(), cube.rect);
        if cube.clicked() {
            self.history.commit();
            if self.edit(
                "Add cube",
                SceneEdit::Geometry {
                    mesh: Geometry3D::cube(120.).unwrap(),
                    original: None,
                }
                .into(),
            ) {
                let id = *self
                    .document
                    .scene
                    .spatial
                    .as_ref()
                    .unwrap()
                    .meshes
                    .keys()
                    .next_back()
                    .unwrap();
                self.selected = Some(id);
                self.scene_ui.plane = Some(id);
                self.scene_ui.section = 0;
                self.scene_ui.camera_view = true;
            }
        }
        ui.separator();
        design::number(
            ui,
            "Import fit size",
            &mut self.scene_ui.fit,
            " scene u",
            1. ..=2000.,
            1.,
        );
        ui.checkbox(
            &mut self.scene_ui.flip_y,
            "Convert OBJ Y-up to canvas Y-down",
        );
        let prepare = ui.button("Preview OBJ geometry");
        self.scene_ui
            .rects
            .insert("preview-obj".into(), prepare.rect);
        if prepare.clicked()
            && let Some(path) = rfd::FileDialog::new()
                .add_filter("OBJ geometry", &["obj"])
                .pick_file()
        {
            match crate::obj_import::read(&path, self.scene_ui.flip_y, self.scene_ui.fit) {
                Ok(r) => {
                    self.scene_ui.review = Some(r);
                    self.scene_ui.review_texture = None;
                }
                Err(e) => self.message = format!("{e:#}"),
            }
        }
        if let Some(review) = &self.scene_ui.review
            && ((review.fit - self.scene_ui.fit).abs() > 1e-9
                || review.flip_y != self.scene_ui.flip_y)
        {
            match crate::obj_import::parse(
                &review.original.name,
                &review.original.bytes,
                self.scene_ui.flip_y,
                self.scene_ui.fit,
            ) {
                Ok(r) => {
                    self.scene_ui.review = Some(r);
                    self.scene_ui.review_texture = None;
                }
                Err(e) => self.message = format!("{e:#}"),
            }
        }
        if let Some(review) = self.scene_ui.review.clone() {
            if self.scene_ui.review_texture.is_none() {
                match Self::geometry_thumbnail(&review.mesh) {
                    Ok(p) => {
                        let image = egui::ColorImage::from_rgba_premultiplied(
                            [p.width() as usize, p.height() as usize],
                            p.data_as_u8_slice(),
                        );
                        self.scene_ui.review_texture = Some(ui.ctx().load_texture(
                            "obj-geometry-preview",
                            image,
                            egui::TextureOptions::LINEAR,
                        ));
                    }
                    Err(e) => {
                        self.message = format!("{e:#}");
                    }
                }
            }
            ui.strong(format!("Review / {}", review.mesh.name));
            let (apply, discard) = ui
                .horizontal(|ui| {
                    if let Some(texture) = &self.scene_ui.review_texture {
                        ui.image((texture.id(), Vec2::splat(80.)));
                    }
                    ui.vertical(|ui| {
                        ui.label(format!(
                            "{} vertices / {} triangles",
                            review.mesh.vertices.len(),
                            review.mesh.triangles.len()
                        ));
                        (
                            ui.button("Insert reviewed geometry"),
                            ui.button("Discard review"),
                        )
                    })
                    .inner
                })
                .inner;
            self.scene_ui.rects.insert("insert-obj".into(), apply.rect);
            design::advanced(
                ui,
                "obj-review-details",
                "Import details",
                "Original bounds and conversion notes",
                |ui| {
                    ui.label(format!(
                        "Original bounds: {:?} to {:?}",
                        review.bounds[0], review.bounds[1]
                    ));
                    for note in &review.notes {
                        ui.label(note);
                    }
                },
            );
            if apply.clicked() {
                self.history.commit();
                if self.edit(
                    "Insert OBJ geometry",
                    SceneEdit::Geometry {
                        mesh: review.mesh,
                        original: Some(review.original),
                    }
                    .into(),
                ) {
                    self.scene_ui.review = None;
                    self.scene_ui.review_texture = None;
                    let id = *self
                        .document
                        .scene
                        .spatial
                        .as_ref()
                        .unwrap()
                        .meshes
                        .keys()
                        .next_back()
                        .unwrap();
                    self.selected = Some(id);
                    self.scene_ui.plane = Some(id);
                    self.scene_ui.section = 0;
                    self.scene_ui.camera_view = true;
                }
            }
            if discard.clicked() {
                self.scene_ui.review = None;
                self.scene_ui.review_texture = None;
            }
        }
        ui.label("Geometry-only OBJ · triangles / convex planar quads")
            .on_hover_text("One solid flat-shaded material. External materials/textures and freeform surfaces require conversion.");
    }
    fn geometry_material(&mut self, ui: &mut egui::Ui) {
        if let Some(id) = self.selected
            && let Some(mut mesh) = self
                .document
                .scene
                .spatial
                .as_ref()
                .and_then(|s| s.meshes.get(&id))
                .cloned()
        {
            design::section(ui, "Selected material");
            let mut rgb = [mesh.color[0], mesh.color[1], mesh.color[2]];
            let mut changed = ui
                .horizontal(|ui| {
                    ui.label("Color");
                    ui.color_edit_button_rgb(&mut rgb)
                })
                .inner
                .changed();
            mesh.color = [rgb[0], rgb[1], rgb[2], 1.];
            changed |= ui
                .checkbox(&mut mesh.double_sided, "Show back faces")
                .changed();
            if changed {
                let mut s = self.document.scene.clone();
                s.spatial.as_mut().unwrap().meshes.insert(id, mesh);
                self.scene_settings(s);
            }
            self.original_media_panel(ui, id);
            ui.separator();
        }
    }
    fn geometry_thumbnail(mesh: &Geometry3D) -> Result<vello_cpu::Pixmap> {
        let mut d = Document::new("Geometry preview", 144, 144)?;
        History::default().execute(
            &mut d,
            "Preview",
            SceneEdit::Geometry {
                mesh: mesh.clone(),
                original: None,
            }
            .into(),
        )?;
        let id = *d
            .scene
            .spatial
            .as_ref()
            .unwrap()
            .meshes
            .keys()
            .next()
            .unwrap();
        let mut lo = [f64::INFINITY; 3];
        let mut hi = [f64::NEG_INFINITY; 3];
        for p in &mesh.vertices {
            for i in 0..3 {
                lo[i] = lo[i].min(p[i]);
                hi[i] = hi[i].max(p[i]);
            }
        }
        let size = (0..3).map(|i| hi[i] - lo[i]).fold(0_f64, f64::max);
        let scale = 95. / size;
        d.root.find_mut(id).unwrap().transform =
            (Affine::translate((72., 72.)) * Affine::scale(scale)).as_coeffs();
        let p = d
            .scene
            .spatial
            .as_mut()
            .unwrap()
            .poses
            .get_mut(&id)
            .unwrap();
        p.z_scale = scale;
        p.tilt = [-0.2, 0.4];
        let e = d.evaluate_frame(FrameTime::frame(0))?;
        Ok(crate::spatial_render::resolve(&d, &e, false, true)?.pixels)
    }
    fn focus_panel(&mut self, ui: &mut egui::Ui) {
        let mut s = self.document.scene.clone();
        let spatial = s.spatial.as_mut().unwrap();
        let mut changed = ui
            .checkbox(&mut spatial.focus.enabled, "Depth of field")
            .changed();
        let sampled = self
            .document
            .evaluate_frame(FrameTime::frame(self.frame as u32))
            .ok();
        let mut focus = if self.setup {
            spatial.focus.clone()
        } else {
            sampled
                .as_ref()
                .and_then(|f| f.scene.spatial.as_ref())
                .map_or_else(|| spatial.focus.clone(), |s| s.focus.clone())
        };
        let old = focus.clone();
        let distance = design::number(
            ui,
            "Focus distance",
            &mut focus.distance,
            " scene u",
            1. ..=30000.,
            2.,
        );
        self.scene_ui
            .rects
            .insert("focus-distance".into(), distance.rect);
        design::number(
            ui,
            "Aperture blur",
            &mut focus.aperture,
            " native px",
            0. ..=64.,
            0.25,
        );
        let can_pick = !self.setup
            && self.scene_ui.camera_view
            && self.document.scene.camera.enabled
            && spatial.enabled;
        let pick = ui
            .add_enabled_ui(can_pick, |ui| {
                ui.selectable_label(self.scene_ui.focus_pick, "Pick focus on visible surface")
            })
            .inner;
        if !can_pick {
            ui.label("Use Animate / Camera view to pick focus.");
        }
        self.scene_ui.rects.insert("pick-focus".into(), pick.rect);
        if pick.clicked() {
            self.scene_ui.focus_pick = !self.scene_ui.focus_pick;
        }
        if self.scene_ui.focus_pick {
            ui.label("Click visible geometry in Camera view. Esc cancels.");
        }
        if self.setup {
            if focus.distance != old.distance || focus.aperture != old.aperture {
                spatial.focus.distance = focus.distance;
                spatial.focus.aperture = focus.aperture;
                changed = true;
            }
        } else {
            if focus.distance != old.distance {
                self.scene_key(
                    Channel::CameraFocus,
                    AnimValue::Scalar(focus.distance),
                    false,
                );
            }
            if focus.aperture != old.aperture {
                self.scene_key(
                    Channel::CameraAperture,
                    AnimValue::Scalar(focus.aperture),
                    false,
                );
            }
        }
        let key = ui.add_enabled(!self.setup, egui::Button::new("Key focus / aperture"));
        self.scene_ui.rects.insert("key-focus".into(), key.rect);
        if key.clicked() {
            self.history.commit();
            self.begin("Key focus");
            self.control_key(
                Channel::CameraFocus,
                AnimValue::Scalar(focus.distance),
                true,
            );
            self.control_key(
                Channel::CameraAperture,
                AnimValue::Scalar(focus.aperture),
                true,
            );
            self.history.commit();
        }
        ui.label("Focus uses camera-space distance. Aperture controls a bounded post-process blur, capped at 24 native pixels; it is not a physical lens/bokeh simulation.");
        design::advanced(
            ui,
            "spatial-clipping",
            "Near / far clipping",
            format!("{}–{} scene u", spatial.near, spatial.far),
            |ui| {
                changed |=
                    design::number(ui, "Near", &mut spatial.near, " scene u", 1. ..=1000., 1.)
                        .changed();
                changed |=
                    design::number(ui, "Far", &mut spatial.far, " scene u", 2. ..=30000., 10.)
                        .changed();
            },
        );
        if changed {
            self.scene_settings(s);
        }
        ui.label("3D preview/export resolves at the document canvas resolution (up to 2048 × 2048). Larger delivery sizes resample that result.");
    }
    fn tilt_widget(&mut self, ui: &mut egui::Ui, id: Id, angles: [f64; 2]) {
        let (rect, response) =
            ui.allocate_exact_size(Vec2::new(ui.available_width(), 96.), Sense::drag());
        self.scene_ui.rects.insert("tilt-widget".into(), rect);
        let painter = ui.painter_at(rect);
        painter.rect_filled(rect, 5., design::BACKGROUND);
        let rotate = |p: [f64; 3]| {
            let (sx, cx) = angles[0].sin_cos();
            let (sy, cy) = angles[1].sin_cos();
            let y = cx * p[1] - sx * p[2];
            let z = sx * p[1] + cx * p[2];
            Vec2::new((cy * p[0] + sy * z) as f32, y as f32)
        };
        let center = rect.center() - Vec2::new(0., 4.);
        for (axis, color, label) in [
            ([27., 0., 0.], Color32::from_rgb(240, 139, 122), "X"),
            ([0., 27., 0.], ACCENT, "Y"),
            ([0., 0., 27.], Color32::from_rgb(120, 163, 239), "Z"),
        ] {
            let end = center + rotate(axis);
            painter.line_segment([center, end], Stroke::new(2., color));
            painter.text(
                end,
                egui::Align2::CENTER_CENTER,
                label,
                FontId::proportional(11.),
                color,
            );
        }
        painter.text(
            rect.center_bottom() - Vec2::new(0., 4.),
            egui::Align2::CENTER_BOTTOM,
            "Drag to tilt X/Y · Esc cancels",
            FontId::proportional(10.),
            MUTED,
        );
        if response.drag_started()
            && let Some(p) = response.interact_pointer_pos()
        {
            self.history.commit();
            self.begin("3D tilt");
            self.scene_ui.tilt_drag = Some((p, angles));
        }
        if response.dragged()
            && let (Some((start, original)), Some(p)) =
                (self.scene_ui.tilt_drag, response.interact_pointer_pos())
        {
            let delta = p - start;
            let tilt = [
                original[0] - delta.y as f64 * 0.01,
                original[1] + delta.x as f64 * 0.01,
            ];
            if self.setup {
                let mut pose = self.document.scene.spatial.as_ref().unwrap().poses[&id].clone();
                pose.tilt = tilt;
                self.edit(
                    "3D tilt",
                    SceneEdit::Pose3D {
                        node: id,
                        pose: Some(pose),
                    }
                    .into(),
                );
            } else {
                self.control_key(Channel::LayerPitch(id), AnimValue::Angle(tilt[0]), false);
                self.control_key(Channel::LayerYaw(id), AnimValue::Angle(tilt[1]), false);
            }
        }
        if ui.input(|i| i.key_pressed(egui::Key::Escape)) {
            let _ = self.history.cancel(&mut self.document);
            self.scene_ui.tilt_drag = None;
        }
        if response.drag_stopped() {
            self.history.commit();
            self.scene_ui.tilt_drag = None;
        }
    }
}
