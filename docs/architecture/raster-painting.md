# Raster painting contract · D2

Application **0.21.0** introduces document schema **13**. The package container stays **2**. This is source-pixel painting in Setup; ordinary layer animation, exposures, compositing and the existing perspective quad evaluate the committed result afterward. Freeform raster mesh deformation remains R1.

## Authored pixels and storage

`Content::Raster` owns a `RasterSurface`: width, height and a sparse map of **64×64** tiles. Each tile contains straight-alpha RGBA8 pixels in the existing sRGB working boundary. Transparent pixels and out-of-canvas padding are zero; empty tiles are omitted on commit. Integer tile keys use row-major order across the canvas. Layer IDs, parent placement, locks and visibility use the existing scene model.

Tile bytes use shared immutable allocations. Frame snapshots and duplicate layers can share storage; painting uses copy-on-write on touched tiles. Copies have independent layer identity and future pixel edits. A stroke accumulates a dirty pixel rectangle and dirty tile keys. Its history patch contains only changed tile values and their previous values, including absence. Erasing the last marks removes empty tiles; undo restores them exactly.

Raster canvases allow **1–2048 pixels per side**, at most **64 paint layers**, and **64 MiB aggregate full-canvas RGBA capacity**. The aggregate budget reserves possible renderer memory even for empty canvases; sparse allocation alone cannot bypass it. Ordinary vector/project canvases retain their existing 4096-pixel limit. Raster history is additionally trimmed to **128 MiB of counted tile payload** across retained forward/inverse patches, within the existing 128-entry limit. Counts are conservative when allocations are shared. Older undo entries expire as either limit is reached.

Saving writes deduplicated `raster/<sha256>.rgba` entries. The manifest records each raster layer's exact tile-key/blob inventory and clears inline pixel arrays. Loading verifies canonical paths, exact lengths, SHA-256, tile dimensions/padding, layer inventory and the complete archive inventory. Duplicate layers can refer to one stored blob without coupling future edits. Existing **16 MiB manifest**, **156 MiB combined payload**, **160 MiB archive/decompressed inventory** and **10,000-entry** limits include raster entries. ZIP entries remain stored, so raster tiles are not compressed by this increment.

Schemas **1–12** migrate to schema 13 without changing existing artwork, animation or resources. A frozen schema-12 vector-brush project verifies stable nodes, geometry and allocator state; prior frozen migrations remain covered. Source files are unchanged by loading. New raster variants cannot be mislabeled as an older schema. New saves and recovery use schema 13 and need this editor version or newer.

## Stroke evaluation

`RasterStroke` is transient. Beginning captures a base surface and brush; pushing samples updates a copy-on-write preview. Resampled round dabs interpolate pressure along the path. Width is `diameter × (minimum + (1 − minimum) × pressure)`. Dab spacing is based on minimum brush width, with a 0.5-pixel lower step bound. Finishing adds the final tip when needed.

Controls include diameter, minimum pressure width, hardness, RGBA paint, flow per dab, spacing, texture and blend. Hardness sets the soft-edge ramp; flow and color alpha multiply dab coverage. Flow accumulates where dabs overlap, including within one stroke. Normal, Multiply and Screen blend in the existing 8-bit working space using straight-alpha source-over composition. Erasing applies destination-out alpha to the current layer; it uses flow/coverage and does not inherit paint-color alpha. Separate group blend/mask controls operate on the resulting layer through the existing compositor.

Solid, Grain and Canvas coverage textures are deterministic functions of layer-pixel coordinates. The two patterned textures are original procedural masks, not imported bitmap tips, bristle simulation or a brush-asset library. Presets choose useful hardness, texture and flow values; changing a preset does not change stored pixels.

A stroke is bounded to **1024 samples**, **8192 dabs** and **16,777,216 pixel visits**. Invalid input or an exceeded bound leaves the preceding valid preview intact. The editor reports the bound and retains that feedback after finishing. Release and start another stroke for more work. These are bounded initial-engine guarantees; no physical pen latency or production-scene performance acceptance is claimed.

## Editor transaction

Choose Raster paint or Raster eraser in Draw → Drawing → Draw. Create a paint layer or select one. New layers use the selected group, selected artwork's parent, or document root; an exposure controller resolves to its current cell. Painting requires Setup, an exposed/visible target, unlocked ancestry and an invertible setup transform. Pointer coordinates pass through that transform's inverse.

The pending stroke freezes target, transform, frame context, pressure policy and brush/color. Tablet pressure uses the D1 per-window macOS adapter; pressure-bearing touch input is also accepted. Missing pressure uses full width. Physical tablet/driver and latency acceptance remains separate.

Pending pixels replace the target only in the editor's evaluated preview. They never mutate the document, project/recovery files or export evaluation. Escape, Delete/Backspace and touch cancellation discard the preview. Drafts follow project tabs in memory and participate in the existing pending-draft close guard. They are not recovery data. Settings and layer creation/clearing are disabled during a pending stroke.

Release or Finish validates the original target and base pixels again. A changed, hidden, locked, deleted or moved target retains the draft with a reason. Restoring the target allows retrying; Cancel discards it. A valid changed stroke creates one command. A zero-flow, fully off-canvas or otherwise unchanged stroke creates no history entry. Clear pixels is one reversible tile edit. Painting changes source pixels wherever that layer is used, including every exposure that reuses its cell.

## Rendering and boundaries

The renderer assembles each raster canvas into one premultiplied image for the shared CPU/GPU display list. This avoids tile-edge filtering seams under transforms. Picking tests committed pixel alpha; empty/erased areas are not ordinary canvas hits. Layer transforms, camera depth, group masks/blends and existing image-style perspective quads operate on this image. Paint authoring stays in unwarped Setup space.

Dirty regions bound editing and history; the renderer currently rebuilds the raster image and uploads it through the existing image path. Incremental GPU tile uploads, imported image conversion, user bitmap brush tips, raster resizing, per-pixel animation and high-bit-depth painting are not implemented here. Raster output uses the existing export/color-format pipeline; wider export containers do not add precision to authored RGBA8 pixels.

[Workflow](../ui/raster-painting.md) · [Verification](../research/d2-raster-results.md) · [Feature sequence](../plan/feature-expansion.md)
