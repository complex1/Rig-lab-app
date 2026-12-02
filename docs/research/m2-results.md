# Rigging foundation results

M2 adds an authored skeleton and working artwork deformation to the native editor. The fixed arm has become editable bone data, and newly imported artwork can be rigged from scratch. Scene identities, command history, packaged saves, migration, and recovery remain integrated.

Date: **27 November 2026**. Environment: Apple M1 Pro, macOS 27.2.1, Rust 1.95.0, eframe/egui 0.37, wgpu 30.0.2, and Vello CPU/GPU 0.4. Application version: 0.3.0.

## Delivered behavior

| Area | Implementation |
| --- | --- |
| Bones | Stable IDs, root/child creation, naming, local setup, parent selection, rest-preserving reparenting, attached-joint length updates |
| FK | Local pose angles, ancestor propagation, numeric and canvas controls, optional angle limits |
| IK | Connected two-bone chains, bend direction, rotated ancestors, reach projection, finite coincident targets, bounded angle-limit refinement |
| Rigid binding | Exact bone/shape affine composition, including mirrored and nonuniform artwork transforms |
| Weighted binding | Allowed-bone sets, automatic nearest influences, per-anchor and per-handle normalized weights |
| Manual correction | Influence sliders, optional adjacent handles, single-bone point assignment, evaluated point overlays |
| Geometry evaluation | Original curve samples with interpolated weights, retained holes and closure, expanded weighted strokes |
| Picking | Posed artwork, holes, clips, and nonuniformly scaled bound strokes |
| Undo | Bone edits, pose drags, weight corrections, hierarchy edits, branch deletion and restoration of dependent keys and bindings |
| Storage | Schema 3 in the existing version-2 package container, exact authored rig round trips, M0/M1 migration, rig recovery |
| Preview | Skeleton pose snapshots on the existing timeline, runtime sampling, current-frame PNG export |

See the [rigging contract](../architecture/rigging.md) for coordinate conventions and explicit limits, and the [editor guide](../../apps/editor/README.md) for the workflow.

## Verification evidence

All **47 workspace tests** pass. The M1 tests remain, with new coverage for arbitrary hierarchies, bind-pose identity, nested mirrored artwork, FK propagation, both IK bend directions under rotated ancestors, limits and unreachable targets, rest-preserving reparenting, cycles, attached joints, normalized manual weights, linked-shape independence, copied point references, branch-deletion dependencies, drag cancellation, deterministic pose sampling, migration, rig package/recovery round trips, dangling references, and evaluated shape/stroke picking. Formatting and Clippy with warnings denied pass.

The headless rig workflow creates a leg chain beside the authored arm, applies weighted and rigid bindings, corrects an arm point and handles, solves leg IK, groups pose changes as one undo step, deletes and restores a branch, saves/reopens the project, and recovers the same authored document from a checkpoint. It retains the original geometry throughout. The saved example is [m2-workflow.riglab](../../output/m2-workflow.riglab).

The original SVG fixtures still pass their established covered-pixel fidelity tolerances against resvg. M2 rest, posed, and deep-bend renders pass CPU/GPU agreement: covered-channel mean absolute error is below 0.04 on a 0–255 scale, with p95 maximum channel error of 1. Agreement checks renderer consistency, not aesthetic quality at deep bends.

The native application is packaged, development-signed, launched, and captured in Pose, Setup, and point-weight views for visual inspection. Physical input acceptance remains open.

## Measured workload

The new synthetic workload evaluates **50 bones in 25 two-bone chains, 100 filled shapes, and 10,000 authored points at 1920 × 1080**. Half the shapes are rigid and half weighted, with up to four automatic influences per point. These measurements use five warmup frames and 24 recorded samples.

| Measurement | p50 | p95 |
| --- | --- | --- |
| Evaluation | 3.614 ms | 27.868 ms |
| CPU raster | 3.771 ms | 15.671 ms |
| GPU encode, submit, and wait | 4.102 ms | 21.290 ms |

The fixture contains synthetic polygons without strokes, clips, corrective drivers, or input-latency measurement. These results establish a larger engine baseline; they do not certify production-character performance or end-to-end playback timing. The separate courier fixture still includes curves, gradients, and weighted strokes. The current [machine-readable report](../../output/report.json) is the source of the recorded measurements.

## Remaining work

M3 is next: typed animation channels, timeline selection and key movement, deterministic shot evaluation, shot settings, and matching PNG-sequence export. M2's pose snapshots intentionally keep the existing preview workflow usable until that implementation arrives.

Deep-bend folding, weighted gradient coordinate deformation, adaptive screen-space sampling, and deforming group clips remain open. Longer-chain IK, corrective actions, and mesh tools are later milestones. Native IME, physical tablet pressure and tilt, VoiceOver, gesture feel, and input-to-display latency still require manual checks.
