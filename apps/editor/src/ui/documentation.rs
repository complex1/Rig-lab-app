//! Headless registry export and the bundled, offline Learning Academy entry point.
use super::*;
use serde_json::{Value, json};

pub(crate) fn manifest() -> Value {
    let menus = commands::MENUS.iter().map(|(name, items)| json!({
        "name": name, "commands": items.iter().map(|c| command(*c)).collect::<Vec<_>>()
    })).chain([
        json!({"name":"Window", "commands": panels::PanelId::ALL.into_iter()
            .map(|p| command(commands::Command::Panel(p)))
            .chain([command(commands::Command::ResetLayout)]).collect::<Vec<_>>()}),
        json!({"name":"Help", "commands": commands::HELP.iter().map(|c| command(*c)).collect::<Vec<_>>()})
    ]).collect::<Vec<_>>();
    let drawing = art_ui::DrawingUi::default();
    let ink = InkStyle::default();
    let raster = RasterBrush::default();
    json!({
        "version": env!("CARGO_PKG_VERSION"), "schema": 20, "container": 2,
        "tools": tools::TOOLS.iter().map(|t| json!({
            "id": format!("{:?}",t.id), "name":t.name, "group":t.group.label(),
            "icon":format!("{:?}",t.icon), "key":t.key.map(|k|format!("{k:?}")), "hint":t.hint
        })).collect::<Vec<_>>(),
        "menus":menus,
        "panels":panels::PanelId::ALL.map(|p|json!({"id":format!("{p:?}"),"name":p.label(),"dockedByDefault":p.core()})),
        "defaults":{
            "shot":Shot::default(), "ink":{"diameter":ink.diameter,"minimum":ink.minimum,"response":ink.response,"taperStart":ink.taper_start,"taperEnd":ink.taper_end,"smoothing":ink.smoothing},
            "raster":{"diameter":raster.diameter,"minimum":raster.minimum,"hardness":raster.hardness,"flow":raster.flow,"spacing":raster.spacing,"color":raster.color,"texture":format!("{:?}",raster.texture),"blend":format!("{:?}",raster.blend),"erase":raster.erase},
            "text":TextSource::default(),"scene":SceneSettings::default(),"workspace":panels::Layout::default(),
            "drawing":{"fill":drawing.fill,"stroke":drawing.stroke,"fillRgba":drawing.fill_rgba,
                "strokeRgba":drawing.stroke_rgba,"lineWidth":drawing.width,"closed":drawing.closed,
                "smooth":drawing.smooth,"square":drawing.square,"fromCenter":drawing.center,
                "pressure":drawing.pressure,"onionCount":drawing.onion_count,"onionSpacing":drawing.onion_spacing}
        }
    })
}
fn command(c: commands::Command) -> Value {
    json!({"id":format!("{c:?}"),"label":c.label(),"shortcut":c.shortcut().map(|s|s.format(&egui::ModifierNames::NAMES,true))})
}

fn academy_index(executable: &Path) -> Option<PathBuf> {
    // macOS .app resources, portable sibling resources, then development checkout.
    let bundle = executable
        .parent()?
        .parent()?
        .join("Resources/Academy/index.html");
    let portable = executable.parent()?.join("Academy/index.html");
    let development =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../academy-website/dist/index.html");
    [bundle, portable, development]
        .into_iter()
        .find(|p| p.is_file())
}
pub(super) fn open_academy() -> Result<()> {
    let index = academy_index(&std::env::current_exe()?)
        .context("Offline academy is missing. Rebuild the documentation and package the editor.")?;
    #[cfg(target_os = "macos")]
    let status = std::process::Command::new("/usr/bin/open")
        .arg(&index)
        .status()?;
    #[cfg(target_os = "windows")]
    let status = std::process::Command::new("explorer")
        .arg(&index)
        .status()?;
    #[cfg(not(any(target_os = "macos", target_os = "windows")))]
    let status = std::process::Command::new("xdg-open")
        .arg(&index)
        .status()?;
    ensure!(status.success(), "Could not open {}", index.display());
    Ok(())
}

impl Lab {
    /// Read-only presentation of an existing document for reproducible documentation captures.
    pub(crate) fn configure_academy(&mut self, view: &str, tool: Option<&str>) -> Result<()> {
        use panels::PanelId as P;
        self.workspace.prefs.desktop = Default::default();
        self.workspace.prefs.timeline_height = 220.;
        self.workspace.layout_epoch += 1;
        self.layers_ui.primary = None;
        self.sync_layer_selection();
        let panel = match view {
            "workspace" | "drawing" | "points" | "shapes" | "layers" | "raster" | "text"
            | "timeline" | "curves" | "exposures" | "onions" => None,
            "bones" | "binding" | "weights" | "rig-test" => Some(P::Skeleton),
            "actions" | "correctives" | "switches" => Some(P::Actions),
            "mesh" => Some(P::Actions),
            "procedural" => Some(P::Deformation),
            "camera" | "3d" => Some(P::Camera),
            "effects" => Some(P::Effects),
            "audio" => Some(P::Audio),
            "tracking" => Some(P::Tracking),
            "delivery" => Some(P::Delivery),
            "output" => Some(P::Output),
            "import" => Some(P::Library),
            "characters" => Some(P::Characters),
            "project-settings" => {
                self.show_shot = true;
                self.shot_draft = self.document.animation.shot.clone();
                self.canvas_draft = [self.document.width, self.document.height];
                None
            }
            _ => anyhow::bail!("Unknown academy capture view {view}"),
        };
        if let Some(panel) = panel {
            self.workspace.prefs.desktop.open(panel);
            let state = self.workspace.prefs.desktop.panels.get_mut(&panel).unwrap();
            state.position = [950., 100.];
            state.size = [420., 650.];
        }
        self.selected_bone = self
            .selected_bone
            .or_else(|| self.document.skeleton.bones.keys().next().copied());
        self.selected_action = self
            .selected_action
            .or_else(|| self.document.controls.actions.keys().next().copied());
        self.selected_corrective = self.document.controls.correctives.keys().next().copied();
        self.selected_mesh = self.document.controls.meshes.keys().next().copied();
        self.selected_vertex = self.selected_mesh.and_then(|m| {
            self.document.controls.meshes[&m]
                .vertices
                .keys()
                .next()
                .copied()
        });
        self.controls_tab = match view {
            "actions" => 0,
            "correctives" => 1,
            "mesh" => 2,
            "switches" => 4,
            _ => self.controls_tab,
        };
        if view == "3d" {
            self.scene_ui.tab = 1;
        }
        if matches!(view, "camera" | "3d") {
            self.scene_ui.plane = self.selected;
        }
        if matches!(view, "bones" | "binding" | "weights" | "rig-test") {
            self.overlays = true;
        }
        if matches!(view, "timeline" | "curves") {
            self.active_track = self
                .document
                .animation
                .tracks
                .values()
                .find(|t| t.target.node() == self.selected)
                .or_else(|| self.document.animation.tracks.values().next())
                .map(|t| t.id);
        }
        if view == "curves" {
            self.show_graph = true;
        }
        if view == "exposures" {
            self.open_sheet();
        }
        if view == "onions" {
            self.art.onion = true;
        }
        if let Some(name) = tool {
            let t = tools::TOOLS
                .iter()
                .find(|t| format!("{:?}", t.id) == name)
                .with_context(|| format!("Unknown academy tool {name}"))?;
            ensure!(self.activate_desktop_tool(t.id), "{}", self.message);
            if matches!(
                t.id,
                tools::ToolId::EditPoints | tools::ToolId::InsertAnchor | tools::ToolId::Weights
            ) && self.selected_point.is_none()
                && let Some(node) = self.selected
                && let Ok(geometry) = node_geometry(&self.document, node)
            {
                self.selected_point = geometry.points.keys().next().map(|p| (node, *p));
            }
        }
        self.message = "Learning Academy · native project example".into();
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn registry_export_includes_all_menus_tools_panels_and_defaults() {
        let value = manifest();
        assert_eq!(value["tools"].as_array().unwrap().len(), tools::TOOLS.len());
        assert_eq!(
            value["panels"].as_array().unwrap().len(),
            panels::PanelId::ALL.len()
        );
        assert_eq!(value["defaults"]["shot"]["end"], 120);
        assert!(value["menus"].to_string().contains("Learning Academy"));
    }
    #[test]
    fn packaged_academy_takes_precedence_over_development_checkout() {
        let dir = std::env::temp_dir().join(format!("rig-lab-academy-{}", uuid::Uuid::new_v4()));
        let index = dir.join("Contents/Resources/Academy/index.html");
        let exe = dir.join("Contents/MacOS/rig-lab-editor");
        std::fs::create_dir_all(index.parent().unwrap()).unwrap();
        std::fs::create_dir_all(exe.parent().unwrap()).unwrap();
        std::fs::write(&index, "<!doctype html><title>Offline academy</title>").unwrap();
        assert_eq!(academy_index(&exe), Some(index));
        std::fs::remove_dir_all(dir).unwrap();
    }
}
