# C1 character workflow results

Recorded **1 December 2026** on the current Apple Silicon Mac. Application **0.26.0**, bundle build **27**, document schema **16**, package container **2**.

## Delivered

**Rig → Characters** now manages named characters and independent alternate bone sets. Complete rig duplication and standalone `.riglab` import/export retain owned artwork, skeletons, controllers, actions, animation and resources. Insertion assigns fresh typed identities and preserves the destination document ID. Character-container transforms move skinning, bones, pins and IK display/input together. Set selection reuses Step switch channels; inactive sets retain authored visibility and animation. Child and independent root-bone creation update ownership. Character/set/containing-group deletion cleans dependencies and restores through Undo/Redo.

**Animate → Actions** supports empty scoped actions and editing existing captured actions. The isolated workspace uses local frames and the existing canvas, keyframe and curve tools. Apply updates the action once, leaving shot keys and clip placement intact; Cancel restores the original document, history and allocator. Project tabs suspend and resume drafts, including local frame and Auto-key mode. Save, rig-file export and closing protect transient drafts; recovery stores authored shot state.

The **Actions** timeline mode shows character/set labels and placed clip bars. Body dragging moves clips; edge dragging trims their fitted range; release commits once and Escape/navigation cancels candidates. Existing numeric range, repeats, weight, blend, priority and enable controls remain available.

The **Retarget** tab reviews explicit bone mappings, unique-name suggestions, hierarchy, excluded non-bone tracks and target limits. Preview stays separate from the shot; Apply creates a fresh scoped action and rejects stale reviews. Retargeting transfers local bone rotations, interpolation and rotation paths. Non-bone omissions and key clamping require explicit choices. Rig management and review controls are prioritized above setup instructions, and character bone labels emphasize the selection to reduce overlap.

[Authoring guide and captures](../ui/character-workflow.md) · [Ownership/storage/evaluation contract](../architecture/character-workflow.md).

## Verification

- **296 workspace tests pass**, including **19 C1 additions**: 17 scene-core cases cover ownership, complete deletion/undo, copied sets, placement/skinning alignment, package identities and resources, dependency/rate rejection, isolated drafts and one-step Apply, scope/rest-edit rejection, retarget identity/limits/omission/name ambiguity, alternate visibility, adding/removing owned bones, animated-set copying and parent-group cleanup. Two project-io cases cover frozen schema-15 migration plus character/package/action save, recovery and mislabeled-schema rejection.
- **23 C1 native checks pass**, including real tab suspension/restoration, local Auto-key state, draft Save/rig-export guards, cancellation, one-step Apply/Undo/Redo, synthetic clip pointer dragging and Escape, reviewed/stale retargeting, independent rig insertion, persistence and output checks. [C1 audit](../../output/c1-input-audit.json).
- All **380 earlier native checks pass**, for a combined **403**: raster meshes 38; frame-by-frame 35; text 31; topology 39; raster paint 30; brushes 19; layers 24; delivery 21; media assets 17; forms 50; drawing 29; timeline 20; transforms 14; rigging 13. Forms render **184 states / 368 frames**. All **17 workspace routes** and the existing tab guards pass.
- **24 CPU-exported character frames match preview bytes exactly**, with **17 distinct frames** in the deliberately repeating wave. At 240×150, CPU/GPU mean absolute byte error is **0.0113472222** on the 0–255 scale, below the declared bound of 2. The shared renderer also passes the earlier raster-mesh preview/export regression.
- Strict Clippy and formatting pass. The macOS bundle's signature verifies and its binary UUID matches the release binary. No dependencies were added. [Build verification](../../output/c1-build-verification.json) · [Check summary](../../output/c1-checks.json).
- Five captures from the packaged editor cover library, shot actions, an action draft, retarget review and a compact window. Source project bytes remain unchanged. [Capture record](../../output/c1-native-captures.json).

The practice scene is [Character Studio](../../output/c1-character-studio.riglab): two differently proportioned characters, 40 independent bones across four sets, four reusable wave actions, repeated clips and alternate-set keys at frame 36. [Pip's reusable rig file](../../output/c1-pip-rig.riglab) contains its complete character and resources. Prior R1, F1 and D4 practice files remain byte-identical; the frozen schema-15 fixture is an unchanged copy of the R1 scene.

## Boundaries

Retargeting currently transfers local bone rotations. Point/mesh/IK/layer motion transfer, automatic orientation calibration and contact/foot solving remain open. Alternate sets use Step selection rather than skeleton crossfades. Packages require matching frame rates and closed local dependencies; animated/compositing ancestors and external masks/paths/mixed actions need restructuring before export. Action drafts remain transient until Apply, including across application restarts. Clip edge trimming refits playback speed and does not introduce a source-in offset.

Physical input/animator acceptance, the full calibrated M8C audit and larger production-scene performance measurements were not repeated. The native checks use synthetic events and the documented fixture workload. Moho file/script compatibility and the remaining expansion families remain planned.

**E1 effects** is next in the [feature program](../plan/feature-expansion.md).
