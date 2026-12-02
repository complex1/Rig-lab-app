use super::*;
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) enum TraceMode {
    #[default]
    Off,
    Move,
    Rotate,
    Scale,
    Pivot,
}
pub(super) struct TraceGesture {
    pub original: crate::onion::TracePlacement,
    pub start: Point,
    pub side: usize,
}
#[derive(Default)]
pub(super) struct TraceUi {
    pub display: crate::onion::OnionDisplay,
    pub side: usize,
    pub mode: TraceMode,
    pub reveal: u8,
    pub gesture: Option<TraceGesture>,
}
impl Lab {
    pub(super) fn onion_controls(&mut self, ui: &mut egui::Ui) {
        design::section(ui, "Onion skins");
        let enabled = self.art.onion;
        ui.checkbox(&mut self.art.onion, "Show onion skins");
        if self.art.onion && !enabled {
            for placement in &mut self.art.trace.display.placements {
                if placement.pivot == [0., 0.] {
                    placement.pivot = [
                        self.document.width as f64 / 2.,
                        self.document.height as f64 / 2.,
                    ];
                }
            }
        }
        ui.checkbox(
            &mut self.art.trace.display.magnetic,
            "Magnetic · neighboring cell entries",
        );
        ui.horizontal_wrapped(|ui| {
            ui.add(
                egui::DragValue::new(&mut self.art.onion_count)
                    .prefix("Each side ")
                    .range(1..=3),
            );
            ui.add_enabled(
                !self.art.trace.display.magnetic,
                egui::DragValue::new(&mut self.art.onion_spacing)
                    .prefix("Spacing ")
                    .suffix(" f")
                    .range(1..=120),
            );
        });
        for (side, name) in [(0, "Past color / opacity"), (1, "Future color / opacity")] {
            design::property(ui, name, |ui| {
                ui.color_edit_button_rgba_unmultiplied(&mut self.art.trace.display.colors[side])
            });
        }
        design::hint(
            ui,
            "Magnetic skips held duplicates and blank entries. Fixed spacing samples exact frame offsets. Ghosts are editor-only and disappear during playback/export.",
        );
        let reveal = self.art.trace.reveal > 0;
        ui.add_space(4.);
        let section=egui::CollapsingHeader::new("Shift & Trace")
            .id_salt("shift-trace").open(reveal.then_some(true)).show(ui,|ui| {
                ui.horizontal_wrapped(|ui| {
                    ui.selectable_value(&mut self.art.trace.side, 0, "Past ghosts");
                    ui.selectable_value(&mut self.art.trace.side, 1, "Future ghosts");
                });
                let side = self.art.trace.side;
                let p = &mut self.art.trace.display.placements[side];
                ui.horizontal_wrapped(|ui| {
                    ui.add(
                        egui::DragValue::new(&mut p.offset[0])
                            .prefix("X ")
                            .suffix(" px")
                            .range(-1e6..=1e6),
                    );
                    ui.add(
                        egui::DragValue::new(&mut p.offset[1])
                            .prefix("Y ")
                            .suffix(" px")
                            .range(-1e6..=1e6),
                    );
                });
                ui.horizontal_wrapped(|ui| {
                    ui.add(
                        egui::DragValue::new(&mut p.rotation)
                            .prefix("Rotate ")
                            .suffix("°")
                            .range(-360. ..=360.),
                    );
                    ui.add(
                        egui::DragValue::new(&mut p.scale)
                            .prefix("Scale ")
                            .suffix(" ×")
                            .speed(0.01)
                            .range(0.05..=20.),
                    );
                });
                ui.horizontal_wrapped(|ui| {
                    ui.add(
                        egui::DragValue::new(&mut p.pivot[0])
                            .prefix("Pivot X ")
                            .suffix(" px")
                            .range(-1e6..=1e6),
                    );
                    ui.add(
                        egui::DragValue::new(&mut p.pivot[1])
                            .prefix("Y ")
                            .suffix(" px")
                            .range(-1e6..=1e6),
                    );
                });
                ui.add_enabled_ui(!self.pending_cell_edit(), |ui| {
                    ui.horizontal_wrapped(|ui| {
                        for (mode, label) in [
                            (TraceMode::Move, "Move ghosts"),
                            (TraceMode::Rotate, "Rotate"),
                            (TraceMode::Scale, "Scale"),
                            (TraceMode::Pivot, "Set pivot"),
                        ] {
                            if ui
                                .selectable_label(self.art.trace.mode == mode, label)
                                .clicked()
                            {
                                self.playing = false;
                                self.play_clock = None;
                                self.art.onion = true;
                                self.art.trace.mode = mode;
                                self.choose_tool(Tool::Drawing);
                                self.art.tab = 1;
                            }
                        }
                    });
                });
                ui.horizontal_wrapped(|ui| {
                    if ui.button("Done · draw normally").clicked() {
                        self.art.trace.mode = TraceMode::Off;
                        self.art.trace.gesture = None;
                    }
                    if ui.button("Reset selected side").clicked() {
                        self.art.trace.display.placements[side] = crate::onion::TracePlacement {
                            pivot: [
                                self.document.width as f64 / 2.,
                                self.document.height as f64 / 2.,
                            ],
                            ..Default::default()
                        };
                        self.art.trace.gesture = None;
                    }
                    if ui.button("Reset all placement").clicked() {
                        self.art.trace.display.placements = [crate::onion::TracePlacement {
                            pivot: [
                                self.document.width as f64 / 2.,
                                self.document.height as f64 / 2.,
                            ],
                            ..Default::default()
                        }; 2];
                        self.art.trace.gesture = None;
                    }
                });
                design::hint(
                    ui,
                    "Choose a ghost control, then drag the canvas. Set pivot uses a click. Escape cancels a drag; Done returns to drawing. Placements follow project tabs in memory and stay outside save/export.",
                );
            });
        design::summary(
            ui,
            "Move, rotate or scale ghost views without editing cells",
        );
        if reveal {
            ui.scroll_to_rect(section.header_response.rect, Some(egui::Align::Min));
            self.art.trace.reveal -= 1;
        }
    }
    pub(super) fn cancel_trace_gesture(&mut self) -> bool {
        if let Some(g) = self.art.trace.gesture.take() {
            self.art.trace.display.placements[g.side] = g.original;
            self.message = "Ghost placement drag cancelled. Artwork unchanged.".into();
            true
        } else if self.art.trace.mode != TraceMode::Off {
            self.art.trace.mode = TraceMode::Off;
            self.message = "Shift & Trace controls closed. Drawing tools are active.".into();
            true
        } else {
            false
        }
    }
    pub(super) fn trace_input(
        &mut self,
        ui: &egui::Ui,
        response: &egui::Response,
        from_screen: &impl Fn(Pos2) -> Point,
    ) -> bool {
        if self.tool != Tool::Drawing
            || self.art.trace.mode == TraceMode::Off
            || !self.art.onion
            || self.playing
            || self.pending_cell_edit()
        {
            return false;
        }
        if ui.input(|i| {
            i.key_down(egui::Key::Space) || i.pointer.button_down(egui::PointerButton::Middle)
        }) {
            if let Some(g) = self.art.trace.gesture.take() {
                self.art.trace.display.placements[g.side] = g.original;
            }
            if response.dragged() {
                self.pan += ui.input(|i| i.pointer.delta());
            }
            return true;
        }
        if self.art.drawing.is_none() {
            self.message = "Choose a drawing layer in Exposures before shifting ghosts.".into();
            return true;
        }
        let side = self.art.trace.side;
        if self.art.trace.mode == TraceMode::Pivot {
            if response.clicked()
                && let Some(pos) = response.interact_pointer_pos()
            {
                let p = from_screen(pos);
                self.art.trace.display.placements[side].pivot = [p.x, p.y];
            }
            return true;
        }
        if response.drag_started()
            && let Some(pos) = ui.input(|i| i.pointer.press_origin())
        {
            self.art.trace.gesture = Some(TraceGesture {
                original: self.art.trace.display.placements[side],
                start: from_screen(pos),
                side,
            });
        }
        if response.dragged()
            && let Some(g) = &self.art.trace.gesture
            && let Some(pos) = response.interact_pointer_pos()
        {
            let now = from_screen(pos);
            let mut p = g.original;
            match self.art.trace.mode {
                TraceMode::Move => {
                    let delta = now - g.start;
                    p.offset = [
                        (p.offset[0] + delta.x).clamp(-1e6, 1e6),
                        (p.offset[1] + delta.y).clamp(-1e6, 1e6),
                    ];
                }
                TraceMode::Rotate => {
                    let pivot = Point::new(p.pivot[0] + p.offset[0], p.pivot[1] + p.offset[1]);
                    let a = g.start - pivot;
                    let b = now - pivot;
                    if a.hypot() > 1. && b.hypot() > 1. {
                        p.rotation = (p.rotation + (b.y.atan2(b.x) - a.y.atan2(a.x)).to_degrees())
                            .clamp(-360., 360.);
                    }
                }
                TraceMode::Scale => {
                    let pivot = Point::new(p.pivot[0] + p.offset[0], p.pivot[1] + p.offset[1]);
                    let distance = (g.start - pivot).hypot();
                    if distance > 1. {
                        p.scale = (p.scale * (now - pivot).hypot() / distance).clamp(0.05, 20.);
                    }
                }
                _ => {}
            }
            if p.valid() {
                self.art.trace.display.placements[g.side] = p;
            }
        }
        if response.drag_stopped() {
            self.art.trace.gesture = None;
        }
        ui.ctx().set_cursor_icon(egui::CursorIcon::Crosshair);
        true
    }
    pub(super) fn draw_trace_feedback(
        &self,
        painter: &egui::Painter,
        to_screen: impl Fn(Point) -> Pos2,
    ) {
        if self.tool != Tool::Drawing
            || !self.art.onion
            || self.art.trace.mode == TraceMode::Off
            || self.playing
        {
            return;
        }
        let p = self.art.trace.display.placements[self.art.trace.side];
        let pivot = to_screen(Point::new(
            p.pivot[0] + p.offset[0],
            p.pivot[1] + p.offset[1],
        ));
        painter.circle_stroke(pivot, 9., Stroke::new(1.5, design::AMBER));
        painter.line_segment(
            [pivot - Vec2::new(15., 0.), pivot + Vec2::new(15., 0.)],
            Stroke::new(1., design::AMBER),
        );
        painter.line_segment(
            [pivot - Vec2::new(0., 15.), pivot + Vec2::new(0., 15.)],
            Stroke::new(1., design::AMBER),
        );
        painter.text(
            pivot + Vec2::new(12., -14.),
            egui::Align2::LEFT_BOTTOM,
            format!(
                "{:?} {} ghosts · Esc cancels",
                self.art.trace.mode,
                if self.art.trace.side == 0 {
                    "past"
                } else {
                    "future"
                }
            ),
            FontId::proportional(11.),
            design::AMBER,
        );
    }
}
