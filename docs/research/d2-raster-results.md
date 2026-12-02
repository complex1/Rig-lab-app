# D2 raster painting results

Recorded **30 November 2026** on the current Apple Silicon Mac. Application **0.21.0**, bundle build **22**, document schema **13**, package container **2**.

## Delivered

Draw → Drawing → Draw now includes **Raster paint** and **Raster eraser**, with explicit paint-layer selection and creation. Painting provides diameter, pressure width, minimum width, hardness, flow, spacing, RGBA color, procedural Grain/Canvas textures, Normal/Multiply/Screen stroke blending and starter presets. Pixel creation/clearing and source painting require Setup. New layers follow the selected group/artwork parent or active exposure cell. Existing layer transforms animate the finished pixels.

A pending stroke previews actual paint or erased alpha without mutating authored data. Release/Finish commits one tile patch; Escape, Delete/Backspace or touch cancellation discards it. Brush settings, pressure policy, pixels and destination placement are captured at start. Failed finishing retains the draft; restoring the target allows retrying. Drafts follow project tabs in memory and stay out of save, recovery and export. Empty strokes do not dirty history.

Pixels use sparse **64×64 RGBA8 tiles**, shared immutably until edited. History records changed tiles; duplicate layers edit independently. Dirty rectangles/keys bound stroke edits, while the current renderer assembles one image per canvas to avoid tile filtering seams. Save/recovery packages deduplicate and checksum raw tile blobs with strict inventories. Schema-1–12 projects migrate without rewriting source files or altering existing artwork identities. A frozen schema-12 vector-brush fixture joins the existing migration coverage. See the [data/evaluation contract](../architecture/raster-painting.md).

## Verification

- **237 workspace tests pass**, including nine new tests for sparse pressure strokes/copy-on-write, alpha blending/erasing/textures, invalid-input/work bounds, atomic tile history and stale/locked targets, aggregate canvas capacity, raster history trimming, package deduplication/recovery/checksums, malformed inventories and frozen schema-12 migration.
- **30 native raster cases pass**, exercising the actual drawing handler with synthetic pointer/pressure events. They cover pressure width, mouse fallback, dots, exact tile undo/redo, live erasure, save/export exclusion, captured settings, Escape/touch cancellation, locked targets, Setup policy, retained failed drafts, no-ops, sample feedback, tabs, compact forms, inverse-transform painting, alpha picking, layer creation/parenting, independent duplication/clear, existing quad deformation, group masks, held cells, package round-trip and rendering. See the [raster input audit](../../output/d2-input-audit.json).
- **Three animated CPU-exported frames match committed CPU preview bytes exactly**. The exported sequence contains distinct frames as the paint layer moves. The small **160×120 GPU comparison has mean absolute byte error 0** against CPU. This verifies the existing image pipeline with painted pixels; the full calibrated M8C color/output audit was not repeated.
- Existing regressions pass: **19 vector-brush**, **24 layer**, **21 delivery**, **17 media**, **50 form**, **29 vector-drawing**, **20 timeline**, **14 transform** and **13 rigging** cases. Together with raster, this is **237 native cases**, plus all **16 workspace routes** and tab/history/draft guards. Forms cover **184 configurations / 368 rendered frames**. Reports: [brush](../../output/d2-brush-audit.json), [layers](../../output/d2-layers-audit.json), [delivery](../../output/d2-delivery-audit.json), [media](../../output/d2-assets-audit.json), [forms](../../output/d2-forms-audit.json), [drawing](../../output/d2-drawing-audit.json), [timeline](../../output/d2-timeline-audit.json), [transforms](../../output/d2-transform-audit.json), [rigging](../../output/d2-rigging-audit.json), [routes](../../output/d2-workspace-audit.json) and [tabs](../../output/d2-tabs-audit.json).
- Formatting and strict workspace Clippy pass. The rebuilt **0.21.0 / 22** local Mac bundle is ad-hoc signed and verified; its build identity matches the release executable. No third-party package version was added; the existing serde dependency enables shared-allocation serialization.
- Four native captures cover ordinary paint controls, pending paint, pending erasure and the **1040×700** compact window. Layer-size details sit below brush settings; lower controls remain within the scrolling inspector. Capture runs preserve the practice-source hash. See the [capture record](../../output/d2-native-captures.json), [build verification](../../output/d2-build-verification.json) and [check summary](../../output/d2-checks.json).

## Limits and remaining acceptance

Raster layers are at most **2048×2048**, with **64 MiB aggregate full-canvas capacity** and **64 paint layers**. Strokes allow **1024 input samples**, **8192 dabs** and **16,777,216 pixel visits**, with explicit limit feedback. Raster history counts tile payload in forward/inverse edits and structural/bake snapshots, trimming older entries above **128 MiB** within the existing entry limit. Existing package/resource limits still apply. These are bounded initial-engine guarantees, not a large-production-scene benchmark.

Physical tablet/driver pressure, latency and accessibility acceptance remain open. Grain/Canvas are procedural coverage textures; custom bitmap brush tips, imported-image conversion, raster resizing, incremental GPU tile uploads, high-bit-depth source painting and freeform raster mesh deformation are not included. The current renderer rebuilds/uploads full raster images. Flow accumulates per dab; stroke blending uses the existing 8-bit sRGB working boundary. Broader feature families remain in the [feature program](../plan/feature-expansion.md); **D3 fill/topology is next**.

Existing user windows, project sources and the learning website are preserved. The illustrated repository guides and practice project document this release.

## Practice and native views

Open [Paint Studio](../../output/d2-paint.riglab), choose **Draw → Drawing → Draw → Raster paint**, and select Paint study. Paint in an empty area, switch to Raster eraser, and undo/redo. Duplicate the layer and clear the copy to compare independent edits. [The workflow guide](../ui/raster-painting.md) explains each control and file limit.

![Raster painting controls and original texture studies](../../output/d2-paint.png)

![Live eraser preview before commit](../../output/d2-eraser-preview.png)

[Pending paint](../../output/d2-paint-preview.png) · [Compact editor](../../output/d2-paint-compact.png)

```sh
./scripts/editor test --workspace --locked
./scripts/editor clippy --workspace --all-targets --locked -- -D warnings
./scripts/editor fmt --all -- --check
./scripts/package-editor
./target/release/rig-lab-editor --audit-raster --audit-brush --audit-layers --audit-delivery --audit-assets --audit-forms --audit-drawing --audit-timeline --audit-rigging --audit-transforms --audit-workspaces --audit-tabs --smoke-test /tmp/d2-native.png --recovery-dir /tmp/d2-recovery
```

Use new owned output/recovery paths; audits refuse to overwrite existing fixtures. The combined delivery regression requires installed FFmpeg. `--raster-draft` prepares a synthetic read-only preview only with `--smoke-test`; it does not save painted pixels.
