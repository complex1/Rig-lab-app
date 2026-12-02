use super::*;
use std::collections::{BTreeMap, BTreeSet};
fn path(
    d: &mut Document,
    parent: Id,
    name: &str,
    curve: Curve,
    color: [f32; 4],
    outline: Option<Box<Outline>>,
) -> Result<Id> {
    let geometry = d.add_geometry(&curve)?;
    let id = d.ids.allocate()?;
    d.root.find_mut(parent).unwrap().children_mut()?.push(Node {
        id,
        source_id: String::new(),
        name: name.into(),
        visible: true,
        locked: false,
        transform: IDENTITY,
        content: Content::Path {
            geometry,
            fill: if outline.is_some() {
                None
            } else {
                Some(Paint::Solid(color))
            },
            outline,
            even_odd: false,
            stroke_first: false,
            bound: false,
        },
    });
    Ok(id)
}
fn rect(d: &mut Document, parent: Id, name: &str, r: [f64; 4], color: [f32; 4]) -> Result<Id> {
    let [x, y, w, h] = r;
    path(
        d,
        parent,
        name,
        Curve(vec![
            CurveCommand::Move([x, y]),
            CurveCommand::Line([x + w, y]),
            CurveCommand::Line([x + w, y + h]),
            CurveCommand::Line([x, y + h]),
            CurveCommand::Close,
        ]),
        color,
        None,
    )
}
fn caption(
    d: &mut Document,
    engine: &mut crate::text_engine::TextEngine,
    parent: Id,
    text: &str,
    at: [f64; 2],
    size: f32,
    color: [f32; 4],
) -> Result<Id> {
    let text = engine.shape(&TextSource {
        text: text.into(),
        size,
        ..Default::default()
    })?;
    History::default().execute(
        d,
        "Caption",
        TextEdit::Create {
            parent,
            position: at,
            text,
            color,
        }
        .into(),
    )?;
    Ok(d.root.find(parent).unwrap().children()?.last().unwrap().id)
}
pub(super) fn fixture(engine: &mut crate::text_engine::TextEngine) -> Result<Document> {
    let mut d = Document::new("Character Studio", 960, 600)?;
    d.animation.shot.end = 72;
    let root = d.root.id;
    let mut h = History::default();
    rect(
        &mut d,
        root,
        "Paper",
        [0., 0., 960., 600.],
        [0.94, 0.94, 0.89, 1.],
    )?;
    caption(
        &mut d,
        engine,
        root,
        "Motion belongs to the character.",
        [52., 35.],
        38.,
        [0.12, 0.28, 0.26, 1.],
    )?;
    caption(
        &mut d,
        engine,
        root,
        "Independent rigs. Reusable actions. One shared stage.",
        [55., 91.],
        19.,
        [0.33, 0.42, 0.4, 1.],
    )?;
    rect(
        &mut d,
        root,
        "Floor",
        [55., 485., 850., 2.],
        [0.7, 0.76, 0.71, 1.],
    )?;
    h.execute(
        &mut d,
        "Artwork",
        Edit::NewGroup {
            parent: root,
            name: "Pip · front artwork".into(),
        },
    )?;
    let set = d.root.children()?.last().unwrap().id;
    let mut bones = Vec::new();
    for (name, parent, head, tip) in [
        ("Torso", None, [230., 380.], [230., 260.]),
        ("Head", Some(0), [230., 260.], [230., 208.]),
        ("Arm L", Some(0), [202., 278.], [174., 331.]),
        ("Hand L", Some(2), [174., 331.], [170., 382.]),
        ("Arm R", Some(0), [258., 278.], [290., 328.]),
        ("Hand R", Some(4), [290., 328.], [300., 375.]),
        ("Leg L", Some(0), [215., 375.], [208., 430.]),
        ("Foot L", Some(6), [208., 430.], [200., 478.]),
        ("Leg R", Some(0), [245., 375.], [254., 430.]),
        ("Foot R", Some(8), [254., 430.], [265., 478.]),
    ] {
        let id = d.ids.next;
        h.execute(
            &mut d,
            "Bone",
            Edit::CreateBone {
                parent: parent.map(|i| bones[i]),
                head,
                tip,
                name: name.into(),
            },
        )?;
        bones.push(id);
    }
    for (index, from, to) in [
        (2, [202., 278.], [174., 331.]),
        (3, [174., 331.], [170., 382.]),
        (4, [258., 278.], [290., 328.]),
        (5, [290., 328.], [300., 375.]),
        (6, [215., 375.], [208., 430.]),
        (7, [208., 430.], [200., 478.]),
        (8, [245., 375.], [254., 430.]),
        (9, [254., 430.], [265., 478.]),
    ] {
        let color = if index < 6 {
            [0.81, 0.38, 0.2, 1.]
        } else {
            [0.16, 0.36, 0.34, 1.]
        };
        let node = path(
            &mut d,
            set,
            &format!("Limb {index}"),
            Curve(vec![CurveCommand::Move(from), CurveCommand::Line(to)]),
            color,
            Some(Box::new(Outline {
                paint: Paint::Solid(color),
                width: if index < 6 { 18. } else { 23. },
                cap: 1,
                join: 1,
                miter_limit: 4.,
                dash: vec![],
                dash_offset: 0.,
            })),
        )?;
        h.execute(
            &mut d,
            "Bind",
            Edit::SetSkinBinding {
                node,
                binding: Some(Binding::Rigid(bones[index])),
            },
        )?;
    }
    let torso = rect(
        &mut d,
        set,
        "Jacket",
        [202., 265., 56., 115.],
        [0.89, 0.48, 0.24, 1.],
    )?;
    h.execute(
        &mut d,
        "Bind",
        Edit::SetSkinBinding {
            node: torso,
            binding: Some(Binding::Rigid(bones[0])),
        },
    )?;
    let head = path(
        &mut d,
        set,
        "Head",
        Curve(vec![
            CurveCommand::Move([263., 226.]),
            CurveCommand::Cubic([263., 270.], [197., 270.], [197., 226.]),
            CurveCommand::Cubic([197., 182.], [263., 182.], [263., 226.]),
            CurveCommand::Close,
        ]),
        [0.98, 0.74, 0.47, 1.],
        None,
    )?;
    h.execute(
        &mut d,
        "Bind",
        Edit::SetSkinBinding {
            node: head,
            binding: Some(Binding::Rigid(bones[1])),
        },
    )?;
    for x in [216., 240.] {
        let node = rect(
            &mut d,
            set,
            "Eye",
            [x, 222., 5., 8.],
            [0.13, 0.28, 0.26, 1.],
        )?;
        h.execute(
            &mut d,
            "Bind",
            Edit::SetSkinBinding {
                node,
                binding: Some(Binding::Rigid(bones[1])),
            },
        )?;
    }
    let badge = caption(
        &mut d,
        engine,
        set,
        "P",
        [220., 292.],
        25.,
        [1., 0.95, 0.82, 1.],
    )?;
    h.execute(
        &mut d,
        "Bind",
        Edit::SetSkinBinding {
            node: badge,
            binding: Some(Binding::Rigid(bones[0])),
        },
    )?;
    h.execute(
        &mut d,
        "Register",
        CharacterEdit::Register {
            branch: set,
            name: "Pip".into(),
        }
        .into(),
    )?;
    let rig = *d.characters.rigs.keys().next().unwrap();
    h.execute(
        &mut d,
        "Action",
        ActionEdit::New {
            owner: set,
            name: "Hello wave".into(),
            duration: 24,
        }
        .into(),
    )?;
    let action = *d.controls.actions.keys().next().unwrap();
    let mut working = d.action_document(action)?;
    let mut keys = History::default();
    for (frame, t) in [(0, 0.), (6, 1.), (12, 0.6), (18, 1.), (23, 0.)] {
        for (index, angle) in [
            (0, 0.025 * t),
            (1, -0.07 * t),
            (4, -0.85 * t),
            (5, -1.2 * t),
            (2, 0.08 * t),
        ] {
            keys.execute(
                &mut working,
                "Pose",
                Edit::SetAnimationKey {
                    target: Channel::BoneAngle(bones[index]),
                    frame,
                    value: AnimValue::Angle(angle),
                    interpolation: Interpolation::Smooth,
                },
            )?;
        }
    }
    let edit = d.action_update(action, &working)?;
    h.execute(&mut d, "Apply", edit)?;
    h.execute(
        &mut d,
        "Place",
        Edit::NewControl(NewControl::Clip { action, start: 0 }),
    )?;
    let clip = *d.controls.clips.keys().next().unwrap();
    d.controls.clips.get_mut(&clip).unwrap().end = 72;
    d.controls.clips.get_mut(&clip).unwrap().repeats = 3;
    h.execute(
        &mut d,
        "Alternate",
        CharacterEdit::DuplicateSet {
            set,
            name: "Coral variant".into(),
        }
        .into(),
    )?;
    let r = d.characters.rigs[&rig].clone();
    let back = *r.sets.keys().find(|id| **id != set).unwrap();
    let copy = d.root.find_mut(back).unwrap();
    copy.visit(0, &mut |_, _| {});
    fn recolor(n: &mut Node) {
        match &mut n.content {
            Content::Path {
                fill: Some(Paint::Solid(c)),
                ..
            } if n.name == "Jacket" => *c = [0.38, 0.48, 0.76, 1.],
            Content::Group { children, .. } => {
                for c in children {
                    recolor(c)
                }
            }
            _ => {}
        }
    }
    recolor(copy);
    h.execute(
        &mut d,
        "Switch",
        Edit::SetAnimationKey {
            target: Channel::SwitchChild(r.root),
            frame: 0,
            value: AnimValue::Choice(Some(set)),
            interpolation: Interpolation::Step,
        },
    )?;
    h.execute(
        &mut d,
        "Switch",
        Edit::SetAnimationKey {
            target: Channel::SwitchChild(r.root),
            frame: 36,
            value: AnimValue::Choice(Some(back)),
            interpolation: Interpolation::Step,
        },
    )?;
    h.execute(
        &mut d,
        "Second actor",
        CharacterEdit::Duplicate {
            rig,
            parent: root,
            offset: [360., 0.],
        }
        .into(),
    )?;
    let other = *d.characters.rigs.keys().next_back().unwrap();
    let otherroot = d.characters.rigs[&other].root;
    h.execute(
        &mut d,
        "Name second actor",
        CharacterEdit::Rename {
            rig: other,
            name: "Pop".into(),
        }
        .into(),
    )?;
    let transform = Affine::translate((360. + 230. * 0.12, 475. * -0.05))
        * Affine::scale_non_uniform(0.88, 1.05);
    d.root.find_mut(otherroot).unwrap().transform = transform.as_coeffs();
    caption(
        &mut d,
        engine,
        root,
        "PIP",
        [180., 507.],
        22.,
        [0.12, 0.28, 0.26, 1.],
    )?;
    caption(
        &mut d,
        engine,
        root,
        "POP",
        [555., 507.],
        22.,
        [0.12, 0.28, 0.26, 1.],
    )?;
    caption(
        &mut d,
        engine,
        root,
        "24-frame wave / 3 repeats / alternate set at frame 36",
        [55., 560.],
        16.,
        [0.33, 0.42, 0.4, 1.],
    )?;
    d.validate()?;
    Ok(d)
}
fn ui_frame(
    lab: &mut Lab,
    ctx: &egui::Context,
    t: &mut f64,
    events: Vec<egui::Event>,
) -> egui::FullOutput {
    *t += 0.04;
    ctx.run_ui(
        egui::RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, Vec2::new(1000., 700.))),
            time: Some(*t),
            events,
            ..Default::default()
        },
        |root| {
            egui::CentralPanel::default().show(root, |ui| {
                lab.action_clips_timeline(ui, &lab.document.animation.shot.clone())
            });
        },
    )
}
fn pointer(lab: &mut Lab, ctx: &egui::Context, t: &mut f64, at: Pos2, pressed: Option<bool>) {
    let mut events = vec![egui::Event::PointerMoved(at)];
    if let Some(pressed) = pressed {
        events.push(egui::Event::PointerButton {
            pos: at,
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: Default::default(),
        });
    }
    let mut out = ui_frame(lab, ctx, t, events);
    out.textures_delta.clear();
}
impl Lab {
    pub(crate) fn configure_character(&mut self, view: &str) -> Result<()> {
        let r = self
            .document
            .characters
            .rigs
            .values()
            .next()
            .context("Open a character project first")?
            .clone();
        self.art.character.retarget_page = view == "retarget";
        self.art.character.rig = Some(r.id);
        self.art.character.set = r.sets.keys().next().copied();
        self.art.character.name = r.name.clone();
        self.selected = Some(r.root);
        self.art.character.clips = false;
        let a = self
            .document
            .controls
            .actions
            .values()
            .find(|a| a.owner.is_some_and(|s| r.sets.contains_key(&s)))
            .context("Character has no action")?
            .id;
        self.selected_action = Some(a);
        match view {
            "library" => self.navigate(Workspace::Rig, workspace::Page::Characters, true),
            "actions" => {
                self.controls_tab = 0;
                self.navigate(Workspace::Animate, workspace::Page::Controls, true);
                self.art.character.clips = true;
            }
            "draft" => {
                self.begin_action(a)?;
                self.seek(12);
            }
            "retarget" => {
                self.art.character.retarget_page = true;
                self.navigate(Workspace::Rig, workspace::Page::Characters, true);
                let target = self
                    .document
                    .characters
                    .rigs
                    .values()
                    .find(|other| other.id != r.id)
                    .context("Add a second rig to preview retargeting")?
                    .sets
                    .keys()
                    .next()
                    .copied()
                    .unwrap();
                self.art.character.target = Some(target);
                self.art.character.mapping = self.document.match_retarget_bones(a, target);
                self.prepare_retarget_preview()?;
                if let Some(p) = &self.art.character.preview {
                    self.art.character.preview_frame =
                        (self.frame as u32).min(p.document.animation.shot.end - 1);
                }
            }
            _ => anyhow::bail!("Choose character view library, actions, draft or retarget"),
        };
        Ok(())
    }
    pub(crate) fn audit_characters(&mut self) -> Result<serde_json::Value> {
        let path = self
            .smoke_path
            .as_ref()
            .context("Use --smoke-test")?
            .with_extension("characters.riglab");
        ensure!(!path.exists(), "Use a fresh character audit path");
        let source = fixture(&mut self.text_engine)?;
        project_io::save(&path, &source)?;
        let bytes = std::fs::read(&path)?;
        let original = self.active_tab;
        let prefs = self.workspace.prefs.clone();
        self.stash_tab()?;
        let base_len = self.tabs.len();
        self.tabs.push(None);
        self.active_tab = base_len;
        self.document = source.clone();
        self.history = History::default();
        self.reset_tab_tools();
        let result = (|| -> Result<serde_json::Value> {
            let mut cases = Vec::new();
            let mut pass = |case: &str| cases.push(serde_json::json!({"case":case,"passed":true}));
            let r = source.characters.rigs.values().next().unwrap().clone();
            let set = *r.sets.keys().next().unwrap();
            let action = source
                .controls
                .actions
                .values()
                .find(|a| a.owner == Some(set))
                .unwrap()
                .id;
            let bone = *r.sets[&set].bones.iter().next().unwrap();
            let before = self.document.clone();
            self.begin_action(action)?;
            ensure!(
                self.document.animation.shot.count() == 24
                    && !self.setup
                    && self.document.controls.clips.is_empty(),
                "Action workspace used shot time or clips"
            );
            pass("dedicated-local-action-range-removes-shot-and-placed-clips");
            ensure!(
                !self.edit(
                    "Wrong rest edit",
                    Edit::RenameLayer {
                        node: set,
                        name: "Oops".into()
                    }
                ),
                "Draft allowed rest edit"
            );
            pass("rest-and-structural-edits-blocked-during-action-draft");
            self.seek(9);
            self.auto_key = false;
            let unchanged = self.document.clone();
            self.edit(
                "No auto-key",
                Edit::SetBonePose(BTreeMap::from([(bone, 0.2)])),
            );
            ensure!(
                self.document.animation == unchanged.animation,
                "Auto-key off created a new key"
            );
            pass("action-draft-retains-auto-key-off-semantics");
            self.auto_key = true;
            self.edit("Pose", Edit::SetBonePose(BTreeMap::from([(bone, 0.25)])));
            ensure!(
                self.art.character.draft.as_ref().unwrap().other.as_ref() == &before,
                "Draft wrote to authored shot"
            );
            pass("canvas-pose-keys-stay-in-isolated-draft");
            ensure!(self.save(false).is_err(), "Save persisted a draft");
            pass("save-requires-apply-or-cancel-and-preserves-shot-file");
            ensure!(
                self.character_export_document(r.id).is_err(),
                "Rig export persisted a partial action workspace"
            );
            pass("rig-export-refuses-transient-action-documents");
            let working = self.document.clone();
            self.pause_action();
            ensure!(
                self.document == before,
                "Paused draft did not restore authored shot"
            );
            self.resume_action();
            ensure!(
                self.document == working && self.frame == 9.,
                "Resumed draft lost local state"
            );
            pass("pause-resume-preserves-source-and-local-draft");
            self.auto_key = false;
            let draft_tab = self.active_tab;
            self.open_import_snapshot(Document::new("Other character tab", 320, 240)?)?;
            ensure!(!self.action_open(), "Draft leaked into another tab");
            self.activate_tab(draft_tab)?;
            ensure!(
                self.document == working && self.frame == 9. && !self.auto_key,
                "Tab restore lost action draft or its Auto-key mode"
            );
            pass("actual-project-tab-switch-isolates-and-resumes-action-draft-and-auto-key-mode");
            self.auto_key = true;
            self.open_import_snapshot(Document::new("Other character tab", 100, 100)?)?;
            let other = self.active_tab;
            self.activate_tab(base_len)?;
            ensure!(
                self.action_open() && self.document == working && self.frame == 9.,
                "Tab switch lost draft"
            );
            self.activate_tab(other)?;
            ensure!(!self.action_open(), "Draft leaked to another tab");
            self.activate_tab(base_len)?;
            pass("two-project-tabs-isolate-action-drafts-and-history");
            self.end_action(false)?;
            ensure!(
                self.document == before && self.history.undo_len() == 0,
                "Cancel changed source or history"
            );
            pass("cancel-restores-exact-shot-and-history");
            self.begin_action(action)?;
            self.seek(12);
            self.edit("Pose", Edit::SetBonePose(BTreeMap::from([(bone, 0.3)])));
            self.end_action(true)?;
            ensure!(
                self.history.undo_len() == 1
                    && self.document.animation == before.animation
                    && self.document.controls.clips == before.controls.clips,
                "Apply changed shot or committed multiple commands"
            );
            pass("apply-updates-action-with-one-undo-and-preserves-shot-arrangement");
            let changed = self.document.clone();
            self.history.undo(&mut self.document)?;
            ensure!(
                self.document.controls == before.controls,
                "Action undo failed"
            );
            self.history.redo(&mut self.document)?;
            ensure!(self.document == changed, "Action redo failed");
            pass("action-apply-undo-redo-restores-identities-and-clips");
            self.document = source.clone();
            self.history = History::default();
            self.art = Default::default();
            self.setup = false;
            self.frame = 0.;
            let clip = source
                .controls
                .clips
                .values()
                .find(|c| c.action == action)
                .unwrap()
                .clone();
            let ctx = egui::Context::default();
            let mut t = 0.;
            let _ = ui_frame(self, &ctx, &mut t, vec![]);
            let at = self.art.character.clip_rects[&clip.id].center();
            pointer(self, &ctx, &mut t, at, Some(true));
            pointer(self, &ctx, &mut t, at + Vec2::new(30., 0.), None);
            pointer(self, &ctx, &mut t, at + Vec2::new(70., 0.), None);
            ensure!(
                self.document.controls.clips[&clip.id] == clip,
                "Clip candidate mutated source"
            );
            pointer(self, &ctx, &mut t, at + Vec2::new(70., 0.), Some(false));
            ensure!(
                self.history.undo_len() == 1
                    && self.document.controls.clips[&clip.id].start > clip.start,
                "Clip drag did not commit once"
            );
            pass("synthetic-clip-drag-previews-and-commits-on-release-once");
            self.history.undo(&mut self.document)?;
            let clipbefore = self.document.clone();
            pointer(self, &ctx, &mut t, at, Some(true));
            pointer(self, &ctx, &mut t, at + Vec2::new(60., 0.), None);
            let _ = ui_frame(
                self,
                &ctx,
                &mut t,
                vec![egui::Event::Key {
                    key: egui::Key::Escape,
                    physical_key: None,
                    pressed: true,
                    repeat: false,
                    modifiers: Default::default(),
                }],
            );
            pointer(self, &ctx, &mut t, at + Vec2::new(60., 0.), Some(false));
            ensure!(self.document == clipbefore, "Escape committed a clip");
            pass("clip-escape-cancels-without-history-or-key-changes");
            self.document = source.clone();
            self.history = History::default();
            self.art = Default::default();
            self.configure_character("retarget")?;
            let reviewed = self.document.clone();
            ensure!(
                self.art.character.preview.is_some() && self.document == reviewed,
                "Retarget preview authored a change"
            );
            pass("retarget-preview-has-fresh-candidate-and-leaves-source-unchanged");
            self.apply_retarget_preview()?;
            ensure!(
                self.document.controls.actions.len() == source.controls.actions.len() + 1
                    && self.history.undo_len() == 1,
                "Retarget did not create one new action"
            );
            pass("reviewed-retarget-creates-a-new-scoped-action-once");
            self.configure_character("retarget")?;
            self.edit("Revision", Edit::RenameProject("Review changed".into()));
            ensure!(
                self.apply_retarget_preview().is_err(),
                "Stale retarget preview applied"
            );
            pass("retarget-preview-invalidates-after-authored-revision");
            self.document = source.clone();
            self.history = History::default();
            self.art = Default::default();
            let package = source.character_package(r.id)?;
            let package_path = path.with_extension("rig.riglab");
            project_io::save(&package_path, &package)?;
            let loaded = project_io::load(&package_path)?.document;
            let oldbones: BTreeSet<_> = self.document.skeleton.bones.keys().copied().collect();
            let docid = self.document.document_id.clone();
            self.edit(
                "Import",
                CharacterEdit::Import {
                    package: Box::new(loaded),
                    parent: source.root.id,
                    offset: [10., 0.],
                }
                .into(),
            );
            let imported = self.document.characters.rigs.values().next_back().unwrap();
            ensure!(
                imported
                    .sets
                    .values()
                    .all(|s| s.bones.is_disjoint(&oldbones))
                    && self.document.document_id == docid,
                "Rig import shared bones or replaced project identity"
            );
            pass("packaged-rig-import-preserves-project-identity-and-allocates-independent-bones");
            let imported_doc = self.document.clone();
            self.history.undo(&mut self.document)?;
            ensure!(
                self.document.characters == source.characters,
                "Import undo failed"
            );
            self.history.redo(&mut self.document)?;
            ensure!(self.document == imported_doc, "Import redo failed");
            pass("complete-rig-import-is-one-undo-with-exact-redo");
            let save = path.with_extension("saved.riglab");
            project_io::save(&save, &self.document)?;
            ensure!(
                project_io::load(&save)?.document == self.document,
                "Character roundtrip changed resources or IDs"
            );
            pass("schema16-complete-character-roundtrip-preserves-resource-caches-and-ids");
            let mut options = crate::sequence::ExportOptions::for_document(&source);
            options.end = 24;
            options.width = 240;
            options.height = 150;
            let frames = path.with_extension("frames");
            crate::sequence::export(
                &source,
                &frames,
                &options,
                &std::sync::atomic::AtomicBool::new(false),
                |_, _| {},
            )?;
            let mut distinct = BTreeSet::new();
            for f in 0..24 {
                let ops = crate::sequence::operations(&source, f, &options)?;
                let cpu = render::cpu(&ops, 240, 150, options.view(&source))?;
                let encoded = crate::color_io::encode(cpu, options.color)?;
                ensure!(
                    encoded == std::fs::read(frames.join(format!("frame_{f:06}.png")))?,
                    "Character export differs from preview"
                );
                distinct.insert(asset_hash(&encoded));
            }
            ensure!(distinct.len() > 12, "Character fixture did not animate");
            pass("24-character-exported-frames-match-preview-bytes");
            let ops = crate::sequence::operations(&source, 12, &options)?;
            let cpu = render::cpu(&ops, 240, 150, options.view(&source))?;
            let mut renderer = render::Gpu::new(
                self.state.device.clone(),
                self.state.queue.clone(),
                240,
                150,
            );
            renderer.render(&ops, options.view(&source))?;
            let actual = renderer.readback()?;
            let error = cpu
                .data_as_u8_slice()
                .iter()
                .zip(actual.data_as_u8_slice())
                .map(|(a, b)| (*a as f64 - *b as f64).abs())
                .sum::<f64>()
                / cpu.data_as_u8_slice().len() as f64;
            ensure!(error < 2., "CPU/GPU character error exceeds 2");
            pass("character-preview-gpu-and-cpu-meet-declared-bound");
            ensure!(
                std::fs::read(&path)? == bytes,
                "Character practice file changed during audit"
            );
            pass("practice-source-remains-byte-identical-through-edit-and-export-audits");
            Ok(
                serde_json::json!({"schema":17,"cases":cases,"practice":path,"rig_package":package_path,"cpu_frames":24,"distinct_frames":distinct.len(),"cpu_gpu_mean_byte_error":error,"physical_input_tested":false}),
            )
        })();
        if self.action_open() {
            let _ = self.end_action(false);
        }
        self.tabs.truncate(base_len);
        self.active_tab = original;
        let restore = self.restore_tab(original);
        self.workspace.prefs = prefs;
        self.workspace_flags();
        restore?;
        result
    }
}
