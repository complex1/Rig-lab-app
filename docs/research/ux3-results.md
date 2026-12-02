# UX3 guided rigging results

Recorded **29 November 2026** on the current Apple M1 Pro Mac. Application **0.14.0**, document schema **12**, project container version **2**. No runtime dependency was added.

## Delivered

The [guided rigging workflow](../ui/rigging.md) joins **Skeleton → Binding → Test pose** in the Rig workspace. The skeleton view explains root/child creation and links directly to binding. The focused Binding inspector puts artwork selection, current binding, bone choice, allowed-bone controls and the next test action ahead of unrelated layer properties.

Automatic weights now have visible per-shape bone choices, Selected only / Selected branch / All / Clear actions and name filtering. Replacing existing weights is staged with Replace weights / Keep current. Point influence ranges and editable percentages complement the canvas legend; assignment to an excluded bone is disabled and checked by the action handler. Group/image, locked-ancestor, hidden-artwork and empty-skeleton guidance describes the appropriate next step.

Test pose provides direct FK bend inspection with bone-tip dragging, angle sliders, ±30° presets and reset. It applies bone limits to temporary editor state. Escape restores the start of an active test drag. Leaving the page or switching projects discards its angles. Test poses never enter document history, save/recovery data or export evaluation. Shot animation, actions, IK targets, correctives, camera and procedural controls are excluded explicitly so the binding can be inspected in isolation.

Reset skeleton pose now supplies zero values for all existing bones, fixing the prior empty-pose no-op on keyed animation. It honors Auto-key and fails atomically when required keys are missing. Its status explains that enabled drivers can still affect the solved pose. The drawing panel's Select / edit points action now navigates to the actual Points tool in Setup.

## Verification

- **207 workspace tests pass**, including the new immutable test-frame/binding-guidance tests and existing rigging, transform, animation, storage, media, tracking and rendering coverage.
- Strict Clippy for all workspace targets with `-D warnings` and formatting checks pass.
- **13 native audit cases pass** using the real editor action handlers and synthetic egui pointer/keyboard input. They cover empty allowed sets, branch scoping, binding undo/redo, per-shape draft selection, inspection without edits, staged replacement, disallowed point assignment, locked ancestry, test drags and Escape, rendered bend differences with unchanged package/recovery data, discarding temporary angles, project-switch preview/mode consistency, keyed reset undo, and Auto-key-off rejection. See the [audit record](../../output/ux3-input-audit.json).
- The independent-tab audit preserves histories, dirty-close guards and checkpointing; see the [tab record](../../output/ux3-tabs-audit.json). All **16 workspace routes** preserve the document, IDs and history with one relevant dock. See the [routing record](../../output/ux3-workspace-audit.json).
- Six current native captures cover empty/start, authored skeleton, binding, test pose, compact 1040×700 layout and a selected group. Capture processes use their own temporary project/recovery paths and verify unchanged source project hashes. See the [capture record](../../output/ux3-native-captures.json).
- The local Apple Silicon app bundle is rebuilt and ad-hoc signed as 0.14.0. The [Nova practice project](../../output/ux3-rigging.riglab) is copied separately; existing user projects and running windows are preserved.

## Native views

| View | Capture |
| --- | --- |
| Skeleton creation guidance | [Start](../../output/ux3-start.png) |
| Named two-bone skeleton | [Skeleton](../../output/ux3-skeleton.png) |
| Focused binding inspector | [Binding](../../output/ux3-binding.png) |
| Temporary 40° FK test | [Test pose](../../output/ux3-test-pose.png) |
| Compact inspector with scrolling | [Compact](../../output/ux3-compact.png) |
| Selecting a group for binding | [Group guidance](../../output/ux3-group.png) |

The binding, test-pose, compact and group-guidance captures were visually reviewed. These checks do not establish physical tablet/trackpad feel, IME, VoiceOver completion, calibrated display matching, device AV synchronization or production-scene performance. The full M8C export audit was not rerun for this editor-only workflow change; engine/document semantics and existing schema remain unchanged.

## Reproduce

```sh
./scripts/editor test --workspace --locked
./scripts/editor clippy --workspace --all-targets --locked -- -D warnings
./scripts/editor fmt --all -- --check
./scripts/package-editor
./target/release/rig-lab-editor --audit-rigging --audit-workspaces --smoke-test /tmp/ux3-native.png --recovery-dir /tmp/ux3-recovery
./target/release/rig-lab-editor --project output/ux3-rigging.riglab --rig-step binding --select-layer arm-front-lower
./target/release/rig-lab-editor --project output/ux3-rigging.riglab --rig-step test --test-angle 40
```

Use new owned output paths for audit packages/recovery. Audit JSON files use the existing smoke-name prefix, for example `ux3-native.tabs.rigging.json` and `ux3-native.tabs.ux.json`.

The next priority is timeline/channel grouping, key selection and curve usability, then drawing workflow refinement. Scripting and the broader parity backlog remain queued behind these UX priorities.
