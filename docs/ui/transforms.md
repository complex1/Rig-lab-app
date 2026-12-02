# UX2 selection and layer transforms

> Navigation in 0.31.0: earlier workspace/page names in this guide map to tools and named windows in the Window menu. See the [persistent workspace guide](persistent-workspace.md). Earlier captures show the interface at their recorded milestone.

Implemented in **Rig Lab 0.13.0**, document schema **12**, package version **2**. Use the [Transform Studio example](../../output/ux2-transforms/ux2-studio.riglab); select the parcel and seek to frame 40. The [Graphite design system](design-system.md) remains the shared UI foundation.

## Tool flow

| Tool | Shortcut | Interaction |
| --- | --- | --- |
| Select | V | Select artwork without moving points or creating keys |
| Move | G | Drag selected artwork/group or its X/Y arrows; Shift constrains one axis |
| Rotate | R | Drag the rotation handle or around the pivot; Shift snaps to 15° |
| Scale | S | Drag corner handles or drag within the bounds; Shift keeps proportions |
| Points | A | Edit vector anchors/handles in Setup; Alt retains the independent-point behavior |

Move/Rotate/Scale route to layer Properties while retaining the editing mode. The rail scrolls at compact sizes. Selected vectors, images, and groups share a bounds overlay and the layer hierarchy follows selection. Locked or driven selections show the reason their transform cannot be edited. Transform handles take priority over artwork picking; ordinary clicking selects without authoring changes.

## Inspector and coordinate conventions

The inspector exposes Move/Rotate/Scale, Local/World gizmo axes, Center/Origin pivots, position, rotation, scale, uniform scaling, and snap settings. Drag the amber pivot marker to set a custom pivot. Pivots reset when changing selection and are not authored/project preferences. Rotating/scaling around a pivot compensates translation, preserving that point at the edited frame; the saved result consists of ordinary transforms/keys.

Position fields explicitly use **parent px** or **world px**, depending on the selected axes. Local movement/snapping uses the selected artwork's axes; world movement uses document axes. Numeric rotation is parent-space orientation in Setup and an unwrapped offset from the rest transform in Animate. Numeric scale uses local axes; Animate shows multipliers relative to rest at 100%. Imported reflection and shear are retained in the rest matrix. Numeric edits preserve precision and are not forced onto the drag snap grid.

Snap quantizes movement deltas by the displayed grid, rotation by 15°, and scale factors by 10% increments. Holding Control temporarily enables snapping. Uniform scale is enabled initially; clear it for independent corner scaling, or hold Shift to keep proportions temporarily. Scale stays positive; crossing the pivot does not silently mirror artwork.

The camera view unprojects pointer coordinates through the selected plane, then through the evaluated parent. This keeps move/rotate/scale separate from camera pan and preserves hierarchy coordinates. World editing leaves the authored export camera intact.

## Setup, Animate, and history

Setup edits the selected layer's rest matrix without changing its geometry or creating animation tracks. Animate leaves the rest matrix intact and writes ordinary LayerPosition, LayerRotation, and LayerScale keys. The new scale channel is applied after animated rotation: `rest_linear × rotation × scale`, with absolute parent-space position. Positive scale multipliers range from 0.001 to 1000. Interpolation and additive action mixing clamp scale to that range, preserving invertibility. Existing mirrored rest artwork remains mirrored.

With Auto-key on, only changed channels are keyed; a new channel receives the existing shot-In anchor behavior. With Auto-key off, every changed channel must already have a key at this frame. Validation happens before applying the batch, including any position compensation for the pivot. **Key transforms here** explicitly inserts all three transform channels. Existing outgoing key interpolation is retained when a transform updates that key.

A pointer gesture or numeric-field edit is one transaction. Release/field completion commits once; Escape cancels. Returning to the starting transform cancels the transaction and removes keys created by that gesture. Ordinary selection, pivot placement, and inspector display create no keys. The monotonic entity allocator does not rewind after cancellation, matching existing project identity rules. Navigation, seeking, mode/tool changes, and undo finish the active transform before changing context.

## Boundaries

Bone-bound artwork and groups containing it use Setup for layer transforms; Animate directs the user to pose controls. Active action-driven transforms and procedural overrides require their own controls. World rotation/nonuniform scale that would require animated shear is rejected with guidance to use Local axes or uniform scale. Setup supports affine transforms, including shear already present in imported artwork. Multi-object selection/transforms, alignment/distribution, animated shear/mirroring, and authored pivot tracks are future work.

The current checks cover command math, data preservation, native layout, and synthetic egui input events. Physical trackpad/tablet feel, IME behavior, full keyboard traversal, and VoiceOver acceptance remain open. See the [UX2 results](../research/ux2-results.md).
