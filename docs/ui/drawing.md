# Drawing and point editing · UX5

> Navigation in 0.31.0: earlier workspace/page names in this guide map to tools and named windows in the Window menu. See the [persistent workspace guide](persistent-workspace.md). Earlier captures show the interface at their recorded milestone.

Implemented in Rig Lab **0.16.0**, using the existing schema-12 geometry, drawing-cell, style and history commands.

## Start a drawing

Choose **Draw → Drawing → Draw**, or press **P**. The canvas option row names the active tool and its gesture. The inspector groups destination, new-shape appearance, tool-specific settings and pending-path actions.

| Tool | Input | Options |
| --- | --- | --- |
| Pencil | Drag; release finishes one stroke | Fill/stroke, width in document pixels, open/closed path, smoothing |
| Pen path | Click anchors; Enter/Finish completes; double-click also finishes | Fill/stroke, width, open/closed path, smoothing; Backspace removes the last pending point |
| Rectangle | Drag opposite corners | Fill/stroke, width, Square and Draw from center |
| Ellipse | Drag opposite corners of its bounds | Fill/stroke, width, Circle and Draw from center |

Shift temporarily enables Square/Circle. Alt temporarily enables Draw from center. Constraints use the destination group's local axes, so the preview and completed shape agree inside transformed groups. Space-drag or middle-drag pans the canvas. Pencil/pen/shape tools use uniform outlines. [D1 vector brushes](brushes.md), [D2 raster painting](raster-painting.md) and [D3 topology](fill-topology.md) add the separate advanced workflows.

Choose a destination group or create **New drawing layer + cell**. The app checks the destination before starting: it must exist, be visible, unlocked, have an invertible transform, and be exposed at the current frame if it belongs to a drawing cell. A blank exposure needs a cell first. Enable fill or stroke, or choose a linked style. Linked styles control paints; switch to brush paints to change the next shape independently.

## Pending paths

Pending geometry is amber, with explicit first/end markers. Pen adds a live guide to the pointer. The option row shows **DRAFT**, the point count, Finish and Cancel. Click the first Pen point after at least three points, or choose **Close & finish**, to close the path.

Drafts keep their starting destination, frame, transform, tool settings and brush paints. Finish/Cancel comes before changing those controls. If finishing fails, the draft remains available. Restore a missing/locked destination or undo a changed destination transform, then retry. Invalid small/unfinished shapes also retain their draft. A completed shape is one undoable command; structural undo retains the document's monotonic ID allocator while restoring the artwork.

Escape cancels the draft and keeps the drawing tool active. Backspace/Delete removes the last Pen point; with the other drawing tools it cancels the draft. Drawing keys do not delete the selected artwork layer. The timeline owns key deletion while it has focus; choose the drawing tool or click the canvas to resume draft shortcuts. Text fields retain their own keyboard input.

Workspace changes suspend a pending path and show **Pending drawing path · not saved**, with Resume/Discard actions. Switching projects retains each open project's drawing state. Closing a project with a pending path returns to that path so it can be finished or cancelled. Drafts are transient: saving, recovery and exports contain only completed artwork; restarting the application does not restore drafts.

## Edit anchors and handles

Select a vector shape and choose **Points · A** in Setup, or use **Edit shape points** in Drawing. The canvas row exposes Handles, Move attached handles and Snap. The inspector adds point IDs and local X/Y fields with pixel units.

- **Squares** are anchors; **circles** are Bézier handles. Guide lines connect each handle to its own anchor.
- Selected points have an amber ring; hovered points show a ring and Anchor/Handle label. Locked/shared-locked geometry has muted markers and an explanation.
- Click selects a point without changing the document. Click another shape to edit its points.
- Drag preserves the pickup offset. An anchor moves attached handles when the option is enabled; Alt leaves those handles in place. Dragging a handle changes that handle independently.
- Shift constrains movement to canvas X/Y. Snap rounds the movement delta, preserving off-grid pickup and return positions. Numeric X/Y fields edit shape-local coordinates without pointer snapping.
- A pointer drag previews the whole shape, including shared geometry, without changing authored data. Release validates and creates one command. Escape cancels, and returning to the starting position creates no edit. Navigation also cancels a point preview.
- Hide Handles removes their markers and hit targets. Stable point/contour/segment IDs and existing rig/animation references remain intact.

Point editing respects inherited locks and locked linked copies or clip users. Unexposed drawing cells cannot receive new point drags. Delete in Points does not delete the shape; use the explicit layer action in Layers. [D3 topology](fill-topology.md) adds point removal, subdivision, joining/welding and repair. Corner/smooth/symmetric tangent modes remain later work.

## Held drawings

**Drawing → Exposures** shows the current cell, hold range and reuse count. Choose **Draw held cell** to return to Setup drawing. Editing a reused cell changes all its exposures; **Duplicate held cell** makes an independent variation, and **New cell** creates an empty group.

[F1 frame-by-frame](frame-by-frame.md) adds a full exposure sheet with drawing columns, frame rows, rectangle selection, drag moves, copy/repeat, independent paste, holds/blanks and timing/ripple commands. Magnetic onions select distinct neighboring cells; Shift & Trace changes only ghost placement. Pending path/text/paint/fill edits protect the active drawing destination. Read the [complete control guide](frame-by-frame.md) for shortcuts and timing scope.

Before the first entry a drawing is blank; its last entry holds onward. Blanking a selected range restores its following hold. Drawing exposures remain separate from property keys. Ghosts are editor-only and stay out of saves and exports.

## Review

Open [Drawing Studio](../../output/ux5-drawing.riglab), select Ribbon and press A. Drag an anchor, its handles, and numeric coordinates; compare Shift/Alt/Snap behavior; undo and redo. Press P to draw another shape. In Exposures, inspect frames 6, 18 and 30, then duplicate the held cell at frame 6.

[Results and native captures](../research/ux5-results.md) record automated coverage and remaining physical-input/accessibility acceptance. Reproduce the focused audit with a new owned output path:

```sh
./target/release/rig-lab-editor --audit-drawing --audit-tabs --smoke-test /tmp/ux5-native.png --recovery-dir /tmp/ux5-recovery
./target/release/rig-lab-editor --project output/ux5-drawing.riglab --workspace draw --tool points --select-layer Ribbon --point-index 0
```

## D1 vector ink

Version 0.20.0 adds [Vector brush](brushes.md) alongside the existing pencil/pen/shape tools. Pressure, response, minimum width, smoothing and taper controls produce filled vector artwork. Mouse fallback and pending physical tablet acceptance are explicit. [D2 raster painting](raster-painting.md) now provides a separate pixel workflow. [D3 topology](fill-topology.md) and [D4 editable text](editable-text.md) now extend these workflows.

## D2 raster painting

Version 0.21.0 adds [Raster paint and Raster eraser](raster-painting.md) with editable pixel layers, hardness/flow, pressure width, procedural coverage textures and stroke blending. Paint in Setup; animate the resulting layer with ordinary transform tools. Schema 13 stores committed tiles; pending previews stay out of saves and exports.

## D3 fill and topology

Version 0.22.0 adds [Vector region fill, Raster bucket and topology editing](fill-topology.md). Region/bucket previews stay outside save/recovery/export until Finish. Points includes edge insertion, deletion, anchor snapping, join/weld and repair. Shared geometry is explicit; point-animation removal requires a reviewed choice and weighted bindings are updated for the new control points.

## D4 editable text

Use **Draw → Drawing → Text** to place and edit text with shaped Unicode, font selection, wrapping/alignment and spacing. Text drafts use Finish/Cancel; Properties offers Edit text and reversible Convert to outlines. Stored glyph caches retain output when local fonts are unavailable. [Full text guide](editable-text.md).
