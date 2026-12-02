//! View-only panel placement. Authored project state never enters this module.
use serde::{Deserialize, Serialize};
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub(super) enum PanelId {
    Tools,
    Layers,
    Style,
    Timeline,
    Actions,
    Library,
    Audio,
    Effects,
    Camera,
    Tracking,
    Deformation,
    Characters,
    Delivery,
    Output,
    Skeleton,
    LayerSettings,
}
impl PanelId {
    pub const ALL: [Self; 16] = [
        Self::Tools,
        Self::Layers,
        Self::Style,
        Self::Timeline,
        Self::Actions,
        Self::Library,
        Self::Audio,
        Self::Effects,
        Self::Camera,
        Self::Tracking,
        Self::Deformation,
        Self::Characters,
        Self::Delivery,
        Self::Output,
        Self::Skeleton,
        Self::LayerSettings,
    ];
    pub fn label(self) -> &'static str {
        match self {
            Self::Tools => "Tools",
            Self::Layers => "Layers",
            Self::Style => "Style / Properties",
            Self::Timeline => "Timeline",
            Self::Actions => "Actions",
            Self::Library => "Library",
            Self::Audio => "Audio / Recording",
            Self::Effects => "Effects",
            Self::Camera => "Camera / 3D",
            Self::Tracking => "Tracking",
            Self::Deformation => "Deformation",
            Self::Characters => "Characters",
            Self::Delivery => "Delivery",
            Self::Output => "Output settings",
            Self::Skeleton => "Skeleton",
            Self::LayerSettings => "Layer Settings",
        }
    }
    pub fn core(self) -> bool {
        matches!(
            self,
            Self::Tools | Self::Layers | Self::Style | Self::Timeline
        )
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(super) enum Placement {
    Docked,
    Floating,
    Hidden,
}
#[derive(
    Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize,
)]
pub(super) enum DockSlot {
    #[default]
    Inspector,
    Hierarchy,
    Bottom,
}
impl DockSlot {
    pub const ALL: [Self; 3] = [Self::Inspector, Self::Hierarchy, Self::Bottom];
    pub fn label(self) -> &'static str {
        match self {
            Self::Inspector => "Upper right",
            Self::Hierarchy => "Lower right",
            Self::Bottom => "Bottom",
        }
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(super) enum LayoutPreset {
    Standard,
    Drawing,
    Rigging,
    Animation,
    Delivery,
}
impl LayoutPreset {
    pub const ALL: [Self; 5] = [
        Self::Standard,
        Self::Drawing,
        Self::Rigging,
        Self::Animation,
        Self::Delivery,
    ];
    pub fn label(self) -> &'static str {
        match self {
            Self::Standard => "Standard",
            Self::Drawing => "Drawing",
            Self::Rigging => "Rigging",
            Self::Animation => "Animation",
            Self::Delivery => "Delivery",
        }
    }
    pub fn timeline_height(self) -> f32 {
        match self {
            Self::Rigging => 180.,
            Self::Animation => 280.,
            Self::Delivery => 250.,
            _ => 220.,
        }
    }
}
impl PanelId {
    pub fn slot(self) -> DockSlot {
        match self {
            Self::Layers | Self::Skeleton | Self::Library | Self::Characters => DockSlot::Hierarchy,
            Self::Timeline | Self::Audio | Self::Delivery => DockSlot::Bottom,
            _ => DockSlot::Inspector,
        }
    }
    pub fn tab_label(self) -> &'static str {
        match self {
            Self::Style => "Properties",
            Self::LayerSettings => "Layer",
            Self::Camera => "Camera / 3D",
            Self::Audio => "Audio",
            Self::Output => "Output",
            _ => self.label(),
        }
    }
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub(super) struct PanelState {
    pub placement: Placement,
    pub collapsed: bool,
    pub position: [f32; 2],
    pub size: [f32; 2],
    #[serde(default)]
    pub slot: DockSlot,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub(super) struct Layout {
    pub version: u8,
    pub panels: std::collections::BTreeMap<PanelId, PanelState>,
    pub dock_width: f32,
    pub style_height: f32,
    #[serde(default)]
    pub active: std::collections::BTreeMap<DockSlot, PanelId>,
    #[serde(default)]
    pub collapsed: std::collections::BTreeSet<DockSlot>,
    #[serde(default)]
    pub order: Vec<PanelId>,
    #[serde(default)]
    pub preset: Option<LayoutPreset>,
}
impl Default for Layout {
    fn default() -> Self {
        Self {
            version: 2,
            dock_width: 310.,
            style_height: 260.,
            panels: PanelId::ALL
                .into_iter()
                .enumerate()
                .map(|(i, id)| {
                    (
                        id,
                        PanelState {
                            placement: if id.core() {
                                Placement::Docked
                            } else {
                                Placement::Hidden
                            },
                            collapsed: false,
                            position: [160. + (i % 4) as f32 * 35., 110. + (i % 3) as f32 * 30.],
                            size: match id {
                                PanelId::Tools => [110., 560.],
                                PanelId::Layers => [310., 380.],
                                PanelId::Style => [330., 350.],
                                PanelId::Timeline => [960., 260.],
                                _ => [380., 580.],
                            },
                            slot: id.slot(),
                        },
                    )
                })
                .collect(),
            active: [
                (DockSlot::Inspector, PanelId::Style),
                (DockSlot::Hierarchy, PanelId::Layers),
                (DockSlot::Bottom, PanelId::Timeline),
            ]
            .into(),
            collapsed: Default::default(),
            order: PanelId::ALL.to_vec(),
            preset: Some(LayoutPreset::Standard),
        }
    }
}
impl Layout {
    pub fn migrate(&mut self) {
        if self.version == 1 {
            for (id, p) in &mut self.panels {
                p.slot = id.slot();
            }
            self.version = 2;
            self.order = PanelId::ALL.to_vec();
            self.active.clear();
            self.collapsed.clear();
            for p in self.panels.values() {
                if p.placement == Placement::Docked && p.collapsed {
                    self.collapsed.insert(p.slot);
                }
            }
            self.preset = None;
            self.repair_active();
        }
    }
    pub fn valid(&self) -> bool {
        self.version == 2
            && self.panels.len() == PanelId::ALL.len()
            && self.dock_width.is_finite()
            && (240. ..=500.).contains(&self.dock_width)
            && self.style_height.is_finite()
            && (70. ..=600.).contains(&self.style_height)
            && self.order.len() == PanelId::ALL.len()
            && self
                .order
                .iter()
                .copied()
                .collect::<std::collections::BTreeSet<_>>()
                .len()
                == PanelId::ALL.len()
            && PanelId::ALL.iter().all(|id| {
                self.panels.get(id).is_some_and(|p| {
                    p.position
                        .iter()
                        .all(|x| x.is_finite() && x.abs() <= 100000.)
                        && p.size
                            .iter()
                            .all(|x| x.is_finite() && (70. ..=5000.).contains(x))
                })
            })
            && DockSlot::ALL.iter().all(|s| match self.active.get(s) {
                Some(id) => self.tabs(*s).contains(id),
                None => self.tabs(*s).is_empty(),
            })
    }
    pub fn state(&self, id: PanelId) -> &PanelState {
        &self.panels[&id]
    }
    pub fn tabs(&self, slot: DockSlot) -> Vec<PanelId> {
        self.order
            .iter()
            .copied()
            .filter(|id| {
                *id != PanelId::Tools
                    && self.state(*id).placement == Placement::Docked
                    && self.state(*id).slot == slot
            })
            .collect()
    }
    pub fn selected(&self, slot: DockSlot) -> Option<PanelId> {
        self.active
            .get(&slot)
            .copied()
            .filter(|id| self.tabs(slot).contains(id))
            .or_else(|| self.tabs(slot).first().copied())
    }
    pub fn visible(&self, id: PanelId) -> bool {
        match self.state(id).placement {
            Placement::Hidden => false,
            Placement::Floating => !self.state(id).collapsed,
            Placement::Docked => {
                id == PanelId::Tools || self.selected(self.state(id).slot) == Some(id)
            }
        }
    }
    fn repair_active(&mut self) {
        for s in DockSlot::ALL {
            if let Some(id) = self.selected(s) {
                self.active.insert(s, id);
            } else {
                self.active.remove(&s);
                self.collapsed.remove(&s);
            }
        }
    }
    pub fn place(&mut self, id: PanelId, placement: Placement) {
        self.preset = None;
        self.panels.get_mut(&id).unwrap().placement = placement;
        if placement == Placement::Docked && id != PanelId::Tools {
            let slot = self.state(id).slot;
            self.active.insert(slot, id);
            self.collapsed.remove(&slot);
        }
        self.repair_active();
    }
    pub fn dock(&mut self, id: PanelId, slot: DockSlot) {
        self.panels.get_mut(&id).unwrap().slot = slot;
        self.place(id, Placement::Docked);
        self.panels.get_mut(&id).unwrap().collapsed = false;
    }
    pub fn select(&mut self, id: PanelId) {
        let slot = self.state(id).slot;
        self.active.insert(slot, id);
        self.collapsed.remove(&slot);
    }
    pub fn open(&mut self, id: PanelId) {
        if self.state(id).placement == Placement::Hidden {
            self.place(id, Placement::Docked);
        }
        self.panels.get_mut(&id).unwrap().collapsed = false;
        if self.state(id).placement == Placement::Docked && id != PanelId::Tools {
            self.select(id);
        }
    }
    pub fn before(&mut self, id: PanelId, other: PanelId) {
        if id == other {
            return;
        }
        let slot = self.state(other).slot;
        self.dock(id, slot);
        self.order.retain(|p| *p != id);
        let index = self.order.iter().position(|p| *p == other).unwrap();
        self.order.insert(index, id);
    }
    pub fn for_preset(preset: LayoutPreset) -> Self {
        let mut l = Self::default();
        let extra: &[PanelId] = match preset {
            LayoutPreset::Standard => &[],
            LayoutPreset::Drawing => &[PanelId::Library],
            LayoutPreset::Rigging => &[PanelId::Skeleton, PanelId::Actions, PanelId::Characters],
            LayoutPreset::Animation => &[PanelId::Actions, PanelId::Audio],
            LayoutPreset::Delivery => &[PanelId::Output, PanelId::Delivery, PanelId::Camera],
        };
        for id in extra {
            l.open(*id);
        }
        match preset {
            LayoutPreset::Rigging => {
                l.select(PanelId::Style);
                l.select(PanelId::Skeleton);
                l.dock_width = 330.;
            }
            LayoutPreset::Animation => {
                l.select(PanelId::Actions);
                l.select(PanelId::Timeline);
            }
            LayoutPreset::Delivery => {
                l.select(PanelId::Output);
                l.select(PanelId::Delivery);
                l.select(PanelId::Layers);
                l.dock_width = 350.;
            }
            _ => {
                l.select(PanelId::Layers);
            }
        }
        l.preset = Some(preset);
        l
    }
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub(super) struct SavedLayout {
    pub layout: Layout,
    pub timeline_height: f32,
}

/// Responsive constraints are presentation-only: never overwrite requested sizes on window shrink.
pub(super) fn constrained_float(
    position: [f32; 2],
    size: [f32; 2],
    viewport: [f32; 2],
) -> ([f32; 2], [f32; 2]) {
    let size = [
        size[0].min((viewport[0] - 16.).max(70.)),
        size[1].min((viewport[1] - 16.).max(70.)),
    ];
    let pos = [
        position[0].clamp(8., (viewport[0] - size[0] - 8.).max(8.)),
        position[1].clamp(8., (viewport[1] - size[1] - 8.).max(8.)),
    ];
    (pos, size)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn all_panels_can_dock_float_hide_and_reopen() {
        let mut l = Layout::default();
        for id in PanelId::ALL {
            for slot in DockSlot::ALL {
                l.dock(id, slot);
                assert!(l.valid());
                assert_eq!(l.state(id).placement, Placement::Docked);
            }
            l.place(id, Placement::Floating);
            l.place(id, Placement::Hidden);
            l.open(id);
            assert!(l.valid());
        }
    }
    #[test]
    fn moving_active_tab_repairs_both_groups_and_reorders() {
        let mut l = Layout::for_preset(LayoutPreset::Rigging);
        l.dock(PanelId::Skeleton, DockSlot::Inspector);
        assert!(l.valid());
        l.before(PanelId::Actions, PanelId::Style);
        assert_eq!(l.tabs(DockSlot::Inspector)[0], PanelId::Actions);
        l.place(PanelId::Actions, Placement::Hidden);
        assert!(l.valid());
    }
    #[test]
    fn legacy_placements_and_dimensions_survive_migration() {
        let mut l = Layout {
            version: 1,
            dock_width: 420.,
            style_height: 320.,
            ..Default::default()
        };
        l.panels.get_mut(&PanelId::Camera).unwrap().placement = Placement::Floating;
        l.active.clear();
        l.order.clear();
        l.migrate();
        assert!(l.valid());
        assert_eq!(l.dock_width, 420.);
        assert_eq!(l.state(PanelId::Camera).placement, Placement::Floating);
        assert_eq!(l.state(PanelId::Timeline).slot, DockSlot::Bottom);
    }
    #[test]
    fn presets_roundtrip_and_reject_corrupt_dimensions() {
        for p in LayoutPreset::ALL {
            let l = Layout::for_preset(p);
            let mut restored: Layout =
                serde_json::from_slice(&serde_json::to_vec(&l).unwrap()).unwrap();
            assert!(restored.valid());
            restored.dock_width = f32::NAN;
            assert!(!restored.valid());
        }
    }
    #[test]
    fn offscreen_floats_fit_small_viewports_without_changing_preferences() {
        let position = [3000., 2000.];
        let size = [960., 580.];
        let (p, s) = constrained_float(position, size, [800., 600.]);
        assert!(p[0] + s[0] <= 792. && p[1] + s[1] <= 592.);
        assert_eq!(size, [960., 580.]);
    }
}
