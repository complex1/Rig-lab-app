# R1 raster deformation results

Recorded **1 December 2026** on the current Apple Silicon Mac. Application **0.25.0**, bundle build **26**, document schema **15**, package container **2**.

## Delivered

Raster paint and imported PNG layers now support triangle meshes with explicit source UVs, per-vertex bone weights and radial deformation pins. Properties and Raster paint link to **Rig → Controls → Mesh / pins**. Setup edits source topology; Animate keys vertex offsets and pin positions through ordinary tracks. Source painting continues to update the same pixels and their deformed appearance.

Source tools include grid creation, Shift multi-selection, vertex movement, triangle/edge splitting, interior fan removal and diagonal flipping. The source rectangle retains complete UV coverage and exact identity pixels. Animated topology is protected. Bone influences normalize on Apply; automatic binding uses explicitly chosen bones. Layer copies reidentify mesh vertices, UV maps and dependent animation; bone deletion prunes/renormalizes influences.

Canvas drags build separate candidates. Release commits once; Escape, returning to the start, seeking and navigation discard uncommitted changes. Invalid folds/crossings and oversized outputs are rejected. Vertex handles solve through bone/pin influences and camera projection, rather than authoring camera or layer motion accidentally. Mesh selections/options follow project tabs. Pin forms show the current source context and explicit units.

The same evaluated mesh drives alpha-aware picking, selection bounds, masks and premultiplied texture resampling for CPU/GPU preview and export. Identity bypasses resampling; internal edges share coverage ownership. Schema 15 retains UV/weight metadata and migrates prior schemas without writing to the original files. No dependencies were added.

[Workflow/control guide](../ui/raster-deformation.md) · [Data/evaluation contract](../architecture/raster-deformation.md).

## Verification

- **277 workspace tests pass**, including 13 R1 additions: eight scene-core cases for UV coverage/capacity, source topology and stable identities, animated-topology protection, pose/history/Auto-key/locks, bone weights/pruning, pin composition, duplicates/cleanup and a combined deformation-memory limit; three editor rasterizer cases for exact identity, aligned translation/seam-free alpha, interior warping/folds/bounds; two project-io cases for a frozen schema-14 migration and textured/weighted/painted mesh save/recovery.
- **38 native R1 cases pass** using synthetic pointer/keyboard input, actual inspector/canvas handlers and validated commands. Coverage includes the Create button, source/Shift selection, source candidate handle feedback, add/remove/flip, posed dragging through bones/pins, save/export exclusion, one Undo/exact Redo, Escape/return-to-start, Auto-key OFF, folds, locks, pin keys, seeking, picking/alpha, evaluated bounds, imported PNGs, disabling deformation, compact forms, schema-15 roundtrip, camera-view posing, workspace pan, tab isolation, source paint updates, mask sampling, output budgets and normalized manual weights. [R1 audit](../../output/r1-input-audit.json).
- **25 animated CPU-exported frames match preview bytes exactly**, and all 25 are distinct. The 225×150 CPU/GPU comparison records mean absolute byte error **0.0291111111** on the 0–255 scale, below the declared bound of 2. The full calibrated M8C output audit was not repeated.
- All earlier regressions pass from the packaged executable: **35 frame-by-frame**, **31 text**, **39 topology**, **30 raster**, **19 brush**, **24 layers**, **21 delivery**, **17 media**, **50 forms**, **29 drawing**, **20 timeline**, **14 transforms** and **13 rigging** cases. Including R1 this is **380 native cases**, plus **16 workspace routes** and general tab guards. Forms retain 184 configurations / 368 rendered frames; R1 additionally checks 280/340/440 px forms. Reports: [F1](../../output/r1-fbf-audit.json), [text](../../output/r1-text-audit.json), [topology](../../output/r1-topology-audit.json), [raster](../../output/r1-raster-audit.json), [brush](../../output/r1-brush-audit.json), [layers](../../output/r1-layers-audit.json), [delivery](../../output/r1-delivery-audit.json), [media](../../output/r1-assets-audit.json), [forms](../../output/r1-forms-audit.json), [drawing](../../output/r1-drawing-audit.json), [timeline](../../output/r1-timeline-audit.json), [transforms](../../output/r1-transform-audit.json), [rigging](../../output/r1-rigging-audit.json), [routes](../../output/r1-workspace-audit.json), [tabs](../../output/r1-tabs-audit.json).
- Formatting and strict workspace Clippy pass. The local Mac bundle is ad-hoc signed and verified, and its executable identity matches the release executable. Existing text/font notices remain packaged. [Build verification](../../output/r1-build-verification.json).
- Four packaged captures cover source UV editing, animated vertex offsets, pin controls and a 1040×700 layout. Every capture preserves the practice-file hash. Prior F1 and D4 practice hashes also remain unchanged. [Capture record](../../output/r1-native-captures.json) · [Check summary](../../output/r1-checks.json).

## Bounds and acceptance

This initial mesh covers a complete rectangular source; it does not import UV atlases or seams. A layer supports one raster mesh, at most **256 vertices / 512 triangles / eight influences per bound vertex**. Deformed output allows **4096 pixels per side / 4,194,304 pixels per layer**, with a combined **16,777,216 deformed output pixels per evaluated frame**. Resampling allows **134,217,728 subpixel candidates per warped layer**. The identity path retains the existing image limits. Resource budgets conservatively use full surface bounds, including transparent areas.

Source topology is fixed after mesh vertex keying; existing keys are never silently removed. Raster meshes and four-corner/curve warps are mutually exclusive on a layer. Bone weights and pins compose, and can produce invalid intermediate poses even between valid keys. Preview/export reports invalid sampling; adjust the animation before delivery. Selection, pending candidates and tool modes are editor state, while UVs, weights and animation persist.

Physical input/accessibility acceptance and larger production-load profiling remain open. Synthetic native events and bounded local CPU/GPU checks establish the exercised paths; this is not a claim of complete Moho parity or a full performance benchmark.

**C1 character workflow is next** in the [feature program](../plan/feature-expansion.md).

## Practice and native views

Open [Woven Motion](../../output/r1-woven-motion.riglab). **Woven source image** has an unkeyed source mesh for topology experiments in Setup. **Woven paint** has a 5×5 mesh, two bone influences and an animated upper pin. Inspect its pose at frame 24, edit offsets or repaint the source, then compare playback/export.

![Animated raster mesh](../../output/r1-pose.png)

![Source topology](../../output/r1-source.png)

[Pin controls](../../output/r1-pins.png) · [Compact controls](../../output/r1-compact.png)

```sh
./scripts/editor test --workspace --locked
./scripts/editor clippy --workspace --all-targets --locked -- -D warnings
./scripts/editor fmt --all -- --check
./scripts/package-editor
./target/release/rig-lab-editor --audit-raster-mesh --audit-fbf --audit-text --audit-topology --audit-raster --audit-brush --audit-layers --audit-delivery --audit-assets --audit-forms --audit-drawing --audit-timeline --audit-rigging --audit-transforms --audit-workspaces --audit-tabs --smoke-test /tmp/r1-native.png --recovery-dir /tmp/r1-recovery
./target/release/rig-lab-editor --project output/r1-woven-motion.riglab --workspace animate --raster-mesh --frame 24
./target/release/rig-lab-editor --project output/r1-woven-motion.riglab --workspace rig --raster-mesh --select-layer 'Woven source image'
```

Use fresh owned audit paths; fixtures are never overwritten. Delivery regression requires installed FFmpeg. `--mesh-mode vertices|pins|add|flip|remove` chooses the ordinary authoring control mode. Audit initialization resets the capture clock so longer verification runs do not consume the viewport-capture timeout.
