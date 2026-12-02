# Rig Lab technical prototype

Rig Lab is the first runnable Rust prototype for the animation editor. It proves editable SVG ingestion, two-bone vector deformation, shared Metal rendering with the desktop UI, and offscreen PNG output. Application source remains private, and the Cargo package cannot be published.

## Run the application

From the repository root:

```sh
./scripts/rig-lab run --release --locked
```

The launcher uses the isolated Rust 1.95.0 toolchain installed for this project when available. It does not change the system Rust installation. On another Mac, install Rust 1.95.0 with rustup and run Cargo from this directory so that `rust-toolchain.toml` is honored.

To build the local Apple Silicon application bundle:

```sh
./scripts/package-rig-lab
open "prototypes/rig-lab/output/Rig Lab.app"
```

The bundle is signed locally for development. It is not a notarized distribution release. Only the current Apple Silicon Mac has been verified; minimum macOS versions and Intel builds remain to be established.

## Try the prototype

1. Start with the original courier character. Drag the circle at the hand to move the two-bone IK target, or use Shoulder and Elbow in the inspector.
2. Press Space to play the seeded three-second motion. Drag the timeline to scrub. Press K or Set key to record a changed pose. Pose changes do not insert keys automatically.
3. Switch to Setup. Select Sleeve in the layer list and drag its visible control points. The rig's origin, bone lengths, and blending region are editable in the inspector.
4. Toggle binding weights or switch the display between CPU and GPU. Use the trackpad to pan, pinch to zoom, and F to fit the artwork.
5. Save a `.riglab.json` project, reopen it through Open SVG, and export a PNG of the current pose. The Open SVG chooser accepts both SVG and prototype JSON projects.

Cmd+O opens a file, Cmd+S saves, Cmd+Z undoes, and Cmd+Shift+Z redoes. Escape cancels a canvas drag. Text-field keyboard input takes precedence over pose and playback shortcuts. Physical input and accessibility behavior still require the manual checks listed in the results.

## Verify rendering and storage

```sh
./scripts/rig-lab test --locked
./scripts/rig-lab clippy --locked --all-targets -- -D warnings
./scripts/rig-lab run --release --locked -- --verify prototypes/rig-lab/output
./scripts/rig-lab run --release --locked -- --smoke-test prototypes/rig-lab/output/editor.png
```

The verifier creates reference, CPU, and GPU images; rest, right-angle, and deep-bend images; a saved sample project; and `report.json` with fidelity statistics and timing measurements. The native smoke test captures only the application's viewport and exits.

Fidelity is checked against resvg with bitmap rendering enabled. The acceptance threshold is a mean absolute error of at most 3 per covered 8-bit channel and a 95th-percentile maximum channel error of at most 8. This allows antialiasing differences; it is not a claim of identical pixels.

## Source organization

| File | Responsibility |
| --- | --- |
| `src/model.rs` | Editable document, curve commands, two-bone rig, IK, weights, pose sampling, validation |
| `src/import.rs` | SVG preflight, source hierarchy and original XML, normalization, paint and clip conversion |
| `src/render.rs` | Evaluated display list, matching CPU and GPU adapters, GPU texture sharing, PNG output |
| `src/ui.rs` | Native editor, source point editing, pose controls, timeline, history, file dialogs |
| `src/verify.rs` | Reference comparisons, invariants, benchmarks, native viewport capture |
| `fixtures/` | Original character and renderer capability fixtures |

## Prototype boundaries

The arm has exactly two bones and a horizontal setup pose. This is a deformation and integration experiment, not the general skeleton-authoring system. Curve samples are spaced by a fixed document-space limit, and point identities are currently indices within stable scene nodes. Shared curve networks, explicit per-point IDs, arbitrary bone hierarchies, constraints, and editable weight painting belong to the foundation stages.

Supported imports include paths, basic shapes, gradients, ordinary strokes, group opacity, a single-path clip subset, and embedded PNG images. Masks, filters, text, patterns, external assets, and complex clips are rejected. CSS and SVG interoperability have only the fixture coverage recorded in the results. The original XML and complete source-parent indices are retained; the normalized editor hierarchy can differ from the original hierarchy.

Deep bends visibly expose the limits of linear blend skinning, including folding and self-intersections in some outlines. Corrective shapes are still required. Paint coordinates are not deformed independently by bones, clipped regions stay in their imported coordinates, and skinned nonuniform strokes are approximated.

Project JSON is a prototype format. It has exact floating-point round trips and atomic replacement on save, but does not yet implement the production asset package, migrations, crash recovery, or a complete command history. Export currently writes one PNG frame; sequence and movie export follow the roadmap.

See the [M0 results](../../docs/research/prototype-results.md) and [development roadmap](../../docs/plan/roadmap.md) before promoting these modules into the main engine.
