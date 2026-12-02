# F1 frame-by-frame results

Recorded **30 November 2026** on the current Apple Silicon Mac. Application **0.24.0**, bundle build **25**, document schema **14**, package container **2**.

## Delivered

The timeline now offers **Keyframes / Curves / Exposures**. The exposure sheet has drawing columns and frame rows, rectangular range selection, column/frame selection, keyboard navigation, copy/paste, drag previews, cancel and atomic timing commits. Cells & timing includes repeat, independent copies, bounded hold/blank, reverse, ones/twos/threes/custom durations, spaced cell generation and insert/delete ripple. Ripple affects selected drawing exposures only; shot bounds, ordinary keys and sound retain their timing.

Draw → Drawing → Exposures connects held-cell information, drawing tools, independent duplication, cell-entry navigation and playback. Switching cells retargets paint layers and clears stale paint destinations on blanks. Pending vector/text/raster/fill edits protect the active destination. Cell reuse is explicit; cross-column copies include text and raster resources independently while preserving scene placement.

Magnetic onions sample distinct neighboring exposed cells and skip repeated holds/blanks. Fixed frame spacing remains available. Past/future colors, alpha and Shift & Trace placements are independent. Numeric and canvas controls pan, rotate, scale and set pivots for ghost views. Escape restores a pending placement. The full canvas dispatch consumes ghost editing before camera authoring, including Animate camera view. Ghosts and the clipboard follow tabs in memory, remain outside saves and exports, and ghosts disappear during playback.

[Workflow/control guide](../ui/frame-by-frame.md) · [Data/display contract](../architecture/frame-by-frame.md).

## Verification

- **264 workspace tests pass**, including nine F1 additions: six scene-core cases for bounded ranges, copy/ownership/locks/capacity, overlapping moves with identity preservation, reverse/ripple timing, cell generation/history and distinct magnetic samples; one project-io case for independent text/raster cells through save/recovery; two editor render cases for vector/raster ghost transforms and rest/evaluated onion sampling.
- **35 native F1 cases pass** using synthetic pointer/keyboard events and the actual sheet/drawing/canvas handlers. Coverage includes grid/Shift/header/gutter selection, focused shortcuts, bounded paste/blank, exact undo/redo, reuse vs independent/cross-column text/raster copies, occupied destinations, repeat, generation, reverse, twos/ripple, insert/delete, locks, pending vector/text guards, paint retargeting, drag preview/release/Escape, magnetic samples, ghost move/rotate/scale/pivot/cancel, camera protection, tab isolation and save/output exclusion. [F1 audit](../../output/f1-input-audit.json).
- **20 CPU-exported frames match preview bytes exactly**, with five distinct held drawings. The 200×125 CPU/GPU comparison for a painted/text/vector cell records mean absolute byte error **0.00531** on the 0–255 scale, below the declared bound of 2. The full calibrated M8C output audit was not repeated.
- Earlier regressions are rerun from the packaged executable: **31 text**, **39 topology**, **30 raster**, **19 brush**, **24 layers**, **21 delivery**, **17 media**, **50 forms**, **29 drawing**, **20 timeline**, **14 transforms**, **13 rigging**. Including F1 this is **342 native cases**, plus **16 workspace routes** and general tab guards. Forms retain 184 configurations / 368 rendered frames. Reports: [text](../../output/f1-text-audit.json), [topology](../../output/f1-topology-audit.json), [raster](../../output/f1-raster-audit.json), [brush](../../output/f1-brush-audit.json), [layers](../../output/f1-layers-audit.json), [delivery](../../output/f1-delivery-audit.json), [media](../../output/f1-assets-audit.json), [forms](../../output/f1-forms-audit.json), [drawing](../../output/f1-drawing-audit.json), [timeline](../../output/f1-timeline-audit.json), [transforms](../../output/f1-transform-audit.json), [rigging](../../output/f1-rigging-audit.json), [routes](../../output/f1-workspace-audit.json), [tabs](../../output/f1-tabs-audit.json).
- Formatting and strict workspace Clippy pass. The local Mac bundle is ad-hoc signed and verified; its executable identity matches the release executable. No dependencies were added; existing text/font notices remain packaged. [Build verification](../../output/f1-build-verification.json).
- Four packaged captures cover the exposure sheet, Shift & Trace, 1040×700 layout and drawing tools with ghosts. Each capture preserves the practice-file hash. [Capture record](../../output/f1-native-captures.json) · [Check summary](../../output/f1-checks.json).

## Scope and acceptance

The clipboard is project-local and references live source artwork; it is not an OS or cross-project artwork clipboard. Editing a reused cell changes all its exposures. Independent paste and cross-column paste clone cells. Ripple shifts exposure timing only, and can move entries beyond Out; extend the shot explicitly when needed. New/copy generation is capped at 256 independent cells per command. The [contract](../architecture/frame-by-frame.md) lists all numeric bounds.

Magnetic means distinct neighboring cell-entry selection. It does not solve spatial image alignment. Shift & Trace is manual, view-only placement. Physical pointer/keyboard/tablet acceptance, accessibility and larger production-load measurements remain open. Synthetic native events and local CPU/GPU checks establish the paths exercised here; they do not claim physical device acceptance or complete Moho parity.

**R1 raster deformation is next** in the [feature program](../plan/feature-expansion.md). Existing projects and prior practice fixtures remain unchanged.

## Practice and native views

Open [Timing Studio](../../output/f1-timing.riglab). The Ball column has five bounce drawings at four-frame holds and a blank at frame 20. Contact contains a painted accent and editable text at frame 16. Select frames 0–19 and Repeat to extend the bounce, or duplicate a cell and redraw it. The [guide](../ui/frame-by-frame.md) explains the complete process.

![Exposure sheet](../../output/f1-exposure-sheet.png)

![Shift & Trace](../../output/f1-shift-trace.png)

[Compact layout](../../output/f1-compact.png) · [Drawing workflow](../../output/f1-drawing.png)

```sh
./scripts/editor test --workspace --locked
./scripts/editor clippy --workspace --all-targets --locked -- -D warnings
./scripts/editor fmt --all -- --check
./scripts/package-editor
./target/release/rig-lab-editor --audit-fbf --audit-text --audit-topology --audit-raster --audit-brush --audit-layers --audit-delivery --audit-assets --audit-forms --audit-drawing --audit-timeline --audit-rigging --audit-transforms --audit-workspaces --audit-tabs --smoke-test /tmp/f1-native.png --recovery-dir /tmp/f1-recovery
```

Use new owned paths; audits refuse to overwrite their fixtures. Delivery regression requires installed FFmpeg. `--exposure-sheet` opens the normal sheet; `--trace-preview` prepares a view-only capture and requires `--smoke-test`.
