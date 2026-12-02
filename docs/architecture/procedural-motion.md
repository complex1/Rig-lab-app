# Procedural motion contract (M7)

M7 adds nine bounded control families to the Rust editor. They use document schema 8, reversible editing commands, normal animation tracks, and the shared evaluator used by canvas, picking, PNG, and MP4 export. This is an independent implementation of familiar animation workflows; full Moho behavior parity remains a later audit.

## Authoring workflow

Open `output/m7-motion.riglab`, then choose **Animate → Motion** (or **Rig → Deform**). The four tabs are Deform, Rigs / shapes, Motion, and Particles. Choose a layer in Layers for new layer controls, or choose a bone for angular dynamics. Existing controls appear in the selected tab.

Setup edits defaults. Animate keys curve knots, quad corners, path progress, alternate branch selection, and boil amount. Auto-key and explicit Key buttons follow the existing animation policy. Numeric coordinates use layer or parent units as described below. Curve knots, quad corners, and emitter origin have draggable canvas handles. Escape cancels an active drag; undo and redo retain stable identities.

Global simulation settings are authored parameters, rather than per-frame keys. Animate an emitter's ordinary group transform to move its particle system. Export uses artwork without editor handles.

| Control | Implemented behavior | Boundary |
| --- | --- | --- |
| Curver | A straight rest axis maps onto an arc-length sampled cubic; normal width and fit/preserve-distance modes | One vector shape per controller; no automatic centerline extraction or raster curver |
| Perspective quad | A homography maps a local rectangle onto a convex four-corner quad | Vector and PNG image layers; no concave, crossed, or collapsed quads |
| Alternate rig | Captured direct-child branches store bone pose defaults and subtree bindings; Step keys select a branch | Shared bone hierarchy; separate bone sets and interpolation between rigs are deferred |
| Shape combination | Ordered union, intersection, A-minus-B, and XOR on closed sibling vector sources | Polygonal result, no nested combination feedback or live output deformation |
| Path follower | Arc-length position, tangent alignment, local angle/offset, optional wrap at progress 1 | Sibling target/guide; no follower chains or nested position drivers |
| Bone dynamics | Damped angular springs driven by authored targets, parent angular acceleration, gravity, and bone limits | Excludes IK chains and their ancestors; parent spring solutions are not recursively coupled |
| Physics body | A point mass drives the layer origin with initial velocity, gravity, wind, drag, and floor bounce | Parent-space floor only; no body-to-body collision, torque, joints, or rigid shape contacts |
| Particles | Seeded circle births with spread, velocity cone, gravity/wind, drag, lifetime, radius variation, and alpha fade | No image instancing, fluids, inter-particle collision, or particle force graph |
| Line boil | Seeded held anchor offsets with coherent adjacent handle movement; keyed amount | Local point jitter, not a complete brush or drawing-replacement system |

## Coordinate spaces and evaluation

The authored document remains immutable during evaluation. A frame owns temporary node transforms, pose/binding overrides, point overrides, curve/quad maps, Boolean paths, and particle samples. Assets are borrowed from the document. No evaluation allocates persistent IDs, writes history, or edits source files.

1. Apply linked styles; sample shot tracks and action clips.
2. Apply selected alternate-branch pose defaults and captured subtree bindings. Shot/action bone channels override those defaults.
3. Apply ordinary property channels and point offsets; clamp angles and solve IK.
4. Replay bone dynamics and point masses. Resolve angle-driven corrective deltas, then local line boil.
5. Resolve mesh, pin, switch, drawing exposure, and mouth-cue state.
6. Resolve curver/quad parameters, path followers, Boolean outputs, particles, and alternate branch visibility.
7. Render or pick evaluated geometry. Vector deformation order is skin → cage → curver → quad → pins. Clips, masks, blends, and group opacity use the shared display list.

Curvers and quads operate in the affected shape's local coordinates after skin/cage deformation. Curve mapping uses 128 arc-length intervals. Flattening uses 0.15 scene-unit tolerance; post-deformation edges are subdivided to about two scene units before warping. These are bounded scene-space approximations, not adaptive screen-space error guarantees.

Perspective PNGs are inverse-mapped into a temporary premultiplied raster at one pixel per layer unit, with bilinear texture sampling and four subpixel coverage samples. The same raster feeds CPU and GPU display lists. Projected bounds may not exceed 4096 layer pixels per side. Large zooms can expose this sampling resolution; general raster meshes and filtering improvements remain open.

Boolean source paths are fully evaluated in document space, normalized by their fill rules, and combined through pinned `i_overlay` 9.2.0. Inputs are limited to 20,000 flattened vertices each and outputs to 50,000. Output paint is copied from the first source when created; source artwork stays editable. Sources/output must be distinct siblings. Generated outputs cannot own skinning, point channels, cages, pins, curve/quad/boil deformation, or position drivers. Deform the inputs instead. Disabling a combination hides its generated result. Deleting the result removes the generated layer and restores ordinary source visibility. Deleting an input also removes dependent generated results; undo restores the entire combination. Locked results protect this dependent delete.

Path progress runs from 0 to 1 along the flattened guide. Tangents and offsets are expressed in the shared parent's coordinates. Tangent alignment composes with the target's authored/animated linear transform. Physics uses that same parent space, treating translation as the mass center; center the artwork around its local origin. Physics rejects position tracks/actions while enabled. A path follower owns evaluated position while enabled; ordinary position keys resume after it is disabled.

Alternate rigs gate child visibility and replace the selected branch's default bindings with captured ones. Capture stores the current evaluated pose and Setup bindings; a group cannot also be a switch or drawing layer. Branch deletion prunes captures and invalid choice keys. Deleting a bone prunes captured pose/binding references; undo restores the original capture.

## Deterministic simulation and seeds

Angular springs and point masses replay from the shot's In at a fixed **120 Hz**. Fractional ticks interpolate adjacent simulated states. Playback order, random seeks, export, and save/reopen use the same calculation. There is no mutable playback cache. Simulation is limited to **60 seconds from In**, with at most 16 dynamic bones and 32 bodies. Longer procedural samples fail with a diagnostic. Bake within the supported interval to retain editable motion.

Springs use semi-implicit integration, bounded angular velocity, damping, local limits, target stiffness, and parent acceleration. Bodies use semi-implicit integration and exponential drag; the floor tests origin plus radius. Moving shot In restarts these simulations from authored defaults.

Particles use analytical trajectories, seeded hashes, and births inside `[start,end)`. Rate is 1–120 per second, lifetime 0.05–10 seconds, and rate × lifetime may not exceed 512. At most 16 emitters are supported. The seed controls the pattern independently of controller IDs, so copies retain the pattern. Line boil hashes seed, held frame tick, and anchor ordinal; deep copies preserve the pattern, and adjacent handles share each anchor's displacement. Topology changes may change anchor ordinals.

## Baking and history

Bake evaluates the original source first, builds an independent result, and installs it as one reversible command. It writes ordinary integer-frame keys and disables the selected driver. Undo restores the previous document graph, channels, and settings; allocated IDs remain reserved.

| Source | Baked result |
| --- | --- |
| Dynamics | Bone angle keys |
| Physics | Local layer position keys |
| Path follower | Local position and unwrapped rotation keys |
| Line boil | Point-offset keys, retaining existing animated offsets and separate correctives |
| Particles | Editable actor groups with circle artwork, visibility, position, and opacity keys |
| Shape combination | Static editable vector at the current frame; original sources retained and hidden |

Bake range is `[In,Out)`, **1–600 frames**, within ordinary track/package budgets. Additional limits are 250,000 node-frame samples, 2,000,000 authored point-frame samples, 100,000 boil keys, and 200 particle actors/100,000 particle keys. An invalid or excessive bake rolls back without changing source data. Simulation bakes match integer-frame samples; interpolation between baked keys approximates the original procedural subframes. The disabled driver affects the whole shot; outside the chosen bake range, existing tracks or endpoint holds apply. Review the range before saving.

Curver/quad parameters and rig choices already have editable tracks. Static Boolean conversion samples only the requested current frame. It is not a topology-changing animation bake.

## Storage, validation, and scope

The nine maps live in `Document.motion`. Every control shares the monotonic document ID allocator. Controller references and keys are remapped during layer copies and pruned with structural deletes. Undo restores references and exact authored identities. Incompatible owners, feedback, nonfinite settings, malformed quads, unsupported IK conflicts, and excessive live-particle counts fail validation. A keyed invalid quad/curve sample rolls back that edit; an invalid interpolated sample reports an evaluation/export failure with existing export cleanup.

Schema 1–7 fixtures migrate without modifying their originals; schema 7 receives an empty motion collection. ZIP container version 2, source/resource hashes, atomic saving, fingerprint conflict detection, and recovery generations retain their existing contracts.

The example retains the M6 courier, audio, mouth cues, and hidden drawing/compositing studies, adding original M7 artwork. Physical tablet input, IME, VoiceOver, gesture feel, device audio sync, production-size performance, and detailed Moho matching remain open. M8 extends scene/live workflows after this foundation.

Reference intent: [official Moho features](https://moho.lostmarble.com/pages/features). Polygon implementation: [pinned iOverlay source](https://github.com/iShape-Rust/iOverlay/tree/955096214d8c0d54bcd4a650ab0b117be9928018). Exact new dependency notices are retained in [the M7 inventory](../../third_party/m7-notices.json); the application source remains private.
