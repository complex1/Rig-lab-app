# Layers panel · 0.19.1 repair

> Navigation in 0.31.0: earlier workspace/page names in this guide map to tools and named windows in the Window menu. See the [persistent workspace guide](persistent-workspace.md). Earlier captures show the interface at their recorded milestone.

The Layers panel supports selection sets, drag/drop hierarchy editing, fixed row controls and deletion. Document schema remains **12**. The eye and the Visible property read the layer's current authored visibility in Animate, including visibility keys and actions, instead of repeatedly reading its setup default.

## Select layers

- Click a layer name/type area to select one layer.
- Cmd-click adds or removes a layer. Shift-click selects a visible range from the selection anchor. Cmd+Shift extends the current set with a range.
- With the layer list focused, Cmd+A selects visible matching layers. A search's context ancestors and the document root are excluded unless an ancestor itself matches the search.
- Multi-selection follows its project tab. Canvas selection chooses a single active layer. The inspector identifies when several layers are selected; its property and canvas transform fields edit the active layer.

Selected rows share a highlight. The document root is selectable for inspection and visibility/locking, but cannot be moved, duplicated or deleted.

## Organize the hierarchy

Drag the name/type area of a layer. Dragging an already selected row carries the current selection; dragging another row selects that row first.

| Drop target | Result |
| --- | --- |
| Upper/lower edge of a row | Insert the selection before/after that row in its parent |
| Middle of a group | Append the selection inside the group and reveal its contents |
| Document root row | Append the selection at the root |
| Pinned **Drop to document root** zone | Move the selection out to the root even while the list is scrolled |

A line or group outline shows the target; invalid targets use an error color and message. Scrolling near the list's top/bottom reveals more targets while dragging. Dropping outside a target or cancelling a drag leaves authored data unchanged. Right-click offers **Move selection to document root**, duplicate/linked-copy actions, delete and the property inspector.

Up/down toolbar buttons move a selection of siblings as an ordered block. Dragging several layers preserves document order. Selecting both a group and its descendants moves/deletes the group once. A move keeps setup world placement through the existing reparent command; existing animation channels retain their local values and can evaluate differently under a new animated parent. Locks, cycle prevention and rig/drawing/control validation remain authoritative. A rejected operation leaves the whole selection unchanged.

## Visibility, locks and deletion

Eye and lock controls stay pinned to the right edge at narrow widths and deep nesting. They have separate hit areas from row selection and stable identities when names, icons or hierarchy order change.

The eye toggles the layer's own visibility. In Setup this edits its default; in Animate it edits the current visibility key under the existing Auto-key policy. With Auto-key off, an existing key at the current frame can be changed; otherwise the status explains that a key or Auto-key is required. A switch/exposure or hidden ancestor can still suppress artwork whose own eye is open. Such suppression dims the row and is explained by the eye's tooltip; toggling its own flag does not override the controlling switch/drawing.

The lock toggles the layer's own lock. A parent lock is inherited; unlock that parent before editing its descendants. Locked moves/deletes and deletion of groups containing locked layers remain protected by the document commands.

The trash button deletes the selection. Delete/Backspace does the same while the layer list has focus, in both Setup and Animate. Typing in search/property fields keeps its keyboard input; focused timeline/drawing shortcuts retain their own meaning. Deleting several layers, moving several layers or duplicating a selection creates one undo entry. Undo restores the authored hierarchy/resources, and redo preserves the resulting IDs.

## Practice and verification

Open [Layer Studio](../../output/layer-panel.riglab). Character contains Ribbon and Orbit; Props is a destination group; Details contains a deep group chain for testing compact row controls. Try Cmd-clicking Ribbon and Orbit, dragging into Props, dropping back at the root and undoing. The layer list and inspector scroll at compact sizes.

[Results and captures](../research/layers-results.md) record synthetic pointer/keyboard checks and scope. Physical trackpad/tablet and accessibility acceptance remain separate work.

```sh
./target/release/rig-lab-editor --audit-layers --smoke-test /tmp/layers-native.png --recovery-dir /tmp/layers-recovery
./target/release/rig-lab-editor --project output/layer-panel.riglab --workspace draw --tool select --select-layer Ribbon
```

Use new owned audit paths. The audit writes `layers-native.tabs.layers.json` and creates a separate `layers-native.layers.riglab`; it refuses to overwrite an existing practice fixture.
