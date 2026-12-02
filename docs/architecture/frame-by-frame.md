# F1 exposure editing and ghost display contract

Application 0.24.0 / bundle 25 retains **document schema 14 and container 2**. F1 adds operations over existing drawing layers, cell groups and sparse `Exposure` entries. It adds no persisted document variant and no dependencies.

## Timing model

A drawing layer samples its last exposure at or before the requested frame. An entry holds a direct child cell ID or an explicit blank. Cells contain ordinary scene nodes, including editable text and tiled raster paint. Repeated references intentionally share artwork. Sparse range operations sample the value at the start, retain internal boundaries, and restore the original value at the exclusive end. Shot trim does not delete out-of-range keys.

`ExposureEdit` validates targets, ranges, inherited locks and capacity against a cloned candidate document. Copies use existing DuplicateLayer/ReparentLayer commands, preserving metadata, resources, dependencies and world appearance. After structural validation, one batch patch commits the complete operation. Timing-only commands preserve surviving exposure IDs; moved entries retain IDs where possible. The monotonic allocator is not rewound on Undo. Candidate failure does not consume document identities.

The operation set covers bounded fill/blank, paste/repeat, move, reverse, segment-duration retiming, insert held/blank frames, delete-and-close, and spaced empty/independent cell generation. Ripple affects selected exposure columns only. Shot bounds, audio, actions, bone/layer/camera tracks are unchanged. The editor states this scope before the controls.

A project-local `ExposureClipboard` carries document UUID, duration, source column IDs and sparse offset/cell marks. It is transient and stores live references, rather than an artwork snapshot. Validate source cells and ownership again at Paste. Same-column reuse is default; independent or cross-column paste clones each unique source cell once per target, preserving repeated holds. Occupied destinations reject Paste unless explicit replacement is enabled. Move always rejects occupied portions outside its selected source; overlapping moves use a snapshot and do not overwrite their own source data.

Bounds: frames below the existing **1,000,000** exclusive maximum; **256** distinct target columns; **65,536** clipboard marks; **256** newly generated/cloned cells per operation; durations/spacing **1–120** frames. Existing global scene, raster, text and package budgets also apply. Invalid commands are atomic.

## Editor input and state

`SheetUi` belongs to the tab's `DrawingUi`, separate from `Document`. It retains selection, anchor, focus, clipboard, paste options and uncommitted gestures. The grid virtualizes rows/columns. A drag previews a destination rectangle; release commits against its starting history revision; Escape discards it. Selection drags restore prior selection on cancellation. A tab switch cancels transient drags while preserving tab-local options.

Sheet shortcuts run only when the sheet has focus and no text editor does. Switching cells retargets drawing and raster destinations; blank frames clear stale paint targets. Pending vector, text, raster, bucket and region-fill edits block destination/timing changes. Double-click and N/D lead back to Setup drawing; sheet playback enters Animate. Existing keyframe and graph editors remain available through the timeline modes.

## Magnetic onion selection

`magnetic_exposure_frames` finds up to three distinct cells on each side of the current entry within the shot. It excludes the current cell ID, blank entries and duplicate cell references on that side. A hold crossing shot In can still supply a previous sample at In. Fixed spacing remains an alternative. No object matching, optical flow or spatial registration is implied by the term Magnetic.

The reference terminology follows the [official Moho 14.5 feature announcement](https://moho.lostmarble.com/blogs/news/moho-14-5-showtime-design-rig-and-animate-characters-live-all-the-power-of-moho-now-live), which describes neighboring-key onions and independent Shift & Trace placement. Rig Lab's implementation and artwork are original; this release does not claim complete Moho parity.

## View-only placement

`OnionDisplay` carries independent colors/alpha, magnetic/rest flags and two `TracePlacement` values. Each placement uses scene-pixel offset, rotation in degrees, positive scale and a scene-space pivot. The affine is `translate(offset + pivot) * rotate * scale * translate(-pivot)`. Scale is bounded to **0.05–20**, rotation to **−360…360°**, offsets/pivots to **±1,000,000 px**; all numbers must be finite.

The onion display list transforms vector fills/strokes, raster/image transforms and clipping paths uniformly. Relative paint transforms remain attached to their geometry. Ghost tint preserves source alpha; per-side opacity and distance attenuation remain separate. Setup ghosts use rest evaluation; Animate ghosts use the normal frame evaluator. A settings fingerprint joins history/frame/group/view state in the display cache key.

Canvas controls operate before camera/rig/transform authoring dispatch. Move/rotate/scale gestures snapshot the original placement and restore it on Escape. Pivot is a click. Space/middle pan is consumed as workspace navigation during ghost editing. None of this mutates a scene node, changes the undo history or reaches normal sequence export. The project file contains no selection, clipboard, ghost transform or onion colors. Playback hides ghosts.

[Workflow guide](../ui/frame-by-frame.md) · [Results](../research/f1-results.md)
