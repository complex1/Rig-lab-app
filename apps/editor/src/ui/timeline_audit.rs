use super::*;
use crate::timeline::{self, View};
use std::collections::BTreeSet;
use timeline_ui::{GraphPlot, KeyHit};

#[derive(Clone, Copy)]
enum Surface {
    Keys([Id; 3]),
    Value(Id),
    Ease(Id, Id),
}
#[derive(Clone, Copy, PartialEq)]
enum Finish {
    Release,
    Escape,
    Return,
}
struct Gesture {
    start: Pos2,
    end: Pos2,
    modifiers: egui::Modifiers,
    finish: Finish,
}

fn tick(
    lab: &mut Lab,
    ctx: &egui::Context,
    time: &mut f64,
    surface: Surface,
    mut events: Vec<egui::Event>,
    modifiers: egui::Modifiers,
) -> Result<()> {
    *time += 0.02;
    events.insert(0, egui::Event::ModifiersChanged(modifiers));
    ctx.run_ui(
        egui::RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, Vec2::new(800., 400.))),
            time: Some(*time),
            events,
            ..Default::default()
        },
        |root_ui| {
            lab.shortcuts(root_ui.ctx());
            egui::CentralPanel::default().show(root_ui, |ui| {
                let plot = Rect::from_min_max(Pos2::new(100., 50.), Pos2::new(700., 250.));
                let response = ui.allocate_rect(
                    Rect::from_min_size(Pos2::ZERO, Vec2::new(800., 400.)),
                    Sense::click_and_drag(),
                );
                let view = View {
                    start: 0.,
                    end: 60.,
                };
                match surface {
                    Surface::Keys(ids) => {
                        let mut hits = Vec::new();
                        for (row, id) in ids.into_iter().enumerate() {
                            for key in &lab.document.animation.tracks[&id].keys {
                                let x = 100. + key.frame as f32 * 10.;
                                hits.push(KeyHit {
                                    id: key.id,
                                    track: id,
                                    frame: key.frame,
                                    position: Pos2::new(x, 80. + row as f32 * 30.),
                                });
                                if row < 2 {
                                    hits.push(KeyHit {
                                        id: key.id,
                                        track: id,
                                        frame: key.frame,
                                        position: Pos2::new(x, 50.),
                                    });
                                }
                            }
                        }
                        lab.timeline_key_input(ui, &response, &hits, plot, view);
                    }
                    Surface::Value(id) => {
                        let track = lab.document.animation.tracks[&id].clone();
                        lab.graph_value_input(
                            ui,
                            &response,
                            &track,
                            GraphPlot {
                                rect: plot,
                                view,
                                low: 0.,
                                high: 1000.,
                            },
                        );
                    }
                    Surface::Ease(id, key) => {
                        let k = lab.document.animation.tracks[&id]
                            .keys
                            .iter()
                            .find(|k| k.id == key)
                            .unwrap();
                        let curve =
                            lab.timeline_ui
                                .ease_drag
                                .map(|d| d.curve)
                                .unwrap_or_else(|| match k.interpolation {
                                    Interpolation::Bezier(c) => c,
                                    _ => CurveEase::default(),
                                });
                        lab.graph_ease_input(
                            ui,
                            &response,
                            key,
                            curve,
                            GraphPlot {
                                rect: plot,
                                view: View { start: 0., end: 1. },
                                low: -0.15,
                                high: 1.15,
                            },
                        );
                    }
                }
            });
        },
    )
    .drop_without_applying_deltas();
    Ok(())
}
fn click(lab: &mut Lab, surface: Surface, pos: Pos2, modifiers: egui::Modifiers) -> Result<()> {
    let ctx = egui::Context::default();
    let mut time = 0.;
    tick(lab, &ctx, &mut time, surface, vec![], modifiers)?;
    tick(
        lab,
        &ctx,
        &mut time,
        surface,
        vec![
            egui::Event::PointerMoved(pos),
            egui::Event::PointerButton {
                pos,
                button: egui::PointerButton::Primary,
                pressed: true,
                modifiers,
            },
        ],
        modifiers,
    )?;
    tick(
        lab,
        &ctx,
        &mut time,
        surface,
        vec![egui::Event::PointerButton {
            pos,
            button: egui::PointerButton::Primary,
            pressed: false,
            modifiers,
        }],
        modifiers,
    )
}
fn drag(lab: &mut Lab, surface: Surface, g: Gesture) -> Result<()> {
    let ctx = egui::Context::default();
    let mut time = 0.;
    let m = g.modifiers;
    tick(lab, &ctx, &mut time, surface, vec![], m)?;
    tick(
        lab,
        &ctx,
        &mut time,
        surface,
        vec![
            egui::Event::PointerMoved(g.start),
            egui::Event::PointerButton {
                pos: g.start,
                button: egui::PointerButton::Primary,
                pressed: true,
                modifiers: m,
            },
        ],
        m,
    )?;
    tick(
        lab,
        &ctx,
        &mut time,
        surface,
        vec![egui::Event::PointerMoved(g.start + (g.end - g.start) * 0.4)],
        m,
    )?;
    tick(
        lab,
        &ctx,
        &mut time,
        surface,
        vec![egui::Event::PointerMoved(g.end)],
        m,
    )?;
    if g.finish == Finish::Return {
        tick(
            lab,
            &ctx,
            &mut time,
            surface,
            vec![egui::Event::PointerMoved(g.start)],
            m,
        )?;
    }
    if g.finish == Finish::Escape {
        tick(
            lab,
            &ctx,
            &mut time,
            surface,
            vec![egui::Event::Key {
                key: egui::Key::Escape,
                physical_key: None,
                pressed: true,
                repeat: false,
                modifiers: m,
            }],
            m,
        )?;
    }
    let end = if g.finish == Finish::Return {
        g.start
    } else {
        g.end
    };
    tick(
        lab,
        &ctx,
        &mut time,
        surface,
        vec![egui::Event::PointerButton {
            pos: end,
            button: egui::PointerButton::Primary,
            pressed: false,
            modifiers: Default::default(),
        }],
        Default::default(),
    )
}
fn reset(lab: &mut Lab, source: &Document, position: Id) {
    lab.document = source.clone();
    lab.history = History::default();
    lab.timeline_ui = Default::default();
    lab.timeline_ui.focused = true;
    lab.selected_keys.clear();
    lab.active_track = Some(position);
    lab.key_drag = None;
    lab.key_snap = 1;
    lab.graph_component = 0;
    lab.setup = false;
    lab.auto_key = true;
    lab.playing = false;
    lab.selected = source.animation.tracks[&position].target.node();
    lab.rig_tab = false;
    lab.frame = 12.;
}

impl Lab {
    pub(crate) fn audit_timeline(&mut self) -> Result<serde_json::Value> {
        let original = (
            self.document.clone(),
            std::mem::take(&mut self.history),
            std::mem::take(&mut self.timeline_ui),
            self.selected,
            self.selected_bone,
            self.selected_point,
            self.selected_keys.clone(),
            self.active_track,
            self.key_drag,
            self.setup,
            self.frame,
            self.auto_key,
            self.rig_tab,
            self.key_snap,
            self.graph_component,
            self.workspace.selected_tracks,
            self.show_graph,
            self.message.clone(),
        );
        let result = (|| -> Result<serde_json::Value> {
            let source = timeline::learning_document()?;
            let node=source.animation.tracks.values().find_map(|t|matches!(t.target,Channel::LayerPosition(id) if source.root.find(id).is_some_and(|n|n.source_id=="timeline-parcel")).then(||t.target.node().unwrap())).context("Practice position missing")?;
            let position = source
                .animation
                .track(&Channel::LayerPosition(node))
                .unwrap()
                .id;
            let rotation = source
                .animation
                .track(&Channel::LayerRotation(node))
                .unwrap()
                .id;
            let bone = source
                .animation
                .tracks
                .values()
                .find(|t| matches!(t.target, Channel::BoneAngle(_)))
                .unwrap()
                .id;
            let ids = [position, rotation, bone];
            let keys = Surface::Keys(ids);
            let key = source.animation.tracks[&position].keys[1].id;
            let key24 = source.animation.tracks[&position].keys[2].id;
            let rot_key = source.animation.tracks[&rotation].keys[1].id;
            let rot_key24 = source.animation.tracks[&rotation].keys[2].id;
            let mut cases = Vec::new();
            let mut passed =
                |name: &str| cases.push(serde_json::json!({"case":name,"passed":true}));
            reset(self, &source, position);
            self.workspace.selected_tracks = false;
            let package = self
                .smoke_path
                .as_ref()
                .context("Audit needs smoke path")?
                .with_extension("timeline.riglab");
            project_io::save(&package, &source)?;
            click(self, keys, Pos2::new(220., 80.), Default::default())?;
            ensure!(
                self.selected_keys == BTreeSet::from([key]),
                "Single key click failed"
            );
            click(
                self,
                keys,
                Pos2::new(340., 80.),
                egui::Modifiers {
                    shift: true,
                    ..Default::default()
                },
            )?;
            ensure!(
                self.selected_keys == BTreeSet::from([key, key24]),
                "Shift did not add a key"
            );
            click(
                self,
                keys,
                Pos2::new(220., 80.),
                egui::Modifiers {
                    command: true,
                    mac_cmd: true,
                    ..Default::default()
                },
            )?;
            ensure!(
                self.selected_keys == BTreeSet::from([key24])
                    && self.document == source
                    && !self.history.is_dirty(),
                "Toggle selection changed authored data"
            );
            passed("click-add-toggle-selection-without-authored-edits");

            reset(self, &source, position);
            drag(
                self,
                keys,
                Gesture {
                    start: Pos2::new(200., 65.),
                    end: Pos2::new(360., 125.),
                    modifiers: Default::default(),
                    finish: Finish::Release,
                },
            )?;
            ensure!(
                self.selected_keys == BTreeSet::from([key, key24, rot_key, rot_key24])
                    && self.document == source,
                "Marquee did not select across channel rows"
            );
            passed("marquee-selects-multiple-channels");
            drag(
                self,
                keys,
                Gesture {
                    start: Pos2::new(220., 80.),
                    end: Pos2::new(280., 80.),
                    modifiers: Default::default(),
                    finish: Finish::Release,
                },
            )?;
            ensure!(
                self.history.undo_len() == 1,
                "Multi-key drag made multiple undo entries"
            );
            for id in [key, key24, rot_key, rot_key24] {
                let moved = self
                    .document
                    .animation
                    .tracks
                    .values()
                    .flat_map(|t| &t.keys)
                    .find(|k| k.id == id)
                    .unwrap();
                let old = source
                    .animation
                    .tracks
                    .values()
                    .flat_map(|t| &t.keys)
                    .find(|k| k.id == id)
                    .unwrap();
                ensure!(
                    moved.frame == old.frame + 6,
                    "Selected keys lost relative timing"
                );
            }
            self.undo(false);
            ensure!(self.document == source, "Retiming undo mismatch");
            passed("multi-key-retiming-preserves-spacing-and-one-undo");

            reset(self, &source, position);
            self.selected_keys = BTreeSet::from([key]);
            drag(
                self,
                keys,
                Gesture {
                    start: Pos2::new(220., 80.),
                    end: Pos2::new(280., 80.),
                    modifiers: egui::Modifiers {
                        alt: true,
                        ..Default::default()
                    },
                    finish: Finish::Release,
                },
            )?;
            ensure!(
                self.selected_keys.len() == 1
                    && !self.selected_keys.contains(&key)
                    && self.document.animation.tracks[&position].keys.len() == 5,
                "Alt duplication did not select its new key"
            );
            let duplicated = *self.selected_keys.first().unwrap();
            ensure!(
                self.document.animation.tracks[&position]
                    .keys
                    .iter()
                    .any(|k| k.id == duplicated && k.frame == 18),
                "Duplicate time mismatch"
            );
            self.undo(false);
            ensure!(
                self.document.animation == source.animation,
                "Duplicate undo changed source keys"
            );
            passed("alt-drag-captures-modifier-and-selects-new-identities");

            for finish in [Finish::Escape, Finish::Return] {
                reset(self, &source, position);
                self.key_snap = 5;
                self.selected_keys = BTreeSet::from([key]);
                drag(
                    self,
                    keys,
                    Gesture {
                        start: Pos2::new(220., 80.),
                        end: Pos2::new(280., 80.),
                        modifiers: Default::default(),
                        finish,
                    },
                )?;
                ensure!(
                    self.document == source
                        && !self.history.is_dirty()
                        && self.history.undo_len() == 0,
                    "Cancelled/return-to-start drag authored a key"
                );
                passed(if finish == Finish::Escape {
                    "escape-cancels-key-retiming"
                } else {
                    "off-grid-key-return-to-start-is-a-no-op"
                });
            }
            reset(self, &source, position);
            self.selected_keys = BTreeSet::from([key]);
            ensure!(
                !self.change_keys(KeyOperation::Move(12))
                    && self.document == source
                    && !self.history.is_dirty(),
                "Collision changed one or more tracks"
            );
            passed("collision-rejects-retiming-atomically");
            self.document.root.locked = true;
            let locked = self.document.clone();
            ensure!(
                !self.change_keys(KeyOperation::Move(6)) && self.document == locked,
                "Locked key retimed"
            );
            passed("locked-ancestry-blocks-timeline-key-edits");

            reset(self, &source, position);
            click(self, keys, Pos2::new(220., 50.), Default::default())?;
            ensure!(
                self.selected_keys == BTreeSet::from([key, rot_key]),
                "Group summary did not select same-frame channel keys"
            );
            passed("group-summary-selects-all-keys-at-that-frame");

            reset(self, &source, position);
            self.timeline_ui.search = "position".into();
            self.timeline_ui.view = Some(View {
                start: 10.,
                end: 25.,
            });
            let ctx = egui::Context::default();
            let mut time = 0.;
            let m = egui::Modifiers {
                command: true,
                mac_cmd: true,
                ..Default::default()
            };
            tick(
                self,
                &ctx,
                &mut time,
                keys,
                vec![egui::Event::Key {
                    key: egui::Key::A,
                    physical_key: None,
                    pressed: true,
                    repeat: false,
                    modifiers: m,
                }],
                m,
            )?;
            ensure!(
                self.selected_keys == BTreeSet::from([key, key24]),
                "Select visible included filtered or offscreen keys"
            );
            passed("select-visible-respects-channel-filter-and-time-view");
            reset(self, &source, position);
            self.setup = true;
            self.selected_keys = BTreeSet::from([key]);
            tick(
                self,
                &egui::Context::default(),
                &mut 0.,
                keys,
                vec![egui::Event::Key {
                    key: egui::Key::Delete,
                    physical_key: None,
                    pressed: true,
                    repeat: false,
                    modifiers: Default::default(),
                }],
                Default::default(),
            )?;
            ensure!(
                self.document.root == source.root
                    && self.document.animation.tracks[&position].keys.len() == 3,
                "Delete in timeline affected artwork"
            );
            self.undo(false);
            ensure!(self.document == source, "Key delete undo mismatch");
            passed("timeline-delete-in-setup-deletes-keys-and-preserves-artwork");

            let start = Pos2::new(220., 118.);
            let end = Pos2::new(280., 98.);
            reset(self, &source, position);
            drag(
                self,
                Surface::Value(position),
                Gesture {
                    start,
                    end,
                    modifiers: Default::default(),
                    finish: Finish::Release,
                },
            )?;
            let edited = self.document.animation.tracks[&position]
                .keys
                .iter()
                .find(|k| k.id == key)
                .unwrap();
            ensure!(
                edited.frame == 18
                    && matches!(edited.value,AnimValue::Vector(v) if (v[0]-760.).abs()<0.01&&v[1]==320.),
                "Graph drag lost its time/value or another component: {:?}",
                edited.value
            );
            ensure!(
                self.history.undo_len() == 1,
                "Graph drag made multiple edits"
            );
            self.undo(false);
            ensure!(self.document == source, "Graph drag undo mismatch");
            passed("value-graph-drag-edits-time-and-one-component-in-one-undo");
            for finish in [Finish::Escape, Finish::Return] {
                reset(self, &source, position);
                drag(
                    self,
                    Surface::Value(position),
                    Gesture {
                        start,
                        end,
                        modifiers: Default::default(),
                        finish,
                    },
                )?;
                ensure!(
                    self.document == source && !self.history.is_dirty(),
                    "Graph cancellation authored data"
                );
                passed(if finish == Finish::Escape {
                    "escape-cancels-value-graph-preview"
                } else {
                    "value-graph-return-to-start-is-a-no-op"
                });
            }
            reset(self, &source, position);
            drag(
                self,
                Surface::Value(position),
                Gesture {
                    start,
                    end,
                    modifiers: egui::Modifiers {
                        shift: true,
                        ..Default::default()
                    },
                    finish: Finish::Release,
                },
            )?;
            ensure!(
                self.document.animation.tracks[&position]
                    .keys
                    .iter()
                    .any(|k| k.id == key
                        && k.frame == 18
                        && k.value == source.animation.tracks[&position].keys[1].value),
                "Shift axis constraint changed value"
            );
            passed("shift-graph-drag-constrains-time-or-value");

            let ease_start = Pos2::new(298., 250. - 0.15 / 1.3 * 200.);
            for finish in [Finish::Release, Finish::Escape, Finish::Return] {
                reset(self, &source, position);
                drag(
                    self,
                    Surface::Ease(position, key),
                    Gesture {
                        start: ease_start,
                        end: ease_start + Vec2::new(60., -25.),
                        modifiers: Default::default(),
                        finish,
                    },
                )?;
                if finish == Finish::Release {
                    ensure!(
                        matches!(self.document.animation.tracks[&position].keys[1].interpolation,Interpolation::Bezier(c) if c.first[0]>0.4&&c.first[1]>0.1)
                            && self.history.undo_len() == 1,
                        "Easing handle did not update selected outgoing segment"
                    );
                    self.undo(false);
                    ensure!(self.document == source, "Easing undo mismatch");
                } else {
                    ensure!(
                        self.document == source && !self.history.is_dirty(),
                        "Cancelled easing handle changed interpolation"
                    );
                }
                passed(match finish {
                    Finish::Release => "easing-handle-updates-one-outgoing-segment-with-one-undo",
                    Finish::Escape => "escape-cancels-easing-preview",
                    Finish::Return => "easing-return-to-start-keeps-original-interpolation",
                });
            }

            reset(self, &source, position);
            let zoom = source.animation.track(&Channel::CameraZoom).unwrap().id;
            self.active_track = Some(zoom);
            self.frame = 24.;
            egui::Context::default()
                .run_ui(
                    egui::RawInput {
                        screen_rect: Some(Rect::from_min_size(Pos2::ZERO, Vec2::new(360., 900.))),
                        ..Default::default()
                    },
                    |ui| self.animation_inspector(ui),
                )
                .drop_without_applying_deltas();
            ensure!(
                self.document == source && !self.history.is_dirty(),
                "Inspecting camera zoom clamped or keyed its value"
            );
            passed("typed-camera-zoom-inspector-does-not-clamp-above-one");
            reset(self, &source, position);
            project_io::save(&package, &self.document)?;
            ensure!(
                project_io::load(&package)?.document == source,
                "Timeline presentation entered saved project"
            );
            self.timeline_ui.search = "Parcel".into();
            self.timeline_ui.view = Some(View {
                start: 6.,
                end: 54.,
            });
            self.timeline_ui.collapsed = self.timeline_groups().iter().map(|g| g.key).collect();
            self.show_graph = true;
            ensure!(
                self.document == source && !self.history.is_dirty(),
                "Filtering/collapse/zoom authored data"
            );
            passed("grouping-filter-view-and-selection-stay-outside-project-data");
            Ok(
                serde_json::json!({"version":env!("CARGO_PKG_VERSION"),"cases":cases,"practice_project":package,"schema":source.version,"synthetic_pointer_and_keyboard":true,"physical_input_tested":false}),
            )
        })();
        (
            self.document,
            self.history,
            self.timeline_ui,
            self.selected,
            self.selected_bone,
            self.selected_point,
            self.selected_keys,
            self.active_track,
            self.key_drag,
            self.setup,
            self.frame,
            self.auto_key,
            self.rig_tab,
            self.key_snap,
            self.graph_component,
            self.workspace.selected_tracks,
            self.show_graph,
            self.message,
        ) = original;
        self.refresh_pose();
        result
    }
}
