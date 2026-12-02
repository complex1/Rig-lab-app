use super::*;
pub(super) struct SceneUi {
    pub camera_view: bool,
    pub pan_camera: bool,
    pub plane: Option<Id>,
    pub tab: usize,
    pub section: usize,
    pub review: Option<crate::obj_import::ObjReview>,
    pub review_texture: Option<egui::TextureHandle>,
    pub fit: f64,
    pub flip_y: bool,
    pub focus_pick: bool,
    pub tilt_drag: Option<(Pos2, [f64; 2])>,
    pub rects: std::collections::BTreeMap<String, Rect>,
}
impl Default for SceneUi {
    fn default() -> Self {
        Self {
            camera_view: true,
            pan_camera: false,
            plane: None,
            tab: 0,
            section: 0,
            review: None,
            review_texture: None,
            fit: 160.,
            flip_y: true,
            focus_pick: false,
            tilt_drag: None,
            rects: Default::default(),
        }
    }
}
impl Lab {
    pub(super) fn scene_settings(&mut self, s: SceneSettings) {
        if !self.history.in_transaction() {
            self.begin("Scene settings");
        }
        self.edit("Scene settings", SceneEdit::Set(Box::new(s)).into());
    }
    pub(super) fn scene_key(&mut self, c: Channel, v: AnimValue, explicit: bool) {
        if explicit {
            self.history.commit();
        } else if !self.history.in_transaction() {
            self.begin("Camera keys");
        }
        self.control_key(c, v, explicit);
        if explicit {
            self.history.commit();
        }
    }
    pub(super) fn scene_panel(&mut self, ui: &mut egui::Ui) {
        let ctx = ui.ctx().clone();

        self.scene_ui.rects.clear();
        ui.horizontal_wrapped(|ui| {
            ui.selectable_value(&mut self.scene_ui.tab, 0, "Camera / depth");
            ui.selectable_value(&mut self.scene_ui.tab, 1, "3D scene");
        });
        if self.scene_ui.tab == 0 {
            ui.scope(|ui| self.scene_content(ui));
        } else {
            self.spatial_panel(ui);
        }

        if !ctx.input(|i| i.pointer.any_down())
            && !ctx.egui_wants_keyboard_input()
            && matches!(
                self.history.transaction_label(),
                Some("Scene settings" | "Camera keys" | "3D keys")
            )
        {
            self.history.commit();
        }
    }
    fn scene_content(&mut self, ui: &mut egui::Ui) {
        design::section(ui, "Camera");
        design::summary(
            ui,
            if self.setup {
                "Setup · edit camera defaults"
            } else {
                "Animate · edits use current-frame keys and Auto-key"
            },
        );
        let mut settings = self.document.scene.clone();
        let mut changed = ui
            .checkbox(
                &mut settings.camera.enabled,
                "Enable camera in this project",
            )
            .changed();
        let sampled = self
            .document
            .evaluate_frame(FrameTime::frame(self.frame as u32))
            .ok();
        let mut camera = if self.setup {
            settings.camera.clone()
        } else {
            sampled
                .as_ref()
                .map_or_else(|| settings.camera.clone(), |f| f.scene.camera.clone())
        };
        let old = camera.clone();
        design::number(ui, "Zoom", &mut camera.zoom, "×", 0.05..=20., 0.01);
        design::xy(ui, "Pan", &mut camera.position, " px", 1.);
        let mut degrees = camera.roll.to_degrees();
        if design::number(ui, "Roll", &mut degrees, "°", -36000. ..=36000., 0.1).changed() {
            camera.roll = degrees.to_radians();
        }
        design::advanced(
            ui,
            "camera-projection",
            "Advanced · projection",
            format!(
                "Distance {:.0} scene u · {}",
                camera.distance,
                if settings.sort_depth {
                    "depth sorted"
                } else {
                    "layer order"
                }
            ),
            |ui| {
                design::number(
                    ui,
                    "Distance",
                    &mut camera.distance,
                    " scene u",
                    100. ..=10000.,
                    2.,
                );
                changed |= ui
                    .checkbox(&mut settings.sort_depth, "Draw distant planes first")
                    .changed();
                design::summary(
                    ui,
                    "Distance changes perspective and parallax. Positive plane depth is farther from the camera.",
                );
            },
        );
        design::advanced(
            ui,
            "camera-viewport",
            "Viewport controls",
            if self.setup {
                "World view · switch to Animate for camera preview"
            } else if self.scene_ui.camera_view {
                "Camera view"
            } else {
                "World edit view"
            },
            |ui| {
                ui.add_enabled_ui(!self.setup, |ui| {
                    ui.checkbox(&mut self.scene_ui.camera_view, "Camera view");
                    ui.checkbox(&mut self.scene_ui.pan_camera, "Drag canvas to pan camera");
                });
                ui.label(if self.setup {
            "Setup shows the world and edits defaults. Switch to Animate for camera preview and keys."
        } else if self.scene_ui.camera_view {
            "Camera view: select artwork or pan the camera. Use world view to edit bones, points, and deformers."
        } else {
            "World edit view: camera projection is hidden here. Exports still use the project's camera."
        });
            },
        );
        if camera != old {
            if self.setup {
                settings.camera = camera.clone();
                changed = true;
            } else {
                for (channel, value, modified) in [
                    (
                        Channel::CameraPosition,
                        AnimValue::Vector(camera.position),
                        old.position != camera.position,
                    ),
                    (
                        Channel::CameraZoom,
                        AnimValue::Scalar(camera.zoom),
                        old.zoom != camera.zoom,
                    ),
                    (
                        Channel::CameraRoll,
                        AnimValue::Angle(camera.roll),
                        old.roll != camera.roll,
                    ),
                    (
                        Channel::CameraDistance,
                        AnimValue::Scalar(camera.distance),
                        old.distance != camera.distance,
                    ),
                ] {
                    if modified {
                        self.scene_key(channel, value, false);
                    }
                }
            }
        }
        if !self.setup && ui.button("Key camera at this frame").clicked() {
            self.begin("Key camera");
            for (channel, value) in [
                (Channel::CameraPosition, AnimValue::Vector(camera.position)),
                (Channel::CameraZoom, AnimValue::Scalar(camera.zoom)),
                (Channel::CameraRoll, AnimValue::Angle(camera.roll)),
                (Channel::CameraDistance, AnimValue::Scalar(camera.distance)),
            ] {
                self.control_key(channel, value, true);
            }
            self.history.commit();
        }
        ui.separator();
        design::section(ui, "Depth planes");
        ui.label("A group and all its descendants share one plane. Positive Z is farther away. Equal depths retain layer order.");
        if let Some(selected) = self.selected
            && let Ok(owner) = self.document.plane_owner(selected)
            && ui.button("Use selected layer's plane").clicked()
        {
            self.scene_ui.plane = Some(owner);
        }
        let planes = self
            .document
            .root
            .children()
            .unwrap()
            .iter()
            .map(|n| (n.id, n.name.clone()))
            .collect::<Vec<_>>();
        egui::ComboBox::from_id_salt("depth-plane-owner")
            .selected_text(
                self.scene_ui
                    .plane
                    .and_then(|id| planes.iter().find(|p| p.0 == id))
                    .map_or("Choose plane", |p| p.1.as_str()),
            )
            .show_ui(ui, |ui| {
                for (id, name) in &planes {
                    ui.selectable_value(&mut self.scene_ui.plane, Some(*id), name);
                }
            });
        if let Some(id) = self.scene_ui.plane {
            if let Some(base) = settings.planes.get_mut(&id) {
                let mut p = if self.setup {
                    base.clone()
                } else {
                    sampled
                        .as_ref()
                        .and_then(|f| f.scene.planes.get(&id))
                        .cloned()
                        .unwrap_or_else(|| base.clone())
                };
                if design::number(ui, "Depth Z", &mut p.depth, " scene u", -900. ..=10000., 2.)
                    .changed()
                {
                    if self.setup {
                        base.depth = p.depth;
                        changed = true;
                    } else {
                        self.scene_key(Channel::LayerDepth(id), AnimValue::Scalar(p.depth), false);
                    }
                    self.selected = Some(id);
                }
                changed |= ui
                    .checkbox(&mut base.keep_size, "Keep size at neutral camera")
                    .changed();
                if !self.setup && ui.button("Key plane depth").clicked() {
                    self.scene_key(Channel::LayerDepth(id), AnimValue::Scalar(p.depth), true);
                }
                if ui.button("Remove plane depth and its keys").clicked() {
                    self.history.commit();
                    self.edit(
                        "Remove depth",
                        SceneEdit::Depth {
                            node: id,
                            plane: None,
                        }
                        .into(),
                    );
                    return;
                }
            } else if ui.button("Add depth controls").clicked() {
                self.history.commit();
                self.edit(
                    "Add depth plane",
                    SceneEdit::Depth {
                        node: id,
                        plane: Some(DepthPlane::default()),
                    }
                    .into(),
                );
                return;
            }
        }
        design::advanced(
            ui,
            "depth-reference",
            "Depth reference",
            format!("{} configured planes", settings.planes.len()),
            |ui| {
                design::summary(
                    ui,
                    "Keep size preserves layout at pan 0, zoom 1, roll 0 and distance 1000. Panning creates depth-dependent parallax.",
                );
                self.depth_diagram(ui, sampled.as_ref());
            },
        );
        if changed {
            self.scene_settings(settings);
        }
        design::summary(
            ui,
            "Planes are front-facing 2.5D artwork. Camera projection affects preview and exports.",
        );
    }
    fn depth_diagram(&mut self, ui: &mut egui::Ui, frame: Option<&EvaluatedFrame>) {
        ui.strong("Depth overview");
        let (rect, _) =
            ui.allocate_exact_size(Vec2::new(ui.available_width(), 112.), Sense::hover());
        let painter = ui.painter_at(rect);
        painter.rect_filled(rect, 5., Color32::from_rgb(23, 28, 32));
        let center = rect.left() + 24.;
        let y = rect.center().y;
        painter.line_segment(
            [Pos2::new(center, y), Pos2::new(rect.right() - 18., y)],
            Stroke::new(1., MUTED),
        );
        let scene = frame.map_or(&self.document.scene, |f| &f.scene);
        for (id, p) in &scene.planes {
            let x = center + ((p.depth + 900.) / 10900.) as f32 * (rect.width() - 48.);
            let color = if self.scene_ui.plane == Some(*id) {
                ACCENT
            } else {
                MUTED
            };
            painter.line_segment(
                [Pos2::new(x, y - 24.), Pos2::new(x, y + 24.)],
                Stroke::new(3., color),
            );
            painter.text(
                Pos2::new(x, y + 30.),
                egui::Align2::CENTER_TOP,
                format!("{:.0}", p.depth),
                FontId::monospace(10.),
                color,
            );
        }
        painter.text(
            rect.left_top() + Vec2::new(8., 8.),
            egui::Align2::LEFT_TOP,
            "NEAR                                FAR",
            FontId::monospace(10.),
            MUTED,
        );
    }
    pub(super) fn camera_input(
        &mut self,
        ui: &egui::Ui,
        response: &egui::Response,
        frame: &EvaluatedFrame,
        from_screen: impl Fn(Pos2) -> Point,
        scale: f32,
    ) -> Result<()> {
        if self.scene_ui.focus_pick
            && response.clicked()
            && let Some(pointer) = response.interact_pointer_pos()
        {
            let p = from_screen(pointer);
            let x = p.x.floor() as i32;
            let y = p.y.floor() as i32;
            if x >= 0 && y >= 0 && x < self.document.width as i32 && y < self.document.height as i32
            {
                let surface =
                    crate::spatial_render::geometry_buffer(&self.document, frame, false, true)?;
                let depth = surface.depth[y as usize * self.document.width as usize + x as usize];
                if depth.is_finite() {
                    if self.setup {
                        let mut settings = self.document.scene.clone();
                        settings
                            .spatial
                            .as_mut()
                            .context("Enable 3D first")?
                            .focus
                            .distance = depth as f64;
                        self.scene_settings(settings);
                        self.history.commit();
                    } else {
                        self.scene_key(Channel::CameraFocus, AnimValue::Scalar(depth as f64), true);
                    }
                    self.scene_ui.focus_pick = false;
                    self.message = "Focus distance picked from the visible surface.".into();
                }
            }
            return Ok(());
        }
        if response.drag_started() {
            self.playing = false;
            let pointer = response.interact_pointer_pos().unwrap();
            let pan = ui.input(|i| {
                i.pointer.button_down(egui::PointerButton::Middle) || i.key_down(egui::Key::Space)
            });
            if pan {
                self.drag = Some(Drag::Pan);
            } else if self.scene_ui.pan_camera {
                let p = from_screen(pointer);
                self.drag = Some(Drag::CameraPan {
                    start: [p.x, p.y],
                    position: frame.scene.camera.position,
                    roll: frame.scene.camera.roll,
                    factor: frame.scene.camera.zoom * FOCAL_LENGTH / frame.scene.camera.distance,
                });
                self.begin("Pan camera");
            } else {
                self.drag = None;
            }
        }
        if response.dragged()
            && let Some(pointer) = response.interact_pointer_pos()
        {
            match self.drag {
                Some(Drag::Pan) => self.pan += ui.input(|i| i.pointer.delta()),
                Some(Drag::CameraPan {
                    start,
                    position,
                    roll,
                    factor,
                }) => {
                    let delta = from_screen(pointer) - point(start);
                    let delta = Affine::rotate(roll) * delta.to_point();
                    self.control_key(
                        Channel::CameraPosition,
                        AnimValue::Vector([
                            position[0] - delta.x / factor,
                            position[1] - delta.y / factor,
                        ]),
                        false,
                    );
                }
                _ => {}
            }
        }
        if response.drag_stopped() {
            self.history.commit();
            self.drag = None;
        }
        if response.clicked()
            && let Some(pointer) = response.interact_pointer_pos()
        {
            self.history.commit();
            self.selected = picking::hit_frame(
                &self.document,
                frame,
                from_screen(pointer),
                3. / scale as f64,
            )?;
            self.selected_point = None;
        }
        Ok(())
    }
    pub(super) fn draw_camera_selection(
        &self,
        painter: &egui::Painter,
        frame: &EvaluatedFrame,
        to_screen: impl Fn(Point) -> Pos2,
    ) {
        if frame.spatial_active()
            && let Some(id) = self.selected
        {
            if let Ok(b) = crate::spatial_render::selection_bounds(&self.document, frame, id) {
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
            return;
        }
        if let Some(id) = self.selected
            && let Ok(path) = frame.vector_path(&self.document, id)
            && let Ok(projection) = frame.projection(&self.document, id)
        {
            let b = (projection * path).bounding_box();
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
}
