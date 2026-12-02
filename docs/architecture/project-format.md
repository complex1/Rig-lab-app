# Rig Lab project format

The current `.riglab` file is a ZIP package with format version 2 and document schema version 20. SC1 adds versioned spatial poses, solid polygon geometry and focus controls. TR1 adds versioned region transforms and quality diagnostics. MD1 adds retained original media, source provenance and optional phonetic mouth-cue labels. E1 adds ordered typed layer filters, effect parameter channels and an explicit alpha/luminance mask mode. C1 adds owned character rigs, independent bone-set branches and scoped actions. D4 adds editable text metadata and portable glyph outline caches; D2 adds editable raster tiles; UX2 adds positive layer scale channels. M8C added typed output profile/format defaults alongside M8B video/tracking data and M8A camera/depth to the existing media, artwork, and character-control model without changing the package container. SVG/PSD input, legacy documents, and the editable application document have separate roles. The project format stores stable scene identities and packaged resources independently of renderer caches and interface state.

## Package contents

| Entry | Contents |
| --- | --- |
| `manifest.json` | Format marker and version, authored document, blob inventory, optional recovery metadata |
| `sources/<sha256>.svg` | Original imported SVG bytes when available |
| `assets/<sha256>.png` | Deduplicated image assets |
| `audio/<sha256>.wav` | Deduplicated PCM16 WAV sources |
| `raster/<sha256>.rgba` | Deduplicated 64×64 straight-alpha RGBA8 paint tiles |

Binary image/audio/raster data and the source SVG are removed from the manifest's document copy and restored from verified package entries on load. The original SVG can contain embedded data as part of its retained source; asset deduplication applies to the independent inventories. PSD layers become PNG resources; the original PSD is not embedded.

Archive entries currently use stored compression because PNG data is already compressed. The loader also understands supported ZIP deflate compression. No archive paths are extracted onto the filesystem: the reader accepts only the exact declared inventory and checks lengths and SHA-256 hashes before building the document.

## Stable authored identities

Each document has a UUID. Video references, tracking drafts, audio clips, mouth cues, styles, exposures, controllers, action tracks and keys, mesh vertices, shot tracks and keys, bones, nodes, geometry objects, contours, segments, anchors, and handles share a document-local monotonic integer ID allocator. Deletion, undo, and cancellation do not rewind the allocator. New objects therefore cannot take an identity reserved by an earlier operation.

Geometry stores control points by ID and segments that refer to those points. Shapes refer to a geometry ID and own their paints, binding choice, and placement in the layer hierarchy. Independent duplication creates fresh geometry and point identities; linked duplication retains the geometry reference and creates fresh shape identities. Editable text duplicates always own independent glyph caches.

Transforms are local to the parent node. Reparenting calculates a new local transform from the existing world transform and the destination parent's inverse. Undo records the previous local matrix directly rather than repeatedly reconstructing it through floating-point multiplication.

## Validation and migrations

The loader validates schema versions, unique IDs, allocator high-water marks, hierarchy depth, geometry references, point roles, finite coordinates, transforms, paint values, image references, and checksums. Unknown future format versions fail without changing the original file.

M0 JSON version 1 and document schemas 2–13 migrate explicitly to schema 14. Schema 13 retains vector topology and raster tiles and receives an empty editable-text map. Existing node IDs are preserved. Geometry, point, contour, and segment IDs are allocated above the old node range. Bone IDs are allocated above all existing identities. Original spatial weights are retained, and M2 pose keys become typed angle tracks with equivalent sampling. M3 tracks and shot settings retain their exact IDs and values, with empty character-control collections added. M4 controls and M5 artwork retain their data, with empty media collections added. The original file remains unchanged, and subsequent saves use a new `.riglab` package. M6 media retains its exact assets, clips, and cues, with an empty motion collection added. M7 motion data retains its identities and receives a disabled neutral camera with no explicit depth planes. A frozen M7 frame verifies pixel equivalence. M8A camera data retains its exact values and receives empty tracking maps. A frozen schema-9 camera frame verifies pixel equivalence. M8B tracking and complete frame inventories retain their values, with legacy PNG8 output defaults added. A frozen schema-10 reference/tracking frame verifies pixel equivalence. Schema-11 color/tracking data and scale-free transforms retain their values; absent scale channels remain neutral. Schema-12 vector ink retains exact node/geometry identities with no pixel data added. Frozen fixtures cover all twelve prior schemas. The [video/tracking contract](video-tracking.md) specifies the new ownership, timing, and review invariants. The [scene/camera contract](scene-camera.md), [procedural motion contract](procedural-motion.md), [production media contract](production-media.md), [rigging contract](rigging.md), [animation contract](animation.md), [character-control contract](character-controls.md), and [drawing/compositing contract](drawing-compositing.md) specify validation details.

M7 controllers, captured branch poses/bindings, seeds, solver settings, curve/quad points, and guide/source references are authored data. Temporary simulation state, particle samples, generated Boolean paths, projected image buffers, and UI selections are not stored. Copy/delete/prune and undo preserve the documented reference rules.

M8A `Document.scene` stores camera defaults, root-plane depth/size compensation settings, and sorting. Camera/depth tracks are ordinary authored animation. Projection transforms, sorted display lists, camera/world view selection, and pan-tool state are not stored. Camera projection needs no new resource types.

M8B `Document.tracking` stores references and review drafts. A reference owns a group/image pair and an ordered inventory of PNG hashes, dimensions, decoded rational rate, timeline start, decoded trim, and preview-only policy. The single evaluated image selects a frame without mutating authored content. All inventory frames remain packaged, including those absent from the current image node. Drafts retain seed/settings, source signature, per-frame pixel position, original score, Pending/Accepted/Rejected state, correction flags, target link, and offset policy. Baked animation is ordinary position keys; drafts and decoded frames remain available for review. Decoder processes, source paths, temporary files, and worker state are not project data. The original movie and its audio are not embedded.

Video inventories allow up to 16 references, 240 frames per reference, 1280×720 pixels, 1–60 decoded fps, and 64 MB of unique compressed PNG frames across references. Up to 64 review drafts are allowed. Timing/source/fps changes mark prior drafts stale; baking requires a current signature and every integer sample in its range accepted. Deletion, copy, undo, and asset pruning include the complete frame inventory.

M8C `Document.color_output` stores typed output profile and image format enums. Rendered PNG16/EXR files and generated ICC profiles are export artifacts rather than project assets. Standalone PNG import normalizes supported ICC/CICP-tagged input into the existing 8-bit sRGB PNG inventory; its diagnostic records the conversion. UI export overrides and queued job state are not authored defaults. See the [color/format contract](color-formats.md).

Default size limits include a 16 MB manifest, an 8 MB source SVG, 32 MB per compressed PNG asset, 128 MB total image data, 160 MB package input and decompressed inventory, and at most 10,000 archive entries. Canvas dimensions remain limited to 4096 pixels per side in this implementation. Save and load enforce the package limits rather than writing files that the reader cannot reopen.

M6 audio sources are limited to 64 MB each and 128 MB total. Combined source/resource/raster/manifest payload is limited to 156 MB, reserving container overhead under the existing 160 MB file ceiling. Audio paths and checksums receive the same strict inventory checks as image assets. Tab layout, workspace/page/mode and panel-size preferences, audio-preview processes, render queues, and library directory paths are not authored project data. UX1 introduced independent workspace preferences; UX2 application version 0.13.0 uses schema 12 for layer scale animation. Pivots/handles and transform tool settings remain UI-only.

D2 paint layers store sparse 64×64 tiles inside `Content::Raster`, with a manifest inventory by layer/tile key and deduplicated raw RGBA blobs. Empty tiles are omitted, copied layers share immutable allocations until edited, and saved/recovered tiles are checksummed. Raster canvases reserve at most 64 MiB across a project, with 2048 pixels per side and 64 paint layers. Pending strokes and dirty-region previews are transient. See the [raster contract](raster-painting.md).

D3 (0.22.0) retains schema 13/container 2. Committed region fills are ordinary vector geometry/paint; buckets are normal raster tile edits. Topology changes preserve surviving IDs, repair weighted/alternate bindings and require explicit removal of affected point animation/correctives. Pending fill/scan state is transient. See the [fill/topology contract](fill-topology.md).

## Save protocol

1. Validate the authored document and resource inventory.
2. Create a uniquely named temporary file beside the destination.
3. Write the complete package, flush, and sync the file.
4. Rename the temporary file over the destination atomically.
5. Sync the parent directory on the tested macOS filesystem.

Failures before replacement remove only the operation's temporary file and retain the last saved project. The test suite injects an interrupted write to verify this behavior. The editor also compares an open file's fingerprint before a regular save to detect changes made outside that window; it offers Save As through a diagnostic when the fingerprint differs. This check is not a filesystem-wide transaction against arbitrary external writers.

## Recovery records

Recovery checkpoints use the same package and include session ID, original project path, revision, and creation time. Checkpoints are named by document UUID and session UUID, so different editor windows have separate slots.

A session holds an OS file lock for its lifetime. A lock left behind by a crashed process can be acquired, allowing the scanner to distinguish inactive sessions from running windows. A valid checkpoint is copied into the previous-generation slot before a new checkpoint replaces it. A corrupt current checkpoint cannot overwrite the preceding valid generation.

Recovery loads as an unsaved document with no normal save destination. A normal save or explicit discard retires the relevant recovery records. Checkpoint writes run against a document snapshot outside the UI thread; they do not modify normal project files or mark the document saved.

## D4 text

Schema 14 adds `Artwork.texts`: Unicode source/layout settings, resolved font fingerprints and an outline hash for each text layer. Glyph geometry lives in the existing geometry inventory, and the path node owns its paints/placement. Local font files are not packaged. Load/export uses the stored glyphs even when fonts are missing. Reshaping and explicit outline conversion use validated undoable commands. [Text contract](editable-text.md). Container 2 and the raster/image/audio inventories remain unchanged.

## F1 exposure editing

F1 retains schema 14/container 2. Range timing, repeat and cell generation operate on existing drawing exposure entries and normal cell groups. Text/raster copies use existing identities and resources. Sheet selection, the local clipboard, onion colors and Shift & Trace transforms are transient editor state and are absent from project/recovery/export data. See the [contract](frame-by-frame.md).

## R1 raster meshes

Schema 15 adds optional `Mesh.texture` metadata: immutable source dimensions, a normalized UV map keyed by stable mesh vertex IDs, and optional normalized bone influences. Raster tiles/PNG resources remain unchanged; offsets and pins reuse ordinary tracks. Schemas 2–14 migrate without source writes; raster mesh payloads are rejected when mislabeled as earlier schemas. The container remains version 2. [Raster mesh contract](raster-deformation.md).


## C1 complete characters

Schema 16 adds `Document.characters` and optional `Action.owner`. Bone sets own disjoint complete skeleton trees and direct artwork branches. Standalone rig files use the same version-2 package; insertion remaps all typed scene identities and deduplicates content-hashed resources while preserving the destination document ID. Cached text, raster tiles, UV/weight metadata, exposures, controls and animation retain their authored representations. Scoped actions may begin with no tracks. Editor action drafts and retarget previews remain transient; only validated Apply commands change the saved document. Schema-15 and earlier migrations initialize empty ownership and unscoped old actions, rejecting mislabeled character payloads. [Character workflow contract](character-workflow.md).

## E1 layer effects

Schema 17 adds `Artwork.filters`, ordered effect IDs and typed `Channel::Effect` animation. `AlphaMask.mode` defaults to Alpha when absent; Luminance uses linear-light Rec.709 coverage. Schema 16 and earlier migrate to 17 with no filters and existing alpha behavior; mislabeled older payloads containing new effects/luminance are rejected. The frozen schema-16 fixture retains C1 character and resource content. Stack ownership and parameter identities remap through duplication and complete rig packages. The container stays version 2. Full/Draft/Bypass quality is editor-only tab state and never serialized. [Effects contract](effects.md).

## MD1 original media and phonetic cues

Schema 18 adds `Media.originals`, `Media.sources` and defaultable `MouthCue.viseme`. Original files are opaque checksummed resources at `originals/<sha256>.bin` with a separate inventory; decoded WAV/PNG assets remain the renderer/playback input. Loading verifies inventory membership, safe paths, lengths and hashes. Version-2 packaging, atomic saves and recovery stay in place. Source-owner IDs remap through copied/library artwork and complete rig packages. Removing the final owner retires original bytes with undoable history. Older documents migrate to 18 with empty source metadata and unlabeled old cues; mislabeled earlier payloads containing these new fields are rejected. A frozen schema-17 E1 package exercises this path. Recording sessions, take reviews, analysis workers, tool selections and lip-sync candidates remain editor state until Insert/Apply. [MD1 contract](media-expansion.md).


## TR1 region transforms

Schema 19 adds optional version-1 `TrackingDraft.region` and `TrackingSample.transform` data: similarity/planar mode, source/solved footprints, signal, feature/inlier counts and fit RMS. Legacy point drafts keep their prior representation. Earlier schemas migrate with no region payloads; mislabeled old payloads and unknown transform versions reject. Geometry corrections preserve analysis diagnostics and reset review to Pending. The original reference/asset inventory and container stay unchanged; save/recovery retain samples, reviews and baked ordinary channels. The frozen schema-18 Dialogue Studio fixture exercises migration without altering source bytes. Stage candidate documents, selection/picking and analysis workers remain editor state. [TR1 contract](tracking-expansion.md).


## SC1 spatial scenes

Schema 20 adds optional version-1 `SceneSettings.spatial`: root-owned 3D poses/geometry, near/far clipping and focus settings. Five typed channels add X/Y angles, Z scale, focus distance and aperture. Geometry remains inline checked scene data; original OBJ bytes reuse the MD1 source inventory. The existing package container, atomic-save and recovery contracts remain unchanged. Earlier schemas migrate without spatial payloads; mislabeled older spatial fields/channels and unknown versions reject. The frozen schema-19 Surface Studio fixture verifies migration. Root-owned geometry/pose records and original owners remap through layer duplication and prune on deletion, with exact Undo. Import review, thumbnails, tool sections and gestures stay editor state. [SC1 contract](spatial-scenes.md).

## W1 workspace refactor

Application 0.31.0 keeps schema 20/container 2. Panel placement, collapse, floating bounds and dock sizes live in versioned workspace preferences; no layout fields are inserted into projects. Existing internal animation frame numbers are preserved. See the [workspace contract](../refactoring/workspace-specification.md).
