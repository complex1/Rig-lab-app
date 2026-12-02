# Character controls and deformation contract

Later extensions: [R1 raster meshes](raster-deformation.md) and [C1 complete characters/action workspaces](character-workflow.md) extend the M4 contract below. The vector-only and shared-skeleton duplication boundaries described here refer to M4's original tools.


M4 adds character controls to document schema 5. The `.riglab` container remains version 2. `scene-core` owns the definitions, validation, commands, and deterministic evaluation; the editor and exporter consume the same evaluated frame. No new runtime dependencies are required.

The [editor guide](../../apps/editor/README.md) describes authoring. The [M4 results](../research/m4-results.md) record verified behavior and remaining acceptance work.

## Authored data and identities

`CharacterControls` stores actions, placed clips, correctives, vector meshes, pins, persistent IK targets, and switch-group defaults. Controllers, action tracks and keys, and mesh vertices use the shared monotonic ID allocator. Switch behavior belongs to an existing group ID. Point channels and corrections identify both a shape and its persistent point ID, allowing linked geometry to have different evaluated results.

The six new channel types are:

| Channel | Value | Space or meaning |
| --- | --- | --- |
| Point offset | Vector | Local delta from the authored point, including handles |
| Switch child | Optional node ID | One direct child, or no child |
| Action weight | Scalar 0–1 | Influence of a placed clip |
| Pin position | Vector | Absolute position in the document's base rig space |
| Mesh vertex | Vector | Offset from the vertex's layer-local rest position |
| IK position | Vector | Absolute goal in the document's base rig space |

Choice and Boolean channels require Step interpolation. Numeric values retain the existing key insertion, collision, auto-key, range, and history rules from the [animation contract](animation.md).

## Ordered evaluation

Every requested rational `FrameTime` is evaluated independently:

1. Start with the authored node tree, default bone pose, and controller defaults.
2. Sample shot tracks, including controller channels and local point offsets.
3. Blend active action clips in ascending `(priority, clip ID)` order.
4. Apply sampled properties to evaluated nodes, point copies, and bone controls; clamp bone limits.
5. Solve enabled persistent IK targets, producing local pose angles and transient bone-length scales.
6. Read solved angles for corrective weights, adding local deltas to per-shape evaluated geometry.
7. Resolve animated cage vertices, pins, and switch visibility; validate cage triangles.
8. Skin sampled vector geometry and expanded strokes, apply the cage, then pins.
9. Render or pick the resulting paths using the evaluated hierarchy, visibility, groups, and supported clips.

Authored geometry, defaults, IDs, and history are never changed by seeking, playback, or export. Evaluated geometry copies exist only for shapes with point animation or active corrections. Asset payloads remain borrowed from the source document.

The dependency model is deliberately staged. Actions cannot output clip-weight channels. Correctives output geometry and cannot feed bone controls. Enabled IK chains cannot share bones or depend on another enabled chain's ancestry. These restrictions reject feedback and order-dependent constraint networks instead of iterating an arbitrary driver graph.

## Actions and clips

Capture samples selected shot tracks at each integer frame in the current half-open shot range, allocating independent track/key IDs. Each action has a positive duration and reference values keyed by its own track IDs. The source tracks remain unchanged. Numeric captures use linear interpolation between baked samples; discrete captures use Step. Capturing does not retain the original subframe easing exactly and does not bake the final solved IK/deformed image.

A clip has `[start, end)`, repeat count, base weight, optional weight track, priority, enabled state, and Replace or Additive blend. Sample time maps proportionally into the action duration and wraps for repeated cycles. The last local sample holds until the next repeat boundary; clip end is excluded. A single repeat clamps to its last sample.

Replace interpolates from the accumulated value toward the action sample. Additive adds `weight × (sample − captured reference)` for angles and vectors; bounded scalars and colors clamp to their legal ranges. Discrete outputs replace at weight at least 0.5. Clip mixing uses unwrapped angular differences; the action's internal track sampling retains its rotation-path setting. Later clips see earlier contributions. Source shot channels continue outside active clips.

The UI supports capture, rename, placement, clip timing, repeats, priority, blend, weight keys, and deletion. Direct editing inside a separate action timeline, retargeting to unrelated rigs, and full rig instancing remain later work.

## Corrective drivers

A corrective references one vector shape, one bone, a rest pose angle, a full pose angle, and local deltas for persistent anchors or handles. Its influence is `smoothstep(clamp((solved angle − rest) / (full − rest), 0, 1))`. Full may be below rest to drive a negative bend. Contributions add in local space before skinning; matching topology and existing point IDs are required.

Posed sculpting maps a requested screen displacement back through the viewport, root motion, layer transform, and the point's blended skin affine, then divides by the current corrective influence. Adjacent handles can move with anchors. Collapsed/noninvertible skinning, legacy analytic weights, or an active post-skin deformation on the shape cannot use that inverse. The editor gives a diagnostic and retains numeric local deltas for those cases.

Correctives repair authored joints but do not guarantee volume preservation for arbitrary linear blend skinning. They do not alter the shared source geometry or a linked shape's independent correction set.

## Vector cages

A mesh retains fixed triangle topology and vertex IDs separately from editable curves. Each vertex stores a layer-local rest position and a local offset. The editor creates a regular 3 × 3 grid around a selected vector shape; the core creation API supports 2–16 vertices per side.

After skinning, the evaluated world point is converted to the shape's evaluated layer space. A point inside a rest triangle receives the barycentric interpolation of that triangle's posed vertices, then returns to world space. Points outside all rest triangles stay unchanged. This post-skin, fixed-footprint cage is appropriate for local adjustments; it is not a bone-attached raster warp. Keep moving artwork inside its cage coverage.

Validation rejects missing vertices, duplicate triangles, rest degeneracy, and a posed triangle area ratio at or below `1e-6`. Key insertion checks the current sample and rolls back invalid edits. Interpolation, especially Bézier overshoot, can still fold between valid keys. Frame evaluation rejects that sample; the viewport reports it and export aborts with cleanup. There is no automatic fold repair.

Paths preserve authored topology and holes. Post-deformation rendering flattens curves at a document-space tolerance of 0.15 and samples line spans at about two document units, bounded to 8,192 steps per span. Expanded strokes use the same deformation. This is not adaptive screen-space tessellation.

Only vector artwork is supported. Raster texture deformation, UV coordinates, perspective quads, editable arbitrary triangulation, and Moho Smart Warp parity remain open.

## Pins and root motion

A pin stores rest and target positions, a positive radius, and affected vector-shape IDs. It applies a smoothstep radial displacement after the cage. Multiple pin contributions sum from the same source point, avoiding dependence on pin traversal order. The editor creates a pin for one selected shape; the document model can reference several shapes.

Pin and IK positions use base document rig coordinates. Animated root motion is applied to both control overlays and results. Pin falloff evaluates after removing that root motion, then restores it. Cages instead retain their layer-local rest footprint. Pins are deformation handles; persistent skeleton targets have separate semantics.

## Persistent IK

An IK target references a connected root-to-tip chain of 2–32 positive-length bones, a goal, bend preference, maximum stretch, and iteration bound. The solver retains the rest skeleton and returns disposable local pose angles and per-bone length scales.

An analytic two-link seed uses the root length and combined remaining length. The first interior joint is constrained to the chosen relative bend hemisphere, with authored angle limits taking precedence. Bounded coordinate descent refines longer or limited chains. Fully extended targets align the chain toward the goal; unreachable and coincident goals remain finite. Stretch is uniform along the selected chain, bounded to 1–3, and length-aware child placement and skin matrices share the same scales.

The solver accepts 1–128 iterations and reports endpoint residuals above 0.1 document units. A residual is evidence of a constrained or unreached goal; no global constrained optimum is promised. Independent enabled chains are supported. General constraint networks, animated parent switching, zero-length control bones, and simulation remain future work.

## Graph curves

Each numeric key's outgoing segment may use a normalized cubic Bézier easing curve with endpoints `(0,0)` and `(1,1)`. Time coordinates must satisfy `0 ≤ x1 ≤ x2 ≤ 1`. Value handle coordinates are bounded to `[-4,5]`. Forty bisection iterations invert the monotonic time curve. Exact key endpoints retain exact authored values.

Vectors and angles may overshoot; weights, opacity, and RGBA clamp to their valid range. One ease fraction interpolates all components of a typed value. The graph editor shows draggable ease handles, exact numeric coordinates, and a sampled value plot with selectable components. Independent component tangents and a general value-curve editor are not implemented.

## History, duplication, and storage

Controller creation, settings, graph handles, control keys, and deletion use validated reversible commands. Drags coalesce to one history entry, and Escape restores the starting state. Removing layers, bones, actions, or controllers prunes their dependent channels and control references. Undo restores the complete prior state and stable identities.

Independent and linked layer duplication remap applicable point/property tracks, switches, cages, pins, correctives, action property tracks, and clips to new node/controller IDs. Independent copies also allocate new geometry/point IDs; linked copies retain the shared source geometry. Bone references remain shared. This does not create an independent copied skeleton.

Schema-4 projects gain empty control collections without changing their typed tracks or shot settings. Older migrations retain their established conversion before upgrading to schema 5. Saves and recovery use the existing checksummed package and atomic replacement. Frozen schema-1/2/3/4 fixtures verify migration without modifying their original files.

Default bounds are 128 actions, 512 clips, 256 correctives, 64 meshes, 128 pins, and 32 IK targets. Actions permit durations up to 10,000 frames and 100,000 stored keys across actions. A mesh permits up to 1,024 vertices and 4,096 triangles. Existing animation, coordinate, bone, manifest, and package limits also apply.

Weighted and nonlinear gradient coordinates are not warped with geometry, and group clips remain in layer space. These inherited rendering limits apply to both preview and export. Physical input acceptance and production-scene performance remain separate from the M4 fixture checks.
