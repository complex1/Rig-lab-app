# UX8 delivery history results

Recorded **30 November 2026** on the current Apple Silicon Mac. Application **0.19.0**, build **19**, document schema **12**, package container **2**. No runtime dependency was added.

## Delivered

The [delivery contract](../ui/delivery.md) adds a Queue / History & output hierarchy. Queue cards retain immutable document/settings snapshots and summarize format, dimensions, rate, range, duration, profile, background, renderer and audio policy. Capture details identify the source project, revision, UTC timestamp and unique snapshot ID. Builder changes and project switching do not rewrite queued jobs.

History records native queue jobs and direct frame/sequence exports, with individual Queued, Rendering, Completed, Failed, Cancelled, Skipped and Interrupted states. Job metadata is separate from project saves and undo. Atomic per-job files and OS session locks preserve independent windows' records and identify ended sessions. Unreadable records and write errors are visible; failed persistence retains the current window's results and can be retried. Pending queue snapshots remain in memory; persisted history cannot resume or rerender them.

A compact job picker keeps the selected summary and output review ahead of the full search/filter controls. The review reads saved files in the background. PNG previews come from the saved first frame rather than the live canvas; EXR uses an external viewer. Sequence/video manifests are compared with the recorded settings. Missing/mismatched output is reported separately from its historical outcome. Open frame/movie/manifest and Reveal output folder act on the recorded destination.

The first video review exposed an existing duplicate JSON field: frame range and limited color range were both named `range`. Video metadata now retains the color-range field and adds an unambiguous `frame_range`. Encoding behavior remains unchanged. The practice fixture is an original vector/held-drawing study with a synthesized timing clip. The learning website is unchanged.

## Verification

- **221 workspace tests pass**. Five new delivery tests cover independent session locks/interrupted classification, per-job metadata round trips, corrupt/future records, failed writes preserving prior metadata, effective MP4 summaries, UTC dates, completed/cancelled/skipped outcomes, partial cleanup and checks against exported images.
- Formatting and strict workspace Clippy with `--all-targets -- -D warnings` pass.
- **21 native delivery cases pass**: frozen project/settings identity; distinct snapshot IDs; active-project/history preservation during export; individual image outcomes; origin-project retention after context changes; saved PNG8/PNG16 preview; history reload through another store; missing final frames; mismatched manifests; direct EXR sequence and still-image history; completed/cancelled/skipped outcomes and cleanup; batch-start failure; live/ended session classification; corrupt-record warnings; odd-size MP4 preflight; actual MP4 review; compact read-only history inspection; and practice-source preservation. See the [delivery audit](../../output/ux8-input-audit.json).
- The native audit renders actual small CPU PNG8, Display P3 PNG16 and EXR32 sequences, a saved current frame, and an H.264/AAC MP4 using installed FFmpeg. Independent ffprobe inspection confirms **96×72**, **3 frames at 24 fps**, **0.125 seconds**, and **48 kHz stereo AAC**. See the [video probe](../../output/ux8-video-probe.json).
- Existing **17 media**, **50 forms**, **29 drawing**, **20 timeline**, **14 transform** and **13 rigging** cases pass. Forms still cover **184 configurations / 368 rendered frames**. All **16 workspace routes** and tab/history/draft guards pass. See [media](../../output/ux8-assets-audit.json), [forms](../../output/ux8-forms-audit.json), [drawing](../../output/ux8-drawing-audit.json), [timeline](../../output/ux8-timeline-audit.json), [transforms](../../output/ux8-transform-audit.json), [rigging](../../output/ux8-rigging-audit.json), [routes](../../output/ux8-workspace-audit.json) and [tabs](../../output/ux8-tabs-audit.json).
- Current-build native captures cover delivery preparation, saved PNG/video/still output, failure/interruption and compact inspectors. They use owned temporary history/recovery paths and verify the practice-source hash. Test records are not added to the user's normal delivery history. See the [capture record](../../output/ux8-native-captures.json).
- The Mac application is rebuilt and ad-hoc signed as **0.19.0**, build **19**. Existing user windows/projects are preserved. See the [check summary](../../output/ux8-checks.json).

These are targeted automated checks and native visual review. Sequence review checks metadata and boundary files, not every intermediate frame or file provenance. Video review checks the manifest and movie's presence; it does not replace external playback review. ffprobe verifies the generated test movie's stream properties. Physical audio-device output/latency, calibrated color, VoiceOver/IME, physical tablet/trackpad input and production-scale performance remain separate acceptance work. The full calibrated M8C output audit was not repeated for this editor change.

## Practice and views

Open [Delivery Studio](../../output/ux8-delivery.riglab), then Deliver → Render queue. Set a small output range/resolution, add a snapshot, change builder settings and compare its frozen card. Render it, switch to History & output and review the saved image/movie and snapshot details. Normal user history starts with the user's own submitted jobs.

| View | Native capture |
| --- | --- |
| Queue preparation | [Queue](../../output/ux8-queue.png) |
| Completed image summary and saved preview | [History](../../output/ux8-history.png) |
| Encoded movie and review actions | [Video](../../output/ux8-video.png) |
| Saved current-frame preview | [Still frame](../../output/ux8-still.png) |
| Recorded filesystem failure | [Failure](../../output/ux8-failure.png) |
| Ended-session feedback | [Interrupted](../../output/ux8-interrupted.png) |
| History at 1040×700 | [Compact history](../../output/ux8-compact-history.png) |
| Queue at 1040×700 | [Compact queue](../../output/ux8-compact-queue.png) |

## Reproduce

```sh
./scripts/editor test --workspace --locked
./scripts/editor clippy --workspace --all-targets --locked -- -D warnings
./scripts/editor fmt --all -- --check
./scripts/package-editor
./target/release/rig-lab-editor --audit-delivery --audit-assets --audit-forms --audit-drawing --audit-timeline --audit-rigging --audit-transforms --audit-workspaces --audit-tabs --smoke-test /tmp/ux8-native.png --recovery-dir /tmp/ux8-recovery
./target/release/rig-lab-editor --project output/ux8-delivery.riglab --media --media-tab 3
```

Use new owned audit paths and installed FFmpeg. Reports use the smoke prefix (`ux8-native.tabs.delivery.json`); the native audit refuses to overwrite an existing practice fixture. The history-location environment override allows isolated capture runs without modifying normal user history.

Keyboard/accessibility coverage and physical input acceptance are the next UX priority. Workspace customization and M8D scripting remain later work.
