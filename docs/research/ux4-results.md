# UX4 timeline and curve results

Recorded **29 November 2026** on the current Apple M1 Pro Mac. Application **0.15.0**, document schema **12**, package container version **2**. No runtime dependency was added.

## Delivered

The [timeline workflow](../ui/timeline.md) replaces the flat key list with ordered layer, bone, camera and controller groups. Groups collapse to same-frame key summaries; expanding reveals individually named channels with explicit key insertion. Search and Selected object filtering are shared by Keyframes and Curves. Filter changes prune excluded tracks from selection; time navigation reports selected keys outside the current view.

Single/add/toggle and cross-row marquee selection support multi-channel retiming. Pointer moves show temporary timing offsets and commit one command on release. Alt-drag intent is captured at the start; duplicated keys become the active selection. Escape and return-to-start gestures create no edit. Invalid destinations, collisions and locked ancestry reject the whole operation. Focus-sensitive Cmd+A, Delete and Alt+Left/Right keep timeline actions separate from artwork editing, including in Setup.

Time fit, zoom and Earlier/Later navigation operate separately from shot trimming. The curve view retains a grouped channel browser, explicit segment navigation and component selection. Value curves show actual channel/frame samples and support direct key time/component dragging, numeric editing and Shift axis constraints. Segment easing exposes normalized shared Bézier handles, numeric controls and interpolation presets. Numeric scalar inspection uses channel-specific bounds, fixing inadvertent clamping of camera zoom above one.

Timeline groups, search, view range, selection and pointer previews remain outside authored project data. Existing key identities, typed channels, history, rendering and project storage remain authoritative. New timeline defaults show more rows; compact curve defaults reserve canvas space and scroll their contents.

## Verification

- **210 workspace tests pass**, including new tests for immutable grouping/scope, graph edit identity/component preservation, collisions/locks, undo, view bounds and off-grid snapping.
- Strict Clippy for all workspace targets with `-D warnings` and formatting checks pass.
- **20 native timeline cases pass** through the real editor handlers with synthetic egui pointer/keyboard events: click/add/toggle selection, marquee, multi-channel retiming, Alt duplication/new IDs, Escape and return-to-start, collisions, locks, group summaries, filtered/time-scoped selection, timeline deletion in Setup, value graph edits/axis constraints/cancellation, easing edits/cancellation/no-op return, typed camera inspection and package isolation. See the [timeline audit](../../output/ux4-input-audit.json).
- The existing **14 transform cases** and **13 rigging cases** pass again. See [transforms](../../output/ux4-transform-audit.json) and [rigging](../../output/ux4-rigging-audit.json).
- All **16 workspace routes** preserve document/history/IDs with one relevant dock; independent-tab histories, dirty-close guards and checkpointing pass. See [routing](../../output/ux4-workspace-audit.json) and [tabs](../../output/ux4-tabs-audit.json).
- Five real current-build native captures cover grouped keys, value curves, easing, and compact key/curve layouts. Each process uses its own temporary project/recovery paths and verifies that the practice source hash remains unchanged. See the [capture record](../../output/ux4-native-captures.json).
- The local Apple Silicon bundle is rebuilt and ad-hoc signed as 0.15.0. Existing project files and running app windows are preserved.

## Practice and native views

Open [Timeline Studio](../../output/ux4-timeline.riglab) from File → Open. It contains the original courier artwork, a keyed parcel, two bone-angle channels and a camera-zoom channel, with a `[0,72)` shot at 24 fps. Select Parcel, choose Animate and inspect Keyframes or Curves. The static source example is separate from all audit/recovery files.

| View | Capture |
| --- | --- |
| Grouped channels and key summaries | [Keyframes](../../output/ux4-keys.png) |
| Channel browser and value curve | [Value curve](../../output/ux4-value-curve.png) |
| Shared normalized outgoing easing | [Easing](../../output/ux4-easing.png) |
| 1040×700 keyframes | [Compact keys](../../output/ux4-compact-keys.png) |
| 1040×700 curves | [Compact curves](../../output/ux4-compact-curve.png) |

These are targeted automated/editor checks and visual layout review, rather than physical tablet/trackpad latency, IME, VoiceOver completion, production-scene performance or calibrated output acceptance. The full M8C image/video export audit was not repeated for this editor-only change. Value graphs show authored channel samples before character drivers; easing remains shared across a channel's components, rather than independent per-component value tangents.

## Reproduce

```sh
./scripts/editor test --workspace --locked
./scripts/editor clippy --workspace --all-targets --locked -- -D warnings
./scripts/editor fmt --all -- --check
./scripts/package-editor
./target/release/rig-lab-editor --audit-timeline --audit-rigging --audit-transforms --audit-workspaces --audit-tabs --smoke-test /tmp/ux4-native.png --recovery-dir /tmp/ux4-recovery
./target/release/rig-lab-editor --project output/ux4-timeline.riglab --workspace animate --timeline-channel 'Parcel · position' --timeline-view value
```

Use new owned output paths for audits. Their JSON files use the established smoke prefix, for example `ux4-native.tabs.timeline.json`; the original practice package is emitted as `ux4-native.timeline.riglab`. Do not substitute an existing user project for those generated output paths.

The next UX priority is tool-specific drawing options, clearer point/handle feedback, and predictable drawing-draft/exposure workflows. Scripting and broader parity work remain queued behind these usability improvements.
