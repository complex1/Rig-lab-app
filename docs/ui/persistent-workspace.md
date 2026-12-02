# Persistent animation workspace

> W2 in **0.33.0** adds tabbed docking, saved layouts and stable view scaling. Use the [current layout guide](stable-layout.md); this page retains the W1 delivery history.

W1 in **0.31.0** replaces the five-page workspace strip with a persistent desktop. Open [Workspace Studio](../../output/workflow-studio.riglab) to try drawing, point editing, temporary rig testing and the typed timeline. This release is the workspace foundation of the [Moho workflow program](../refactoring/README.md); it does not establish complete Moho tool/tutorial parity.

![Persistent workspace](../../output/workflow-standard.png)

## Tools and options

Choose a layer in **Layers**, then a tool in the left palette. Tools are grouped as Draw, Fill, Bone, Layer, Camera and Workspace. Hover for the tool name, shortcut, modifiers and disabled reason. Options above the canvas follow the active tool; Style / Properties follows the tool and selection.

- **Freehand (F)** draws uniform-width vectors. **Pressure Ink** keeps the existing variable-width brush controls. Release completes a stroke; Escape cancels.
- **Pen Path (A)** retains the existing draft workflow: click anchors, Return finishes. It is a partial Add Point mapping, not Moho’s shared curve-network tool.
- **Rectangle (S)** and Ellipse draw on drag; Shift constrains and Option uses the center.
- **Edit Points (T)** edits the selected shape’s anchors/handles in Setup. Handles/snap live above the canvas; advanced topology is disclosed in properties. Multi-point/lasso and animated point manipulation remain pending.

![Point handles](../../output/workflow-points.png)
- **Select Shape (Q)** uses existing artwork picking. **Vector Region Fill (P)** retains candidate review before Finish. Raster Bucket is a separate tool.
- **Draw → New Paint Layer** creates an editable raster layer in Setup and activates Raster Paint. Brush, eraser, texture and blend settings remain in Style.
- **Insert Text** retains editable text drafting and font/IME controls.

![Drawing options and Style](../../output/workflow-drawing.png)

A disabled tool never silently changes Setup/Animate mode. Finish or cancel pending drawing previews before switching tools. New blank projects start in Setup.

## Rig and animate

Use **Setup** for rest artwork, bones and binding. **Add Bone** uses the existing head-to-tip creation controller. **Pose Bones** reveals/selects the skeleton and supports the current FK/IK tip manipulation. It uses World view so the current bone controller remains directly usable.

**Test Bones** activates temporary deformation testing as a tool. Switching away clears the test pose; the project and keys are unchanged. **Point Weights** exposes binding for a selected vector shape. **Window → Skeleton** preserves the hierarchy view; **Actions** and **Characters** preserve controls, action drafts, complete rigs and retargeting.

![Bone properties and the persistent layer tree](../../output/workflow-rigging.png)

Switch to Animate to edit current-frame poses and keys. The timeline has **Channels**, **Motion Graph**, **Exposures** and **Action Clips**. Playback, frame, loop, Auto-key and pose-key controls share one compact row. Motion Graph opens at a taller default height. **Options** exposes filtering, search, interpolation, snapping, key operations and view fitting. Key and curve gestures remain the existing typed-timeline operations.

![Motion Graph](../../output/workflow-animation.png)

Setup is still an explicit context independent of stored animation frame zero. Existing project timing and exports are preserved. Action Clips is the existing reusable-action arrangement, not Moho’s layer-time Sequencer. The [behavior record](../refactoring/tool-behaviors.md) explains those compatibility boundaries.

## Panels and navigation

Tools dock left; Style and Layers share the right; Timeline docks below. Drag dock borders to resize. Click a panel heading to collapse it. Use its float button or right-click heading to Dock, Float or Hide. Floating windows can be moved, resized, collapsed, closed or redocked. **Window → Restore Default Layout** restores the arrangement. Placement, size and floating bounds are saved as workspace preferences.

![Floating properties](../../output/workflow-panels.png)

The Window menu preserves Actions, Library, Audio / Recording, Effects, Camera / 3D, Tracking, Deformation, Characters, Delivery, Output settings, Skeleton and Layer Settings. Layer Settings includes existing masking/compositing and detailed layer properties. Recording still requires its explicit start action.

Right-drag pans the canvas. Shift-right-drag zooms. Space-drag pans; releasing Space after a pan does not start playback. A Space tap plays/stops animation. **Home** resets the view. Camera-enabled projects expose World/Camera above the canvas. View also retains CPU/GPU preview selection; File → Project Information preserves project renaming and import diagnostics. The previous F-to-fit shortcut is replaced by Freehand. Typing fields keep tool keys; file shortcuts remain available. See **Help → Keyboard Shortcuts** for the live registry.

![Compact workspace](../../output/workflow-compact.png)

Old guides that mention Draw/Rig/Animate/Scene/Deliver pages map to these named windows. Auxiliary feature forms are retained while later refactoring slices remove their remaining repeated controls and instructions. The [checklist](../refactoring/checklist.md) distinguishes delivered workspace work, partial tool compatibility and pending full-workflow acceptance.
