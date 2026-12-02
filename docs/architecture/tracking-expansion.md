# TR1 region tracking contract

Application 0.29.0, schema 19, container 2. TR1 extends the [M8B reference/point tracker](video-tracking.md). Point translation retains its previous representation and algorithm. Region analysis is original Rust code; it does not link OpenCV or add a resolved dependency.

## Versioned authored data

`TrackingDraft.region` is optional. Its version-1 payload selects `Similarity` or `Planar` and stores an axis-aligned source-pixel rectangle centered on the seed. `TrackingSample.transform` stores the clockwise upper-left, upper-right, lower-right and lower-left footprint, signal (`Tracked`, `Uncertain`, `Occluded`), feature count, inliers and fit RMS. The ordinary sample position equals the footprint's projective center; it is not the arithmetic corner average for a perspective surface.

Region and transform payloads must appear together. Version, convexity, corner order, finite values, image bounds, counts and center coherence validate before acceptance. Similarity samples must retain right angles and uniform source aspect. The source rectangle is at least 32 pixels across. Source settings stay immutable on a draft; reanalyze to change them. Analysis scores and diagnostics cannot be rewritten through review commands. A geometry correction sets `corrected` and resets review to Pending; a later acceptance is explicit. Uncertain/occluded samples cannot be accepted until corrected.

The M8B signature continues to bind decoded frames, dimensions, reference timing/rate/trim and shot fps. Camera/reference placement changes do not invalidate pixel analysis; baking evaluates them afresh. Schemas 1–18 migrate with absent region payloads. A schema below 19 carrying region/transform data is rejected, as is an unknown transform-payload version. [Frozen schema-18 fixture](../../fixtures/legacy-v18.riglab) preserves the preceding dialogue project bytes.

Reference duplication copies region/review data, shares immutable PNG frames and remaps target links only when copied together. Target deletion clears the link; reference deletion prunes dependent drafts. Save/recovery includes review and off-frame media. Preview documents and picking state are per-tab editor state, excluded from serialization.

## Analysis

The existing local FFmpeg adapter supplies silent normalized reference frames. The region engine reads a snapshot, never authored animation. Its seed must lie within the requested 1–240-frame range, with the selected region at least 20 pixels inside the image. Width/height range is 32–1024 pixels, further constrained by the actual image and existing reference size limits.

The engine selects at most 48 spatially distributed textured features using a minimum structure-tensor eigenvalue. A three-level binomial-filtered pyramid supports iterative Lucas–Kanade point alignment. Bidirectional agreement within 1.25 pixels and local patch correlation above 0.65 filter correspondences. At most 18 iterations per level and a search-displacement bound of 2–64 source pixels constrain alignment.

Similarity fits translation plus rotation/uniform scale; planar mode fits an eight-parameter homography. Coordinates are normalized before least-squares fitting. A deterministic 128-trial RANSAC rejects matches farther than 1.5 pixels; the final fit uses its inliers. Degenerate systems, invalid/pole-crossing/concave footprints and out-of-image corners cannot become valid surface samples.

A fixed seed-region photometric correlation checks the accumulated solve. `Tracked` requires at least eight inliers, at least half the seed features, and correlation ≥0.72. `Uncertain` requires at least six inliers and correlation ≥0.45. Other results are `Occluded`; their displayed footprint is the **last reliable** surface, for manual correction, rather than a new estimate. Only reliable solves advance the reference image/feature positions. Analysis runs independently forward/backward from the seed. This permits bounded short-gap recovery without accepting the hidden interval.

These thresholds are diagnostics, not calibrated probabilities or object recognition. The engine assumes a single locally rigid plane, smooth motion and sufficient detail. It does not implement automatic scene cuts, arbitrary re-detection, camera calibration, nonrigid flow, lens-distortion estimation or a general object tracker. Alignment has a local convergence basin; the search bound is a rejection limit, not an exhaustive global search.

The declared feature-alignment budget is 150 million pixel-iteration units. Range/reference limits bound pyramid work and 128 robust trials separately; total time also has a 120-second deadline. Cancellation is checked between frames/features. UI workers own their JoinHandle, signal cancellation and join on retirement. Existing decoder process/temp ownership remains in force. Results are installed only into their original active project and with a matching reference signature; another tab cannot receive them.

Algorithm background: [OpenCV optical-flow tutorial](https://docs.opencv.org/4.x/d4/dee/tutorial_optical_flow.html) describes pyramidal point alignment; its [homography tutorial](https://docs.opencv.org/4.13.0/d7/dff/tutorial_feature_homography.html) describes robust planar mapping. These are conceptual references, not incorporated implementation code or dependencies.

## Review and candidate preview

Scene → Tracking supplies model/region controls, camera-aware seed picking, confidence plots, per-sample acceptance/rejection, numeric transform corrections and canvas center/corner picking. Picking uses the evaluated camera, reference world transform and optional reference perspective warp to recover source pixels. Invalid corrections are rejected by the ordinary command validator. Esc cancels picking. A corrected sample retains original correlation/signal/fit diagnostics.

Bulk acceptance touches only Pending samples above the threshold that can be accepted; it preserves Rejected samples. No bake bridges Pending, Rejected, missing or uncorrected occluded frames. A narrowed accepted interval is allowed.

Preview builds the same validated bake candidate in a cloned document. Its source UUID, history revision, draft and range must still match before the stage uses it. Changing authored data, selected draft/range, project tab, mode or page retires/invalidates the view. Seeking does not change the document. Preview does not allocate authored IDs, alter history, change export, or automatically accept/bake anything.

## Camera-aware attachment

Baking requires a current draft, unlocked source/target, 1–240 Accepted samples inside the reference and an unbound target outside the reference ancestry. Conflicting procedural position drivers, action clips, Boolean outputs and other deformers are refused with diagnostics.

**Similarity:** map the reviewed source rectangle into the target parent's coordinates through the reference transform/warp and both source/target camera-depth projections. Relative to bake In, compose the measured affine motion with the target's initially evaluated placement. With Preserve offset disabled, put the initial target origin on the reviewed center while retaining its initial orientation/size. Extra offset is in target-parent pixels. Decompose the desired linear part relative to the authored setup matrix into ordinary LayerRotation/LayerScale, and write LayerPosition. Angles unwrap between consecutive samples. Shear/reflection that those channels cannot represent is rejected rather than discarded; choose a suitable attachment group or planar artwork.

**Planar:** target a vector shape, image or paint layer. Create an identity perspective warp when absent, or use its enabled existing warp. With Preserve offset disabled, fit its rectangle to the reviewed surface. With Preserve offset enabled, map the target's evaluated corners at bake In back to surface coordinates, then carry those coordinates forward. Convert every destination through camera/depth/reference/parent transforms into target-local pixels and write the four ordinary QuadCorner channels. Existing target transform animation is compensated. Unsupported groups/deformer combinations remain explicit errors.

The complete candidate validates before advancing the authored allocator. Each frame's four perspective corners are installed together; intermediate invalid single-corner states are not evaluated. The final range is evaluated before returning a single patch batch. Baking is one Undo; redo preserves allocated identities. Keys outside `[In,Out)` remain, existing key IDs upsert, and normal base anchors/endpoint holds apply. Baked attachments are editable animation, with no live tracking dependency. Moving the reference/camera/parent later can require rebaking.

CPU preview, GPU rendering and export consume the existing transform/quad channels. No tracker state or guides enter output. Reference-only omission retains its M8B semantics. CSV retains the legacy six-column format for point drafts; region CSV adds model/version, signal, features/inliers/RMS and eight corner coordinates.

[User workflow](../ui/tracking-expansion.md) · [Verification and limits](../research/tr1-results.md).
