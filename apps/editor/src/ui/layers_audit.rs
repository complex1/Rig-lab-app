use super::*;
use std::collections::BTreeSet;
fn fixture() -> Result<(Document, [Id; 5])> {
    let mut d = crate::drawing::learning_document()?;
    d.name = "Layer Studio".into();
    let mut ribbon = 0;
    let mut orbit = 0;
    d.root.visit(0, &mut |n, _| {
        if n.name == "Ribbon" {
            ribbon = n.id;
        }
        if n.name == "Orbit" {
            orbit = n.id;
        }
    });
    let root = d.root.id;
    let mut h = History::default();
    let mut groups = Vec::new();
    for name in ["Character", "Props", "Details"] {
        h.execute(
            &mut d,
            "Group",
            Edit::NewGroup {
                parent: root,
                name: name.into(),
            },
        )?;
        groups.push(d.root.children()?.last().unwrap().id);
    }
    for (i, node) in [ribbon, orbit].into_iter().enumerate() {
        h.execute(
            &mut d,
            "Inside",
            Edit::ReparentLayer {
                node,
                parent: groups[0],
                index: i,
            },
        )?;
    }
    d.root.find_mut(groups[1]).unwrap().transform = Affine::translate((20., 30.)).as_coeffs();
    let mut parent = groups[2];
    for i in 0..8 {
        h.execute(
            &mut d,
            "Deep group",
            Edit::NewGroup {
                parent,
                name: format!("Nested {i}"),
            },
        )?;
        parent = d.root.find(parent).unwrap().children()?.last().unwrap().id;
    }
    d.validate()?;
    Ok((d, [ribbon, orbit, groups[0], groups[1], parent]))
}
fn tick(
    lab: &mut Lab,
    ctx: &egui::Context,
    time: &mut f64,
    mut events: Vec<egui::Event>,
    modifiers: egui::Modifiers,
) {
    *time += 0.05;
    events.insert(0, egui::Event::ModifiersChanged(modifiers));
    let mut output = ctx.run_ui(
        egui::RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, Vec2::new(230., 1150.))),
            time: Some(*time),
            events,
            ..Default::default()
        },
        |ui| {
            lab.layer_shortcuts(ui.ctx());
            lab.sync_tree_selection();
            lab.layer_panel(ui);
        },
    );
    output.textures_delta.clear();
}
fn click(
    lab: &mut Lab,
    ctx: &egui::Context,
    time: &mut f64,
    pos: Pos2,
    modifiers: egui::Modifiers,
) {
    for pressed in [true, false] {
        tick(
            lab,
            ctx,
            time,
            vec![
                egui::Event::PointerMoved(pos),
                egui::Event::PointerButton {
                    pos,
                    button: egui::PointerButton::Primary,
                    pressed,
                    modifiers,
                },
            ],
            modifiers,
        );
    }
    tick(lab, ctx, time, vec![], modifiers);
}
fn drag(lab: &mut Lab, ctx: &egui::Context, time: &mut f64, from: Pos2, to: Pos2) {
    let m = egui::Modifiers::default();
    tick(
        lab,
        ctx,
        time,
        vec![
            egui::Event::PointerMoved(from),
            egui::Event::PointerButton {
                pos: from,
                button: egui::PointerButton::Primary,
                pressed: true,
                modifiers: m,
            },
        ],
        m,
    );
    tick(
        lab,
        ctx,
        time,
        vec![egui::Event::PointerMoved(from + Vec2::new(10., 0.))],
        m,
    );
    tick(lab, ctx, time, vec![egui::Event::PointerMoved(to)], m);
    tick(
        lab,
        ctx,
        time,
        vec![egui::Event::PointerButton {
            pos: to,
            button: egui::PointerButton::Primary,
            pressed: false,
            modifiers: m,
        }],
        m,
    );
    tick(lab, ctx, time, vec![], m);
}
fn key(
    lab: &mut Lab,
    ctx: &egui::Context,
    time: &mut f64,
    key: egui::Key,
    modifiers: egui::Modifiers,
) {
    tick(
        lab,
        ctx,
        time,
        vec![egui::Event::Key {
            key,
            physical_key: Some(key),
            pressed: true,
            repeat: false,
            modifiers,
        }],
        modifiers,
    );
    tick(
        lab,
        ctx,
        time,
        vec![egui::Event::Key {
            key,
            physical_key: Some(key),
            pressed: false,
            repeat: false,
            modifiers,
        }],
        modifiers,
    );
}
fn reset(lab: &mut Lab, source: &Document) {
    lab.document = source.clone();
    lab.history = History::default();
    lab.selected = None;
    lab.layers_ui = Default::default();
    lab.workspace.collapsed.clear();
    lab.workspace.search.clear();
    lab.workspace.reveal_selection = false;
    lab.setup = true;
    lab.auto_key = true;
    lab.frame = 12.;
    lab.rig_tab = false;
    lab.tool = Tool::Select;
    lab.workspace.prefs.workspace = Workspace::Draw;
    lab.workspace.prefs.page = workspace::Page::Properties;
}
impl Lab {
    pub(crate) fn audit_layers(&mut self) -> Result<serde_json::Value> {
        let original = (
            self.document.clone(),
            std::mem::take(&mut self.history),
            std::mem::take(&mut self.layers_ui),
            self.selected,
            self.setup,
            self.auto_key,
            self.frame,
            self.rig_tab,
            self.tool,
            self.workspace.prefs.clone(),
            std::mem::take(&mut self.workspace.collapsed),
            std::mem::take(&mut self.workspace.search),
            self.workspace.last_selection,
            self.workspace.reveal_selection,
            self.file.clone(),
            self.saved_fingerprint.clone(),
            std::mem::replace(&mut self.tabs, vec![None]),
            self.active_tab,
            self.message.clone(),
        );
        let result = (|| -> Result<serde_json::Value> {
            let (source, [leaf, other, group, target, deep]) = fixture()?;
            let root = source.root.id;
            let package = self
                .smoke_path
                .as_ref()
                .context("Layer audit requires smoke-test")?
                .with_extension("layers.riglab");
            ensure!(!package.exists(), "Use a new audit path");
            project_io::save(&package, &source)?;
            let bytes = std::fs::read(&package)?;
            let ctx = egui::Context::default();
            let mut time = 0.;
            let none = egui::Modifiers::default();
            let cmd = egui::Modifiers {
                command: true,
                mac_cmd: true,
                ..Default::default()
            };
            let shift = egui::Modifiers {
                shift: true,
                ..Default::default()
            };
            let mut cases = Vec::new();
            let mut pass = |name: &str| cases.push(serde_json::json!({"case":name,"passed":true}));
            reset(self, &source);
            tick(self, &ctx, &mut time, vec![], none);
            let body = self.layers_ui.hit[&leaf].body.center();
            click(self, &ctx, &mut time, body, none);
            ensure!(
                self.selected == Some(leaf) && self.layers_ui.selection == BTreeSet::from([leaf]),
                "Row click did not select its layer"
            );
            pass("row-click-selects-and-enables-layer-actions");
            let eye = self.layers_ui.hit[&leaf].eye.center();
            click(self, &ctx, &mut time, eye, none);
            ensure!(
                !self.document.root.find(leaf).unwrap().visible
                    && !self.layers_ui.hit[&leaf].visible,
                "Setup eye did not hide/update icon"
            );
            click(self, &ctx, &mut time, eye, none);
            ensure!(
                self.document.root.find(leaf).unwrap().visible && self.layers_ui.hit[&leaf].visible,
                "Setup eye could not reopen layer"
            );
            pass("same-eye-button-hides-and-shows-with-updated-icon");
            self.setup = false;
            self.history = History::default();
            tick(self, &ctx, &mut time, vec![], none);
            let eye = self.layers_ui.hit[&leaf].eye.center();
            click(self, &ctx, &mut time, eye, none);
            ensure!(
                self.document.root.find(leaf).unwrap().visible
                    && !self.layers_ui.hit[&leaf].visible,
                "Animated eye read setup visibility instead of current key"
            );
            click(self, &ctx, &mut time, eye, none);
            ensure!(
                self.layers_ui.hit[&leaf].visible,
                "Animated hidden layer could not be shown"
            );
            pass("animated-eye-toggles-evaluated-visibility-both-ways");
            self.auto_key = false;
            click(self, &ctx, &mut time, eye, none);
            ensure!(
                !self.layers_ui.hit[&leaf].visible,
                "Existing manual visibility key did not change"
            );
            self.frame = 13.;
            tick(self, &ctx, &mut time, vec![], none);
            let before = self.document.clone();
            click(self, &ctx, &mut time, eye, none);
            ensure!(
                self.document == before && self.message.contains("Auto-key"),
                "Missing-key policy did not explain refusal"
            );
            pass("visibility-keeps-auto-key-and-existing-key-policy");
            reset(self, &source);
            self.history.execute(
                &mut self.document,
                "Switch",
                Edit::NewControl(NewControl::Switch { group }),
            )?;
            self.setup = false;
            self.auto_key = true;
            tick(self, &ctx, &mut time, vec![], none);
            ensure!(
                !self
                    .document
                    .evaluate_frame(FrameTime::frame(12))?
                    .root
                    .find(other)
                    .unwrap()
                    .visible
                    && self.layers_ui.hit[&other].visible,
                "Control suppression was mistaken for the layer's own visibility"
            );
            let eye = self.layers_ui.hit[&other].eye.center();
            click(self, &ctx, &mut time, eye, none);
            ensure!(
                !self.layers_ui.hit[&other].visible,
                "Could not hide a switch-suppressed layer"
            );
            click(self, &ctx, &mut time, eye, none);
            ensure!(
                self.layers_ui.hit[&other].visible,
                "Switch-suppressed eye could not reopen"
            );
            pass("switch-suppression-does-not-trap-the-layer-eye-toggle");

            reset(self, &source);
            tick(self, &ctx, &mut time, vec![], none);
            let eye = self.layers_ui.hit[&deep].eye;
            let lock = self.layers_ui.hit[&deep].lock;
            ensure!(
                eye.right() < 230. && lock.right() <= 230. && eye.width() == 24.,
                "Deep row controls overflow"
            );
            click(self, &ctx, &mut time, eye.center(), none);
            ensure!(
                !self.document.root.find(deep).unwrap().visible,
                "Deep eye was not clickable"
            );
            let lock = self.layers_ui.hit[&deep].lock.center();
            click(self, &ctx, &mut time, lock, none);
            ensure!(
                self.document.root.find(deep).unwrap().locked,
                "Deep lock failed"
            );
            click(self, &ctx, &mut time, lock, none);
            ensure!(
                !self.document.root.find(deep).unwrap().locked,
                "Deep unlock failed"
            );
            pass("deep-hierarchy-eye-and-lock-remain-in-panel-and-clickable");
            reset(self, &source);
            tick(self, &ctx, &mut time, vec![], none);
            let arrow = self.layers_ui.hit[&group].arrow.center();
            click(self, &ctx, &mut time, arrow, none);
            ensure!(
                !self.layers_ui.hit.contains_key(&leaf),
                "Group disclosure did not collapse children"
            );
            click(self, &ctx, &mut time, arrow, none);
            ensure!(
                self.layers_ui.hit.contains_key(&leaf) && self.history.undo_len() == 0,
                "Group disclosure could not reopen without authoring"
            );
            pass("group-disclosure-can-close-and-reopen-without-editing");

            reset(self, &source);
            tick(self, &ctx, &mut time, vec![], none);
            let p = self.layers_ui.hit[&leaf].body.center();
            click(self, &ctx, &mut time, p, none);
            let p = self.layers_ui.hit[&other].body.center();
            click(self, &ctx, &mut time, p, cmd);
            ensure!(
                self.layers_ui.selection == BTreeSet::from([leaf, other]),
                "Cmd-click did not multi-select"
            );
            click(self, &ctx, &mut time, p, cmd);
            ensure!(
                self.layers_ui.selection == BTreeSet::from([leaf]),
                "Cmd-click did not toggle selection"
            );
            pass("command-click-adds-and-removes-individual-layers");
            let p = self.layers_ui.hit[&other].body.center();
            click(self, &ctx, &mut time, p, shift);
            ensure!(
                self.layers_ui.selection == BTreeSet::from([leaf, other]),
                "Shift range failed"
            );
            pass("shift-click-selects-visible-row-range");
            self.workspace.search = "Ribbon".into();
            tick(self, &ctx, &mut time, vec![], none);
            key(self, &ctx, &mut time, egui::Key::A, cmd);
            ensure!(
                self.layers_ui.selection.contains(&leaf)
                    && !self.layers_ui.selection.contains(&other)
                    && !self.layers_ui.selection.contains(&root),
                "Select-all ignored visible filter/root guard"
            );
            pass("command-a-selects-filtered-visible-layers-without-root");
            reset(self, &source);
            tick(self, &ctx, &mut time, vec![], none);
            let from = self.layers_ui.hit[&leaf].body.center();
            let to = self.layers_ui.hit[&target].row.center();
            let before = self.document.clone();
            let world = self.document.world_transform(leaf)?;
            drag(self, &ctx, &mut time, from, to);
            ensure!(
                self.document.parent_of(leaf).unwrap().0 == target,
                "Native drag did not insert into group: {}",
                self.message
            );
            ensure!(
                self.document.world_transform(leaf)? == world && self.history.undo_len() == 1,
                "Move changed setup placement or undo count"
            );
            let moved = self.document.clone();
            self.history.undo(&mut self.document)?;
            ensure!(self.document == before, "Move undo differed");
            self.history.redo(&mut self.document)?;
            ensure!(self.document == moved, "Move redo differed");
            pass("drag-into-group-preserves-placement-with-single-undo-redo");
            tick(self, &ctx, &mut time, vec![], none);
            let from = self.layers_ui.hit[&leaf].body.center();
            let to = self.layers_ui.root_drop.unwrap().center();
            drag(self, &ctx, &mut time, from, to);
            ensure!(
                self.document.parent_of(leaf).unwrap().0 == root,
                "Root drop did not move out"
            );
            pass("root-drop-moves-layer-out-of-group");
            reset(self, &source);
            tick(self, &ctx, &mut time, vec![], none);
            let from = self.layers_ui.hit[&other].body.center();
            let to = self.layers_ui.hit[&leaf].row.center_top() + Vec2::new(0., 2.);
            drag(self, &ctx, &mut time, from, to);
            ensure!(
                self.document.parent_of(other).unwrap().1 == 0,
                "Drop-before did not reorder siblings"
            );
            pass("drag-between-rows-reorders-siblings");
            reset(self, &source);
            tick(self, &ctx, &mut time, vec![], none);
            let p = self.layers_ui.hit[&leaf].body.center();
            click(self, &ctx, &mut time, p, none);
            let p = self.layers_ui.hit[&other].body.center();
            click(self, &ctx, &mut time, p, cmd);
            let from = self.layers_ui.hit[&leaf].body.center();
            let to = self.layers_ui.hit[&target].row.center();
            drag(self, &ctx, &mut time, from, to);
            ensure!(
                self.document
                    .root
                    .find(target)
                    .unwrap()
                    .children()?
                    .iter()
                    .map(|n| n.id)
                    .collect::<Vec<_>>()
                    == vec![leaf, other],
                "Multi-drag lost selection/order"
            );
            ensure!(
                self.history.undo_len() == 1,
                "Multi-drag was multiple undo entries"
            );
            pass("multi-drag-moves-selection-in-document-order-atomically");
            reset(self, &source);
            tick(self, &ctx, &mut time, vec![], none);
            let p = self.layers_ui.hit[&leaf].body.center();
            click(self, &ctx, &mut time, p, none);
            let button = self.layers_ui.buttons["down"].center();
            click(self, &ctx, &mut time, button, none);
            ensure!(
                self.document.parent_of(leaf).unwrap().1 == 1,
                "Move-down button did not reorder"
            );
            let button = self.layers_ui.buttons["up"].center();
            click(self, &ctx, &mut time, button, none);
            ensure!(
                self.document == source && self.history.undo_len() == 2,
                "Move-up button did not restore sibling order"
            );
            click(self, &ctx, &mut time, button, none);
            ensure!(
                self.history.undo_len() == 2,
                "Boundary reorder created an undo entry"
            );
            pass("up-down-buttons-reorder-and-ignore-boundary-noops");
            reset(self, &source);
            tick(self, &ctx, &mut time, vec![], none);
            let p = self.layers_ui.hit[&leaf].body.center();
            click(self, &ctx, &mut time, p, none);
            let p = self.layers_ui.hit[&other].body.center();
            click(self, &ctx, &mut time, p, cmd);
            let button = self.layers_ui.buttons["copy"].center();
            click(self, &ctx, &mut time, button, none);
            ensure!(
                self.layers_ui.selection.len() == 2
                    && !self.layers_ui.selection.contains(&leaf)
                    && self.history.undo_len() == 1,
                "Copy button did not duplicate/select both layers atomically"
            );
            let copied = self.document.clone();
            self.history.undo(&mut self.document)?;
            let mut undone = self.document.clone();
            undone.ids = source.ids.clone();
            ensure!(undone == source, "Duplicate undo lost original content");
            self.history.redo(&mut self.document)?;
            ensure!(self.document == copied, "Duplicate redo changed copy IDs");
            pass("duplicate-button-copies-selection-with-one-undo-redo");
            reset(self, &source);
            tick(self, &ctx, &mut time, vec![], none);
            let p = self.layers_ui.hit[&group].body.center();
            click(self, &ctx, &mut time, p, none);
            let p = self.layers_ui.hit[&leaf].body.center();
            click(self, &ctx, &mut time, p, cmd);
            let button = self.layers_ui.buttons["delete"].center();
            click(self, &ctx, &mut time, button, none);
            ensure!(
                self.document.root.find(group).is_none()
                    && self.document.root.find(leaf).is_none()
                    && self.history.undo_len() == 1,
                "Parent/child selection was deleted twice or failed"
            );
            self.history.undo(&mut self.document)?;
            ensure!(
                self.document == source,
                "Group deletion undo lost descendants/resources"
            );
            pass("parent-and-child-multi-delete-removes-subtree-once");

            reset(self, &source);
            tick(self, &ctx, &mut time, vec![], none);
            let from = self.layers_ui.hit[&group].body.center();
            let to = self.layers_ui.hit[&leaf].row.center();
            let before = self.document.clone();
            drag(self, &ctx, &mut time, from, to);
            ensure!(
                self.document == before && self.history.undo_len() == 0,
                "Cycle drop changed document"
            );
            pass("invalid-cycle-drop-leaves-document-and-history-unchanged");
            reset(self, &source);
            self.document.root.find_mut(target).unwrap().locked = true;
            tick(self, &ctx, &mut time, vec![], none);
            let from = self.layers_ui.hit[&leaf].body.center();
            let to = self.layers_ui.hit[&target].row.center();
            let before = self.document.clone();
            drag(self, &ctx, &mut time, from, to);
            ensure!(
                self.document == before && self.history.undo_len() == 0,
                "Locked destination accepted drop"
            );
            pass("locked-destination-drop-is-rejected-without-partial-move");
            reset(self, &source);
            tick(self, &ctx, &mut time, vec![], none);
            let p = self.layers_ui.hit[&leaf].body.center();
            click(self, &ctx, &mut time, p, none);
            let delete = self.layers_ui.buttons["delete"].center();
            click(self, &ctx, &mut time, delete, none);
            ensure!(
                self.document.root.find(leaf).is_none() && self.history.undo_len() == 1,
                "Trash button did not delete layer"
            );
            self.history.undo(&mut self.document)?;
            ensure!(self.document == source, "Trash undo failed");
            pass("trash-button-deletes-selected-layer-and-undo-restores-it");
            reset(self, &source);
            self.setup = false;
            self.auto_key = false;
            tick(self, &ctx, &mut time, vec![], none);
            let p = self.layers_ui.hit[&leaf].body.center();
            click(self, &ctx, &mut time, p, none);
            let p = self.layers_ui.hit[&other].body.center();
            click(self, &ctx, &mut time, p, cmd);
            key(self, &ctx, &mut time, egui::Key::Backspace, none);
            ensure!(
                self.document.root.find(leaf).is_none()
                    && self.document.root.find(other).is_none()
                    && self.history.undo_len() == 1,
                "Animate multi-delete key failed"
            );
            self.history.undo(&mut self.document)?;
            ensure!(self.document == source, "Multi-delete undo lost content");
            pass("keyboard-multi-delete-works-in-animate-with-single-undo");
            reset(self, &source);
            tick(self, &ctx, &mut time, vec![], none);
            let p = self.layers_ui.hit[&leaf].body.center();
            click(self, &ctx, &mut time, p, none);
            let p = self.layers_ui.search_rect.unwrap().center();
            click(self, &ctx, &mut time, p, none);
            key(self, &ctx, &mut time, egui::Key::Backspace, none);
            ensure!(
                self.document == source,
                "Deleting search text deleted artwork"
            );
            pass("typing-focus-protects-layer-selection-from-delete-shortcut");
            reset(self, &source);
            self.file = Some(package.clone());
            self.saved_fingerprint = Some(project_io::fingerprint(&package)?);
            self.active_tab = 0;
            self.layers_ui.selection = BTreeSet::from([leaf, other]);
            self.selected = Some(leaf);
            self.layers_ui.primary = Some(leaf);
            self.layers_ui.owner = source.document_id.clone();
            self.open_intent_tab(Intent::New)?;
            ensure!(
                self.layers_ui.selection.is_empty(),
                "New tab inherited layer selection"
            );
            self.activate_tab(0)?;
            ensure!(
                self.layers_ui.selection == BTreeSet::from([leaf, other]),
                "Tab return lost multi-selection"
            );
            pass("layer-multi-selection-follows-project-tabs");
            ensure!(
                std::fs::read(&package)? == bytes,
                "Layer audit altered source file"
            );
            self.document.validate()?;
            pass("source-project-and-authored-resources-remain-valid");
            Ok(
                serde_json::json!({"version":env!("CARGO_PKG_VERSION"),"schema":17,"cases":cases,"practice_project":package,"source_file_unchanged":true,"synthetic_pointer_and_keyboard":true,"physical_input_tested":false}),
            )
        })();
        (
            self.document,
            self.history,
            self.layers_ui,
            self.selected,
            self.setup,
            self.auto_key,
            self.frame,
            self.rig_tab,
            self.tool,
            self.workspace.prefs,
            self.workspace.collapsed,
            self.workspace.search,
            self.workspace.last_selection,
            self.workspace.reveal_selection,
            self.file,
            self.saved_fingerprint,
            self.tabs,
            self.active_tab,
            self.message,
        ) = original;
        self.refresh_pose();
        result
    }
}
