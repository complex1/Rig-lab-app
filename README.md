# Moho style animation editor

A free desktop application intended to grow into a complete 2D rigging and animation editor with Moho style workflows. The first platform is macOS; Windows and Linux follow once the engine and project format are stable. The complete project source is hosted at [complex1/Rig-lab-app](https://github.com/complex1/Rig-lab-app).

The recommended implementation language is **Rust**. Start with an editable SVG scene model, a headless animation engine, and a small native editor. Prove rendering and deformation before building the complete interface.

## Project requirements

| Requirement | Direction |
| --- | --- |
| Distribution | Free to use; project source available on GitHub |
| Platforms | macOS first; Windows and Linux later |
| Long term target | Broad Moho feature and workflow parity |
| Initial workflow | Import SVG, rig, pose, animate, save, export |
| Implementation | Rust, subject to the rendering and desktop UI checks |
| Application identity | Original name, icons, sample artwork, and implementation |
| Working model | Local projects and offline editing |

An independent project format will store editable artwork, rigs, animation, and assets. Opening existing `.moho` projects is a separate future compatibility effort.

Current application is **0.34.0** with direct drawing shortcuts, a command finder, focused Properties and a simpler Actions panel. [Keyboard and mouse reference](academy-website/dist/manual/shortcuts.html). See the [W2 workspace guide](docs/ui/stable-layout.md) for docked tabs, saved presets and explicit Fit Canvas; [W2 verification](docs/research/w2-results.md) records the checks. Open the [new learning website](academy-website/dist/index.html) for the landing page, 100 manual pages, 21 guided projects, 19 interactive demonstrations and eight learning levels. Help → Learning Academy opens the copy bundled with the macOS app. See the [academy maintenance guide](academy-website/README.md) and [verification record](docs/research/academy-results.md).

The **0.31.0 W1 persistent animation workspace** remains the current authoring shell. The [refactoring program](docs/refactoring/README.md) contains current Moho evidence, the 61-group feature mapping, compatibility gaps and the implementation checklist. See the [new workspace guide](docs/ui/persistent-workspace.md). Full Moho workflow parity remains pending; feature expansion is deferred while existing workflows are refactored.

Previous feature delivery: **0.30.0 · SC1 3D scene controls**. Use the [3D scene guide](docs/ui/spatial-scenes.md), open [Depth Studio](output/sc1-depth-studio.riglab), and review [verification](docs/research/sc1-results.md). X/Y artwork rotation, solid geometry/OBJ review, camera clipping, depth-tested picking and animated focus extend the existing workflows. The shared CPU prepass resolves at up to a 2048×2048 document canvas. [Further feature expansion follows the UX refactor](docs/plan/feature-expansion.md).

## Research and development plan

Read these in order:

1. [Moho feature research](docs/research/moho-features.md) records the current reference version, capability families, and the feature backlog.
2. [Technology choice](docs/architecture/technology.md) compares Rust and C++ and identifies the checks needed before committing to the UI and renderer.
3. [Engine architecture](docs/architecture/engine.md) defines SVG import, scene ownership, bones, deformation, animation evaluation, and project storage.
4. [Editor workflows](docs/plan/editor-workflows.md) defines the workspace, editing modes, and interaction rules.
5. [Development roadmap](docs/plan/roadmap.md) orders implementation by dependencies and measurable completion criteria.

## Development flow

Research and behavior specification → rendering and UI prototypes → document and editing foundation → SVG rigging → timeline and export → advanced animation → broader feature parity.

The first useful release must let an animator import an original layered SVG character, create and bind bones, animate a short shot, save and reopen it, and export a PNG sequence. Advanced controls, meshes, drawing, sound, and video follow in defined stages.

## Current status

Initial public source research and architecture planning completed on **27 November 2026**. The vendor currently lists **Moho 14.5.1**, dated 16 November 2026, as its installer version. [Official download information](https://moho.lostmarble.com/pages/buy).

The main [native editor](apps/editor/README.md) now has the **UX1 Graphite workspace**: Draw, Rig, Animate, Scene, and Deliver. Shared typography, 43 original outline icons, a labeled tool rail, docked feature panels, a searchable/collapsible hierarchy, and a reorganized timeline replace the earlier collection of floating tools. Open Help → UI components & icons for the live design library.

Read the [design system](docs/ui/design-system.md), [workflow map](docs/ui/workflows.md), and [UX1 results](docs/research/ux1-results.md). Remaining keyboard/accessibility and physical-input work stays in the [UX backlog](docs/ui/ux-backlog.md) alongside the [feature expansion program](docs/plan/feature-expansion.md). The existing M0–M8C rigging, drawing, media, camera, tracking, color/output, undo, storage, recovery, and export behavior remains available through the new hierarchy. The [original M0 prototype](prototypes/rig-lab/README.md) remains separate.

Version **0.13.0 (UX2)** adds [selection and transforms](docs/ui/transforms.md): separate Select/Points tools, Move/Rotate/Scale handles, Local/World axes, custom pivots, numeric fields, snapping, and ordinary scale animation. Open [Transform Studio](output/ux2-transforms/ux2-studio.riglab), select the parcel, and use G/R/S at frame 40. [Workspace preview](output/ux2-move.png) · [UX2 results](docs/research/ux2-results.md). M8 remains in progress; detailed Moho interaction/feature parity and physical desktop acceptance remain open.

Run `./scripts/editor run --release --locked` from this folder, or build the current application with `./scripts/package-editor`. Its bundle is `output/Rig Lab Editor.app`.

The archived **0.13** [Rig Lab learning site](website/dist/index.html) provides an HTML landing page, [54 illustrated tool guides](website/dist/reference/index.html), [seven complete tutorials](website/dist/tutorials/index.html), and [editable practice files](website/dist/downloads/index.html). Read the [delivery record](docs/research/learning-site-results.md) and [site maintenance guide](website/README.md). That earlier site is preserved unchanged as a separate static checkout. Current instructions and examples live in `academy-website/`.

## GitHub Pages

The current [Studio, Manual and Academy](https://complex1.github.io/Rig-lab-app/) is published at the main Pages URL. The [archived 0.13 learning site](https://complex1.github.io/Rig-lab-app/legacy/) is published under `/legacy/`.

Every push to `main` runs [Deploy GitHub Pages](.github/workflows/pages.yml). The workflow validates and publishes the checked-in `academy-website/dist/` and `website/dist/` assets. It does not publish application source or local build output as part of the website. Both sites use relative URLs and work under the repository's `/Rig-lab-app/` prefix.

To prepare the same deployment locally:

```sh
python3 scripts/prepare-pages.py
python3 -m http.server 8768 --bind 127.0.0.1 --directory output/github-pages
```

Rebuild the Academy with `./scripts/build-academy` after changing its content or native documentation, and commit the generated site together with the source. Native evidence generation remains a local macOS task; Pages deploys the validated static artifact without building the desktop application. The root repository includes the archived website's files directly; its existing nested local Git checkout is not needed to clone or deploy this project.

Version **0.14.0 (UX3)** adds [guided rigging](docs/ui/rigging.md): Skeleton → Binding → Test pose, focused binding controls, scoped allowed-bone choices, weight percentages and a temporary FK bend preview that never creates animation keys. Keyed skeleton reset and the drawing panel’s point-edit route are fixed. Open the [Nova two-bone practice project](output/ux3-rigging.riglab) and choose Rig. [Test-pose preview](output/ux3-test-pose.png) · [UX3 results](docs/research/ux3-results.md).

Version **0.15.0 (UX4)** adds [grouped timelines and curve editing](docs/ui/timeline.md): shared channel search, collapsible object groups, marquee/multi-key selection, explicit key insertion, retiming and duplication previews, time zoom/fit, and a channel browser beside value/easing graphs. Open [Timeline Studio](output/ux4-timeline.riglab), choose Animate, then Keyframes or Curves. [Value-curve preview](output/ux4-value-curve.png) · [UX4 results](docs/research/ux4-results.md).

Version **0.16.0 (UX5)** adds [drawing and point editing](docs/ui/drawing.md): tool-specific options, square/circle and centered shapes, persistent pending-path feedback, distinct anchors/handles with guides, point previews and coordinates, and explicit held-cell/blank states. Open [Drawing Studio](output/ux5-drawing.riglab) and select Ribbon, then press A. [Point-editor preview](output/ux5-points.png) · [UX5 results](docs/research/ux5-results.md).

Version **0.17.0 (UX6)** adds [consistent property forms](docs/ui/properties.md) across camera, motion, character controls, audio, tracking and delivery. Shared labeled rows expose units, fit compact docks, and preserve values during inspection. Secondary settings use disclosures with summaries. Open [Property Studio](output/ux6-properties.riglab) to review them. [Camera preview](output/ux6-camera.png) · [UX6 results](docs/research/ux6-results.md).

Version **0.18.0 (UX7)** adds [asset and audio context](docs/ui/assets-audio.md): thumbnail collections, reviewed imports, source summaries, trimmed waveform previews and cue navigation. Open [Media Studio](output/ux7-media.riglab), then Draw → Assets or Animate → Audio. [Asset browser preview](output/ux7-assets.png) · [UX7 results](docs/research/ux7-results.md).

Version **0.19.0 (UX8)** adds [delivery history and output review](docs/ui/delivery.md): frozen job summaries, persistent outcomes, snapshot/source identity and checks against saved output. Direct frame and sequence exports share the history. Open [Delivery Studio](output/ux8-delivery.riglab) in Deliver → Render queue. [UX8 results](docs/research/ux8-results.md).

Version **0.19.1** repairs the [Layers panel](docs/ui/layers.md): drag/drop into and out of groups, row reordering, Cmd/Shift multi-selection, atomic bulk deletion, current-frame eye states and pinned eye/lock controls. Open [Layer Studio](output/layer-panel.riglab). [Repair results](docs/research/layers-results.md).

**Feature expansion is now the priority:** all ten requested areas are tracked in the [complete roadmap](docs/plan/feature-expansion.md), starting with drawing. Version **0.20.0 (D1)** adds [pressure and variable-width vector ink](docs/ui/brushes.md), mouse-compatible tapers, brush presets and a scoped macOS tablet adapter. Open [Brush Studio](output/d1-brushes.riglab). [D1 results](docs/research/d1-brush-results.md). D2 raster painting follows in 0.21.0; hardware/accessibility acceptance remains tracked. M8D scripting is a later foundation in the feature expansion program. Physical audio/input acceptance, broader PSD coverage, production-scene performance, and Moho behavior audits remain open.

Version **0.21.0 (D2)** adds [raster paint and eraser](docs/ui/raster-painting.md): editable pixel layers, pressure width, soft edges, flow, procedural Grain/Canvas textures and Normal/Multiply/Screen stroke blending. Changed tiles have atomic undo/redo; schema-13 projects retain pixels through save/reopen and recovery. Open [Paint Studio](output/d2-paint.riglab). [D2 results](docs/research/d2-raster-results.md). D3 fill/topology follows in 0.22.0.

Version **0.22.0 (D3)** adds [fill and topology tools](docs/ui/fill-topology.md): independent vector region fills, incremental raster buckets, exact cubic subdivision, point deletion, anchor snapping, endpoint joining/welding and contour repair. Shared geometry and weighted bindings are repaired; removal of point animation/correctives requires an explicit inspector choice and is undoable. Open [Topology Studio](output/d3-topology.riglab). [D3 results](docs/research/d3-results.md). Editable text follows in 0.23.0.

Version **0.23.0 (D4)** adds [editable text](docs/ui/editable-text.md): Unicode shaping and font fallback, font/size/weight/italic controls, wrapping, alignment and spacing, cancellable text previews and explicit conversion to outlines. Schema 14 retains the text source and portable glyph outlines without embedding local fonts. Open [Type Studio](output/d4-text.riglab). [D4 results](docs/research/d4-text-results.md). F1 frame-by-frame is now implemented in 0.24.0; R1 raster deformation is implemented in 0.25.0.
