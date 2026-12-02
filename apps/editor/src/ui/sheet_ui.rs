use super::*;

#[derive(Clone, Debug, PartialEq)]
pub(super) struct SheetRange {
    pub layers: Vec<Id>,
    pub start: u32,
    pub end: u32,
}
pub(super) enum SheetGesture {
    Select {
        anchor: (Id, u32),
        before: Option<SheetRange>,
    },
    Move {
        range: SheetRange,
        origin: u32,
        delta: i64,
        revision: u64,
    },
}
pub(super) struct SheetUi {
    pub open: bool,
    pub focused: bool,
    pub selection: Option<SheetRange>,
    pub anchor: Option<(Id, u32)>,
    pub clipboard: Option<ExposureClipboard>,
    pub gesture: Option<SheetGesture>,
    pub step: u32,
    pub overwrite: bool,
    pub independent: bool,
    pub move_to: u32,
    pub scroll_frame: Option<u32>,
    pub grid: Option<(Rect, Vec<Id>, u32)>,
}
impl Default for SheetUi {
    fn default() -> Self {
        Self {
            open: false,
            focused: false,
            selection: None,
            anchor: None,
            clipboard: None,
            gesture: None,
            step: 2,
            overwrite: false,
            independent: false,
            move_to: 0,
            scroll_frame: None,
            grid: None,
        }
    }
}
impl Lab {
    pub(super) fn pending_cell_edit(&self) -> bool {
        self.art.mesh.gesture.is_some()
            || !self.art.draft.is_empty()
            || self.art.text.draft.is_some()
            || self.art.raster.draft.is_some()
            || self.art.raster.flood.is_some()
            || self.art.fill_ui.vector.is_some()
    }

    pub(super) fn sync_exposure_destination(&mut self) {
        let Some(group) = self
            .art
            .drawing
            .filter(|id| self.document.artwork.drawings.contains_key(id))
        else {
            return;
        };
        let cell =
            self.document.artwork.drawings[&group].sample(FrameTime::frame(self.frame as u32));
        self.art.target = cell;
        let contains = |node| {
            cell.and_then(|id| self.document.root.find(id))
                .is_some_and(|n| n.find(node).is_some())
        };
        if self.art.raster.target.is_none_or(|id| !contains(id)) {
            let mut target = None;
            if let Some(root) = cell.and_then(|id| self.document.root.find(id)) {
                root.visit(0, &mut |n, _| {
                    if target.is_none() && matches!(n.content, Content::Raster { .. }) {
                        target = Some(n.id)
                    }
                });
            }
            self.art.raster.target = target;
        }
    }
    pub(super) fn sheet_entry(&mut self, forward: bool) {
        let Some(group) = self
            .art
            .drawing
            .and_then(|id| self.document.artwork.drawings.get(&id).map(|d| (id, d)))
        else {
            return;
        };
        let frame = self.frame as u32;
        let next = if forward {
            group.1.exposures.iter().find(|e| e.frame > frame)
        } else {
            group.1.exposures.iter().rev().find(|e| e.frame < frame)
        }
        .map(|e| e.frame);
        if let Some(next) = next.filter(|f| {
            *f >= self.document.animation.shot.start && *f < self.document.animation.shot.end
        }) {
            let id = group.0;
            self.sheet_select(id, next, false);
            self.art.sheet.scroll_frame = Some(next);
        }
    }
    pub(super) fn sheet_columns(&self) -> Vec<Id> {
        let mut columns = Vec::new();
        self.document.root.visit(0, &mut |n, _| {
            if self.document.artwork.drawings.contains_key(&n.id) {
                columns.push(n.id)
            }
        });
        columns
    }
    pub(super) fn sheet_range(&self) -> Option<SheetRange> {
        if let Some(range) = &self.art.sheet.selection
            && !range.layers.is_empty()
            && range.start < range.end
            && range.end <= MAX_FRAME
            && range
                .layers
                .iter()
                .all(|id| self.document.artwork.drawings.contains_key(id))
        {
            return Some(range.clone());
        }
        let drawing = self
            .art
            .drawing
            .filter(|id| self.document.artwork.drawings.contains_key(id))
            .or_else(|| self.sheet_columns().first().copied())?;
        Some(SheetRange {
            layers: vec![drawing],
            start: self.frame as u32,
            end: self.frame as u32 + 1,
        })
    }
    pub(super) fn open_sheet(&mut self) {
        self.art.sheet.open = true;
        self.show_graph = false;
        self.art.sheet.focused = true;
        self.timeline_ui.focused = false;
        self.clear_timeline_gestures();
        self.art.sheet.scroll_frame = Some(self.frame as u32);
    }
    pub(super) fn sheet_select(&mut self, drawing: Id, frame: u32, extend: bool) {
        if self.pending_cell_edit() {
            self.message =
                "Finish or cancel the drawing preview before selecting another cell.".into();
            return;
        }
        let columns = self.sheet_columns();
        let Some(index) = columns.iter().position(|id| *id == drawing) else {
            return;
        };
        let (anchor, first) = if extend {
            self.art.sheet.anchor.unwrap_or((drawing, frame))
        } else {
            (drawing, frame)
        };
        let initial = columns.iter().position(|id| *id == anchor).unwrap_or(index);
        self.art.sheet.selection = Some(SheetRange {
            layers: columns[initial.min(index)..=initial.max(index)].to_vec(),
            start: first.min(frame),
            end: first.max(frame) + 1,
        });
        if !extend {
            self.art.sheet.anchor = Some((drawing, frame));
        }
        self.art.sheet.focused = true;
        self.timeline_ui.focused = false;
        self.layers_ui.focused = false;
        self.seek(frame);
        self.art.sheet.scroll_frame = None;
        self.art.drawing = Some(drawing);
        self.art.target = self.document.artwork.drawings[&drawing].sample(FrameTime::frame(frame));
        self.selected = self.art.target.or(Some(drawing));
        self.selected_point = None;
        self.sync_exposure_destination();
    }
    pub(super) fn sheet_edit(&mut self, label: &str, edit: Edit) -> bool {
        if self.pending_cell_edit() {
            self.message = "Finish or cancel the pending drawing before editing exposures.".into();
            return false;
        }
        self.playing = false;
        self.art.sheet.gesture = None;
        self.history.commit();
        if self.edit(label, edit) {
            if let Some(id) = self
                .art
                .drawing
                .filter(|id| self.document.artwork.drawings.contains_key(id))
            {
                self.art.target =
                    self.document.artwork.drawings[&id].sample(FrameTime::frame(self.frame as u32));
                self.selected = self.art.target.or(Some(id));
            }
            self.sync_exposure_destination();
            self.message = format!("{label} · one undoable exposure edit.");
            true
        } else {
            false
        }
    }
    pub(super) fn sheet_copy(&mut self) {
        let Some(r) = self.sheet_range() else { return };
        match exposure_clipboard(&self.document, &r.layers, r.start, r.end) {
            Ok(clipboard) => {
                self.art.sheet.clipboard = Some(clipboard);
                self.message = format!(
                    "Copied {} frames × {} drawing columns. Paste within this project.",
                    r.end - r.start,
                    r.layers.len()
                );
            }
            Err(e) => self.message = e.to_string(),
        }
    }
    pub(super) fn sheet_paste(&mut self) {
        let Some(r) = self.sheet_range() else { return };
        let Some(clipboard) = self.art.sheet.clipboard.clone() else {
            self.message = "Copy an exposure range first.".into();
            return;
        };
        let columns = self.sheet_columns();
        let index = columns
            .iter()
            .position(|id| *id == r.layers[0])
            .unwrap_or(0);
        let targets = if r.layers.len() == clipboard.columns.len() {
            r.layers.clone()
        } else {
            columns
                .iter()
                .skip(index)
                .take(clipboard.columns.len())
                .copied()
                .collect()
        };
        let end = r.start.saturating_add(clipboard.duration);
        if self.sheet_edit(
            "Paste exposures",
            ExposureEdit::Paste {
                drawings: targets,
                start: r.start,
                clipboard,
                independent: self.art.sheet.independent,
                overwrite: self.art.sheet.overwrite,
            }
            .into(),
        ) {
            self.art.sheet.selection = Some(SheetRange {
                layers: self
                    .sheet_columns()
                    .iter()
                    .skip(index)
                    .take(self.art.sheet.clipboard.as_ref().unwrap().columns.len())
                    .copied()
                    .collect(),
                start: r.start,
                end,
            });
        }
    }
    pub(super) fn sheet_repeat(&mut self) {
        let Some(range) = self.sheet_range() else {
            return;
        };
        self.sheet_copy();
        let Some(clipboard) = self.art.sheet.clipboard.clone() else {
            return;
        };
        let duration = range.end - range.start;
        if self.sheet_edit(
            "Repeat exposure range",
            ExposureEdit::Paste {
                drawings: range.layers.clone(),
                start: range.end,
                clipboard,
                independent: self.art.sheet.independent,
                overwrite: self.art.sheet.overwrite,
            }
            .into(),
        ) {
            self.art.sheet.selection = Some(SheetRange {
                layers: range.layers,
                start: range.end,
                end: range.end + duration,
            });
            self.seek(range.end);
        }
    }
    pub(super) fn sheet_clear(&mut self) {
        if let Some(r) = self.sheet_range() {
            self.sheet_edit(
                "Clear exposure range",
                ExposureEdit::Fill {
                    drawings: r.layers,
                    start: r.start,
                    end: r.end,
                    cell: None,
                }
                .into(),
            );
        }
    }
    fn sheet_hold(&mut self) {
        let Some(r) = self.sheet_range() else { return };
        let edits = r
            .layers
            .iter()
            .map(|id| {
                ExposureEdit::Fill {
                    drawings: vec![*id],
                    start: r.start,
                    end: r.end,
                    cell: self.document.artwork.drawings[id].sample(FrameTime::frame(r.start)),
                }
                .into()
            })
            .collect();
        self.sheet_edit("Hold cells across range", Edit::Batch(edits));
    }
    pub(super) fn sheet_move(&mut self, range: SheetRange, to: u32) -> bool {
        if self.sheet_edit(
            "Move exposure range",
            ExposureEdit::Move {
                drawings: range.layers.clone(),
                start: range.start,
                end: range.end,
                to,
            }
            .into(),
        ) {
            let end = to + range.end - range.start;
            self.art.sheet.selection = Some(SheetRange {
                layers: range.layers,
                start: to,
                end,
            });
            self.seek(to);
            true
        } else {
            false
        }
    }
    fn sheet_retime(&mut self, step: u32) {
        let Some(r) = self.sheet_range() else { return };
        if self.sheet_edit(
            "Set exposure duration",
            ExposureEdit::Retime {
                drawings: r.layers.clone(),
                start: r.start,
                end: r.end,
                step,
            }
            .into(),
        ) {
            self.art.sheet.selection = None;
        }
    }
    pub(super) fn sheet_shortcuts(&mut self, ctx: &egui::Context) -> bool {
        if !self.art.sheet.open || !self.art.sheet.focused || ctx.text_edit_focused() {
            return false;
        }
        let command = ctx.input(|i| i.modifiers.command);
        if !command
            && ctx.input(|i| {
                i.modifiers.alt
                    && (i.key_pressed(egui::Key::ArrowUp) || i.key_pressed(egui::Key::ArrowDown))
            })
        {
            self.sheet_entry(ctx.input(|i| i.key_pressed(egui::Key::ArrowDown)));
            return true;
        }
        if command && ctx.input(|i| i.key_pressed(egui::Key::C)) {
            self.sheet_copy();
            return true;
        }
        if command && ctx.input(|i| i.key_pressed(egui::Key::V)) {
            self.sheet_paste();
            return true;
        }
        if command && ctx.input(|i| i.key_pressed(egui::Key::A)) {
            let shot = &self.document.animation.shot;
            self.art.sheet.selection = Some(SheetRange {
                layers: self.sheet_columns(),
                start: shot.start,
                end: shot.end,
            });
            return true;
        }
        if ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
            if let Some(SheetGesture::Select { before, .. }) = self.art.sheet.gesture.take() {
                self.art.sheet.selection = before;
            } else {
                self.art.sheet.gesture = None;
            }
            self.message = "Exposure gesture cancelled. Authored timing is unchanged.".into();
            return true;
        }
        if !command
            && ctx
                .input(|i| i.key_pressed(egui::Key::Delete) || i.key_pressed(egui::Key::Backspace))
        {
            self.sheet_clear();
            return true;
        }
        if !command && ctx.input(|i| i.key_pressed(egui::Key::Space)) {
            if !self.pending_cell_edit() {
                self.setup = false;
                self.art.trace.mode = super::onion_ui::TraceMode::Off;
                self.playing = !self.playing;
                self.play_clock = None;
            } else {
                self.message = "Finish or cancel the drawing preview before playback.".into();
            }
            return true;
        }
        if !command && ctx.input(|i| i.key_pressed(egui::Key::N) || i.key_pressed(egui::Key::D)) {
            if !self.pending_cell_edit() {
                self.setup = true;
                self.new_drawing_cell(ctx.input(|i| i.key_pressed(egui::Key::D)));
                self.draw_sheet_cell();
            } else {
                self.message =
                    "Finish or cancel the drawing preview before creating a cell.".into();
            }
            return true;
        }
        let delta = ctx.input(|i| {
            (
                i.key_pressed(egui::Key::ArrowDown) as i32
                    - i.key_pressed(egui::Key::ArrowUp) as i32,
                i.key_pressed(egui::Key::ArrowRight) as i32
                    - i.key_pressed(egui::Key::ArrowLeft) as i32,
                i.modifiers.shift,
            )
        });
        if !command
            && (delta.0 != 0 || delta.1 != 0)
            && let Some(r) = self.sheet_range()
        {
            let columns = self.sheet_columns();
            let col = self
                .art
                .drawing
                .and_then(|id| columns.iter().position(|n| *n == id))
                .unwrap_or(0);
            let next = (col as i32 + delta.1).clamp(0, columns.len() as i32 - 1) as usize;
            let shot = &self.document.animation.shot;
            let frame = (self.frame as i64 + delta.0 as i64)
                .clamp(shot.start as i64, shot.end as i64 - 1) as u32;
            let _ = r;
            self.sheet_select(columns[next], frame, delta.2);
            self.art.sheet.scroll_frame = Some(frame);
            return true;
        }
        false
    }
    pub(super) fn sheet_actions(&mut self, ui: &mut egui::Ui) {
        let Some(r) = self.sheet_range() else {
            design::hint(
                ui,
                "Create a drawing layer in Drawing → Exposures to begin the exposure sheet.",
            );
            if ui.button("New drawing layer + cell").clicked() {
                self.create_drawing();
            }
            return;
        };
        ui.horizontal_wrapped(|ui|{
            ui.label(format!("{} columns · {} frames",r.layers.len(),r.end-r.start));
            let(mut start,mut last)=(r.start,r.end-1);
            let a=ui.add(egui::DragValue::new(&mut start).prefix("From ").range(0..=MAX_FRAME-1));
            let b=ui.add(egui::DragValue::new(&mut last).prefix("Through ").range(0..=MAX_FRAME-1));
            if a.changed()||b.changed(){self.art.sheet.selection=Some(SheetRange {layers:r.layers.clone(),start:start.min(last),end:start.max(last)+1});}
            if ui.button("Copy").on_hover_text("Copy timing/cell references · Cmd+C").clicked(){self.sheet_copy();}
            if ui.add_enabled(self.art.sheet.clipboard.is_some(),egui::Button::new("Paste")).clicked(){self.sheet_paste();}
            if ui.button("Blank").on_hover_text("Blank only the selected span; restore following exposure · Delete").clicked(){self.sheet_clear();}
            ui.menu_button("Cells & timing",|ui|{
                if ui.button("Repeat range after selection").clicked(){self.sheet_repeat();ui.close();}
                if ui.button("Hold first cells through selection").clicked(){self.sheet_hold();ui.close();}
                if ui.button("Reverse selected timing").clicked(){self.sheet_edit("Reverse exposures",ExposureEdit::Reverse {drawings:r.layers.clone(),start:r.start,end:r.end}.into());ui.close();}
                ui.separator();ui.label("Each selected exposure holds for");
                for step in [1,2,3]{if ui.button(format!("{step} frames · ripple following exposures")).clicked(){self.sheet_retime(step);ui.close();}}
                ui.separator();ui.add(egui::DragValue::new(&mut self.art.sheet.step).prefix("Cell spacing ").suffix(" f").range(1..=120));
                if ui.button("Apply custom duration · ripple").clicked(){self.sheet_retime(self.art.sheet.step);ui.close();}
                for duplicate in [false,true]{if ui.button(if duplicate{"Generate independent copies in range"}else{"Generate empty cells in range"}).clicked(){self.sheet_edit("Generate drawing cells",ExposureEdit::NewCells {drawings:r.layers.clone(),start:r.start,end:r.end,step:self.art.sheet.step,duplicate}.into());ui.close();}}
                ui.separator();ui.label("Ripple drawing exposure timing only");
                if ui.button("Insert blank frames at selection start").clicked(){self.sheet_edit("Insert blank drawing frames",ExposureEdit::InsertFrames {drawings:r.layers.clone(),frame:r.start,count:r.end-r.start,blank:true}.into());ui.close();}
                if ui.button("Insert held frames at selection start").clicked(){self.sheet_edit("Insert held drawing frames",ExposureEdit::InsertFrames {drawings:r.layers.clone(),frame:r.start,count:r.end-r.start,blank:false}.into());ui.close();}
                if ui.button("Delete frames and close timing gap").clicked(){self.sheet_edit("Delete drawing frames",ExposureEdit::DeleteFrames {drawings:r.layers.clone(),start:r.start,end:r.end}.into());ui.close();}
                ui.separator();ui.add(egui::DragValue::new(&mut self.art.sheet.move_to).prefix("Move to frame ").range(0..=MAX_FRAME-1));
                if ui.button("Move selection · reject occupied destination").clicked(){self.sheet_move(r.clone(),self.art.sheet.move_to);ui.close();}
            });
            ui.checkbox(&mut self.art.sheet.independent,"Independent paste").on_hover_text("Copy cell artwork; reuse within a drawing otherwise. Pasting across drawing columns always makes independent copies.");
            ui.checkbox(&mut self.art.sheet.overwrite,"Replace destination").on_hover_text("Explicitly allow Paste to replace occupied frames. Move always protects unselected occupied cells.");
        });
    }
    pub(super) fn exposure_sheet(&mut self, ui: &mut egui::Ui) {
        let columns = self.sheet_columns();
        if columns.is_empty() {
            return;
        }
        let shot = self.document.animation.shot.clone();
        let row = 24.;
        let label = 68.;
        let col = 160.;
        let selection = self.sheet_range();
        let mut hit_action = None;
        let mut grid_input = None;
        let mut header_action = None;
        let mut gutter_action = None;
        egui::ScrollArea::both()
            .id_salt("exposure-sheet-grid")
            .auto_shrink([false, false])
            .show_viewport(ui, |ui, viewport| {
                let total = Vec2::new(
                    label + columns.len() as f32 * col,
                    (shot.count() + 1) as f32 * row,
                );
                let (rect, response) = ui.allocate_exact_size(total, Sense::click_and_drag());
                self.art.sheet.grid = Some((rect, columns.clone(), shot.start));
                if let Some(frame) = self.art.sheet.scroll_frame.take() {
                    let y = rect.top()
                        + (frame.clamp(shot.start, shot.end - 1) - shot.start + 1) as f32 * row;
                    ui.scroll_to_rect(
                        Rect::from_min_size(Pos2::new(rect.left(), y), Vec2::new(1., row)),
                        Some(egui::Align::Center),
                    );
                }
                let painter = ui.painter();
                let c0 = ((viewport.left() - label) / col).floor().max(0.) as usize;
                let c1 = (((viewport.right() - label) / col).ceil().max(0.) as usize + 1)
                    .min(columns.len());
                let f0 = (viewport.top() / row).floor().max(0.) as u32;
                let f1 = ((viewport.bottom() / row).ceil() as u32 + 1).min(shot.count() + 1);
                for f in f0.max(1)..f1 {
                    let frame = shot.start + f - 1;
                    let y = rect.top() + f as f32 * row;
                    for (index, &id) in columns.iter().enumerate().take(c1).skip(c0) {
                        let cell_rect = Rect::from_min_size(
                            Pos2::new(rect.left() + label + index as f32 * col, y),
                            Vec2::new(col, row),
                        );
                        let drawing = &self.document.artwork.drawings[&id];
                        let cell = drawing.sample(FrameTime::frame(frame));
                        let entry = drawing.exposures.iter().find(|e| e.frame == frame);
                        let selected = selection.as_ref().is_some_and(|s| {
                            s.layers.contains(&id) && frame >= s.start && frame < s.end
                        });
                        painter.rect_filled(
                            cell_rect,
                            0.,
                            if selected {
                                design::TEAL.gamma_multiply(0.23)
                            } else if frame.is_multiple_of(2) {
                                Color32::from_gray(24)
                            } else {
                                Color32::from_gray(29)
                            },
                        );
                        painter.line_segment(
                            [cell_rect.left_bottom(), cell_rect.right_bottom()],
                            Stroke::new(0.5, Color32::from_gray(47)),
                        );
                        painter.line_segment(
                            [cell_rect.right_top(), cell_rect.right_bottom()],
                            Stroke::new(0.5, Color32::from_gray(55)),
                        );
                        let text = match (cell, entry) {
                            (Some(cell), Some(_)) => self
                                .document
                                .root
                                .find(cell)
                                .map_or("Missing cell", |n| n.name.as_str())
                                .to_string(),
                            (Some(_), None) => "Hold".into(),
                            (None, _) => "Blank".into(),
                        };
                        let mark = cell_rect.left_center() + Vec2::new(8., 0.);
                        if cell.is_some() && entry.is_some() {
                            painter.circle_filled(mark, 2.5, ACCENT);
                        } else if cell.is_some() {
                            painter.line_segment(
                                [mark - Vec2::new(0., 5.), mark + Vec2::new(0., 5.)],
                                Stroke::new(1., MUTED),
                            );
                        } else {
                            painter.line_segment(
                                [mark - Vec2::new(3., 0.), mark + Vec2::new(3., 0.)],
                                Stroke::new(1., MUTED),
                            );
                        }
                        painter.with_clip_rect(cell_rect).text(
                            cell_rect.left_center() + Vec2::new(17., 0.),
                            egui::Align2::LEFT_CENTER,
                            text.chars().take(22).collect::<String>(),
                            FontId::proportional(11.),
                            if cell.is_some() {
                                Color32::from_gray(215)
                            } else {
                                MUTED
                            },
                        );
                    }
                }
                for f in f0.max(1)..f1 {
                    let frame = shot.start + f - 1;
                    let r = Rect::from_min_size(
                        Pos2::new(rect.left() + viewport.left(), rect.top() + f as f32 * row),
                        Vec2::new(label, row),
                    );
                    painter.rect_filled(
                        r,
                        0.,
                        if frame == self.frame as u32 {
                            design::TEAL.gamma_multiply(0.3)
                        } else {
                            design::BACKGROUND
                        },
                    );
                    painter.text(
                        r.center(),
                        egui::Align2::CENTER_CENTER,
                        frame.to_string(),
                        FontId::monospace(11.),
                        if frame == self.frame as u32 {
                            ACCENT
                        } else {
                            MUTED
                        },
                    );
                }

                for (index, &id) in columns.iter().enumerate().take(c1).skip(c0) {
                    let x = rect.left() + label + index as f32 * col;
                    let head = Rect::from_min_size(
                        Pos2::new(x, rect.top() + viewport.top()),
                        Vec2::new(col, row),
                    );
                    painter.rect_filled(head, 0., design::BACKGROUND);
                    let node = self.document.root.find(id).unwrap();
                    let title = format!(
                        "{}{}",
                        if self.document.effective_locked(id) {
                            "Locked · "
                        } else {
                            ""
                        },
                        node.name
                    );
                    painter.with_clip_rect(head).text(
                        head.left_center() + Vec2::new(7., 0.),
                        egui::Align2::LEFT_CENTER,
                        title.chars().take(22).collect::<String>(),
                        FontId::proportional(12.),
                        ACCENT,
                    );
                }
                let corner =
                    Rect::from_min_size(rect.min + viewport.min.to_vec2(), Vec2::new(label, row));
                painter.rect_filled(corner, 0., design::BACKGROUND);
                painter.text(
                    corner.center(),
                    egui::Align2::CENTER_CENTER,
                    "Frame",
                    FontId::proportional(11.),
                    MUTED,
                );
                let at = |p: Pos2| -> Option<(Id, u32)> {
                    let c = ((p.x - rect.left() - label) / col).floor() as i32;
                    let r = ((p.y - rect.top()) / row).floor() as i64 - 1;
                    if p.y < rect.top() + viewport.top() + row
                        || p.x < rect.left() + viewport.left() + label
                        || c < 0
                        || c >= columns.len() as i32
                        || r < 0
                        || r >= shot.count() as i64
                    {
                        None
                    } else {
                        Some((columns[c as usize], shot.start + r as u32))
                    }
                };
                if response.clicked()
                    && let Some(p) = response.interact_pointer_pos()
                {
                    let c = ((p.x - rect.left() - label) / col).floor() as i32;
                    if p.y < rect.top() + viewport.top() + row
                        && c >= 0
                        && (c as usize) < columns.len()
                    {
                        header_action = Some((
                            c as usize,
                            ui.input(|i| i.modifiers.shift),
                            ui.input(|i| i.modifiers.command),
                        ));
                    } else if p.x < rect.left() + viewport.left() + label {
                        let r = ((p.y - rect.top()) / row).floor() as i64 - 1;
                        if (0..shot.count() as i64).contains(&r) {
                            gutter_action =
                                Some((shot.start + r as u32, ui.input(|i| i.modifiers.shift)));
                        }
                    }
                }
                if response.clicked()
                    && let Some(hit) = response.interact_pointer_pos().and_then(at)
                {
                    hit_action = Some((
                        hit,
                        ui.input(|i| i.modifiers.shift),
                        response.double_clicked(),
                    ));
                }
                grid_input = Some((
                    response.clone(),
                    response.interact_pointer_pos().and_then(at),
                    ui.input(|i| i.pointer.press_origin()).and_then(at),
                    ui.input(|i| i.modifiers.shift),
                ));
                if let Some(SheetGesture::Move { range, delta, .. }) = &self.art.sheet.gesture {
                    let y = rect.top()
                        + (range.start as i64 + *delta - shot.start as i64 + 1) as f32 * row;
                    let h = (range.end - range.start) as f32 * row;
                    for id in &range.layers {
                        if let Some(c) = columns.iter().position(|n| n == id) {
                            let r = Rect::from_min_size(
                                Pos2::new(rect.left() + label + c as f32 * col, y),
                                Vec2::new(col, h),
                            );
                            painter.rect_stroke(
                                r,
                                0.,
                                Stroke::new(2., design::AMBER),
                                egui::StrokeKind::Inside,
                            );
                        }
                    }
                }
            });
        if !self.pending_cell_edit() {
            if let Some((index, extend, toggle)) = header_action {
                let anchor = self.art.sheet.anchor;
                let first = anchor
                    .and_then(|(id, _)| columns.iter().position(|n| *n == id))
                    .unwrap_or(index);
                let mut selected = if extend {
                    columns[first.min(index)..=first.max(index)].to_vec()
                } else {
                    vec![columns[index]]
                };
                if toggle && let Some(old) = &selection {
                    selected = old.layers.clone();
                    if selected.contains(&columns[index]) {
                        selected.retain(|id| *id != columns[index]);
                    } else {
                        selected.push(columns[index]);
                        selected.sort_by_key(|id| columns.iter().position(|n| n == id));
                    }
                }
                self.sheet_select(columns[index], self.frame as u32, false);
                if extend {
                    self.art.sheet.anchor = anchor;
                }
                self.art.sheet.selection = (!selected.is_empty()).then_some(SheetRange {
                    layers: selected,
                    start: shot.start,
                    end: shot.end,
                });
            }
            if let Some((frame, extend)) = gutter_action {
                let anchor = self.art.sheet.anchor;
                let start = if extend {
                    anchor.map_or(frame, |a| a.1)
                } else {
                    frame
                };
                self.sheet_select(self.art.drawing.unwrap_or(columns[0]), frame, false);
                self.art.sheet.selection = Some(SheetRange {
                    layers: columns.clone(),
                    start: start.min(frame),
                    end: start.max(frame) + 1,
                });
                if extend {
                    self.art.sheet.anchor = anchor;
                }
            }
        }
        if let Some(((drawing, frame), extend, double)) = hit_action {
            self.sheet_select(drawing, frame, extend);
            if double {
                self.draw_sheet_cell();
            }
        }
        if let Some((response, hit, origin, shift)) = grid_input {
            self.sheet_grid_input(&response, hit, origin, shift);
        }
    }
    pub(super) fn sheet_grid_input(
        &mut self,
        response: &egui::Response,
        hit: Option<(Id, u32)>,
        origin: Option<(Id, u32)>,
        shift: bool,
    ) {
        if self.pending_cell_edit() {
            return;
        }
        if response.drag_started()
            && let Some((drawing, frame)) = origin
        {
            self.art.sheet.focused = true;
            self.timeline_ui.focused = false;
            let inside =
                self.art.sheet.selection.as_ref().is_some_and(|r| {
                    r.layers.contains(&drawing) && frame >= r.start && frame < r.end
                });
            self.art.sheet.gesture = if inside && !shift {
                Some(SheetGesture::Move {
                    range: self.art.sheet.selection.clone().unwrap(),
                    origin: frame,
                    delta: 0,
                    revision: self.history.revision(),
                })
            } else {
                Some(SheetGesture::Select {
                    anchor: (drawing, frame),
                    before: self.art.sheet.selection.clone(),
                })
            };
        }
        if response.dragged()
            && let Some((drawing, frame)) = hit
        {
            match &self.art.sheet.gesture {
                Some(SheetGesture::Select { anchor, .. }) => {
                    let anchor = *anchor;
                    self.art.sheet.anchor = Some(anchor);
                    self.sheet_select(drawing, frame, true);
                }
                Some(SheetGesture::Move { origin, .. }) => {
                    let delta = frame as i64 - *origin as i64;
                    if let Some(SheetGesture::Move { delta: d, .. }) = &mut self.art.sheet.gesture {
                        *d = delta;
                    }
                }
                _ => {}
            }
        }
        if response.drag_stopped()
            && let Some(SheetGesture::Move {
                range,
                delta,
                revision,
                ..
            }) = self.art.sheet.gesture.take()
        {
            let to = range.start as i64 + delta;
            if revision == self.history.revision() && (0..MAX_FRAME as i64).contains(&to) {
                self.sheet_move(range, to as u32);
            } else {
                self.message="Move cancelled because the source changed or the destination is out of bounds.".into();
            }
        } else if response.drag_stopped() {
            self.art.sheet.gesture = None;
        }
    }
    pub(super) fn draw_sheet_cell(&mut self) {
        if self.pending_cell_edit() {
            self.message = "Finish or cancel the drawing preview before switching cells.".into();
            return;
        }
        let Some(group) = self.art.drawing else {
            return;
        };
        let cell = self
            .document
            .artwork
            .drawings
            .get(&group)
            .and_then(|d| d.sample(FrameTime::frame(self.frame as u32)));
        if let Some(cell) = cell {
            self.setup = true;
            self.selected = Some(cell);
            self.art.target = Some(cell);
            self.choose_tool(Tool::Drawing);
            self.art.tab = 0;
            self.art.trace.mode = super::onion_ui::TraceMode::Off;
            self.message =
                "Drawing in the held cell. Duplicate it for an independent variation.".into();
        } else {
            self.message = "Blank exposure: create a cell before drawing.".into();
        }
    }
    pub(super) fn fbf_panel(&mut self, ui: &mut egui::Ui) {
        design::section(ui, "Frame-by-frame");
        if self.pending_cell_edit() {
            self.drawing_options(ui);
            design::hint(
                ui,
                "Finish or cancel the pending drawing before changing cells or timing.",
            );
            return;
        }
        if ui.button("New drawing layer + cell").clicked() {
            self.create_drawing();
            self.open_sheet();
        }
        if let Some(id) = self.selected.filter(|id| {
            self.document
                .root
                .find(*id)
                .is_some_and(|n| matches!(n.content, Content::Group { .. }))
        }) && !self.document.artwork.drawings.contains_key(&id)
            && !self.document.artwork.drawings.keys().any(|parent| {
                self.document.root.find(*parent).is_some_and(|n| {
                    n.children()
                        .is_ok_and(|children| children.iter().any(|c| c.id == id))
                })
            })
            && ui.button("Use selected group as drawing layer").clicked()
        {
            self.history.commit();
            if self.edit("Drawing layer", ArtEdit::MakeDrawing { group: id }.into()) {
                self.art.drawing = Some(id);
            }
        }
        let previous_drawing = self.art.drawing;
        egui::ComboBox::from_id_salt("fbf-drawing")
            .selected_text(
                self.art
                    .drawing
                    .and_then(|id| self.document.root.find(id))
                    .map_or("Choose drawing layer", |n| n.name.as_str()),
            )
            .show_ui(ui, |ui| {
                for id in self.sheet_columns() {
                    let name = &self.document.root.find(id).unwrap().name;
                    ui.selectable_value(&mut self.art.drawing, Some(id), name);
                }
            });
        let Some(group) = self
            .art
            .drawing
            .filter(|id| self.document.artwork.drawings.contains_key(id))
        else {
            return;
        };
        if self.art.drawing != previous_drawing {
            self.sheet_select(group, self.frame as u32, false);
        }
        let drawing = self.document.artwork.drawings[&group].clone();
        let cell = drawing.sample(FrameTime::frame(self.frame as u32));
        self.art.target = cell;
        if let Some(entry) = drawing
            .exposures
            .iter()
            .rev()
            .find(|e| e.frame <= self.frame as u32)
        {
            let next = drawing
                .exposures
                .iter()
                .find(|e| e.frame > entry.frame)
                .map_or("onward".into(), |e| format!("through {}", e.frame - 1));
            ui.label(format!("Hold from {} {next}", entry.frame));
            if let Some(cell) = cell {
                ui.label(format!(
                    "Cell reused by {} exposure entries",
                    drawing
                        .exposures
                        .iter()
                        .filter(|e| e.cell == Some(cell))
                        .count()
                ));
            }
        }
        design::summary(
            ui,
            format!(
                "Frame {} · {}",
                self.frame as u32,
                cell.and_then(|id| self.document.root.find(id))
                    .map_or("Blank exposure", |n| n.name.as_str())
            ),
        );
        ui.horizontal_wrapped(|ui| {
            if ui.button("Previous entry").clicked() {
                self.sheet_entry(false);
            }
            if ui.button("Next entry").clicked() {
                self.sheet_entry(true);
            }
        });
        ui.horizontal_wrapped(|ui| {
            if ui.button("New cell").clicked() {
                self.setup = true;
                self.new_drawing_cell(false);
            }
            if ui
                .add_enabled(cell.is_some(), egui::Button::new("Duplicate held cell"))
                .clicked()
            {
                self.setup = true;
                self.new_drawing_cell(true);
            }
            if ui
                .add_enabled(cell.is_some(), egui::Button::new("Draw held cell"))
                .clicked()
            {
                self.draw_sheet_cell();
            }
        });
        if ui.button("Open exposure sheet").clicked() {
            self.open_sheet();
        }
        let mut chosen = cell;
        egui::ComboBox::from_id_salt("fbf-reuse-cell")
            .selected_text("Expose an existing cell here")
            .show_ui(ui, |ui| {
                ui.selectable_value(&mut chosen, None, "Blank");
                for child in self.document.root.find(group).unwrap().children().unwrap() {
                    ui.selectable_value(&mut chosen, Some(child.id), &child.name);
                }
            });
        if chosen != cell {
            self.sheet_edit(
                "Expose existing cell",
                ArtEdit::SetExposure {
                    drawing: group,
                    frame: self.frame as u32,
                    cell: chosen,
                }
                .into(),
            );
        }
        design::hint(
            ui,
            "An exposure holds until the next entry. Reused cells share artwork; duplicate for an independent drawing. Drag a sheet range to move it, or Shift-click/drag to extend selection.",
        );
        ui.separator();
        self.onion_controls(ui);
    }
}
