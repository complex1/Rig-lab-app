# UX4 timeline and curve editing

> Navigation in 0.31.0: earlier workspace/page names in this guide map to tools and named windows in the Window menu. See the [persistent workspace guide](persistent-workspace.md). Earlier captures show the interface at their recorded milestone.

Version 0.15.0 groups animation channels by their owning layer, bone, camera or named controller. The Keyframes and Curves views share channel search, selection context and time navigation. Grouping and editing gestures are editor state; document schema 12 and the animation evaluator remain unchanged.

## Find a channel

All channels shows the shot's animation grouped in artwork/hierarchy order, followed by bones, camera and controllers. Channel names inside a group omit the repeated object name. Full names and hierarchy paths appear on hover. Selected object follows the active artwork or bone selection; a selected artwork group includes its animated descendants. Controller channels associated with that artwork are included. A selected global channel can retain its camera/controller group in Selected object mode.

Search matches object, channel and controller names. Filtering or changing object scope removes excluded tracks from key selection. Collapsing a group retains its selection: the group summary shows its keys, with selected keys in amber. Clicking a summary marker selects all keys at that frame in that group. Expanding the group shows individual channels. The + action beside a channel explicitly inserts or updates a sampled value at the current frame, including with Auto-key off. Locked artwork disables insertion and editing.

## Select and retime

- Click a key for a single selection. Shift or Cmd toggles individual keys.
- Drag empty key space to box-select across rows. Shift adds the rectangle to the selection; Cmd toggles the rectangle against the preceding selection.
- Drag selected keys to retime them together. Their relative spacing is retained. Alt held when the drag starts duplicates the keys; releasing Alt before the pointer does not change that intent.
- Dragging previews the result without editing the document. Release commits one undoable change. Escape cancels; returning to the starting time creates no edit.
- Snap is a frame-delta step. An off-grid key does not jump to another frame when picked up. Numeric offsets in Key actions provide precise move/duplicate operations.
- Duplicating selects the new key identities. Occupied destinations, frame-range violations and locked targets reject the complete operation. No track is partially retimed.

The timeline owns its keyboard actions when it has focus. Cmd+A selects keys displayed by the current filter and time view, including collapsed group summaries. Delete/Backspace removes selected keys even while Setup is active, and never routes that timeline action to artwork deletion. Alt+Left/Right nudges selected keys by the snap step; Shift multiplies that step by ten. Escape clears an idle selection or cancels an active gesture. Typing fields keep normal text input.

Key actions also provides selection, deletion, numeric offsets and group expansion/collapse. Right-clicking the key area exposes active-channel insertion and selection actions. Interpolation changes show Mixed when the selection differs. A selection containing discrete channels permits only Step; select numeric keys to apply Linear, Smooth or Bézier.

## Navigate time

Fit shot restores the authored shot range. Fit keys includes filtered channels' keys, including those outside a trimmed shot. Fit selection frames the selected keys. Zoom centers around the current frame; Earlier/Later moves the visible range. These operations neither trim the shot nor create animation keys. Ruler seeking retains the shot's ordinary playback bounds.

The selection count identifies keys outside the visible time window. Such keys remain selected for explicit retiming; zooming does not silently change a selection. Off-shot keys remain authored and can be brought back into the shot. The supported key-frame range remains `[0, 1,000,000)`.

## Refine curves

Curves keeps a grouped channel browser visible on the left. Choose a channel there, then choose X/Y, RGBA or Value as appropriate. Previous segment, Next segment and the segment picker identify the outgoing interval explicitly.

**Value curve** shows sampled channel values against actual frame numbers. Angles use degrees, positions use pixels, scale/zoom use multipliers, and normalized values retain 0–1 units. Select a plotted key to inspect its frame and component value. Dragging one key changes its time and the selected component together; Shift constrains the dominant axis. Other components, interpolation and key identity are preserved. Existing-key edits are explicit and do not depend on Auto-key. A completed drag is one undo operation; Escape discards the preview. Collisions or invalid evaluated constraints reject the edit.

The graph shows authored channel sampling before character drivers such as IK, action mixing and correctives. It does not promise the final solved bone angle or screen-space position. The channel inspector uses each scalar channel's actual bounds, including camera zoom values above one.

**Segment easing** exposes the outgoing key's Step, Linear, Smooth or Bézier behavior. Time handles are normalized to 0–1 and stay ordered; value handles support −4 to 5 for overshoot. The chart includes the current handles, including overshoot outside 0–1. Dragging a handle previews the easing; release applies one interpolation edit. Numeric fields retain ordinary drag/typing history transactions. The normalized easing is shared by all components of the channel; this is not an independent value-tangent system for each component.

Discrete visibility, switch and alternate-rig tracks explain their Step behavior and provide a route back to Keyframes. A single numeric key can be edited in Value curve; a second key is needed for segment easing.

## Persistence and acceptance

Search, collapse, zoom, selection and gesture previews remain outside project packages and recovery. Changing project tabs clears transient timeline state. Workspace navigation and undo discard incomplete pointer previews. Existing typed tracks, IDs, key commands, save/recovery guarantees and rendering paths remain authoritative.

Acceptance covers single/add/toggle/box selection, collapsed summaries, multi-channel moves, duplicates, collisions, locks, focus-sensitive deletion, graph value/easing drags, cancellation, undo, compact layouts and reopening the practice project. Physical mouse/tablet/trackpad feel and assistive-technology acceptance remain separate checks.

```sh
./scripts/editor run --release --locked -- --project output/ux4-timeline.riglab --workspace animate --timeline-channel 'Parcel · position' --timeline-view keys
./scripts/editor run --release --locked -- --project output/ux4-timeline.riglab --workspace animate --timeline-channel 'Parcel · position' --timeline-view value
./scripts/editor run --release --locked -- --project output/ux4-timeline.riglab --workspace animate --timeline-channel 'Parcel · position' --timeline-view easing
```
