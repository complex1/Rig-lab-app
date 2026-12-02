# Raster deformation · R1

> Navigation in 0.31.0: earlier workspace/page names in this guide map to tools and named windows in the Window menu. See the [persistent workspace guide](persistent-workspace.md). Earlier captures show the interface at their recorded milestone.

Rig Lab **0.25.0** adds editable triangle meshes for raster paint and imported images. Open [Woven Motion](../../output/r1-woven-motion.riglab) to compare a source PNG with the animated paint layer. The source pixels stay editable. In this practice scene, choose **Woven source image** in Setup to experiment with source topology; choose **Woven paint** in Animate at frame 24 to inspect the finished rig. To create a mesh from scratch, add another paint layer or PNG.

## Create and animate a mesh

1. Select a raster paint layer or imported PNG in Layers. In Properties, click **Rig raster mesh**. Raster paint also offers **Rig this paint layer with a mesh**. You can go directly to **Rig → Controls → Mesh / pins** with the image selected.
2. Enter **Setup**, choose grid Columns/Rows, and click **Create raster mesh**. The grid uses 2–16 vertices per side. Start with a small grid and add points where the artwork needs more control.
3. Click source vertices to select them. Shift-click toggles additional vertices; **Select all vertices** selects the mesh. Drag to preview source-point positions, then release. The original pixels remain unchanged because source coordinates and UVs move together. Escape cancels.
4. Switch to **Animate**, seek to a frame and choose **Pose vertices**. With Auto-key on, drag selected vertices to preview the deformation. Release creates one undoable edit; Shift-drag constrains an axis. Escape or returning to the starting position leaves the animation unchanged.
5. Make another pose later in the shot. Play or scrub to review the interpolation, then save and export normally. The same mesh drives preview and delivery output.

![Raster mesh in Animate](../../output/r1-pose.png)

**Done** returns the canvas to normal selection. **Edit mesh on canvas** reactivates vertex handles. **Show mesh** changes the overlay; **Deformation enabled** switches the actual deformation on or off. Disabling it restores the source image while retaining mesh data and keys.

## Source mesh and topology

Setup shows the source grid and original image. **Source position** edits the active vertex in layer pixels; UV coordinates below it show where the vertex samples the source. A source edit affects the mesh layout rather than painting or warping the pixels.

Expand **Source topology**:

| Tool | Canvas action |
| --- | --- |
| Move source vertices | Drag selected source points; Shift-click selects multiple points |
| Add / split point | Click inside a triangle or on an edge to subdivide it |
| Flip interior edge | Click near a shared diagonal to replace it with the other valid diagonal |
| Remove interior point | Click an interior vertex to merge and retriangulate its surrounding faces |

The mesh covers the whole source rectangle. Interior points can move freely while triangles remain valid. Boundary points stay on their image edge, and image corners retain complete coverage. Boundary removal, folds, overlapping/crossing edges and collapsed triangles are rejected. New vertices interpolate UVs and fully bound bone weights; a face with unbound corners produces an unbound new vertex.

Finish source topology **before keying mesh vertices**. Existing vertex animation locks topology so keys keep their targets. You may remove the vertex tracks explicitly in the timeline, or remove/recreate the mesh; topology tools do not silently discard motion. Bone/pin animation alone does not remove source-point identities.

![Source mesh](../../output/r1-source.png)

## Pose values and keys

In Animate, **Vertex offset** edits the active vertex's raw layer-pixel displacement from its source point. Bone weights and pins apply after this offset, so the evaluated position can differ from rest + offset. Canvas dragging solves through those influences to keep the handle under the pointer.

**Key selected vertices here** explicitly creates keys for all selected vertices. **Reset selected offsets** keys their zero offsets at this frame; it does not remove their tracks or bone/pin influences. Auto-key OFF allows editing existing keys and rejects new keys until you use an explicit Key action. The mesh's vertex channels appear in the grouped timeline and curve editor.

Invalid drags show red mesh feedback and a reason. Release discards an invalid preview. A fold can also arise between valid keys, especially with strong bone or pin motion. Review intermediate frames; adjust keys or timing before export. A rejected sampled pose reports the mesh/frame instead of exporting a different shape.

## Bone weights

In Setup, expand **Bone weights**. Create the skeleton first in Rig → Skeleton, then choose up to eight bones in the mesh panel.

- **Auto bind entire mesh to chosen bones** weights every vertex using distances to those rest bone segments.
- **Blend chosen bones on selected vertices** assigns an equal starting blend to the selection, ready for percentage editing.
- **100% to chosen bone** binds selected vertices rigidly to the single chosen bone.
- The active vertex's percentages can be edited, then **Apply weights to selection** copies and normalizes them across the selection.
- **Unbind selected vertices** restores layer-following behavior for those vertices.

Changing bone animation now deforms the raster through these vertex influences. Deleted bones are removed from the mesh weights; surviving influences renormalize, and vertices with none become unbound. Undo restores the previous binding. Source painting and UVs remain unchanged.

## Deformation pins

In Setup, select a source vertex and click **Add deformation pin at selected vertex**. With no active vertex the pin starts at the image center. Choose **Pins** to inspect its name, enabled state and influence radius in scene pixels.

Drag a pin in Setup to place its rest center. In Animate, drag it to preview a soft radial deformation, then release to key its position. Auto-key applies to new pin keys; **Key pin** is explicit. Multiple pins add their influence after bone skinning. A pin's radius controls its falloff, so a small radius can collapse nearby faces under a large drag. Reduce movement or enlarge the radius if the mesh rejects the pose.

## Source, files and limits

Painting and erasing in Setup update the original tiled raster surface; the mesh uses those updated pixels. Imported PNGs keep their packaged source. Duplicating a raster layer copies its mesh, UVs and animation with independent vertex identities. Both copies still reference the document's bones. Use normal layer controls to change placement, opacity and blending.

Projects now save as **schema 15 / container 2**. Older projects migrate on load and retain their original files; use Save As for a migrated project. Mesh previews, selections and tool modes stay outside saved artwork. [Compact controls](../../output/r1-compact.png) · [Bone/pin view](../../output/r1-pins.png).

A layer supports one raster mesh, up to 256 vertices / 512 triangles and eight influences per bound vertex. Deformed output is bounded to 4096 pixels per side and 4 megapixels per layer, with a combined 16-megapixel deformation budget per frame. Use a smaller source or smaller deformation if the budget is exceeded. Remove an existing four-corner/curve warp before adding a raster mesh. **Remove mesh** explicitly removes its dependent vertex/pin controls and animation; Undo restores them.

[Data/evaluation contract](../architecture/raster-deformation.md) · [Verification](../research/r1-results.md)
