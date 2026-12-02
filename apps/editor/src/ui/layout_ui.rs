//! Stable dock containers and presentation-only layout commands.
use super::*;
use panels::{DockSlot, Layout, LayoutPreset, PanelId, Placement, SavedLayout};
#[derive(Clone, Copy)]
struct PanelDrag(PanelId);
const HEADER: f32 = 30.;
const MIN_CANVAS_HEIGHT: f32 = 220.;
const MIN_CANVAS_WIDTH: f32 = 360.;
impl Lab {
    pub(super) fn capture_layout(&self, ctx: &egui::Context) -> serde_json::Value {
        let rect = |r: Rect| [r.min.x, r.min.y, r.width(), r.height()];
        serde_json::json!({"viewport":rect(ctx.content_rect()),"context":self.desktop.context_rect.map(rect),"canvas":self.desktop.canvas.map(rect),
            "groups":self.desktop.dock_rects.iter().map(|(slot,r)|(format!("{slot:?}"),serde_json::json!({"rect":rect(*r),"active":self.workspace.prefs.desktop.selected(*slot).map(|p|p.label())}))).collect::<std::collections::BTreeMap<_,_>>(),
            "floating":self.desktop.floating_rects.iter().filter(|(p,_)|self.workspace.prefs.desktop.state(**p).placement==Placement::Floating).map(|(p,r)|(format!("{p:?}"),rect(*r))).collect::<std::collections::BTreeMap<_,_>>()})
    }
    pub(super) fn canvas_stage(&mut self, area: Rect) -> (Rect, f32) {
        let fit = ((area.width() - 65.) / self.document.width as f32)
            .min((area.height() - 50.) / self.document.height as f32)
            .max(0.05);
        let fit = if self.desktop.enabled {
            if self.desktop.fit_scale.is_none() {
                self.desktop.fit_frames = 0;
            }
            if self.desktop.fit_frames < 3 {
                self.desktop.fit_scale = Some(fit);
                self.desktop.fit_frames += 1;
            }
            self.desktop.fit_scale.unwrap_or(fit)
        } else {
            fit
        };
        let scale = fit * self.zoom;
        (
            Rect::from_center_size(
                area.center() + self.pan,
                Vec2::new(self.document.width as f32, self.document.height as f32) * scale,
            ),
            scale,
        )
    }
    pub(super) fn cancel_dock_drag(&mut self, ctx: &egui::Context) -> bool {
        if egui::DragAndDrop::payload::<PanelDrag>(ctx).is_some()
            && ctx.input(|i| i.key_pressed(egui::Key::Escape))
        {
            egui::DragAndDrop::clear_payload(ctx);
            return true;
        }
        false
    }
    fn persist_layout(&mut self) {
        if self.workspace.persist
            && let Err(e) = self.workspace.prefs.save()
        {
            self.message = format!("Workspace preferences: {e:#}");
        }
    }
    pub(super) fn layout_menu(&mut self, ui: &mut egui::Ui) {
        ui.menu_button("Workspace layouts", |ui| {
            ui.label("Layouts change panels, preserving the project and editing mode.");
            for preset in LayoutPreset::ALL {
                if ui
                    .selectable_label(
                        self.workspace.prefs.desktop.preset == Some(preset),
                        preset.label(),
                    )
                    .clicked()
                {
                    self.apply_layout_preset(preset);
                    ui.close();
                }
            }
            let saved = self.workspace.prefs.saved_layouts.clone();
            if !saved.is_empty() {
                ui.separator();
                ui.strong("Saved layouts");
            }
            for (name, state) in saved {
                ui.horizontal(|ui| {
                    if ui.button(&name).clicked() {
                        self.workspace.prefs.desktop = state.layout;
                        self.workspace.prefs.timeline_height = state.timeline_height;
                        self.workspace.layout_epoch += 1;
                        self.persist_layout();
                        ui.close();
                    }
                    if ui
                        .small_button("×")
                        .on_hover_text("Delete saved layout")
                        .clicked()
                    {
                        self.workspace.prefs.saved_layouts.remove(&name);
                        self.persist_layout();
                    }
                });
            }
            ui.separator();
            if ui.button("Save Current Layout…").clicked() {
                self.desktop.save_layout = true;
                self.desktop.layout_name.clear();
                ui.close();
            }
        });
    }
    pub(super) fn apply_layout_preset(&mut self, preset: LayoutPreset) {
        self.workspace.prefs.desktop = Layout::for_preset(preset);
        self.workspace.prefs.timeline_height = preset.timeline_height();
        self.workspace.layout_epoch += 1;
        self.timeline_ui.focused = false;
        self.layers_ui.focused = false;
        self.art.sheet.focused = false;
        self.message = format!("{} layout · project and view preserved", preset.label());
        self.persist_layout();
    }
    fn placement_menu(&mut self, ui: &mut egui::Ui, id: PanelId) {
        if id != PanelId::Tools {
            for slot in DockSlot::ALL {
                if ui.button(format!("Dock · {}", slot.label())).clicked() {
                    self.workspace.prefs.desktop.dock(id, slot);
                    ui.close();
                }
            }
        } else if ui.button("Dock tool palette").clicked() {
            self.workspace.prefs.desktop.place(id, Placement::Docked);
            ui.close();
        }
        if ui.button("Float").clicked() {
            self.workspace.prefs.desktop.place(id, Placement::Floating);
            self.desktop.floating_epoch += 1;
            ui.close();
        }
        if ui.button("Hide").clicked() {
            self.workspace.prefs.desktop.place(id, Placement::Hidden);
            ui.close();
        }
    }
    fn dock_group(&mut self, ui: &mut egui::Ui, slot: DockSlot) {
        let tabs = self.workspace.prefs.desktop.tabs(slot);
        let Some(active) = self.workspace.prefs.desktop.selected(slot) else {
            return;
        };
        let area = ui.available_rect_before_wrap();
        self.desktop.dock_rects.insert(slot, area);
        let collapsed = self.workspace.prefs.desktop.collapsed.contains(&slot);
        ui.horizontal(|ui|{
            let r=ui.add_sized([20.,24.],egui::Button::new(""));
            design::paint_icon(ui.painter(),r.rect.shrink(4.),if collapsed{design::Icon::Next}else{design::Icon::Down},MUTED);
            if r.on_hover_text("Collapse or expand this dock group").clicked(){if collapsed{self.workspace.prefs.desktop.collapsed.remove(&slot);}else{self.workspace.prefs.desktop.collapsed.insert(slot);}self.workspace.prefs.desktop.preset=None;}
            let tab_width=(ui.available_width()-70.).max(50.);
            ui.allocate_ui_with_layout(Vec2::new(tab_width,24.),egui::Layout::left_to_right(egui::Align::Center),|ui|{
                egui::ScrollArea::horizontal().id_salt(("dock-tabs",slot)).max_height(26.).auto_shrink([false,false]).show(ui,|ui|{
                    ui.horizontal(|ui|for id in tabs{
                        let r=ui.add(egui::Button::selectable(id==active,id.tab_label()).sense(Sense::click_and_drag())).on_hover_text(format!("{} · drag to dock or reorder; right-click for placement",id.label()));
                        self.desktop.tab_rects.insert(id,r.rect);
                        if r.clicked(){self.workspace.prefs.desktop.select(id);self.focus_layout_panel(id);}
                        r.dnd_set_drag_payload(PanelDrag(id));
                        if let Some(payload)=r.dnd_release_payload::<PanelDrag>(){self.workspace.prefs.desktop.before(payload.0,id);}
                        r.context_menu(|ui|self.placement_menu(ui,id));
                    });
                });
            });
            ui.menu_button("Panel",|ui|self.placement_menu(ui,active));
            if ui.small_button("×").on_hover_text("Hide active panel · Window menu restores it").clicked(){self.workspace.prefs.desktop.place(active,Placement::Hidden);}
        });
        ui.separator();
        if !collapsed && let Some(active) = self.workspace.prefs.desktop.selected(slot) {
            self.desktop_panel_content(ui, active);
            self.desktop_panel_focus(ui, area, active);
        }
        if egui::DragAndDrop::payload::<PanelDrag>(ui.ctx()).is_some() {
            let hover = ui.input(|i| i.pointer.interact_pos().is_some_and(|p| area.contains(p)));
            if hover {
                ui.painter().rect_stroke(
                    area.shrink(2.),
                    4.,
                    Stroke::new(2., ACCENT),
                    egui::StrokeKind::Inside,
                );
            }
            if hover
                && ui.input(|i| i.pointer.any_released())
                && let Some(drag) = egui::DragAndDrop::take_payload::<PanelDrag>(ui.ctx())
            {
                self.workspace.prefs.desktop.dock(drag.0, slot);
            }
        }
    }
    /// Own the requested size, instead of writing a content-driven/minimized size into preferences.
    fn layout_splitter(
        &mut self,
        ui: &mut egui::Ui,
        name: &'static str,
        rect: Rect,
        horizontal: bool,
    ) {
        self.desktop.splitters.insert(name, rect);
        let original_clip = ui.clip_rect();
        ui.set_clip_rect(original_clip.union(rect).intersect(ui.ctx().content_rect()));
        let r = ui.interact(
            rect,
            egui::Id::unique(("workspace-splitter", name)),
            Sense::click_and_drag(),
        );
        let drag = r.dragged() && egui::DragAndDrop::payload::<PanelDrag>(ui.ctx()).is_none();
        if drag {
            let delta = ui.input(|i| i.pointer.delta());
            match name {
                "right" => {
                    self.workspace.prefs.desktop.dock_width =
                        (self.workspace.prefs.desktop.dock_width - delta.x).clamp(240., 500.)
                }
                "upper" => {
                    self.workspace.prefs.desktop.style_height =
                        (self.workspace.prefs.desktop.style_height + delta.y).clamp(120., 600.)
                }
                "bottom" => {
                    self.workspace.prefs.timeline_height =
                        (self.workspace.prefs.timeline_height - delta.y).clamp(170., 480.)
                }
                _ => {}
            }
            self.workspace.prefs.desktop.preset = None;
        }
        if r.double_clicked() {
            match name {
                "right" => self.workspace.prefs.desktop.dock_width = 310.,
                "upper" => self.workspace.prefs.desktop.style_height = 260.,
                "bottom" => self.workspace.prefs.timeline_height = 220.,
                _ => {}
            }
        }
        if r.hovered() || drag {
            ui.ctx().set_cursor_icon(if horizontal {
                egui::CursorIcon::ResizeHorizontal
            } else {
                egui::CursorIcon::ResizeVertical
            });
        }
        let center = rect.center();
        let half = if horizontal {
            Vec2::new(0., 22.)
        } else {
            Vec2::new(22., 0.)
        };
        ui.painter().line_segment(
            [center - half, center + half],
            Stroke::new(
                if r.hovered() || drag { 3. } else { 2. },
                if r.hovered() || drag {
                    ACCENT
                } else {
                    design::BORDER
                },
            ),
        );
        r.on_hover_text("Drag to resize · double-click to reset this size");
        ui.set_clip_rect(original_clip);
    }
    pub(super) fn desktop_docks(&mut self, ui: &mut egui::Ui) {
        self.desktop.splitters.clear();
        self.desktop.dock_rects.clear();
        self.desktop.tab_rects.clear();
        let slot = DockSlot::Bottom;
        if self.workspace.prefs.desktop.selected(slot).is_some() {
            let max = (ui.available_height() - MIN_CANVAS_HEIGHT).clamp(170., 480.);
            let height = if self.workspace.prefs.desktop.collapsed.contains(&slot) {
                HEADER + 7.
            } else {
                self.workspace.prefs.timeline_height.min(max)
            };
            egui::Panel::bottom("w2-bottom")
                .exact_size(height)
                .resizable(false)
                .frame(egui::Frame::new().fill(design::PANEL).inner_margin(6))
                .show(ui, |ui| {
                    let rect = ui.max_rect();
                    self.dock_group(ui, slot);
                    ui.take_available_space();
                    if !self.workspace.prefs.desktop.collapsed.contains(&slot) {
                        self.layout_splitter(
                            ui,
                            "bottom",
                            Rect::from_min_max(
                                rect.min - Vec2::splat(5.),
                                Pos2::new(rect.max.x + 5., rect.min.y + 1.),
                            ),
                            false,
                        );
                    }
                });
        }
        if self.workspace.prefs.desktop.state(PanelId::Tools).placement == Placement::Docked {
            egui::Panel::left("desktop-tools")
                .exact_size(108.)
                .resizable(false)
                .frame(egui::Frame::new().fill(design::PANEL).inner_margin(4))
                .show(ui, |ui| {
                    if self.desktop_panel_header(ui, PanelId::Tools) {
                        self.desktop_tools(ui);
                    }
                    ui.take_available_space();
                });
        }
        let top = self
            .workspace
            .prefs
            .desktop
            .selected(DockSlot::Inspector)
            .is_some();
        let lower = self
            .workspace
            .prefs
            .desktop
            .selected(DockSlot::Hierarchy)
            .is_some();
        if top || lower {
            let width = self
                .workspace
                .prefs
                .desktop
                .dock_width
                .min((ui.available_width() - MIN_CANVAS_WIDTH).max(240.));
            let pane = egui::Panel::right("w2-right")
                .exact_size(width)
                .resizable(false)
                .frame(
                    egui::Frame::new()
                        .fill(design::PANEL)
                        .inner_margin(egui::Margin {
                            left: 14,
                            right: 6,
                            top: 6,
                            bottom: 6,
                        }),
                )
                .show(ui, |ui| {
                    if top && lower {
                        let bottom_min = if self
                            .workspace
                            .prefs
                            .desktop
                            .collapsed
                            .contains(&DockSlot::Hierarchy)
                        {
                            HEADER + 8.
                        } else {
                            120.
                        };
                        let max = (ui.available_height() - bottom_min - 6.).max(HEADER + 8.);
                        let height = if self
                            .workspace
                            .prefs
                            .desktop
                            .collapsed
                            .contains(&DockSlot::Inspector)
                        {
                            HEADER + 8.
                        } else {
                            self.workspace
                                .prefs
                                .desktop
                                .style_height
                                .clamp(120., max.max(120.))
                        };
                        egui::Panel::top("w2-upper")
                            .exact_size(height)
                            .resizable(false)
                            .frame(egui::Frame::new().inner_margin(3))
                            .show(ui, |ui| {
                                let r = ui.max_rect();
                                self.dock_group(ui, DockSlot::Inspector);
                                ui.take_available_space();
                                if !self
                                    .workspace
                                    .prefs
                                    .desktop
                                    .collapsed
                                    .contains(&DockSlot::Inspector)
                                {
                                    self.layout_splitter(
                                        ui,
                                        "upper",
                                        Rect::from_min_max(
                                            Pos2::new(r.min.x, r.max.y - 1.),
                                            r.max + Vec2::new(0., 5.),
                                        ),
                                        false,
                                    );
                                }
                            });
                        self.dock_group(ui, DockSlot::Hierarchy);
                    } else {
                        self.dock_group(
                            ui,
                            if top {
                                DockSlot::Inspector
                            } else {
                                DockSlot::Hierarchy
                            },
                        );
                    }
                    ui.take_available_space();
                });
            let r = pane.response.rect;
            self.layout_splitter(
                ui,
                "right",
                Rect::from_min_max(r.min, Pos2::new(r.min.x + 7., r.max.y)),
                true,
            );
        }
    }
    pub(super) fn desktop_floating(&mut self, ctx: &egui::Context) {
        let viewport = ctx.content_rect();
        if self.desktop.floating_viewport != Some(viewport.size()) {
            self.desktop.floating_viewport = Some(viewport.size());
            self.desktop.floating_epoch += 1;
            self.desktop.floating_gestures.clear();
        }
        for id in PanelId::ALL {
            let p = self.workspace.prefs.desktop.state(id).clone();
            if p.placement != Placement::Floating {
                continue;
            }
            let (pos, size) = panels::constrained_float(
                p.position,
                p.size,
                [viewport.width(), viewport.height()],
            );
            let old = self
                .desktop
                .floating_rects
                .get(&id)
                .copied()
                .unwrap_or(Rect::from_min_size(
                    Pos2::new(pos[0], pos[1]),
                    Vec2::from(size),
                ));
            if ctx.input(|i| i.pointer.any_pressed())
                && let Some(at) = ctx.input(|i| i.pointer.press_origin())
                && old.expand(5.).contains(at)
            {
                let edge = !old.shrink(7.).contains(at);
                if edge || at.y < old.top() + 30. {
                    self.desktop.floating_gestures.insert(id, edge);
                }
            }
            let mut open = true;
            let response = egui::Window::new(id.label())
                .id(egui::Id::unique((
                    "w2-float",
                    id,
                    self.workspace.layout_epoch,
                    self.desktop.floating_epoch,
                    p.collapsed,
                )))
                .open(&mut open)
                .current_pos(Pos2::new(pos[0], pos[1]))
                .default_size(size)
                .min_size([if id == PanelId::Tools { 108. } else { 240. }, 90.])
                .max_size([viewport.width() - 16., viewport.height() - 16.])
                .constrain_to(viewport.shrink(6.))
                .default_open(!p.collapsed)
                .show(ctx, |ui| {
                    ui.horizontal(|ui| {
                        if id == PanelId::Tools {
                            if ui.button("Dock tool palette").clicked() {
                                self.workspace.prefs.desktop.place(id, Placement::Docked);
                            }
                        } else {
                            let drag = ui.add(
                                egui::Button::new("Drag to dock").sense(Sense::click_and_drag()),
                            );
                            drag.dnd_set_drag_payload(PanelDrag(id));
                        }
                        ui.menu_button("Placement", |ui| self.placement_menu(ui, id));
                    });
                    ui.separator();
                    self.desktop_panel_content(ui, id);
                    ui.take_available_space();
                });
            if !open {
                self.workspace.prefs.desktop.place(id, Placement::Hidden);
            }
            if let Some(r) = response {
                let rect = r.response.rect;
                self.desktop.floating_rects.insert(id, rect);
                let s = self.workspace.prefs.desktop.panels.get_mut(&id).unwrap();
                s.collapsed = r.inner.is_none();
                if let Some(resizing) = self.desktop.floating_gestures.get(&id)
                    && ctx.input(|i| i.pointer.any_down())
                    && rect != old
                {
                    s.position = [rect.min.x, rect.min.y];
                    if *resizing && !s.collapsed {
                        s.size = [
                            rect.width().clamp(70., 5000.),
                            rect.height().clamp(70., 5000.),
                        ];
                    }
                }
                self.desktop_panel_focus_from_rect(ctx, rect, id);
            }
        }
        if ctx.input(|i| i.pointer.any_released()) {
            self.desktop.floating_gestures.clear();
        }
        if self.desktop.save_layout {
            egui::Window::new("Save workspace layout").collapsible(false).resizable(false).show(ctx,|ui|{
                ui.label("Name");ui.text_edit_singleline(&mut self.desktop.layout_name);ui.label("Saves panel placement and sizes. Project data and editing mode are preserved.");
                let name=self.desktop.layout_name.trim().to_string();let valid=!name.is_empty()&&name.len()<=80&&(self.workspace.prefs.saved_layouts.len()<16||self.workspace.prefs.saved_layouts.contains_key(&name));
                ui.horizontal(|ui|{if ui.add_enabled(valid,egui::Button::new("Save")).clicked(){self.workspace.prefs.saved_layouts.insert(name,SavedLayout{layout:self.workspace.prefs.desktop.clone(),timeline_height:self.workspace.prefs.timeline_height});self.desktop.save_layout=false;self.persist_layout();}
if ui.button("Cancel").clicked(){self.desktop.save_layout=false;}});
            });
        }
    }
    pub(super) fn focus_layout_panel(&mut self, id: PanelId) {
        self.timeline_ui.focused = id == PanelId::Timeline && !self.art.sheet.open;
        self.art.sheet.focused = id == PanelId::Timeline && self.art.sheet.open;
        self.layers_ui.focused = id == PanelId::Layers;
    }
    fn desktop_panel_focus_from_rect(&mut self, ctx: &egui::Context, rect: Rect, id: PanelId) {
        if ctx.input(|i| {
            i.pointer.any_pressed() && i.pointer.interact_pos().is_some_and(|p| rect.contains(p))
        }) {
            self.timeline_ui.focused = id == PanelId::Timeline && !self.art.sheet.open;
            self.art.sheet.focused = id == PanelId::Timeline && self.art.sheet.open;
            self.layers_ui.focused = id == PanelId::Layers;
        }
    }
    pub(super) fn desktop_drop_targets(&mut self, ctx: &egui::Context) {
        let Some(payload) = egui::DragAndDrop::payload::<PanelDrag>(ctx) else {
            return;
        };
        if ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
            egui::DragAndDrop::clear_payload(ctx);
            return;
        }
        let Some(canvas) = self.desktop.canvas else {
            return;
        };
        let targets = [
            (
                DockSlot::Inspector,
                Rect::from_min_size(
                    Pos2::new(canvas.right() - 152., canvas.top() + 20.),
                    Vec2::new(140., 60.),
                ),
            ),
            (
                DockSlot::Hierarchy,
                Rect::from_min_size(
                    Pos2::new(canvas.right() - 152., canvas.center().y),
                    Vec2::new(140., 60.),
                ),
            ),
            (
                DockSlot::Bottom,
                Rect::from_min_size(
                    Pos2::new(canvas.center().x - 75., canvas.bottom() - 76.),
                    Vec2::new(150., 60.),
                ),
            ),
        ];
        let painter = ctx.layer_painter(egui::LayerId::new(
            egui::Order::Foreground,
            egui::Id::unique("dock-targets"),
        ));
        for (slot, rect) in targets {
            let hovered = ctx.input(|i| i.pointer.interact_pos().is_some_and(|p| rect.contains(p)));
            painter.rect_filled(
                rect,
                6.,
                if hovered {
                    design::RAISED
                } else {
                    design::PANEL
                },
            );
            painter.rect_stroke(rect, 6., Stroke::new(2., ACCENT), egui::StrokeKind::Inside);
            painter.text(
                rect.center(),
                egui::Align2::CENTER_CENTER,
                format!("Dock {}", slot.label()),
                FontId::proportional(13.),
                ACCENT,
            );
            if hovered && ctx.input(|i| i.pointer.any_released()) {
                self.workspace.prefs.desktop.dock(payload.0, slot);
                egui::DragAndDrop::clear_payload(ctx);
                self.persist_layout();
            }
        }
    }
}
