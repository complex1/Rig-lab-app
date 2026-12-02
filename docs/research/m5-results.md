# Drawing and compositing workflow results

M5 adds native vector drawing, held drawing exposures, onion skins, reusable styles, alpha masks, and group blend modes. The app is version 0.6.0, document schema is 6, and the package container remains version 2. Source remains private; no dependencies were added.

Date: **27 November 2026**. Verified on the current Apple M1 Pro with Metal, Rust 1.95.0, eframe/egui 0.37, wgpu 30.0.2, and pinned Vello CPU/GPU 0.4. The [drawing/compositing contract](../architecture/drawing-compositing.md) describes exact semantics and bounds. The [editor guide](../../apps/editor/README.md) covers authoring.

## Delivered workflow

| Area | Behavior |
| --- | --- |
| Drawing | Pencil drags, clicked Pen paths, rectangles, ellipses, closure, optional cubic smoothing, fill/stroke controls |
| Editable geometry | Native paths use the established persistent anchors, handles, contours, and segments |
| Drawing cells | Create, independently duplicate, or reuse groups of artwork |
| Exposures | Stable entry IDs, held drawings, explicit blanks, exact retiming, collision rejection, deletion, seeking |
| Onion skins | Red previous and blue future samples, neighbor count/spacing, editor-only composition, suppression during playback |
| Styles | Named fill/stroke resources, shared links, global update, detach with retained appearance, locked-art protection |
| Masks | Direct-child alpha source, normal/inverted coverage, animated source properties, source excluded from painted content |
| Blending | Normal, Multiply, Screen, and Overlay for isolated effect groups |
| Integration | Drawing and style history, dependency cleanup, copies, picking, schema migration, normal saves/recovery, matching export |

## Automated evidence

All **100 workspace tests** pass, including the earlier M0–M4 suite. Formatting and strict Clippy checks pass.

New core tests check editable drawing identities and geometry cleanup on undo, exposure holds and subframes, blank behavior, retiming collision rollback, cell deletion/undo, style resolution and animated overrides, detachment, locked style users, mask ancestry and deletion, effect-group duplication, drawing-layer duplication with remapped exposure/cell IDs, conflicting switch ownership, and nonfinite drawing rejection.

Renderer tests check partial-alpha masks, cleared regions outside a mask, inverse coverage, group-opacity multiplication, multiply blending, masked picking, source exclusion, and separation of onion views from export. Storage tests cover the frozen schema-5 fixture, retained M4 controls, and complete drawing/style/mask/exposure package and recovery round trips. Frozen schema-1/2/3/4 fixtures continue to pass.

## Saved example and export

The [M5 example](../../output/m5-drawing.riglab) retains the M4 courier rig and adds four independently editable paper-plane cells, ten held/blank exposure entries across the five-second shot, a reusable ink style linked to four drawings, an animated partial-alpha mask study, and a multiply-blend study. These examples use original native artwork. The source SVG remains packaged.

The verifier duplicates a held cell and undoes it, updates a shared style and undoes it, saves/reopens the exact document, and recovers the same artwork from a checkpoint. Random-order and equivalent rational subframe samples retain the same result. Evaluation, onion sampling, and export leave authored data unchanged.

All **120 CPU-exported PNGs** in `[0,120)` match independent preview renders byte for byte at the same output resolution and sample times. Three GPU-exported frames also match independent GPU preview readbacks byte for byte. Onion skins are absent from both export paths.

Six representative frames pass CPU/GPU tolerance comparisons, including held cells, blank exposures, and animated mask placement. The verifier also compares all four blend modes with both normal and inverted mask coverage, for eight compositing cases. These checks establish backend agreement for the fixture, not universal SVG or Moho parity.

The current [report.json](../../output/report.json) records exact paths, timings, frame counts, and comparison metrics. The verifier creates new `m5-sequence-<id>` and `m5-gpu-sequence-<id>` folders. M3/M4 sequence checks, original SVG fidelity fixtures, and the earlier synthetic 50-bone workload remain included. Those benchmarks do not measure a large drawing/effects production workload or physical input latency.

## Native application evidence

The development-signed macOS bundle launches independently of Cargo. Draw, Exposures, Styles, and Compositing panels are captured and visually inspected. The drawing workspace opens on Layers with rig overlays hidden, while the existing Controls workspace remains available. The onion view shows independently sampled neighboring drawings. The signature and property list are validated separately.

Representative views: [drawing tools](../../output/editor-drawing.png), [exposures and onion skins](../../output/editor-exposures.png), [styles](../../output/editor-styles.png), and [compositing](../../output/editor-compositing.png).

Screenshots verify launch and visible layout. Physical drawing feel, tablet pressure/tilt, native IME, VoiceOver, trackpad gestures, and input-to-display latency remain manual acceptance tasks. Only the current Apple Silicon Mac has been verified.

## Current boundaries

Drawing uses uniform-width vector strokes and basic neighboring-point smoothing. Variable-width tablet ink, raster painting, shared-edge fill construction, topology editing of existing paths, and editable text remain open. Exposure editing uses a dedicated table rather than a complete X-sheet workspace.

Styles resolve fill and stroke resources; independent style-property animation and stroke-width channels are not implemented. Existing fill-color tracks can override solid style fills. Alpha masks are authored inside Rig Lab; SVG mask import, luminance masks, blur/shadow/filter effects, and a general effects graph remain open. Onion views sample the chosen drawing layer independently of arbitrary parent effects.

M6 is next: production media workflows, including audio/lip sync, layered artwork, project tabs, asset libraries, video encoding, and batch foundations. Broad Moho parity and production input certification remain longer-term work.
