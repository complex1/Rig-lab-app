# Fill and topology tools · D3

> Navigation in 0.31.0: earlier workspace/page names in this guide map to tools and named windows in the Window menu. See the [persistent workspace guide](persistent-workspace.md). Earlier captures show the interface at their recorded milestone.

Rig Lab **0.22.0** adds vector region fill, raster bucket fill and point/edge topology editing. Open [Topology Studio](../../output/d3-topology.riglab) to practice. Work in **Setup**; the results use ordinary editable shapes or raster pixels and normal undo/save/export.

## Insert, delete and close

1. Select **Curved boundary** in Layers and press **A** for Points. Properties opens the point inspector.
2. Choose **Insert anchor** mode and click an edge. The amber edge/dot previews the split position. A cubic divides without changing its rest curve. The new anchor is selected.
3. Return to **Edit points**. Click an edge to inspect it, adjust **Split position**, then click **Insert anchor** for a numeric split. Parameter percentage measures curve parameter, not distance along the curve.
4. Select an anchor and press Delete/Backspace, or use **Delete point**. Surviving neighbors connect with a straight edge. Deleting a handle straightens its cubic; it does not merely hide the handle.
5. Choose a contour and use **Open contour** or **Close contour**. Closing creates a straight closing edge. A real curved loop with coincident endpoints can remain geometrically closed after removing the Close marker; move its endpoint if an actual gap is needed.

Whole-layer deletion still belongs to Layers. Keyboard deletion respects text-field/timeline focus. Topology edits apply to exposed source artwork, with locks and linked geometry checked before commit.

![Point and edge topology controls](../../output/d3-points.png)

## Snap, join, weld and repair

**Grid snap** retains the existing movement grid. **Anchor snap** aligns a dragged anchor to another anchor within ten screen points on this geometry. It respects Shift axis constraints and keeps both point identities; use Weld for an actual merge.

Select an anchor, then **Cmd-click** a second anchor. The primary uses the existing amber selection; the second has a teal ring. Expand **Join, weld & repair**:

| Control | Result |
| --- | --- |
| Join endpoints | Connect two open contours, orienting them as needed; two ends of the same contour close it |
| Weld anchors | Keep the first anchor's position/ID and merge the second within tolerance; nearby open ends also join |
| Weld tolerance | Maximum layer-space distance for the merge, up to 100 px |
| Repair tolerance | Distance used to recognize collapsed edges/coincident seams, up to 20 px |
| Repair collapsed edges & seams | Remove degenerate edges, unify closed seams and prune empty walks; repeated clean repair makes no undo entry |

Use **Join study**: select the two nearly coincident center endpoints, Cmd-click the second, then Weld at 1 px tolerance. Use **Repair study** to remove its duplicate starting anchor. Repair does not invent missing contours, remove useful curved loops or automatically close arbitrary gaps.

## Shared geometry and rigging

Expand **Shared geometry & animation** before changing rigged artwork. Every linked shape and clipping user shares the geometry edit. Locked linked copies prevent the edit. Equal coordinates alone do not make an edge shared; shared endpoint/control IDs do. Identical shared edges subdivide together, including reversed edges.

Weighted bindings, including alternate captures, are updated for the resulting point set. New subdivision controls interpolate weights; existing rigid binding remains. Review Test pose afterward because edited topology/interpolated weights can change posed deformation. Independent duplication is the route for a copy that should have different topology.

Point tracks and corrective data need an explicit choice. If present, edits are blocked until **Remove point tracks/correctives and empty actions/clips** is checked. This clears point tracks for all linked shapes, their action point tracks and corrective drivers. Empty actions, dependent clips and clip-weight tracks are removed too. Other animation remains. **Undo restores the removed data.** The checkbox resets after a successful edit.

Live Boolean results must be baked/removed before editing generated topology. Opening a required closed Boolean source is rejected with a reason; the scene stays unchanged.

## Fill a vector region

1. Select an unfilled closed boundary in Layers, then choose **Draw → Drawing → Draw → Vector region fill**.
2. Pick **Fill color**. Click inside a region. An independent fill appears as a preview below the boundary.
3. Review and press **Finish**, or Escape/Cancel to discard. One undo removes the new fill.
4. Try **Hole boundary**: click outside its inner rectangle. The hole stays empty. Clicking inside the hole rejects the fill.

Adjacent and overlapping closed contours define separate fill cells. Every contour in the selected boundary must be closed; use Points → Close/Repair before filling. The operation samples the selected geometry, not unrelated layers or an arbitrary open line network.

**Boundary quality** sets flatten tolerance, 0.05–2 layer pixels. Lower values follow curves more closely. The new region is polygon geometry and can be point-edited normally. It is independent and unbound: changing/animating/rigging the original boundary does not automatically update it. Group both pieces or rig the new fill explicitly when needed.

For an already filled shape, use **Recolor whole shape**. Clicking its filled area changes all its fill contours immediately in one undo step, preserving its outline and holes. Detach linked styles in Styles before local recoloring. Use **Remove boundary fill** to clear an unlinked local fill in one undo step before making region copies. Region copies require a truly absent fill, rather than merely zero-alpha paint.

![Pending vector region fill](../../output/d3-vector-fill.png)

## Fill connected raster pixels

1. Select **Fill compartments**, then choose **Raster bucket** in the drawing-tool menu. For new artwork, create/configure a paint layer with the D2 Raster paint tool first.
2. Pick the replacement **Fill color** and **Tolerance**. Tolerance is the maximum per-channel RGBA difference from the seed pixel, on a 0–255 scale.
3. Click the left compartment. The scan advances in chunks; the canvas previews pixels while the document stays unchanged. The divider keeps the right compartment empty.
4. When the status says **Ready**, press **Finish**. Escape/Cancel discards the pending scan. No pixels commit before Finish.

The bucket follows four connected neighbors on the selected paint layer. It does not sample merged artwork, diagonal-only connections or imported image layers. Replacement uses the chosen RGBA exactly; it does not accumulate brush flow. Zero-alpha fill erases the matching region. Matching color at zero tolerance changes nothing and adds no history entry.

![Pending connected raster fill](../../output/d3-bucket.png)

## Drafts, files and limits

Settings and sources are captured at fill start. If source geometry/pixels, placement, visibility or locks change, finishing reports the reason and retains the draft. Restore the source or cancel. Drafts follow project tabs in memory; inactive bucket scans pause. Pending fills are absent from saves, recovery and export, and closing a pending tab uses the existing guard.

Topology tools allow 32,768 points, 16,384 segments and 4,096 contours; one repair removes at most 1,024 collapsed edges. Region copies allow 128 source contours and 8,192 flattened/result vertices. A complex boundary may require a larger flatten tolerance or simpler geometry. Raster bucket work stays within the existing 2048×2048 layer limit and scans up to 65,536 queued pixels per update. These are initial bounds, with physical input/accessibility and larger scenes still awaiting acceptance.

The file remains **schema 13 / container 2**. Results are ordinary vector geometry, paint and raster tiles. [Verification](../research/d3-results.md) · [Engine/data contract](../architecture/fill-topology.md) · [Compact view](../../output/d3-points-compact.png)

```sh
./target/release/rig-lab-editor --project output/d3-topology.riglab --workspace draw --tool points --select-layer "Curved boundary" --point-index 0
./target/release/rig-lab-editor --audit-topology --smoke-test /tmp/d3-native.png --recovery-dir /tmp/d3-recovery
```

Use new owned audit paths. Audits create their own `.topology.riglab`, reports and small frame exports, and refuse to overwrite an existing practice fixture. `--fill-preview` prepares a read-only synthetic preview only with `--smoke-test`.
