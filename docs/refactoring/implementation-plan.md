# Implementation plan and acceptance gates

The requested eight phases are iterative: a behavior must have evidence before its implementation changes. Existing missing features are recorded, not replaced with decorative controls.

| Phase | Deliverable | Current state |
|---|---|---|
| 1 · Research | Current-release sources, workspace and per-tool behavior records | 14.5.1 confirmed; 33 current manual sections plus D.01–D.03 read. Tool records cover the changed adapters. Remaining tools/defaults and complete video/professional tutorial observation are pending. |
| 2 · Audit | Source inventory and compatibility mapping | All 164 baseline Rust modules/tests inventoried; 61 feature groups mapped. Full manual semantic review of every module and fine-grained gesture mapping remain pending. |
| 3 · UX specification | Persistent layout, state/command contracts, compatibility rules | First workspace slice specified. Exact selection/frame/action rules need the following tool/workflow slices. |
| 4 · Workspace | Shell, panels, menus, contextual options | W1 implemented in0.31.0; W2 in0.33.0 adds stable sizing, tabbed docking, saved layouts and explicit fitting. Regression/visual evidence is recorded separately. |
| 5 · Tools | Selection, drawing/fill, bone, layer, camera and workspace interactions | Existing controllers exposed directly; view panning/zoom and temporary rig testing adapted. Full multi-point, bone-handle, shared-curve and layer-transform parity remain pending. |
| 6 · Workflows | Complete drawing/rigging/animation tutorial journeys | Pending; retain precise deviations and avoid implicit mode changes. |
| 7 · Timeline | Channels, key gestures/clipboard, action editing, graph, sequencer and setup/time mapping | W1 compacts the timeline shell and preserves current operations. Full timing adapter, clipboard and layer-time Sequencer remain pending. |
| 8 · Validation | Engine/native regression, visual inspection and experienced-user acceptance | W1 checks are scoped to W1. Complete Moho tutorial/physical-input/accessibility acceptance remains pending. |

## Following implementation slices

1. **Selection and vector editing:** central point/shape/bone/key focus, marquee/lasso/add/subtract, selected transforms, frame-aware point edits, shared curve construction and fill behavior. Resolve the distinction between our path nodes and Moho vector layers before pretending their tools are identical.
2. **Direct rigging:** dedicated bone selection, rotation/move/scale handles, parent picking, point-set binding, constraints and action isolation. Add influence radius or zero-length bone data only when those behaviors are actually implemented.
3. **Time and actions:** define the frame-0 compatibility adapter across channels, graph, actions, exposures, media, tracking and exports; preserve all existing authored timing. Separate action arrangement from layer-time sequencing.
4. **Remaining feature forms:** remove repeated controls/instructions from the retained auxiliary panels, map layer order and context menus, complete camera/workspace gestures and restore advanced panel state consistently.
5. **Acceptance:** follow official tutorials end to end for every equivalent workflow, exercise physical input and accessibility, and retain regression evidence. Do not set full Moho parity true based on unit or synthetic UI checks.

See [checklist](checklist.md), [tool records](tool-behaviors.md), [feature mapping](feature-mapping.md) and [W1 results](../research/workflow-results.md).
