# M7 procedural motion results

Recorded **28 November 2026** on the current Apple Silicon Mac, using Rust 1.95.0 and the Apple M1 Pro / Metal renderer. The tested macOS version is 27.2.1 (26B131). The private-source application is version **0.8.0**, with document schema **8** and unchanged ZIP container version **2**.

M7 implements a bounded foundation for advanced deformation and procedural motion, integrated into the native editor and existing project/export workflows. It does not establish full Moho parity. The [motion guide](../architecture/procedural-motion.md) records exact behavior, coordinate spaces, ordering, limits, and deferred capabilities.

## Delivered workflow

- Vector curve deformers with four keyable knots, normal width, and fit/preserve-distance modes.
- Convex perspective quads on vectors and PNG layers, with keyable corners and shared CPU/GPU raster projection.
- Alternate branch captures with pose defaults, subtree binding overrides, Step choices, and reference pruning.
- Live union, intersection, ordered difference, and XOR of closed sibling vector paths, retaining editable sources.
- Arc-length path placement and tangent alignment with keyable progress.
- Fixed-step angular springs and parent-space point masses with floor bounce, drag, gravity, and wind.
- Seeded circle particles with lifetime, cone, spread, fade, and editable baking.
- Held seeded line boil with coherent anchor/handle deltas and keyed amount.
- A four-tab Motion panel, direct curve/quad/emitter handles, reversible commands, typed channels, deep-copy reference remapping, normal saves, recovery, and export.

[The M7 example](../../output/m7-motion.riglab) retains the courier rig, M6 audio/cues, and hidden prior drawing/compositing studies. It adds a waving ribbon, perspective checker card, Boolean crescent, path arrow, spring leaf, bouncing prop, alternate badge branches, and sparks. All new artwork is original. [Preview video](../../output/m7-preview.mp4).

## Verification evidence

**137 workspace tests pass.** Strict Clippy with `-D warnings` and formatting checks pass. Meaningful coverage includes:

- Straight curve identity, curve fit versus preserved distance, homography round trips, invalid corner rollback, and Boolean area/holes.
- Raster identity quad pixel equivalence and matching skewed image picking; Boolean hole transparency and picking.
- Random seeks and rational subframes without authored mutation; seeded particle/boil copies; coherent adjacent cubic handles.
- Driver conflicts, simulation/bake bounds, locked dependent results, and no-op/cancelled property drags.
- Copy/delete/undo of keyed controls and rig choices, captured binding/pose pruning, and removal of generated outputs when their Boolean inputs are deleted.
- Frozen schema-7 migration without source/audio changes, schema-8 control/key/seed round trips, recovery, and all earlier schema fixtures.
- Existing M0–M6 scene, skinning, animation, drawing, media, export-cleanup, and storage regressions.

The complete headless `--verify output` run passes through M0–M7, including prior fidelity cases, the 50-bone workload, audio/media jobs, and batch export. Its [combined report](../../output/report.json) and [M7 report](../../output/m7-report.json) contain measured data and artifact locations.

| M7 check | Observed result |
| --- | --- |
| CPU PNG sequence | All 120 frames byte-match same-frame CPU preview |
| Range and dimensions | `[0,120)` at 24 fps, 960 × 720 |
| CPU/GPU comparison | Frames 0, 18, 40, 60, 88, 119 pass |
| Covered-channel error | Mean absolute error approximately 0.031–0.074/255; p95 maximum-channel error 1/255 |
| Acceptance threshold | Covered-channel mean below 1/255 and p95 at most 8/255 |
| Bake/render comparison | Dynamics, body, path, boil, and particles compared at frames 0, 6, 18, 23 after baking `[0,24)` |
| Bake acceptance | Covered-channel mean error below 0.15/255; undo restores authored data, allowing reserved IDs |
| Video | H.264, 120 decoded frames at 24/1 fps, five seconds |
| Audio | AAC, 48 kHz stereo, five-second mix retained |
| Source invariants | Evaluation, PNG export, and video export leave authored data unchanged |
| Storage | Package and recovery reopen with identical control/reference data |

One small-fixture run measured frame evaluation at approximately 0.44 ms median and 1.54 ms p95 across eight requested frames. This includes repeat/random seeks and is not a production-scene or latency benchmark. Simulation replays from shot In at 120 Hz and grows with duration/control count. The legacy larger rig benchmark remains separately recorded in the combined report.

## Native application

The local Apple Silicon bundle launches at frame 40 with each of the four Motion tabs. Native smoke capture produces 2640 × 1880 viewport images at 2× scaling. See the [native check record](../../output/m7-native-checks.json), [Deform screenshot](../../output/editor-motion.png), and [particle screenshot](../../output/editor-motion-particles.png). The Deform view shows evaluated knots; Rigs / shapes exposes captures and Boolean construction; Motion exposes path/dynamics/body/boil; Particles exposes the emitter settings and scrolling bake controls.

The packaged executable is atomically replaced, with an ad-hoc signature and versioned dependency notices in Resources. The example is copied to the user's Application Support Examples directory without overwriting a modified example. Existing user windows and histories are not terminated.

Screenshots prove launch and visible layout. Engine tests verify editing semantics. Physical pointer feel, tablet pressure/tilt, IME composition, VoiceOver, trackpad gestures, native audio-device synchronization, input latency, Intel Macs, and other platforms remain unverified.

## Reproduction

From the repository root:

```sh
./scripts/editor test --workspace --locked
./scripts/editor clippy --workspace --all-targets --locked -- -D warnings
./scripts/editor fmt --all -- --check
./scripts/package-editor
./target/release/rig-lab-editor --verify output
./target/release/rig-lab-editor --verify-motion output
./target/release/rig-lab-editor --project output/m7-motion.riglab --motion --frame 40
```

The M7-only verifier requires `output/m6-media.riglab`; the complete verifier generates it. FFmpeg and ffprobe must be installed for video checks; they are not bundled. Native smoke checks use disposable `/tmp` copies and recovery folders to avoid modifying normal files or recovery slots.

The new polygon dependency is pinned to `i_overlay` 9.2.0, with `i_float` 5.0.0, `i_tree` 0.20.0, `i_key_sort` 0.12.0, and `i_shape` 5.0.0. Exact license texts and upstream commit/hash records are retained in [third_party](../../third_party/README.md). A full distribution audit of the prior dependency tree remains a release-packaging task.

## Remaining scope

Alternate captures share the skeleton hierarchy. Curvers are vector-only. Boolean output is flattened and requires closed sibling inputs; nested feedback and topology animation baking are absent. Quad image projection is rasterized at layer-unit resolution. Springs do not form a general constraint graph. Physics has only point-mass floor contacts, and particles are circles without collision or texture instancing. Simulation supports 60 seconds from shot In; baking supports bounded integer ranges and approximates procedural subframes between keys.

The next implementation milestone is **M8: extended scene and live workflows**. General physics, full alternate bone sets, raster meshes, detailed Moho behavior matching, production performance, physical acceptance, and distribution hardening remain explicit work items.
