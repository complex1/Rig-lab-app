# Production media contract

This page records the M6 foundation. **MD1 (0.28.0, schema 18)** expands its original audio/PSD limits and adds retained source files, voice takes and phonetic review. Use the [MD1 contract](media-expansion.md) and [workflow](../ui/media-expansion.md) for those current capabilities; the original subset descriptions below remain historical.

M6 adds audio clips, switch-based mouth cues, layered raster import, project tabs, an artwork library, MP4 export, and a snapshot render queue. The app is version 0.7.0 and document schema is 7. The project ZIP container remains version 2. The new adapters use the existing renderer, command system, and pinned dependencies; UUID is now also a direct editor dependency already present in the workspace.

## Audio sources, clips, and mixing

`Media` owns checksummed WAV sources, stable-ID clips, and mouth cues. Sources support RIFF/WAVE PCM16, mono or stereo, at 8–192 kHz. Import rejects truncated chunks, invalid block alignment, unsupported sample formats, inconsistent RIFF sizes, and duplicate format/data chunks. Optional RIFF chunks and odd-byte padding are handled. The PCM layout follows Microsoft's [WAVEFORMATEX documentation](https://learn.microsoft.com/en-us/windows/win32/api/mmreg/ns-mmreg-waveformatex).

Each clip stores its start in shot frames, source In and exclusive Out in audio sample frames, gain 0–4, and mute state. Moving a clip also translates its mouth cues, with atomic rejection if bounds or cue overlaps become invalid. Source trims retain authored cue entries; cues only affect the portion of the clip still active after trimming. Mute affects sound and retains mouth animation.

Mixing maps the requested half-open shot range to 48 kHz stereo PCM16. Mono duplicates to both channels; other sample rates use linear interpolation. Clip contributions sum and hard-clip to the output range. The output count is `floor((Out − In) × fps_den × 48000 / fps_num)`. Seeking does not change authored audio. There is no pan, effect chain, floating-point source format, compressed-audio import, or high-quality offline resampler yet.

Audio imports are limited to 64 MB per source, 128 MB total, 64 sources/clips, and ten minutes per source. Mixed output supports up to ten minutes. Existing shot and package limits also apply. Playback preparation currently builds a mixed WAV; long ranges can take noticeable time to prepare.

## Preview and waveform

The Audio panel draws the selected clip's per-frame RMS amplitude against the shot range. Clicking it seeks; it is a timing display rather than a sample-level multitrack editor. Clips expose start, source trim, gain, and mute controls.

On macOS, preview writes a temporary mixed WAV for the remaining shot and starts `/usr/bin/afplay`. The visual playback anchor is reset when that playback starts. Pausing, seeking, looping, switching tabs, changes to authored data, and closing stop/restart the relevant preview. The player is stopped and temporary files are retired on shutdown. A playback failure disables sound while visual playback remains available.

This is an initial preview adapter, not an audio-device master clock. Device startup latency, long-run drift, physical AV synchronization, and audible quality still need manual acceptance. Offline mixing and video timing are verified separately. Other operating systems need their own preview adapter.

## Mouth timing

A `MouthCue` references a clip, an existing M4 switch group, a direct child drawing or None, and an absolute `[start,end)` frame range. Its stable ID survives edits, save/recovery, and undo. Cues on the same group cannot overlap, including cues from different clips. Cues apply after ordinary switch tracks while both the cue and clip are active. Outside them, the existing switch animation resumes. A selected child's own animated visibility still applies.

The editor supports explicit cue creation/removal, bounded CSV import, and an amplitude-based open/closed draft. CSV uses `start,end,mouth`; frame positions are integers and the final field matches a direct child's name. `None` is reserved for a blank selection. Imports are atomic. The format is a simple three-field timing interchange, without quoted-field CSV semantics.

The draft samples source RMS at a chosen frame step and joins adjacent identical choices. It requires nonoverlapping target space and explicit open/closed drawings and threshold. It does not recognize speech, words, or phonemes. Review and edit the draft. Deleting a clip removes its source when unused and its dependent cues. Removing a switch or referenced mouth child prunes invalid cues. Undo restores identities and bytes.

## Layered PSD and PNG

The PSD adapter follows the [Adobe Photoshop file specification](https://www.adobe.com/devnet-apps/photoshop/fileformatashtml/). It supports version-1, 8-bit RGB PSDs with 1–128 flat raster layers, RGB plus optional alpha, raw or PackBits RLE channel data, bounded dimensions, offsets, names, visibility, opacity, and Normal/Multiply/Screen/Overlay blending. Layer records are reversed into the editor's painter order. Unicode names are read where supplied. Each imported raster layer becomes a named group containing a packaged PNG.

PSB, groups, empty layers, masks, clipping layers, custom blend ranges, adjustment/text/effect data, ZIP channel compression, CMYK, and higher bit depths are rejected with an explicit conversion diagnostic. Unknown additional features are rejected rather than silently discarding appearance. The adapter uses raster layer pixels; it does not reconstruct Photoshop's editable drawing or text model. PSDs and decoded layer data are limited to 128 MB, with up to 4096 pixels per side.

PSD and PNG can open as unsaved project tabs or be inserted into the active scene through one undoable command. Source PSDs are not modified. Project saves package the converted layer PNGs; the original PSD file is not embedded. Image rigging and raster mesh deformation remain separate work.

## Project tabs and recovery

Up to 16 tabs retain independent documents, histories, save paths/fingerprints, dirty flags, selected layer, frame, mode, and viewport. Opening and creating projects retain the current tab without requesting a save. Switching commits the current transaction and checkpoints a dirty document before storing it. Playback stops, and transient tools are reset for the destination.

Each document identity appears at most once per window; opening another copy of the same UUID activates its existing tab. Recovered documents receive a fresh project UUID. This avoids recovery-slot collisions within the window. The existing separate-window session locks remain unchanged.

Closing a dirty tab uses Save/Discard/Cancel. Closing the window visits remaining tabs and applies that guard to each; Cancel stops the close sequence. Running exports are cancelled and cleaned before the normal window-close sequence. Background queue jobs use snapshots and can continue while a project tab is closed. Inactive dirty tabs have checkpoints; tabs themselves are not restored as a saved workspace layout. Unfinished drawing drafts and transient tool selections are not persisted across switches.

## Artwork library

Original Spark and Speech bubble starter artwork is generated from repository-native SVG. Custom library entries use `.riglab` packages in `~/Library/Application Support/Rig Lab/Library`, or `RIG_LAB_LIBRARY`. Saving a selection captures setup geometry, world placement, image assets, baked style paints, drawing holds, and effects contained in the subtree. It excludes skeleton bindings, shot tracks, mouth cues, and audio.

Insertion allocates fresh layer/geometry/point/exposure IDs, remaps internal effect references, and deduplicates image bytes. It is one reversible edit. Library captures retain setup artwork rather than baking the displayed rig pose. Existing entries are not overwritten; a unique filename is created. Library browsing is capped at 500 packages. This is an artwork library, not a retargetable rig/action catalog or online asset marketplace.

## Video and batch jobs

Video uses an installed FFmpeg executable resolved from `RIG_LAB_FFMPEG`, common macOS paths, or PATH. It is invoked directly with structured arguments, without a shell. It is not bundled or linked into the app. The adapter uses the documented FFmpeg [image-sequence input](https://ffmpeg.org/ffmpeg-formats.html#image2-1) and [transcoding options](https://ffmpeg.org/ffmpeg.html).

Each video job renders the exact requested integer-frame range through the existing sequence exporter, composites onto white, mixes audio for that range, and encodes H.264/AAC MP4. Dimensions must be even; frame rate retains its numerator/denominator. A temporary MP4 is finalized without replacing an existing destination. `video.json`, `encoder.log`, source frames, and optional `mix.wav` remain with a successful job. H.264/AAC are lossy; renderer agreement is checked before encoding rather than claiming byte equality with decoded MP4.

The render queue captures up to 32 project snapshots, with independent image/MP4 settings. [M8C](color-formats.md) extends image jobs to PNG8, PNG16, and EXR with per-job color profiles. Jobs run sequentially while live editing continues. A failure is recorded and later jobs may continue. Cancellation stops the current job and retains completed jobs. A final `batch.json` records outcomes. A process crash can leave an incomplete job; resumable encoding and persistent UI queues are not implemented.

CLI batches use a JSON `jobs` array with `project`, `kind` (`Png` or `Mp4`), optional `[In,Out]` range, optional `[width,height]` size, and `gpu`. Project paths resolve relative to the batch manifest. All documents and settings are loaded/validated before output begins. The destination folder must be new. The UI captures snapshots at enqueue time; a CLI batch captures them when the batch starts.

Failure/cancellation cleans only files owned by the current job; pre-existing destinations are refused. Completed batch jobs and unrelated files are retained. Video cancellation stops and waits for FFmpeg before cleanup. Distribution with an embedded encoder and broader codec/container coverage remain later decisions.

## Storage and remaining acceptance

Schema-7 manifests add a defaultable audio inventory. WAV bytes live at `audio/<sha256>.wav`, outside the JSON and independently of image assets. Loading validates inventory paths, hashes, PCM data, references, IDs, and cue ranges. The combined document/resource payload is limited to 156 MB, reserving space inside the existing 160 MB package ceiling. Atomic saves, fingerprint conflicts, and recovery use the established package path.

Schema-6 projects gain empty media collections; older migrations retain their established conversion. Frozen schemas 1–6 verify compatibility without modifying originals. Physical audio/video synchronization, tablet, IME, VoiceOver, gesture feel, input latency, large production scenes, and other platforms remain separate acceptance work.

M8C specifies MP4 color conversion/metadata explicitly: opaque sRGB input, limited-range YUV, BT.709 primaries/matrix, and sRGB transfer. This output policy is fixed independently of PNG/EXR project defaults. See the [color/output contract](color-formats.md).
