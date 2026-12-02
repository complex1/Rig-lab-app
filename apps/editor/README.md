Version **0.34.0** adds direct drawing keys, bracket sizing, a searchable command finder, a simpler Properties panel and separate views for reusable actions and placed clips. Press **F1** for shortcuts or **Command+/** to find a tool or command. [Workspace manual](../../academy-website/dist/manual/workspace.html).

The persistent workspace was introduced in **0.31.0 W1**. See the [persistent workspace guide](../../docs/ui/persistent-workspace.md) and [refactoring checklist](../../docs/refactoring/checklist.md). Earlier page-based navigation in the historical notes below now maps to named panels in the Window menu. The engine/document format stays at schema 20/container 2.

Version **0.33.0 (W2)** adds tabbed dock groups for all feature panels, stable canvas scale during resizing, Standard/Drawing/Rigging/Animation/Delivery layouts, named saved layouts and offscreen floating-window recovery. Choose **Window → Workspace layouts**, drag a tab or resize handle, and use **Fit / Home** to refit deliberately. [Workspace guide](../../docs/ui/stable-layout.md).

Version **0.32.0** bundles the new offline learning website. Choose **Help → Learning Academy** for the landing page, User Manual and eight-level Animation Academy, or open [the local HTML](../../academy-website/dist/index.html). Native practice downloads, current annotated screenshots, full-text search and browser-local progress work offline.

# Rig Lab editor

SC1 in **0.30.0** adds [3D scene controls](../../docs/ui/spatial-scenes.md): X/Y plane rotation, a tilt widget, cubes and reviewed geometry-only OBJ import, shared camera/depth/clipping, visible-surface picking, materials and animated focus. Open [Depth Studio](../../output/sc1-depth-studio.riglab), then Scene → Camera → 3D scene. Current schema **20**, container **2**. Both display backends use the same CPU depth prepass at the document canvas resolution (up to 2048×2048); this is a bounded scene workflow rather than a GPU modeler. [Contract](../../docs/architecture/spatial-scenes.md) · [Results](../../docs/research/sc1-results.md). The workflow refactor is the current priority.

TR1 in **0.29.0** adds [rotation/scale and planar tracking](../../docs/ui/tracking-expansion.md): versioned region samples, confidence/occlusion diagnostics, canvas/numeric corrections, stage candidate previews and camera-aware attachment baking. Open [Surface Studio](../../output/tr1-surface-studio.riglab), then Scene → Tracking. Bakes write ordinary transform/perspective channels with one Undo. [Contract](../../docs/architecture/tracking-expansion.md) · [Results](../../docs/research/tr1-results.md). TR1 introduced schema **19**, container **2**. Generated-footage accuracy is checked separately from production-footage acceptance. SC1 3D scene controls is now available.

MD1 in **0.28.0** adds [media expansion](../../docs/ui/media-expansion.md): broader audio formats, embedded original sources, Stop/Review/Insert voice takes, phonetic mouth timing with mapping/preview/Apply, and nested/masked/ZIP PSD imports. Open [Dialogue Studio](../../output/md1-dialogue-studio.riglab). Use Animate → Audio for clips, Lip sync or Record; Draw → Assets reviews PSDs. [Contract](../../docs/architecture/media-expansion.md) · [Results](../../docs/research/md1-results.md). MD1 introduced schema **18**, container **2**. Broader decoding uses installed FFmpeg; local recognition uses optional Rhubarb. Microphone hardware acceptance remains separate.

E1 in **0.27.0** adds [layer effects](../../docs/ui/effects.md): ordered blur, drop shadows and color adjustments, animated parameters, luminance masks and Full/Draft/Bypass preview quality. Open [Light & shade](../../output/e1-light-and-shade.riglab), then Draw, Animate or Scene → Effects. Exports always use Full. [Contract](../../docs/architecture/effects.md) · [Results](../../docs/research/e1-results.md). E1 introduced schema **17**, container **2**.

C1 in **0.26.0** adds [character workflows](../../docs/ui/character-workflow.md): complete rig files, independent alternate skeleton sets, isolated action editing, clip arrangement and reviewed bone-motion retargeting. Open [Character Studio](../../output/c1-character-studio.riglab). Use Rig → Characters for the library, Animate → Actions for local action drafts and the timeline's Actions mode for clip ranges. [Contract](../../docs/architecture/character-workflow.md) · [Results](../../docs/research/c1-results.md). Schema **16**, container **2**.


Version **0.23.0** builds on the Graphite UI foundation: five task workspaces, shared components and 44 original outline icons, a tool rail, docked inspectors, a searchable/collapsible layer hierarchy, and a unified keyframe/curve timeline. Existing M0–M8C workflows remain available; D2 introduces schema 13 for editable raster tiles. The user has prioritized the [complete feature expansion program](../../docs/plan/feature-expansion.md), beginning with drawing.

D4 adds [editable text](../../docs/ui/editable-text.md): font selection, shaped Unicode/fallback, wrapping/alignment/spacing, reviewed text previews, missing-font feedback and reversible outline conversion. Schema 14 keeps source and portable glyph caches; container 2 remains unchanged. [Type Studio](../../output/d4-text.riglab) · [Results](../../docs/research/d4-text-results.md).

D3 adds [fill and topology](../../docs/ui/fill-topology.md): vector region previews, incremental pixel buckets, cubic/line splits, point deletion, anchor snap, join/weld/repair and explicit cleanup of dependent point animation. Weighted/alternate bindings follow the new point inventory. Schema 13/container 2 remains unchanged. [Topology Studio](../../output/d3-topology.riglab) · [Results](../../docs/research/d3-results.md).

D2 adds [raster painting](../../docs/ui/raster-painting.md): editable tiled pixel layers, paint/eraser, pressure width, hardness/flow, procedural textures and stroke blending. Pending pixels stay out of saves/exports; one stroke is one tile-based undo. New projects use schema 13/container 2, with older projects migrated on open. [Paint Studio](../../output/d2-paint.riglab) · [Results](../../docs/research/d2-raster-results.md).

D1 adds [round vector ink](../../docs/ui/brushes.md): tablet/touch pressure, minimum width, response, smoothing, end tapers and mouse fallback. Ink becomes ordinary filled geometry with existing undo, rigging, storage and export. Physical tablet acceptance remains open. [Results](../../docs/research/d1-brush-results.md).

UX6 adds [consistent property forms](../../docs/ui/properties.md) with shared responsive rows, explicit units, degree display for motion angles, summaries and advanced disclosures. Camera, motion, controls, audio, tracking and output panels retain their validated commands and keying behavior. [Results](../../docs/research/ux6-results.md).

UX7 adds [asset and audio context](../../docs/ui/assets-audio.md): Project/Starters/Library thumbnails, staged import reviews, embedded-source summaries, trimmed waveform cards and waveform/cue seeking. Open [Media Studio](../../output/ux7-media.riglab) in Draw → Assets or Animate → Audio. [Results](../../docs/research/ux7-results.md).

UX8 adds [delivery history](../../docs/ui/delivery.md), per-job snapshot summaries and review of saved images/movies. Direct frame/sequence exports and render queues retain outcomes across relaunch. [Results](../../docs/research/ux8-results.md). Keyboard/accessibility coverage and physical input acceptance remain tracked alongside feature development.

The [0.19.1 Layers repair](../../docs/ui/layers.md) adds drag/drop grouping/reordering, Cmd/Shift multi-selection and atomic bulk deletion. Visibility controls use the current authored frame state and stay clickable at deep nesting. [Results](../../docs/research/layers-results.md).

UX5 adds [drawing and point workflows](../../docs/ui/drawing.md): tool-specific options, constrained/centered shapes, amber pending paths, retained drafts across workspaces/project tabs, distinct anchors and handles with guides, numeric local coordinates, and temporary point-drag previews with atomic undo. Held-cell and blank exposure states explain reuse and independent duplication. [Results](../../docs/research/ux5-results.md).

UX4 adds [grouped timeline and curve workflows](../../docs/ui/timeline.md): layer/bone/camera/controller groups, shared search, marquee selection, collapsed-group key summaries, precise move/duplicate operations, time zoom and fit, and a curve-side channel browser. Value curves support direct key time/component editing; normalized segment easing retains shared Bézier handles. Pointer gestures preview before one undoable commit, with collisions/locks rejected atomically. Timeline keyboard actions follow focus, including safe key deletion in Setup. [Results](../../docs/research/ux4-results.md).

UX3 adds a [guided rigging workflow](../../docs/ui/rigging.md): Rig → Skeleton → Binding → Test pose. Binding is now a focused inspector with explicit allowed bones, branch selection, staged automatic-weight replacement and normalized point percentages. Test pose provides temporary FK bends through canvas drags and angle controls without changing the project. Continue to Animate to author ordinary keys. Reset skeleton pose now writes explicit zero-angle keys, respecting Auto-key. The drawing panel’s point-edit action opens the actual Points tool. [Results and checks](../../docs/research/ux3-results.md).

[UX2 selection and transforms](../../docs/ui/transforms.md) adds Move (G), Rotate (R), Scale (S), explicit Select (V) and Points (A), numeric properties, Local/World gizmo axes, pivots, snapping, and ordinary scale tracks. Setup edits rest matrices; Animate writes keys through Auto-key. Try [Transform Studio](../../output/ux2-transforms/ux2-studio.riglab) at frame 40 with the parcel selected. [Verification](../../docs/research/ux2-results.md).

F1 adds the [frame-by-frame workflow](../../docs/ui/frame-by-frame.md) in **0.24.0**: exposure-sheet columns/ranges, copy/repeat, independent cells, holds/blanks, exposure-only ripple, magnetic onions and view-only Shift & Trace. Open [Timing Studio](../../output/f1-timing.riglab) and choose Draw → Drawing → Exposures, or the timeline's Exposures mode. [Contract](../../docs/architecture/frame-by-frame.md) · [Results](../../docs/research/f1-results.md). R1 raster deformation now extends this workflow.

R1 adds [raster mesh deformation](../../docs/ui/raster-deformation.md) in **0.25.0**: source/UV topology, bone weights, pins, cancellable pose previews and ordinary animation channels for paint layers and imported images. Select an image/paint layer, choose **Rig raster mesh**, then use Setup for source topology and Animate for posing. Open [Woven Motion](../../output/r1-woven-motion.riglab). Schema 15/container 2 migrates earlier projects without changing their sources. [Contract](../../docs/architecture/raster-deformation.md) · [Results](../../docs/research/r1-results.md).

## Find a tool

| Workspace | Inspector tabs |
| --- | --- |
| Draw | Drawing, Assets, Properties |
| Rig | Skeleton, Binding, Controls, Deform |
| Animate | Properties, Actions, Motion, Audio |
| Scene | Camera, Tracking |
| Deliver | Output, Render queue |

File/Edit/View/Help contain global commands. The tool rail and canvas header show tool/view context. Setup and Animate modes remain explicit, and Auto-key is visible beside playback. Project tabs stay separate from workspace navigation. **Help → UI components & icons** opens the live style library; Help also contains workflow/shortcut guidance and project/import information. View → Reset workspace layout restores standard sizes.

Read the [design system](../../docs/ui/design-system.md), [workflow guide](../../docs/ui/workflows.md), and [UX1 results](../../docs/research/ux1-results.md). Existing milestone CLI panel flags route into the new inspector; earlier technical guides describe the retained controls with their older panel names. Native launch examples: `--workspace animate`, `--workspace rig`, `--style-guide`, `--window-size 1040 700`. Workspace/page/mode and panel sizes are UI preferences, separate from authored projects.

## Build and run

From the repository root:

```sh
./scripts/editor run --release --locked
./scripts/package-editor
open "output/Rig Lab Editor.app"
```

The launcher selects the isolated Rust 1.95.0 toolchain without changing the system Rust installation. The compiled app runs without Cargo. The bundle is signed for local Apple Silicon development; distribution packaging and other platforms remain later work.

## Rig imported artwork

1. Open SVG or an existing `.riglab` project. The original courier opens by default with an editable two-bone arm.
2. Enter Setup, select Skeleton, and choose New root. Drag from a bone's head toward its tip. Keep that bone selected and use Draw bone again to create a child attached to its tip. Hold Alt to draw another independent root.
3. Select a bone in the list or canvas. Rename it, adjust its head, length, and rest angle, or choose a parent in the inspector. Reparenting retains its rest placement. Snap head to parent tip attaches an offset joint for two-bone IK. Changing a parent's length moves attached child heads.
4. In Layers or on the canvas, select a vector shape. The selected bone is retained separately. Use Rigid to bone for a rigid part, or choose an allowed-bone set and Apply auto weights for flexible artwork. All bones selects the complete set. Applying auto weights replaces this shape's manual weights.
5. Select Point weights and click an anchor or handle. Adjust its normalized influence sliders, optionally including adjacent handles, or assign 100% to a selected allowed bone. The overlay colors points by the selected bone's influence. Weights can be inspected and corrected in Setup or Animate.
6. Enter Animate. Choose FK tip or Two-bone IK and drag a bone tip, or use the FK inspector slider. Root tips use FK. Two-bone IK requires a connected parent/child pair and supports reverse bend, unreachable targets, and rotation limits.
7. Save the `.riglab` project. Bone hierarchy, bindings, point weights, pose, and preview keys are included in normal saves and recovery.

Deleting a bone branch removes its descendants and cleans dependent bindings and keys. Undo restores the preceding rig. A weighted shape retains normalized surviving influences when possible; a rigid shape becomes unbound when its bone is removed.

Legacy M0/M1 projects retain their original analytic spatial weights as a compatibility binding. Apply auto weights converts a selected legacy shape to editable point weights. Original files remain unchanged by loading and migration; migrated projects use Save As.

## Edit the scene

In Setup with Points (A) active, select a shape and drag its points. Anchors are squares and handles are circles. Anchors move their adjacent handles; Alt moves a point independently and displays its ID.

Layers support groups, copies, linked copies, ordering, reparenting, visibility, locking, naming, and deletion. Copy creates fresh geometry identities; Link shares geometry while retaining independent style, placement, and bone weights. Locked ancestors prevent artwork edits, and a locked alias protects shared geometry.

Layer transform exposes numeric placement, rotation, scale and pivots in Setup/Animate; the parent disclosure changes the destination group in Setup. Reparenting preserves world-space placement. Solid fills and group opacity are editable. Canvas zoom and pan remain available; F fits the scene.

Pointer drags commit as one undo entry. Escape cancels an active edit. Cmd+Z and Cmd+Shift+Z undo and redo. Deletion and undo preserve original identities and required resources.

## Animate a shot

Shot settings define In, exclusive Out, rational fps, and canvas dimensions. The default `[0, 120)` at 24 fps is five seconds and exports exactly 120 frames. Out is not an exported frame. Keys outside a trimmed range remain in the project.

Enter Animate and leave Auto-key ON to pose FK/IK or edit layer properties at the current frame. Key pose (K) records the complete skeleton pose. With Auto-key OFF, pose edits require existing keys at the current frame; use K first or turn Auto-key on. All authored pose changes are represented in saved tracks.

Select a timeline row to inspect its value. Shift-click selects multiple keys. Drag selected keys to move them, or Alt-drag to duplicate; the Snap control chooses the frame grid. Numeric Offset with Move or Duplicate applies an exact offset. Delete keys removes the selection. Destination collisions cancel the operation without overwriting another key. Escape cancels a key drag.

The interpolation selector applies Step, Linear, Smooth, or Bézier to selected keys' outgoing segments. Visibility and switches are Step-only. Angle tracks offer Unwrapped or Shortest rotation in the Animation inspector. Unwrapped preserves intentional full rotations.

Select artwork and expand Add layer channel to animate its position, local rotation, visibility, group opacity, or solid fill. Selecting an existing channel opens it. Key channel here inserts a key at the current frame. The inspector and ordinary supported layer controls show the evaluated values in Animate.

Play, Loop, first/last frame, the frame number, and the ruler control navigation. Left/Right steps one frame; Shift steps ten. Home/End goes to the range boundaries. Space toggles playback. Playback and seeking sample the shot without changing authored data.

## Scene and camera (M8A)

Open `output/m8a-camera.riglab` and choose **Scene → Camera** in the project bar. Enable camera in this project controls shot output. In Animate, edit pan, zoom, roll, distance, or plane depth using Auto-key, or press Key camera at this frame. The four camera channels and each configured depth channel use the normal timeline, graph editor, actions, save/recovery, and undo. Setup edits defaults in world view.

Each root-level layer/group forms a plane; descendants share its depth. Use selected layer's plane finds the corresponding root child. Add depth controls, then edit Z. Positive is farther away, negative is nearer. Draw distant planes first sorts far to near while preserving authored order at equal Z. Keep size at neutral camera preserves the layout at pan 0, zoom 1, roll 0, distance 1000; camera pans then produce parallax.

Camera view supports projected selection. Enable Drag canvas to pan camera for direct camera movement. Pan drags respect Auto-key and commit as one undo operation; Escape cancels. Turn Camera view off to manipulate artwork and rig handles in world coordinates. Animate exports retain the authored camera even in world edit view; Setup Frame image remains a setup snapshot.

This is a front-facing 2.5D model. Root clips/masks must move inside a plane group; Boolean inputs/results must share a plane. The [scene/camera contract](../../docs/architecture/scene-camera.md) explains projection, ranges, key behavior, and limitations. The video/tracking workflow below builds on this projection model.

## Color and image output (M8C)

Open `output/m8c-color.riglab`, choose **Deliver → Output**, and inspect frame 46. Project defaults choose sRGB or Display P3 and PNG8, PNG16, or float32 OpenEXR. Frame image uses those defaults; Export sequence and Media → Render queue provide per-job overrides. Defaults are undoable and saved/recovered. Older projects retain byte-compatible untagged PNG8 output until changed.

Tagged sRGB PNG uses an sRGB chunk; Display P3 PNG converts the completed image and embeds an ICC profile. PNG stores straight RGBA. EXR stores linear premultiplied RGBA with D65 chromaticities and uncompressed scanlines. The canvas, colors, keys, and compositing remain 8-bit encoded sRGB SDR. Higher-depth files do not add source precision, HDR, wide-gamut authoring, or linear-light blending. Profile-aware viewers should preserve appearance; calibrated monitor proofing is not included.

Standalone PNG imports normalize supported RGB/grayscale ICC profiles into 8-bit sRGB, preserve alpha, and clip out-of-gamut values. Palette/gray/RGB/RGBA and 8/16-bit input are supported. Untagged input is assumed sRGB; unsupported or unreadable color metadata gives a diagnostic. Existing packaged assets, SVG-embedded images, PSD, and video keep their preceding color interpretation. Original files remain unchanged.

MP4 uses its fixed opaque sRGB pipeline with BT.709 primaries/matrix, sRGB transfer, and limited-range YUV; PNG/EXR settings apply to image sequences. CLI image export accepts `--format png8|png16|exr32` and `--profile legacy|srgb|display-p3`. Batch JSON can add `"color":{"profile":"DisplayP3","format":"Exr32"}` to a `"kind":"Png"` image job. Read the [contract and complete limits](../../docs/architecture/color-formats.md) and [results](../../docs/research/m8c-results.md).

## Video references and reviewed tracking (M8B)

[TR1 region tracking](../../docs/ui/tracking-expansion.md) now adds rotation/scale and planar analysis, four-corner review/correction, candidate previews and camera-aware transform/quad attachment. The following paragraphs describe the original Point mode.

Open `output/m8b-tracking.riglab`, choose **Scene → Tracking**, and inspect **Review / bake** at frame 46. The example has a fully reviewed attachment, five corrected occlusion samples, ordinary baked position keys, and a separate pending analysis. The original footage is generated for this example; its accuracy does not establish performance on production footage.

On **Reference / analyze**, set source In seconds, duration, and maximum dimensions, then import a local video at the current timeline frame. The initial decoded rate follows the shot up to 60 fps. FFmpeg must be installed externally; `RIG_LAB_FFMPEG` can select it. The app snapshots silent PNG frames into the project and leaves the movie unchanged. Imports support up to 240 decoded frames, 10 seconds, 1280×720, 1–60 fps, and bounded resource budgets. Set start and decoded source In/Out to retime/trim. Reference only (omit in exports) defaults on; disable it to include footage in PNG/video/batch output. The reference is hidden outside its interval.

Choose an analysis range, seed frame, and source-pixel point, or enable canvas seed picking. Choose a textured detail, patch radius, and search radius; Analyze creates a draft with every sample Pending. The fixed grayscale template estimates translation only. Inspect scores and the trail, correct X/Y where needed, and explicitly accept or reject samples. A correction resets its sample to Pending. Bulk acceptance applies only to pending samples above the chosen score. CSV export preserves scores, states, and corrections.

On **Review / bake**, select an unbound attachment layer/group, choose the range and offset policy, and bake. Every integer sample must be accepted; stale timing/source signatures and unreviewed gaps block the operation. The baker accounts for source quad/placement, camera/depth, and target parent coordinates. It writes ordinary Linear position keys as one undo step, preserving keys outside the range. Moving the reference or changing camera/parent animation afterward requires another bake. Baked keys remain after removing the source.

Analysis/import work runs outside the UI thread. Results wait for the origin project tab; cancelling or closing that tab discards pending results. Read the [guide and limits](../../docs/architecture/video-tracking.md) and [results](../../docs/research/m8b-results.md). Launch with `--tracking` or `--tracking-tab 1`; run `--verify-tracking output` for the M8B-only audit after the M8A fixture exists.

## Procedural motion (M7)

Open `output/m7-motion.riglab` and choose **Animate → Motion** in the project bar. Deform creates a curve deformer or perspective quad on the selected layer. Setup edits defaults; Animate keys the four knots/corners using Auto-key or explicit Key buttons. Drag the visible canvas handles for direct placement. PNG images support the perspective quad; curvers currently deform vectors.

Rigs / shapes captures direct-child rig branches with their current evaluated bone pose and Setup bindings. Select or key the active branch. Shared bone hierarchy remains fixed. Boolean controls combine closed sibling shapes with union, intersection, A-minus-B, or XOR. Edit the source shapes, change the operation, or convert the current result into a static editable path. Delete generated result preserves the original sources.

Motion adds path following to a layer using a sibling vector guide, angular dynamics to a bone outside IK chains, point-mass physics to a layer origin, or held line boil to vector points. Path progress and boil amount are keyable. Physics uses parent-space velocity, gravity, wind, drag, and a floor/radius contact; center the artwork around its local origin. Bodies do not collide with each other.

Particles creates a dedicated emitter group with seeded circle births, spread, cone, lifetime, radius, drag, gravity/wind, and fade. Moving or keying the ordinary group transform moves the system. At most 512 particles may be live per emitter.

Bake writes editable integer-frame keys and disables its procedural source. Dynamics writes angles; physics/path write layer channels; boil writes point offsets; particles become editable actor groups. The range is exclusive Out and limited to 600 frames plus scene/key budgets. Undo restores the source. Simulations replay at 120 Hz from shot In for up to 60 seconds. Baked subframes interpolate between integer samples, and outside the chosen range ordinary endpoint holds apply.

The [full contract and limits](../../docs/architecture/procedural-motion.md) covers coordinate spaces, stage order, storage, seeds, and unsupported behavior. These controls are foundations for broader parity rather than complete Moho equivalents.

## Production media

Open `output/m6-media.riglab` and use Animate → Audio, Draw → Assets, or Deliver → Render queue. The example retains the courier's rig and drawings, adds an original synthesized timing reference, twenty editable mouth cues, and a two-layer raster prop. Its audio is a timing demonstration rather than a spoken dialogue track.

### Project tabs

New and Open add tabs while retaining the current project. Click a tab to switch; each has its own document, undo history, frame, viewport, save path, and dirty marker. Switching stops playback and checkpoints unsaved work. Opening a project UUID already present in this window activates its tab. Up to sixteen tabs are supported.

The × button closes a tab. Dirty tabs offer Save, Discard, or Cancel. Closing the window applies the guard to remaining projects in turn. Running exports are cancelled before the window closes. Tabs are session state; recovery preserves unsaved documents, while unfinished drawing drafts and transient tool selections reset on switching.

### Audio clips and waveform

On Audio, Import PCM16 WAV at current frame embeds a mono/stereo PCM16 source. Choose a clip, set its start frame, source In/Out in seconds, gain, and mute state. Source Out is exclusive. Moving the start also moves its mouth cues. The waveform shows source RMS amplitude against the shot range; click or drag it to seek.

Enable Sound on playback and use the ordinary Play control. On macOS, preview uses the native audio player. Pausing, seeking, looping, and switching projects stop/restart the relevant preview. Device startup latency and physical AV sync still need manual acceptance. Mute clip preserves mouth animation.

Sources support 8–192 kHz, up to 64 MB each and ten minutes, with 128 MB total audio. Unsupported WAV compression, bit depths, and malformed chunks produce an error. Convert other audio formats to PCM16 WAV before import. Sources remain packaged; the original WAV is not modified.

### Mouth cues and lip-sync draft

On Mouth cues, select an audio clip and a switch group containing mouth drawings. Choose a drawing or None, a frame duration, and Add cue at current frame. Cue ranges are half-open. Overlapping cues on the same group are rejected. Use a range button to seek or Remove to delete an entry.

For a starting pass, choose open/closed drawings, RMS threshold, and sample spacing, then Draft open / closed cues. The draft uses amplitude to suggest mouth timing; review it as an editable aid. It does not recognize phonemes or words. Clear clip cues removes the selected clip/group's entries before another pass.

Import cue CSV accepts integer `start,end,mouth` rows and an optional matching header. The mouth field matches a direct child's name; `None` selects no drawing. The import is atomic. Example:

```csv
start,end,mouth
0,4,Closed mouth
4,10,Smile
10,14,Closed mouth
```

Cues override switch choices only within their ranges and the active audio span. Existing switch animation resumes outside them. Deleting audio removes dependent cues; deleting a mouth child or switch removes invalid references. Undo restores them. Cues remain attached to their original mouth group when artwork is copied; author timing for a second group explicitly.

### Layered artwork and reusable assets

On Artwork, Open PSD / PNG in new tab creates an unsaved imported project. Import PSD / PNG into this scene inserts it as one undoable group. The PSD subset supports flat 8-bit RGB raster layers with raw/RLE compression, layer names and offsets, alpha, visibility, opacity, and four blend modes. Groups, masks, clipping layers, live text/effects, adjustment layers, ZIP, PSB, CMYK, and higher bit depths require conversion before import. Unsupported features report an error. Imported PSD layers remain raster artwork.

Insert Spark and Insert Speech bubble add original vector starter assets. Save selected setup artwork to library stores a reusable `.riglab` fragment. Custom entries appear after Refresh library and insert with fresh IDs and normal undo. The default location is `~/Library/Application Support/Rig Lab/Library`; `RIG_LAB_LIBRARY` overrides it.

Library entries preserve setup artwork, images, baked paints, drawing holds, and contained masks. Rig bindings, shot tracks, mouth cues, and audio stay in the source project. This is an artwork library; it does not retarget complete character rigs. Source PSDs and original library entries remain unchanged.

### MP4 and render queue

On Render queue, choose MP4 + audio or PNG sequence, range, dimensions, and CPU/GPU rendering. Use current shot range and size refreshes the settings. Add current project snapshot freezes that version of the project for the queue; edits and tab changes afterward do not alter the queued job. Add jobs from other tabs, then Render queue to new job folder.

MP4 requires an installed FFmpeg with H.264/AAC support. The app checks common macOS paths and PATH; `RIG_LAB_FFMPEG` can name another executable. FFmpeg is not bundled. Video uses a white background, even dimensions, the project's rational frame rate, and mixed 48 kHz stereo audio. H.264/AAC are lossy. Successful job folders retain `movie.mp4`, `video.json`, source frames, `encoder.log`, and optional `mix.wav`.

Up to 32 snapshots render sequentially. Progress and cancellation appear in the panel. Completed jobs survive later failure/cancellation; `batch.json` records outcomes. Failed partial jobs clean their own output. Destinations must be new. UI queue contents are session state, and encoding resume is not implemented.

CLI video and batches use the same adapters:

```sh
./scripts/editor run --release --locked -- --video output/m6-media.riglab --out /tmp/rig-lab-m6-video
./scripts/editor run --release --locked -- --batch output/m6-batch.json --out /tmp/rig-lab-m6-batch
```

Batch project paths resolve relative to the JSON manifest. The example uses `Png` and `Mp4` jobs with explicit ranges and dimensions. All inputs are loaded before rendering. Completed outputs and errors are recorded even when a later job fails.

## Draw and composite

Open `output/m5-drawing.riglab` and press Drawing. The courier keeps its M4 rig and gains four paper-plane drawings, held exposures, linked ink styles, an animated alpha mask, and a multiply-blend study. Frame 18 with onion skins shows the neighboring plane positions. Save As makes an independent working copy.

### Draw native vectors

On the Draw tab, choose a destination group, or press New drawing layer + cell. Press Draw on canvas and choose Pencil, Pen, Rectangle, or Ellipse. Pencil and shape tools use a drag. Pen adds clicked points; Enter, double-click, or Finish path commits. Escape and Cancel draft discard unfinished points.

Choose fill/stroke colors, width, optional closure, and smoothing. Smooth pencil and pen paths create editable cubic handles; an unsmoothed path uses lines. Completed artwork uses normal stable geometry and can be selected, rigged, animated, copied, and saved. Select / edit points in Setup returns to the existing anchor/handle editor. New shapes start unbound.

A completed shape is one undo entry. A drawing inside a held cell changes that cell everywhere it is exposed. Duplicate held cell first when you need an independent variation. Pencil input uses uniform stroke width; [D1 Vector brush](../../docs/ui/brushes.md) adds pressure and variable width as a separate tool.

### Exposures and onion skins

On Exposures, select a drawing layer. New blank cell creates and exposes a new empty drawing at the current frame. Duplicate held cell copies the current artwork into an independent cell. Blank exposure inserts an empty hold without deleting artwork. Expose an existing cell here reuses a previous drawing.

Each exposure holds until the next entry. Before the first entry is blank; the last entry holds through later frames. Use Go to seek, change an entry's frame to retime it, or Remove to let the preceding exposure hold longer. A collision cancels retiming. Deleting a cell turns its references into blanks; undo restores them.

Enable Onion skins and choose neighbor count and spacing. Previous frames are red; future frames are blue. These samples show only the selected drawing layer, are suppressed during playback, and never appear in frame or sequence exports. A drawing layer cannot also be an M4 switch group. Use a parent group to mask a complete drawing layer, or apply an effect to an individual cell.

### Reusable styles

On Styles, Create style from brush stores a named fill and stroke. Select a style for new drawings, or select a vector shape and press Link selected shape. Editing its paints and pressing Update style from these paints changes every linked shape. Existing fill-color animation evaluates after the style.

Detach selected shape, keep paints preserves the current style as local paints. Detach before changing a linked shape's own fill or stroke. Delete unused style requires all links to be removed first. A style used by locked artwork cannot be changed. The UI edits solid colors and uniform strokes; advanced brush and gradient authoring remain later work.

### Masks and group blending

Select a group in Layers, then open Compositing. Choose Normal, Multiply, Screen, or Overlay. Choose a direct child as its alpha mask. The mask's rendered alpha clips the other children and the source itself is excluded from visible content. Invert alpha mask keeps the complement. The mask can contain animated or rigged artwork and retain partial alpha.

Select the source in Layers to edit it. Hiding a normal mask source hides the result; hiding an inverted source keeps the content. Remove group effect restores ordinary group compositing. Deleting the source removes its mask, and undo restores it. Change/remove a mask before reparenting its source away from the group.

Masking, blending, opacity, and supported geometric clips use the same CPU/GPU display list in preview and export. Luminance masks, blur/shadow effects, and SVG mask import remain later work.

## Character controls

Open `output/m4-character.riglab`, enter Animate, and press Controls. The example combines a repeated leg action, a three-bone arm target, an elbow corrective, a pocket cage, a resting-hand pin, and a mouth switch. Scrub frames 0–119 to see their combined result. Save As keeps an independent copy of the example.

### Actions and clips

In Actions, name the action and select the source timeline row, or enable Capture all shot tracks. Capture action samples the chosen channels once per frame across the current shot; source tracks remain editable. Clip-weight tracks are excluded to prevent feedback. Captured actions retain their sampled result even when the original keys change.

Place here creates a clip at the current frame. Edit its exclusive Out, repeats, priority, enabled state, Replace/Additive blend, and weight. Higher priority clips evaluate later. Additive uses the captured first pose as its reference. Key weight animates the clip's influence. Deleting a clip removes its weight track; undo restores it. Rename selected action changes the selected reusable source's name.

### Correctives and point animation

Select a vector shape and its driving bone, then open Correctives and choose Add corrective for shape + bone. Set the rest and full pose angles. Near the full angle, choose Sculpt points in posed view and drag anchors or handles to repair the joint. The correction scales smoothly from zero to full influence using the solved bone angle, including IK. Numeric local deltas and Clear point correction are also available.

Sculpting preserves the source curve, point IDs, and linked shapes. It requires an invertible posed mapping and nonzero driver influence. Temporarily disable a moving cage or pin on that shape before sculpting. Legacy spatial bindings need conversion to point weights; collapsed skinning can be corrected numerically. Escape cancels a drag, and a committed drag is one undo entry.

For ordinary point animation, select a point and use Add layer channel in the Animation inspector. Point offsets are local deltas keyed by the shape and point IDs; anchors and handles have separate channels.

### Curves

Select a numeric timeline row and an outgoing key segment, then open Curves. Yellow handles edit normalized time and easing value; numeric Out/In time and Value fields provide exact control. Use Bézier handles applies the curve. The lower plot shows sampled channel values; choose X/Y or an RGBA component when applicable.

Time handles stay ordered within 0–1. Value handles can overshoot; scalar weights, opacity, and color clamp to their valid range. These are segment easing curves shared by a channel's components. Independent per-component value tangents are later work. Discrete channels retain Step interpolation.

### Vector cages and pins

Select a vector shape, open Mesh / pins, and choose Add 3 × 3 cage. Select or drag a blue cage vertex. In Setup, a canvas drag sets its base offset; in Animate, it keys the vertex offset under the auto-key policy. Key selected vertex inserts an explicit key. The fixed triangle topology remains separate from the editable curves. Folded or collapsed triangles are rejected.

Cages deform vector paths and expanded strokes after skinning. Their rest footprint uses the shape's layer space; artwork outside that footprint stays unchanged. Keep moving artwork inside the cage coverage. Raster mesh deformation and texture-coordinate warping are later work.

Add pin creates a radius-based deformation control for the selected shape. The pink target and radius appear on the canvas. Drag it, edit its position, or choose Key pin in Animate. Setup canvas drags set the base position. Pins apply a smooth displacement after the cage; they are separate from skeleton IK targets.

### Persistent IK targets

Select the chain's tip bone, open IK targets, choose its ancestor root, and press Pin chain tip here. Drag the blue target in Animate or edit Target X/Y to animate the goal. Key target inserts an explicit key. Setup canvas drags set its base goal. Connected chains of 2–32 bones support angle limits, a bend preference, bounded stretch, and a bounded iteration count.

Persistent IK solves after angle tracks and actions. The bone inspector identifies when a target controls a bone; edit or disable that target to change the result. Reverse bend preference chooses the first interior joint's bend side, subject to authored angle limits. Unreachable or constrained goals report their remaining error. Enabled chains must be independent.

### Switch groups

Select a group containing alternate drawings and use Make selected group a switch. In Setup, choose its default child or None. In Animate, choosing a child inserts a Step key. Only the selected direct child can be visible, and its own visibility still applies. Remove switch behavior restores the ordinary group and removes the dependent choice track; undo restores both.

Control definitions and settings use the normal history. Animation key buttons require Animate; canvas placement in Setup edits base controls. Numeric controller edits in Animate follow Auto-key, while explicit key buttons insert keys in either auto-key state.

## Export frames

Frame image exports the currently displayed artwork without editor overlays. Export sequence offers a custom half-open frame range, dimensions, transparent or opaque-white background, and CPU/GPU choice. Choose a parent folder; the editor creates a new job folder, shows progress, and supports cancellation. Editing can continue against the live project while export uses its initial snapshot.

The output contains absolute frame filenames and `sequence.json` with rational fps and range metadata. Export preserves aspect ratio and fills remaining margins according to the alpha setting. Existing output folders are not overwritten. Cancellation and errors remove the job's own partial output. Closing during export cancels and cleans it before the normal unsaved-change dialog.

The same exporter works without opening the UI:

```sh
./scripts/editor run --release --locked -- --export output/m5-drawing.riglab --out /tmp/rig-lab-shot-frames
./scripts/editor run --release --locked -- --export output/m5-drawing.riglab --out /tmp/rig-lab-shot-detail --range 30 60 --size 1920 1080 --gpu
```

The destination must be new. Add `--opaque` for white instead of transparent output. Five seconds at 24 fps writes frames 0 through 119. Use the Media render queue for MP4 + audio output.

## Save and recover

Save writes a `.riglab` ZIP containing schema-20 scene data, original SVG, checksummed image/audio resources and retained original media. Repeated images/audio sources are stored once. The package container remains version 2. M0 JSON and document schemas 2–19 migrate explicitly without modifying original files. Existing controls, artwork, tracks, and identities remain intact. Audio clips, mouth cues, camera/depth, all video frames, tracking reviews/corrections, baked keys, and color/output defaults are included in normal saves and recovery. The combined payload limit is 156 MB within the 160 MB container ceiling.

Writes use a temporary file beside the destination, flush and sync it, then replace the project atomically. Save As selects a separate destination. If an already-open file changes on disk, regular Save reports the conflict and directs the user to Save As.

Open, New, and Close offer Save, Discard, or Cancel for unsaved changes. Dirty projects receive background recovery checkpoints every 15 seconds, retaining the preceding valid generation. The default macOS directory is `~/Library/Application Support/Rig Lab/Recovery`.

Each window owns a separate checkpoint and OS session lock. Recovery offers inactive sessions as unsaved copies. Saving a recovered copy retires its checkpoint. Unreadable files remain on disk, with a previous valid generation offered where available. Changes since the last successful checkpoint can be lost.

## Verify

```sh
./scripts/editor fmt --all -- --check
./scripts/editor test --workspace --locked
./scripts/editor clippy --workspace --all-targets --locked -- -D warnings
./scripts/editor run --release --locked -- --verify output
./scripts/editor run --release --locked -- --setup --weights --smoke-test /tmp/rig-lab-weights.png --recovery-dir /tmp/rig-lab-smoke-recovery
./scripts/editor run --release --locked -- --project output/m4-character.riglab --frame 60 --controls
./scripts/editor run --release --locked -- --project output/m5-drawing.riglab --frame 18 --drawing --onion
./scripts/editor run --release --locked -- --project output/m6-media.riglab --frame 18 --media
./scripts/editor run --release --locked -- --project output/m8b-tracking.riglab --frame 46 --tracking-tab 1
./scripts/editor run --release --locked -- --project output/m8c-color.riglab --frame 46 --color
```

The verifier checks the scene, rig, animation, character controls, drawing/compositing, audio/cues, PSD pixels, artwork reuse, history, migration, recovery, stateless seeking, and export. The M3–M8C examples each compare all 120 CPU-exported frames against preview. M6 also verifies a five-second MP4 with 120 frames, 24 fps, and a 48 kHz stereo AAC stream, plus two batch jobs. It requires FFmpeg and ffprobe for media checks. Earlier GPU, fidelity, and 50-bone checks remain included. M7 additionally checks all nine control families, random seeks/subframes, package/recovery, five reversible bake families, six CPU/GPU frames, and a matching five-second video. Run `--verify-motion output` for M7 alone after generating the M6 fixture. M8A checks camera/depth interpolation, projection and picking, legacy-frame equivalence, recovery, six CPU/GPU samples, and matching PNG/video output. Run `--verify-scene output` for M8A alone after generating the M7 fixture. M8B additionally exercises actual MP4 decode, pending review gates, occlusion corrections, camera/depth/quad attachment, stale signatures, undo/redo, offline package reopening, and matching PNG/video output. Run `--verify-tracking output` for M8B alone after generating the M8A fixture. M8C adds 120 matching tagged PNG16 frames, inverse ICC round trips, independent EXR channel/linear-alpha decoding, mixed image batches, output-default history/recovery, legacy schema-10 equivalence, and MP4 color metadata. Run `--verify-color output` for M8C alone after generating the M8B fixture. UX1 adds workspace routing/source-preservation audits, hierarchy filter/disclosure checks, contrast checks, and preference failure/round-trip checks; run `--audit-workspaces` with `--smoke-test PNG` for the native routing audit. See `output/report.json`, `output/m8c-report.json`, and `output/m8c-color.riglab`.

`--setup` and `--weights` select initial views; `--project PATH` opens a chosen project and `--frame N` chooses its initial frame. `--controls` opens the Actions tab; `--control-tab N` chooses Actions (0), Correctives (1), Mesh/pins (2), IK (3), or Switches (4). `--graph` opens the graph editor on an example curve when available. The smoke command captures the native viewport after the windows appear and exits.

`--drawing` opens Draw. `--draw-tool brush` chooses the new vector-ink brush. `--audit-brush --smoke-test PNG` checks synthetic pressure, cancellation, storage, rigging and export using owned paths. `--art-tab N` selects Draw (0), Exposures (1), Styles (2), or Compositing (3). `--onion` enables onion skins for the first drawing layer when one exists.

`--scene` opens the scene/camera panel. `--world-view` starts Animate in world edit view.

`--motion` opens procedural deformation; `--motion-tab N` selects Deform (0), Rigs / shapes (1), Motion (2), or Particles (3).

`--media` opens Audio; `--media-tab N` selects Audio (0), Mouth cues (1), Artwork (2), or Render queue (3). Repeat `--open-tab PATH` to open additional tabs. `--audit-tabs --smoke-test PNG` runs an isolated native tab-state audit before capturing, writing its result beside the image. Use disposable project copies and a temporary recovery directory for that audit.

`--preview-media PATH` stages a visual PNG/PSD/riglab/WAV import review without authoring an edit. `--asset-collection project|starters|library` chooses an initial artwork collection. `--audit-assets --smoke-test PNG` checks import cancellation, undo/redo, source independence, cue/waveform navigation and package round trips; use a new owned audit path. See the [UX7 contract](../../docs/ui/assets-audio.md).

`--delivery-view queue|history` opens delivery preparation or history, and `--delivery-job NAME_OR_ID` selects a recorded job. `--audit-delivery --smoke-test PNG` runs actual small image/video jobs, persistence and saved-output checks using owned paths; installed FFmpeg is required for its MP4 case. See the [delivery contract](../../docs/ui/delivery.md).

`--audit-layers --smoke-test PNG` checks actual layer-row clicks, eye/lock toggles, selection ranges, drag/drop, deletion and undo using isolated generated fixtures. Use a new owned audit path.

## Workspace boundaries

| Package | Responsibility |
| --- | --- |
| `scene-core` | Stable scene IDs, geometry, bones, solving, bindings, validation, edit commands, history |
| `project-io` | Archives, checksums, atomic saves, migration, session locks, recovery |
| `rig-lab-editor` | SVG conversion, renderer adapters, evaluated picking, native tools, PNG export, verification |

The core has no GUI or GPU dependency. The [scene/camera contract](../../docs/architecture/scene-camera.md), [procedural motion contract](../../docs/architecture/procedural-motion.md), [production media contract](../../docs/architecture/production-media.md), [drawing/compositing contract](../../docs/architecture/drawing-compositing.md), [character-control contract](../../docs/architecture/character-controls.md), [animation contract](../../docs/architecture/animation.md), and [rigging contract](../../docs/architecture/rigging.md) describe evaluation, storage, history, media, and export in detail.

## Current boundaries

Actions support sampled captures and isolated scoped editing; graph handles control normalized easing. General driver graphs, independent value tangents, broader PSD appearance fidelity and additional video codecs remain later work. MD1 adds the documented broader audio/PSD subset and reviewed phonetic timing. Image sequence jobs contain at most 10,000 frames. Invalid intermediate cage samples, including easing overshoot, stop export and clean its partial output.

Supported rigs contain up to 512 bones and 64 hierarchy levels. Persistent IK supports connected 2–32-bone chains; general constraint networks remain later work. Correctives help repair linear blend skinning, which can still fold at deep bends. Cages and pins currently target vector shapes. Weighted/nonlinear gradient coordinates remain unwarped, and group clips do not follow a bound child shape.

Linked shapes share complete geometry objects. Native tools create new paths; cross-layer live fill networks, patterns and complex clips remain later work. Editable text and bounded layer filters/luminance masks are implemented. Curve samples use document-space spacing rather than adaptive screen-space error. The exposure sheet supports multi-cell/range editing, holds, blanks, ripple/repeat and view-only Shift & Trace.

Physical tablet, IME, VoiceOver, gesture feel, and input latency still need manual acceptance. Native screenshots verify launch and visible layout. Only the current Apple Silicon Mac has been verified.

## W1 workspace checks

Run `scripts/package-editor`, then `scripts/audit-workspace` to execute the packaged native checks in a fresh output/recovery directory. `--audit-workflow` adds the registry/panel/navigation checks. `--workflow-view standard|drawing|points|rigging|animation|panels|compact` configures an isolated smoke capture of a practice project. See [W1 results](../../docs/research/workflow-results.md).
