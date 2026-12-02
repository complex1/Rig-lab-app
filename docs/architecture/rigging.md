# Authored rigging contract

M2 implements the rig as authored scene data in `scene-core`, independent of UI and GPU code. Bones, bindings, poses, and the provisional pose keys are serialized in document schema 3. The package container remains version 2.

This document records the M2 foundation. Current schema 5 adds [M4 character controls](character-controls.md), including persistent multi-bone IK, transient stretch, solved-angle correctives, cages, and pins. The [animation contract](animation.md) replaces provisional pose keys with the current typed workflow.

## Bone coordinates and evaluation

Bones share the document-local ID allocator with layers and geometry. Each bone stores a name, optional parent ID, local head position, rest angle, length, and optional pose-angle bounds. A root head uses document coordinates; a child head uses its parent's head coordinate system. The positive local X axis runs toward the tip. Positive rotation follows the canvas's downward Y axis.

Rest and posed frames are evaluated from roots toward descendants. A local frame is `translate(head) × rotate(rest_angle + pose_angle)`. The posed world frame is its parent's posed frame multiplied by that local frame. Bone scales and shear are not authored in M2. Rest frames use zero pose rotation; limits must include zero.

Skin matrices are `posed_world × inverse(rest_world)`. Artwork's full layer world transform is applied before the skin matrix. This retains nested, mirrored, and nonuniform artwork transforms without applying the layer transform twice. At the bind pose every skin matrix is identity.

Changing an attached parent's length moves child heads that were at its old tip. Offset child heads retain their authored positions. Reparenting preserves rest-space placement and orientation. Reparenting can change a posed result because it changes inheritance; perform setup edits in Setup mode.

Validation permits up to 512 bones and 64 hierarchy levels. It rejects cycles, missing parents, nonfinite transforms, zero-length bones, duplicate IDs, invalid pose references, and invalid limits. Bone lengths range from 0.01 to 10,000 document units.

## Pose controls and IK

FK edits local pose angles. Limits clamp these angles before evaluating frames. The two-bone IK command takes a child tip bone, a document-space target, a bend direction, and the current pose. The child head must be at its parent tip; offset joints support FK. Ancestor transforms remain in the solution.

The solver projects targets into the chain's reachable distance, computes an analytic two-link seed, and optionally performs 24 bounded coordinate-descent iterations when limits are active. Unreachable and coincident targets remain finite. Constraints can prevent a target from being reached; this solver does not claim to find a global constrained optimum. Root tips use FK in the canvas even when the two-bone IK tool is selected.

## Bindings and weights

Bindings belong to shape IDs. Linked shapes can share geometry and still have independent bone bindings and point weights. Independent duplication remaps weighted point references to the copied geometry IDs. Layer deletion removes its bindings, and undo restores the same references.

Rigid binding applies one bone's skin matrix to the full shape. Curves, strokes, paints, and nonuniform artwork transforms remain affine in this case.

Weighted binding stores an allowed-bone set and normalized positive influences for every anchor and handle ID. Automatic binding measures distance to rest-space bone segments and assigns up to four nearest influences using a softened inverse fourth-power falloff. The allowed set can be narrowed before recomputing automatic weights. Applying auto weights explicitly replaces manual corrections for that shape.

Manual correction adjusts a point's influences and can include adjacent handles for an anchor. Single-bone point binding is a normalized weight of one. Other weights are rescaled as the selected influence changes, and zero entries are removed. Editing a shape's weights does not change a linked shape's weights or shared geometry.

Line samples interpolate endpoint weights. Cubic samples interpolate anchor and handle weights with Bernstein coefficients. Skinning is applied to sampled original points, rather than warping cubic handles and treating the result as the original curve. Closed contours and compound holes remain separate. Sample spacing is bounded to roughly three document units, with a maximum of 8,192 steps per segment; adaptive screen-space refinement is later work.

Weighted strokes are expanded in their original local coordinate system, then deformed with the artwork. Expanded offsets use the nearest source-curve parameter's interpolated weights. This preserves nonuniform scaling better than multiplying a deformed centerline's stroke width by a single scale. Self-intersections and deep bends can still fold, and nearest-curve ties can create discontinuities. Corrective shapes and stronger deformation models remain later milestones.

Weighted gradients retain their rest-world paint coordinates. Rigid gradients follow the exact affine transform. Spatially deforming gradient coordinates is not implemented. Group clips remain in layer space and do not acquire a bone binding from a child shape.

## History, migration, and animation boundary

Bone properties, pose maps, keys, and shape bindings use reversible commands. Pointer transactions coalesce pose edits. Branch deletion removes descendants and cleans pose, key, and binding references; undo restores the preceding rig state. A weighted shape retains and renormalizes surviving influences, with a deterministic remaining-bone fallback if a point loses every influence. A rigid binding is removed when its bone is deleted.

M0 JSON and M1 schema-2 packages retain geometry and layer identities on migration. Their old arm becomes two editable bones with a `LegacySpatial` binding that retains the original analytic spatial weight field. Auto weights converts a chosen shape into editable point weights. Legacy spatial bindings are removed if either of their original bones is deleted. Migration allocates bone IDs above existing identities and does not modify source files.

M2 pose keys store a pose map at integer frame positions and use deterministic smooth interpolation of unwrapped angles. Scrubbing and playback evaluate runtime poses without writing to the document. This carries the existing preview workflow across to authored skeletons. Typed channels, graph curves, rational sample time, timeline selection and key movement, and PNG-sequence export are M3 work.
