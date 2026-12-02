# SVG rigging prototype results

The Rust prototype runs as a native macOS application and renders editable SVG artwork through both Vello CPU and Vello GPU. The GPU canvas shares the device and queue used by egui, and the same evaluated display list renders offscreen for export. This supports continuing with Rust while keeping renderer coverage and character-deformation quality as explicit engineering work.

Date: **27 November 2026**. Source and reproduction commands are in the [prototype guide](../../prototypes/rig-lab/README.md).

## Verified environment

| Component | Tested configuration |
| --- | --- |
| Computer | Apple M1 Pro MacBook Pro, 16 GB memory |
| OS | macOS 27.2.1, build 26B131 |
| Xcode | 26.5 |
| Project Rust | 1.95.0, installed separately from the system toolchain |
| UI | egui and eframe 0.37.0 |
| GPU API | wgpu 30.0.2, Metal backend |
| Renderers | Vello CPU 0.4.0 and Vello GPU 0.4.0 |
| SVG | usvg and resvg 0.50.0; resvg bitmap rendering enabled |
| Dependency record | Prototype Cargo.lock |

The system compiler remains unchanged. The native viewport was captured at 2640 × 1760 physical pixels from a 1320 × 880 logical window. The local `.app` bundle was also launched through macOS Launch Services for viewport capture.

## Implemented experiments

| Experiment | Observed result |
| --- | --- |
| Editable import | Normalized curves, paints, clips, and scene nodes are independently editable |
| Source identity | Original SVG XML, source IDs, labels, and anonymous-parent indices are retained |
| Bone solving | Two-bone FK and analytic IK; both bend directions; unreachable-target handling |
| Weighted deformation | Reevaluate weights on samples of the original curves, preserving authored geometry |
| Renderer integration | GPU offscreen texture is composited by egui using one device and queue |
| CPU and GPU agreement | Both consume the same display list and pass the fixture comparison limits |
| Storage | Exact geometry, rig, and animation round trip through prototype JSON |
| Native shell | Window, resizing layout, HiDPI viewport, text field, inspectors, layers, keyframe strip |
| Export | PNG from the selected renderer, without editor overlays |

The original courier contains 30 vector shapes, 285 authored control points, and a two-bone arm. The capability fixture exercises gradients, a clipping path, isolated group opacity, an even-odd hole, nested affine transforms, stroke joins and caps, dashes, and an embedded PNG.

## Fidelity results

Both fixtures pass the declared limits against resvg: covered-channel mean absolute error at most 3 on a 0–255 scale and 95th-percentile maximum channel error at most 8. CPU-versus-GPU covered-channel mean errors are below 0.033 on these fixtures, with a 95th-percentile maximum channel error of 1.

Some rasterizer differences remain at antialiased edges and strokes. Passing these two fixtures does not establish general SVG compliance, mask support, arbitrary color-profile fidelity, or exact equivalence to Moho rendering. The machine-readable measurements and generated comparison images are in [report.json](../../prototypes/rig-lab/output/report.json).

## Timing measurements

The verifier measures a warm 1920 × 1080 render of the courier across 36 samples after five warmup frames. The exact latest p50 and p95 values are in [the benchmark record](../../prototypes/rig-lab/output/report.json).

Evaluation is measured separately from CPU rasterization and from GPU encoding, submission, and synchronization. CPU measurements include render-context allocation; GPU measurements wait for completion and exclude image readback. These are different pipeline costs, not isolated rasterizer microbenchmarks or input-to-display latency measurements.

The small scene does not establish the roadmap's 100-shape, 50-bone, 10,000-point budget. It also does not establish a general GPU speed advantage. Retain the CPU baseline and profile larger scenes before making the production backend final.

## Verification completed

- Seven automated checks pass: setup-pose identity and bounded weights; IK reach for both bends; finite unreachable and coincident targets; closed curve sampling; retained source hierarchy and editability; explicit rejection of unsupported inputs; exact JSON round trip.
- Clippy passes for all targets with warnings denied, and source formatting passes.
- Optimized build, headless rendering, both reference comparisons, and native viewport capture succeed.
- A local development `.app` bundle is packaged and signed, and its native viewport has been inspected for layout and contrast.

The first storage regression exposed small float parsing differences; enabling exact float round trips fixed them. The first image comparison exposed a disabled bitmap feature in the reference renderer; the reference configuration now includes raster images. Native capture also exposed a light-theme inheritance problem and inspector overflow; explicit dark styling and a scrolling inspector corrected the observed layout.

## Remaining M0 checks

| Check | Status |
| --- | --- |
| Native IME composition in the text field | Requires physical interaction |
| Tablet pressure and tilt availability | Requires tablet and event integration assessment |
| VoiceOver navigation and descriptions | Requires an accessibility pass |
| Trackpad and keyboard editing feel | Controls implemented; physical workflow pass remains |
| Input-to-display latency | Not measured |
| Intel Macs and earlier macOS versions | Not tested |

The native launch and screenshot check verifies integration and visible output. It does not certify the physical input workflows above. M0 therefore has a working technical prototype, with these desktop acceptance items still open.

## Engine findings and next work

Linear blend skinning produces a useful moderate bend but visibly folds some outlines in the deep-bend fixture. This is a deformation-quality issue, not a rasterizer issue. Keep the deep-bend image as a regression fixture and implement manual influence control and corrective geometry before promising production joint quality.

Vello GPU 0.4.0's mask-layer path remains unsupported. The importer explicitly rejects masks for now. Keep the renderer boundary and evaluate a mask implementation or an alternative backend before the compositing milestone requires them.

Move next into M1's authored scene contracts: stable point and segment IDs, shapes separate from curve geometry, general editing commands, dependency-aware undo, and the versioned project package. General bone creation and binding tools then enter M2. Do not treat the prototype's fixed arm or snapshot history as those completed systems.
