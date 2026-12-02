# Raster paint and eraser · D2

> Navigation in 0.31.0: earlier workspace/page names in this guide map to tools and named windows in the Window menu. See the [persistent workspace guide](persistent-workspace.md). Earlier captures show the interface at their recorded milestone.

Rig Lab **0.21.0** adds editable pixel layers. Open **Draw → Drawing → Draw**, then choose **Raster paint** or **Raster eraser** from the drawing-tool menu. Vector brush remains available for filled vector ink.

## Create and paint

1. Choose **Setup**. Select the group that should contain the paint, or select existing artwork to use its parent. With no layer selected, the document root is used.
2. Open **New layer size** to review dimensions. **Use project size** matches the project up to the 2048-pixel raster limit. Width/height describe the next new layer.
3. Click **New paint layer**. The transparent layer appears in Layers and becomes the paint target. Rename, reorder or group it using the normal Layers controls.
4. Choose a preset, paint color and diameter. Drag to paint; click for a dot. Release commits one stroke. **Undo/Redo** restores exact prior pixels.
5. Choose **Raster eraser** to remove pixels from this layer. Softer edges and reduced flow give a gradual erase. Other layers show through erased areas.
6. Save as `.riglab`. Animate the finished layer with the normal transform tools and export through Deliver.

Existing imported PNG/PSD image layers remain packaged source images. Create a paint layer alongside them; this release does not convert imported images into paint layers. Select a paint layer in Layers or the **Paint layer** menu to make its target explicit.

Painting edits source pixels in Setup. To paint within a held drawing, select its cell/group or the exposure controller's current cell before creating a layer. Reused cells share those pixels across exposures. Duplicate the cell or paint layer for an independent variation.

![Paint layer and procedural brush studies](../../output/d2-paint.png)

## Controls

| Control | What changes |
| --- | --- |
| Hard round / Soft round | Starter hardness and flow for opaque ink or a soft buildup |
| Grain / Canvas | Original procedural coverage textures with reduced flow |
| Paint color | Solid RGBA color for the next paint stroke |
| Diameter | Maximum brush diameter in layer pixels, 1–512 px |
| Hardness | Width of the soft edge: higher values give a firmer rim |
| Flow per dab | Paint/erase strength of each dab; repeated overlap accumulates |
| Use tablet pressure | Pressure controls diameter; unavailable pressure uses full width |
| Min pressure width | Width ratio at zero reported pressure, 5–100% |
| Dab spacing | Spacing relative to the minimum brush width; lower values create more overlapping dabs |
| Texture | Solid, Grain or Canvas coverage, fixed in layer-pixel coordinates |
| Stroke blend | Normal, Multiply or Screen composition into this paint layer |
| Clear pixels | Clears the selected paint layer in one undoable operation |

Expand **Pressure, texture & blend** for secondary settings and scroll inside the inspector as needed. The pressure summary states whether the editor has a recent sample or is using full mouse width. The D1 macOS adapter is installed and software-tested; **physical tablet/driver pressure and latency acceptance is still pending**. Pressure-disabled mouse strokes use full width.

Flow is not a maximum opacity for the entire stroke: overlapping dabs accumulate. Paint-color alpha also reduces each paint dab; the eraser uses its own flow/coverage independently of paint-color alpha. Stroke blending modifies pixels on the target layer. For blending/masking the entire layer against other artwork, place it in a group and use the existing Compositing controls.

Grain/Canvas are procedural masks. Loading custom bitmap brush tips and a texture-asset library remain future work.

## Preview, finish and cancel

The canvas shows pending paint or erasure immediately. The amber ring indicates the brush's maximum diameter; a pressure stroke may be narrower. Settings, color, destination and transform are frozen at stroke start. Release or **Finish** commits; **Escape**, **Cancel**, Delete/Backspace or a cancelled touch discards the pending stroke.

Pending pixels are absent from saved projects, recovery and exports. They follow their project tab in memory. Finish or cancel before closing that tab; recovery does not preserve an unfinished stroke.

If the target is locked, hidden, deleted, moved or changed during a draft, finishing reports the reason and retains the preview. Restore the target and retry, or cancel. A stroke that changes no pixels leaves history and the saved state unchanged.

![Pending eraser preview](../../output/d2-eraser-preview.png)

## File and workload limits

Paint layers support up to **2048×2048 pixels**, with **64 MiB of aggregate raster canvas capacity** and at most **64 paint layers** per project. Empty pixels use sparse storage, but the capacity limit reserves space for rendering each canvas. Pixel data is RGBA8. Existing project image/audio/package limits still apply.

A stroke accepts **1024 input samples**, **8192 dabs** and up to **16,777,216 pixel visits**. If a bound is reached, the last valid preview remains and feedback explains that later motion was not recorded. Release and start another stroke. Raster undo also has a 128 MiB tile-payload budget within the editor's existing history-entry limit; older undo entries expire when necessary.

Projects now save as document **schema 13**, package **container 2**. Older projects migrate without rewriting their source file on open. Use **Save As** to keep an older project available to an earlier editor. Raster painting does not add freeform mesh warping, raster resizing, per-pixel animation or high-bit-depth source pixels.

## Practice

Open [Paint Studio](../../output/d2-paint.riglab). Its original study contains a pressure-width teal stroke, coral grain, blue canvas texture and an erased vertical gap. Paint in the empty space, switch to eraser, then undo/redo. Duplicate Paint study and clear or repaint the copy to compare independent versions. Use the layer transform tools in Animate to move the finished artwork.

[Compact view](../../output/d2-paint-compact.png) · [Verification](../research/d2-raster-results.md) · [Engine/storage contract](../architecture/raster-painting.md)

```sh
./target/release/rig-lab-editor --project output/d2-paint.riglab --workspace draw --draw-tool raster --select-layer "Paint study"
./target/release/rig-lab-editor --audit-raster --smoke-test /tmp/d2-native.png --recovery-dir /tmp/d2-recovery
```

Use new owned audit paths. The audit creates its own `.raster.riglab` fixture, `.raster.frames` and `.tabs.raster.json` report and refuses to overwrite an existing fixture. Synthetic pressure verification does not substitute for physical tablet testing.

## Connected fill

[D3 Raster bucket](fill-topology.md) fills connected pixels on an editable paint layer with tolerance and a cancellable incremental preview. It commits through the same tile history/storage path.

## R1 raster deformation

Version 0.25.0 adds [editable raster meshes](raster-deformation.md). Choose **Rig this paint layer with a mesh**, build source topology and bone weights in Setup, then pose vertices/pins in Animate. Paint continues to edit the source tiles in Setup; deformation never bakes or replaces them. Schema 15 retains mesh UVs, weights and ordinary motion keys.
