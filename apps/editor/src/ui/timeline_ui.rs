use super::*;
use crate::timeline::{self, Group, GroupKey, View};
use std::collections::BTreeSet;

#[derive(Clone, Copy, PartialEq, Default)]
pub(super) enum GraphMode {
    #[default]
    Value,
    Easing,
}
#[derive(Clone, Copy)]
pub(super) struct GraphPlot {
    pub rect: Rect,
    pub view: View,
    pub low: f64,
    pub high: f64,
}
#[derive(Clone)]
pub(super) struct ValueDrag {
    pub track: Id,
    pub key: Id,
    pub component: usize,
    pub start: Pos2,
    pub original_frame: u32,
    pub original_value: AnimValue,
    pub frame: u32,
    pub value: AnimValue,
    pub view: View,
    pub low: f64,
    pub high: f64,
}
#[derive(Clone, Copy)]
pub(super) struct EaseDrag {
    pub key: Id,
    pub handle: usize,
    pub curve: CurveEase,
    pub initial: CurveEase,
    pub low: f64,
    pub high: f64,
}
#[derive(Clone)]
pub(super) struct Marquee {
    pub start: Pos2,
    pub end: Pos2,
    pub initial: BTreeSet<Id>,
    pub add: bool,
    pub toggle: bool,
}
#[derive(Default)]
pub(super) struct TimelineUi {
    pub search: String,
    pub collapsed: BTreeSet<GroupKey>,
    pub view: Option<View>,
    pub focused: bool,
    pub marquee: Option<Marquee>,
    pub before_selection: BTreeSet<Id>,
    pub graph_segment: Option<(Id, Id)>,
    pub graph_mode: GraphMode,
    pub value_drag: Option<ValueDrag>,
    pub ease_drag: Option<EaseDrag>,
}
#[derive(Clone, Copy)]
pub(super) struct KeyHit {
    pub id: Id,
    pub track: Id,
    pub frame: u32,
    pub position: Pos2,
}

impl Lab {
    pub(crate) fn configure_timeline(
        &mut self,
        channel: Option<&str>,
        view: Option<&str>,
    ) -> Result<()> {
        if let Some(name) = channel {
            let tracks: Vec<_> = self
                .document
                .animation
                .tracks
                .values()
                .filter(|t| t.target.label(&self.document) == name)
                .map(|t| t.id)
                .collect();
            ensure!(
                tracks.len() == 1,
                "--timeline-channel needs one exact channel label"
            );
            self.activate_timeline_track(tracks[0]);
            if let Some(key) = self.document.animation.tracks[&tracks[0]].keys.first() {
                self.selected_keys = BTreeSet::from([key.id]);
                self.timeline_ui.graph_segment = Some((tracks[0], key.id));
            }
        }
        if let Some(view) = view {
            match view {
                "keys" => self.show_graph = false,
                "value" => {
                    self.show_graph = true;
                    self.timeline_ui.graph_mode = GraphMode::Value;
                }
                "easing" => {
                    self.show_graph = true;
                    self.timeline_ui.graph_mode = GraphMode::Easing;
                }
                _ => anyhow::bail!("--timeline-view needs keys, value, or easing"),
            }
        }
        Ok(())
    }
    pub(super) fn timeline_groups(&self) -> Vec<Group> {
        let global = self.workspace.selected_tracks
            && self.selected.is_none()
            && self.selected_bone.is_none();
        let mut groups = timeline::groups(
            &self.document,
            &self.timeline_ui.search,
            self.workspace.selected_tracks && !global,
            self.selected,
            self.selected_bone,
            self.rig_tab,
        );
        if global {
            let key = self
                .active_track
                .and_then(|id| self.document.animation.tracks.get(&id))
                .map(|t| timeline::group_key(&t.target));
            groups.retain(|g| Some(g.key) == key);
        }
        groups
    }
    pub(super) fn timeline_view(&self) -> View {
        self.timeline_ui
            .view
            .unwrap_or_else(|| View::shot(&self.document.animation.shot))
    }
    pub(super) fn clear_timeline_gestures(&mut self) {
        self.art.character.clip_drag = None;
        self.key_drag = None;
        self.timeline_ui.marquee = None;
        self.timeline_ui.value_drag = None;
        self.timeline_ui.ease_drag = None;
    }
    pub(super) fn cancel_timeline_gesture(&mut self) {
        if self.key_drag.is_some()
            || self.timeline_ui.marquee.is_some()
            || self.timeline_ui.value_drag.is_some()
        {
            self.selected_keys = self.timeline_ui.before_selection.clone();
        }
        self.clear_timeline_gestures();
    }
    pub(super) fn activate_timeline_track(&mut self, id: Id) {
        if self.active_track != Some(id) {
            self.timeline_ui.graph_segment = None;
            self.graph_component = 0;
            self.clear_timeline_gestures();
        }
        self.active_track = Some(id);
        if let Some(track) = self.document.animation.tracks.get(&id) {
            match track.target {
                Channel::BoneAngle(bone) => {
                    self.selected_bone = Some(bone);
                    self.rig_tab = true;
                }
                _ => {
                    if let Some(node) = timeline::owner(&self.document, &track.target) {
                        self.selected = Some(node);
                        self.rig_tab = false;
                    } else {
                        self.selected = None;
                        self.selected_bone = None;
                        self.rig_tab = false;
                    }
                }
            }
        }
    }
    pub(super) fn insert_timeline_key(&mut self, id: Id) {
        let Some(track) = self.document.animation.tracks.get(&id).cloned() else {
            return;
        };
        if let Some(problem) = timeline::track_problem(&self.document, &track) {
            self.message = problem;
            return;
        }
        let Some(value) = track.sample(FrameTime::frame(self.frame as u32)) else {
            return;
        };
        self.history.commit();
        self.edit(
            "Insert channel key",
            Edit::SetAnimationKey {
                target: track.target.clone(),
                frame: self.frame as u32,
                value,
                interpolation: self.key_interpolation,
            },
        );
        if let Some(key) = self
            .document
            .animation
            .track(&track.target)
            .and_then(|t| t.keys.iter().find(|k| k.frame == self.frame as u32))
        {
            self.selected_keys = BTreeSet::from([key.id]);
            self.timeline_ui.graph_segment = Some((id, key.id));
        }
        self.activate_timeline_track(id);
    }
    pub(super) fn visible_key_ids(&self) -> BTreeSet<Id> {
        let view = self.timeline_view();
        self.timeline_groups()
            .iter()
            .flat_map(|g| &g.tracks)
            .filter_map(|id| self.document.animation.tracks.get(id))
            .flat_map(|t| &t.keys)
            .filter(|k| k.frame as f64 >= view.start && k.frame as f64 <= view.end)
            .map(|k| k.id)
            .collect()
    }
    pub(super) fn timeline_shortcuts(&mut self, ctx: &egui::Context) -> bool {
        if !self.timeline_ui.focused || ctx.text_edit_focused() {
            return false;
        }
        let (command, alt, shift, a, left, right, delete, escape) = ctx.input(|i| {
            (
                i.modifiers.command,
                i.modifiers.alt,
                i.modifiers.shift,
                i.key_pressed(egui::Key::A),
                i.key_pressed(egui::Key::ArrowLeft),
                i.key_pressed(egui::Key::ArrowRight),
                i.key_pressed(egui::Key::Delete) || i.key_pressed(egui::Key::Backspace),
                i.key_pressed(egui::Key::Escape),
            )
        });
        if command && a {
            self.selected_keys = self.visible_key_ids();
            return true;
        }
        if escape {
            let gesture = self.key_drag.is_some()
                || self.timeline_ui.marquee.is_some()
                || self.timeline_ui.value_drag.is_some()
                || self.timeline_ui.ease_drag.is_some();
            if gesture {
                self.cancel_timeline_gesture();
            } else {
                if let Err(error) = self.history.cancel(&mut self.document) {
                    self.message = format!("{error:#}");
                }
                self.refresh_pose();
                self.selected_keys.clear();
            }
            return true;
        }
        if delete {
            if !self.selected_keys.is_empty() {
                self.change_keys(KeyOperation::Delete);
            }
            return true;
        }
        if alt && (left || right) && !self.selected_keys.is_empty() {
            let step = self.key_snap as i64 * if shift { 10 } else { 1 };
            self.change_keys(KeyOperation::Move(if left { -step } else { step }));
            return true;
        }
        false
    }
    pub(super) fn timeline_actions(&mut self, ui: &mut egui::Ui) {
        ui.horizontal_wrapped(|ui| {
            let previous = (
                self.workspace.selected_tracks,
                self.timeline_ui.search.clone(),
            );
            ui.selectable_value(&mut self.workspace.selected_tracks, false, "All channels");
            ui.selectable_value(&mut self.workspace.selected_tracks, true, "Selected object");
            ui.add(
                egui::TextEdit::singleline(&mut self.timeline_ui.search)
                    .hint_text("Find a channel…")
                    .desired_width(145.),
            );
            if previous
                != (
                    self.workspace.selected_tracks,
                    self.timeline_ui.search.clone(),
                )
            {
                self.cancel_timeline_gesture();
                let tracks: BTreeSet<_> = self
                    .timeline_groups()
                    .iter()
                    .flat_map(|g| g.tracks.iter().copied())
                    .collect();
                self.selected_keys.retain(|id| {
                    self.document
                        .animation
                        .tracks
                        .values()
                        .any(|t| tracks.contains(&t.id) && t.keys.iter().any(|k| k.id == *id))
                });
            }
            let selected: Vec<_> = self
                .document
                .animation
                .tracks
                .values()
                .flat_map(|t| {
                    t.keys
                        .iter()
                        .filter(|k| self.selected_keys.contains(&k.id))
                        .map(move |k| (&t.target, k.interpolation))
                })
                .collect();
            let discrete = selected.iter().any(|(c, _)| c.is_discrete());
            let common = selected
                .first()
                .map(|(_, i)| *i)
                .filter(|i| selected.iter().all(|(_, v)| v == i));
            let mut chosen = None;
            egui::ComboBox::from_id_salt("timeline-easing")
                .selected_text(if selected.is_empty() {
                    self.key_interpolation.label()
                } else {
                    common.map_or("Mixed", |i| i.label())
                })
                .width(75.)
                .show_ui(ui, |ui| {
                    for value in [
                        Interpolation::Step,
                        Interpolation::Linear,
                        Interpolation::Smooth,
                        Interpolation::Bezier(CurveEase::default()),
                    ] {
                        if ui
                            .add_enabled(
                                !discrete || value == Interpolation::Step,
                                egui::Button::new(value.label()).selected(common == Some(value)),
                            )
                            .clicked()
                        {
                            chosen = Some(value);
                        }
                    }
                    if discrete {
                        ui.label(
                            RichText::new("Discrete channels require Step.")
                                .small()
                                .color(MUTED),
                        );
                    }
                });
            if let Some(value) = chosen {
                self.key_interpolation = value;
                if !self.selected_keys.is_empty() {
                    self.change_keys(KeyOperation::Interpolation(value));
                }
            }
            ui.add(
                egui::DragValue::new(&mut self.key_snap)
                    .range(1..=120)
                    .prefix("Snap ")
                    .suffix(" f"),
            )
            .on_hover_text("Frame delta snapping preserves the spacing between selected keys.");
            ui.menu_button("Key actions", |ui| {
                ui.label(RichText::new("Click a key; Shift/Cmd toggles selection. Drag empty space for a selection box. Alt-drag duplicates. Escape cancels a gesture.").small().color(MUTED));
                ui.separator();
                if ui.button("Select visible keys · Cmd+A").clicked() {
                    self.selected_keys = self.visible_key_ids();
                    ui.close();
                }
                if ui.button("Clear selection · Esc").clicked() {
                    self.selected_keys.clear();
                    ui.close();
                }
                ui.separator();
                ui.add(
                    egui::DragValue::new(&mut self.key_offset)
                        .prefix("Offset ")
                        .suffix(" f"),
                );
                for (name, operation) in [
                    ("Move by offset", KeyOperation::Move(self.key_offset)),
                    (
                        "Duplicate by offset",
                        KeyOperation::Duplicate(self.key_offset),
                    ),
                    ("Delete selected keys", KeyOperation::Delete),
                ] {
                    if ui
                        .add_enabled(!self.selected_keys.is_empty(), egui::Button::new(name))
                        .clicked()
                    {
                        self.change_keys(operation);
                        ui.close();
                    }
                }
                if ui.button("Expand all channel groups").clicked() {
                    self.timeline_ui.collapsed.clear();
                    ui.close();
                }
                if ui.button("Collapse all channel groups").clicked() {
                    self.timeline_ui.collapsed =
                        self.timeline_groups().iter().map(|g| g.key).collect();
                    ui.close();
                }
            });
            let visible = self.visible_key_ids();
            let outside = self.selected_keys.difference(&visible).count();
            ui.label(
                RichText::new(format!(
                    "{} selected{}",
                    self.selected_keys.len(),
                    if outside > 0 {
                        format!(" · {outside} outside view")
                    } else {
                        String::new()
                    }
                ))
                .small()
                .color(if outside > 0 { design::AMBER } else { MUTED }),
            );
        });
        ui.horizontal_wrapped(|ui| {
            if ui.button("Fit shot").clicked() {
                self.cancel_timeline_gesture();
                self.timeline_ui.view = None;
            }
            if ui.button("Fit keys").clicked() {
                let ids: Vec<_> = self
                    .timeline_groups()
                    .iter()
                    .flat_map(|g| g.tracks.iter().copied())
                    .collect();
                self.timeline_ui.view = Some(View::fit(
                    ids.iter().flat_map(|id| {
                        self.document.animation.tracks[id]
                            .keys
                            .iter()
                            .map(|k| k.frame as f64)
                    }),
                    self.timeline_view(),
                ));
                self.cancel_timeline_gesture();
            }
            if ui
                .add_enabled(
                    !self.selected_keys.is_empty(),
                    egui::Button::new("Fit selection"),
                )
                .clicked()
            {
                self.timeline_ui.view = Some(View::fit(
                    self.document
                        .animation
                        .tracks
                        .values()
                        .flat_map(|t| &t.keys)
                        .filter(|k| self.selected_keys.contains(&k.id))
                        .map(|k| k.frame as f64),
                    self.timeline_view(),
                ));
                self.cancel_timeline_gesture();
            }
            for (label, factor) in [("−", 2.), ("+", 0.5)] {
                if ui
                    .button(label)
                    .on_hover_text(if factor > 1. {
                        "Zoom out in time"
                    } else {
                        "Zoom in around the current frame"
                    })
                    .clicked()
                {
                    self.timeline_ui.view = Some(self.timeline_view().zoom(factor, self.frame));
                    self.cancel_timeline_gesture();
                }
            }
            let view = self.timeline_view();
            for (label, delta) in [("Earlier", -0.7), ("Later", 0.7)] {
                if ui.button(label).clicked() {
                    self.timeline_ui.view = Some(view.pan(delta * view.span()));
                    self.cancel_timeline_gesture();
                }
            }
            ui.label(
                RichText::new(format!("View {:.0}–{:.0}", view.start, view.end))
                    .small()
                    .color(MUTED),
            );
            if let Some(drag) = self.key_drag {
                ui.label(
                    RichText::new(format!(
                        "{} {:+} f · Esc cancels",
                        if drag.duplicate { "Duplicate" } else { "Move" },
                        drag.delta
                    ))
                    .small()
                    .color(design::AMBER),
                );
            }
        });
        ui.separator();
    }
    pub(super) fn timeline_ruler(&mut self, ui: &mut egui::Ui, label_width: f32) {
        let view = self.timeline_view();
        let (rect, response) = ui.allocate_exact_size(
            Vec2::new(ui.available_width(), 23.),
            Sense::click_and_drag(),
        );
        let plot = Rect::from_min_max(
            Pos2::new(rect.left() + label_width, rect.top()),
            Pos2::new(rect.right() - 10., rect.bottom()),
        );
        let p = ui.painter_at(rect);
        p.text(
            rect.left_center() + Vec2::new(5., 0.),
            egui::Align2::LEFT_CENTER,
            "CHANNELS / KEYS",
            FontId::monospace(10.),
            MUTED,
        );
        let step = view.tick_step(plot.width()).max(1);
        let first = (view.start.ceil() as u32).div_ceil(step) * step;
        for f in (first..=view.end.floor() as u32).step_by(step as usize) {
            let x = plot.left() + ((f as f64 - view.start) / view.span()) as f32 * plot.width();
            p.text(
                Pos2::new(x, rect.center().y),
                egui::Align2::CENTER_CENTER,
                f.to_string(),
                FontId::monospace(10.),
                MUTED,
            );
        }
        if self.frame >= view.start && self.frame <= view.end {
            let x = plot.left() + ((self.frame - view.start) / view.span()) as f32 * plot.width();
            p.line_segment(
                [Pos2::new(x, rect.top()), Pos2::new(x, rect.bottom())],
                Stroke::new(1.5, ACCENT),
            );
        }
        if (response.clicked() || response.dragged())
            && let Some(pos) = response.interact_pointer_pos()
            && pos.x >= plot.left()
        {
            self.seek(
                (view.start
                    + ((pos.x - plot.left()) / plot.width()).clamp(0., 1.) as f64 * view.span())
                .round() as u32,
            );
        }
    }
    pub(super) fn timeline_channel_button(&mut self, ui: &mut egui::Ui, rect: Rect, id: Id) {
        let Some(track) = self.document.animation.tracks.get(&id).cloned() else {
            return;
        };
        let insert = Rect::from_min_max(Pos2::new(rect.right() - 25., rect.top()), rect.max);
        let label = Rect::from_min_max(rect.min, Pos2::new(insert.left() - 2., rect.bottom()));
        if ui
            .put(
                label,
                egui::Button::new(timeline::short_label(&track.target))
                    .selected(self.active_track == Some(id))
                    .truncate(),
            )
            .on_hover_text(format!(
                "{} · {} keys\nClick to inspect this channel",
                track.target.label(&self.document),
                track.keys.len()
            ))
            .clicked()
        {
            self.history.commit();
            self.activate_timeline_track(id);
            self.timeline_ui.focused = true;
        }
        let problem = timeline::track_problem(&self.document, &track);
        let r = ui
            .add_enabled_ui(problem.is_none(), |ui| {
                ui.put(insert, egui::Button::new("+"))
            })
            .inner;
        if r.on_hover_text(problem.unwrap_or_else(|| {
            format!(
                "Insert {} key at frame {}",
                timeline::short_label(&track.target),
                self.frame as u32
            )
        }))
        .clicked()
        {
            self.insert_timeline_key(id);
        }
    }
    pub(super) fn grouped_keyframes(&mut self, ui: &mut egui::Ui) {
        let groups = self.timeline_groups();
        let view = self.timeline_view();
        let width = ui.available_width();
        let label_width = (width * 0.22).clamp(205., 270.);
        self.timeline_ruler(ui, label_width);
        if groups.is_empty() {
            design::hint(
                ui,
                if self.document.animation.tracks.is_empty() {
                    if self.document.media.cues.is_empty() {
                        "No animation channels yet. In Animate, pose a bone and use Key pose, or add a layer channel in Properties."
                    } else {
                        "Mouth cues animate this shot. Review and edit them in Animate / Audio / Lip sync."
                    }
                } else {
                    "No channels match this view. Clear the search or choose All channels."
                },
            );
            return;
        }
        egui::ScrollArea::vertical()
            .id_salt("grouped-timeline-scroll")
            .auto_shrink([false, false])
            .show(ui, |ui| {
                let mut rows = Vec::new();
                for (index, g) in groups.iter().enumerate() {
                    rows.push((Some(index), None));
                    if !self.timeline_ui.collapsed.contains(&g.key) {
                        rows.extend(g.tracks.iter().map(|id| (None, Some(*id))));
                    }
                }
                let (content, _) = ui
                    .allocate_exact_size(Vec2::new(width, rows.len() as f32 * 25.), Sense::hover());
                let left = content.left() + label_width;
                let right = content.right() - 10.;
                let span = (right - left).max(1.);
                let x = |frame: f64| left + ((frame - view.start) / view.span()) as f32 * span;
                let clip = ui.clip_rect();
                let mut hits = Vec::new();
                for (index, (group_id, track_id)) in rows.iter().enumerate() {
                    let rect = Rect::from_min_size(
                        Pos2::new(content.left(), content.top() + index as f32 * 25.),
                        Vec2::new(width, 25.),
                    );
                    if !rect.intersects(clip) {
                        continue;
                    }
                    let p = ui.painter_at(rect);
                    let mut ids = Vec::new();
                    if let Some(index) = group_id {
                        let g = &groups[*index];
                        let collapsed = self.timeline_ui.collapsed.contains(&g.key);
                        p.rect_filled(rect, 0., design::RAISED);
                        let r = Rect::from_min_max(rect.min, Pos2::new(left - 5., rect.bottom()));
                        if ui
                            .put(
                                r,
                                egui::Button::new(format!(
                                    "{}  {} · {}",
                                    if collapsed { "+" } else { "−" },
                                    g.name,
                                    g.kind
                                ))
                                .truncate(),
                            )
                            .on_hover_text(format!(
                                "{}\n{} channels · click to {}",
                                g.path,
                                g.tracks.len(),
                                if collapsed { "expand" } else { "collapse" }
                            ))
                            .clicked()
                        {
                            self.cancel_timeline_gesture();
                            if collapsed {
                                self.timeline_ui.collapsed.remove(&g.key);
                            } else {
                                self.timeline_ui.collapsed.insert(g.key);
                            }
                        }
                        ids.extend(g.tracks.iter().copied());
                    } else if let Some(id) = track_id {
                        if self.active_track == Some(*id) {
                            p.rect_filled(rect, 0., Color32::from_rgb(31, 49, 48));
                        }
                        self.timeline_channel_button(
                            ui,
                            Rect::from_min_max(
                                rect.min + Vec2::new(16., 1.),
                                Pos2::new(left - 5., rect.bottom() - 1.),
                            ),
                            *id,
                        );
                        ids.push(*id);
                    }
                    let plot = Rect::from_min_max(
                        Pos2::new(left, rect.top()),
                        Pos2::new(right, rect.bottom()),
                    );
                    let p = p.with_clip_rect(plot.expand2(Vec2::new(5., 0.)));
                    p.line_segment(
                        [plot.left_center(), plot.right_center()],
                        Stroke::new(1., design::BORDER),
                    );
                    for id in ids {
                        for key in &self.document.animation.tracks[&id].keys {
                            if (key.frame as f64) < view.start || (key.frame as f64) > view.end {
                                continue;
                            }
                            let pos = Pos2::new(x(key.frame as f64), rect.center().y);
                            hits.push(KeyHit {
                                id: key.id,
                                track: id,
                                frame: key.frame,
                                position: pos,
                            });
                            let selected = self.selected_keys.contains(&key.id);
                            let ghost = if selected {
                                self.key_drag.map_or(0, |d| d.delta)
                            } else {
                                0
                            };
                            let pos =
                                Pos2::new(x(key.frame as f64 + ghost as f64), rect.center().y);
                            let color = if selected {
                                design::AMBER
                            } else if group_id.is_some() {
                                MUTED.gamma_multiply(0.55)
                            } else {
                                ACCENT
                            };
                            if key.interpolation == Interpolation::Step {
                                p.rect_filled(
                                    Rect::from_center_size(pos, Vec2::splat(7.)),
                                    0.,
                                    color,
                                );
                            } else {
                                p.add(egui::Shape::convex_polygon(
                                    vec![
                                        pos + Vec2::new(0., -4.),
                                        pos + Vec2::new(4., 0.),
                                        pos + Vec2::new(0., 4.),
                                        pos + Vec2::new(-4., 0.),
                                    ],
                                    color,
                                    Stroke::NONE,
                                ));
                            }
                        }
                    }
                    if self.frame >= view.start && self.frame <= view.end {
                        p.line_segment(
                            [
                                Pos2::new(x(self.frame), rect.top()),
                                Pos2::new(x(self.frame), rect.bottom()),
                            ],
                            Stroke::new(1., Color32::WHITE.gamma_multiply(0.6)),
                        );
                    }
                }
                let plot = Rect::from_min_max(
                    Pos2::new(left, content.top()),
                    Pos2::new(right, content.bottom()),
                );
                let response = ui.interact(
                    plot,
                    ui.scope_id().with("timeline-key-field"),
                    Sense::click_and_drag(),
                );
                self.timeline_key_input(ui, &response, &hits, plot, view);
                if let Some(b) = &self.timeline_ui.marquee {
                    let r = Rect::from_two_pos(b.start, b.end).intersect(plot);
                    ui.painter().rect_filled(r, 0., ACCENT.gamma_multiply(0.12));
                    ui.painter().rect_stroke(
                        r,
                        0.,
                        Stroke::new(1., ACCENT),
                        egui::StrokeKind::Inside,
                    );
                }
                response.context_menu(|ui| {
                    if let Some(id) = self.active_track
                        && ui.button("Insert key in active channel").clicked()
                    {
                        self.insert_timeline_key(id);
                        ui.close();
                    }
                    if let Some(track) = self
                        .active_track
                        .and_then(|id| self.document.animation.tracks.get(&id))
                    {
                        let keys = track.keys.iter().map(|k| k.id).collect();
                        if ui.button("Select active channel keys").clicked() {
                            self.selected_keys = keys;
                            ui.close();
                        }
                    }
                    if ui.button("Select visible keys").clicked() {
                        self.selected_keys = self.visible_key_ids();
                        ui.close();
                    }
                    if ui
                        .add_enabled(
                            !self.selected_keys.is_empty(),
                            egui::Button::new("Delete selected keys"),
                        )
                        .clicked()
                    {
                        self.change_keys(KeyOperation::Delete);
                        ui.close();
                    }
                });
            });
    }
    pub(super) fn timeline_key_input(
        &mut self,
        ui: &egui::Ui,
        response: &egui::Response,
        hits: &[KeyHit],
        plot: Rect,
        view: View,
    ) {
        let hit = |pos: Pos2| -> Vec<KeyHit> {
            let nearest = hits
                .iter()
                .filter(|h| h.position.distance(pos) < 9.)
                .min_by(|a, b| {
                    a.position
                        .distance(pos)
                        .total_cmp(&b.position.distance(pos))
                });
            nearest.map_or_else(Vec::new, |h| {
                hits.iter()
                    .filter(|v| v.frame == h.frame && v.position.distance(h.position) < 1.)
                    .copied()
                    .collect()
            })
        };
        if response.clicked() || response.secondary_clicked() {
            self.timeline_ui.focused = true;
            if let Some(pos) = response.interact_pointer_pos() {
                let keys = hit(pos);
                let modifiers = ui.input(|i| i.modifiers);
                if keys.is_empty() {
                    if !modifiers.shift && !modifiers.command {
                        self.selected_keys.clear();
                    }
                    self.seek(
                        (view.start
                            + ((pos.x - plot.left()) / plot.width()).clamp(0., 1.) as f64
                                * view.span())
                        .round() as u32,
                    );
                } else {
                    self.activate_timeline_track(keys[0].track);
                    if !(modifiers.shift
                        || modifiers.command
                        || (response.secondary_clicked()
                            && keys.iter().all(|k| self.selected_keys.contains(&k.id))))
                    {
                        self.selected_keys.clear();
                    }
                    for key in keys {
                        if (modifiers.shift || modifiers.command)
                            && self.selected_keys.contains(&key.id)
                        {
                            self.selected_keys.remove(&key.id);
                        } else {
                            self.selected_keys.insert(key.id);
                        }
                        self.timeline_ui.graph_segment = Some((key.track, key.id));
                    }
                }
            }
        }
        if response.drag_started()
            && let Some(start) = ui.input(|i| i.pointer.press_origin())
        {
            self.timeline_ui.focused = true;
            self.timeline_ui.before_selection = self.selected_keys.clone();
            self.playing = false;
            self.play_clock = None;
            let keys = hit(start);
            let modifiers = ui.input(|i| i.modifiers);
            if let Some(key) = keys.first() {
                self.activate_timeline_track(key.track);
                if !keys.iter().all(|k| self.selected_keys.contains(&k.id)) {
                    if !modifiers.shift && !modifiers.command {
                        self.selected_keys.clear();
                    }
                    self.selected_keys.extend(keys.iter().map(|k| k.id));
                }
                self.key_drag = Some(KeyDrag {
                    origin: start.x,
                    delta: 0,
                    duplicate: modifiers.alt,
                });
            } else {
                self.timeline_ui.marquee = Some(Marquee {
                    start,
                    end: start,
                    initial: self.selected_keys.clone(),
                    add: modifiers.shift,
                    toggle: modifiers.command,
                });
            }
        }
        if response.dragged()
            && let Some(pos) = response.interact_pointer_pos()
        {
            if let Some(drag) = &mut self.key_drag {
                drag.delta =
                    timeline::snapped_delta(pos.x - drag.origin, plot.width(), view, self.key_snap);
            }
            if let Some(b) = &mut self.timeline_ui.marquee {
                b.end = pos;
                let rect = Rect::from_two_pos(b.start, b.end);
                let ids: BTreeSet<_> = hits
                    .iter()
                    .filter(|k| rect.contains(k.position))
                    .map(|k| k.id)
                    .collect();
                self.selected_keys = if b.toggle {
                    b.initial.symmetric_difference(&ids).copied().collect()
                } else if b.add {
                    b.initial.union(&ids).copied().collect()
                } else {
                    ids
                };
            }
        }
        if response.drag_stopped() {
            if let Some(drag) = self.key_drag.take()
                && drag.delta != 0
            {
                self.change_keys(if drag.duplicate {
                    KeyOperation::Duplicate(drag.delta)
                } else {
                    KeyOperation::Move(drag.delta)
                });
            }
            self.timeline_ui.marquee = None;
        }
    }
}
