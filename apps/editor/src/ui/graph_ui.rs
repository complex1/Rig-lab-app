use super::*;
use crate::timeline::{self, View};
use std::collections::BTreeSet;
use timeline_ui::{EaseDrag, GraphMode, GraphPlot, ValueDrag};

impl Lab {
    pub(super) fn graph_editor(&mut self, ui: &mut egui::Ui) {
        let groups = self.timeline_groups();
        if groups.is_empty() {
            design::hint(
                ui,
                "No channels match this view. Choose All channels or add animation keys in Animate.",
            );
            return;
        }
        if !self
            .active_track
            .is_some_and(|id| groups.iter().any(|g| g.tracks.contains(&id)))
        {
            let id = groups
                .iter()
                .flat_map(|g| &g.tracks)
                .find(|id| !self.document.animation.tracks[id].target.is_discrete())
                .or_else(|| groups.first().and_then(|g| g.tracks.first()))
                .copied();
            if let Some(id) = id {
                self.activate_timeline_track(id);
            }
        }
        let height = ui.available_height().max(80.);
        ui.horizontal_top(|ui| {
            ui.allocate_ui_with_layout(
                Vec2::new(225., height),
                egui::Layout::top_down(egui::Align::Min),
                |ui| {
                    egui::ScrollArea::vertical()
                        .id_salt("curve-channel-browser")
                        .auto_shrink([false, false])
                        .max_height(height)
                        .show(ui, |ui| {
                            for group in &groups {
                                let collapsed = self.timeline_ui.collapsed.contains(&group.key);
                                if ui
                                    .add_sized(
                                        [215., 24.],
                                        egui::Button::new(format!(
                                            "{} {} · {}",
                                            if collapsed { "+" } else { "−" },
                                            group.name,
                                            group.kind
                                        ))
                                        .truncate(),
                                    )
                                    .on_hover_text(&group.path)
                                    .clicked()
                                {
                                    self.cancel_timeline_gesture();
                                    if collapsed {
                                        self.timeline_ui.collapsed.remove(&group.key);
                                    } else {
                                        self.timeline_ui.collapsed.insert(group.key);
                                    }
                                }
                                if !collapsed {
                                    for id in &group.tracks {
                                        let (rect, _) = ui.allocate_exact_size(
                                            Vec2::new(215., 25.),
                                            Sense::hover(),
                                        );
                                        self.timeline_channel_button(
                                            ui,
                                            rect.shrink2(Vec2::new(4., 1.)),
                                            *id,
                                        );
                                    }
                                }
                            }
                        });
                },
            );
            ui.separator();
            ui.allocate_ui_with_layout(
                Vec2::new(ui.available_width(), height),
                egui::Layout::top_down(egui::Align::Min),
                |ui| {
                    egui::ScrollArea::vertical()
                        .id_salt("curve-editor-body")
                        .max_height(height)
                        .auto_shrink([false, false])
                        .show(ui, |ui| self.graph_channel(ui, height));
                },
            );
        });
    }

    fn graph_channel(&mut self, ui: &mut egui::Ui, height: f32) {
        let Some(track) = self
            .active_track
            .and_then(|id| self.document.animation.tracks.get(&id))
            .cloned()
        else {
            return;
        };
        ui.horizontal_wrapped(|ui| {
            ui.label(RichText::new(track.target.label(&self.document)).strong());
            if !track.target.is_discrete() {
                if ui
                    .selectable_value(
                        &mut self.timeline_ui.graph_mode,
                        GraphMode::Value,
                        "Value curve",
                    )
                    .clicked()
                {
                    self.clear_timeline_gestures();
                }
                if ui
                    .selectable_value(
                        &mut self.timeline_ui.graph_mode,
                        GraphMode::Easing,
                        "Segment easing",
                    )
                    .clicked()
                {
                    self.clear_timeline_gestures();
                }
            }
        });
        if track.target.is_discrete() {
            design::hint(
                ui,
                "This channel uses Step values. Select and retime its keys in Keyframes; change visibility or the selected child in the channel inspector.",
            );
            if ui.button("Open Keyframes").clicked() {
                self.show_graph = false;
            }
            return;
        }
        let count = match track.keys.first().map(|k| &k.value) {
            Some(AnimValue::Vector(_)) => 2,
            Some(AnimValue::Color(_)) => 4,
            _ => 1,
        };
        self.graph_component = self.graph_component.min(count - 1);
        let selected = self
            .timeline_ui
            .graph_segment
            .filter(|(id, _)| *id == track.id)
            .and_then(|(_, key)| track.keys.iter().position(|k| k.id == key))
            .or_else(|| {
                track
                    .keys
                    .iter()
                    .position(|k| self.selected_keys.contains(&k.id))
            })
            .unwrap_or_else(|| {
                track
                    .keys
                    .partition_point(|k| k.frame <= self.frame as u32)
                    .saturating_sub(1)
            });
        let key_index = selected.min(track.keys.len() - 1);
        let index = key_index.min(track.keys.len().saturating_sub(2));
        ui.horizontal_wrapped(|ui| {
            for i in 0..count {
                if ui
                    .selectable_value(
                        &mut self.graph_component,
                        i,
                        match count {
                            2 => ["X", "Y"][i],
                            4 => ["R", "G", "B", "A"][i],
                            _ => "Value",
                        },
                    )
                    .clicked()
                {
                    self.clear_timeline_gestures();
                }
            }
            if track.keys.len() > 1 {
                let mut next_index = index;
                if ui
                    .add_enabled(index > 0, egui::Button::new("Previous segment"))
                    .clicked()
                {
                    next_index -= 1;
                }
                egui::ComboBox::from_id_salt("curve-segment")
                    .selected_text(format!(
                        "{}–{}",
                        track.keys[index].frame,
                        track.keys[index + 1].frame
                    ))
                    .show_ui(ui, |ui| {
                        for i in 0..track.keys.len() - 1 {
                            ui.selectable_value(
                                &mut next_index,
                                i,
                                format!(
                                    "Frames {}–{}",
                                    track.keys[i].frame,
                                    track.keys[i + 1].frame
                                ),
                            );
                        }
                    });
                if ui
                    .add_enabled(
                        index + 2 < track.keys.len(),
                        egui::Button::new("Next segment"),
                    )
                    .clicked()
                {
                    next_index += 1;
                }
                if next_index != index {
                    self.clear_timeline_gestures();
                    self.timeline_ui.graph_segment = Some((track.id, track.keys[next_index].id));
                    self.selected_keys = BTreeSet::from([track.keys[next_index].id]);
                }
            }
        });
        if let Some(problem) = timeline::track_problem(&self.document, &track) {
            ui.label(RichText::new(problem).small().color(design::AMBER));
        }
        let unit = match track.keys[key_index].value {
            AnimValue::Angle(_) => "degrees",
            AnimValue::Color(_) => "0–1",
            AnimValue::Vector(_) => {
                if matches!(track.target, Channel::LayerScale(_)) {
                    "multiplier"
                } else {
                    "px"
                }
            }
            AnimValue::Scalar(_) => match track.target {
                Channel::Effect {
                    param: EffectParam::Radius,
                    ..
                } => "px",
                Channel::Effect {
                    param: EffectParam::Exposure,
                    ..
                } => "EV",
                Channel::Effect {
                    param: EffectParam::Contrast | EffectParam::Saturation,
                    ..
                } => "multiplier",
                Channel::CameraZoom => "multiplier",
                Channel::LayerDepth(_) | Channel::CameraDistance | Channel::CameraFocus => {
                    "scene units"
                }
                Channel::CameraAperture => "native px",
                Channel::LayerScaleZ(_) => "multiplier",
                _ => "0–1",
            },
            _ => "",
        };
        match self.timeline_ui.graph_mode {
            GraphMode::Value => {
                self.graph_key_properties(ui, &track, key_index, unit);
                self.value_plot(ui, &track, index, (height - 100.).max(75.));
                ui.label(RichText::new("Drag one key to change its time/value · Shift constrains an axis · Esc cancels · channel values precede drivers").small().color(MUTED));
            }
            GraphMode::Easing => {
                if track.keys.len() < 2 {
                    design::hint(
                        ui,
                        "Insert a second key to edit the outgoing easing segment.",
                    );
                    return;
                }
                self.easing_editor(ui, &track, index, (height - 135.).max(70.));
                ui.label(RichText::new("Time and value handles describe normalized easing shared by all components of this channel.").small().color(MUTED));
            }
        }
    }

    fn graph_key_properties(&mut self, ui: &mut egui::Ui, track: &Track, index: usize, unit: &str) {
        let key = &track.keys[index];
        let mut frame = key.frame;
        let mut value = timeline::component(&key.value, self.graph_component);
        let editable = timeline::track_problem(&self.document, track).is_none();
        ui.add_enabled_ui(editable, |ui| {
            let responses = ui
                .horizontal_wrapped(|ui| {
                    ui.label("Key");
                    let a = ui.add(
                        egui::DragValue::new(&mut frame)
                            .prefix("Frame ")
                            .range(0..=MAX_FRAME - 1),
                    );
                    let b = ui.add(egui::DragValue::new(&mut value).prefix("Value ").speed(0.1));
                    ui.label(RichText::new(unit).small().color(MUTED));
                    (a, b)
                })
                .inner;
            if responses.0.drag_started()
                || responses.1.drag_started()
                || responses.0.gained_focus()
                || responses.1.gained_focus()
            {
                self.begin("Key time and value");
            }
            if responses.0.changed() || responses.1.changed() {
                match (if responses.1.changed() {
                    timeline::with_component(&track.target, &key.value, self.graph_component, value)
                } else {
                    Ok(key.value.clone())
                })
                .and_then(|value| {
                    timeline::key_edit(&self.document, track.id, key.id, frame, value)
                }) {
                    Ok(edit) => {
                        self.playing = false;
                        self.edit("Key time and value", edit);
                    }
                    Err(e) => self.message = format!("Key edit failed: {e:#}"),
                }
            }
            if responses.0.drag_stopped()
                || responses.1.drag_stopped()
                || responses.0.lost_focus()
                || responses.1.lost_focus()
            {
                self.history.commit();
            }
        });
    }

    pub(super) fn commit_graph_value(&mut self, drag: ValueDrag) -> bool {
        if drag.frame == drag.original_frame && drag.value == drag.original_value {
            return false;
        }
        self.history.commit();
        match timeline::key_edit(&self.document, drag.track, drag.key, drag.frame, drag.value) {
            Ok(edit) => self.edit("Graph key time and value", edit),
            Err(e) => {
                self.message = format!("Key edit failed: {e:#}");
                false
            }
        }
    }

    fn value_plot(&mut self, ui: &mut egui::Ui, track: &Track, segment: usize, height: f32) {
        let view = self.timeline_view();
        let component = self.graph_component;
        let mut shown = track.clone();
        if let Some(drag) = self
            .timeline_ui
            .value_drag
            .as_ref()
            .filter(|d| d.track == track.id)
            && !shown
                .keys
                .iter()
                .any(|k| k.id != drag.key && k.frame == drag.frame)
        {
            if let Some(key) = shown.keys.iter_mut().find(|k| k.id == drag.key) {
                key.frame = drag.frame;
                key.value = drag.value.clone();
            }
            shown.keys.sort_by_key(|k| k.frame);
        }
        let samples: Vec<_> = (0..=180)
            .filter_map(|i| {
                let frame = view.start + view.span() * i as f64 / 180.;
                shown
                    .sample_local(frame)
                    .map(|v| (frame, timeline::component(&v, component)))
            })
            .collect();
        let mut low = samples
            .iter()
            .map(|(_, v)| *v)
            .fold(f64::INFINITY, f64::min);
        let mut high = samples
            .iter()
            .map(|(_, v)| *v)
            .fold(f64::NEG_INFINITY, f64::max);
        for key in shown
            .keys
            .iter()
            .filter(|k| k.frame as f64 >= view.start && k.frame as f64 <= view.end)
        {
            let v = timeline::component(&key.value, component);
            low = low.min(v);
            high = high.max(v);
        }
        let pad = ((high - low) * 0.15).max(0.1);
        low -= pad;
        high += pad;
        if let Some(drag) = self
            .timeline_ui
            .value_drag
            .as_ref()
            .filter(|d| d.track == track.id)
        {
            low = drag.low;
            high = drag.high;
        }
        let (rect, response) = ui.allocate_exact_size(
            Vec2::new(ui.available_width().max(100.), height),
            Sense::click_and_drag(),
        );
        let plot = rect.shrink2(Vec2::new(46., 15.));
        let plot = Rect::from_min_max(plot.min, Pos2::new(rect.right() - 12., plot.bottom()));
        let screen = |frame: f64, value: f64| {
            Pos2::new(
                plot.left() + ((frame - view.start) / view.span()) as f32 * plot.width(),
                plot.bottom() - ((value - low) / (high - low)) as f32 * plot.height(),
            )
        };
        let p = ui.painter_at(rect);
        p.rect_filled(rect, 3., design::BACKGROUND);
        for i in 0..=4 {
            let value = low + (high - low) * i as f64 / 4.;
            let y = screen(view.start, value).y;
            p.line_segment(
                [Pos2::new(plot.left(), y), Pos2::new(plot.right(), y)],
                Stroke::new(1., design::BORDER),
            );
            p.text(
                Pos2::new(plot.left() - 6., y),
                egui::Align2::RIGHT_CENTER,
                format!("{value:.2}"),
                FontId::monospace(9.),
                MUTED,
            );
        }
        let step = view.tick_step(plot.width()).max(1);
        let first = (view.start.ceil() as u32).div_ceil(step) * step;
        for frame in (first..=view.end.floor() as u32).step_by(step as usize) {
            let x = screen(frame as f64, low).x;
            p.line_segment(
                [Pos2::new(x, plot.top()), Pos2::new(x, plot.bottom())],
                Stroke::new(1., design::BORDER.gamma_multiply(0.7)),
            );
            p.text(
                Pos2::new(x, rect.bottom() - 2.),
                egui::Align2::CENTER_BOTTOM,
                frame.to_string(),
                FontId::monospace(9.),
                MUTED,
            );
        }
        p.with_clip_rect(plot).add(egui::Shape::line(
            samples.iter().map(|(f, v)| screen(*f, *v)).collect(),
            Stroke::new(1.8, ACCENT),
        ));
        if track.keys.len() > 1 {
            let selected = shown
                .keys
                .iter()
                .position(|k| k.id == track.keys[segment].id)
                .unwrap_or(segment)
                .min(shown.keys.len() - 2);
            let a = shown.keys[selected].frame as f64;
            let b = shown.keys[selected + 1].frame as f64;
            let points = (0..=60)
                .filter_map(|i| {
                    let f = a + (b - a) * i as f64 / 60.;
                    shown
                        .sample_local(f)
                        .map(|v| screen(f, timeline::component(&v, component)))
                })
                .collect();
            p.with_clip_rect(plot)
                .add(egui::Shape::line(points, Stroke::new(2., design::AMBER)));
        }
        for key in &shown.keys {
            if key.frame as f64 >= view.start && key.frame as f64 <= view.end {
                p.with_clip_rect(plot).circle_filled(
                    screen(key.frame as f64, timeline::component(&key.value, component)),
                    4.5,
                    if self.selected_keys.contains(&key.id) {
                        design::AMBER
                    } else {
                        ACCENT
                    },
                );
            }
        }
        if self.frame >= view.start && self.frame <= view.end {
            let x = screen(self.frame, low).x;
            p.line_segment(
                [Pos2::new(x, plot.top()), Pos2::new(x, plot.bottom())],
                Stroke::new(1., Color32::WHITE),
            );
        }
        self.graph_value_input(
            ui,
            &response,
            track,
            GraphPlot {
                rect: plot,
                view,
                low,
                high,
            },
        );
    }

    pub(super) fn graph_value_input(
        &mut self,
        ui: &egui::Ui,
        response: &egui::Response,
        track: &Track,
        domain: GraphPlot,
    ) {
        let GraphPlot {
            rect: plot,
            view,
            low,
            high,
        } = domain;
        let component = self.graph_component;
        let screen = |key: &Keyframe| {
            Pos2::new(
                plot.left() + ((key.frame as f64 - view.start) / view.span()) as f32 * plot.width(),
                plot.bottom()
                    - ((timeline::component(&key.value, component) - low) / (high - low)) as f32
                        * plot.height(),
            )
        };
        let hit = |pos: Pos2| {
            track
                .keys
                .iter()
                .filter(|k| plot.expand(6.).contains(screen(k)) && screen(k).distance(pos) < 10.)
                .min_by(|a, b| screen(a).distance(pos).total_cmp(&screen(b).distance(pos)))
        };
        if response.clicked()
            && let Some(pos) = response.interact_pointer_pos()
        {
            self.timeline_ui.focused = true;
            if let Some(key) = hit(pos) {
                self.selected_keys = BTreeSet::from([key.id]);
                self.timeline_ui.graph_segment = Some((track.id, key.id));
            } else if plot.contains(pos) {
                self.seek(
                    (view.start + ((pos.x - plot.left()) / plot.width()) as f64 * view.span())
                        .round()
                        .clamp(0., (MAX_FRAME - 1) as f64) as u32,
                );
            }
        }
        if response.drag_started()
            && let Some(start) = ui.input(|i| i.pointer.press_origin())
            && let Some(key) = hit(start)
        {
            if let Some(problem) = timeline::track_problem(&self.document, track) {
                self.message = problem;
                return;
            }
            self.timeline_ui.focused = true;
            self.timeline_ui.before_selection = self.selected_keys.clone();
            self.selected_keys = BTreeSet::from([key.id]);
            self.timeline_ui.graph_segment = Some((track.id, key.id));
            self.playing = false;
            self.play_clock = None;
            self.timeline_ui.value_drag = Some(ValueDrag {
                track: track.id,
                key: key.id,
                component: self.graph_component,
                start,
                original_frame: key.frame,
                original_value: key.value.clone(),
                frame: key.frame,
                value: key.value.clone(),
                view,
                low,
                high,
            });
        }
        if response.dragged()
            && let Some(pos) = response.interact_pointer_pos()
            && let Some(drag) = &mut self.timeline_ui.value_drag
        {
            let delta = pos - drag.start;
            let constrain = ui.input(|i| i.modifiers.shift);
            let horizontal = !constrain || delta.x.abs() >= delta.y.abs();
            let vertical = !constrain || delta.y.abs() > delta.x.abs();
            let frame_delta = if horizontal {
                timeline::snapped_delta(delta.x, plot.width(), drag.view, self.key_snap)
            } else {
                0
            };
            drag.frame =
                (drag.original_frame as i64 + frame_delta).clamp(0, (MAX_FRAME - 1) as i64) as u32;
            let value = timeline::component(&drag.original_value, drag.component)
                - if vertical {
                    delta.y as f64 / plot.height() as f64 * (drag.high - drag.low)
                } else {
                    0.
                };
            if !vertical || delta.y.abs() < 1e-6 {
                drag.value = drag.original_value.clone();
            } else if let Ok(value) =
                timeline::with_component(&track.target, &drag.original_value, drag.component, value)
            {
                drag.value = value;
            }
        }
        if response.drag_stopped()
            && let Some(drag) = self.timeline_ui.value_drag.take()
        {
            self.commit_graph_value(drag);
        }
    }

    fn easing_editor(&mut self, ui: &mut egui::Ui, track: &Track, index: usize, height: f32) {
        let key = &track.keys[index];
        let next = &track.keys[index + 1];
        let initial = match key.interpolation {
            Interpolation::Bezier(c) => c,
            Interpolation::Linear => CurveEase {
                first: [1. / 3., 1. / 3.],
                second: [2. / 3., 2. / 3.],
            },
            _ => CurveEase::default(),
        };
        let mut curve = self
            .timeline_ui
            .ease_drag
            .filter(|d| d.key == key.id)
            .map_or(initial, |d| d.curve);
        let editable = timeline::track_problem(&self.document, track).is_none();
        ui.add_enabled_ui(editable, |ui| {
            let (a, b, c, d) = ui
                .horizontal_wrapped(|ui| {
                    let a = ui.add(
                        egui::DragValue::new(&mut curve.first[0])
                            .prefix("Out time ")
                            .range(0. ..=curve.second[0])
                            .speed(0.005),
                    );
                    let b = ui.add(
                        egui::DragValue::new(&mut curve.first[1])
                            .prefix("Value ")
                            .range(-4. ..=5.)
                            .speed(0.01),
                    );
                    let c = ui.add(
                        egui::DragValue::new(&mut curve.second[0])
                            .prefix("In time ")
                            .range(curve.first[0]..=1.)
                            .speed(0.005),
                    );
                    let d = ui.add(
                        egui::DragValue::new(&mut curve.second[1])
                            .prefix("Value ")
                            .range(-4. ..=5.)
                            .speed(0.01),
                    );
                    (a, b, c, d)
                })
                .inner;
            self.control_change(
                &[a, b, c, d],
                "Curve easing handles",
                Edit::EditAnimationKeys {
                    ids: BTreeSet::from([key.id]),
                    operation: KeyOperation::Interpolation(Interpolation::Bezier(curve)),
                },
            );
        });
        ui.horizontal_wrapped(|ui| {
            ui.label(format!(
                "Outgoing segment {}–{} · {}",
                key.frame,
                next.frame,
                key.interpolation.label()
            ));
            for (name, interpolation) in [
                ("Linear", Interpolation::Linear),
                ("Smooth", Interpolation::Smooth),
                ("Bézier", Interpolation::Bezier(initial)),
                ("Step", Interpolation::Step),
            ] {
                if ui
                    .add_enabled(
                        editable,
                        egui::Button::new(name).selected(key.interpolation == interpolation),
                    )
                    .clicked()
                {
                    self.history.commit();
                    self.edit(
                        "Segment easing",
                        Edit::EditAnimationKeys {
                            ids: BTreeSet::from([key.id]),
                            operation: KeyOperation::Interpolation(interpolation),
                        },
                    );
                }
            }
        });
        let (mut low, mut high) = (-0.15_f64, 1.15_f64);
        for p in [curve.first, curve.second] {
            low = low.min(p[1] - 0.15);
            high = high.max(p[1] + 0.15);
        }
        if let Some(d) = self.timeline_ui.ease_drag.filter(|d| d.key == key.id) {
            low = d.low;
            high = d.high;
        }
        let (rect, response) = ui.allocate_exact_size(
            Vec2::new(ui.available_width().max(100.), height),
            Sense::click_and_drag(),
        );
        let plot = rect.shrink2(Vec2::new(36., 16.));
        let screen = |point: [f64; 2]| {
            Pos2::new(
                plot.left() + point[0] as f32 * plot.width(),
                plot.bottom() - ((point[1] - low) / (high - low)) as f32 * plot.height(),
            )
        };
        let p = ui.painter_at(rect);
        p.rect_filled(rect, 3., design::BACKGROUND);
        for value in [0., 0.5, 1.] {
            let y = screen([0., value]).y;
            p.line_segment(
                [Pos2::new(plot.left(), y), Pos2::new(plot.right(), y)],
                Stroke::new(1., design::BORDER),
            );
            p.text(
                Pos2::new(plot.left() - 4., y),
                egui::Align2::RIGHT_CENTER,
                format!("{:.0}%", value * 100.),
                FontId::monospace(9.),
                MUTED,
            );
        }
        for value in [0., 0.5, 1.] {
            let x = screen([value, 0.]).x;
            p.text(
                Pos2::new(x, rect.bottom() - 1.),
                egui::Align2::CENTER_BOTTOM,
                format!("{:.0}% time", value * 100.),
                FontId::monospace(9.),
                MUTED,
            );
        }
        let previewing = self.timeline_ui.ease_drag.is_some_and(|d| d.key == key.id);
        let points = (0..=100)
            .map(|i| {
                let t = i as f64 / 100.;
                screen([
                    t,
                    if previewing {
                        curve.sample(t)
                    } else {
                        match key.interpolation {
                            Interpolation::Bezier(_) => curve.sample(t),
                            Interpolation::Linear => t,
                            Interpolation::Smooth => t * t * (3. - 2. * t),
                            Interpolation::Step => {
                                if i == 100 {
                                    1.
                                } else {
                                    0.
                                }
                            }
                        }
                    },
                ])
            })
            .collect();
        p.with_clip_rect(plot)
            .add(egui::Shape::line(points, Stroke::new(2., ACCENT)));
        for (origin, handle) in [([0., 0.], curve.first), ([1., 1.], curve.second)] {
            p.line_segment([screen(origin), screen(handle)], Stroke::new(1., MUTED));
            p.circle_filled(
                screen(handle),
                5.5,
                if editable { design::AMBER } else { MUTED },
            );
        }
        if editable {
            self.graph_ease_input(
                ui,
                &response,
                key.id,
                curve,
                GraphPlot {
                    rect: plot,
                    view: View { start: 0., end: 1. },
                    low,
                    high,
                },
            );
        }
    }

    pub(super) fn graph_ease_input(
        &mut self,
        ui: &egui::Ui,
        response: &egui::Response,
        key: Id,
        curve: CurveEase,
        domain: GraphPlot,
    ) {
        let plot = domain.rect;
        let low = domain.low;
        let high = domain.high;
        let screen = |p: [f64; 2]| {
            Pos2::new(
                plot.left() + p[0] as f32 * plot.width(),
                plot.bottom() - ((p[1] - low) / (high - low)) as f32 * plot.height(),
            )
        };
        if response.drag_started()
            && let Some(pos) = ui.input(|i| i.pointer.press_origin())
        {
            let handle = if screen(curve.first).distance(pos) < 13. {
                Some(0)
            } else if screen(curve.second).distance(pos) < 13. {
                Some(1)
            } else {
                None
            };
            if let Some(handle) = handle {
                self.timeline_ui.focused = true;
                self.playing = false;
                self.timeline_ui.ease_drag = Some(EaseDrag {
                    key,
                    handle,
                    curve,
                    initial: curve,
                    low,
                    high,
                });
            }
        }
        if response.dragged()
            && let Some(pos) = response.interact_pointer_pos()
            && let Some(d) = &mut self.timeline_ui.ease_drag
        {
            let mut point = [
                ((pos.x - plot.left()) / plot.width()).clamp(0., 1.) as f64,
                (d.low + (plot.bottom() - pos.y) as f64 / plot.height() as f64 * (d.high - d.low))
                    .clamp(-4., 5.),
            ];
            if d.handle == 0 {
                point[0] = point[0].min(d.curve.second[0]);
                d.curve.first = point;
            } else {
                point[0] = point[0].max(d.curve.first[0]);
                d.curve.second = point;
            }
        }
        if response.drag_stopped()
            && let Some(d) = self.timeline_ui.ease_drag.take()
            && d.curve
                .first
                .iter()
                .chain(&d.curve.second)
                .zip(d.initial.first.iter().chain(&d.initial.second))
                .any(|(a, b)| (a - b).abs() > 1e-6)
            && !matches!(self.document.animation.tracks.values().flat_map(|t|&t.keys).find(|k|k.id==d.key).map(|k|k.interpolation),Some(Interpolation::Bezier(c)) if c==d.curve)
        {
            self.history.commit();
            self.edit(
                "Curve easing handle",
                Edit::EditAnimationKeys {
                    ids: BTreeSet::from([d.key]),
                    operation: KeyOperation::Interpolation(Interpolation::Bezier(d.curve)),
                },
            );
        }
    }
}
