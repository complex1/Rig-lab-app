# Scene foundation results

M1 now has a runnable native editor backed by independent scene and project-storage libraries. Persistent point and segment identities, shared geometry, reversible edits, versioned packages, and crash recovery are implemented. The first prototype remains under `prototypes/rig-lab` for comparison.

Date: **27 November 2026**. The tested environment is the Apple M1 Pro Mac, macOS 27.2.1, Rust 1.95.0, and the pinned Metal renderer stack from M0.

## Delivered behavior

| Area | Result |
| --- | --- |
| Workspace | Scene core and storage libraries are independent of the native app; core has no GUI or GPU dependency |
| Geometry | Persistent IDs for geometry, contours, segments, anchors, and handles |
| Shapes | Independent styles and layer placement, with shared or independent geometry on duplication |
| Layer editing | Groups, naming, visibility, locking, duplication, ordering, reparenting, deletion |
| Point editing | Anchor and handle movement through stable IDs; attached handles follow anchors |
| Undo | Reversible changes, grouped and coalesced drags, cancellation, structural resource restoration |
| Picking | Evaluated geometry, compound holes, supported clips, inherited visibility, zero-opacity groups |
| Storage | Version 2 ZIP package, source SVG, deduplicated PNG resources, checksums, atomic replacement |
| Migration | M0 JSON imports without changing the original file or losing the existing node IDs |
| Recovery | Background checkpoints, previous-generation fallback, session isolation, unsaved-copy recovery |
| Native editor | New M1 application bundle, layout, selectors, inspector, recovery UI, PNG export |

## Verification

All 28 workspace tests pass. They exercise rig invariants, stable identities, drag grouping, cancellation, no-op edits, shared-geometry deletion, deep versus linked duplication, world-preserving reparenting, sibling ordering, locks, invalid-batch rollback, saved-state tracking, asset deduplication, exact package round trips, migration, checksums, future-version rejection, unsafe entries, interrupted writes, recovery fallback, and isolation between windows. Formatting and Clippy with warnings denied also pass.

The headless M1 workflow imports the courier, moves a stable point, creates a transformed group, reparents the sleeve without moving it in world space, creates a linked shape, deletes and restores the group, saves and reopens a package, and checks recovery. It renders the reopened project and asserts that the original point and segment IDs survive.

Both original SVG renderer fixtures continue to pass the M0 fidelity tolerances. The machine-readable [verification report](../../output/report.json) contains the workflow checks and the current timing measurements. The native application was launched and its viewport captured for visual inspection.

Run the commands in the [editor guide](../../apps/editor/README.md) to reproduce the checks. The [project format](../architecture/project-format.md) records the persisted schema and recovery protocol.

## Remaining boundaries

The M1 editor is a scene foundation, with the sample two-bone rig retained for continuity. It does not yet provide arbitrary skeleton creation or a complete animation timeline. Shapes can share a complete geometry object; arbitrary edge-loop selection and drawing topology require the later vector tools.

Renderer and deformation limits from M0 remain, including unsupported masks and filters and visibly folded outlines at deep bends. Native IME, physical tablet input, VoiceOver, and input-to-display latency still need manual acceptance; native launch and viewport capture do not certify those workflows.

The next development stage is M2: authored bone identities, bone creation and parenting, setup transforms, general FK, basic IK constraints, and binding tools on this persistent document model.
