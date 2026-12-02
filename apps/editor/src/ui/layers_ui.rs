use super::*;
use crate::layer_ops;
use design::Icon;
use std::collections::{BTreeMap, BTreeSet};
use workspace::{Page, Workspace};

#[derive(Clone, Copy)]
pub(super) struct Hit {
    pub body: Rect,
    pub eye: Rect,
    pub lock: Rect,
    pub arrow: Rect,
    pub row: Rect,
    pub visible: bool,
}
#[derive(Default)]
pub(super) struct LayersUi {
    pub selection: BTreeSet<Id>,
    pub primary: Option<Id>,
    pub anchor: Option<Id>,
    pub owner: String,
    pub focused: bool,
    pub hit: BTreeMap<Id, Hit>,
    pub buttons: BTreeMap<&'static str, Rect>,
    pub root_drop: Option<Rect>,
    pub search_rect: Option<Rect>,
}
#[derive(Clone)]
struct Payload {
    owner: String,
    nodes: BTreeSet<Id>,
}
#[derive(Clone, Copy)]
struct DropAt {
    parent: Id,
    boundary: usize,
}
fn icon_at(
    ui: &mut egui::Ui,
    rect: Rect,
    id: impl std::hash::Hash + std::fmt::Debug,
    icon: Icon,
    label: &str,
    enabled: bool,
) -> egui::Response {
    let widget_id = ui.make_persistent_id(id);
    let mut builder = egui::UiBuilder::new().id_salt(widget_id).max_rect(rect);
    if !enabled {
        builder = builder.disabled();
    }
    let button_ui = ui.new_child(builder);
    let r = button_ui.interact(rect, widget_id, Sense::click());
    if r.clicked() {
        button_ui.ctx().request_repaint();
    }
    if r.hovered() {
        button_ui.painter().rect_filled(rect, 3., design::RAISED);
    }
    design::paint_icon(
        button_ui.painter(),
        rect.shrink(4.),
        icon,
        if button_ui.is_enabled() {
            design::TEXT
        } else {
            MUTED.gamma_multiply(0.45)
        },
    );
    r.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, button_ui.is_enabled(), label));
    r.on_hover_text(label).on_disabled_hover_text(label)
}
fn drop_problem(doc: &Document, p: &Payload, at: DropAt) -> Option<String> {
    if p.owner != doc.document_id {
        return Some("This drag belongs to a different project".into());
    }
    let parent = doc.root.find(at.parent)?;
    if parent.children().is_err() {
        return Some("Drop inside a group or between sibling rows".into());
    }
    if doc.effective_locked(at.parent) {
        return Some("Unlock the destination group or its parent".into());
    }
    for id in &p.nodes {
        let Some(n) = doc.root.find(*id) else {
            return Some("A dragged layer no longer exists".into());
        };
        if *id == doc.root.id || n.find(at.parent).is_some() {
            return Some("A group cannot be moved into itself or its descendants".into());
        }
        if doc.effective_locked(*id) {
            return Some("Unlock the dragged layer or its parent".into());
        }
    }
    None
}
fn own_visibility(doc: &Document, evaluated: Option<&EvaluatedFrame>, id: Id) -> Option<bool> {
    let base = doc.root.find(id)?.visible;
    Some(
        match evaluated.and_then(|f| f.values.get(&Channel::LayerVisible(id))) {
            Some(AnimValue::Bool(v)) => *v,
            _ => base,
        },
    )
}
impl Lab {
    pub(super) fn sync_layer_selection(&mut self) {
        if self.layers_ui.owner != self.document.document_id {
            self.layers_ui = LayersUi {
                owner: self.document.document_id.clone(),
                ..Default::default()
            };
        }
        self.layers_ui
            .selection
            .retain(|id| self.document.root.find(*id).is_some());
        if self.layers_ui.primary != self.selected {
            self.layers_ui.selection = self.selected.into_iter().collect();
            self.layers_ui.anchor = self.selected;
            self.layers_ui.primary = self.selected;
        }
    }
    fn layer_focus(&mut self) {
        self.layers_ui.focused = true;
        self.timeline_ui.focused = false;
    }
    pub(super) fn select_layer_row(&mut self, id: Id, command: bool, shift: bool, visible: &[Id]) {
        self.history.commit();
        self.layer_focus();
        if shift
            && let Some(a) = self
                .layers_ui
                .anchor
                .and_then(|anchor| visible.iter().position(|i| *i == anchor))
            && let Some(b) = visible.iter().position(|i| *i == id)
        {
            if !command {
                self.layers_ui.selection.clear();
            }
            for node in &visible[a.min(b)..=a.max(b)] {
                if *node != self.document.root.id {
                    self.layers_ui.selection.insert(*node);
                }
            }
            self.selected = Some(id);
        } else if command {
            if !self.layers_ui.selection.remove(&id) {
                self.layers_ui.selection.insert(id);
                self.selected = Some(id);
            } else if self.selected == Some(id) {
                self.selected = self.layers_ui.selection.iter().next_back().copied();
            }
            self.layers_ui.anchor = self.selected;
        } else {
            self.layers_ui.selection = BTreeSet::from([id]);
            self.selected = Some(id);
            self.layers_ui.anchor = Some(id);
        }
        if self.layers_ui.selection.len() > 1 {
            self.layers_ui.selection.remove(&self.document.root.id);
            if self.selected == Some(self.document.root.id) {
                self.selected = self.layers_ui.selection.iter().next_back().copied();
            }
        }
        if self
            .selected
            .is_some_and(|id| !self.layers_ui.selection.contains(&id))
        {
            self.selected = self.layers_ui.selection.iter().next_back().copied();
        }
        self.layers_ui.primary = self.selected;
        self.selected_point = None;
    }
    fn structural_selection(&mut self) -> BTreeSet<Id> {
        self.sync_layer_selection();
        self.layers_ui.selection.clone()
    }
    fn prepare_layer_action(&mut self) {
        self.cancel_point_gesture();
        self.finish_transform();
        self.clear_timeline_gestures();
        self.history.commit();
    }
    pub(super) fn move_layer_selection(&mut self, parent: Id, boundary: usize) -> bool {
        let selected = self.structural_selection();
        let plan = layer_ops::move_layers(&self.document, &selected, parent, boundary);
        match plan {
            Ok(Some(edit)) => {
                self.prepare_layer_action();
                let changed = self.edit("Move layers", edit);
                if changed {
                    self.workspace.collapsed.remove(&parent);
                    self.workspace.reveal_selection = true;
                }
                changed
            }
            Ok(None) => false,
            Err(e) => {
                self.message = format!("Cannot move layers: {e:#}");
                false
            }
        }
    }
    pub(super) fn delete_layer_selection(&mut self) -> bool {
        let selected = self.structural_selection();
        let parent = self
            .selected
            .and_then(|id| self.document.parent_of(id).map(|p| p.0));
        match layer_ops::delete_layers(&self.document, &selected) {
            Ok(Some(edit)) => {
                self.prepare_layer_action();
                if self.edit("Delete layers", edit) {
                    self.layers_ui.selection.clear();
                    self.selected = parent.filter(|id| self.document.root.find(*id).is_some());
                    self.layers_ui.primary = None;
                    self.sync_layer_selection();
                    true
                } else {
                    false
                }
            }
            Ok(None) => false,
            Err(e) => {
                self.message = format!("Cannot delete layers: {e:#}");
                false
            }
        }
    }
    fn reorder_layer_selection(&mut self, down: bool) {
        let selected = self.structural_selection();
        let result = (|| -> Result<(Id, usize)> {
            let nodes = layer_ops::roots(&self.document, &selected)?;
            let first = *nodes.first().context("Select sibling layers to reorder")?;
            let (parent, _) = self
                .document
                .parent_of(first)
                .context("The document root cannot be reordered")?;
            let positions = nodes
                .iter()
                .map(|id| self.document.parent_of(*id).context("Layer is missing"))
                .collect::<Result<Vec<_>>>()?;
            ensure!(
                positions.iter().all(|p| p.0 == parent),
                "Select sibling layers to reorder"
            );
            let boundary = if down {
                (positions.iter().map(|p| p.1).max().unwrap() + 2)
                    .min(self.document.root.find(parent).unwrap().children()?.len())
            } else {
                positions
                    .iter()
                    .map(|p| p.1)
                    .min()
                    .unwrap()
                    .saturating_sub(1)
            };
            Ok((parent, boundary))
        })();
        match result {
            Ok((p, i)) => {
                self.move_layer_selection(p, i);
            }
            Err(e) => self.message = format!("Cannot reorder layers: {e:#}"),
        }
    }
    pub(super) fn duplicate_layer_selection(&mut self, linked: bool) {
        let selected = self.structural_selection();
        let result = (|| -> Result<(Edit, BTreeSet<Id>)> {
            let nodes = layer_ops::roots(&self.document, &selected)?;
            let mut doc = self.document.clone();
            let mut history = History::default();
            let mut edits = Vec::new();
            let mut copies = BTreeSet::new();
            for node in nodes {
                let (parent, index) = doc
                    .parent_of(node)
                    .context("The document root cannot be duplicated")?;
                let edit = Edit::DuplicateLayer {
                    node,
                    linked_geometry: linked,
                };
                history.execute(&mut doc, "Duplicate", edit.clone())?;
                copies.insert(doc.root.find(parent).unwrap().children()?[index + 1].id);
                edits.push(edit);
            }
            Ok((Edit::Batch(edits), copies))
        })();
        match result {
            Ok((edit, copies)) => {
                self.prepare_layer_action();
                if self.edit("Duplicate layers", edit) {
                    self.selected = copies.iter().next_back().copied();
                    self.layers_ui.selection = copies;
                    self.layers_ui.primary = self.selected;
                }
            }
            Err(e) => self.message = format!("Cannot duplicate layers: {e:#}"),
        }
    }
    pub(super) fn layer_visibility_value(&self, id: Id) -> Option<bool> {
        let evaluated = (!self.setup)
            .then(|| {
                self.document
                    .evaluate_frame(FrameTime::frame(self.frame as u32))
            })
            .and_then(Result::ok);
        own_visibility(&self.document, evaluated.as_ref(), id)
    }
    pub(super) fn layer_visibility(&mut self, id: Id) {
        let visible = self.layer_visibility_value(id);
        if let Some(visible) = visible {
            self.history.commit();
            self.edit(
                "Layer visibility",
                Edit::SetVisible {
                    node: id,
                    visible: !visible,
                },
            );
        }
    }
    pub(super) fn layer_shortcuts(&mut self, ctx: &egui::Context) -> bool {
        if !self.layers_ui.focused || ctx.text_edit_focused() || self.rig_tab {
            return false;
        }
        if ctx.input(|i| i.key_pressed(egui::Key::Escape))
            && egui::DragAndDrop::payload::<Payload>(ctx).is_some()
        {
            egui::DragAndDrop::clear_payload(ctx);
            return true;
        }
        if ctx.input(|i| i.modifiers.command && i.key_pressed(egui::Key::A)) {
            let rows = shell::hierarchy_rows(
                &self.document.root,
                &self.workspace.collapsed,
                &self.workspace.search,
            );
            let query = self.workspace.search.trim().to_lowercase();
            self.layers_ui.selection = rows
                .iter()
                .filter(|r| query.is_empty() || r.1.to_lowercase().contains(&query))
                .map(|r| r.0)
                .filter(|id| *id != self.document.root.id)
                .collect();
            self.selected = self.layers_ui.selection.iter().next_back().copied();
            self.layers_ui.primary = self.selected;
            return true;
        }
        if ctx.input(|i| {
            !i.modifiers.command
                && (i.key_pressed(egui::Key::Delete) || i.key_pressed(egui::Key::Backspace))
        }) {
            self.delete_layer_selection();
            return true;
        }
        false
    }
    pub(super) fn layers(&mut self, ui: &mut egui::Ui) {
        self.sync_layer_selection();
        let max = (ui.available_width() * 0.25).clamp(180., 320.);
        let panel = egui::Panel::left(("hierarchy", self.workspace.layout_epoch))
            .default_size(self.workspace.prefs.left_width.min(max))
            .size_range(180. ..=max)
            .resizable(true)
            .frame(egui::Frame::new().fill(design::PANEL).inner_margin(10))
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.selectable_value(&mut self.rig_tab, false, "Layers");
                    ui.selectable_value(&mut self.rig_tab, true, "Skeleton");
                });
                ui.separator();
                if self.rig_tab {
                    self.bones_panel(ui);
                    return;
                }
                self.layer_panel(ui);
            });
        self.workspace.prefs.left_width = panel.response.rect.width().clamp(180., 320.);
        if ui.input(|i| {
            i.pointer.any_pressed()
                && i.pointer
                    .interact_pos()
                    .is_some_and(|p| !panel.response.rect.contains(p))
        }) {
            self.layers_ui.focused = false;
        }
    }
    pub(super) fn layer_panel(&mut self, ui: &mut egui::Ui) {
        self.sync_layer_selection();
        self.layers_ui.hit.clear();
        self.layers_ui.buttons.clear();
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 2.;
            let r = design::icon_button(ui, Icon::Plus, "New group", false);
            self.layers_ui.buttons.insert("new", r.rect);
            if r.clicked() {
                self.prepare_layer_action();
                let parent = self
                    .selected
                    .filter(|id| {
                        self.document
                            .root
                            .find(*id)
                            .is_some_and(|n| n.children().is_ok())
                    })
                    .or_else(|| {
                        self.selected
                            .and_then(|id| self.document.parent_of(id).map(|p| p.0))
                    })
                    .unwrap_or(self.document.root.id);
                if self.edit(
                    "New group",
                    Edit::NewGroup {
                        parent,
                        name: "New group".into(),
                    },
                ) {
                    self.workspace.collapsed.remove(&parent);
                    self.selected = self
                        .document
                        .root
                        .find(parent)
                        .and_then(|n| n.children().ok())
                        .and_then(|c| c.last())
                        .map(|n| n.id);
                    self.layers_ui.primary = None;
                    self.sync_layer_selection();
                }
            }
            let editable = !self.layers_ui.selection.is_empty()
                && !self.layers_ui.selection.contains(&self.document.root.id);
            ui.add_enabled_ui(editable, |ui| {
                for (name, icon, label) in [
                    ("copy", Icon::Copy, "Duplicate selected layers"),
                    ("up", Icon::Up, "Move selection up"),
                    ("down", Icon::Down, "Move selection down"),
                    ("delete", Icon::Trash, "Delete selected layers"),
                ] {
                    let r = design::icon_button(ui, icon, label, false);
                    self.layers_ui.buttons.insert(name, r.rect);
                    if r.clicked() {
                        self.layer_focus();
                        match name {
                            "copy" => self.duplicate_layer_selection(false),
                            "up" => self.reorder_layer_selection(false),
                            "down" => self.reorder_layer_selection(true),
                            _ => {
                                self.delete_layer_selection();
                            }
                        }
                    }
                }
            });
        });
        let search_response = ui.add(
            egui::TextEdit::singleline(&mut self.workspace.search)
                .hint_text("Filter layers…")
                .desired_width(ui.available_width()),
        );
        self.layers_ui.search_rect = Some(search_response.rect);
        design::summary(
            ui,
            if self.desktop.enabled {
                format!("{} selected", self.layers_ui.selection.len())
            } else {
                format!(
                    "{} selected · Cmd-click / Shift range",
                    self.layers_ui.selection.len()
                )
            },
        );
        let rows = shell::hierarchy_rows(
            &self.document.root,
            &self.workspace.collapsed,
            &self.workspace.search,
        );
        let visible_ids = rows.iter().map(|r| r.0).collect::<Vec<_>>();
        let evaluated = (!self.setup)
            .then(|| {
                self.document
                    .evaluate_frame(FrameTime::frame(self.frame as u32))
            })
            .and_then(Result::ok);
        let payload = egui::DragAndDrop::payload::<Payload>(ui.ctx());
        let pointer = ui.input(|i| i.pointer.interact_pos());
        let released = ui.input(|i| i.pointer.any_released());
        let mut dropped = None;
        let mut drop_hint = None;
        let list_height = (ui.available_height() - 34.).max(50.);
        egui::ScrollArea::vertical().id_salt(("layer-scroll",&self.document.document_id)).auto_shrink([false,false]).max_height(list_height).show(ui,|ui|{
            ui.spacing_mut().item_spacing.y=2.;
            if rows.is_empty(){design::hint(ui,"No matching layers. Clear the filter to see the full scene.");}
            for (id,name,depth,group,base_visible,locked) in rows{
                ui.push_id((&self.document.document_id.clone(),id),|ui|{
                    let visible=own_visibility(&self.document,evaluated.as_ref(),id).unwrap_or(base_visible);
                    let mut effective=evaluated.as_ref().and_then(|f|f.root.find(id)).map_or(visible,|n|n.visible);let mut current=id;while let Some((p,_))=self.document.parent_of(current){effective&=evaluated.as_ref().and_then(|f|f.root.find(p)).or_else(||self.document.root.find(p)).is_some_and(|n|n.visible);current=p;}
                    let inherited=self.document.effective_locked(id)&&!locked;
                    let (rect,_)=ui.allocate_exact_size(Vec2::new(ui.available_width(),28.),Sense::hover());
                    let eye=Rect::from_min_size(Pos2::new(rect.right()-50.,rect.top()+2.),Vec2::splat(24.));let lock=eye.translate(Vec2::new(26.,0.));let indent=(depth as f32*11.).min((eye.left()-rect.left()-66.).max(0.));let arrow=Rect::from_min_size(Pos2::new(rect.left()+indent,rect.top()+4.),Vec2::splat(20.));let body=Rect::from_min_max(Pos2::new(arrow.right()+1.,rect.top()),Pos2::new(eye.left()-3.,rect.bottom()));
                    self.layers_ui.hit.insert(id,Hit{body,eye,lock,arrow,row:rect,visible});
                    let response=ui.interact(body,ui.make_persistent_id("body"),Sense::click_and_drag());
                    if self.layers_ui.selection.contains(&id){ui.painter().rect_filled(rect,4.,Color32::from_rgb(39,65,65));}else if response.hovered(){ui.painter().rect_filled(rect,4.,design::RAISED);}
                    let icon=if group{Icon::Folder}else if self.document.artwork.texts.contains_key(&id){Icon::Text}else if self.document.root.find(id).is_some_and(|n|matches!(n.content,Content::Image{..}|Content::Raster{..})){Icon::Image}else{Icon::Pen};let image_rect=Rect::from_min_size(body.left_center()+Vec2::new(0.,-8.),Vec2::splat(16.));design::paint_icon(ui.painter(),image_rect,icon,if effective{MUTED}else{MUTED.gamma_multiply(0.5)});
                    let label=Rect::from_min_max(Pos2::new(image_rect.right()+4.,rect.top()),body.right_bottom());let mut text=egui::text::LayoutJob::simple_singleline(name.clone(),FontId::proportional(12.),if effective{design::TEXT}else{MUTED});text.wrap.max_width=label.width().max(1.);text.wrap.max_rows=1;text.wrap.break_anywhere=true;text.wrap.overflow_character=Some('…');let galley=ui.painter().layout_job(text);ui.painter().with_clip_rect(label.intersect(ui.clip_rect())).galley(Pos2::new(label.left(),label.center().y-galley.size().y/2.),galley,design::TEXT);
                    response.widget_info(||egui::WidgetInfo::labeled(egui::Role::Button,true,format!("Select layer {name}")));
                    if group && icon_at(ui,arrow,"arrow",if self.workspace.collapsed.contains(&id)&&self.workspace.search.is_empty(){Icon::Next}else{Icon::Down},"Expand / collapse group",true).clicked() && !self.workspace.collapsed.insert(id){self.workspace.collapsed.remove(&id);}
                    if icon_at(ui,eye,"eye",if visible{Icon::Eye}else{Icon::EyeOff},if self.document.effective_locked(id){"Unlock this layer or its parent to change visibility"}else if !effective && visible{"Hide layer · currently hidden by a parent or drawing control"}else if visible{"Hide layer"}else{"Show layer"},!self.document.effective_locked(id)).clicked(){self.layer_focus();self.layer_visibility(id);}
                    if icon_at(ui,lock,"lock",if locked||inherited{Icon::Lock}else{Icon::Unlock},if inherited{"Locked by a parent"}else if locked{"Unlock layer"}else{"Lock layer"},!inherited).clicked(){self.layer_focus();self.history.commit();self.edit("Layer lock",Edit::SetLocked{node:id,locked:!locked});}
                    if response.clicked(){ui.ctx().request_repaint();let (cmd,shift)=ui.input(|i|(i.modifiers.command,i.modifiers.shift));self.select_layer_row(id,cmd,shift,&visible_ids);response.request_focus();}
                    if response.drag_started() && id!=self.document.root.id {
                        if !self.layers_ui.selection.contains(&id){self.select_layer_row(id,false,false,&visible_ids);}self.layer_focus();
                        if !self.rig_test_active() && !self.document.effective_locked(id){response.dnd_set_drag_payload(Payload{owner:self.document.document_id.clone(),nodes:self.layers_ui.selection.clone()});}
                    }
                    response.clone().on_hover_text(format!("{name}\nDrag above/below a row to reorder; drop in a group's middle to move inside."));
                    response.context_menu(|ui|{
                        if !self.layers_ui.selection.contains(&id){self.select_layer_row(id,false,false,&visible_ids);}
                        if ui.button("Layer properties").clicked(){let w=if matches!(self.workspace.prefs.workspace,Workspace::Rig|Workspace::Draw){self.workspace.prefs.workspace}else{Workspace::Animate};self.navigate(w,Page::Properties,false);ui.close();}
                        ui.add_enabled_ui(id!=self.document.root.id,|ui|{
                            if ui.button("Move selection to document root").clicked(){let root=self.document.root.id;let len=self.document.root.children().unwrap().len();self.move_layer_selection(root,len);ui.close();}
                            if ui.button("Duplicate selection").clicked(){self.duplicate_layer_selection(false);ui.close();}
                            if ui.button("Create linked copies").clicked(){self.duplicate_layer_selection(true);ui.close();}
                            if ui.button("Delete selection").clicked(){self.delete_layer_selection();ui.close();}
                        });
                    });
                    if self.selected==Some(id) && self.workspace.reveal_selection{if !ui.clip_rect().contains_rect(rect){response.scroll_to_me(None);}self.workspace.reveal_selection=false;}
                    if let Some(p)=&payload && ui.is_enabled() && pointer.is_some_and(|pos|rect.contains(pos)&&ui.clip_rect().contains(pos)){
                        let pos=pointer.unwrap();let inside=group&&(id==self.document.root.id || (pos.y>rect.top()+7. && pos.y<rect.bottom()-7.));
                        let at=if inside{DropAt{parent:id,boundary:self.document.root.find(id).unwrap().children().unwrap().len()}}else{let (parent,index)=self.document.parent_of(id).unwrap_or((self.document.root.id,0));DropAt{parent,boundary:index+usize::from(pos.y>=rect.center().y)}};
                        let problem=drop_problem(&self.document,p,at);let color=if problem.is_some(){design::ERROR}else{design::TEAL};
                        if inside{ui.painter().rect_stroke(rect,3.,Stroke::new(2.,color),egui::StrokeKind::Inside);}else{let y=if pos.y<rect.center().y{rect.top()}else{rect.bottom()};ui.painter().line_segment([Pos2::new(body.left(),y),Pos2::new(rect.right(),y)],Stroke::new(2.,color));}
                        drop_hint=Some(problem.clone().unwrap_or_else(||format!("Move {} layer(s) {} {name}",p.nodes.len(),if inside{"inside"}else if pos.y<rect.center().y{"above"}else{"below"})));
                        ui.ctx().set_cursor_icon(if problem.is_some(){egui::CursorIcon::NotAllowed}else{egui::CursorIcon::Grabbing});
                        if released{dropped=Some((p.nodes.clone(),at,problem));}
                    }
                });
            }
            if payload.is_some() && let Some(pos)=pointer && ui.clip_rect().contains(pos){if pos.y<ui.clip_rect().top()+18.{ui.scroll_with_delta(Vec2::new(0.,9.));}else if pos.y>ui.clip_rect().bottom()-18.{ui.scroll_with_delta(Vec2::new(0.,-9.));}}
        });
        let (root_rect, _) =
            ui.allocate_exact_size(Vec2::new(ui.available_width(), 28.), Sense::hover());
        self.layers_ui.root_drop = Some(root_rect);
        ui.painter().rect_filled(root_rect, 3., design::BACKGROUND);
        ui.painter().text(
            root_rect.center(),
            egui::Align2::CENTER_CENTER,
            "Drop to document root",
            FontId::proportional(10.),
            MUTED,
        );
        if let Some(p) = &payload
            && ui.is_enabled()
            && pointer.is_some_and(|pos| root_rect.contains(pos))
        {
            let at = DropAt {
                parent: self.document.root.id,
                boundary: self.document.root.children().unwrap().len(),
            };
            let problem = drop_problem(&self.document, p, at);
            ui.painter().rect_stroke(
                root_rect,
                3.,
                Stroke::new(
                    2.,
                    if problem.is_some() {
                        design::ERROR
                    } else {
                        design::TEAL
                    },
                ),
                egui::StrokeKind::Inside,
            );
            if released {
                dropped = Some((p.nodes.clone(), at, problem));
            }
        }
        if let Some((nodes, at, problem)) = dropped {
            ui.ctx().request_repaint();
            egui::DragAndDrop::clear_payload(ui.ctx());
            if let Some(problem) = problem {
                self.message = format!("Cannot move layers: {problem}");
            } else {
                self.layers_ui.selection = nodes;
                self.layers_ui.primary = self.selected;
                self.move_layer_selection(at.parent, at.boundary);
            }
        }
        if let Some(hint) = drop_hint
            && !released
        {
            self.message = hint;
        }
        if ui.input(|i| {
            i.pointer.any_pressed()
                && i.pointer
                    .interact_pos()
                    .is_some_and(|p| ui.max_rect().contains(p))
        }) {
            self.timeline_ui.focused = false;
        }
    }
}
