# UX1 Graphite workspace results

Recorded **28 November 2026** on the current Apple M1 Pro Mac. Application **0.12.0** retains document schema **11** and the version-2 project package. This pass prioritizes the user's reported UX gaps over further feature milestones.

## Delivered foundation

The interface now has a documented [design system](../ui/design-system.md), [workflow map](../ui/workflows.md), and [prioritized UX backlog](../ui/ux-backlog.md). Shared typography, spacing, surfaces, selection/error/keyframe states, reusable components, and 40 original vector icons replace unrelated styling and glyph-based tool symbols in the main workspace.

Draw, Rig, Animate, Scene, and Deliver organize the existing feature set. The left hierarchy and slim tool rail, central artwork, right inspector, and bottom timeline remain in stable regions. Existing feature content is docked in the relevant workspace. Help → UI components & icons presents the live component library; workflow, keyboard, and project/import information are also available there.

The hierarchy supports real disclosure, filtering, type icons, visibility/lock controls, and selection following. Selection properties lead the inspector, with bone and animation controls in context. The timeline has icon transport, explicit Auto-key, channel filters, key actions, and a docked/scrollable curve mode. Delivery has explicit output fields and frame/sequence/queue actions. Workspace/page/mode and panel sizes are remembered independently of project data.

Viewport guides follow workspace context, with explicit Setup/World information. Rigged points are not presented as drawing handles when the drawing tool is active. Tracking seed-pick mode identifies itself and clears on Escape or leaving its task. The retained Edit IK target action now routes to its dock rather than an obsolete window.

## Verification

**195 workspace tests pass.** Strict Clippy (`-D warnings`) and formatting checks pass. The existing 190 engine/storage/media tests remain, with new coverage for workspace/page validity, preference failure/round-trip handling, hierarchy search/disclosure, and token contrast.

The native route audit visits all **15 workspace/tab combinations**, verifies at most one feature dock is active, and confirms authored document data, IDs, dirty state, and undo history remain unchanged. It validates routing/state, not physical input behavior.

The M8C engine/export regression was rerun in a separate output directory using application 0.12.0. It verifies all 120 tagged PNG16 frames against same-frame preview, six CPU/GPU samples, inverse color conversion, independent EXR linear/alpha decoding, mixed image batches, MP4 color/audio metadata, schema-10 legacy pixels, and exact package/recovery preservation. The authored source remains unchanged. See the [engine report](../../output/ux1-engine/m8c-report.json) and [UX1 check record](../../output/ux1-native-checks.json).

## Native layout review

Nine native views were captured and inspected:

| View | Evidence |
| --- | --- |
| Animate / selected-layer properties | [Workspace](../../output/ux1-animate.png) |
| Draw / drawing controls | [Drawing](../../output/ux1-draw.png) |
| Rig / rest skeleton | [Rigging](../../output/ux1-rig.png) |
| Scene / camera | [Camera](../../output/ux1-scene.png) |
| Scene / reviewed tracking | [Tracking](../../output/ux1-tracking.png) |
| Deliver / output | [Delivery](../../output/ux1-deliver.png) |
| Docked curves | [Curves](../../output/ux1-curves.png) |
| Live component/icon catalog | [Components](../../output/ux1-components.png) |
| Compact 1040×700 logical window | [Compact layout](../../output/ux1-compact.png) |

Normal captures are 2640×1880 physical pixels at 2× scale; the compact capture is 2080×1400. Layout review caught and corrected catalog overflow, missing arrow glyphs, curve-pane overflow, context-inspector ordering, stale IK-window routing, and guides inherited from an unrelated workspace. Long feature forms scroll within the dock; detailed form/curve/rigging refinement remains in the backlog.

These checks establish native launch, visible layout, routing and engine preservation. They do not establish physical mouse/tablet/trackpad feel, IME completion, full keyboard traversal, VoiceOver acceptance, calibrated screen matching, cross-platform packaging, or a complete Moho usability/feature audit.

## Packaging and reproduction

The local Apple Silicon app is ad-hoc signed, with a matching original macOS app icon and the existing dependency notices retained. The [Studio project](../../output/ux1-studio.riglab) is an independent copy of the original courier example for reviewing this workspace. No dependency was added for styling or icons. The executable is replaced atomically, preserving older running windows. Existing projects and source files are preserved; workspace preferences have their own versioned file and reset path.

```sh
./scripts/editor fmt --all -- --check
./scripts/editor test --workspace --locked
./scripts/editor clippy --workspace --all-targets --locked -- -D warnings
./scripts/package-editor
./target/release/rig-lab-editor --project output/m8c-color.riglab --workspace animate --frame 46
./target/release/rig-lab-editor --project output/m8c-color.riglab --style-guide
./target/release/rig-lab-editor --project /tmp/studio.riglab --audit-workspaces --smoke-test /tmp/workspace.png --recovery-dir /tmp/rig-lab-ux-recovery
```

Native smoke runs use temporary project/recovery paths and skip the user's saved workspace preferences. `--verify-color DIR` needs the existing M8B fixture in that directory and installed FFmpeg/ffprobe; UX1's regression artifacts are isolated under `output/ux1-engine`.

## Next usability work

The shared visual system and workspace hierarchy are delivered. Next refine direct selection/transform tools, guided rigging, drawing feedback, timeline grouping/curves, and remaining feature forms through the same components and acceptance scenarios. More flexible docking and physical/accessibility acceptance follow. M8D scripting stays queued after this usability work; broad Moho parity remains ongoing.
