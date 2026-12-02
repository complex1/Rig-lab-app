use super::*;
impl Lab {
    pub(crate) fn configure_brush_preview(&mut self) -> Result<()> {
        ensure!(
            self.smoke_path.is_some(),
            "Brush draft preview requires --smoke-test"
        );
        self.choose_tool(Tool::Drawing);
        self.art.mode = art_ui::DrawMode::Brush;
        self.art.drawing = None;
        self.art.target = Some(self.document.root.id);
        self.art.force = Some(0.2);
        ensure!(
            self.start_drawing([100., 220.]),
            "Could not prepare brush preview: {}",
            self.message
        );
        self.art.draft = (0..25)
            .map(|i| {
                let t = i as f64 / 24.;
                [
                    100. + 600. * t,
                    220. + (t * std::f64::consts::TAU).sin() * 20.,
                ]
            })
            .collect();
        self.art.forces = (0..25)
            .map(|i| 0.1 + 0.9 * (i as f64 / 24. * std::f64::consts::PI).sin().powi(2))
            .collect();
        Ok(())
    }
    pub(super) fn read_brush_force(&mut self, ui: &egui::Ui) {
        let touch = ui.input(|i| {
            i.events.iter().rev().find_map(|e| {
                if let egui::Event::Touch { force: Some(v), .. } = e {
                    v.is_finite().then_some((*v as f64).clamp(0., 1.))
                } else {
                    None
                }
            })
        });
        self.art.force = touch.or_else(|| self.tablet.sample());
    }
    pub(super) fn brush_controls(&mut self, ui: &mut egui::Ui, pending: bool) {
        self.read_brush_force(ui);
        design::section(ui, "Vector ink");
        if self.art.pressure {
            if let Some(force) = self.art.force {
                design::summary(ui, format!("Pressure sample: {:.0}%", force * 100.));
            } else if let Some(error) = &self.tablet.error {
                design::hint(ui, error);
            } else {
                design::summary(ui, "Waiting for tablet pressure · mouse uses full width");
            }
        } else {
            design::summary(
                ui,
                "Uniform pressure · optional tapers shape the stroke ends",
            );
        }
        ui.add_enabled_ui(!pending, |ui| {
            ui.horizontal_wrapped(|ui| {
                for label in ["Round ink", "Marker", "Tapered"] {
                    if ui.button(label).clicked() {
                        self.art.brush = match label {
                            "Marker" => InkStyle {
                                diameter: 28.,
                                minimum: 0.55,
                                response: 0.7,
                                smoothing: 0.15,
                                ..Default::default()
                            },
                            "Tapered" => InkStyle {
                                diameter: 16.,
                                taper_start: 0.3,
                                taper_end: 0.3,
                                ..Default::default()
                            },
                            _ => InkStyle::default(),
                        };
                    }
                }
            });
            design::property(ui, "Brush color", |ui| {
                ui.color_edit_button_rgba_unmultiplied(&mut self.art.stroke_rgba)
            });
            design::number(
                ui,
                "Diameter",
                &mut self.art.brush.diameter,
                " px",
                0.1..=200.,
                0.2,
            );
            ui.checkbox(&mut self.art.pressure, "Use tablet pressure");
            let mut minimum = self.art.brush.minimum * 100.;
            if design::slider(ui, "Min pressure width", &mut minimum, 1. ..=100., "%").changed() {
                self.art.brush.minimum = minimum / 100.;
            }
            design::advanced(
                ui,
                "ink-response",
                "Response & taper",
                format!(
                    "Response {:.2} · taper {:.0}/{:.0}% · smoothing {:.0}%",
                    self.art.brush.response,
                    self.art.brush.taper_start * 100.,
                    self.art.brush.taper_end * 100.,
                    self.art.brush.smoothing * 100.
                ),
                |ui| {
                    design::number(
                        ui,
                        "Response",
                        &mut self.art.brush.response,
                        " ×",
                        0.25..=4.,
                        0.01,
                    );
                    for (label, value) in [
                        ("Start taper", &mut self.art.brush.taper_start),
                        ("End taper", &mut self.art.brush.taper_end),
                        ("Smoothing", &mut self.art.brush.smoothing),
                    ] {
                        let mut percent = *value * 100.;
                        if design::slider(ui, label, &mut percent, 0. ..=100., "%").changed() {
                            *value = percent / 100.;
                        }
                    }
                },
            );
        });
        design::hint(
            ui,
            "Draw ink or click for a dot. Amber previews are temporary. The finished stroke is editable filled vector artwork.",
        );
    }
    pub(super) fn draw_ink_preview(
        &self,
        painter: &egui::Painter,
        curve: &Curve,
        world: Affine,
        to_screen: &impl Fn(Point) -> Pos2,
    ) {
        let mut polygon = Vec::new();
        let flush = |polygon: &mut Vec<Pos2>| {
            polygon.dedup();
            if polygon.len() > 1 && polygon.first() == polygon.last() {
                polygon.pop();
            }
            let area = (0..polygon.len())
                .map(|i| {
                    let a = polygon[i];
                    let b = polygon[(i + 1) % polygon.len()];
                    a.x as f64 * b.y as f64 - b.x as f64 * a.y as f64
                })
                .sum::<f64>()
                .abs();
            if polygon.len() >= 3 && area > 1e-6 {
                painter.add(egui::Shape::convex_polygon(
                    std::mem::take(polygon),
                    design::AMBER,
                    Stroke::NONE,
                ));
            } else {
                polygon.clear();
            }
        };
        kurbo::flatten(curve.path().iter(), 0.2, |el| match el {
            kurbo::PathEl::MoveTo(p) => {
                flush(&mut polygon);
                polygon.push(to_screen(world * p));
            }
            kurbo::PathEl::LineTo(p) => polygon.push(to_screen(world * p)),
            kurbo::PathEl::ClosePath => flush(&mut polygon),
            _ => {}
        });
        flush(&mut polygon);
    }
}
