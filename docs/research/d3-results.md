# D3 fill and topology results

Recorded **30 November 2026** on the current Apple Silicon Mac. Application **0.22.0**, bundle build **23**, document schema **13**, package container **2**. No third-party package version was added.

## Delivered

Points now provides Insert anchor mode, an edge/parameter preview, numeric subdivision, anchor/handle deletion, anchor snapping, Cmd-click secondary selection, endpoint joining/welding, open/close and collapsed-edge/seam repair. Cubics subdivide exactly in rest space. Surviving geometry identities remain stable; shared/reversed edges split together and linked/clip-user locks apply.

Weighted bindings and alternate captures are repaired for the resulting point set. Point animation/correctives block changes until the inspector's explicit cleanup is selected. Cleanup includes affected shot/action point tracks, corrective drivers, empty actions, dependent clips and action-weight tracks. Undo restores those data. Other animation and rigid binding remain. Live Boolean outputs and invalid opening of required closed sources are protected.

Vector region fill creates a preview of an independent polygon fill below an unfilled closed boundary. Closed contour boundaries partition adjacent/overlapping cells; fill rules retain holes. Finish commits once; Cancel/Escape discards it. Whole-shape recoloring and removal of an existing local boundary fill use normal paint commands. Region copies do not remain live-linked to their boundary's geometry/animation/binding.

Raster bucket fill scans four-connected pixels incrementally, with seed RGBA tolerance, live preview and explicit Finish. It samples a frozen selected layer, replaces RGBA and records only changed tiles. Partial scans cannot commit. Pending vector/pixel fills follow tabs in memory, stay outside save/recovery/export, and are retained when a changed/locked target rejects finishing.

See the [workflow and control guide](../ui/fill-topology.md) and [engine/data contract](../architecture/fill-topology.md).

## Verification

- **245 workspace tests pass**, including eight new core tests for exact/shared-edge subdivision, delete/join/weld/repair, holes/islands/open boundaries, adjacent/overlapping fill cells, incremental connected floods, frozen-source tolerance, weighted/alternate binding repair and explicit reversible point-action/corrective/clip cleanup.
- **39 native D3 cases pass** using the actual point/drawing handlers with synthetic input. They cover insertion/selection, exact undo/redo, anchor/handle deletion, Cmd pairing, weld/join, anchor snapping and Shift constraints, open/close/repair, dependency review, linked-copy locks, Boolean protection, vector preview/finish/recolor/holes/open-boundary errors, stale sources, both draft types across tabs, connected bucket isolation, incremental preview/save/export exclusion, no-ops, unfinished scans, locks, inverse transforms, compact forms, persistence and output. See the [D3 input audit](../../output/d3-input-audit.json).
- The bucket compartment fixture changes **55,616 pixels** without crossing its divider or painting the outside. Unit tests separately check channel tolerance, seed-matching replacement and a zero-tolerance no-op.
- **Three CPU-exported frames match committed preview bytes exactly** for a mixed scene with edited vector topology, a region fill and bucket-filled pixels. The **160×120 GPU comparison records mean absolute byte error 0.0140755208** on the 0–255 channel scale, below the declared bound of 2. The full calibrated M8C color/output audit was not repeated.
- Earlier regressions pass: **30 raster-paint**, **19 vector-brush**, **24 layer**, **21 delivery**, **17 media**, **50 form**, **29 drawing**, **20 timeline**, **14 transform** and **13 rigging** cases. Including D3, this is **276 native cases**, plus all **16 workspace routes** and tab/history/draft guards. Forms still cover **184 configurations / 368 rendered frames**. The existing drawing Delete guard explicitly tests no-point selection; D3 separately verifies selected-point removal. Reports: [raster](../../output/d3-raster-audit.json), [brush](../../output/d3-brush-audit.json), [layers](../../output/d3-layers-audit.json), [delivery](../../output/d3-delivery-audit.json), [media](../../output/d3-assets-audit.json), [forms](../../output/d3-forms-audit.json), [drawing](../../output/d3-drawing-audit.json), [timeline](../../output/d3-timeline-audit.json), [transforms](../../output/d3-transform-audit.json), [rigging](../../output/d3-rigging-audit.json), [routes](../../output/d3-workspace-audit.json) and [tabs](../../output/d3-tabs-audit.json).
- Formatting and strict workspace Clippy pass. The rebuilt **0.22.0 / 23** local Mac bundle is ad-hoc signed and verified, with a build identity matching the release executable. See [build verification](../../output/d3-build-verification.json).
- Four native views cover point/edge controls, vector preview, bucket preview and **1040×700** compact editing. Capture runs preserve the practice-source hash. See [capture record](../../output/d3-native-captures.json) and [check summary](../../output/d3-checks.json).

## Limits and remaining acceptance

Topology tools accept at most **32,768 points / 16,384 segments / 4,096 contours**; one repair removes at most **1,024 collapsed edges**. Region copies allow **128 source contours**, **32,768 source points** and **8,192 flattened/intermediate/output vertices**, with **0.05–2 layer-pixel** tolerance. Raster buckets scan at most **65,536 queued pixels per active update** within the existing 2048×2048 canvas bound. D2's raster/project/history budgets still apply.

Weighted interpolation preserves a valid binding inventory, not arbitrary posed-curve equivalence; review Test pose after topology edits. Region copies are independent/unbound polygon geometry and need explicit grouping/rigging with their boundary. Cross-layer live fill networks, arbitrary open-edge/gap solving, smooth/symmetric tangent modes, detailed Moho parity and larger-workload/physical-input/accessibility acceptance remain open. Other feature families remain planned; **D4 editable text is next** in the [feature program](../plan/feature-expansion.md).

Existing user windows, project sources and the learning website are preserved. Repository guides and the original practice scene document this release.

## Practice and native views

Open [Topology Studio](../../output/d3-topology.riglab). Curved boundary demonstrates subdivision and region fill; Hole boundary demonstrates retained holes; Join study has two nearly coincident endpoints; Repair study has a duplicate starting point; Fill compartments demonstrates isolated raster regions. The [guide](../ui/fill-topology.md) provides a complete walkthrough and each control's effect.

![Point and edge tools](../../output/d3-points.png)

![Vector region preview](../../output/d3-vector-fill.png)

[Raster bucket preview](../../output/d3-bucket.png) · [Compact point editing](../../output/d3-points-compact.png)

```sh
./scripts/editor test --workspace --locked
./scripts/editor clippy --workspace --all-targets --locked -- -D warnings
./scripts/editor fmt --all -- --check
./scripts/package-editor
./target/release/rig-lab-editor --audit-topology --audit-raster --audit-brush --audit-layers --audit-delivery --audit-assets --audit-forms --audit-drawing --audit-timeline --audit-rigging --audit-transforms --audit-workspaces --audit-tabs --smoke-test /tmp/d3-native.png --recovery-dir /tmp/d3-recovery
```

Use new owned paths. The combined delivery regression requires installed FFmpeg. `--fill-preview` prepares a read-only synthetic view only with `--smoke-test`, and does not commit a fill or overwrite the practice source.
