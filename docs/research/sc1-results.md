# SC1 3D scene results

Recorded **1 December 2026** on the current Apple Silicon Mac. Application **0.30.0**, bundle build **31**, document schema **20**, package container **2**.

## Delivered

Scene → Camera → 3D scene adds Transform, Geometry and Focus/clip workflows. Root planes can carry X/Y rotation, a static pivot, Z scale and artwork sidedness. The orientation widget supports one-Undo drags and Esc cancellation; normal typed channels provide timeline/curve/action evaluation. Camera pan/zoom/roll/distance and inherited plane depth retain their earlier meaning.

Geometry includes a cube primitive and reviewed geometry-only OBJ import, thumbnail, fitting/axis conversion, one-step Insert/Undo, solid flat-shaded materials and original-source retention. The shared CPU prepass clips geometry before perspective division and resolves intersections/picking by depth. Both Vello consumers compose the same resolved image. Focus/aperture are keyable; focus picking reads visible camera-space depth. Full 3D filter quality and document-canvas resolution are explicit controls/boundaries.

[Illustrated guide](../ui/spatial-scenes.md) · [Data/rendering contract](../architecture/spatial-scenes.md) · [Depth Studio practice project](../../output/sc1-depth-studio.riglab) · [Original lantern geometry](../../fixtures/media/sc1-lantern.obj).

## Verification

- **377 workspace tests pass**, including **20 SC1 additions**: seven core cases cover neutral/tilted projection inversion, typed channels and deletion, atomic malformed imports/bounds, copying, near/far configuration, exact source bytes/library rejection and invalid channel values. Eight renderer cases cover intersecting geometry/artwork depth, clipped triangles, focus changes/zero aperture, shared visibility picking, root visibility/opacity, opaque canvas-edge filtering, reflected-face normals and transparent-overlap budgets. Two OBJ cases cover negative indices/quads/axis conversion, retained originals and rejected malformed/material inputs. Three IO cases cover frozen schema-19 migration, geometry/pose/focus/original save/recovery and mislabeled/unknown payload rejection.
- **25 SC1 native checks pass**: actual tilt drag/Undo/cancel, explicit X/Y keys, primitive creation, OBJ review thumbnail/Insert/Undo, per-tab review isolation, visible-surface focus picking, grouped focus keys, shared-depth selection, inverse tilted-plane projection, selection bounds, copied/deleted resources, locks, atomic invalid input, TR1 planar attachment on a tilted video plane, save/recovery, stateless seeking and output checks. [Native record](../../output/sc1-spatial-audit.json).
- All **489 earlier native checks pass**, for **514 combined**. Existing forms retain **184 states / 368 frames**; all **20 workspace routes** and tab guards pass. The seven preceding milestone practice files plus TR1 retain their recorded hashes. [Check summary](../../output/sc1-checks.json).
- **24 Full-quality CPU-exported frames match preview bytes exactly**, with **24 distinct images**. GPU samples at frames 0, 12 and 23 compare with the same resolved image under a declared mean absolute byte-error bound of 2 on the 0–255 scale. The exact measurements and export elapsed time are recorded in the check summary. The original practice scene contains both vector-plane and geometry animation plus a focus pull.
- Strict Clippy and formatting pass. The packaged app signature verifies and its UUID matches the release binary; the existing microphone helper remains signed. No new Cargo dependency is resolved. The media regression audit uses FFmpeg’s built-in stereo Vorbis encoder when `libvorbis` is unavailable; its record identifies the actual fixture encoders. [Build record](../../output/sc1-build-verification.json).
- Six packaged-editor captures cover cube/tilt controls, artwork tilt, materials/source feedback, OBJ thumbnail review, focus and a compact window. [Capture record](../../output/sc1-native-captures.json). Rendering/review/export leave the saved practice bytes and embedded OBJ unchanged.

## Boundaries

This is a bounded original 3D scene implementation. Geometry uses a **CPU depth prepass**, with Vello GPU/CPU composition afterward. The 2048×2048 canvas ceiling, source-texture/raster-work budgets and four-visible-fragment overlap limit are declared limits, not production performance guarantees. Larger delivery sizes resample the resolved document canvas. The measured small-fixture export does not establish interactive frame rates or larger-production acceptance.

Root-plane ownership, one opaque flat-shaded mesh material, cube/geometry-only OBJ import, and post-process focus define the current subset. Native GPU triangle rendering, nested 3D transforms, mesh topology/3D skinning, texture/PBR/light authoring, physical bokeh/optics and capped cut surfaces remain extensions. Focus can show occlusion/transparent-edge artifacts; selecting follows geometry before blur. Artwork/rig libraries reject spatial dependencies explicitly rather than stripping them. Full project files preserve complete scenes.

Native interaction checks use synthetic pointer/keyboard events. Physical device/input feel, accessibility, production workloads, Intel Macs and other platforms remain acceptance work. No microphone or camera input is activated. The full calibrated M8C audit was not repeated; existing 8-bit sRGB working precision stays in force. **M8D scripting** is next in the [feature program](../plan/feature-expansion.md).
