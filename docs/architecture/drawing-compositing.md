# Drawing and compositing contract

M5 adds native vector drawing, held drawing exposures, reusable styles, alpha masks, and group blend modes in document schema 6. The `.riglab` package container remains version 2. The core remains independent of the UI and GPU, with no added dependencies.

## UX5 editor workflow

Version 0.16.0 refines the existing schema-12 UI without changing storage or engine contracts. [Drawing and point editing](../ui/drawing.md) adds contextual options, constrained/centered shapes, captured pending-path context, per-project transient drafts, precise anchor/handle feedback, isolated point previews, and explicit held/blank states. New geometry and point changes still use the existing validated commands; drafts and previews stay out of save/recovery/export data. Point deletion and tangent coupling modes remain outside this increment.

## Drawing extensions

[D1 vector ink](../ui/brushes.md) adds pressure-width filled geometry in 0.20.0. [D2 raster painting](raster-painting.md) adds pixel layers, brush/eraser, procedural textures, tile history and schema-13 storage in 0.21.0. The original M5 contract below describes the retained vector/exposure/compositor behavior; these extensions supersede its earlier brush/raster backlog entries.

[D3 fill/topology](fill-topology.md) now adds region copies, pixel buckets and geometry surgery with shared-edge/rig/animation rules. Its explicit limits supersede earlier topology backlog entries below.

## Native artwork

`DrawingShape` creates rectangles, four-cubic ellipses, and open or closed polylines. Optional smoothing converts a point sequence to cubic segments using neighboring-point tangents. Pencil input records points at approximately two document units of travel; Pen records clicked points. A gesture is limited to 4,096 input points. This is a basic vector pencil, not pressure-sensitive variable-width ink or an error-bounded curve-fitting system.

Creation converts the drawing into the existing stable geometry model: persistent anchors, handles, contours, and segments. Shapes own placement, fill, stroke, and optional style links. They use the normal point editor, layer hierarchy, rigging, and animation tools afterward. Drawing does not replace existing topology, invalidate old point channels, or write renderer caches into the document.

Canvas positions convert through the current destination group's inverse world transform. A new shape is unbound; binding it to bones is an explicit existing rigging operation. A drawing inside a held cell edits that same cell wherever it is exposed. Duplicate the cell to make an independent variation.

Each completed stroke or shape is one validated undo command. Draft points remain UI state until completion; Escape or Cancel draft discards them. Numeric stroke edits and reusable style updates are ordinary reversible commands. Structural undo restores the original geometry and style references.

## Drawing cells and exposures

A drawing layer is an ordinary group registered in `Artwork.drawings`. Its cells are direct child groups containing normal artwork. Exposure entries have stable IDs, integer frame positions, and a cell ID or explicit blank. Positions must be unique, sorted, and below the existing maximum frame bound.

Evaluation chooses the last entry at or before the requested rational frame. Before the first entry, the layer is blank. An entry holds until the next entry; the final entry holds indefinitely. A blank exposure hides all cells. Trimming the shot does not remove entries outside the new range. Child visibility and ordinary ancestor visibility still apply.

The UI creates cells, duplicates the held cell with independent geometry, exposes an existing cell, inserts blanks, seeks to entries, retimes entries, and removes entries. Retiming into an occupied frame fails atomically. Removing an exposure lets the preceding entry hold longer. Deleting a cell converts its references to blanks; undo restores the cell and exact exposure identities. Deleting a drawing layer cleans its drawing metadata. Copying a complete layer remaps cell and exposure IDs; style resources remain shared.

A group cannot be both an exposure layer and an M4 switch group. Masking the exposure layer itself is also rejected; a parent group or individual cell can own a mask. These rules keep cell selection and mask-source visibility explicit. Reparenting a referenced cell out of its drawing layer is rejected until its exposure references are changed or removed.

Drawing exposure entries are separate from M3 property tracks. They have their own editor table and do not yet support multi-row timeline selection, exposure audio, automatic inbetweens, or a full X-sheet workspace.

## Reusable styles

An `ArtStyle` stores a stable ID, name, fill, and outline. A node-to-style map links vector shapes to that resource. Updating a style affects all linked shapes, including shapes in held drawings and linked geometry copies. Updating a style used by a locked shape is rejected.

Styles resolve into evaluated paints before shot tracks and action clips. A fill-color track therefore overrides the resolved style fill at that sample. A solid fill channel requires a solid base fill, including a linked style. Stroke-width animation and style-property animation are not implemented.

The shape's original paints remain as fallback data. Detach materializes the current style's paints into the shape, then removes its link; appearance is retained. Local fill or stroke editing requires detachment. Deleting a style with active links is rejected. The UI creates and edits solid fills and uniform strokes; stored style paints can use the existing gradient representation.

## Alpha masks and blending

`Artwork.effects` maps group IDs to a blend mode and optional alpha-mask definition. Supported blend modes are Normal, Multiply, Screen, and Overlay. The mask source must be one direct child of its owning group. It may be a shape, image, or nested group, and is excluded from the group's ordinary content pass. A descendant-only relationship prevents cross-group mask cycles.

The shared display list renders effects in this order:

1. Isolate the group with its opacity, optional existing geometric clip, and chosen blend mode.
2. Render all content children except the mask source.
3. Render the source into a nested layer, using destination-in for a normal mask or destination-out for an inverted mask.
4. Composite the isolated result into its preceding siblings.

The source's rendered alpha determines coverage, including fill/stroke alpha, gradients, image alpha, child/group opacity, visibility, evaluated transforms, and supported deformations. Source color does not determine coverage. Hiding a normal mask source hides the group's result; hiding an inverted source leaves the content. The source does not appear as painted artwork in the final image.

Both Vello CPU and GPU receive the same layer operations. Native backend raster-mask objects are not used. Picking samples the evaluated mask subtree's alpha at the pointer before considering content, and never returns the mask source through the normal content pass. Select a mask in Layers to edit it. Fully masked-out artwork cannot be selected on the canvas; partial alpha remains selectable.

Deleting a source removes that group's mask and keeps the content; undo restores the prior definition. Reparenting a source away from its owner is rejected until the mask is changed or removed. Copying an effect group remaps the source to the copied child. These commands preserve undo and save/recovery guarantees.

The current SVG importer still reports unsupported SVG mask constructs. M5 masks are authored inside Rig Lab. Luminance masks, blur/shadow/filter effects, arbitrary blend modes, and a general effects graph remain later work.

## Onion skins

Onion skins sample only the selected drawing layer at neighboring shot frames. The editor supports one to three samples on each side and frame spacing from 1 to 120. Earlier samples are tinted red, later samples blue, with decreasing opacity for distant samples. Held cells use the same exposure sampling as normal rendering.

Ghost geometry uses the ordinary evaluated paths, masks, and layer hierarchy. Tinting retains paint alpha, including gradient and image alpha. Onion operations are assembled only by the native canvas, before the current artwork. Current-frame PNG and PNG-sequence export never receive them. Onion settings, selection, and unfinished drawing drafts are workspace state and are not saved as authored artwork.

Ghosts display the chosen drawing layer, not the entire character or an arbitrary parent compositing context. Playback suppresses the onion view. They are a drawing aid, not exported motion blur.

## Validation, storage, and boundaries

Styles and exposures share the document's monotonic ID allocator. Validation checks IDs, counts, cell ancestry, sorted frame positions, style targets, finite paints and stroke parameters, and mask ancestry. Default limits are 1,024 styles, 256 drawing layers, 100,000 exposure entries, and 1,024 effect groups, subject to the existing geometry, manifest, and package bounds.

Schema-5 projects migrate to schema 6 with empty artwork collections and unchanged M4 controls, geometry, and tracks. Frozen schemas 1–5 remain covered. New saves and recovery retain the complete artwork definitions in the existing checksummed ZIP package; atomic save replacement is unchanged.

M5 establishes the drawing and compositing workflow. Shared-edge fill construction, topology editing of existing shapes, variable-width tablet brushes, raster painting, editable text, advanced masks/filters, and complete Moho drawing parity remain open. Native input feel, tablet, IME, accessibility, and production-scene performance require separate acceptance work.

## D4 text

[Editable text](editable-text.md) adds source/layout metadata beside ordinary filled glyph geometry in schema 14. Native creation/editing, multiline Unicode/IME previews and reversible conversion use the same history and tab/draft rules. This supersedes earlier native editable-text backlog entries; SVG text import and rich text remain separate extensions.
