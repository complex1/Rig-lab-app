# W1 persistent workspace results

Application **0.31.0**, bundle build **32**, document schema **20**, container **2**. Recorded 1 December 2026 on the current Apple Silicon Mac.

## Scope

W1 is the first implementation slice of the [eight-phase refactoring program](../refactoring/implementation-plan.md). Research confirms Moho 14.5.1 as the current target. The current public manual viewer was used to read 33 tool/workspace sections and the three shortcut appendices. The [source index](../refactoring/moho-sources.md), [tool behavior records](../refactoring/tool-behaviors.md) and [61-group feature mapping](../refactoring/feature-mapping.md) distinguish verified behavior and pending parity. The automated baseline inventory covers 164 Rust source/test modules and 91,324 lines; it is not a claim of complete manual semantic review.

## Implemented

- A persistent desktop replaces the Draw/Rig/Animate/Scene/Deliver strip: grouped original icon tools left, contextual options above the canvas, Style/Properties and Layers right, and a compact Timeline below.
- The registry exposes 24 existing interaction adapters in Draw, Fill, Bone, Layer, Camera and Workspace groups, with shared activation guards and disabled reasons. Existing engine controllers and commands remain the boundary for authored changes.
- A shared shell command path drives menus and implemented shortcuts. File/Edit/Draw/Bone/Animation/View/Window/Help grouping, command availability, preview choices, project information and the updated keyboard guide are available.
- Sixteen named panels preserve the existing systems. Core panels dock/float/hide; auxiliary panels float. Dock dimensions, collapse, floating placement/bounds and layout reset are preferences rather than project state. Earlier preferences gain the default panel layout without losing their sizes.
- Direct right-drag and Shift-right-drag navigation are view-only. A Space drag pans without a playback toggle on release; a Space tap toggles playback. The drag uses the original press location, retaining its first movement. Temporary rig testing activates as a tool and clears on leaving.
- Style follows current-frame evaluated paints/opacity. New Paint Layer preserves raster creation through the menu. Tool keys respect typing focus; file commands retain their global shortcuts. Camera projects retain the World/Camera view selector.
- Channels/Motion Graph/Exposures/Action Clips retain current engine operations in a compact timeline shell, with advanced operations in Options. The graph opens at a taller default height. Existing project frame numbers remain unchanged.

[Illustrated guide](../ui/persistent-workspace.md) · [Practice project](../../output/workflow-studio.riglab).

## Verification

- **382 workspace tests pass**, including five additions for panel/preference persistence, registry metadata and verified command bindings. Strict Clippy and format checks pass.
- **19 new packaged native checks pass**, covering palette activation, disabled and locked contexts, pending drafts, shared command Undo/Redo, all panel placements, F/Freehand, right/Shift-right navigation, Space-pan/playback separation, floating properties, temporary rig testing, New Paint/Undo, text focus and save compatibility.
- **514 earlier native checks pass**, for **533 combined**; all 20 legacy route guards and tab guards remain valid. Existing form coverage remains 184 states / 368 frames. SC1 also repeats its 24-frame preview/export and GPU comparison checks.
- **Seven packaged-editor captures** cover the standard desktop, drawing, point handles, rigging, Motion Graph, floating properties and compact window. They are visually reviewed after the final build. See the [capture record](../../output/workflow-native-captures.json).
- The engine and project-IO Rust sources/tests are byte-identical to the SC1 baseline; only workspace package versions change outside UI/application dispatch. No Cargo package is added. The signed bundle matches the release UUID, and the recorder helper signature verifies. All nine earlier milestone practice files retain their recorded hashes. [Build verification](../../output/workflow-build-verification.json) · [check summary](../../output/workflow-checks.json).

## Open acceptance work

**Full Moho workflow parity is false.** Multi-point/lasso selection, shared curve construction/fill topology, complete bone move/scale/rotate and parent picking, live strength/pin semantics, frame-0 compatibility, layer stacking orientation and layer-time Sequencer behavior remain partial/missing as identified in the mapping. Remaining auxiliary forms still contain legacy instructions and repeated settings. Only the shell commands have been centralized so far; not every legacy controller command has migrated.

The complete official videos and professional rigging tutorials have not been observed end to end. Physical input, accessibility, experienced-Moho-user testing and full tutorial journeys remain pending. Synthetic tests demonstrate the recorded interactions, not complete workflow equivalence. This milestone preserves existing engine behavior while establishing the workspace needed for the next selection/direct-tool refactoring slice.
