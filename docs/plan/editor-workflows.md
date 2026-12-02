# Animation editor interface and workflows

**Current implementation:** [UX1 workspace flow](../ui/workflows.md) and [Graphite design system](../ui/design-system.md). The historical proposal below predates the delivered milestones. Current Auto-key semantics are the explicit M3 contract; UX1 preserves them. Docked workspaces and independent project tabs are now implemented; further task-level improvements are tracked in the [UX backlog](../ui/ux-backlog.md).

Build a clean desktop workspace around drawing, rigging, and animation. Familiar panel placement supports Moho style work; original visual assets and consistent interaction rules give the application its own identity. The first implementation must complete a real SVG animation workflow before the full toolset is exposed.

## Workspace layout

| Region | Contents | Behavior |
| --- | --- | --- |
| Top | Document controls, tool options, mode, view controls | Options follow the active tool and selection |
| Left | Selection, transform, points, drawing, bones, binding tools | Related tools grouped with visible shortcuts |
| Center | Canvas, camera bounds, bone overlays, handles | Pan, zoom, focus selection, fit scene |
| Right | Layers and context inspector | Selection shared with canvas and timeline |
| Bottom | Transport, time ruler, channels and keys | Resizable; graph mode replaces channel view |
| Optional panels | Actions, styles, assets, audio, export jobs | Added when their workflows are implemented |
| Status area | Coordinates, frame, tool hints, diagnostics | Useful error recovery and input feedback |

Start with resizable panels and persistent layout settings. Full docking, detached windows, and multiple document tabs follow when needed. Keep the canvas useful on a laptop display and at HiDPI scale.

Use restrained panel colors, readable system fonts, clear selection contrast, and one primary accent. Bone selection and keyframe state must be distinguishable without relying only on color. Offer readable focus indicators and keyboard access to essential actions.

## Editing modes

| Mode | Edits | Guardrail |
| --- | --- | --- |
| Setup | Rest artwork, skeleton, hierarchy, bindings | Make rest-pose edits visibly distinct from posing |
| Animate | Pose and animation channels | Display current frame and whether keys will be created |
| Action editing | A reusable action or corrective response | Name the active action persistently and show its local range |

Keep the last pose visible when entering Setup only if the presentation clearly identifies the rest-pose context. The underlying rest state remains separate from ordinary sampled frames.

Auto-key starts off. Explicitly inserting a key or enabling auto-key is visible. With auto-key off, pose adjustments stay in a transient preview transaction until Insert Key commits them or Cancel discards them; leaving that context with an uncommitted pose requires a clear commit or discard choice. Scrubbing and selecting never create keys.

## Core workflows

### Import artwork

Create a project, set dimensions and frame rate, import SVG, review any fidelity report, and inspect the generated layers. Let the user choose editable import or static preservation when the file contains constructs outside the supported subset. Reimport should eventually preserve unaffected animation using source IDs and explicit conflict handling.

### Build a rig

Enter Setup, create a rig layer, draw and parent bones, name important controls, and choose binding mode. Show the bind pose and influenced artwork. Offer rigid binding before automatic weights, followed by weight inspection and correction.

### Test the character

Enter Animate, manipulate FK or IK controls, inspect deep joint bends, and return to Setup to correct weights. Provide reset-pose and clear overlay controls. Weight editing and setup changes remain undoable without losing timeline work.

### Animate a shot

Insert keys, move the playhead, change the pose, insert more keys, and play the range. Select channels from the active objects and expose interpolation controls. A useful first timeline needs box selection, dragging, duplication, deletion, snapping, and numeric timing.

### Add a corrective control

In M4, select a controller, create an action, specify its input range, edit target poses, and return to the main timeline. Show the source driver, affected properties, and conflicts. An arm correction and a facial turn are separate acceptance examples.

### Save and export

Save the complete project with its required assets. Export a PNG sequence with resolution, range, frame rate, transparency, destination, and progress. Export is cancellable and does not change the authored project or current selection. Movie export and audio arrive in M6.

## Interaction rules

- Canvas, layer tree, inspector, and timeline share stable object selection, with a clear active item for multiple selection.
- Locked objects remain visible but cannot be edited; hidden content follows a defined picking policy.
- Tool shortcuts work only when text fields and modal controls do not consume them. Use macOS Cmd conventions.
- A drag creates one undo transaction. Escape cancels; undo and redo restore both visible geometry and relevant authored relationships.
- Numeric fields use units and support precise editing. Imported affine transforms must not jump when a field is focused.
- Multi-selection shows mixed values and applies deliberate relative or absolute edits.
- Point, shape, bone, and layer selection are visibly distinct. Switching tools must not silently change which objects an operation affects.
- Missing assets and unsupported imports have actionable diagnostics, including which layer is affected.
- Inspector and timeline updates during playback must not block frame evaluation unnecessarily.

## Interface acceptance scenes

Use original assets for five repeatable tasks: import a layered puppet, create a two-bone arm, repair a weighted joint, animate a short loop, and reopen and export the result. Check them with keyboard and mouse, trackpad, and a tablet when available.

Record task completion, unexpected keys, undo behavior, focus errors, input latency, and unreadable or clipped controls. In M0 use a small shell to expose input problems early; evaluate the complete workspace again in M3. Detailed shortcut and gesture parity comes from the reference behavior audit.
