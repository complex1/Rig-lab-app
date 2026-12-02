# Delivery history and output review · UX8

> Navigation in 0.31.0: earlier workspace/page names in this guide map to tools and named windows in the Window menu. See the [persistent workspace guide](persistent-workspace.md). Earlier captures show the interface at their recorded milestone.

Rig Lab **0.19.0** adds per-job history to native render queues, direct image-sequence exports and current-frame exports. Document schema remains **12** and the project container remains **2**. History is local editor metadata, separate from authored animation and undo.

## Prepare and render a queue

Open **Deliver → Render queue → Queue**. Choose MP4 or an image sequence, set the half-open frame range and resolution, then add the current project snapshot. Image sequences expose PNG8/PNG16/EXR32, profile, transparent/white background and CPU/GPU settings. MP4 uses H.264/AAC, opaque white, sRGB/BT.709 delivery and requires even dimensions and installed FFmpeg.

Every queued card summarizes format, dimensions, renderer, frame range/count, rate, duration, profile, background and audio policy. Snapshot details identify the capture time, source project, project revision and unique snapshot ID. Changes to the live project or builder settings do not change a queued snapshot. Several snapshots can share a project name; their IDs remain distinct.

Choose **Choose folder & render** to create a new batch folder without overwriting an existing destination. The inspector switches to History & output. Editing and project switching can continue while a worker renders the captured documents. Each job retains its origin project even when a different tab becomes active.

Pending queue snapshots live in the current window's memory. Job records are persisted when rendering starts. History stores metadata and outcomes, without the document snapshot needed to resume or rerender. Closing a window does not restore its unstarted queue on the next launch.

## Read history

Open **Deliver → Render queue → History & output**. Choose a job from the picker. Find & filter jobs opens search for project names or snapshot IDs and filters for all jobs, the active project, completed jobs or jobs needing attention. Refresh reads other windows' records and updates whether their sessions are still active. Choosing a job changes only the inspector. The inspector scrolls to reveal the full preview, output actions and snapshot details at compact sizes.

| State | Meaning |
| --- | --- |
| Queued | A submitted batch job is waiting for earlier jobs |
| Rendering | The renderer or encoder is working; progress and the current phase are shown |
| Completed | The exporter reported success; output review checks whether files remain available |
| Failed | Validation, rendering, encoding or filesystem work failed; the job retains the error |
| Cancelled | A started job stopped after cancellation was requested |
| Skipped | A submitted job did not start because its queue was cancelled |
| Interrupted | A previous session ended before a terminal result was recorded; it is not resumed automatically |

Cancellation retains earlier completed output and removes the active export's own partial files. Later jobs receive Skipped records. A cleanup/reporting error is shown separately; a batch-report error does not change an already completed job into a failure. A cancellation request that arrives after a successful job completes does not relabel that job.

History retains snapshot settings, project identity/revision, source path, timestamps in UTC, output destination, frame progress and a result message. The current job's source path identifies where its project came from; exports never reopen that file to replace the captured document. Direct current-frame records distinguish Setup and animated views. Direct sequences and queued image/video jobs share the same history.

## Review the saved output

Selecting a completed job starts a background check against its recorded destination. The result does not depend on the current canvas.

- PNG sequences check the recorded project/range/count, dimensions, profile/format, alpha, rate and renderer against `sequence.json`, then check the first and last frame. The thumbnail comes from the saved first frame and is normalized to the editor's sRGB preview. Intermediate frames are not individually checked.
- EXR sequences use the same manifest and file checks. Open exported frame uses an external viewer; the editor does not invent an EXR thumbnail.
- MP4 jobs check `movie.mp4` and the matching `video.json`, including dimensions, range, rate and audio-stream policy. Open movie launches the user's macOS viewer for picture/sound review. File/manifest presence does not certify video decode or playback quality.
- Current-frame jobs check the saved image. PNG receives a saved-image thumbnail; EXR opens externally.

**Check output again** refreshes file availability. **Reveal output folder** opens Finder when the folder exists. **Open output manifest** exposes sequence/video metadata. Missing, moved or mismatched output has an explicit error while the historical Completed outcome remains intact. The editor does not search for moved files or recreate deleted output. Thumbnails are visual reviews, not a calibrated color or HDR proof.

## Persistence and failures

Normal launches use `~/Library/Application Support/Rig Lab/Delivery`. `RIG_LAB_DELIVERY_HISTORY` can select an owned directory for testing. Each job has an independently written versioned JSON record; writes use a new temporary file, flush it and atomically replace only that job's record. Per-session OS locks distinguish active windows from ended sessions. One window does not overwrite another window's records. History reads the newest 200 persisted records plus the current window's records; files are not automatically deleted. A 10,000-record scan limit reports an error rather than silently dropping an unbounded directory.

Unreadable or unsupported history records appear as warnings while valid entries remain visible. Persistence errors keep jobs visible in the current window and do not stop rendering. **Retry saving history** retries records owned by the current window after a filesystem problem is corrected. A metadata write failure can leave an older on-disk state that appears Interrupted after restart; inspect its output folder before deciding to render again.

Headless `--export`, `--video` and `--batch` commands retain their established manifests and CLI behavior. This history increment covers native editor deliveries; it does not import old manifests, auto-resume jobs, retain document snapshots, or add a retry/rerender action.

## Practice and checks

Open [Delivery Studio](../../output/ux8-delivery.riglab). Add a small 0–3-frame, 96×72 image sequence first, render it, inspect the saved preview and compare the snapshot details after changing the project. See [results](../research/ux8-results.md) for native captures and acceptance limits.

```sh
./target/release/rig-lab-editor --audit-delivery --smoke-test /tmp/ux8-native.png --recovery-dir /tmp/ux8-recovery
./target/release/rig-lab-editor --project output/ux8-delivery.riglab --media --media-tab 3
./target/release/rig-lab-editor --project output/ux8-delivery.riglab --delivery-view history
```

Use new owned audit paths. The audit writes `ux8-native.tabs.delivery.json`, creates a separate `ux8-native.delivery.riglab` practice file and an adjacent `.delivery` directory containing history and generated output. It renders tiny actual PNG8/PNG16/EXR sequences and an MP4 through installed FFmpeg. Sound-device and calibrated-output acceptance remain separate work.
