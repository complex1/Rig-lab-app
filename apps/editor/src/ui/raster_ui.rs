use super::*;
use art_ui::DrawMode;

pub(super) struct RasterDraft {
    pub node: Id,
    pub world: Affine,
    pub frame: u32,
    pub pressure: bool,
    pub stroke: RasterStroke,
    pub limit: Option<String>,
}
pub(super) struct RasterUi {
    pub flood: Option<super::fill_ui::FloodDraft>,
    pub bucket_tolerance: u8,
    pub brush: RasterBrush,
    pub target: Option<Id>,
    pub width: u16,
    pub height: u16,
    pub draft: Option<RasterDraft>,
    pub hover: Option<[f64; 2]>,
}
impl Default for RasterUi {
    fn default() -> Self {
        Self {
            flood: None,
            bucket_tolerance: 16,
            brush: RasterBrush::default(),
            target: None,
            width: 800,
            height: 600,
            draft: None,
            hover: None,
        }
    }
}
impl Lab {
    pub(super) fn raster_controls(&mut self, ui: &mut egui::Ui, pending: bool) {
        self.read_brush_force(ui);
        if !pending
            && self.selected.is_some_and(|id| {
                self.document
                    .root
                    .find(id)
                    .is_some_and(|n| matches!(n.content, Content::Raster { .. }))
            })
        {
            self.art.raster.target = self.selected;
        }
        design::section(ui, "Paint layer");
        let mut layers = Vec::new();
        self.document.root.visit(0, &mut |n, _| {
            if let Content::Raster { surface } = &n.content {
                layers.push((
                    n.id,
                    format!("{} · {} × {}", n.name, surface.width, surface.height),
                ));
            }
        });
        ui.add_enabled_ui(!pending, |ui| {
            egui::ComboBox::from_id_salt("raster-target")
                .selected_text(
                    self.art
                        .raster
                        .target
                        .and_then(|id| self.document.root.find(id))
                        .map_or("Choose paint layer", |n| n.name.as_str()),
                )
                .width((ui.available_width() - 16.).max(80.))
                .show_ui(ui, |ui| {
                    for (id, name) in layers {
                        if ui
                            .selectable_value(&mut self.art.raster.target, Some(id), name)
                            .changed()
                        {
                            self.selected = Some(id);
                        }
                    }
                });
            ui.horizontal_wrapped(|ui| {
                if ui
                    .add_enabled(self.setup, egui::Button::new("New paint layer"))
                    .clicked()
                {
                    self.create_raster_layer();
                }
                if ui
                    .add_enabled(
                        self.setup && self.art.raster.target.is_some(),
                        egui::Button::new("Clear pixels"),
                    )
                    .clicked()
                    && let Some(node) = self.art.raster.target
                {
                    self.history.commit();
                    self.edit("Clear raster pixels", RasterEdit::Clear { node }.into());
                }
            });
        });
        if !self.setup {
            design::hint(
                ui,
                "Paint in Setup to edit source pixels. Animate moves the finished layer; pixel changes affect every frame that uses it.",
            );
            if !pending && ui.button("Switch to Setup for painting").clicked() {
                self.setup = true;
            }
        }
        if self.art.mode == DrawMode::RasterBucket {
            self.bucket_controls(ui, pending);
            return;
        }
        design::section(
            ui,
            if self.art.mode == DrawMode::RasterErase {
                "Raster eraser"
            } else {
                "Raster brush"
            },
        );
        design::summary(
            ui,
            if self.art.pressure {
                self.art.force.map_or_else(
                    || "Waiting for tablet pressure · mouse uses full width".to_string(),
                    |v| format!("Pressure sample: {:.0}%", v * 100.),
                )
            } else {
                "Uniform pressure · full brush width".into()
            },
        );
        if let Some(error) = &self.tablet.error {
            design::hint(ui, error);
        }
        ui.add_enabled_ui(!pending,|ui| {
            ui.horizontal_wrapped(|ui| {
                for preset in ["Hard round","Soft round","Grain","Canvas"] {
                    if ui.button(preset).clicked() {
                        let b=&mut self.art.raster.brush;
                        b.hardness=if preset=="Soft round" {0.1} else {0.85};
                        b.flow=match preset {"Soft round"|"Canvas"=>0.25,"Grain"=>0.2,_=>1.};
                        b.texture=match preset {"Grain"=>RasterTexture::Grain,"Canvas"=>RasterTexture::Canvas,_=>RasterTexture::Solid};
                    }
                }
            });
            if self.art.mode==DrawMode::RasterPaint {design::property(ui,"Paint color",|ui|ui.color_edit_button_rgba_unmultiplied(&mut self.art.raster.brush.color));}
            design::number(ui,"Diameter",&mut self.art.raster.brush.diameter," px",1. ..=512.,0.5);
            for (label,value) in [("Hardness",&mut self.art.raster.brush.hardness),("Flow per dab",&mut self.art.raster.brush.flow)] {
                let mut p=*value*100.; if design::slider(ui,label,&mut p,0. ..=100.,"%").changed() {*value=p/100.;}
            }
            ui.checkbox(&mut self.art.pressure,"Use tablet pressure");
            design::advanced(ui,"raster-brush-advanced","Pressure, texture & blend",format!("{:?} · {:?}",self.art.raster.brush.texture,self.art.raster.brush.blend),|ui| {
                let mut min=self.art.raster.brush.minimum*100.;
                if design::slider(ui,"Min pressure width",&mut min,5. ..=100.,"%").changed() {self.art.raster.brush.minimum=min/100.;}
                let mut spacing=self.art.raster.brush.spacing*100.;
                if design::slider(ui,"Dab spacing",&mut spacing,5. ..=50.,"%").changed() {self.art.raster.brush.spacing=spacing/100.;}
                design::property(ui,"Texture",|ui|egui::ComboBox::from_id_salt("paint-texture").selected_text(format!("{:?}",self.art.raster.brush.texture)).show_ui(ui,|ui| {
                    for t in [RasterTexture::Solid,RasterTexture::Grain,RasterTexture::Canvas] {ui.selectable_value(&mut self.art.raster.brush.texture,t,format!("{t:?}"));}
                }).response);
                if self.art.mode==DrawMode::RasterPaint {
                    design::property(ui,"Stroke blend",|ui|egui::ComboBox::from_id_salt("paint-blend").selected_text(format!("{:?}",self.art.raster.brush.blend)).show_ui(ui,|ui| {
                        for t in [RasterBlend::Normal,RasterBlend::Multiply,RasterBlend::Screen] {ui.selectable_value(&mut self.art.raster.brush.blend,t,format!("{t:?}"));}
                    }).response);
                }
                design::hint(ui,"Grain and Canvas are deterministic procedural textures. Flow accumulates per dab. Erasing reduces alpha on this layer only.");
            });
        });
        if let Some(id) = self.art.raster.target
            && ui.button("Rig this paint layer with a mesh").clicked()
        {
            self.open_raster_mesh(id);
        }
        if let Some(node) = self
            .art
            .raster
            .target
            .and_then(|id| self.document.root.find(id))
            && let Content::Raster { surface } = &node.content
        {
            design::summary(
                ui,
                format!(
                    "{} × {} px · {:.1} KiB of painted pixels",
                    surface.width,
                    surface.height,
                    surface.tiles.len() as f64 * RASTER_TILE_BYTES as f64 / 1024.
                ),
            );
        }
        ui.add_enabled_ui(!pending, |ui| {
            design::advanced(ui,"raster-canvas-size","New layer size",format!("{} × {} px",self.art.raster.width,self.art.raster.height),|ui| {
                design::number(ui,"Width",&mut self.art.raster.width," px",1..=RASTER_MAX_DIMENSION,1.);
                design::number(ui,"Height",&mut self.art.raster.height," px",1..=RASTER_MAX_DIMENSION,1.);
                if ui.button("Use project size").clicked() {
                    self.art.raster.width=self.document.width.min(RASTER_MAX_DIMENSION);
                    self.art.raster.height=self.document.height.min(RASTER_MAX_DIMENSION);
                }
                design::hint(ui,"New layers start at the destination group's origin. Maximum 2048 px per side; 64 MiB of raster canvas capacity per project.");
            });
        });
        if let Some(d) = &self.art.raster.draft {
            design::summary(ui, "Pending paint · release to finish · Escape cancels");
            if let Some(limit) = &d.limit {
                design::hint(ui, limit);
            }
        } else {
            design::hint(
                ui,
                "Select a paint layer, then drag or click for a dot. Release commits one stroke; Escape cancels. Pending pixels are absent from saves and exports.",
            );
        }
    }
    pub(super) fn create_raster_layer(&mut self) -> bool {
        if !self.setup {
            self.message = "Switch to Setup to create a paint layer.".into();
            return false;
        }
        if !self.art.draft.is_empty() {
            self.message = "Finish or cancel the pending stroke first.".into();
            return false;
        }
        let parent = match self.raster_new_parent() {
            Ok(v) => v,
            Err(e) => {
                self.message = e.to_string();
                return false;
            }
        };
        let before = self.document.ids.next;
        self.history.commit();
        if !self.edit(
            "New raster layer",
            RasterEdit::New {
                parent,
                name: "Paint layer".into(),
                width: self.art.raster.width,
                height: self.art.raster.height,
            }
            .into(),
        ) {
            return false;
        }
        self.selected = Some(before);
        self.art.raster.target = Some(before);
        self.selected_point = None;
        self.message = "Paint layer created · choose Raster paint or Raster eraser".into();
        true
    }
    fn raster_new_parent(&self) -> Result<Id> {
        let mut parent = self
            .selected
            .and_then(|id| self.document.root.find(id))
            .map_or(self.document.root.id, |n| {
                if matches!(n.content, Content::Group { .. }) {
                    n.id
                } else {
                    self.document
                        .parent_of(n.id)
                        .map_or(self.document.root.id, |p| p.0)
                }
            });
        if let Some(drawing) = self.document.artwork.drawings.get(&parent) {
            parent = drawing
                .sample(FrameTime::frame(self.frame as u32))
                .context("Choose an exposed drawing cell before adding paint")?;
        }
        ensure!(
            !self.document.effective_locked(parent),
            "Unlock the destination group first"
        );
        ensure!(
            self.document.effective_visible(parent)
                && crate::drawing::exposed(&self.document, parent, self.frame as u32),
            "Show the destination and choose its exposure first"
        );
        Ok(parent)
    }
    pub(super) fn raster_destination(&self) -> Result<(Id, Affine, &RasterSurface)> {
        ensure!(self.setup, "Switch to Setup to paint source pixels");
        let id = self
            .art
            .raster
            .target
            .or(self.selected)
            .context("Create or select a raster paint layer first")?;
        let node = self
            .document
            .root
            .find(id)
            .context("Paint layer no longer exists")?;
        let Content::Raster { surface } = &node.content else {
            anyhow::bail!("Select a raster paint layer; imported images remain separate assets");
        };
        ensure!(
            !self.document.effective_locked(id),
            "Unlock the paint layer and its parents first"
        );
        ensure!(
            self.document.effective_visible(id)
                && crate::drawing::exposed(&self.document, id, self.frame as u32),
            "Show the paint layer and choose its exposure first"
        );
        let world = self.document.world_transform(id)?;
        ensure!(
            crate::drawing::invertible(world),
            "Restore the paint layer's collapsed transform first"
        );
        Ok((id, world, surface))
    }
    pub(super) fn start_raster(&mut self, position: [f64; 2]) -> bool {
        let result = (|| -> Result<RasterDraft> {
            let (node, world, surface) = self.raster_destination()?;
            let p = world.inverse() * point(position);
            let mut brush = self.art.raster.brush;
            brush.erase = self.art.mode == DrawMode::RasterErase;
            if brush.erase {
                brush.color[3] = 1.;
            }
            let pressure = if self.art.pressure {
                self.art.force.unwrap_or(1.)
            } else {
                1.
            };
            Ok(RasterDraft {
                node,
                world,
                frame: self.frame as u32,
                pressure: self.art.pressure,
                stroke: RasterStroke::begin(
                    surface,
                    brush,
                    InkSample {
                        position: [p.x, p.y],
                        pressure,
                    },
                )?,
                limit: None,
            })
        })();
        match result {
            Ok(d) => {
                self.art.forces = vec![if d.pressure {
                    self.art.force.unwrap_or(1.)
                } else {
                    1.
                }];
                self.art.raster.draft = Some(d);
                self.art.context = None;
                self.art.draft = vec![position];
                true
            }
            Err(e) => {
                self.message = e.to_string();
                false
            }
        }
    }
    pub(super) fn raster_input(
        &mut self,
        ui: &egui::Ui,
        response: &egui::Response,
        from_screen: impl Fn(Pos2) -> Point,
    ) {
        if self.art.mode == DrawMode::RasterBucket {
            self.bucket_input(ui, response, from_screen);
            return;
        }
        self.read_brush_force(ui);
        if ui.input(|i| {
            i.events.iter().any(|e| {
                matches!(
                    e,
                    egui::Event::Touch {
                        phase: egui::TouchPhase::Cancel,
                        ..
                    }
                )
            })
        }) {
            self.cancel_drawing();
            return;
        }
        if self.playing {
            return;
        }
        if ui.input(|i| {
            i.pointer.button_down(egui::PointerButton::Middle) || i.key_down(egui::Key::Space)
        }) {
            if response.dragged() {
                self.pan += ui.input(|i| i.pointer.delta());
            }
            return;
        }
        self.art.raster.hover = response.hover_pos().map(|p| {
            let p = from_screen(p);
            [p.x, p.y]
        });
        if response.hovered() {
            ui.ctx().set_cursor_icon(egui::CursorIcon::Crosshair);
        }
        if self.art.draft.is_empty()
            && response.is_pointer_button_down_on()
            && ui.input(|i| i.pointer.primary_pressed())
            && let Some(p) = response.interact_pointer_pos()
        {
            let p = from_screen(p);
            self.start_raster([p.x, p.y]);
        }
        if let Some(d) = &mut self.art.raster.draft {
            if (response.dragged()
                || response.drag_stopped()
                || response.is_pointer_button_down_on())
                && let Some(p) = response.interact_pointer_pos()
                && d.limit.is_none()
            {
                let world = from_screen(p);
                let p = d.world.inverse() * world;
                let pressure = if d.pressure {
                    self.art
                        .force
                        .unwrap_or_else(|| self.art.forces.last().copied().unwrap_or(1.))
                } else {
                    1.
                };
                if self
                    .art
                    .draft
                    .last()
                    .is_none_or(|last| (point(*last) - world).hypot() >= 0.5)
                    || self
                        .art
                        .forces
                        .last()
                        .is_none_or(|last| (last - pressure).abs() > 0.02)
                {
                    match d.stroke.push(InkSample {
                        position: [p.x, p.y],
                        pressure,
                    }) {
                        Ok(()) => {
                            self.art.draft.push([world.x, world.y]);
                            self.art.forces.push(pressure);
                        }
                        Err(e) => {
                            let msg = e.to_string();
                            self.message = msg.clone();
                            d.limit = Some(msg);
                        }
                    }
                }
            }
            if response.drag_stopped() || ui.input(|i| i.pointer.primary_released()) {
                self.finish_raster();
            }
        }
    }
    pub(super) fn finish_raster(&mut self) -> bool {
        let Some(d) = &mut self.art.raster.draft else {
            return false;
        };
        if let Err(e) = d.stroke.finish_tip() {
            d.limit = Some(e.to_string());
        }
        let node = d.node;
        let change = d.stroke.change();
        let valid = (|| -> Result<()> {
            ensure!(
                !self.document.effective_locked(node),
                "Paint layer or parent is locked"
            );
            ensure!(
                self.document.effective_visible(node)
                    && crate::drawing::exposed(&self.document, node, d.frame),
                "Paint layer is hidden or its exposure changed"
            );
            let n = self
                .document
                .root
                .find(node)
                .context("Paint layer missing")?;
            let Content::Raster { surface } = &n.content else {
                anyhow::bail!("Paint target is no longer a raster layer");
            };
            ensure!(
                surface == &d.stroke.base,
                "Paint layer changed during the draft"
            );
            ensure!(
                crate::transform::near(self.document.world_transform(node)?, d.world),
                "Paint layer transform changed during the draft"
            );
            Ok(())
        })();
        if let Err(e) = valid {
            self.message = format!("{e}. Draft retained; restore the layer or cancel.");
            return false;
        }
        let limited = d.limit.clone();
        let count = change.after.len();
        if count > 0 {
            self.history.commit();
            if !self.edit(
                "Paint raster stroke",
                RasterEdit::Paint { node, change }.into(),
            ) {
                return false;
            }
        }
        self.art.raster.draft = None;
        self.art.draft.clear();
        self.art.forces.clear();
        self.art.context = None;
        self.selected = Some(node);
        self.message = if let Some(limit) = limited {
            format!("Stroke finished · {limit}")
        } else if count == 0 {
            "Stroke changed no pixels · history unchanged".into()
        } else {
            "Raster stroke finished · one undo step".into()
        };
        true
    }
    pub(super) fn apply_raster_preview(&self, frame: &mut EvaluatedFrame) {
        if self.tool != Tool::Drawing || !self.setup {
            return;
        }
        let data = if let Some(d) = &self.art.raster.draft {
            Some((d.node, d.world, &d.stroke.base, &d.stroke.surface))
        } else {
            self.art
                .raster
                .flood
                .as_ref()
                .map(|d| (d.node, d.world, &d.flood.base, &d.flood.surface))
        };
        let Some((id, world, base, surface)) = data else {
            return;
        };
        if self
            .document
            .root
            .find(id)
            .is_some_and(|n| matches!(&n.content,Content::Raster {surface}if surface==base))
            && self
                .document
                .world_transform(id)
                .is_ok_and(|w| crate::transform::near(w, world))
            && let Some(node) = frame.root.find_mut(id)
        {
            node.content = Content::Raster {
                surface: surface.clone(),
            };
        }
    }

    pub(super) fn draw_raster_cursor(
        &self,
        painter: &egui::Painter,
        to_screen: &impl Fn(Point) -> Pos2,
    ) {
        if self.art.mode == DrawMode::RasterBucket {
            return;
        }
        let Some(p) = self.art.raster.hover else {
            return;
        };
        let world = self
            .art
            .raster
            .draft
            .as_ref()
            .map(|d| d.world)
            .or_else(|| self.raster_destination().ok().map(|(_, w, _)| w));
        if let Some(world) = world {
            let brush = self
                .art
                .raster
                .draft
                .as_ref()
                .map_or(self.art.raster.brush, |d| d.stroke.brush);
            let local = world.inverse() * point(p);
            let radius = brush.diameter * 0.5;
            let points = (0..=48)
                .map(|i| {
                    let a = i as f64 / 48. * std::f64::consts::TAU;
                    to_screen(
                        world * (local + kurbo::Vec2::new(a.cos() * radius, a.sin() * radius)),
                    )
                })
                .collect();
            painter.add(egui::Shape::line(points, Stroke::new(1., design::AMBER)));
        }
    }
}
