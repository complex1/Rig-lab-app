# Rotation, scale and planar tracking

> Navigation in 0.31.0: earlier workspace/page names in this guide map to tools and named windows in the Window menu. See the [persistent workspace guide](persistent-workspace.md). Earlier captures show the interface at their recorded milestone.

TR1 in **0.29.0** extends **Scene → Tracking** with region tracking and reviewed attachments. Open [Surface Studio](../../output/tr1-surface-studio.riglab). The left study follows a turning/scaling beacon; the right follows a perspective surface with a three-frame occlusion. Both use original generated footage encoded as MP4 and decoded through the normal importer.

![Surface Studio tracking review](../../output/tr1-planar.png)

## Choose the right model

| Mode | Measures | Bakes to |
| --- | --- | --- |
| Point / translation | One textured patch's X/Y motion | Layer position |
| Position / rotation / scale | A rigid region's center, angle and uniform scale | Layer position, rotation and scale |
| Planar surface | A textured plane's perspective change | Four perspective corners on a vector shape, image or paint layer |

Use a region that stays on one surface. Avoid a rectangle spanning a moving arm and the background, glass reflections or multiple depth planes. Planar tracking follows a 2D homography; it does not reconstruct a 3D camera or geometry.

## Import and analyze

1. Open **Reference / analyze** and expand **Import local reference**. Choose a source start/duration and **Import video at current frame**. Normalized silent frames are packaged in the project; the original container stays unchanged. The [existing M8B guide](../architecture/video-tracking.md) covers trim, rational rates and reference-only output.
2. Select the reference, choose a model and set the analysis `[In,Out)` range. Work in **Animate** and seek to a clear seed frame inside the range.
3. Enter Seed X/Y or enable **Pick seed on reference in canvas** and click. Coordinates are source-image pixels, even when the reference is moved, scaled, warped or viewed through the camera.
4. In a region mode, set **Region width/height**. The yellow outline is the source rectangle. Keep it at least 32 pixels across and 20 pixels away from image edges. Choose textured details spread across the region.
5. Under Advanced search, set a maximum per-step displacement. Smooth motion and clear frames work best. The search radius is a rejection limit for local alignment; it does not guarantee re-detection anywhere in that area. Patch radius applies to the original Point mode.
6. Click **Analyze from current frame**. The engine runs forward and backward and creates a Pending review; it does not animate artwork. Cancel job stops the worker. A completed result waits for its original project if another tab is active.

![Region setup](../../output/tr1-analyze.png)

References remain bounded to 240 frames, 1280×720 and the established packaged-frame budgets. Region analysis has a separate work budget and 120-second deadline. Shorten the range if a limit is reported. Flat regions fail with a useful diagnostic. FFmpeg is required to import video; it is already installed on this development Mac.

## Review confidence and gaps

Open **Review / bake** and choose a draft. The two steps keep sample review and attachment settings separate: **1 / Review samples**, then **2 / Attach / bake**. Click the confidence plot to seek, or use Previous/Next sample. The stage outline shows all four corners and the reviewed center; its color is yellow for Pending, green for Accepted and red for Rejected.

The correlation score ranges from −1 to 1. The region diagnostics show **Tracked**, **Uncertain** or **Occluded**, feature/inlier counts and fit RMS in source pixels. These are quality clues, not percentages or certainty that the correct object was found. When no reliable solve exists, the previous good footprint is displayed for correction; it is not measured motion in the hidden frame.

**Accept pending above threshold** accepts eligible Pending samples and preserves explicit rejections. Uncertain/occluded samples require correction first, even when a threshold is low. **Accept sample** and **Reject sample** affect only the current entry. Reset all to pending allows another review pass.

![Occlusion review](../../output/tr1-occlusion.png)

## Correct a sample

Expand **Correct current sample**. Review X/Y moves the center and complete footprint. Use **Pick corrected center on canvas** to place it against the footage. Esc cancels picking.

For similarity, expand Transform correction to change Rotation in degrees and Uniform scale. For planar surfaces, edit the four corner X/Y pairs or choose **Pick corner 1–4** and click the corresponding source point. The corner order is upper left, upper right, lower right, lower left. Keep a convex clockwise quad inside the source image; crossed/collapsed corners are rejected. Every successful correction resets that sample to **Pending**. Inspect it, then explicitly accept it. Original analysis scores and occlusion diagnostics remain visible.

Surface Studio's three obscured frames are corrected from the generator's known mathematical corners. That is an honest correction example, not proof of automatic motion recovery through fully hidden footage. On real footage, manually place a justified estimate or exclude the interval; never accept an unsupported hidden trajectory just to enable a bake.

## Preview and bake an attachment

1. Choose **2 / Attach / bake**, then an unlocked, unbound target **outside** the reference. A group around a character is useful for similarity motion. Planar attachment needs a single vector shape, image or paint layer; it creates a perspective warp if needed.
2. Set the bake range. Every integer frame in `[In,Out)` needs an Accepted sample. Gaps stop the operation; narrow to a reviewed segment when appropriate.
3. **Preserve target offset at bake In** retains the target's initial relationship to the surface. Disable it to place the similarity origin at the reviewed center or fit a planar rectangle to the surface. Extra offset is measured in target-parent pixels.
4. Click **Preview accepted attachment**. Seek or play to inspect the candidate while the authored project remains unchanged. **Stop preview** returns to authored motion. Editing the document or changing track/range invalidates the candidate; rebuild it to inspect new settings.
5. Click **Bake accepted motion to keys**. This writes normal editable channels as one Undo step. It replaces keys in the requested range and preserves keys outside it. Preview never bakes automatically.

![Similarity attachment](../../output/tr1-similarity.png)

The baker evaluates the reference placement, camera roll/zoom, depth projection and parent transforms per frame. Similarity channels cannot represent an arbitrary shear/reflection; use a suitable unscaled attachment group or planar artwork when the diagnostic asks for it. Disable conflicting action clips/procedural drivers before baking. Bound shapes should be wrapped in an attachment group; other deformers can require conversion/removal.

Baked motion is independent of the tracker. Changing reference placement, camera/depth, parents or target geometry afterward can require a new bake. Exports use authored channels, so a stage candidate must be baked to appear in output. Tracking guides never export. Surface Studio includes its generated footage in output; enable **Reference only (omit in exports)** when footage is an editor guide for your own shot.

## Save and share review

The practice sources are available as [similarity MP4](../../output/tr1-reference-similarity.mp4), [planar MP4](../../output/tr1-reference-planar.mp4) and [planar review CSV](../../output/tr1-planar-review.csv).

Save/recovery retains packaged reference frames, model/version, original diagnostics, corrections, acceptance and baked keys. Original video files are not required after import. Use **Export review CSV** to inspect the additional transform/corner columns outside the editor; point drafts retain their old CSV format. Copying a complete reference copies its review; deleting a target clears its link and retains the draft.

![Compact tracking workspace](../../output/tr1-compact.png)

The [verification record](../research/tr1-results.md) distinguishes generated-fixture accuracy from production-footage/device acceptance. Large abrupt motion, repeated patterns, deformation, blur and long occlusion remain limitations. [SC1 3D scene controls](spatial-scenes.md) is now available in 0.30.0, including screen-aligned planar attachments on tilted video planes.
