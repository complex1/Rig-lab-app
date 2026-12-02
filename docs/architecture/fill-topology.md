# Fill and topology contract · D3

Application **0.22.0** adds geometry-editing commands and fill tools. Document schema stays **13**, package container **2**: committed results use existing geometry, paints and raster tiles. No new third-party dependency or persisted tool object is introduced.

## Geometry edits and identities

`TopologyEdit` operates on one authored vector geometry through a selected shape. Existing point, contour, segment and geometry IDs survive wherever their entities survive. New entities use the monotonic allocator; retired IDs are not reused. A validated geometry replacement and its dependent-data repairs form one history entry. Undo restores the complete prior geometry and dependent data; redo retains the created identities. Invalid plans do not mutate the document or advance its allocator.

| Operation | Geometry rule |
| --- | --- |
| Insert anchor | Split a line, cubic or closing edge at parameter `t`; cubics use exact de Casteljau subdivision in rest space |
| Delete anchor | Remove its occurrences, join surviving neighbors by a straight edge and prune unused controls/empty walks |
| Delete handle | Convert each cubic using that handle to a line; remove controls no longer referenced |
| Join endpoints | Orient two open walks, connect them with a straight segment and retain the first contour identity; endpoints of one walk close that contour |
| Weld anchors | Keep the first anchor's position/identity, redirect references from the second, translate attached handles and remove collapsed straight connectors; unambiguous open endpoints are joined first |
| Open/close | Remove/add the explicit Close segment, retaining existing control points |
| Repair | Remove collapsed line/cubic edges, consolidate coincident closed seams and remove empty walks; preserve nontrivial curve loops |

Identical shared edges are defined by the same endpoint and control-point IDs, including reversed order. Splitting updates every occurrence in that geometry with one new shared anchor/control basis. Coincident coordinates alone do not establish shared topology. Weld can establish shared anchor identities. A handle reused by a different edge blocks subdivision rather than moving that unrelated edge silently.

Whole-geometry linked copies and clipping users see the same topology. Every user must be unlocked, including inherited locks. Edits do not join across separate geometry objects/layers. Independent duplication is the existing route for different topology. Live Boolean outputs must be baked or removed before editing their generated topology. Plans that would break a live source's closed-contour contract fail validation atomically.

Interactive operations allow at most **32,768 points**, **16,384 segments** and **4,096 contours**. Split parameters are **0.001–0.999**. Weld tolerance is **0.000001–100 layer pixels**; repair tolerance **0.000001–20**. A repair plan allows at most **1,024 collapsed-edge removals**. These bounds do not imply production-scene latency acceptance.

## Animation and rig repair

Queries report all shared shape/clip users, shot point tracks, action point tracks, correctives and weighted bindings. If point animation or corrective drivers exist, a topology edit is blocked by default. The inspector explicitly offers removal of affected point tracks/correctives for **all linked shapes**. This also removes action reference values for removed tracks, empty actions, their clips and dependent action-weight tracks, including cascading empty actions. Unrelated tracks and actions with surviving tracks remain. The choice resets after a successful edit; undo restores the removed data.

Weighted bindings are rebuilt for the new point set. Existing unaffected weights are retained; new/modified subdivision controls interpolate the original control-basis influences and normalize them. Removed controls leave the weight map. Alternate pose/binding captures receive the same repair. Rigid and spatial bindings remain valid without a point inventory. Spatial cages/pins and independent controller vertices retain their identities.

Subdivision preserves the unposed cubic exactly. Interpolated skin weights do not promise identical posed deformation under arbitrary varying bone weights. Review the rig's Test pose after topology work. Point-offset/corrective interpolation is deliberately not fabricated across incompatible animation curves; explicit cleanup replaces that ambiguity.

## Vector region fill

The selected boundary must be visible, exposed, unlocked and closed. Region copies require an absent local/style fill and are inserted immediately below the boundary, retaining its setup placement. Mask-source shapes use whole-shape recoloring instead of creating an invisible fill beneath their mask role.

`vector_fill_region` flattens curves at **0.05–2 layer pixels** tolerance (default **0.25**). It normalizes the source using its nonzero/even-odd rule, rejects empty seed positions/holes, and partitions the seed region by individual closed contour boundaries. Adjacent and overlapping closed contours therefore define separate cells. The resulting polygon contours have normalized winding and preserve holes. The query allows **128 source contours**, **32,768 source points** and **8,192 flattened/intermediate/output vertices**. Self-intersections follow fill-rule normalization; this is not an arbitrary open-edge network solver or automatic gap closure.

A region preview stores source geometry/node/parent/placement, cached polygon contours, frame context and chosen color. Only the editor preview document receives a temporary fill shape. Finish revalidates the source and creates one ordinary, unbound filled vector shape. Source edits/placement/lock changes retain the draft and reject finishing. The copied fill has independent geometry: later boundary edits, shape-level animation or bindings do not automatically update it. Group/rig both pieces explicitly when they should move together.

Whole-shape recoloring checks membership using the selected shape's fill rule and uses the ordinary SetFill command. It changes all its paint contours in one immediate undoable edit; it does not make a region copy. Linked styles must be detached before local recoloring. Neither route changes the source outline.

## Raster bucket fill

`RasterFlood` captures one raster layer, seed pixel, replacement RGBA8 color and **0–255 per-channel tolerance**. It samples the frozen source and follows **four-connected** matching pixels, replacing their RGBA rather than accumulating brush flow. Diagonal-only neighbors and other layers are not sampled. Zero-alpha replacement is canonical transparent black; empty result tiles are omitted at commit.

The scan advances by at most **65,536 queued pixels per active canvas update**. A visited map prevents repeated queueing, and the existing 2048×2048 raster limit bounds total work/storage. The UI remains able to cancel between chunks. The active draft keeps progress across project-tab switches; scanning pauses while that canvas is inactive. No worker thread or background document mutation is involved.

Partial/done pixels appear only in the evaluated editor preview. Finish requires a completed scan plus unchanged source pixels and placement, visible/exposed target and unlocked ancestry. It commits changed tiles through the D2 raster command in one undo step. Empty results preserve history/saved state. Escape, Cancel or touch cancellation discards the queue, visited map and preview. Pending fills are not saved, recovered or exported; the existing pending-draft close guard applies.

## Verification and remaining scope

The [workflow guide](../ui/fill-topology.md) explains selection, modifiers and cleanup. [D3 results](../research/d3-results.md) record core/native evidence, practice scenes and current limits. The shared CPU/GPU display list renders committed vector/raster results. Physical input/accessibility and large-workload acceptance remain open. Automatic cross-layer live fill networks, arbitrary gap repair and detailed Moho interaction parity remain later work.
