# Layers panel repair results

Recorded **30 November 2026** on the current Apple Silicon Mac. Application **0.19.1**, build **20**, document schema **12**, package container **2**. No runtime dependency was added.

## Fixed

The original panel had no drag/drop or selection-set implementation. Its eye used setup visibility even when an animated visibility key controlled the current frame. Row indentation and layout scopes could push controls outside the panel or create excessive spacing. Selection and structural actions now use separate, stable row hit areas, and eye/lock controls stay pinned inside the panel. Selection revealing scrolls only when the active row is outside the viewport.

[The Layers workflow](../ui/layers.md) adds Cmd-click toggles, Shift ranges, filtered Cmd+A, per-tab selection sets, drag/drop before/after rows or into groups, and a pinned root drop target. Multi-layer moves preserve document order and setup world placement through the existing reparent command. Delete/Backspace is routed to the focused layer list in both editing modes. Trash, up/down, duplicate and context actions use the same selection. Parent-plus-child selections are reduced to their top-level branches; moves, duplicates and deletes remain single undo entries.

Eyes and the Visible property use the current authored visibility value. Switch/exposure suppression remains separate, so hiding through a drawing controller does not trap the eye toggle. Parent/control suppression dims the row and has explanatory hover feedback. Existing Auto-key/key-insertion rules and lock/validation rules remain authoritative. Invalid moves and failed bulk edits leave the document unchanged. Property and canvas transform fields continue to edit the active layer; multi-layer canvas transforms remain future work.

## Verification

- **224 workspace tests pass**. Three new structural-plan tests cover ordered block moves, no-op moves, exact undo/redo, placement across transformed parents, cycle/lock rejection and parent/child deletion without partial mutation.
- **24 native input cases pass** using the real layer-panel UI and synthetic pointer/keyboard events. They exercise row selection; hide/show and icon state in Setup and Animate; Auto-key-off feedback and existing keys; switch-suppressed visibility; deep eye/lock hit areas; group disclosure; Cmd toggles; Shift range; filtered Cmd+A; drag into/out of groups and between rows; multi-drag ordering/atomicity; up/down boundary no-ops; bulk duplicate and exact redo; parent/child delete; cycle and locked-target rejection; the trash button; keyboard multi-delete in Animate; typing-field protection; per-tab selection and source/resource preservation. See the [layer input audit](../../output/layer-panel-input-audit.json).
- Existing **21 delivery**, **17 media**, **50 forms**, **29 drawing**, **20 timeline**, **14 transform** and **13 rigging** cases pass. Forms still cover **184 configurations / 368 rendered frames**. All **16 workspace routes** and tab/history/draft guards pass. See [delivery](../../output/layer-panel-delivery-audit.json), [media](../../output/layer-panel-assets-audit.json), [forms](../../output/layer-panel-forms-audit.json), [drawing](../../output/layer-panel-drawing-audit.json), [timeline](../../output/layer-panel-timeline-audit.json), [transforms](../../output/layer-panel-transform-audit.json), [rigging](../../output/layer-panel-rigging-audit.json), [routes](../../output/layer-panel-workspace-audit.json) and [tabs](../../output/layer-panel-tabs-audit.json).
- Formatting and strict workspace Clippy with `--all-targets -- -D warnings` pass. The local Mac bundle is rebuilt and ad-hoc signed as **0.19.1**, build **20**; its build identity matches the release executable.
- Two current-build native captures cover an ordinary layer selection and deep nesting at 1040×700. Each run uses owned recovery paths and verifies the practice-source hash. See the [capture record](../../output/layer-panel-native-captures.json) and [check summary](../../output/layer-panel-checks.json).

These are automated interactions and native visual review. Physical trackpad/tablet behavior, accessibility traversal and large-scene drag latency remain separate acceptance work. Reparenting preserves setup placement; animation retains local channels rather than baking world-space motion. The full calibrated M8C export audit was not repeated. Existing user windows, practice sources and the learning website are preserved.

## Practice and views

Open [Layer Studio](../../output/layer-panel.riglab). Cmd-click Ribbon and Orbit inside Character; drag them into Props, drop them back to the document root and undo. Try hiding/showing Ribbon at an animated frame, deleting both selected shapes, and undoing. Details contains eight nested groups for testing narrow row controls.

| View | Native capture |
| --- | --- |
| Selection, fixed eye/lock targets and root drop zone | [Layers](../../output/layer-panel-layers.png) |
| Deep hierarchy at 1040×700 | [Compact layers](../../output/layer-panel-compact.png) |

```sh
./scripts/editor test --workspace --locked
./scripts/editor clippy --workspace --all-targets --locked -- -D warnings
./scripts/editor fmt --all -- --check
./scripts/package-editor
./target/release/rig-lab-editor --audit-layers --audit-delivery --audit-assets --audit-forms --audit-drawing --audit-timeline --audit-rigging --audit-transforms --audit-workspaces --audit-tabs --smoke-test /tmp/layers-native.png --recovery-dir /tmp/layers-recovery
```

Use new owned paths. Reports use the smoke prefix (`layers-native.tabs.layers.json`); the audit refuses to overwrite an existing practice fixture. The combined delivery regression audit also requires installed FFmpeg.
