# M8A camera and multiplane results

Recorded **28 November 2026** on the current Apple M1 Pro Mac using Metal and Rust 1.95.0. Application version **0.9.0** introduces document schema **9** inside the unchanged version-2 package.

Camera motion now frames rigged characters, procedural effects, and independent background/foreground planes through one shared rendering path. M8A is the camera/depth part of M8. **M8 remains in progress**; video references/tracking, wider color/formats, scripting, and live input/output remain later parts.

## Delivered workflow

The [Scene panel](../../apps/editor/README.md) adds pan, zoom, roll, camera distance, keyable plane depth, stable far-to-near drawing, and neutral-camera size compensation. All descendants of a root child form one plane. The ordinary timeline, graph editor, actions, undo/redo, saves, and recovery include the new channels.

Camera view supports projected picking and optional camera-pan drags. World edit view retains unprojected drawing/rigging/deformation tools, with a visible reminder that Animate exports use the camera. Setup edits defaults and retains setup-world PNG snapshots. The [contract](../architecture/scene-camera.md) specifies coordinates, range limits, compositing restrictions, and the front-facing 2.5D scope.

[The multiplane city example](../../output/m8a-camera.riglab) adds original sky, cloud, rooftop, street, and foreground artwork around the M7 courier, rig, audio/cues, and procedural studies. Four explicit planes span Z −350 through 3000, while the character and previous studies remain at Z=0. Camera pan, zoom, roll, distance, and one plane's depth animate across the five-second shot. Backgrounds also precede the character in authored order so world editing remains usable. [Preview video](../../output/m8a-preview.mp4).

## Verification

**155 workspace tests pass.** Strict Clippy with `-D warnings` and formatting checks pass. The complete headless verifier passes through M0–M8A, retaining prior SVG fidelity, rigging workload, storage/recovery, animation, drawing, media, and batch checks.

New coverage includes:

- Neutral-camera identity, perspective inversion, roll/dolly/zoom, size preservation, and depth-dependent parallax.
- Stable depth order and matching projected picking, including inverse-space alpha-mask sampling.
- Full-range scalar interpolation, rational subframes, random seeks, replacement/additive camera actions, and unchanged authored data.
- Locked/invalid planes, near-limit key rollback, nonfinite/range validation, cross-plane Boolean rejection, and root-clip restrictions.
- Depth copies, key remapping, deletion/pruning, undo/cancel, and no-op drags.
- Camera/depth package and recovery round trips, current-schema raw JSON loading, and frozen schema-8 migration.
- Pixel-identical rendering of the frozen M7 frame with the camera disabled.
- Matching uniform-camera versus render-view transforms for gradients, images, clips, and strokes; Setup-world snapshot equivalence.
- Stage clipping in letterboxed output, plus cleanup when Bézier easing crosses the camera near limit during export.

The [combined report](../../output/report.json) and [M8A report](../../output/m8a-report.json) record the actual render/export observations.

| Check | Observed result |
| --- | --- |
| CPU sequence | All 120 PNG files byte-match same-frame CPU preview |
| Shot | `[0,120)` at 24/1 fps, 960 × 720, five seconds |
| CPU/GPU samples | Frames 0, 18, 40, 60, 88, 119 pass |
| Covered-channel error | Mean approximately 0.0055–0.0215/255; p95 maximum-channel error at most 1/255 |
| Acceptance threshold | Mean below 1/255 and p95 at most 8/255 |
| Projected picking | Eight sampled marker checks pass, including animated root placement |
| Seeking | Repeated random integer frames and a rational subframe reproduce exactly |
| Video | H.264, 120 decoded frames at 24/1 fps, five seconds |
| Audio | AAC, 48 kHz stereo; existing mix/cues retained |
| Persistence | Saved and recovered scene equals authored source |
| Mutation checks | Evaluation and PNG/video export leave source and ID allocator unchanged |

One eight-frame evaluation sample measured about 0.95 ms median and 1.82 ms p95. This small fixture includes an opaque background, so aggregate image errors are not a substitute for the targeted compositing/picking tests. These timings are not production-size or input-latency measurements.

## Native checks and packaging

The signed local Apple Silicon bundle launches in camera, world-edit, and Setup modes at frame 60. Native smoke captures are 2640 × 1880 at 2× scaling. The camera view shows sampled values and depth controls; world/Setup views preserve direct artwork editing coordinates and keep the character visible.

See [camera view](../../output/editor-camera.png), [world edit view](../../output/editor-camera-world.png), [Setup view](../../output/editor-camera-setup.png), and the [native check record](../../output/m8a-native-checks.json). These verify launch and visible layout. Engine tests cover editing semantics; physical camera-pan feel, tablets, IME, VoiceOver, trackpad gestures, audio-device sync, and input latency still need manual acceptance.

The bundle executable is atomically replaced, preserving running older windows. The example is copied to Application Support without overwriting a modified example. Existing notices remain bundled; this part introduces no new runtime dependency. The app remains private source, free to use, and macOS first. Distribution notarization, a complete dependency/resource audit, Intel validation, and other platforms remain release work.

## Reproduction

From the repository root:

```sh
./scripts/editor test --workspace --locked
./scripts/editor clippy --workspace --all-targets --locked -- -D warnings
./scripts/editor fmt --all -- --check
./scripts/package-editor
./target/release/rig-lab-editor --verify output
./target/release/rig-lab-editor --verify-scene output
./target/release/rig-lab-editor --project output/m8a-camera.riglab --scene --frame 60
./target/release/rig-lab-editor --project output/m8a-camera.riglab --scene --world-view --frame 60
```

The M8A-only verifier requires the M7 fixture. The complete verifier generates it. Installed FFmpeg and ffprobe are required for video verification; neither is bundled. Native smoke captures use disposable `/tmp` project copies and recovery directories.

## Next part

**M8B: video references and reviewed motion tracking** builds on this projection and storage foundation. Full 3D rotation/meshes, depth of field, color profiles, wider import/export formats, scripting, live inputs, and streaming are not delivered by M8A. Detailed Moho behavior matching and production-scene performance remain explicit audit work.
