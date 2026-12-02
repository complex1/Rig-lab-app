# Frame-by-frame animation · F1

> Navigation in 0.31.0: earlier workspace/page names in this guide map to tools and named windows in the Window menu. See the [persistent workspace guide](persistent-workspace.md). Earlier captures show the interface at their recorded milestone.

Rig Lab **0.24.0** adds an exposure sheet, range timing operations, magnetic onion skins and Shift & Trace. Open [Timing Studio](../../output/f1-timing.riglab), then choose **Draw → Drawing → Exposures**. The timeline header also offers **Exposures** beside Keyframes and Curves.

## Make your first sequence

1. In Setup, choose **New drawing layer + cell**. A drawing layer contains reusable cell groups. Vector shapes, brushes, text and raster paint layers can live inside each cell.
2. Click **Draw held cell** to open the drawing tools. Draw with the existing vector tools, or create a raster paint layer inside the cell and paint it. Finish any pending path, text or paint operation before changing cells.
3. Return to **Exposures**. Seek forward using the frame field, sheet or Next entry. Choose **New empty cell** for a fresh drawing or **Duplicate held cell** for an independent variation. Draw the next pose.
4. Open the exposure sheet. A dot marks a new exposure entry, a vertical bar means the preceding cell holds, and a dash means blank. Select a range, then use **Cells & timing** to change its duration, repeat it or generate more cells.
5. Click Play in the timeline header, or focus the sheet and press Space. This enters Animate and plays ordinary drawing exposures. Pause, select a cell, and use **Draw held cell** to return to Setup.
6. Save normally. Deliver uses the same held-cell sampling as playback. Onion skins and their placements stay outside the saved artwork and exported frames.

![Exposure sheet](../../output/f1-exposure-sheet.png)

## Select and navigate

Click a grid cell to seek and select its held drawing. **Shift-click** extends a rectangle across frames and drawing columns. Drag from outside the current selection to select a range; Shift-drag extends from its starting cell. Double-click a nonblank cell to draw in it.

Click a column header to select that drawing's whole shot. Shift-click another header to extend across columns; Cmd-click toggles columns. Click a frame number to select that frame across all drawing columns; Shift-click extends the frame range. **From / Through** fields give exact inclusive endpoints; engine operations use an exclusive end internally.

With the sheet focused:

| Input | Action |
| --- | --- |
| Arrow keys | Move one frame or drawing column |
| Shift + arrows | Extend the range |
| Alt + Up / Down | Previous / next exposure entry |
| Cmd+A | Select all drawing columns for the shot |
| Cmd+C / Cmd+V | Copy / paste exposure timing within this project |
| Delete / Backspace | Blank the selected span; retain artwork and the following exposure |
| N / D | New empty / duplicate held cell, then open drawing tools |
| Space | Play / pause |
| Escape | Cancel a range drag or restore its prior selection |
| Cmd+Z / Cmd+Shift+Z | Undo / redo committed edits |

Keyboard actions follow focus. Typing in a field retains normal text-editing shortcuts. The sheet scrolls vertically through frames and horizontally through columns; only visible rows are drawn.

## Move, repeat and copy

Drag **inside** a selected range to move its timing. The amber outline previews the destination. Release commits one undoable edit; Escape cancels. Unselected occupied destination frames reject the move. Use the menu's **Move to frame** for an exact destination.

Copy/Paste retains sparse timing, holds and blanks. Normal paste within the same column reuses the original cells: editing that cell changes every exposure using it. **Independent paste** clones artwork so the new cell can change separately. Pasting into another drawing column always creates independent cells and preserves their scene placement. Text, raster pixels and cell resources are copied through the ordinary layer commands.

**Replace destination** explicitly permits Paste to replace occupied frames. It does not relax Move's protection. The clipboard is local to this project's open tab, stores references to source cells, and is not saved or shared through the operating system clipboard. Source artwork edits made after Copy are reflected in a later Paste. Deleted sources or another project's clipboard are rejected.

**Repeat range after selection** copies the selected timing immediately after its end. In Timing Studio, select Ball frames **0 through 19**, then Repeat to make a second bounce at frames 20–39. Select Contact with it to repeat the painted accent too. The second cycle reuses cells unless Independent paste is enabled.

## Cells and timing controls

| Control | Effect |
| --- | --- |
| Blank | Remove visibility only inside the range; restore the original held value at its end |
| Hold first cells through selection | Extend each column's first sampled cell through the range |
| Reverse selected timing | Reverse the sequence and the duration of every held/blank segment |
| 1 / 2 / 3 frames | Give each selected exposure segment that duration and shift following drawing exposures |
| Cell spacing + Apply custom duration | Set a duration from 1–120 frames per selected segment |
| Generate empty cells in range | Create independent empty cell groups at the chosen spacing |
| Generate independent copies in range | Copy the cell originally held at each spacing position; blank positions produce empty cells |
| Insert blank frames | Insert a blank span at the range start and shift later exposures |
| Insert held frames | Extend the preceding hold through an inserted span and shift later exposures |
| Delete frames and close timing gap | Remove the span and pull following exposure entries earlier |

Ripple operations affect **only the selected drawing columns' exposures**. They do not shift bone/layer/action keys, sound, camera animation or the shot's Out frame. Review synchronization and extend Out explicitly when needed. Blank does not delete cell artwork; unused cells remain available for reuse.

Every timing command is atomic, respects inherited locks, and makes one undo entry when it changes the document. Invalid ranges, missing cells, occupied destinations and capacity limits leave the project unchanged. A command creates at most 256 independent cells; larger jobs should be split into smaller ranges.

## Magnetic onions

Enable **Show onion skins** in Exposures. **Magnetic · neighboring cell entries** chooses the nearest distinct past and future exposed cells, skipping blanks and repeated references to the same held drawing. It is timing-based selection, not spatial image tracking. Choose up to three ghosts per side. Disable Magnetic for exact frame-offset sampling with **Spacing**.

Past and future have independent color/opacity controls. Distant ghosts fade further. Setup shows rest geometry consistently with normal Setup drawing; Animate shows evaluated geometry. Ghosts disappear during playback. They never appear in Deliver output.

![Shift & Trace](../../output/f1-shift-trace.png)

## Shift & Trace

Expand **Shift & Trace** under onion controls. Choose **Past ghosts** or **Future ghosts**. X/Y offsets use scene pixels, Rotate uses degrees, Scale is a multiplier, and Pivot defines the center of rotation/scaling. Each side has independent settings.

Choose **Move**, **Rotate** or **Scale**, then drag the canvas. **Set pivot** uses a canvas click. Amber feedback identifies the active control. Escape during a drag restores its original placement; **Done · draw normally** returns to the drawing tool. Space-drag/middle-drag pans the workspace. **Reset selected side** or **Reset all placement** restores the original ghost view.

These placements only help align reference drawings while tracing. They do not transform cells, author camera/layer keys, create undo entries or enter project saves. Settings follow open project tabs in memory and reset on reopen. Finish a pending drawing edit before activating ghost controls.

[Compact view](../../output/f1-compact.png) · [Drawing tools with ghosts](../../output/f1-drawing.png) · [Implementation contract](../architecture/frame-by-frame.md) · [Verification](../research/f1-results.md)
