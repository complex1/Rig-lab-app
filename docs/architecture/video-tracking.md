# Video references and reviewed tracking (M8B)

**Current extension:** [TR1 in 0.29.0](tracking-expansion.md) adds rotation/scale and planar region tracking. The chapter below records the original M8B point workflow. Use the [TR1 guide](../ui/tracking-expansion.md) for region review/correction/attachment controls.

M8B adds packaged video references, one-patch position analysis, editable review, and baking to ordinary layer position keys. It builds on M8A camera/depth projection. M8B introduced application 0.10.0 and document schema 10 inside the unchanged version-2 project container. [M8C color/image output](color-formats.md) is now delivered; M8 continues with scripting and live systems.

## Import and playback

Choose **Scene → Tracking** in the workspace navigation and use Reference / analyze. Choose Source In in seconds, a segment duration, and maximum decoded dimensions, then Import video at current frame. Import runs in a cancellable worker. The reference is placed in a normal layer group, with a single image child whose evaluated source changes with time. The original file is read without modification.

The decoder normalizes the selected video stream to a stored rational frame rate, square pixels, and 8-bit RGBA PNG frames. Input orientation is handled by FFmpeg. Default rate follows the shot up to 60 fps; higher-rate shots use a 60 fps reference and hold/resample it at shot times. Resize preserves display aspect ratio and does not enlarge ordinary square-pixel footage beyond the requested bounds. Container/codec availability depends on the installed FFmpeg build. [FFmpeg input options](https://ffmpeg.org/ffmpeg.html), [fps and scale filters](https://ffmpeg.org/ffmpeg-filters.html).

Limits are 512 MB local input, 0.05–10 seconds per import, 1–60 decoded fps, 240 frames, and 1280 × 720 pixels. The decoder has a 60-second deadline and a 64 MB temporary-output limit. Packaged reference frames share a 64 MB project budget; normal image/package budgets also apply. Import reserves space for the manifest rather than accepting a reference that exhausts the project payload allowance.

References are **silent**. Existing WAV import and audio/cue tools remain the audio workflow. The original video container is not embedded; normalized frames are deduplicated, checksummed, and packaged. Reopening and playback need no original video file or FFmpeg process. FFmpeg is required to import footage and encode video output, and is not bundled. This implementation is verified with installed FFmpeg 8.

A reference stores its timeline start and source-frame `[In,Out)` trim. Playback maps shot time to the decoded source rate using rational arithmetic. It is hidden outside the trimmed interval; there is no implicit last-frame hold. Changing shot fps preserves reference duration in seconds, subject to whole-frame endpoints. Name, placement, opacity, visibility, ordinary layer channels, and perspective quads remain editable.

Reference only (omit in exports) is enabled on import. Such footage remains visible in the editor while Frame PNG, sequences, MP4, and batch output omit it. Disable that option to render the reference in the final shot. Editor tracking overlays are always absent from export. A preview-only reference cannot contribute to an export alpha-mask source; include it in output or remove that mask relationship first.

## Analyze a patch

Work in Animate and choose the reference. Set an analysis range `[In,Out)` of at most 240 timeline frames, all inside the active reference. Seek to a seed frame within that range. Enter a seed in source-image pixels, or enable Pick seed on reference in canvas and click the detail. Camera/world placement and perspective quads are inverted for seed picking. Use review point at current frame as seed is available when an existing draft has a sample there.

Choose a textured detail with stable appearance. Patch radius is 4–16 pixels; search radius is 2–64 pixels per frame. Analysis uses a fixed grayscale template and normalized cross-correlation, searching integer pixel positions forward and backward from the seed. Ties favor the closest candidate. A low-contrast seed fails with a diagnostic. Low-scoring matches do not advance the search center, allowing bounded recovery after a short occlusion. The declared work budget is 250 million candidate-pixel operations.

The tracker estimates **translation only**. It is not optical flow, object recognition, a camera solver, rotation/scale tracking, or perspective estimation. Blur, scale/rotation changes, deformation, lighting changes, repeated texture, and longer occlusion can defeat it. A high match score measures correlation, not certainty that the right object was found.

Analysis reads a document snapshot and does not modify its artwork, IDs, or animation. Every resulting sample begins **Pending**. The worker result is installed as a new draft only when the original project is active and its reference signature still matches. Results wait while another project tab is active. Closing the source project discards its uninstalled result; cancellation stops work and cleans decoder temporary files. Closing the application cancels and waits for active jobs before the usual dirty-project guard.

## Review and corrections

Review / bake lists persistent drafts. The score plot seeks to a sample when clicked. Previous/Next sample and Go to sample support inspection against the frame. Scores range from −1 to 1; they are not percentages.

Accept pending above threshold is an explicit review action. It accepts only pending samples meeting the chosen threshold, preserving rejections. Accept sample and Reject sample act on the current entry. Editing X/Y marks the point as manually corrected and resets it to Pending; explicitly accept it after inspection. Its original analysis score remains visible. Reset all to pending allows another review pass.

The colored overlay shows the image-space trail in the reference's current placement. The current point is green when accepted, yellow while pending, and red when rejected. Source pixels are measured from the upper-left corner, X right and Y down. Trail drawing and seed rectangles are editor guides, separate from authored animation.

Export review CSV writes `frame,x,y,score,review,corrected`. It preserves review data for inspection outside the app. CSV import and automatic phoneme/object classification are outside this part.

## Bake accepted motion

Choose an **unbound** target layer or group outside the reference. Put rigged artwork inside an appropriate attachment group when needed. The target's origin is the attachment point. Disable conflicting position drivers and action clips before baking; generated Boolean results must first become ordinary editable artwork.

Choose a bake range of 1–240 frames. Every integer frame must have an Accepted sample. Pending, rejected, or missing entries stop the operation before any keys are installed. Narrow the range to a reviewed segment or correct and accept its gaps; the baker never silently interpolates across unreviewed samples.

By default, Preserve target offset at bake In keeps the target's sampled placement at the beginning of the bake. Disable it to put the target origin directly on the reviewed point. Extra offset is expressed in the target parent's coordinates. The baker evaluates the reference transform, optional perspective quad, camera/depth projection, and the target's parent at each frame. It then converts the tracked screen point into the target parent's local position.

The operation writes ordinary Linear layer position keys as **one undo entry**, preserving existing key identities on upsert and leaving keys outside the range intact. A new track can receive the existing base-value anchor at shot In. The operation replaces position keys inside its requested range. Undo restores preceding animation; redo retains allocated IDs.

These are editable baked keys, rather than a continuing live driver. Moving/warping the reference, changing camera/parent animation, or editing the target afterward may require another bake. Numeric samples between baked keys interpolate. Outside the baked range, existing keys or endpoint holds apply. Visibility is independently keyable; the example gates the tracked graphic to the reference interval using normal visibility keys.

Timing, source trim, decoded frame inventory/rate, dimensions, and shot fps form the source signature. A change marks the draft stale and blocks baking until a fresh analysis is made. Review data is retained for comparison. Placement/camera changes leave pixel analysis valid and are incorporated on the next bake.

## Storage, copies, and deletion

`Document.tracking` stores reference and draft maps. References own stable group/image identities and hashed frame inventories; drafts own seed/settings, signature, sample positions/scores, correction/review state, target, and offset policy. Reference/draft IDs share the existing allocator. Evaluated frame selection never edits persistent image content or advances the allocator.

Schemas 1–9 migrate with empty tracking maps, retaining prior output. Frozen schema-9 camera output and earlier fixtures verify migration. Package/recovery records retain off-frame PNG assets, reviews, corrections, and baked keys. The complete resource inventory participates in structural deletion and undo, including frames absent from the currently visible image node.

Copy the reference group to duplicate its reference and drafts while sharing PNG payloads. Target links are remapped when the target is copied in the same subtree; otherwise the copied draft asks for a new target. Copying only the image child produces ordinary setup artwork. The artwork library rejects reference groups and frame-image selections rather than silently converting them into stills; use an explicit PNG export for a still.

Deleting a target keeps the review and clears its target link. Deleting the reference removes dependent drafts and unreferenced frame resources, while ordinary baked target keys remain. Undo restores exact source/reference identities. Unlock the source group to change its reference/review data, and unlock a target to bake to it. Keep the reference's image child within its owning group; reparent the complete group instead.

## Example and boundaries

`output/m8b-tracking.riglab` contains original synthetic parcel footage, a reviewed/corrected attachment, its editable baked graphic, and a separate pending analysis for comparison. The source patch is deliberately obscured for five frames; the example's corrections use known generated positions. It demonstrates the review workflow and deterministic plumbing, not general real-footage accuracy. Unrelated procedural studies are retained but hidden to keep the shot readable.

Read [M8B results](../research/m8b-results.md) for actual checks. Physical pointer feel, IME, tablet behavior, accessibility, device AV sync, production footage, larger workloads, Intel Macs, and other platforms still need acceptance work. [M8C color and image formats](color-formats.md) is now delivered. M8D versioned scripting is next; live systems follow later in M8.
