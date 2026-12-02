# UX5 drawing and point editor results

Recorded **29 November 2026** on the current Apple Silicon Mac. Application **0.16.0**, document schema **12**, project container **2**. No runtime dependency was added.

## Delivered

The [drawing workflow](../ui/drawing.md) now groups tool, destination, appearance and pending actions. Pencil/Pen expose open/closed and smoothing controls; Rectangle/Ellipse expose square/circle and centered creation. Shift/Alt offer temporary constraints. Local destination coordinates drive both previews and creation inside transformed groups.

Pending paths retain their captured destination, starting frame/transform and brush paints. They survive workspace and project-tab changes, with visible Resume/Discard actions. Failed finishes keep the path. Blank/hidden/locked/collapsed destinations are rejected before a gesture; changing a pending path's destination transform rejects finishing until it is restored. Escape cancels while retaining the tool, Backspace removes a Pen draft point, and drawing keys do not remove a selected layer. Closing a project with pending geometry returns to that path. Only completed artwork enters project saves, recovery and exports.

The point editor uses square anchors, circular handles, contrasting attachment guides, selected/hover rings and point-kind labels. It adds local numeric coordinates, handle visibility, attached-handle following, canvas-axis constraints and relative grid snapping. Pointer moves preview the complete geometry without editing the source document; release produces one validated command. Escape, return-to-start and navigation cancel cleanly. Inherited locks, locked shared-geometry users and inactive drawing cells are respected. Delete in Points preserves the whole layer.

Exposures distinguish current/held CELL and BLANK states, display the hold interval, highlight the active entry and explain reused cells. Draw in held cell returns to drawing; Duplicate held cell makes independent geometry. Pending paths must be finished/cancelled before changing cells or exposures.

## Verification

- **212 workspace tests pass**, including new tests for stable off-grid pickup, shape constraints, singular transforms and handle-to-anchor relationships.
- Strict Clippy across all workspace targets with `-D warnings` and formatting checks pass.
- **29 native drawing cases pass**, using actual editor handlers and synthetic egui pointer/keyboard events. These cover Pen finish/close/backspace/cancel, invalid/locked finishes, centered circles, pending paths across frame/workspace changes, frozen paints, blank/inactive cells, independent duplication, selection, preview isolation, stable point IDs, attached/independent handle motion, Shift/Snap, Escape/return-to-start, inherited/shared locks, hidden handles, safe Delete, final Pencil endpoints, changed destination transforms and timeline-versus-canvas keyboard focus. See the [drawing audit](../../output/ux5-input-audit.json).
- The existing **20 timeline**, **14 transform** and **13 rigging** cases pass again, together with **16 workspace routes**. See [timeline](../../output/ux5-timeline-audit.json), [transforms](../../output/ux5-transform-audit.json), [rigging](../../output/ux5-rigging-audit.json) and [workspace routing](../../output/ux5-workspace-audit.json).
- The [independent-tab audit](../../output/ux5-tabs-audit.json) also covers retained per-project drafts and the pending-path close guard, alongside histories, checkpointing and source preservation.
- Five native captures cover normal drawing/point/exposure panels and compact drawing/point panels. Each uses a temporary project/recovery context and checks the original practice-package hash. See the [capture record](../../output/ux5-native-captures.json).
- The local macOS application is rebuilt and ad-hoc signed as **0.16.0**. Existing projects and running user windows are preserved.

These checks establish targeted native behavior and visual layout, rather than physical tablet/trackpad feel, VoiceOver/IME completion or production-scene performance. The full M8C calibrated output/export audit was not repeated for this editor change. Smoothing remains neighbor-based; tangent coupling modes, topology editing, pressure-sensitive brushes and raster painting remain future work. Drafts are not persistent sessions and are intentionally absent after restarting the app. The learning website remains unchanged.

## Practice and captures

Open [Drawing Studio](../../output/ux5-drawing.riglab) using File → Open. Select Ribbon and press A to inspect its anchors/handles. Press P for drawing controls. Accent drawings has cells at 0/12, a blank at 24 and a reused cell at 36; compare frames 6, 18 and 30 in Exposures.

| View | Native capture |
| --- | --- |
| Anchor selection, guides and coordinates | [Points](../../output/ux5-points.png) |
| Tool-specific shape controls | [Drawing](../../output/ux5-drawing.png) |
| Held-cell state and active entry | [Exposures](../../output/ux5-exposures.png) |
| Handle selection at 1040×700 | [Compact points](../../output/ux5-compact-points.png) |
| Pen options at 1040×700 | [Compact drawing](../../output/ux5-compact-drawing.png) |

## Reproduce

```sh
./scripts/editor test --workspace --locked
./scripts/editor clippy --workspace --all-targets --locked -- -D warnings
./scripts/editor fmt --all -- --check
./scripts/package-editor
./target/release/rig-lab-editor --audit-drawing --audit-timeline --audit-rigging --audit-transforms --audit-workspaces --audit-tabs --smoke-test /tmp/ux5-native.png --recovery-dir /tmp/ux5-recovery
./target/release/rig-lab-editor --project output/ux5-drawing.riglab --workspace draw --tool points --select-layer Ribbon --point-index 0
```

Use new owned audit paths. The reports use the established smoke prefix, for example `ux5-native.tabs.drawing.json`; the practice project is `ux5-native.drawing.riglab`. The audit refuses to overwrite an existing practice file.

The next UX priority is consistent feature forms: shared property rows, units, summaries and progressive disclosure in the remaining panels. M8D scripting and broader parity work remain queued behind usability improvements.
