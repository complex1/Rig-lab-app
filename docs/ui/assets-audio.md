# Asset and audio context · UX7

> Navigation in 0.31.0: earlier workspace/page names in this guide map to tools and named windows in the Window menu. See the [persistent workspace guide](persistent-workspace.md). Earlier captures show the interface at their recorded milestone.

**MD1 update (0.28.0):** reviewed imports now accept broader audio formats, retain original audio/PSD bytes, and add voice recording and phonetic mouth timing. See the [media expansion guide](media-expansion.md) for current supported formats and workflows.

Rig Lab **0.18.0** adds artwork thumbnails, staged import reviews, waveform thumbnails, source details and audio/cue navigation. Document schema remains **12**.

## Browse artwork

Open **Draw → Assets**. The browser has three collections, a name filter and six-item pages:

- **Project** shows setup thumbnails for root-level artwork items. Click a card to select its layer/group. Embedded sources lists the image resources used by the selected item.
- **Starters** shows the original Spark and Speech bubble vectors. Click a card to review it before insertion.
- **Library** shows local `.riglab` artwork files. Click to prepare a review. Refresh reloads the file list and thumbnail state. Missing/corrupt files show a preview error; they are not silently replaced with other artwork.

Thumbnails show setup artwork at the source shot start, fitted to artwork bounds over a transparency checkerboard. They are editor previews, not current-pose animation samples. Video-reference groups remain in Scene → Tracking and cannot be inserted as static library artwork. Hidden/blank artwork can produce an empty preview.

Thumbnail work is lazy and runs one background job at a time. The interface keeps at most 32 ready thumbnail textures. Search, paging and selection do not change the project. **Save selected artwork to library** retains the existing setup-artwork save operation; inserted library artwork is independent of the original library file.

## Review an import

Choose **Preview artwork file** for PNG, supported PSD or `.riglab` artwork, or **Preview WAV file** under Animate → Audio. File reading, parsing and preview preparation run in the background. Cancel loading discards the pending result; it does not interrupt a decoder in the middle of its current operation.

The review is labeled **not imported** and shows the filename, dimensions/content counts or audio duration/rate/channels, a visual preview and source details. PNG color normalization and PSD import diagnostics remain available. Unsupported formats/features fail before insertion. Supported source limits remain the existing PNG/PSD/PCM16 limits; this increment does not broaden PSD or audio codec compatibility.

| Action | Result |
| --- | --- |
| Insert artwork | Inserts the reviewed artwork snapshot into the current root group as one undoable command |
| Open new tab | Opens an independent, unsaved snapshot with a new project identity |
| Import audio | Embeds the reviewed PCM16 WAV at the frame captured when preparation started; the review shows that frame |
| Cancel review | Discards the prepared source and leaves authored project data unchanged |

Artwork insertion retains placement, images, drawing holds and supported compositing. It does not insert the source project's rig, animation or audio. Open new tab can retain those source-project contents instead. Import errors keep the review available for correction/retry. A locked artwork destination rejects insertion without discarding the source.

Reviews belong to the current project. Switching/opening projects clears pending review/loading state, and an owner guard prevents applying a stale review to another project. A prepared snapshot uses the bytes already read; it does not reread a changed/deleted original file when Import is clicked. Reviews are transient and are absent from saved projects, recovery data and exports.

## Identify and navigate audio

Open **Animate → Audio → Audio clips**. Clip cards show a trimmed-source waveform thumbnail, name, active duration and embedded/muted/zero-gain state. Filtering retains the active selection; if it is outside the filter, clear the search or choose a matching clip to reveal its properties.

The selected clip's main waveform appears before its property fields:

- **Fit shot** shows the shot range; **Fit clip** shows the active clip interval.
- Click or drag to seek. Seeking stops playback and stays within shot bounds, without creating keys or editing timing.
- Amber bars show mouth-cue intervals. Previous cue/Next cue seek to in-shot cue starts. The Cue list disclosure provides named intervals for direct navigation.
- Source amplitude remains visible when the clip is muted or its gain is zero. The waveform is a binned peak overview before gain/mute, not the mixed playback signal or a sample editor.
- Clips outside the shot and playback sound being off have explicit state messages.

**Clip properties** retains name, timeline start, gain and mute. **Source & trim** identifies the embedded source, format/rate/channels, byte size and active source interval in seconds. Changing a clip's timeline start still moves its linked cues through the existing validated command. Removing a clip removes its cues; undo restores them.

WAV samples are stored inside the project. Renaming or removing the original disk file does not break playback after import. The persisted source name is the embedded asset's name; original absolute paths are not stored as live links. Identical audio bytes can share one embedded asset even when used by multiple clips. A library file remains a disk source until inserted; project image/audio resources are embedded copies.

## Review and acceptance

Open [Media Studio](../../output/ux7-media.riglab) to browse artwork, two synthesized audio clips and mouth cues. [Results and native captures](../research/ux7-results.md) record tests and limitations. Sound playback still uses the existing native audio player; no physical-device latency or output acceptance is claimed here.

```sh
./target/release/rig-lab-editor --audit-assets --smoke-test /tmp/ux7-native.png --recovery-dir /tmp/ux7-recovery
./target/release/rig-lab-editor --project output/ux7-media.riglab --media --media-tab 2 --asset-collection starters
./target/release/rig-lab-editor --project output/ux7-media.riglab --preview-media /path/to/source.wav
```

Use a new owned audit path. Reports use `ux7-native.tabs.assets.json`; the audit creates `ux7-native.assets.riglab` and an adjacent `.assets.media` folder with generated test sources. `--preview-media` prepares a visual review without importing it. Ordinary File → Open retains its established direct-open behavior.
