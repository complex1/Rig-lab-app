# Rig Lab workspace and UX flow

> Navigation in 0.31.0: earlier workspace/page names in this guide map to tools and named windows in the Window menu. See the [persistent workspace guide](persistent-workspace.md). Earlier captures show the interface at their recorded milestone.

The navigation introduced in UX1 is **workspace → inspector tab → section → field/action**. Workspaces organize tasks; Setup and Animate remain explicit editing modes. A workspace change selects its useful initial mode: Draw/Rig use Setup, Animate/Scene/Deliver use Animate. The visible mode switch can override that choice when a task needs it. Existing command, keying, and export semantics are retained.

## Navigation map

| Workspace | Inspector tabs | Main task |
| --- | --- | --- |
| Draw | Drawing, Assets, Properties | Import/create artwork, exposures, styles, compositing |
| Rig | Skeleton, Binding, Test pose, Controls, Deform | Guided rest bones → binding → temporary FK test; advanced character controls |
| Animate | Properties, Actions, Motion, Audio | Pose/key properties, reusable actions, procedural motion, audio/cues |
| Scene | Camera, Tracking | Framing/depth and reviewed reference tracking |
| Deliver | Output, Render queue | Profile/format defaults, stills/sequences, frozen image/video jobs |

Drawing retains its Draw/Exposures/Styles/Compositing subtabs. Controls retains Actions/Correctives/Mesh-pins/IK-targets/Switches. Motion retains Deform/Rigs-shapes/Motion/Particles. Animate's Audio tab contains Audio clips and Lip sync. Tracking contains Reference-analyze and Review-bake. These sit within one inspector; they do not open simultaneous canvas-covering windows.

Older milestone guides describe these same feature controls with their earlier panel names. Use this map for current navigation. Existing CLI flags such as `--tracking`, `--scene`, `--color`, `--media-tab`, and `--controls` still route to the corresponding dock.

## First animation

1. **Open/import:** use File → Open for an SVG/project, or Draw → Assets to preview supported PNG/PSD/riglab artwork and library items. Review the thumbnail, source summary and diagnostics, then insert or cancel. Project cards select existing artwork. Inspect the Layers hierarchy. Read the [asset/audio workflow](assets-audio.md).
2. **Prepare artwork:** choose Draw. Use the drawing rail item and Drawing tabs, or select a layer and inspect Properties. Setup is the visible rest-editing mode. Use P for tool-specific drawing controls and explicit pending paths, including the [D1 pressure/vector brush](brushes.md), or A for the [anchor/handle editor](drawing.md). Use G/R/S for layer Move/Rotate/Scale; [transform fields, axes, pivots and keying](transforms.md) share the same inspector.
3. **Build the skeleton:** choose Rig → Skeleton. Draw bones, select/name them, and adjust rest settings. The left Skeleton list shares bone selection with the canvas.
4. **Bind and test:** choose Rig → Binding. Select one vector shape in Layers and bind it rigidly, or choose only its limb bones for automatic weights. Inspect percentages with the Weight tool. Next: Test the bend opens a temporary FK preview with no authored keys; Adjust binding returns to Setup, and Continue to Animate discards the preview and opens animation. Read the [guided rigging contract](rigging.md). Undo remains available through Edit and Cmd+Z.
5. **Animate:** choose Animate. Seek in the timeline, enable/disable Auto-key deliberately, pose the rig, and insert keys with Key pose/K. Use World view for direct bone/point/deformation editing when the camera is active. Camera view shows the composed shot.
6. **Refine:** expand object groups in Keyframes, use search/Selected object to find channels, and box-select keys across rows. Drag to retime or Alt-drag to duplicate; use Key actions for numeric offsets. Curves keeps a grouped channel browser beside the Value curve and Segment easing editors. Read the [timeline workflow](timeline.md) for focus-sensitive shortcuts, time navigation and cancellation.
7. **Frame and review:** use Scene → Camera for shot framing/depth and Scene → Tracking for reference import, patch analysis, explicit review/correction, and baking accepted samples.
8. **Deliver:** choose Deliver → Output. Select profile/format and export a current frame or image sequence. Use Render queue for frozen image/video jobs. Review range, dimensions, transparency, and encoding before starting. Export does not change authored content. [History & output](delivery.md) retains the captured settings, project identity and job outcome, then reviews the saved files.

For sound, use Animate → Audio → Audio clips to preview and import PCM16 WAV. Select a clip, compare Fit shot/Fit clip, and click/drag the waveform or use cue navigation to seek. Source & trim identifies the embedded copy and active interval. These navigation actions leave timing and keys unchanged; importing is one undoable edit. Switching projects discards pending import reviews.

## Selection and feedback rules

The canvas, layer hierarchy, inspector, and timeline share stable selection. Layers show type, visibility and lock state. A newly selected artwork layer reveals its ancestor path and scrolls into view; filtering temporarily reveals matches without changing stored disclosure state. Layer names truncate rather than expanding the panel, with the full name on hover. [Layers](layers.md) supports Cmd/Shift selection, drag/drop before/after rows or into groups, a pinned root drop target and atomic bulk deletion. Eye/lock hit areas stay inside the panel at deep nesting; the eye uses current authored visibility in Animate. Locked ancestry disables controls that cannot act.

Layer properties take precedence when Layers is active; bone properties take precedence when Skeleton is active. Animation-channel controls follow the active timeline channel. Rig-specific bindings stay in Rig. Empty states explain what to select or import first. Mode, current tool, view, frame, and Auto-key state remain visible. [UX6 property forms](properties.md) use shared labeled/unit rows; advanced settings retain current-value summaries and do not create authored edits when opened or closed.

Dragging numeric fields retains existing transactions; Escape cancels an active edit/drawing draft and clears tracking seed picking. Workspace/layout navigation creates no authored keys. Opening/switching/closing projects retains existing independent histories, save guards, worker origin rules, and recovery behavior. UI preferences are separate from projects.

## Keyboard conventions

| Shortcut | Action |
| --- | --- |
| Cmd+1 / 2 / 3 / 4 / 5 | Draw / Rig / Animate / Scene / Deliver |
| V / G / R / S | Select / Move / Rotate / Scale |
| A / P / B / W | Points / Draw / Bone / Weight tools |
| F | Fit canvas |
| Space | Play/pause in Animate mode |
| Left / Right | One frame; Shift changes the step to ten |
| Home / End | First/last shot frame |
| K | Insert pose keys |
| Cmd+Z / Shift+Cmd+Z | Undo/redo |
| Cmd+S / Shift+Cmd+S | Save/save as |
| Cmd+O / Cmd+N | Open/new project |
| Enter / Backspace in Draw | Finish the pending path / remove the last Pen point |
| Escape | Cancel active edit/draft/seed picking; Draw/Points keep their active tool |
| Cmd+A / Delete | Select visible keys / delete selected keys when the timeline has focus |
| Alt+Left / Right | Nudge selected keys by the timeline snap step; Shift multiplies by ten |

Tool/workspace shortcuts do not consume typing-field input or act behind modal dialogs. The live Help guide contains the same reference. Keyboard semantics have implementation/audit coverage; device-specific input feel still needs acceptance.

## UX acceptance scenarios

Review each workflow on the original courier fixture and an empty/imported project: import artwork → build/bind a two-bone arm → create poses → retime keys/easing → reopen → export. Separately review drawing exposures, camera/depth, reviewed tracking, and a mixed render queue. Check discoverability, selection continuity, visibility/lock behavior, scrolling at compact sizes, keyboard focus, undo/cancel, and progress/error recovery.

UX1 delivers the shared shell and routing foundation; [UX2 delivers selection and transforms](transforms.md). [UX3 delivers guided rigging](rigging.md). [UX4 delivers timeline/curve workflows](timeline.md). [UX5 delivers drawing and point workflows](drawing.md). [UX6 standardizes property forms](properties.md). [UX7 improves asset/audio context](assets-audio.md) with thumbnail collections, import reviews and waveform/cue navigation. [UX8 adds delivery history and output review](delivery.md), including direct frame/sequence results and per-job queue outcomes. [The next UX work](ux-backlog.md) improves keyboard/accessibility coverage and physical input acceptance before more parity features are added.

## Raster painting

[Raster paint/eraser](raster-painting.md) uses Draw → Drawing → Draw in Setup. Create or select a paint layer, choose a preset/color/diameter and paint. Release commits one undoable stroke; Escape cancels. Animate moves the finished layer. Source pixel edits affect every use of that layer; duplicate a held cell or layer for independent paint.

## Fill and topology

[D3](fill-topology.md) uses Draw → Properties with Points (A) for topology, and Draw → Drawing → Draw for Vector region fill or Raster bucket. Click a region, review the preview, then Finish. Topology affects linked geometry; inspect Shared geometry & animation before editing rigged paths. Independent region fills need their own grouping/binding when animated alongside a boundary.

[D4 editable text](editable-text.md) uses Draw → Drawing → Text for content and layout. Choose New text, click the canvas, review and Finish. Select an existing Text layer and choose Edit text in Properties or Text. Convert to outlines explicitly before point editing/weighted rigging.

[F1 frame-by-frame](frame-by-frame.md) uses Draw → Drawing → Exposures and the timeline Exposures mode. Create/draw cells in Setup, select and retime ranges, then Play to enter Animate. Finish pending drawing/text/paint edits before switching cells. Magnetic onions choose neighboring distinct cells; Shift & Trace adjusts view-only ghost placements. Ripple moves selected drawing exposure timing only.

[R1 raster deformation](raster-deformation.md) connects Raster paint/image Properties → Rig raster mesh → Setup source topology/weights → Animate vertex/pin previews → matching export. Source pixels remain editable; Escape and navigation cancel previews. Use the ordinary timeline for mesh/pin keys.
