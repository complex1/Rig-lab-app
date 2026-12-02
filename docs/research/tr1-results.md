# TR1 tracking expansion results

Recorded **1 December 2026** on the current Apple Silicon Mac. Application **0.29.0**, bundle build **30**, document schema **19**, package container **2**.

## Delivered

**Scene → Tracking** now offers Point / translation, Position / rotation / scale and Planar surface. Region modes use an original bounded Rust feature/pyramid tracker and robust similarity/homography fitting. Version-1 region samples retain solved corners, original quality diagnostics, correction flags and review state. Existing point analysis remains available.

Two explicit Review samples / Attach-bake steps keep primary attachment actions visible. Review adds per-frame signal/inlier/RMS feedback, canvas center/corner picking, numeric rotation/scale or corner corrections, strict Accepted-range gating and a stage candidate. Bulk acceptance preserves Rejected entries and cannot accept uncorrected uncertainty/occlusion. Pending gaps cannot create partial animation. Preview checks source UUID/history revision/track/range, remains isolated across actual project tabs and never authors animation.

Similarity attachments write ordinary position/rotation/scale keys; planar attachments create/use a perspective warp and write four ordinary corner channels. Camera/depth/parent transforms are evaluated per frame. Unrepresentable similarity shear/perspective is rejected, with planar attachment as an explicit alternative. Each bake is one Undo and preserves outside keys and stable key identities. Save/recovery/copy/delete follow the existing reference/resource contracts.

[Illustrated guide](../ui/tracking-expansion.md) · [Data and solver contract](../architecture/tracking-expansion.md) · [Surface Studio practice project](../../output/tr1-surface-studio.riglab).

## Verification

- **357 workspace tests pass**, including **17 TR1 additions**: nine core cases cover three-channel and four-corner baking, camera/depth conversion, offset preservation, atomic rejection, metadata/mapping validation, immutable diagnostics, review resets, copied/deleted links, shear rejection, angle unwrapping and outside-key preservation. Five region-engine cases cover measured similarity motion, planar motion/occlusion/recovery, robust outlier/degenerate fits, cancellation/invalid regions and a middle seed tracking in both directions. Three IO cases cover frozen schema-18 migration, transform save/recovery and mislabeled/unknown payload rejection.
- **27 TR1 native checks** cover actual FFmpeg MP4 decode, measured region motion, occlusion gating/recovery, synthetic Analyze/accept/reject/preview/bake events, real analysis-worker completion, canvas corner correction, exact Undo/Redo, tab-local preview restoration, stale/reference/lock rejection, expanded CSV, camera/depth alignment, schema-19 round-trip/recovery, output and source immutability. [Native record](../../output/tr1-tracking-expansion-audit.json).
- The generated MP4 fixture contains 36 frames per mode at 360×240, 24 fps. Maximum tracked corner error is **0.3952 source pixels for similarity** and **1.2753 for planar**, below the declared 2.5-pixel bound. The planar maximum excludes fully occluded frames 16–18, which are explicitly flagged. The study's accepted hidden positions are manually corrected from mathematical truth; they are not automatic hidden-frame measurements.
- **36 Full-quality CPU-exported frames match preview bytes exactly**, with **36 distinct images**. GPU checks at frames 0, 18 and 35 compare against CPU with a declared mean absolute byte-error bound of 2 on the 0–255 scale. Exact measured values are in the [check summary](../../output/tr1-checks.json).
- All **462 earlier native cases** pass, for **489 combined**. The forms audit retains **184 states / 368 rendered frames**; all **20 workspace routes** and existing tab guards pass. Earlier MD1/E1/C1/R1/F1/D4 practice files retain their recorded hashes.
- Strict Clippy and formatting pass. The packaged app signature verifies, and its binary UUID matches the release binary. No new Cargo dependency is resolved. The packaged microphone helper is retained; no input device is activated. [Build record](../../output/tr1-build-verification.json).
- Six packaged-editor captures cover planar review, similarity review, original pending occlusion, setup, candidate preview and a compact window. The practice project embeds the decoded footage, both reviewed attachments and original pending analyses. [Capture record](../../output/tr1-native-captures.json).

## Boundaries

Accuracy is measured on original **generated** footage after real MP4 encoding/decoding. This is stronger than transform-only unit tests but is not production-footage acceptance or a calibrated confidence estimate. Real camera footage, lens distortion, large abrupt motion, repeated patterns, significant deformation, illumination changes, blur and long/full occlusions need further acceptance/extension. Local alignment has a bounded convergence basin; it is not global object re-detection. Tracking assumes one rigid region/plane and does not recover a 3D camera or geometry.

Physical pointer/input/accessibility acceptance, larger production workloads, Intel Macs and other platforms remain open. The calibrated full M8C audit was not repeated. Existing 8-bit sRGB renderer and reference/asset limits remain in force. Baked channels render independently of tracker state; guides and unbaked previews do not export. [SC1 3D scene controls](../plan/feature-expansion.md) is next.
