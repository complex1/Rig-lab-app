# Feature compatibility matrix

Baseline: Rig Lab 0.30.0 / schema 20. Classification describes the baseline, not a parity claim. Current locations identify modules under `apps/editor/src/ui` unless stated otherwise. Engine operations are preserved. See [evidence](moho-sources.md), [specification](workspace-specification.md) and [checklist](checklist.md).

| Existing feature | Moho equivalent | Current location | Target location | Behaviour difference | Required changes | Classification |
|---|---|---|---|---|---|---|
| Page workspaces | Persistent main window | shell/workspace | One workspace + Window menu | Pages change mode/tool/overlays | Separate activation from navigation | UI refactoring required |
| Nine broad tools | Draw/Fill/Bone/Layer/Camera/Workspace palette | shell tool rail | Grouped icon palette | Drawing modes hidden in combo | Registry and per-context entries | UI refactoring required |
| Tool options | Contextual options toolbar | Canvas + duplicate inspector options | Top options row | Repeated controls and instructions | One options renderer; popovers for advanced settings | UI refactoring required |
| File operations/tabs | File menu/documents | shell/tabs_ui | File menu/tabs | Only four top-level menus | Central command registry | UI refactoring required |
| Undo/redo/transactions | Undo/redo | scene-core History | Edit menu/gesture lifecycle | Working engine; duplicated UI dispatch | Preserve patches; unify invocation | UI refactoring required |
| Selection | Point/bone/shape/layer/key selection | Several UI modules | Selection context | Single active point and independent bone selection | Central focus policy and explicit selection domains | Interaction refactoring required |
| Panel sizing | Dockable windows | fixed left/right/bottom panels | Tools left; Style/Layers right; Timeline bottom | No placement/floating/collapse | Panel manager + preferences | UI refactoring required |
| Project preferences | Workspace restoration | workspace-v1.json | Same preferences store | Only sizes/route persisted | Placement/collapse/floating bounds | Partially implemented |
| Pencil/vector brush | Freehand | Draw page/mode combo | Draw group/options | Different fitting, variable-width representation | Retain behavior; verify stroke options before parity | Interaction refactoring required |
| Pen path | Add Point | Draw mode | Draw group | Finishes a separate draft; no shared Moho curve network | Retain accurate Pen Path label; implement verified curve lifecycle later | Partially implemented |
| Rectangle/ellipse | Draw Shape | Drawing combo | Draw group/options | Two fixed modes; existing Shift/Alt gestures | Compact shape options | UI refactoring required |
| Point handles | Transform Points/Bezier handles | Points tool, Setup only | Draw group/options | Single-point drag; animation editing disabled | Multi-point selection and animated manipulation | Partially implemented |
| Anchor insertion | Add Point edge insertion | Point options/topology | Draw group/options | Splits existing edge rather than extending a curve | Keep Insert Anchor name | Application-specific feature |
| Point deletion/join/weld/repair | Draw/topology commands | Topology inspector | Draw menu/properties | Existing commands; differing topology representation | Expose commands; preserve animation-impact review | Partially implemented |
| Vector region fill | Paint Bucket/Create Shape | Drawing fill mode | Fill group | Requires candidate preview; not shared-network filling | Preserve review until topology parity exists | Partially implemented |
| Shape selection | Select Shape | Select tool | Fill group | Shape is a scene path node | Use accurate node hit testing; verify stacking | Interaction refactoring required |
| Fill/stroke/styles | Style window | Drawing Styles + properties | Style panel | Repeated defaults vs selected paints | Separate new-style defaults and selected-object edits | UI refactoring required |
| Pressure width | Freehand/Line Width | Brush inspector | Tool options/Style | Outlined ink rather than Moho point-width channel | Preserve pressure controls; no false W-tool parity | Partially implemented |
| Raster paint/erase/bucket | Bitmap painting | Drawing modes | Draw/Fill groups | Own tiled raster engine | Keep as explicit raster tools | Application-specific feature |
| Procedural textures | Image/brush textures | Raster inspector | Style/Library | Own generated texture workflow | Preserve auxiliary controls | Application-specific feature |
| Editable text | Insert Text | Text page/mode | Layer group + text properties | Live outline cache and text drafting | Keep editing/IME/recovery intact | UI refactoring required |
| Bone creation | Add Bone | Rig page/Bone | Bone group | Forces child head to parent tip; no pin bones | Verify snapping/origin/Shift behavior | Partially implemented |
| Bone selection | Select Bone | Select with overlays/Skeleton | Bone group | Combined with artwork hit testing and pose drag | Dedicated selection lifecycle | Interaction refactoring required |
| Rest/pose bone drag | Transform Bone | Canvas tips/heads | Bone group | No complete move/scale/rotate handles | Implement documented handles; selection never keys | Partially implemented |
| Temporary rig test | Manipulate Bones at frame 0 | Rig Test page | Bone group/direct canvas | Dedicated page and tip-only drag | Tool activation instead of page; restore on leaving | Interaction refactoring required |
| IK posing | Manipulate Bones | Select + IK toggle | Bone group/options | Two-bone/explicit target solvers | Preserve solver; direct chain gesture | Partially implemented |
| Bone parenting | Reparent Bone | Bone property combo | Bone tool/context menu | No click-new-parent interaction | Implement canvas hit/reparent/root click | Interaction refactoring required |
| Rigid binding | Bind Layer | Binding inspector | Bone group/context command | Path binding; no arbitrary group bone layer semantics | Preserve typed binding constraints | Partially implemented |
| Manual weights | Bind Points | Weight inspector | Bone group/options | One-point numeric weight editing | Marquee/Enter assignment after selection refactor | Partially implemented |
| Automatic weights | Flexible/region binding | Binding page | Bone menu/properties | Applied allowed-bone weights; no live strength radius | Do not label current weights Bone Strength | Partially implemented |
| Bone influence radius | Bone Strength | None | Bone group | Missing per-bone strength radius data | Engine extension and binding recomputation | Missing |
| Angle/IK constraints | Bone Constraints | Rig/Controls | Bone properties | Some limits/targets implemented | Compact context properties | UI refactoring required |
| Smart corrections/actions | Smart Bones/Smart Bone Actions | Controls/Characters | Actions/Bone properties | Own corrective and isolated draft models | Keep complete draft/apply/cancel paths | Partially implemented |
| Alternate sets | Vitruvian Bones | Characters | Characters/Bone properties | Registered independent bone sets | Document mapping; preserve ownership | Partially implemented |
| Rig packages/retargeting | Library/actions workflow | Characters page | Characters/Library | Own portable complete-rig packages | Preserve review and source isolation | Application-specific feature |
| Layers reorder/multiselect | Layers window | Left Layers | Right Layers | Existing drag/visibility/delete working; list currently follows engine drawing order rather than Moho’s topmost-first order | Move panel without replacing operations | UI refactoring required |
| Layer settings | Layer Settings/quick settings | Properties page | Style/Layer properties/context menu | No double-click settings window | Expose contextual settings window | Interaction refactoring required |
| Layer transform | Transform Layer | Move/Rotate/Scale + properties | Layer group/options | Separate transform tools with existing handles | Preserve gestures, later unified box | Partially implemented |
| Pivot | Set Origin | Transform advanced properties | Layer options | Editor pivot vs authored origin distinction | Keep accurate pivot semantics | Partially implemented |
| Groups/masks/blends | Groups/masking | Drawing compositing/Effects | Layers context + Effects | Own group effect/mask metadata | Preserve nested rendering rules | UI refactoring required |
| References | Image/video/reference layers | Assets/Tracking | Library/Tracking | No complete live linked Moho layer referencing | Preserve media originals; document difference | Partially implemented |
| Setup vs Animate | Frame 0 vs later frames | Mode buttons | Frame/time adapter (pending) | Internal frame 0 can contain animation keys | No destructive timing reinterpretation | Interaction refactoring required |
| Auto-key/bone/layer/point keys | Automatic key generation | Several key helpers | Animation command/context policy | Explicit Auto-key and separate setup | Verify each channel edit lifecycle | Partially implemented |
| Switch keys | Switch layer animation | Controls | Layer properties/Timeline | Typed switch-group channels | Expose existing controls contextually | UI refactoring required |
| Actions and clips | Actions/Sequencer | Controls page + Actions timeline | Actions window + timeline | Clips are action arrangement, not layer timing | Do not rename action clips Sequencer | Partially implemented |
| Grouped channels | Channels timeline | Bottom Keyframes | Bottom Channels | Own channel grouping/filter/search | Preserve key IDs and focus | UI refactoring required |
| Curve editing | Motion Graph | Curves tab | Motion Graph tab | Existing value/ease handles | Keep graph modes and selection | UI refactoring required |
| Layer timing sequencer | Sequencer | No complete layer sequencer | Timeline (pending) | Action clips/exposures are different domains | Implement layer offsets/trim only after model design | Missing |
| Interpolation/key edits | Timeline context menus | timeline_ui/graph_ui | Timeline/context commands | Working selection/duplicate/move/interpolation | Unify menu/shortcut dispatch | UI refactoring required |
| Exposure sheet/onions/Shift & Trace | FBF/onion tools | Draw Exposures | Timeline/Onion panel | Own exposure-sheet workflow | Preserve drafts, range edits and view-only ghosts | Application-specific feature |
| Camera/depth | Camera tools | Scene page | Camera group/window | Pan/zoom/roll/distance; fixed viewing direction | Preserve projection and typed keys | Partially implemented |
| Plane tilt/OBJ/focus | Rotate Layer XY/3D/DoF | SC1 panel | Layer/Camera properties | Bounded CPU depth prepass | Keep limits visible where meaningful | Partially implemented |
| Canvas pan/zoom | Workspace tools | Middle/space drag, scroll | Workspace group + gesture controller | Missing RMB pan/Shift-RMB zoom/view rotation | Add verified navigation without authoring | Interaction refactoring required |
| Effects | Layer effects | Effects pages | Effects window | Own bounded blur/shadow/color renderer | Preserve Full/Draft/Bypass behavior | UI refactoring required |
| Audio/recording/lip sync | Audio/Recording | Audio page | Audio/Recording windows | Offline recognizer, owned take review | Preserve workers and explicit recording consent | UI refactoring required |
| SVG/PSD/media/OBJ import | File Import/Library | Assets/Scene pages | File Import + Library | Original-source retention and review | Keep reviews/project ownership | UI refactoring required |
| Tracking | Video Tracking | Tracking page | Tracking window | Translation/rotation/scale/planar draft/bake | Preserve corrected source and reviewed baking | UI refactoring required |
| Dynamics/particles/path/curvers | Bone physics/particles/path/warp | Motion page | Deformation/Animation panels | Own procedural baking models | Preserve features as named panels | Partially implemented |
| Export queue/history/output review | Export/Batch Export | Deliver page | File Export/Delivery window | Persistent job snapshots/history | Preserve cancellation, jobs and review | UI refactoring required |
| Color profiles/precision | Export settings | Output page | Export/Output settings | 8-bit working renderer with declared limits | Keep output settings; do not alter rendering | Partially implemented |
| Scripting/live controls/.moho exchange | Scripts/live/interchange | Planned | Future program | Not implemented | Remain pending; no expansion during UX work | Missing |
