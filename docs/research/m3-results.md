# Animation workflow results

M3 turns the authored rig into a saved animation workflow with typed property channels, key editing, rational shot timing, and matching PNG-sequence export. The native app is version 0.4.0; document schema is 4 and the package container remains version 2.

Date: **27 November 2026**. Verified on Apple M1 Pro, macOS 27.2.1, Rust 1.95.0, eframe/egui 0.37, wgpu 30.0.2, and the pinned Vello CPU/GPU 0.4 stack.

## Delivered behavior

| Area | Implementation |
| --- | --- |
| Channels | Bone angle, layer position, local rotation, group opacity, visibility, solid fill RGBA |
| Timing | Rational sample positions and fps; deterministic random seeks; monotonic playback anchor |
| Shot settings | Editable In, exclusive Out, fps numerator/denominator, and canvas size |
| Key editing | Stable key/track IDs, insertion/upsert, multi-selection, move, duplicate, delete, snapping, collision rejection |
| Interpolation | Step, Linear, Smooth; explicit unwrapped or shortest-angle rotation |
| Auto-key | Visible state; automatic insertion or existing-key-only editing; explicit key insertion available in either state |
| Navigation | Ruler scrubbing, frame number, first/last, previous/next, keyboard stepping, looping and non-looping playback |
| Rig integration | FK/IK poses create typed angle keys; root motion moves the rig and bound artwork together |
| History | Key and shot commands, grouped pose drags, cancellation, dependent-track restoration on structural undo |
| Storage | Schema-4 tracks, shot settings, migration of M2 pose keys, exact save/reopen and recovery round trips |
| Export | Current-frame PNG, CPU/GPU PNG sequences, exact half-open ranges, dimensions, alpha, progress, cancellation, metadata, CLI |

The [animation contract](../architecture/animation.md) defines evaluation and range semantics. The [editor guide](../../apps/editor/README.md) gives the rigging, animation, and export workflow.

## Automated evidence

All **65 workspace tests** pass, and formatting and strict Clippy checks pass. The prior scene and rigging tests remain. New tests exercise rational sample equivalence, exact endpoints, Step/Linear/Smooth interpolation, shortest-angle behavior, all value types, immutable authored data, invalid-target rollback, auto-key policy, grouped pose edits, key collisions, move/duplicate/delete history, dependent-track restoration, shot trimming, rational-rate playback, schema-3 migration, typed animation recovery, alpha, dimensions, export cancellation, and destination preservation.

A root-motion regression also checks a posed rigid shape under an animated root with a nonuniform mirrored base transform. The evaluated artwork equals the global scene motion applied after skinning, keeping the rig and artwork in the same scene space.

## Five-second workflow

The saved [five-second example](../../output/m3-five-second.riglab) contains an authored arm and leg, four bones, eight typed tracks, and 33 keys. It animates the rig, root position, arm-group opacity, shadow visibility, and a solid fill. The workflow duplicates and moves a key, deletes it and undoes the deletion, saves/reopens the project, and recovers the same animation from a checkpoint.

The shot is `[0, 120)` at `24/1` fps. Export produces exactly **120 images**, named `frame_000000.png` through `frame_000119.png`, with no frame 120. All 120 CPU-exported PNGs are compared byte for byte against independent preview renders at the same export resolution and sample times. Every comparison passes.

Three GPU-exported frames are independently compared byte for byte with GPU preview readbacks. Five representative animated frames also pass CPU/GPU pixel-tolerance comparisons, including changed transforms, opacity, visibility, and fill. The original SVG fidelity fixtures and M2 deformation checks continue to pass. Renderer agreement establishes consistency, not deep-bend aesthetic quality.

The verifier exports to a new `output/m3-sequence-<id>` directory and writes its exact location, range, count, elapsed time, and comparison results into [report.json](../../output/report.json). A separate CLI smoke export checks an explicit subrange, output dimensions, and opaque output. An export's final `sequence.json` identifies completed output.

## Native application evidence

The development-signed macOS app launches independently of Cargo and captures its Animate, weight-inspection, and Setup views for visual inspection. The native timeline shows typed rows, the current frame, auto-key state, interpolation, range settings, key tools, and export controls. The packaged app's signature and property list are validated.

The automated captures verify launch and layout. Physical mouse/trackpad interaction feel, tablet pressure/tilt, native IME, VoiceOver, and input-to-display latency still need manual acceptance. They are not certified by screenshots or headless tests.

## Remaining boundaries

M4 is next: reusable actions, corrective drivers, graph curves, switch controls, stronger IK, and deformation foundations. The current timeline uses the three fixed interpolation modes; graph handles and custom easing are not implemented. PNG-sequence jobs are limited to 10,000 frames. Audio and encoded video remain later media milestones.

Point animation, reusable animation clips, mesh deformation, weighted-gradient coordinate deformation, advanced masks, and adaptive screen-space curve sampling remain open. Linear blend skinning can still fold at deep bends. M3 demonstrates the complete five-second animate/save/reopen/export path without claiming broad Moho feature parity or production input certification.
