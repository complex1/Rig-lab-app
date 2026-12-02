# Animation editor development roadmap

Deliver the application through complete working workflows. Research establishes the target; short technical prototypes resolve major risks; implementation then joins document editing, rigging, animation, and export. Broad Moho parity remains the long term objective across multiple releases.

The [M0 technical prototype](../../prototypes/rig-lab/README.md) is runnable on the current Apple Silicon Mac. Rendering, import, storage invariants, and native launch have automated evidence; physical input, accessibility, and larger-workload checks remain open. See the [result record](../research/prototype-results.md) before marking M0 complete.

The [M1 scene foundation](../../apps/editor/README.md) is now implemented in the main Cargo workspace. Stable geometry identities, layer and point commands, structural undo, project packages, migration, recovery, and renderer regression checks have implementation evidence in the [M1 results](../research/m1-results.md). Physical desktop acceptance remains open across both stages.

The [M2 rigging foundation](../research/m2-results.md) adds authored bones, FK and two-bone IK, rigid and weighted binding, allowed-bone sets, point corrections, rig history, and schema-3 migration. It is integrated with native editing, rendering, project saves, and recovery.

The [M3 animation workflow](../research/m3-results.md) now implements typed channels, keyframe editing, rational shot timing, explicit auto-key, matching PNG-sequence export, migration, and animation recovery. The five-second example exports exactly 120 frames, verified against preview.

The [M4 character-control workflow](../research/m4-results.md) implements sampled reusable actions/clips, solved-angle correctives, point offsets, graph easing, switches, vector cages/pins, and persistent multi-bone IK with bounded stretch and bend preference. All 87 workspace tests pass, and the M4 example's 120 CPU-exported frames match preview byte for byte. Raster deformation, general driver graphs, production-scene performance, and physical desktop acceptance remain open.

The [M5 drawing/compositing workflow](../research/m5-results.md) adds native pencil/pen and shape tools, held drawing cells, onion skins, reusable vector styles, alpha masks, and four group blend modes. The M5 example retains the M4 character and adds independent drawings, style links, and animated masking. Its 120 CPU-exported frames match preview; 100 workspace tests pass. Shared-edge drawing, variable-width brushes, luminance masks/filters, and physical desktop acceptance remain open.

The [M6 production media workflow](../research/m6-results.md) adds packaged WAV clips, waveform timing, editable mouth cues and amplitude drafts, a bounded layered PSD importer, independent project tabs, an artwork library, MP4 encoding, and snapshot batches. The example exports matching PNGs and a five-second 120-frame H.264/AAC video; 115 workspace tests pass. Physical AV synchronization, broader media/PSD formats, full rig libraries, and production-scene performance remain open.

The [M7 procedural motion workflow](../research/m7-results.md) implements curvers, vector/raster quads, alternate pose/binding captures, Boolean vector combinations, path following, angular springs, point-mass floor physics, seeded circle particles, and line boil. These integrate with authoring, keys, undo, persistence, recovery, baking, picking, and export. All 137 workspace tests pass; 120 exported CPU frames match preview and the five-second video retains its audio. Scope limits are explicit in the [motion contract](../architecture/procedural-motion.md); full Moho behavior parity and production-size performance remain open.

M8 is being delivered in parts. [M8A camera and multiplane depth](../architecture/scene-camera.md) implements camera channels, depth planes, projected picking, world edit mode, storage, and export. The [M8A results](../research/m8a-results.md) record 155 passing tests and 120 matching preview/export frames. [M8B video references and reviewed motion tracking](../architecture/video-tracking.md) now adds packaged silent reference frames, bounded patch analysis, explicit sample review/correction, and camera-aware baking to ordinary position keys. The [M8B results](../research/m8b-results.md) record 176 passing tests, 120 matching preview/export frames, and a synthetic occlusion/review audit. M8 remains **in progress**. [M8C color and image formats](../architecture/color-formats.md) now delivers sRGB/Display P3 tagged output, PNG16, linear float32 OpenEXR, PNG ICC normalization, and per-job settings. The [M8C results](../research/m8c-results.md) retain the explicit 8-bit sRGB renderer boundary. M8D versioned scripting remains planned in the feature expansion program, followed by live input/output workflows. Each part must preserve the established document and export guarantees.

## Current feature priority

On **30 November 2026**, the user selected all ten remaining feature areas as the next program, with **pressure-sensitive and variable-width drawing brushes first**. Follow the [feature expansion sequence](feature-expansion.md). Earlier usability work stays delivered; accessibility/input acceptance remains tracked alongside feature development.

## Usability foundation and remaining acceptance

UX1 introduces the [Graphite design system](../ui/design-system.md), shared native components/icons, five workspaces, docked feature content, hierarchy controls, and timeline organization. The earlier UX priority delivered the workflow improvements below. Continue tracking remaining input/accessibility work in the [UX backlog](../ui/ux-backlog.md), using the [workflow acceptance scenarios](../ui/workflows.md), alongside the current feature expansion program. [UX2 selection and transforms](../research/ux2-results.md) now adds canvas handles, numeric properties, axes, pivots, snapping and ordinary scale animation in schema 12. [UX3 guided rigging](../research/ux3-results.md) now delivers focused binding and a temporary FK test workflow. [UX4 timeline and curves](../research/ux4-results.md) now adds grouping, marquee selection, key retiming and curve workflows. [UX5 drawing and points](../research/ux5-results.md) now adds contextual options, pending-path states and anchor/handle editing feedback. [UX6 property forms](../research/ux6-results.md) now adds shared rows, units, summaries and secondary disclosures. [UX7 asset/audio context](../research/ux7-results.md) now adds thumbnail collections, import reviews, source details and waveform/cue navigation. [UX8 delivery history](../research/ux8-results.md) now adds snapshot summaries, persistent per-job outcomes and saved-output review. Keyboard/accessibility coverage and physical input acceptance remain tracked.

## Milestone sequence

| Stage | Deliverable | Depends on | Completion criteria |
| --- | --- | --- | --- |
| Research baseline | Public feature inventory and architecture proposal | None | Current version recorded, requirements captured, behavior-audit gaps identified |
| M0 | Rendering, SVG, and macOS UI prototypes | Research baseline | Record tested versions, fidelity results, timings, input findings, and stack decision |
| M1 | Editable scene and document foundation | M0 | Import supported SVG, edit layers and points, undo, save, reopen, recover autosave |
| M2 | Rigging foundation | M1 | Create bones, pose FK and basic IK, bind rigidly and with editable weights |
| M3 | First usable animation release | M2 | Keyframe a short shot, scrub and play it, reopen it, export matching PNG frames |
| M4 | Advanced character controls | M3 | Actions, corrective drivers, graph curves, switches, stronger IK, basic mesh deformation |
| M5 | Drawing and compositing tools | M4 core data contracts | Drawing exposures, onion skins, drawing tools, styles, masks, effect foundations |
| M6 | Production media workflow | M3; relevant M4–M5 features | Audio and lip sync, PSD workflow, tabs, original asset library, video export, batch jobs |
| M7 | Advanced deformation and procedural motion | M4–M6 | Curvers, alternate rigs, shape combinations, dynamics, particles, physics, path following |
| M8 | Extended scene and live workflows | Stable core and media adapters | Camera depth, tracking, wider color and format support, scripting, live inputs and streaming |
| M9 | Parity audit and platform expansion | Stable macOS release and feature implementations | Resolve detailed audit gaps; validate Windows and Linux packaging and behavior |

M5 and M6 contain some independent work, but preserve a single tested mainline and integrate each feature through the document and command APIs. Calendar estimates should follow M0 measurements and the expanded behavior audit rather than treating feature names as equally sized tasks.

## M0 implementation brief

Build disposable prototypes in a clearly separated area. Do not design the full application around an untested renderer.

| Prototype | Required artifact | Decision it settles |
| --- | --- | --- |
| Editable SVG import | Original source, normalized data, source mapping, import diagnostics, rendered comparison | Whether the parser approach preserves required editability |
| Canvas renderer | Windowed and offscreen render of the same display list | Renderer coverage, device sharing, color and alpha handling |
| Curve skinning | Original arm artwork at rest and multiple bends, with visible weights | Deformation representation and first quality limits |
| Editor input | Small canvas, numeric inspector, text field, keyframe strip | macOS text, focus, shortcuts, HiDPI, trackpad, tablet event path |
| Reproducible build | Exact dependency and toolchain versions, commands, hardware and timing notes | A stack that can be recreated and measured |

Select Rust, UI integration, and a primary renderer after these results. Update the architecture documents when evidence changes a proposal. Define supported macOS versions and Apple Silicon versus Intel distribution from actual dependency and hardware checks.

## M1 foundation backlog

1. Establish the Cargo workspace and narrow module APIs from the architecture.
2. Implement persistent IDs, layer hierarchy, paths, paints, validation, and setup state.
3. Add SVG preflight, normalization, provenance mapping, and import reports.
4. Build selection, viewport controls, layers, basic inspector, and point movement.
5. Add commands, drag transactions, undo and redo, including structural edits.
6. Add the versioned project package, atomic save, reopen, autosave, and recovery.
7. Add the headless render runner and original scene fixtures.

## M2 rigging backlog

1. Add bone creation, naming, parenting, setup transforms, and pose manipulation.
2. Add rigid binding and verify nested and mirrored transforms.
3. Add FK and two-bone IK with bend direction, reach handling, and angle limits.
4. Add point and weighted binding, allowed-bone sets, and weight inspection.
5. Add manual weight correction and evaluated-geometry picking.
6. Inspect curved joints, tangents, holes, and strokes at demanding poses.

Keep a small pose editor usable throughout this stage. A static skeleton overlay without artwork deformation does not complete M2.

## M3 animation release backlog

1. Implement typed channels and a deterministic evaluator with rational time.
2. Add key insertion, deletion, duplication, movement, snapping, and interpolation.
3. Add timeline selection, frame navigation, playback, range controls, and visible auto-key state.
4. Save and reopen tracks and bindings with stable object references.
5. Export PNG sequences using the same frame evaluation and rendering path.
6. Package a macOS application and run the complete workflow outside the development process.

### Release acceptance

An animator must be able to import the original layered character, rig an arm and leg, correct a weighted bend, keyframe a five-second shot, preview it, save and reopen it, and export the requested range. A five-second shot at 24 fps exports exactly 120 frames under the documented range convention.

Undo and redo must cover rig and keyframe changes. Exported frames must match previewed artwork at the same sample times, accounting for declared quality settings. Missing assets and unsupported SVG content must produce understandable recovery paths.

## Verification strategy

| Area | Meaningful verification |
| --- | --- |
| Document and storage | Save/reopen round trip, migration fixtures, interrupted save recovery, missing assets |
| Geometry and import | Transforms, curve closure, holes, clips, group opacity, source mapping, font substitution |
| Rigging | Bind pose identity, parenting, mirrored rigs, weight normalization, IK limits and unreachable targets |
| Animation | Same frame after random seeks, interpolation endpoints, angular wrapping, cycle boundaries |
| Editing | Structural undo, deletion and restoration of dependencies, drag cancellation, key creation policy |
| Rendering | Static comparison images and scene snapshots with explicitly chosen pixel tolerances |
| Export | Exact frame count, range boundaries, alpha, dimensions, cancellation, preview consistency |
| Desktop | Focus, text composition, Cmd shortcuts, HiDPI, keyboard access, packaged app launch |

Write tests for engine invariants and data-loss risks. Use visual fixtures for rendering and manual workflow checks for interaction quality; avoid tests that only repeat widget implementation.

## Initial performance targets

These are proposed budgets to measure, not achieved performance claims or Moho benchmarks. Record the exact baseline Mac and use release builds with a warm renderer.

| Measurement | Initial target |
| --- | --- |
| Playback workload | 1080p shot, about 100 vector shapes, 50 bones, and 10,000 authored curve points |
| Playback | Sustain 24 animation frames per second on the baseline device |
| Editor response | Aim for 60 Hz pointer feedback on the same scene |
| Latency | Report p50 and p95 input-to-display latency and frame evaluation/render time separately |
| Longer scene | Measure a ten-second shot with keys and basic clips, including cold start and warm playback |

Measure import time, memory, save time, and export throughput as well. If an effect exceeds the interactive budget, use an explicit preview-quality control while preserving full export quality. Adjust supported scene sizes from evidence.

## Main risks and responses

| Risk | Early response |
| --- | --- |
| SVG appearance survives but editable structure disappears | Source metadata and node-mapping prototype in M0 |
| Deep bends collapse or curves kink | Weighted curve fixture in M0; manual weights in M2; correctives in M4 |
| Renderer lacks a required mask or stroke behavior | Capability matrix and backend choice before full UI work |
| UI stack has poor essential macOS behavior | Input prototype and explicit fallback decision in M0 |
| Animation drivers form cycles | Restricted driver stages and dependency validation |
| Format changes lose authored work | Versioned storage, migrations, atomic saves, recovery fixtures |
| Feature parity grows without a finish line | Expand each feature family into reference behaviors and acceptance cases |
| Private source distribution conflicts with a dependency choice | Review exact pinned dependencies and retain required notices before packaging |

## Deferred compatibility decisions

Keep `.moho` project interchange, Moho script compatibility, export format coverage, and exact keyboard and gesture matching as explicit work items. A familiar interface and equivalent animation capabilities do not establish file or script compatibility.

UX3 guided rigging is delivered in 0.14.0. UX4 timeline/channel grouping, key selection and curve usability is delivered in 0.15.0. UX5 drawing-tool options, point/handle feedback and draft/exposure workflows are delivered in 0.16.0. UX6 property forms, units and progressive disclosure are delivered in 0.17.0. UX7 asset/audio thumbnails, reviewed imports, waveform/cue navigation and source-state feedback are delivered in 0.18.0. UX8 delivery job history, summaries and output review are delivered in 0.19.0. The [0.19.1 Layers repair](../research/layers-results.md) adds hierarchy drag/drop, multi-selection, bulk deletion and correct current-frame visibility controls. D1 initial pressure/variable-width vector ink is implemented in 0.20.0; see the [results](../research/d1-brush-results.md). [D2 raster painting](../research/d2-raster-results.md) is implemented in 0.21.0; [D3 fill/topology](../research/d3-results.md) is implemented in 0.22.0; [D4 editable text](../research/d4-text-results.md) is implemented in 0.23.0, [F1 frame-by-frame](../research/f1-results.md) is implemented in 0.24.0, [R1 raster deformation](../research/r1-results.md) is implemented in 0.25.0, [C1 character workflow](../ui/character-workflow.md) is implemented in 0.26.0 with [verified boundaries](../research/c1-results.md), [E1 effects](../ui/effects.md) is implemented in 0.27.0 with [verification](../research/e1-results.md), [MD1 media expansion](../ui/media-expansion.md) is implemented in 0.28.0 with [verification](../research/md1-results.md), [TR1 tracking expansion](../ui/tracking-expansion.md) is implemented in 0.29.0 with [verification](../research/tr1-results.md), [SC1 3D scene controls](../ui/spatial-scenes.md) is implemented in 0.30.0 with [verification](../research/sc1-results.md), and M8D scripting is next in the [feature expansion program](feature-expansion.md); keyboard/accessibility and physical input acceptance remain tracked. Preserve the completed M8A camera, M8B reference/tracking, and M8C color/output workflows. M8D versioned scripting remains a later feature milestone. Preserve the prior scene/rig/drawing fixtures, save/recovery guarantees, audio timing, and preview/export consistency. Complete the outstanding physical AV/input checks and larger-workload measurements as the editor grows.

## Current priority: Moho workflow refactoring

W1 in 0.31.0 begins the persistent workspace, tool/command registries and panel placement. It preserves schema 20 and the existing engine. The [refactoring program](../refactoring/README.md) tracks research, the feature mapping and pending tool/timeline parity. M8D feature expansion follows this workflow work.
