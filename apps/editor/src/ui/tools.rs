//! Context metadata and adapters for existing interaction controllers.
use super::*;
use art_ui::DrawMode;
use design::Icon;
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub(super) enum ToolId {
    SelectShape,
    EditPoints,
    InsertAnchor,
    Pen,
    Freehand,
    Ink,
    Rectangle,
    Ellipse,
    RasterPaint,
    RasterErase,
    VectorFill,
    RasterFill,
    AddBone,
    PoseBones,
    TestBones,
    Weights,
    MoveLayer,
    RotateLayer,
    ScaleLayer,
    Text,
    CameraPan,
    PanView,
    ZoomView,
    Corrective,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Group {
    Draw,
    Fill,
    Bone,
    Layer,
    Camera,
    Workspace,
}
impl Group {
    pub const ALL: [Self; 6] = [
        Self::Draw,
        Self::Fill,
        Self::Bone,
        Self::Layer,
        Self::Camera,
        Self::Workspace,
    ];
    pub fn label(self) -> &'static str {
        match self {
            Self::Draw => "Draw",
            Self::Fill => "Fill",
            Self::Bone => "Bone",
            Self::Layer => "Layer",
            Self::Camera => "Camera",
            Self::Workspace => "Workspace",
        }
    }
}
#[derive(Clone, Copy)]
pub(super) struct Definition {
    pub id: ToolId,
    pub group: Group,
    pub icon: Icon,
    pub name: &'static str,
    pub key: Option<egui::Key>,
    pub hint: &'static str,
}
use Group::*;
use ToolId::*;
pub(super) const TOOLS: &[Definition] = &[
    Definition {
        id: EditPoints,
        group: Draw,
        icon: Icon::Points,
        name: "Edit Points",
        key: Some(egui::Key::T),
        hint: "Drag anchors or Bezier handles · Shift constrains · Alt keeps handles",
    },
    Definition {
        id: InsertAnchor,
        group: Draw,
        icon: Icon::Plus,
        name: "Insert Anchor",
        key: None,
        hint: "Click an existing edge to insert an anchor",
    },
    Definition {
        id: Pen,
        group: Draw,
        icon: Icon::Pen,
        name: "Pen Path",
        key: Some(egui::Key::A),
        hint: "Click anchors · Enter finishes · Escape cancels",
    },
    Definition {
        id: Freehand,
        group: Draw,
        icon: Icon::Pen,
        name: "Freehand",
        key: Some(egui::Key::F),
        hint: "Draw a uniform-width path · release commits",
    },
    Definition {
        id: Ink,
        group: Draw,
        icon: Icon::Brush,
        name: "Pressure Ink",
        key: Some(egui::Key::I),
        hint: "Draw variable-width vector ink · release commits",
    },
    Definition {
        id: Rectangle,
        group: Draw,
        icon: Icon::Rectangle,
        name: "Draw Shape / Rectangle",
        key: Some(egui::Key::S),
        hint: "Drag rectangle · Shift square · Alt from center",
    },
    Definition {
        id: Ellipse,
        group: Draw,
        icon: Icon::Ellipse,
        name: "Draw Shape / Ellipse",
        key: Some(egui::Key::O),
        hint: "Drag ellipse · Shift circle · Alt from center",
    },
    Definition {
        id: RasterPaint,
        group: Draw,
        icon: Icon::Brush,
        name: "Raster Paint",
        key: None,
        hint: "Paint on the selected raster layer · B selects Brush",
    },
    Definition {
        id: RasterErase,
        group: Draw,
        icon: Icon::Eraser,
        name: "Raster Eraser",
        key: Some(egui::Key::E),
        hint: "Erase on the selected raster layer",
    },
    Definition {
        id: SelectShape,
        group: Fill,
        icon: Icon::Pointer,
        name: "Select Shape",
        key: Some(egui::Key::V),
        hint: "Select artwork · selected paints appear in Style",
    },
    Definition {
        id: VectorFill,
        group: Fill,
        icon: Icon::Bucket,
        name: "Vector Region Fill",
        key: Some(egui::Key::P),
        hint: "Choose a closed boundary · click a region · review before Finish",
    },
    Definition {
        id: RasterFill,
        group: Fill,
        icon: Icon::Bucket,
        name: "Raster Bucket",
        key: None,
        hint: "Fill connected raster pixels · review before Finish",
    },
    Definition {
        id: AddBone,
        group: Bone,
        icon: Icon::Plus,
        name: "Add Bone",
        key: None,
        hint: "Draw rest bone head to tip · Alt creates a root",
    },
    Definition {
        id: PoseBones,
        group: Bone,
        icon: Icon::Bone,
        name: "Pose Bones",
        key: None,
        hint: "Select bones and drag their tips · FK / two-bone IK",
    },
    Definition {
        id: TestBones,
        group: Bone,
        icon: Icon::Play,
        name: "Test Bones",
        key: None,
        hint: "Temporary rest-pose deformation · changing tools restores the rig",
    },
    Definition {
        id: Weights,
        group: Bone,
        icon: Icon::Weight,
        name: "Point Weights",
        key: None,
        hint: "Select a bound point to inspect its bone influences",
    },
    Definition {
        id: Corrective,
        group: Bone,
        icon: Icon::Curve,
        name: "Corrective Sculpt",
        key: None,
        hint: "Drag corrective points on the canvas",
    },
    Definition {
        id: MoveLayer,
        group: Layer,
        icon: Icon::Move,
        name: "Move Layer",
        key: Some(egui::Key::M),
        hint: "Drag artwork or axis handles · Shift constrains",
    },
    Definition {
        id: RotateLayer,
        group: Layer,
        icon: Icon::Rotate,
        name: "Rotate Layer",
        key: Some(egui::Key::R),
        hint: "Drag around pivot · Shift snaps 15 degrees",
    },
    Definition {
        id: ScaleLayer,
        group: Layer,
        icon: Icon::Scale,
        name: "Scale Layer",
        key: Some(egui::Key::X),
        hint: "Drag scale handles · Shift keeps proportions",
    },
    Definition {
        id: Text,
        group: Layer,
        icon: Icon::Text,
        name: "Insert Text",
        key: Some(egui::Key::Y),
        hint: "Click to place editable text",
    },
    Definition {
        id: CameraPan,
        group: Camera,
        icon: Icon::Camera,
        name: "Pan Camera",
        key: None,
        hint: "Drag in Camera view to key camera position",
    },
    Definition {
        id: PanView,
        group: Workspace,
        icon: Icon::Hand,
        name: "Pan Workspace",
        key: Some(egui::Key::H),
        hint: "Drag to pan · right-drag is available with any tool",
    },
    Definition {
        id: ZoomView,
        group: Workspace,
        icon: Icon::Search,
        name: "Zoom Workspace",
        key: Some(egui::Key::Z),
        hint: "Drag horizontally to zoom · Shift + right-drag with any tool",
    },
];
pub(super) fn definition(id: ToolId) -> &'static Definition {
    TOOLS.iter().find(|d| d.id == id).unwrap()
}
impl Lab {
    pub(super) fn desktop_tool_reason(&self, id: ToolId) -> Option<String> {
        if self.pending_cell_edit() && id != self.current_desktop_tool() {
            return Some("Finish or cancel the current drawing before changing tools".into());
        }
        let selected = self.selected.and_then(|n| self.document.root.find(n));
        let vector = selected.is_some_and(|n| matches!(n.content, Content::Path { .. }));
        let locked = selected.is_some_and(|n| self.document.effective_locked(n.id));
        let reason = match id {
            EditPoints | InsertAnchor if !self.setup => {
                Some("Point topology editing requires Setup")
            }
            EditPoints | InsertAnchor if !vector => Some("Select a vector shape"),
            EditPoints | InsertAnchor if locked => Some("Unlock this shape or its parent"),
            AddBone | TestBones | Weights if !self.setup => Some("This operation requires Setup"),
            TestBones | PoseBones | Weights if self.document.skeleton.bones.is_empty() => {
                Some("Add bones first")
            }
            TestBones if self.action_open() => {
                Some("Temporary rig tests are unavailable inside an action draft")
            }
            Weights if !vector => Some("Select a bound vector shape"),
            Weights if locked => Some("Unlock this shape or its parent"),
            Corrective if self.selected_corrective.is_none() => {
                Some("Select a corrective in Actions first")
            }
            MoveLayer | RotateLayer | ScaleLayer if selected.is_none() => {
                Some("Select a layer or group")
            }
            MoveLayer | RotateLayer | ScaleLayer if locked => {
                Some("Unlock this layer or its parent")
            }
            RasterPaint if !self.setup => Some("Switch to Setup to paint pixels"),
            RasterErase | RasterFill
                if !selected.is_some_and(|n| matches!(n.content, Content::Raster { .. })) =>
            {
                Some("Select a raster paint layer")
            }
            RasterPaint | RasterErase | RasterFill
                if locked
                    && selected.is_some_and(|n| matches!(n.content, Content::Raster { .. })) =>
            {
                Some("Unlock this paint layer")
            }
            CameraPan if self.setup => Some("Camera manipulation requires Animate / Camera view"),
            CameraPan if !self.document.scene.camera.enabled => {
                Some("Enable the project camera in Camera / 3D")
            }
            _ => None,
        };
        reason.map(str::to_owned)
    }
    pub(super) fn current_desktop_tool(&self) -> ToolId {
        if self.rig_test_active() {
            return TestBones;
        }
        if self.tool == Tool::Select
            && matches!(
                self.desktop.active,
                PoseBones | PanView | ZoomView | CameraPan
            )
        {
            return self.desktop.active;
        }
        match self.tool {
            Tool::Points => {
                if self.points_ui.topology.insert {
                    InsertAnchor
                } else {
                    EditPoints
                }
            }
            Tool::Drawing => match self.art.mode {
                DrawMode::Text => Text,
                DrawMode::VectorFill => VectorFill,
                DrawMode::RasterBucket => RasterFill,
                DrawMode::RasterPaint => RasterPaint,
                DrawMode::RasterErase => RasterErase,
                DrawMode::Brush => Ink,
                DrawMode::Pencil => Freehand,
                DrawMode::Pen => Pen,
                DrawMode::Rectangle => Rectangle,
                DrawMode::Ellipse => Ellipse,
            },
            Tool::Bone => AddBone,
            Tool::Weight => Weights,
            Tool::Corrective => Corrective,
            Tool::Move => MoveLayer,
            Tool::Rotate => RotateLayer,
            Tool::Scale => ScaleLayer,
            Tool::Select => SelectShape,
        }
    }
    pub(super) fn activate_desktop_tool(&mut self, id: ToolId) -> bool {
        if let Some(reason) = self.desktop_tool_reason(id) {
            self.message = reason;
            return false;
        }
        self.scene_ui.focus_pick = false;
        self.scene_ui.tilt_drag = None;
        self.tracking_ui.cancel_seed();
        self.cancel_mesh_gesture();
        self.cancel_point_gesture();
        self.finish_transform();
        self.clear_timeline_gestures();
        self.history.commit();
        self.rigging_ui.test_pose.clear();
        self.rigging_ui.test_drag = None;
        // Legacy routes remain adapters for the old feature controllers, never visible pages.
        if self.rig_test_active() {
            self.workspace.prefs.page = workspace::Page::Properties;
        }
        self.desktop.active = id;
        self.desktop.navigation = None;
        self.scene_ui.pan_camera = false;
        self.layers_ui.focused = false;
        self.timeline_ui.focused = false;
        self.art.sheet.focused = false;
        match id {
            PanView | ZoomView | SelectShape => {
                self.tool = Tool::Select;
                self.rig_tab = false;
                self.weights = false;
                self.overlays = false;
            }
            PoseBones => {
                self.scene_ui.camera_view = false;
                self.tool = Tool::Select;
                self.rig_tab = true;
                self.weights = false;
                self.overlays = true;
            }
            TestBones => {
                self.navigate(workspace::Workspace::Rig, workspace::Page::RigTest, false);
                self.tool = Tool::Select;
                self.rig_tab = true;
                self.overlays = true;
            }
            AddBone => {
                self.tool = Tool::Bone;
                self.rig_tab = true;
                self.overlays = true;
            }
            Weights => {
                self.tool = Tool::Weight;
                self.rig_tab = false;
                self.weights = true;
                self.overlays = true;
            }
            Corrective => {
                self.tool = Tool::Corrective;
                self.overlays = true;
            }
            EditPoints | InsertAnchor => {
                self.tool = Tool::Points;
                self.rig_tab = false;
                self.weights = false;
                self.points_ui.topology.insert = id == InsertAnchor;
            }
            MoveLayer | RotateLayer | ScaleLayer => {
                self.choose_transform_tool(match id {
                    MoveLayer => Tool::Move,
                    RotateLayer => Tool::Rotate,
                    _ => Tool::Scale,
                });
                self.rig_tab = false;
                self.weights = false;
            }
            CameraPan => {
                self.tool = Tool::Select;
                self.scene_ui.camera_view = true;
                self.scene_ui.pan_camera = true;
                self.overlays = false;
            }
            _ => {
                self.tool = Tool::Drawing;
                self.rig_tab = false;
                self.weights = false;
                self.overlays = false;
                self.art.mode = match id {
                    Text => DrawMode::Text,
                    VectorFill => DrawMode::VectorFill,
                    RasterFill => DrawMode::RasterBucket,
                    RasterPaint => DrawMode::RasterPaint,
                    RasterErase => DrawMode::RasterErase,
                    Ink => DrawMode::Brush,
                    Freehand => DrawMode::Pencil,
                    Pen => DrawMode::Pen,
                    Rectangle => DrawMode::Rectangle,
                    Ellipse => DrawMode::Ellipse,
                    _ => unreachable!(),
                };
                if matches!(id, RasterPaint | RasterErase | RasterFill) {
                    self.art.raster.target = self.selected;
                } else if let Some(node) = self.selected {
                    let parent = self
                        .document
                        .root
                        .find(node)
                        .and_then(|n| n.children().ok())
                        .map(|_| node)
                        .or_else(|| self.document.parent_of(node).map(|p| p.0));
                    if let Some(parent) = parent {
                        self.art.target = Some(parent);
                        self.art.drawing = None;
                    }
                }
            }
        }
        self.message = definition(id).name.into();
        true
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn registry_ids_are_unique_and_shortcuts_are_unambiguous() {
        let ids = TOOLS
            .iter()
            .map(|t| t.id)
            .collect::<std::collections::BTreeSet<_>>();
        assert_eq!(ids.len(), TOOLS.len());
        let keys = TOOLS.iter().filter_map(|t| t.key).collect::<Vec<_>>();
        for (i, key) in keys.iter().enumerate() {
            assert!(!keys[..i].contains(key));
        }
        for group in Group::ALL {
            assert!(TOOLS.iter().any(|t| t.group == group));
        }
    }
}
