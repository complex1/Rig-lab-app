use super::*;
pub(super) struct VectorFillDraft {
    source: Node,
    geometry: Geometry,
    parent: Id,
    world: Affine,
    frame: u32,
    curve: Curve,
    color: [f32; 4],
}
pub(super) struct FloodDraft {
    pub node: Id,
    pub world: Affine,
    pub frame: u32,
    pub flood: RasterFlood,
}
pub(super) struct FillUi {
    pub vector: Option<VectorFillDraft>,
    pub tolerance: f64,
    pub recolor: bool,
}
impl Default for FillUi {
    fn default() -> Self {
        Self {
            vector: None,
            tolerance: 0.25,
            recolor: false,
        }
    }
}
impl Lab {
    pub(super) fn vector_fill_controls(&mut self, ui: &mut egui::Ui, pending: bool) {
        design::section(ui, "Vector region fill");
        let name = self
            .selected
            .and_then(|id| self.document.root.find(id))
            .map_or("Choose a vector boundary in Layers", |n| n.name.as_str());
        design::summary(ui, name);
        ui.add_enabled_ui(!pending,|ui| {
            design::property(ui,"Fill color",|ui|ui.color_edit_button_rgba_unmultiplied(&mut self.art.fill_rgba));
            ui.checkbox(&mut self.art.fill_ui.recolor,"Recolor whole shape");
            if let Some(id)=self.selected && self.document.root.find(id).is_some_and(|n|matches!(n.content,Content::Path {fill:Some(_),..})) {
                let linked=self.document.artwork.links.contains_key(&id);
                if ui.add_enabled(self.setup&&!linked,egui::Button::new("Remove boundary fill")).clicked() {
                    self.history.commit();self.edit("Remove boundary fill",Edit::SetFill {node:id,fill:None});
                }
                if linked {design::hint(ui,"Detach its linked style in Styles before changing local fill.");}
            }

            design::advanced(ui,"region-fill-quality","Boundary quality",format!("{:.2} px",self.art.fill_ui.tolerance),|ui| {
                design::number(ui,"Flatten tolerance",&mut self.art.fill_ui.tolerance," px",0.05..=2.,0.05);
                design::hint(ui,"A region copy has independent polygon boundaries. Smaller tolerance follows curves more closely. Source curves remain editable.");
            });
        });
        if !self.setup {
            design::hint(ui, "Switch to Setup to fill source artwork.");
            if !pending && ui.button("Switch to Setup").clicked() {
                self.setup = true;
            }
        }
        design::hint(
            ui,
            if self.art.fill_ui.recolor {
                "Click inside the selected closed shape to recolor all its filled contours. Detach a linked style in Styles before changing local paint."
            } else {
                "Select an unfilled closed boundary in Layers, then click a region. Review the preview and press Finish. Holes stay empty; each region copy is independent of its source curves."
            },
        );
        if pending {
            design::summary(ui, "Region preview · Finish applies · Escape cancels");
        }
    }
    pub(super) fn vector_fill_input(
        &mut self,
        ui: &egui::Ui,
        response: &egui::Response,
        from_screen: impl Fn(Pos2) -> Point,
    ) {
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
        if response.hovered() {
            ui.ctx().set_cursor_icon(egui::CursorIcon::Crosshair);
        }
        if response.clicked()
            && self.art.draft.is_empty()
            && let Some(p) = response.interact_pointer_pos()
        {
            let p = from_screen(p);
            self.start_vector_fill([p.x, p.y]);
        }
    }
    pub(super) fn start_vector_fill(&mut self, position: [f64; 2]) -> bool {
        let result = (|| -> Result<Option<VectorFillDraft>> {
            ensure!(self.setup, "Switch to Setup to fill source artwork");
            let id = self
                .selected
                .context("Select a closed vector boundary in Layers")?;
            ensure!(
                !self.document.effective_locked(id)
                    && self.document.effective_visible(id)
                    && crate::drawing::exposed(&self.document, id, self.frame as u32),
                "Show/unlock the boundary and select its exposure first"
            );
            let source = self
                .document
                .root
                .find(id)
                .context("Boundary missing")?
                .clone();
            let Content::Path {
                geometry, even_odd, ..
            } = source.content
            else {
                anyhow::bail!("Select a vector boundary; use Raster bucket for pixels");
            };
            let geometry = self.document.geometry(geometry)?.clone();
            let world = self.document.world_transform(id)?;
            ensure!(
                crate::drawing::invertible(world),
                "Restore the boundary's collapsed transform first"
            );
            let at = world.inverse() * point(position);
            if self.art.fill_ui.recolor {
                ensure!(
                    !geometry.contours.is_empty()
                        && geometry.contours.iter().all(|c| c
                            .segments
                            .last()
                            .is_some_and(|s| matches!(s.kind, SegmentKind::Close))),
                    "Close the boundary contours before recoloring"
                );
                let winding = geometry.path()?.winding(at);
                ensure!(
                    if even_odd {
                        winding % 2 != 0
                    } else {
                        winding != 0
                    },
                    "Click inside the selected shape; holes stay empty"
                );
                let fill = Some(Paint::Solid(self.art.fill_rgba));
                if matches!(&source.content,Content::Path {fill:old,..} if old==&fill)
                    && !self.document.artwork.links.contains_key(&id)
                {
                    return Ok(None);
                }
                self.history.commit();
                if !self.edit("Recolor shape", Edit::SetFill { node: id, fill }) {
                    anyhow::bail!("{}", self.message);
                }
                return Ok(None);
            }
            let linked_fill = self
                .document
                .artwork
                .links
                .get(&id)
                .and_then(|s| self.document.artwork.styles.get(s))
                .and_then(|s| s.fill.as_ref());
            ensure!(
                matches!(source.content, Content::Path { fill: None, .. }) && linked_fill.is_none(),
                "Region copies go below an unfilled boundary. Remove its fill first, or choose Recolor whole shape"
            );
            let curve = vector_fill_region(
                &geometry,
                [at.x, at.y],
                even_odd,
                self.art.fill_ui.tolerance,
            )?;
            let parent = self
                .document
                .parent_of(id)
                .context("Boundary has no parent")?
                .0;
            let mut preview = self.document.clone();
            History::default().execute(
                &mut preview,
                "Region preview",
                ArtEdit::FillRegion {
                    source: id,
                    curve: curve.clone(),
                    color: self.art.fill_rgba,
                }
                .into(),
            )?;
            Ok(Some(VectorFillDraft {
                source,
                geometry,
                parent,
                world,
                frame: self.frame as u32,
                curve,
                color: self.art.fill_rgba,
            }))
        })();
        match result {
            Ok(Some(d)) => {
                self.art.fill_ui.vector = Some(d);
                self.art.context = None;
                self.art.draft = vec![position];
                self.message = "Region preview · Finish applies · Escape cancels".into();
                true
            }
            Ok(None) => {
                self.message = "Shape fill updated · one undo step when changed".into();
                true
            }
            Err(e) => {
                self.message = e.to_string();
                false
            }
        }
    }
    fn check_vector_fill(&self, d: &VectorFillDraft) -> Result<()> {
        ensure!(
            self.document.root.find(d.source.id) == Some(&d.source)
                && self.document.geometries.get(&d.geometry.id) == Some(&d.geometry)
                && self
                    .document
                    .parent_of(d.source.id)
                    .is_some_and(|p| p.0 == d.parent),
            "Boundary changed during the region preview"
        );
        ensure!(
            !self.document.effective_locked(d.source.id)
                && self.document.effective_visible(d.source.id)
                && crate::drawing::exposed(&self.document, d.source.id, d.frame),
            "Boundary is locked, hidden or no longer exposed"
        );
        ensure!(
            crate::transform::near(self.document.world_transform(d.source.id)?, d.world),
            "Boundary placement changed during the preview"
        );
        Ok(())
    }
    pub(super) fn vector_fill_preview_document(&self) -> Option<Document> {
        if self.tool != Tool::Drawing || !self.setup {
            return None;
        }
        let d = self.art.fill_ui.vector.as_ref()?;
        self.check_vector_fill(d).ok()?;
        let mut doc = self.document.clone();
        History::default()
            .execute(
                &mut doc,
                "Region preview",
                ArtEdit::FillRegion {
                    source: d.source.id,
                    curve: d.curve.clone(),
                    color: d.color,
                }
                .into(),
            )
            .ok()?;
        Some(doc)
    }
    pub(super) fn finish_vector_fill(&mut self) -> bool {
        let Some(d) = &self.art.fill_ui.vector else {
            return false;
        };
        if let Err(e) = self.check_vector_fill(d) {
            self.message = format!("{e}. Preview retained; restore the boundary or cancel.");
            return false;
        }
        let edit = ArtEdit::FillRegion {
            source: d.source.id,
            curve: d.curve.clone(),
            color: d.color,
        };
        self.history.commit();
        if !self.edit("Fill vector region", edit.into()) {
            return false;
        }
        self.art.fill_ui.vector = None;
        self.art.draft.clear();
        self.message = "Region fill created below its boundary · one undo step".into();
        true
    }
    pub(super) fn bucket_controls(&mut self, ui: &mut egui::Ui, pending: bool) {
        design::section(ui, "Connected pixel fill");
        ui.add_enabled_ui(!pending, |ui| {
            design::property(ui, "Fill color", |ui| {
                ui.color_edit_button_rgba_unmultiplied(&mut self.art.raster.brush.color)
            });
            design::number(
                ui,
                "Tolerance",
                &mut self.art.raster.bucket_tolerance,
                " / 255",
                0..=255,
                1.,
            );
        });
        design::hint(
            ui,
            "Click pixels on this paint layer. Fill follows four connected neighbors within RGBA tolerance of the seed, replacing them with the chosen RGBA color. Review before Finish; Escape cancels.",
        );
        if let Some(d) = &self.art.raster.flood {
            if d.flood.done() {
                design::summary(
                    ui,
                    format!(
                        "Ready · {} changed pixels · Finish applies",
                        d.flood.changed
                    ),
                );
            } else {
                ui.horizontal_wrapped(|ui| {
                    ui.spinner();
                    ui.label(format!(
                        "Finding region · {} pixels scanned",
                        d.flood.scanned
                    ));
                });
            }
        }
    }
    pub(super) fn bucket_input(
        &mut self,
        ui: &egui::Ui,
        response: &egui::Response,
        from_screen: impl Fn(Pos2) -> Point,
    ) {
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
        } else if response.clicked()
            && self.art.draft.is_empty()
            && let Some(p) = response.interact_pointer_pos()
        {
            let p = from_screen(p);
            self.start_bucket([p.x, p.y]);
        }
        if response.hovered() {
            ui.ctx().set_cursor_icon(egui::CursorIcon::Crosshair);
        }
        if let Some(d) = &mut self.art.raster.flood {
            d.flood.step(65536);
            if !d.flood.done() {
                ui.ctx().request_repaint();
            }
        }
    }
    pub(super) fn start_bucket(&mut self, position: [f64; 2]) -> bool {
        let result = (|| -> Result<FloodDraft> {
            let (node, world, surface) = self.raster_destination()?;
            let p = world.inverse() * point(position);
            ensure!(
                p.x >= 0. && p.y >= 0. && p.x < surface.width as f64 && p.y < surface.height as f64,
                "Click inside the raster canvas"
            );
            Ok(FloodDraft {
                node,
                world,
                frame: self.frame as u32,
                flood: RasterFlood::begin(
                    surface,
                    p.x.floor() as u16,
                    p.y.floor() as u16,
                    self.art.raster.brush.color,
                    self.art.raster.bucket_tolerance,
                )?,
            })
        })();
        match result {
            Ok(d) => {
                self.art.raster.flood = Some(d);
                self.art.context = None;
                self.art.draft = vec![position];
                self.message = "Finding connected pixels · Finish applies · Escape cancels".into();
                true
            }
            Err(e) => {
                self.message = e.to_string();
                false
            }
        }
    }
    pub(super) fn finish_bucket(&mut self) -> bool {
        let result = (|| -> Result<(Id, RasterChange)> {
            let d = self
                .art
                .raster
                .flood
                .as_ref()
                .context("No bucket preview")?;
            let change = d.flood.change()?;
            ensure!(
                !self.document.effective_locked(d.node)
                    && self.document.effective_visible(d.node)
                    && crate::drawing::exposed(&self.document, d.node, d.frame),
                "Paint layer is locked, hidden or no longer exposed"
            );
            ensure!(
                self.document.root.find(d.node).is_some_and(
                    |n| matches!(&n.content,Content::Raster {surface}if surface==&d.flood.base)
                ) && crate::transform::near(self.document.world_transform(d.node)?, d.world),
                "Paint layer or placement changed during the fill preview"
            );
            Ok((d.node, change))
        })();
        let (node, change) = match result {
            Ok(v) => v,
            Err(e) => {
                self.message =
                    format!("{e}. Preview retained; finish scanning, restore the layer or cancel.");
                return false;
            }
        };
        let changed = !change.after.is_empty();
        if changed {
            self.history.commit();
            if !self.edit("Bucket fill", RasterEdit::Paint { node, change }.into()) {
                return false;
            }
        }
        self.art.raster.flood = None;
        self.art.draft.clear();
        self.art.forces.clear();
        self.message = if changed {
            "Bucket fill applied · one undo step"
        } else {
            "Fill changed no pixels · history unchanged"
        }
        .into();
        true
    }
}
