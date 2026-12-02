# Character-control workflow results

M4 implements reusable actions and clips, bone-driven point corrections, graph easing, switch groups, vector cages and pins, and persistent multi-bone IK. The native app is version 0.5.0, document schema is 5, and the package container remains version 2. Source remains private and Cargo packages are not publishable.

Date: **27 November 2026**. Verified on the current Apple M1 Pro using Metal, Rust 1.95.0, eframe/egui 0.37, wgpu 30.0.2, and pinned Vello CPU/GPU 0.4. M4 adds no dependencies. The [control contract](../architecture/character-controls.md) defines behavior and limits; the [editor guide](../../apps/editor/README.md) covers authoring.

## Delivered behavior

| Area | Implementation |
| --- | --- |
| Reusable animation | Integer-frame capture of chosen shot channels, preserved source keys, independent actions, named sources |
| Clips | Placement, half-open range, repeats, deterministic priority, Replace/Additive blend, animated weight |
| Correctives | Solved-angle drivers, stable local point/handle deltas, posed sculpting and numeric corrections |
| Point animation | Per-shape, per-point local offset channels, independent of shared source geometry |
| Graph editing | Cubic time/ease handles, numeric coordinates, overshoot bounds, sampled component plot |
| Switches | Default or keyed direct-child selection, Step-only choices, None option |
| Deformation | Editable fixed-topology vector cage, animated vertices, fold rejection, radius-based pins |
| IK | Persistent targets for connected 2–32-bone chains, bend preference, limits, bounded stretch and iterations, residual diagnostics |
| Integration | Shared preview/picking/export evaluation, controller history, structural dependency cleanup, duplication, save/recovery |

## Automated evidence

All **87 workspace tests** pass. Formatting and strict Clippy checks pass. The M0–M3 regression suite remains included.

New engine tests cover Bézier endpoints and monotonic time, rejected handles and rollback, bounded-value overshoot, action capture/source preservation, looping and animated weight, additive reference poses and clip ordering, forbidden action-weight feedback, linked-shape correction isolation, cage identity and barycentric warp, holes and root motion, folded-key rollback, pin falloff, multi-bone reach and stretch, limits, bend-side stability, IK-before-corrective ordering, independent-chain validation, switch targets, duplication, dependency deletion/undo, and stateless random seeking.

Storage tests cover frozen schema-4 migration, complete action/cage/pin/curve package and recovery round trips, and malformed control rejection. Picking tests check post-pin artwork and hidden switch children. An export test deliberately creates an intermediate cage fold through easing overshoot and verifies failure cleanup.

## Saved character workflow

The [M4 example](../../output/m4-character.riglab) extends the five-second courier with a repeated leg action and animated influence, a three-bone arm target with stretch and wrist limits, an elbow-volume corrective, an animated pocket cage, a resting-hand pin, and a smile/closed-mouth switch. The example remains editable and retains the source SVG and stable geometry.

The verifier deletes and undoes a cage, edits and undoes graph handles, saves/reopens the package, and restores the same controls from recovery. Random-order and subframe evaluation return equivalent results without changing authored data.

All **120 CPU-exported PNGs** in `[0,120)` match independent preview renders byte for byte at the same output resolution and sample times. The latest run took 2,396 ms for the sequence; this includes rendering and PNG writes and is a fixture measurement, not an interactive latency claim.

Frames 0, 30, 60, 90, and 119 pass CPU/GPU tolerance checks. Covered-channel mean absolute differences range from about 0.036 to 0.081 on the 0–255 scale, with a 95th-percentile maximum channel error of 1. The three-bone target reaches the five sampled goals to floating-point precision in this fixture. Separate tests cover limited and unreachable goals. The corrective reaches approximately full influence.

The latest run's paths and metrics are in [report.json](../../output/report.json). The verifier creates new `m4-sequence-<id>` output folders. A separate GPU CLI export verifies `[30,33)`, exactly three absolute frame filenames, 800 × 600 dimensions, opaque output, and completion metadata. The M3 five-second sequence, GPU export comparisons, original SVG fidelity checks, and synthetic 50-bone workload also continue to pass. Those earlier benchmarks do not establish performance for large scenes with M4 controllers.

## Native application evidence

The local development-signed macOS bundle launches independently of Cargo. Native screenshots were inspected for Actions, Correctives, Mesh/pins, IK targets, Switches, and Graph curves. They show the saved controller values, overlays, timeline, and deformed courier. Window fade-in is allowed to finish before smoke captures. The application signature and property list are validated separately.

Representative captures: [Actions](../../output/editor-controls.png), [Correctives](../../output/editor-corrective.png), [Mesh/pins](../../output/editor-mesh.png), [IK](../../output/editor-ik.png), [Switches](../../output/editor-switches.png), and [Graph curves](../../output/editor-graph.png).

Screenshots establish launch and visible layout. Physical drag feel, tablet pressure/tilt, native IME, VoiceOver, trackpad gestures, and input-to-display latency still require manual acceptance. Only the current Apple Silicon Mac has been verified.

## Remaining boundaries and next stage

Actions are sampled captures; independent action timelines, arbitrary retargeting, and general driver graphs remain open. Graph handles edit shared segment easing rather than independent component tangents. Cages and pins deform vector artwork; raster meshes, material coordinates, arbitrary triangulation, and full Smart Warp behavior are not implemented.

Correctives can repair a particular joint but do not guarantee volume preservation. Enabled IK chains must be independent and the constrained solver does not promise a global optimum. Cages use a fixed layer-local rest footprint, and intermediate folds are diagnosed rather than repaired. Weighted/nonlinear gradient coordinates and group-clip deformation retain their earlier limits.

M5 is next: drawing tools, drawing exposures, onion skins, styles, and compositing/mask foundations. Broad Moho parity and production input certification remain longer-term work.
