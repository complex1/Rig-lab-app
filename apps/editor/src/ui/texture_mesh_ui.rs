use super::*;
use std::collections::{BTreeMap, BTreeSet};
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(super) enum MeshMode {
    Off,
    #[default]
    Vertices,
    Add,
    Flip,
    Remove,
    Pins,
}
pub(super) struct MeshGesture {
    pub source: Document,
    pub revision: u64,
    pub frame: u32,
    pub setup: bool,
    pub start: Point,
    pub positions: BTreeMap<Id, Point>,
    pub offsets: BTreeMap<Id, [f64; 2]>,
    pub pin: Option<Id>,
    pub targets: BTreeMap<Id, Point>,
    pub preview: Option<Document>,
    pub edit: Option<Edit>,
    pub error: Option<String>,
}
pub(super) struct TextureMeshUi {
    pub mode: MeshMode,
    pub columns: u32,
    pub rows: u32,
    pub selection: BTreeSet<Id>,
    pub focused: bool,
    pub gesture: Option<MeshGesture>,
    pub edge: Option<(Id, Id)>,
    pub bones: BTreeSet<Id>,
    pub weights: Vec<Influence>,
    pub weight_owner: Option<(Id, Id, u64)>,
    pub panel_rect: Option<Rect>,
    pub create_button: Option<Rect>,
    pub canvas_basis: Option<(Pos2, f32)>,
    pub reveal_pins: u8,
}
impl Default for TextureMeshUi {
    fn default() -> Self {
        Self {
            mode: MeshMode::Vertices,
            columns: 4,
            rows: 4,
            selection: BTreeSet::new(),
            focused: false,
            gesture: None,
            edge: None,
            bones: BTreeSet::new(),
            weights: Vec::new(),
            weight_owner: None,
            panel_rect: None,
            create_button: None,
            canvas_basis: None,
            reveal_pins: 0,
        }
    }
}
fn raw_offset(doc: &Document, m: &Mesh, id: Id, frame: u32) -> [f64; 2] {
    match doc
        .animation
        .track(&Channel::MeshVertex {
            mesh: m.id,
            vertex: id,
        })
        .and_then(|t| t.sample(FrameTime::frame(frame)))
    {
        Some(AnimValue::Vector(p)) => p,
        _ => m.vertices[&id].offset,
    }
}
fn solve_offset(
    doc: &Document,
    frame: &EvaluatedFrame,
    m: &Mesh,
    id: Id,
    start: [f64; 2],
    target: Point,
) -> Result<[f64; 2]> {
    let mut offset = start;
    for _ in 0..10 {
        let p = frame.texture_vertex_position(doc, m, id, offset)?;
        let delta = target - p;
        if delta.hypot() < 0.001 {
            return Ok(offset);
        }
        let x =
            (frame.texture_vertex_position(doc, m, id, [offset[0] + 0.05, offset[1]])? - p) / 0.05;
        let y =
            (frame.texture_vertex_position(doc, m, id, [offset[0], offset[1] + 0.05])? - p) / 0.05;
        let jac = Affine::new([x.x, x.y, y.x, y.y, 0., 0.]);
        ensure!(
            jac.determinant().abs() > 1e-8,
            "The current bone/pin deformation cannot be inverted at this vertex"
        );
        let step = jac.inverse() * delta.to_point();
        offset[0] += step.x;
        offset[1] += step.y;
        ensure!(
            offset.iter().all(|v| v.is_finite() && v.abs() <= 1e6),
            "Mesh drag exceeds the supported range"
        );
    }
    anyhow::bail!("The current pin deformation cannot reach this position; reduce the drag")
}
impl Lab {
    pub(super) fn raster_mesh_owner(&self) -> Option<Id> {
        self.selected
            .filter(|id| texture_size(&self.document, *id).is_ok())
    }
    pub(super) fn raster_mesh_active(&self) -> bool {
        self.workspace.prefs.page == workspace::Page::Controls
            && self.controls_tab == 2
            && self.tool == Tool::Select
            && self.show_cages
            && self.art.mesh.mode != MeshMode::Off
            && self.selected_mesh.is_some_and(|id| {
                self.document
                    .controls
                    .meshes
                    .get(&id)
                    .is_some_and(|m| m.texture.is_some() && self.selected == Some(m.node))
            })
    }
    pub(super) fn open_raster_mesh(&mut self, node: Id) {
        if self.pending_cell_edit() {
            self.message = "Finish or cancel the drawing preview before rigging this layer.".into();
            return;
        }
        self.cancel_mesh_gesture();
        self.navigate(Workspace::Rig, workspace::Page::Controls, false);
        self.controls_tab = 2;
        self.tool = Tool::Select;
        self.selected = Some(node);
        self.selected_mesh = self
            .document
            .controls
            .meshes
            .values()
            .find(|m| m.node == node && m.texture.is_some())
            .map(|m| m.id);
        self.art.mesh.mode = MeshMode::Vertices;
        self.art.mesh.selection.clear();
        self.show_cages = true;
        self.message =
            "Setup: build the source mesh. Animate: drag vertices or pins to key deformation."
                .into();
    }
    pub(super) fn cancel_mesh_gesture(&mut self) -> bool {
        if self.art.mesh.gesture.take().is_some() {
            self.message =
                "Mesh preview cancelled. Source pixels and animation are unchanged.".into();
            true
        } else {
            false
        }
    }
    pub(super) fn mesh_command(&mut self, label: &str, edit: Edit) -> bool {
        if self.pending_cell_edit() {
            self.message = "Finish or cancel the pending drawing before editing its mesh.".into();
            return false;
        }
        self.cancel_mesh_gesture();
        self.playing = false;
        self.history.commit();
        let changed = self.edit(label, edit);
        self.history.commit();
        changed
    }
    pub(super) fn raster_mesh_panel(&mut self, ui: &mut egui::Ui) {
        let Some(node) = self.raster_mesh_owner() else {
            return;
        };
        design::section(ui, "Raster deformation");
        design::summary(ui, self.document.root.find(node).unwrap().name.clone());
        if self.selected_mesh.is_none_or(|id| {
            self.document
                .controls
                .meshes
                .get(&id)
                .is_none_or(|m| m.node != node)
        }) {
            self.selected_mesh = self
                .document
                .controls
                .meshes
                .values()
                .find(|m| m.node == node && m.texture.is_some())
                .map(|m| m.id);
        }
        let Some(m) = self
            .selected_mesh
            .and_then(|id| self.document.controls.meshes.get(&id))
            .cloned()
        else {
            design::hint(
                ui,
                "Create a triangle mesh over this paint layer or image. Source pixels remain editable and unchanged by deformation.",
            );
            ui.horizontal_wrapped(|ui| {
                ui.add(
                    egui::DragValue::new(&mut self.art.mesh.columns)
                        .prefix("Columns ")
                        .range(2..=16),
                );
                ui.add(
                    egui::DragValue::new(&mut self.art.mesh.rows)
                        .prefix("Rows ")
                        .range(2..=16),
                );
            });
            let create = ui.add_enabled(
                self.setup && !self.document.effective_locked(node),
                egui::Button::new("Create raster mesh"),
            );
            self.art.mesh.create_button = Some(create.rect);
            if create.clicked()
                && self.mesh_command(
                    "Create raster mesh",
                    TextureMeshEdit::Create {
                        node,
                        columns: self.art.mesh.columns,
                        rows: self.art.mesh.rows,
                    }
                    .into(),
                )
            {
                self.selected_mesh = self
                    .document
                    .controls
                    .meshes
                    .values()
                    .find(|m| m.node == node)
                    .map(|m| m.id);
                self.art.mesh.mode = MeshMode::Vertices;
                self.show_cages = true;
            }
            if !self.setup {
                design::hint(ui, "Switch to Setup to create the source mesh.");
            }
            return;
        };
        self.art
            .mesh
            .selection
            .retain(|id| m.vertices.contains_key(id));
        if self
            .selected_vertex
            .is_none_or(|id| !self.art.mesh.selection.contains(&id))
        {
            self.selected_vertex = self.art.mesh.selection.first().copied();
        }
        let topology_locked = self
            .document
            .animation
            .tracks
            .values()
            .chain(
                self.document
                    .controls
                    .actions
                    .values()
                    .flat_map(|a| a.tracks.values()),
            )
            .any(|t| matches!(t.target,Channel::MeshVertex {mesh,..} if mesh==m.id));
        let locked = self.document.effective_locked(node);
        if self.setup && topology_locked {
            design::summary(
                ui,
                "Source topology is locked by existing vertex animation. Weights and pins remain editable.",
            );
        }
        ui.horizontal_wrapped(|ui| {
            ui.checkbox(&mut self.show_cages, "Show mesh");
            let mut enabled = m.enabled;
            if ui
                .add_enabled(
                    !locked,
                    egui::Checkbox::new(&mut enabled, "Deformation enabled"),
                )
                .changed()
            {
                let mut c = self.document.controls.clone();
                c.meshes.get_mut(&m.id).unwrap().enabled = enabled;
                self.mesh_command("Enable raster mesh", Edit::SetControls(Box::new(c)));
            }
        });
        design::summary(
            ui,
            format!(
                "{} vertices · {} triangles · {} selected",
                m.vertices.len(),
                m.triangles.len(),
                self.art.mesh.selection.len()
            ),
        );
        ui.horizontal_wrapped(|ui| {
            for (mode, label) in [
                (
                    MeshMode::Vertices,
                    if self.setup {
                        "Move source vertices"
                    } else {
                        "Pose vertices"
                    },
                ),
                (MeshMode::Pins, "Pins"),
            ] {
                if ui
                    .selectable_label(self.art.mesh.mode == mode, label)
                    .clicked()
                {
                    self.cancel_mesh_gesture();
                    self.art.mesh.mode = mode;
                    if mode == MeshMode::Pins {
                        self.art.mesh.reveal_pins = 3;
                    }
                    self.tool = Tool::Select;
                }
            }
            if ui.button("Done").clicked() {
                self.cancel_mesh_gesture();
                self.art.mesh.mode = MeshMode::Off;
                self.art.mesh.focused = false;
            }
        });
        if self.art.mesh.mode == MeshMode::Off && ui.button("Edit mesh on canvas").clicked() {
            self.art.mesh.mode = MeshMode::Vertices;
            self.tool = Tool::Select;
        }
        ui.horizontal_wrapped(|ui| {
            if ui.button("Select all vertices").clicked() {
                self.art.mesh.selection = m.vertices.keys().copied().collect();
                self.selected_vertex = self.art.mesh.selection.first().copied();
            }
            if ui.button("Clear selection").clicked() {
                self.art.mesh.selection.clear();
                self.selected_vertex = None;
            }
        });
        if locked {
            design::hint(
                ui,
                "This layer or an ancestor is locked. Unlock it to edit the mesh, weights or keys.",
            );
        }
        if let Some(vertex) = self
            .selected_vertex
            .filter(|id| m.vertices.contains_key(id))
        {
            let mut value = if self.setup {
                m.vertices[&vertex].rest
            } else {
                raw_offset(&self.document, &m, vertex, self.frame as u32)
            };
            ui.add_enabled_ui(!locked && (!self.setup || !topology_locked), |ui| {
                let [x, y] = design::xy(
                    ui,
                    if self.setup {
                        "Source position"
                    } else {
                        "Vertex offset"
                    },
                    &mut value,
                    " px",
                    0.25,
                );
                if x.drag_started() || y.drag_started() || x.gained_focus() || y.gained_focus() {
                    self.begin("Edit mesh vertex");
                }
                if x.changed() || y.changed() {
                    let edit = if self.setup {
                        TextureMeshEdit::Source {
                            mesh: m.id,
                            positions: BTreeMap::from([(vertex, value)]),
                        }
                    } else {
                        TextureMeshEdit::Pose {
                            mesh: m.id,
                            frame: self.frame as u32,
                            offsets: BTreeMap::from([(vertex, value)]),
                            create: self.auto_key,
                        }
                    };
                    self.edit("Edit mesh vertex", edit.into());
                }
                if x.drag_stopped() || y.drag_stopped() || x.lost_focus() || y.lost_focus() {
                    self.history.commit();
                }
                if !self.setup {
                    ui.horizontal_wrapped(|ui| {
                        if ui.button("Key selected vertices here").clicked() {
                            let offsets = self
                                .art
                                .mesh
                                .selection
                                .iter()
                                .map(|id| {
                                    (*id, raw_offset(&self.document, &m, *id, self.frame as u32))
                                })
                                .collect();
                            self.mesh_command(
                                "Key raster vertices",
                                TextureMeshEdit::Pose {
                                    mesh: m.id,
                                    frame: self.frame as u32,
                                    offsets,
                                    create: true,
                                }
                                .into(),
                            );
                        }
                        if ui.button("Reset selected offsets").clicked() {
                            let offsets = self
                                .art
                                .mesh
                                .selection
                                .iter()
                                .map(|id| (*id, [0., 0.]))
                                .collect();
                            self.mesh_command(
                                "Reset raster offsets",
                                TextureMeshEdit::Pose {
                                    mesh: m.id,
                                    frame: self.frame as u32,
                                    offsets,
                                    create: true,
                                }
                                .into(),
                            );
                        }
                    });
                }
            });
            if let Some(t) = &m.texture {
                let uv = t.uv[&vertex];
                design::summary(
                    ui,
                    format!("Vertex {vertex} · UV {:.3}, {:.3}", uv[0], uv[1]),
                );
            }
        }
        if self.setup {
            design::advanced(
                ui,
                "raster-mesh-topology",
                "Source topology",
                "Add/split points, flip edges or remove interior vertices",
                |ui| {
                    ui.add_enabled_ui(!locked && !topology_locked, |ui| {
                        ui.horizontal_wrapped(|ui| {
                            for (mode, label) in [
                                (MeshMode::Add, "Add / split point"),
                                (MeshMode::Flip, "Flip interior edge"),
                                (MeshMode::Remove, "Remove interior point"),
                            ] {
                                if ui
                                    .selectable_label(self.art.mesh.mode == mode, label)
                                    .clicked()
                                {
                                    self.cancel_mesh_gesture();
                                    self.art.mesh.mode = mode;
                                    self.tool = Tool::Select;
                                }
                            }
                        });
                    });
                    design::hint(
                        ui,
                        "Click the source mesh. Image edges stay fixed; interior points may move. Vertex animation locks source topology so keys keep their identities. Shift-click selects multiple vertices.",
                    );
                },
            );
            design::advanced(
                ui,
                "raster-mesh-weights",
                "Bone weights",
                "Choose up to eight bones, then bind or edit selected vertices",
                |ui| {
                    self.art
                        .mesh
                        .bones
                        .retain(|id| self.document.skeleton.bones.contains_key(id));
                    for bone in self.document.skeleton.bones.values() {
                        let mut checked = self.art.mesh.bones.contains(&bone.id);
                        if ui.checkbox(&mut checked, &bone.name).changed() {
                            if checked {
                                self.art.mesh.bones.insert(bone.id);
                            } else {
                                self.art.mesh.bones.remove(&bone.id);
                            }
                        }
                    }
                    if self.document.skeleton.bones.is_empty() {
                        design::hint(
                            ui,
                            "Create bones in Rig → Skeleton, then return here to bind the raster mesh.",
                        );
                    }
                    if ui
                        .add_enabled(
                            !locked && (1..=8).contains(&self.art.mesh.bones.len()),
                            egui::Button::new("Auto bind entire mesh to chosen bones"),
                        )
                        .clicked()
                    {
                        self.mesh_command(
                            "Bind raster mesh",
                            TextureMeshEdit::AutoWeights {
                                mesh: m.id,
                                bones: self.art.mesh.bones.iter().copied().collect(),
                            }
                            .into(),
                        );
                    }
                    if ui
                        .add_enabled(
                            !locked
                                && !self.art.mesh.selection.is_empty()
                                && (1..=8).contains(&self.art.mesh.bones.len()),
                            egui::Button::new("Blend chosen bones on selected vertices"),
                        )
                        .clicked()
                    {
                        self.mesh_command(
                            "Blend raster vertex weights",
                            TextureMeshEdit::Weights {
                                mesh: m.id,
                                vertices: self.art.mesh.selection.iter().copied().collect(),
                                weights: self
                                    .art
                                    .mesh
                                    .bones
                                    .iter()
                                    .map(|id| Influence {
                                        bone: *id,
                                        weight: 1.,
                                    })
                                    .collect(),
                            }
                            .into(),
                        );
                    }
                    if let Some(vertex) = self
                        .selected_vertex
                        .filter(|id| m.vertices.contains_key(id))
                    {
                        let owner = (m.id, vertex, self.history.revision());
                        if self.art.mesh.weight_owner != Some(owner) {
                            self.art.mesh.weights = m
                                .texture
                                .as_ref()
                                .unwrap()
                                .weights
                                .get(&vertex)
                                .cloned()
                                .unwrap_or_default();
                            self.art.mesh.weight_owner = Some(owner);
                        }
                        for i in &mut self.art.mesh.weights {
                            let mut percent = i.weight * 100.;
                            if design::number(
                                ui,
                                &self.document.skeleton.bones[&i.bone].name,
                                &mut percent,
                                "%",
                                0. ..=100.,
                                0.5,
                            )
                            .changed()
                            {
                                i.weight = percent / 100.;
                            }
                        }
                        ui.horizontal_wrapped(|ui| {
                            if ui
                                .add_enabled(
                                    !locked && !self.art.mesh.weights.is_empty(),
                                    egui::Button::new("Apply weights to selection"),
                                )
                                .clicked()
                            {
                                self.mesh_command(
                                    "Set raster weights",
                                    TextureMeshEdit::Weights {
                                        mesh: m.id,
                                        vertices: self.art.mesh.selection.iter().copied().collect(),
                                        weights: self.art.mesh.weights.clone(),
                                    }
                                    .into(),
                                );
                            }
                            if ui
                                .add_enabled(
                                    !locked && self.art.mesh.bones.len() == 1,
                                    egui::Button::new("100% to chosen bone"),
                                )
                                .clicked()
                            {
                                self.mesh_command(
                                    "Rigid raster vertices",
                                    TextureMeshEdit::Weights {
                                        mesh: m.id,
                                        vertices: self.art.mesh.selection.iter().copied().collect(),
                                        weights: vec![Influence {
                                            bone: *self.art.mesh.bones.first().unwrap(),
                                            weight: 1.,
                                        }],
                                    }
                                    .into(),
                                );
                            }
                            if ui
                                .add_enabled(!locked, egui::Button::new("Unbind selected vertices"))
                                .clicked()
                            {
                                self.mesh_command(
                                    "Unbind raster vertices",
                                    TextureMeshEdit::Weights {
                                        mesh: m.id,
                                        vertices: self.art.mesh.selection.iter().copied().collect(),
                                        weights: vec![],
                                    }
                                    .into(),
                                );
                            }
                        });
                        design::summary(
                            ui,
                            "Percentages are normalized on Apply. An unbound vertex follows its layer.",
                        );
                    }
                },
            );
            if ui
                .add_enabled(
                    !locked,
                    egui::Button::new("Add deformation pin at selected vertex"),
                )
                .clicked()
            {
                let local = self
                    .selected_vertex
                    .and_then(|id| m.vertices.get(&id))
                    .map_or(
                        [
                            m.texture.as_ref().unwrap().width as f64 / 2.,
                            m.texture.as_ref().unwrap().height as f64 / 2.,
                        ],
                        |v| v.rest,
                    );
                let p = self.document.world_transform(node).unwrap() * point(local);
                if self.mesh_command(
                    "Add raster pin",
                    Edit::NewControl(NewControl::Pin {
                        name: "Raster pin".into(),
                        node,
                        rest: [p.x, p.y],
                        radius: 100.,
                    }),
                ) {
                    self.selected_pin = self.document.controls.pins.keys().next_back().copied();
                    self.art.mesh.mode = MeshMode::Pins;
                    self.art.mesh.reveal_pins = 3;
                }
            }
        }
        if self.art.mesh.mode == MeshMode::Pins {
            let top = ui.cursor().min;
            ui.add_enabled_ui(!locked, |ui| self.pin_controls(ui));
            if self.art.mesh.reveal_pins > 0 {
                ui.scroll_to_rect(
                    Rect::from_min_size(top, Vec2::splat(1.)),
                    Some(egui::Align::Min),
                );
                self.art.mesh.reveal_pins -= 1;
            }
        }
        design::hint(
            ui,
            if self.setup {
                "Source mesh / UVs · pixels stay unchanged. Switch to Animate and drag vertices or pins to pose. Escape cancels a preview."
            } else {
                "Drag to preview; release commits one edit. Shift-click selects vertices; Shift-drag constrains an axis. Auto-key governs new keys. Invalid folds are rejected."
            },
        );
        design::advanced(
            ui,
            "raster-mesh-remove",
            "Remove mesh",
            "Remove this deformation and its dependent vertex/pin animation",
            |ui| {
                if ui
                    .add_enabled(
                        !locked,
                        egui::Button::new("Remove raster mesh and dependent controls"),
                    )
                    .clicked()
                {
                    self.mesh_command(
                        "Remove raster mesh",
                        Edit::DeleteControl {
                            kind: ControlKind::Mesh,
                            id: m.id,
                        },
                    );
                    self.selected_mesh = None;
                    self.art.mesh.selection.clear();
                }
            },
        );
        self.art.mesh.panel_rect = Some(ui.min_rect());
    }
    pub(super) fn raster_mesh_shortcuts(&mut self, ctx: &egui::Context) -> bool {
        if self.art.mesh.gesture.is_some()
            && ctx.input(|i| {
                i.key_pressed(egui::Key::Escape)
                    || (i.modifiers.command && i.key_pressed(egui::Key::Z))
            })
        {
            self.cancel_mesh_gesture();
            return true;
        }
        if !self.raster_mesh_active()
            || !self.art.mesh.focused
            || self.layers_ui.focused
            || ctx.text_edit_focused()
        {
            return false;
        }
        if ctx.input(|i| i.modifiers.command && i.key_pressed(egui::Key::A)) {
            if let Some(m) = self
                .selected_mesh
                .and_then(|id| self.document.controls.meshes.get(&id))
            {
                self.art.mesh.selection = m.vertices.keys().copied().collect();
                self.selected_vertex = self.art.mesh.selection.first().copied();
            }
            return true;
        }
        if ctx.input(|i| i.key_pressed(egui::Key::Delete) || i.key_pressed(egui::Key::Backspace)) {
            self.message =
                "Use Source topology → Remove interior point to remove a mesh vertex.".into();
            return true;
        }
        false
    }
    pub(super) fn raster_mesh_input(
        &mut self,
        ui: &egui::Ui,
        response: &egui::Response,
        frame: &EvaluatedFrame,
        to_screen: &impl Fn(Point) -> Pos2,
        from_screen: &impl Fn(Pos2) -> Point,
    ) -> Result<bool> {
        if !self.raster_mesh_active() {
            self.cancel_mesh_gesture();
            return Ok(false);
        }
        if self.playing {
            return Ok(false);
        }
        if self.art.mesh.gesture.is_none() && self.pending_cell_edit() {
            return Ok(true);
        }
        if ui.input(|i| {
            i.key_down(egui::Key::Space) || i.pointer.button_down(egui::PointerButton::Middle)
        }) {
            self.cancel_mesh_gesture();
            if response.dragged() {
                self.pan += ui.input(|i| i.pointer.delta());
            }
            return Ok(true);
        }
        let Some(id) = self.selected_mesh else {
            return Ok(false);
        };
        let source = self.document.controls.meshes[&id].clone();
        let node = source.node;
        if !self.document.effective_visible(node)
            || !crate::drawing::exposed(&self.document, node, self.frame as u32)
        {
            return Ok(true);
        }
        if self.document.effective_locked(node) {
            return Ok(true);
        }
        let mesh = if self.setup {
            &source
        } else {
            frame.meshes.get(&node).unwrap_or(&source)
        };
        let world = frame.root.world_transform(node)?;
        let projection = if self.setup {
            Affine::IDENTITY
        } else {
            frame.projection(&self.document, node)?
        };
        let setup = self.setup;
        let pos = |id: Id| {
            let v = &mesh.vertices[&id];
            world
                * (point(v.rest)
                    + if setup {
                        scene_core::kurbo::Vec2::ZERO
                    } else {
                        scene_core::kurbo::Vec2::new(v.offset[0], v.offset[1])
                    })
        };
        let hit = |p: Pos2| {
            mesh.vertices
                .keys()
                .filter_map(|id| {
                    let d = to_screen(projection * pos(*id)).distance(p);
                    (d < 12.).then_some((*id, d))
                })
                .min_by(|a, b| a.1.total_cmp(&b.1))
                .map(|v| v.0)
        };
        let pointer = response.interact_pointer_pos();
        if response.clicked()
            && let Some(pointer) = pointer
        {
            self.art.mesh.focused = true;
            self.layers_ui.focused = false;
            self.timeline_ui.focused = false;
            match self.art.mesh.mode {
                MeshMode::Vertices => {
                    if let Some(vertex) = hit(pointer) {
                        if ui.input(|i| i.modifiers.shift) {
                            if !self.art.mesh.selection.insert(vertex) {
                                self.art.mesh.selection.remove(&vertex);
                            }
                        } else {
                            self.art.mesh.selection = BTreeSet::from([vertex]);
                        }
                        self.selected_vertex = Some(vertex);
                    }
                }
                MeshMode::Add if self.setup => {
                    let p = world.inverse() * from_screen(pointer);
                    self.mesh_command(
                        "Insert raster mesh point",
                        TextureMeshEdit::Insert {
                            mesh: id,
                            position: [p.x, p.y],
                        }
                        .into(),
                    );
                }
                MeshMode::Remove if self.setup => {
                    if let Some(vertex) = hit(pointer) {
                        self.mesh_command(
                            "Remove raster mesh point",
                            TextureMeshEdit::RemoveVertex { mesh: id, vertex }.into(),
                        );
                        self.art.mesh.selection.remove(&vertex);
                    }
                }
                MeshMode::Flip if self.setup => {
                    let closest = source
                        .edges()
                        .into_keys()
                        .map(|(a, b)| {
                            let a_pos = to_screen(pos(a));
                            let b_pos = to_screen(pos(b));
                            let v = b_pos - a_pos;
                            let u =
                                ((pointer - a_pos).dot(v) / v.length_sq().max(1.)).clamp(0., 1.);
                            ((a, b), (pointer - (a_pos + v * u)).length())
                        })
                        .filter(|(_, d)| *d < 10.)
                        .min_by(|a, b| a.1.total_cmp(&b.1));
                    if let Some(((a, b), _)) = closest {
                        self.art.mesh.edge = Some((a, b));
                        self.mesh_command(
                            "Flip raster mesh edge",
                            TextureMeshEdit::Flip { mesh: id, a, b }.into(),
                        );
                    }
                }
                _ => {}
            }
        }
        if response.drag_started()
            && let Some(origin) = ui.input(|i| i.pointer.press_origin())
        {
            self.art.mesh.focused = true;
            self.layers_ui.focused = false;
            self.timeline_ui.focused = false;
            let mut positions = BTreeMap::new();
            let mut offsets = BTreeMap::new();
            let mut pin = None;
            if self.art.mesh.mode == MeshMode::Vertices
                && let Some(vertex) = hit(origin)
            {
                if !self.art.mesh.selection.contains(&vertex) {
                    if !ui.input(|i| i.modifiers.shift) {
                        self.art.mesh.selection.clear();
                    }
                    self.art.mesh.selection.insert(vertex);
                }
                self.selected_vertex = Some(vertex);
                for vertex in self
                    .art
                    .mesh
                    .selection
                    .iter()
                    .filter(|v| source.vertices.contains_key(v))
                {
                    positions.insert(*vertex, pos(*vertex));
                    offsets.insert(
                        *vertex,
                        raw_offset(&self.document, &source, *vertex, self.frame as u32),
                    );
                }
            } else if self.art.mesh.mode == MeshMode::Pins {
                let motion = if self.setup {
                    Affine::IDENTITY
                } else {
                    self.document.scene_motion(&frame.root)
                };
                for p in self
                    .document
                    .controls
                    .pins
                    .values()
                    .filter(|p| p.enabled && p.nodes.contains(&node))
                {
                    let position = if self.setup {
                        p.rest
                    } else {
                        frame
                            .pins
                            .iter()
                            .find(|q| q.id == p.id)
                            .map_or(p.position, |q| q.position)
                    };
                    let world_pos = motion * point(position);
                    if to_screen(projection * world_pos).distance(origin) < 13. {
                        pin = Some(p.id);
                        self.selected_pin = pin;
                        positions.insert(p.id, world_pos);
                        break;
                    }
                }
            }
            if !positions.is_empty() {
                self.history.commit();
                self.art.mesh.gesture = Some(MeshGesture {
                    source: self.document.clone(),
                    revision: self.history.revision(),
                    frame: self.frame as u32,
                    setup: self.setup,
                    start: projection.inverse() * from_screen(origin),
                    positions,
                    offsets,
                    pin,
                    targets: BTreeMap::new(),
                    preview: None,
                    edit: None,
                    error: None,
                });
            }
        }
        if let Some(g) = &self.art.mesh.gesture
            && (g.revision != self.history.revision()
                || g.frame != self.frame as u32
                || g.setup != self.setup
                || g.source.document_id != self.document.document_id)
        {
            self.cancel_mesh_gesture();
            return Ok(true);
        }
        if response.dragged()
            && let Some(pointer) = pointer
            && let Some(mut g) = self.art.mesh.gesture.take()
        {
            let mut delta = projection.inverse() * from_screen(pointer) - g.start;
            if ui.input(|i| i.modifiers.shift) {
                if delta.x.abs() >= delta.y.abs() {
                    delta.y = 0.;
                } else {
                    delta.x = 0.;
                }
            }
            g.targets = g
                .positions
                .iter()
                .map(|(id, p)| (*id, *p + delta))
                .collect();
            let prepared = (|| -> Result<(Edit, Document)> {
                let edit = if let Some(pin) = g.pin {
                    let target = g.targets[&pin];
                    if g.setup {
                        let mut c = g.source.controls.clone();
                        let p = c.pins.get_mut(&pin).context("Pin missing")?;
                        p.rest = [target.x, target.y];
                        p.position = p.rest;
                        Edit::SetControls(Box::new(c))
                    } else {
                        let p = g.source.scene_motion(&frame.root).inverse() * target;
                        ensure!(
                            self.auto_key
                                || g.source
                                    .animation
                                    .track(&Channel::PinPosition(pin))
                                    .is_some_and(|t| t.keys.iter().any(|k| k.frame == g.frame)),
                            "Insert a pin key or enable Auto-key"
                        );
                        Edit::SetAnimationKey {
                            target: Channel::PinPosition(pin),
                            frame: g.frame,
                            value: AnimValue::Vector([p.x, p.y]),
                            interpolation: Interpolation::Linear,
                        }
                    }
                } else if g.setup {
                    TextureMeshEdit::Source {
                        mesh: id,
                        positions: g
                            .targets
                            .iter()
                            .map(|(id, p)| {
                                let p = world.inverse() * *p;
                                (*id, [p.x, p.y])
                            })
                            .collect(),
                    }
                    .into()
                } else {
                    let mut offsets = BTreeMap::new();
                    for (vertex, target) in &g.targets {
                        offsets.insert(
                            *vertex,
                            solve_offset(
                                &g.source,
                                frame,
                                &source,
                                *vertex,
                                g.offsets[vertex],
                                *target,
                            )?,
                        );
                    }
                    TextureMeshEdit::Pose {
                        mesh: id,
                        frame: g.frame,
                        offsets,
                        create: self.auto_key,
                    }
                    .into()
                };
                let mut candidate = g.source.clone();
                History::default().execute(&mut candidate, "Mesh preview", edit.clone())?;
                if !g.setup {
                    candidate.evaluate_frame(FrameTime::frame(g.frame))?;
                }
                Ok((edit, candidate))
            })();
            match prepared {
                Ok((edit, preview)) => {
                    g.preview = Some(preview);
                    g.edit = Some(edit);
                    g.error = None;
                }
                Err(e) => {
                    g.preview = None;
                    g.edit = None;
                    g.error = Some(e.to_string());
                    self.message = format!("Mesh preview rejected: {e}");
                }
            }
            if delta.hypot() < 0.001 {
                g.preview = None;
                g.edit = None;
                g.error = None;
            }
            self.art.mesh.gesture = Some(g);
        }
        if response.drag_stopped()
            && let Some(g) = self.art.mesh.gesture.take()
        {
            if let Some(edit) = g.edit {
                self.mesh_command(
                    if g.setup {
                        "Edit raster source mesh"
                    } else {
                        "Pose raster mesh"
                    },
                    edit,
                );
            } else if let Some(error) = g.error {
                self.message = format!("Mesh drag cancelled: {error}");
            }
        }
        if response.hovered() {
            ui.ctx().set_cursor_icon(egui::CursorIcon::Crosshair);
        }
        Ok(true)
    }
    pub(super) fn draw_raster_mesh(
        &self,
        painter: &egui::Painter,
        frame: &EvaluatedFrame,
        to_screen: impl Fn(Point) -> Pos2,
    ) {
        if !self.show_cages {
            return;
        }
        let Some(source) = self
            .selected_mesh
            .and_then(|id| self.document.controls.meshes.get(&id))
            .filter(|m| m.texture.is_some())
        else {
            return;
        };
        if self.selected != Some(source.node) {
            return;
        }
        if !self.document.effective_visible(source.node)
            || !crate::drawing::exposed(&self.document, source.node, self.frame as u32)
        {
            return;
        }
        let mesh = if self.setup {
            self.art
                .mesh
                .gesture
                .as_ref()
                .and_then(|g| g.preview.as_ref())
                .and_then(|d| d.controls.meshes.get(&source.id))
                .unwrap_or(source)
        } else {
            frame.meshes.get(&source.node).unwrap_or(source)
        };
        let Ok(world) = frame.root.world_transform(source.node) else {
            return;
        };
        let projection = if self.setup {
            Affine::IDENTITY
        } else {
            frame
                .projection(&self.document, source.node)
                .unwrap_or(Affine::IDENTITY)
        };
        let invalid = self
            .art
            .mesh
            .gesture
            .as_ref()
            .is_some_and(|g| g.error.is_some());
        let pos = |id: Id| {
            if let Some(g) = &self.art.mesh.gesture
                && invalid
                && g.pin.is_none()
                && let Some(p) = g.targets.get(&id)
            {
                return to_screen(projection * *p);
            }
            let v = &mesh.vertices[&id];
            to_screen(
                projection
                    * world
                    * (point(v.rest)
                        + if self.setup {
                            scene_core::kurbo::Vec2::ZERO
                        } else {
                            scene_core::kurbo::Vec2::new(v.offset[0], v.offset[1])
                        }),
            )
        };
        for ((a, b), _) in mesh.edges() {
            painter.line_segment(
                [pos(a), pos(b)],
                Stroke::new(
                    1.,
                    if invalid {
                        design::ERROR
                    } else {
                        Color32::from_rgba_unmultiplied(75, 150, 175, 200)
                    },
                ),
            );
        }
        for id in mesh.vertices.keys() {
            let selected = self.art.mesh.selection.contains(id);
            painter.circle_filled(
                pos(*id),
                if selected { 4.5 } else { 3. },
                if invalid {
                    design::ERROR
                } else if selected {
                    design::AMBER
                } else {
                    ACCENT
                },
            );
        }
        if self.art.mesh.mode == MeshMode::Pins {
            let motion = if self.setup {
                Affine::IDENTITY
            } else {
                self.document.scene_motion(&frame.root)
            };
            for p in self
                .document
                .controls
                .pins
                .values()
                .filter(|p| p.enabled && p.nodes.contains(&source.node))
            {
                let p_world = if let Some(g) = &self.art.mesh.gesture
                    && g.pin == Some(p.id)
                    && let Some(target) = g.targets.get(&p.id)
                {
                    *target
                } else {
                    let position = if self.setup {
                        p.rest
                    } else {
                        frame
                            .pins
                            .iter()
                            .find(|q| q.id == p.id)
                            .map_or(p.position, |q| q.position)
                    };
                    motion * point(position)
                };
                let screen = to_screen(projection * p_world);
                painter.circle_stroke(
                    screen,
                    10.,
                    Stroke::new(
                        2.,
                        if self.selected_pin == Some(p.id) {
                            design::AMBER
                        } else {
                            ACCENT
                        },
                    ),
                );
                painter.text(
                    screen + Vec2::new(14., 0.),
                    egui::Align2::LEFT_CENTER,
                    &p.name,
                    FontId::proportional(11.),
                    design::TEAL,
                );
            }
        }
        if let Some(g) = &self.art.mesh.gesture {
            painter.text(
                painter.clip_rect().left_top() + Vec2::new(12., 12.),
                egui::Align2::LEFT_TOP,
                g.error
                    .as_deref()
                    .unwrap_or("Mesh preview · release to apply · Esc cancels"),
                FontId::proportional(12.),
                if invalid {
                    design::ERROR
                } else {
                    design::AMBER
                },
            );
        }
    }
}
