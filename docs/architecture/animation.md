# Animation and export contract

M3 introduced typed animation in document schema 4. M4 extends it in schema 5 with the [character-control contract](character-controls.md), inside the unchanged version-2 `.riglab` ZIP container. The renderer, native canvas, picking, current-frame export, and PNG-sequence export evaluate the same authored scene at a requested sample time.

Schema 6 also resolves [M5 drawing exposures and styles](drawing-compositing.md). Styles provide paints before property sampling; held exposures gate cell visibility after character controls. Masks and blend modes are resolved by the shared display list. Onion skins are assembled only by the native editor and never enter export.

Schema 7 adds [M6 audio and mouth cues](production-media.md). Active cues override their switch choices after the existing drawing/control evaluation. Audio uses the same rational shot rate and half-open export range. MP4 wraps the existing frame exporter and mixes audio separately before encoding.

Schema 8 adds [M7 procedural motion](procedural-motion.md). Curve knots, quad corners, path progress, alternate branch choices, and boil amount are typed channels usable in shot tracks and actions. Springs and bodies replay fixed 120 Hz state; particles and boil use deterministic seeds. Bake converts supported sources into ordinary editable channels.

Schema 9 adds [M8A camera/depth channels](scene-camera.md). Channel-aware scalar interpolation preserves the numeric ranges for zoom, distance, and depth while retaining 0–1 bounds for existing weights. Scene projection follows the world-space rig/procedural evaluation; every output backend consumes the resulting display list.

Schema 10 adds [M8B video references and reviewed tracking](video-tracking.md). Reference frame selection maps shot time to packaged PNGs at the decoded rational rate and hides outside its trimmed interval. Preview-only references are editor-visible and omitted from output. Accepted samples can bake camera/quad-aware ordinary Linear position keys as one undo operation; pending/rejected gaps and stale source signatures block the bake.

Schema 11 added [M8C output defaults](color-formats.md), PNG16/linear OpenEXR sequences, and tagged output conversion after rendering. Color key interpolation and compositing retain the existing encoded sRGB semantics; output profiles do not reinterpret authored colors or invalidate pixel tracking.

Current schema 12 adds [UX2 layer transforms](../ui/transforms.md), including positive scale multipliers after rotation, pivot-compensated position keys, and atomic Auto-key/history semantics. Earlier matrices and tracks retain their values.

## Time and shot settings

`FrameTime` represents a frame position as a signed numerator divided by a positive denominator. Integer frames use denominator 1. Fractional samples are deterministic and do not depend on previous seeks. Interpolation computes the segment fraction from rational frame offsets, then evaluates its values in floating point.

A shot stores In, exclusive Out, and a rational frame rate. The default is `[0, 120)` at `24/1` fps: frames 0 through 119, exactly 120 images, with a duration of five seconds. Rates such as `24000/1001` and `30000/1001` are retained as ratios. Changing the frame rate retains key positions in frames and changes their duration in seconds.

Validation supports frame positions below 1,000,000 and rates from 1 to 240 fps. Trimming a shot does not delete off-range keys. A shortened timeline can be expanded again without losing animation.

Playback records an anchor frame and monotonic start instant. It derives elapsed whole frames from nanoseconds and the rational rate, rather than accumulating frame deltas. Looping wraps within `[In, Out)`; non-looping playback stops at Out minus one. Slow rendering can skip display frames while retaining the requested wall-clock speed. This is not a measurement of physical input latency.

## Typed tracks and keys

| Channel | Value | Meaning |
| --- | --- | --- |
| Bone angle | Angle in radians | Local pose rotation relative to the authored rest bone |
| Layer position | Two coordinates | Absolute local translation in the parent layer |
| Layer rotation | Angle in radians | Rotation relative to the authored local linear transform, around the local origin |
| Layer scale | Positive two-component multiplier | Rest linear matrix × animated rotation × local scale; default 1, range 0.001–1000 per axis |
| Group opacity | Scalar 0–1 | Compositing opacity of a group |
| Layer visibility | Boolean | Discrete layer visibility |
| Fill color | Straight RGBA 0–1 | Color of a solid-filled vector shape |
| Point offset | Two coordinates | Per-shape local delta for a persistent anchor or handle |
| Switch child | Optional node ID | One direct child of a switch group, or None |
| Action weight | Scalar 0–1 | Influence of a placed action clip |
| Pin position | Two coordinates | Document-space pin target before animated root motion |
| Mesh vertex | Two coordinates | Layer-local offset from a cage vertex's rest position |
| IK position | Two coordinates | Document-space chain goal before animated root motion |

Tracks and keys use the shared monotonic entity-ID allocator. Each target has at most one track, with sorted unique frame positions. Validation rejects missing targets, incompatible value types, invalid identities, nonfinite values, and duplicate frames. Limits are 10,000 tracks, 10,000 keys per track, and 100,000 keys in total, subject to the existing project-size limits.

Each key owns the interpolation toward its next key: Step, Linear, Smooth, or Bézier. Smooth uses cubic ease-in/ease-out with zero endpoint slopes. Bézier adds ordered normalized time handles and bounded ease-value handles, as defined in the character-control contract. Boolean and choice channels require Step. Numeric samples before the first or after the last key hold the endpoint value. At an exact key time the authored key value is returned.

Angle tracks default to unwrapped interpolation, retaining intentional multiple rotations. Shortest rotation is an explicit track setting. Bone limits clamp evaluated bone angles; they do not rewrite key values. Color interpolation operates on the stored straight sRGB components; M8C converts completed images for tagged output; wider-gamut authoring and linear-light interpolation remain future work.

## Frame evaluation and transforms

Evaluation clones the scene-node tree and returns a bone-pose map, per-shape geometry overrides where needed, resolved controllers, and diagnostics. It borrows the document's remaining geometry and asset inventories; it does not copy image payloads into a new project on each frame. M4 orders tracks, action mixing, IK, correctives, skinning, cages, pins, and drawing through one evaluator. Evaluation never writes to authored geometry, animation, saved-state history, or IDs.

A root-layer transform applies to the whole scene, including the rig. If its animated motion relative to the base root is `D`, the skin matrix for a bound shape is `D × skin × inverse(D)`. Applying that matrix to the animated layer world transform yields the same result as applying `D` after skinning. Bone overlays and IK targets use the corresponding scene/document conversion. This keeps root motion, bound artwork, controls, picking, and export consistent even with a nonuniform base root transform.

Other layer position and rotation channels retain their local layer meaning. Setup hierarchy changes can alter inheritance across an existing animation; reparenting preserves the rest placement, not every animated world-space trajectory.

## Commands and editing policy

Insert/upsert, movement, duplication, deletion, interpolation changes, rotation-path changes, and shot settings use reversible commands. Upserting retains the existing key ID. Duplication allocates fresh IDs; undo/redo retain those allocated identities. Bone and layer deletion remove dependent tracks, and undo restores them. Layer duplication remaps its property tracks and allocates new track/key IDs.

Multi-key operations are atomic. A move or duplicate that collides with another key in the same track fails without partially changing other tracks. Negative or out-of-bounds destinations also fail. Removing the last key removes the empty track and returns evaluation to the authored base value.

With Auto-key on, posing or changing an animated layer property inserts or updates keys at the current frame. A newly created track gets a base-value anchor at the shot's In frame when its first requested key is elsewhere. With Auto-key off, posing updates keys that already exist at the current frame; otherwise the editor asks the animator to insert keys or enable Auto-key. Explicit Key pose and Key channel here insert keys in either state. There is no unsaved, invisible preview-pose override.

[UX4 timeline and curve editing](../ui/timeline.md) groups channels by object/controller and supports single/add/toggle/marquee selection, group summaries, snapped delta dragging, Alt-drag duplication, numeric offsets, deletion, interpolation, scrubbing and time fit/zoom. Value graphs edit one key’s time and selected component atomically; the easing view edits normalized shared handles. Pointer edits preview without authored mutation and commit once on release; Escape cancels. Collisions, locks and invalid destinations preserve the existing animation. Timeline keyboard actions follow focus.

## Migration

M0 and M1 projects first retain their established geometry and spatial-weight migration. M2 pose snapshots become one typed angle track per existing bone, with stable newly allocated track/key IDs. Missing entries in sparse M2 snapshots retain M2's zero-angle meaning. Smooth, unwrapped interpolation preserves the preceding preview behavior. Normal migration clears the old pose-key strip after conversion and does not modify original files. Older raw in-memory pose-key APIs remain for regression fixtures; typed tracks are the native M3 workflow.

## PNG sequences

Export takes a validated document snapshot once, then samples each integer frame in `[In, Out)` through the same frame evaluator as preview. CPU and GPU are selectable. Dimensions are 1–4096 pixels per side. The scene fits the requested dimensions with preserved aspect ratio; remaining margins are transparent or opaque white according to the export setting.

A job creates a new output directory and refuses an existing destination. Frames are named by their absolute shot positions, for example `frame_000000.png` through `frame_000119.png`. The final `sequence.json` records project identity, frame range/count, rational fps, dimensions, alpha choice, renderer, and filename pattern. It is written after all frames succeed and serves as the completion record.

The native worker reports progress without blocking editing. Cancellation is checked between frames and after each write. Failure or cancellation removes only the job's recorded files and attempts to remove its directory; unrelated files and pre-existing destinations are retained. Closing the app during export requests cancellation and waits for the worker's cleanup before running the normal unsaved-project close guard. A process crash can leave an incomplete directory without a completion record; export resume is not implemented.

A sequence contains at most 10,000 frames per job. Character controls, drawing exposures, and mouth cues use this same export path. Invalid intermediate deformation samples abort the job and trigger cleanup. M6 adds a separate video adapter and batch queue; the PNG job contract remains unchanged.
