# UX2 selection and transform results

Recorded **28 November 2026** on the current Apple M1 Pro Mac. Application **0.13.0**, document schema **12**, project container version **2**.

## Delivered

The [selection/transform workflow](../ui/transforms.md) adds separate Select/Points tools, Move/Rotate/Scale canvas handles, Local/World axes, Center/Origin/custom pivots, numeric position/rotation/scale, uniform scaling, snapping, explicit transform keys, and contextual disabled guidance. Bounds work for vectors, images, and groups, including projected camera views. Three new original icons extend the Graphite family to 43.

Setup edits rest matrices; Animate writes position/rotation/scale tracks. Transform plans validate all affected channels before applying one batch. Auto-key, inherited locks, outgoing interpolation, one-gesture undo, cancellation, and no-op gestures retain their documented behavior. Inspecting small imported scales does not clamp or edit them.

Schema 12 adds positive LayerScale multipliers after animated rotation. Older projects migrate without modifying source files. A frozen schema-11 project and its preceding tagged PNG16 frame extend the earlier migration fixtures. UI pivots, tool settings, selection, and handles remain outside authored documents.

## Verification

- **205 workspace tests pass**, including transform math with reflected/nonuniform parents, camera unprojection, pivot compensation, unwrapped full turns, atomic Auto-key/lock rejection, cancel/no-op behavior, scale sampling/composition, and package/recovery migration.
- Strict Clippy with `-D warnings` and formatting checks pass.
- **14 synthetic native-input cases** exercise real egui pointer/key responses for move/rotate/scale handles in Setup/Animate, Shift, Escape, Auto-key blocking, UI-only pivot placement, return-to-start cancellation, click selection, and displaying small imported scale values. See the [input audit](../../output/ux2-input-audit.json).
- The 15 workspace routes and independent-tab history/save guards are rechecked without changing source projects.
- The Transform Studio export verifies **120 matching CPU preview/PNG frames**, six CPU/GPU samples, unchanged source/rest geometry, and exact package/recovery round trips. See the [transform report](../../output/ux2-transforms/ux2-report.json).
- The M8C regression covers another 120 PNG16 frames, six CPU/GPU samples, independent EXR decoding, color/video metadata and audio retention, mixed jobs, and frozen schema-10 frame equivalence. A separate current-build export verifies the frozen schema-11 frame; all 120 legacy PNG16 frames also match the preceding 0.12.0 output byte for byte. See the [engine report](../../output/ux2-engine/m8c-report.json) and [legacy checks](../../output/ux2-legacy-checks.json).

## Native review

| View | Capture |
| --- | --- |
| Move / selected group | [Move](../../output/ux2-move.png) |
| Rotation handle | [Rotate](../../output/ux2-rotate.png) |
| Scale handles | [Scale](../../output/ux2-scale.png) |
| Rest edit / parent controls | [Setup](../../output/ux2-setup.png) |
| Point editing | [Points](../../output/ux2-points.png) |
| 1040×700 logical window | [Compact](../../output/ux2-compact.png) |
| Updated component/icon catalog | [Components](../../output/ux2-components.png) |

The [check record](../../output/ux2-native-checks.json) records captures, audits and packaging. The ad-hoc signed local app retains the dependency notices and original app icon. A separate Studio example is installed without replacing existing edited examples or closing older app windows.

These checks do not establish physical mouse/tablet/trackpad latency/feel, macOS IME or VoiceOver acceptance, AV synchronization, calibrated display matching, cross-platform packaging, or broad Moho parity. Positive animation scale, bound/driven-layer restrictions, and animated-shear limits are explicit in the workflow contract.

## Reproduce

```sh
./scripts/editor fmt --all -- --check
./scripts/editor test --workspace --locked
./scripts/editor clippy --workspace --all-targets --locked -- -D warnings
./scripts/package-editor
./target/release/rig-lab-editor --verify-transforms output/ux2-transforms
./target/release/rig-lab-editor --project output/ux2-transforms/ux2-studio.riglab --workspace animate --tool move --select-layer parcel --frame 40
./target/release/rig-lab-editor --project /tmp/studio.riglab --audit-transforms --smoke-test /tmp/transforms.png --recovery-dir /tmp/rig-lab-transform-recovery
```

Native smoke runs use owned temporary paths and skip saved UI preferences. M8C verification requires the existing M8B fixture and externally installed FFmpeg/ffprobe. The current next priority is guided bone → bind → test rigging, followed by timeline/curve and drawing refinement. M8D scripting remains queued behind usability work.
