# Scene and camera contract (M8A)

**Current extension:** [SC1 in 0.30.0](spatial-scenes.md) adds X/Y plane rotation, bounded geometry/OBJ import, shared depth/clipping/picking and focus. This chapter records the preceding M8A affine/front-facing model; use the [SC1 guide](../ui/spatial-scenes.md) for the current 3D controls.

M8A is the first delivered part of M8: camera animation and multiplane depth. [M8B video references and reviewed tracking](video-tracking.md) now builds on this foundation. [M8C color/output](color-formats.md) is also delivered; scripting, live inputs, and streaming remain planned. M8A introduced application version 0.9.0 and document schema 9; M8C is now 0.11.0 with schema 11 inside the unchanged version-2 project package.

This implementation uses front-facing 2.5D planes. It does not implement pitch/yaw, intersecting 3D geometry, 3D file import, or depth of field. Moho's public reference describes layer placement and a camera for multiplane effects; this project uses its own model and algorithms. [Official feature description](https://moho.lostmarble.com/pages/features).

## Working with the camera

Open `output/m8a-camera.riglab` and choose **Scene → Camera**. Enable camera in this project controls the authored output. Draw distant planes first enables depth sorting. Disable the camera to retain the ordinary 2D composition without losing camera or depth keys.

**Setup** edits camera defaults and shows the unprojected world. **Animate** shows sampled camera values and creates/updates keys according to Auto-key. Key camera at this frame explicitly keys pan, zoom, roll, and distance as one history operation. Each new channel uses the existing base anchor at shot In when needed. Camera and depth tracks appear in the ordinary timeline and graph editor; actions support these channels too.

Camera view shows the projected shot. It supports selection through the camera and optional Drag canvas to pan camera. A camera pan drag creates one undo entry, respects Auto-key, and can be cancelled with Escape. Space/middle-button dragging retains viewport panning. Camera pan is calibrated to the Z=0 plane.

Turn Camera view off to edit bones, points, drawing, and deformation handles in world space. The world-view label reminds you that exports still use the camera. Numeric controls remain usable from either view. Direct artwork manipulation and rig overlays are confined to world view to avoid mixing projected coordinates with authored ones.

In Animate, Frame PNG, PNG sequences, MP4, and batch jobs use the authored camera, including when the viewport is in world edit mode. Setup Frame PNG retains the existing setup-world snapshot behavior. Onion skins follow the chosen viewport space and sample the camera at their neighboring times; they remain absent from export.

## Depth planes

Each root-level layer or group is one plane. Descendants inherit that plane. Use selected layer's plane finds the enclosing root child; Add depth controls configures it. Ordinary root children without a depth entry use Z=0. A character group can therefore keep all its rigged parts together while backgrounds and foreground groups move at different depths.

Positive depth is farther away; negative depth is nearer. When sorting is enabled, far planes render first, with stable authored order at equal depth. The Layers tree continues to show authored hierarchy/order. Sorting affects the composition, including blend interactions, without moving or rewriting authored nodes.

Depth Z is keyable in Animate. Keep size at neutral camera is a global plane setting: it preserves the original 2D layout at camera pan zero, zoom 1, roll zero, distance 1000, while allowing depth-dependent parallax when the camera pans. Turn it off for ordinary perspective magnification/shrinking around the canvas center.

Copying a plane copies its depth settings and remaps its depth tracks to the new layer ID. Deleting a plane removes dependent depth tracks and captures; undo restores the preceding data. Remove plane depth and its keys returns it to Z=0, with undo support. Remove depth before reparenting a configured root child into another group; its new parent then supplies the plane.

## Projection model

Coordinates are scene units, initially corresponding to canvas pixels. Let `C` be the canvas center, `p` an evaluated world point, `q` camera pan, `z` plane depth, `d` camera distance, `u` zoom, and `r` roll. The focal reference is fixed at 1000 units. The compensation `k` equals `(1000 + z)/1000` when Keep size is enabled, otherwise 1.

```text
screen = C + u * 1000/(d + z) * rotate(-r) * (k * (p - C) - q)
```

Camera position is a pan offset from the neutral canvas center. Increasing camera X moves artwork left. Increasing distance moves the camera away. Roll is stored in radians and displayed in degrees. Zoom is separate from distance: zoom magnifies all planes uniformly; distance changes their relative perspective scales.

Projection limits are zoom 0.05–20, distance 100–10,000, depth −900–10,000, finite pan/roll, and `distance + depth >= 10`. Up to 1024 explicit planes are supported. A plane cannot cross the near limit. Invalid default edits and invalid key samples roll back; an invalid interpolated sample produces an evaluation/export error and uses the existing partial-export cleanup.

## Evaluation, rendering, and picking

The existing evaluator resolves animation/actions, rig variants, IK, springs, body motion, correctives, skinning, cages, curvers/quads, pins, exposure/cues, path followers, Boolean paths, and particles in world space. Camera/depth values are resolved afterward into the evaluated frame. Camera evaluation does not rewrite bone matrices, node transforms, source geometry, controller coordinates, or persistent IDs.

Root-plane display-list segments then receive their projection transform. Paths, expanded strokes, gradients, raster artwork, nested clips, alpha masks, blend boundaries, particles, and Boolean results therefore share the same camera transform. CPU and GPU render the same list. Projected output is clipped to the canvas so out-of-shot geometry cannot leak into export letterbox margins.

Picking visits planes in reverse rendered order and transforms the pointer through each plane's inverse projection. Masks are sampled in the corresponding unprojected world space. Camera-view selection therefore follows the displayed artwork. World view bypasses projection and depth sorting.

A mask or clip on the document root is ambiguous across independent planes and is rejected when enabling the camera. Put it inside a plane group instead. Root-owned particles likewise need their own group. Live Boolean inputs/output must share a plane configuration; group the combination in one plane before adding depth. These restrictions fail explicitly and preserve the original document.

## Typed channels and actions

The new channels are `CameraPosition` (vector), `CameraZoom` (scalar), `CameraRoll` (angle), `CameraDistance` (scalar), and `LayerDepth(node)` (scalar). Camera channels belong to the document; depth belongs to a configured root child.

Scalar interpolation and action replacement/addition use each channel's own valid range. Existing opacity, action weight, path progress, and boil amount retain their 0–1 behavior. Camera roll uses ordinary unwrapped/shortest angle choices; numeric samples can use Linear, Smooth, or Bézier easing. Curve overshoot is bounded by the channel range, followed by the near-limit validation.

## Storage and history

`Document.scene` stores the camera, plane map, and sorting choice. `EvaluatedFrame.scene` stores disposable sampled values. View mode, selected plane, panel placement, and pan-tool state are transient editor state. Switching project tabs resets these tools while preserving each project's document, viewport, histories, and save/recovery boundaries.

Schemas 1–8 migrate to schema 9 with a disabled neutral camera and no explicit planes, leaving prior output unchanged. The frozen schema-8 M7 project and its frame-40 PNG verify byte-identical rendering after migration. Save/reopen and recovery preserve camera/depth values and track identities. Atomic saves, package checksums, conflict fingerprints, and recovery locks retain their existing contracts.

No new runtime dependency is introduced. Private source and macOS-first distribution remain unchanged. Physical camera-pan feel, IME, tablets, VoiceOver, trackpad gestures, device audio synchronization, Intel Macs, and other platforms still need acceptance work.

[M8B video references and reviewed motion tracking](video-tracking.md) is now delivered. [M8C color and image formats](color-formats.md) is now delivered. M8D versioned scripting is next. Scripting, live inputs, and streaming follow as separate complete workflows.
