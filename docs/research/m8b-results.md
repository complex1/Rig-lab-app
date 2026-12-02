# M8B video references and reviewed tracking results

Recorded **28 November 2026** on the current Apple M1 Pro Mac using Metal, Rust 1.95.0, and installed FFmpeg 8.0. Application **0.10.0** uses document schema **10** inside the unchanged version-2 package. No new runtime dependency was added; FFmpeg remains an external helper.

M8B delivers silent packaged video references, bounded translation analysis, explicit review/correction, and baking to editable position keys. **M8 remains in progress.** M8C color and format extensions is next; scripting and live systems follow later.

## Delivered workflow

The Tracking panel imports a local movie segment into a reference group with a single image child and deduplicated PNG inventory. Start, decoded trim, rational rate, visibility, transforms, camera planes, and perspective quads participate in playback. References default to editor-only visibility; users can explicitly include them in output. The package reopens without the original movie.

Analysis follows a fixed grayscale patch forward and backward from a seed using normalized cross-correlation. Every sample starts Pending. Users inspect the score plot and source-pixel trail, accept/reject points, make manual corrections, or explicitly accept pending samples above a threshold. Scores measure template similarity rather than object identity. Corrections retain the original score and require renewed acceptance.

Baking requires a current source signature and an accepted sample at every integer frame in the requested range. It converts source pixels through the image quad, world placement, camera/depth projection, target plane, and parent transform into ordinary Linear position keys. One undo restores the preceding animation. Existing keys outside the range remain; removing the reference leaves the baked animation intact. See the [contract and usage guide](../architecture/video-tracking.md).

## Automated checks

**176 workspace tests pass.** Formatting and strict Clippy (`-D warnings`) pass. The complete headless verifier passes through M0–M8B, preserving prior rendering, rigging, drawing, audio, export, storage, and migration checks.

New regression coverage includes:

- Rational frame mapping, half-open trim visibility, Setup selection, and preview-only output policy.
- Deduplicated/off-frame resource inventory, import/delete undo and redo, shared copied frames, and target-link pruning.
- Pending/rejected/missing-frame bake gates, stale signatures, locked source/target rules, invalid ownership/reparent rollback, and source feedback rejection.
- Camera/root/quad coordinate conversion, preserved target offset, explicit parent-space offset, upsert identities, outside keys, and source deletion after baking.
- Fixed-template bidirectional analysis, low-contrast/work-budget/cancellation failures, and weak-match occlusion recovery.
- Schema-9 migration with pixel-identical frozen camera output, plus package/recovery preservation of all PNGs, reviews, corrections, and ordinary keys.
- Existing schemas 1–8 and all established M0–M8A tests remain covered.

The [M8B report](../../output/m8b-report.json) and [combined report](../../output/report.json) record the executable audit. The fixture generates original parcel footage, encodes an actual H.264 source, imports it through FFmpeg, and deliberately obscures its tracking patch for five frames. Known generated positions supply the manual corrections; this is a deterministic workflow check rather than a production-footage accuracy benchmark.

| Check | Observed result |
| --- | --- |
| Decoded reference | 48 frames, 320 × 180, 24/1 fps, two seconds |
| Visible synthetic patch | Mean and maximum integer-position error 0 pixels |
| Occlusion | All five obscured frames have weak scores |
| Review | All samples begin Pending; premature bake fails without changing the document |
| Corrections | Five source-pixel corrections explicitly accepted before baking |
| Attachment | 48 target-origin checks pass through camera/depth/quad conversion |
| Undo/redo | Exact animation restoration, retaining reserved identities |
| Timing edits | Retained draft becomes stale and cannot bake |
| Persistence | Package and recovery round trips; package reopens with generated source moved offline |
| CPU output | All 120 exported PNGs byte-match same-frame preview |
| CPU/GPU | Frames 0, 24, 40, 46, 71, 119 pass mean <1/255 and p95 ≤8/255 |
| Video | Five-second 960 × 720 H.264, 120 decoded frames at 24/1 fps |
| Audio | Existing 48 kHz stereo AAC mix retained |
| Mutation | Original movie, authored document, and allocator unchanged by evaluation/export |

The 48-frame analysis measured about 50 ms in the final full audit. Covered-channel CPU/GPU mean errors were approximately 0.0052–0.0278/255, with p95 maximum-channel error at most 1/255. The report retains exact values for this small fixture. These are not production-size performance or input-latency measurements. Integer translation of a deliberately stable texture does not establish accuracy for blur, rotation, zoom, changing illumination, repeated patterns, deformation, or long occlusion.

## Native checks and packaging

The ad-hoc-signed local Apple Silicon bundle launches with both Tracking tabs. Native smoke captures show [Reference / analyze](../../output/editor-tracking-reference.png) and [Review / bake](../../output/editor-tracking-review.png), including the deliberately corrected frame 46. See the [native check record](../../output/m8b-native-checks.json) for dimensions and hashes. These checks establish launch and visible layout; they do not certify physical pointer feel, tablet input, IME, accessibility, or device AV sync.

The example is copied to Application Support without overwriting a modified file. The application executable is replaced atomically, preserving running older windows. Existing third-party notices remain bundled. Source remains private and the app free to use, with macOS first. Distribution signing/notarization, a complete distribution dependency/resource audit, Intel Macs, and other platforms remain release work.

## Reproduction and boundaries

From the repository root:

```sh
./scripts/editor fmt --all -- --check
./scripts/editor test --workspace --locked
./scripts/editor clippy --workspace --all-targets --locked -- -D warnings
./scripts/package-editor
./target/release/rig-lab-editor --verify output
./target/release/rig-lab-editor --verify-tracking output
./target/release/rig-lab-editor --project output/m8b-tracking.riglab --tracking-tab 1 --frame 46
```

The M8B-only verifier requires the M8A fixture; the complete verifier generates it. Installed FFmpeg and ffprobe are required for video verification. Native smoke runs use disposable `/tmp` project copies and recovery directories.

Imports are bounded to 240 decoded frames, 10 seconds, 1280×720, 1–60 fps, and resource budgets. Analysis is translation only, with a bounded local search and no automatic acceptance. Movie audio, compressed-video streaming, rotation/scale/perspective tracking, optical flow, camera solving, and live attachment drivers are outside M8B. Baked keys must be regenerated after changing reference placement, camera animation, or target parents. Production footage, larger workloads, detailed Moho behavior matching, and physical desktop acceptance remain open.
