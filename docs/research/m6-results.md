# Production media workflow results

M6 implements embedded WAV audio, waveform timing, editable mouth cues and an amplitude draft, layered PSD import within a declared subset, project tabs, an artwork library, MP4 export, and snapshot batch rendering. The app is version 0.7.0, document schema is 7, and the package container remains version 2.

Date: **27 November 2026**. Verified on the current Apple M1 Pro/Metal stack with Rust 1.95.0 and the pinned eframe/Vello renderer. The installed FFmpeg 8.0 and ffprobe provide video encoding and inspection; they are not bundled. macOS preview uses its native audio player. The [production media contract](../architecture/production-media.md) gives precise behavior, bounds, and primary format references; the [editor guide](../../apps/editor/README.md) covers use.

## Delivered behavior

| Area | Implementation |
| --- | --- |
| Audio | Embedded PCM16 WAV, mono/stereo, frame placement, source trim, gain/mute, waveform seeking, deterministic 48 kHz stereo mix |
| Mouth animation | Stable half-open cues targeting switch drawings, explicit editing, atomic CSV import, editable amplitude draft |
| Layered artwork | Flat RGB8 PSD raw/RLE layers, names, offsets, alpha, opacity, visibility, supported blending; PNG import |
| Tabs | Independent documents, histories, paths/fingerprints, dirty flags, frame/viewport, switch checkpoints, close guards |
| Library | Original starter SVG assets, selected setup artwork packages, fresh insertion IDs, deduplicated images, undo |
| Video | Shared frame export followed by H.264/AAC MP4 encoding, rational fps, explicit range/size, white background |
| Queue | PNG/MP4 snapshots, sequential background work, cancellation, per-job outcomes, CLI batch manifests |
| Storage | Checksummed audio inventory, schema migration, normal saves and recovery, combined package bounds |

## Automated evidence

All **115 workspace tests** pass; formatting and strict Clippy checks pass. The M0–M5 suite remains included.

New tests check WAV chunk lengths, format and block alignment, rational mixing duration, exact clip placement and trim, resampling, gain clipping, mono/stereo and mute behavior, immutable seeking/mixing, half-open cue precedence, overlap rejection, clip movement with cues, audio deletion/undo, switch/child deletion cleanup, amplitude draft behavior, artwork insertion IDs and undo, raw/RLE PSD equivalence, layer order/offsets, truncated/unsupported PSD rejection, schema-6 migration, audio package deduplication, checksum rejection, recovery, queue preflight, cancellation, and odd-dimension video rejection.

The native [tab-state audit](../../output/m6-native-tabs.json) separately exercises real editor tab methods: edits to two projects, independent undo, dirty-close interception, checkpoint revision retention, close-one/retain-other behavior, and unchanged source-file fingerprint. The audit runs on disposable copies and a temporary recovery directory. It is not a physical keyboard/mouse test.

## Saved example and exports

The [M6 example](../../output/m6-media.riglab) retains the M5 courier, rig, drawings, and compositing. It adds an original five-second synthesized timing source, twenty mouth cues, and a named two-layer raster prop from an original PSD fixture. The tone source demonstrates timing and is not a spoken dialogue recording.

The verifier checks audio deletion/undo, library insertion/undo, exact package/recovery round trips, random-order and rational subframe evaluation, and immutable authored data. The offline mix contains exactly **240,000 stereo sample frames at 48 kHz**, covering the five-second shot.

All **120 CPU-exported PNGs** match independent preview renders byte for byte. Six representative frames pass CPU/GPU tolerance comparisons with the imported raster layers and changed mouth choices. Earlier M3–M5 export, GPU, mask/blend, SVG fidelity, and rigging checks continue to pass.

The [MP4 preview](../../output/m6-preview.mp4) contains **120 H.264 frames at 24 fps**, a **48 kHz stereo AAC stream**, and a **5.000-second** container duration. ffprobe checks these properties. H.264/AAC are lossy; no claim is made that decoded video pixels or audio samples are byte-identical to source renders/mixes.

A two-job snapshot batch exports PNG and MP4 subranges successfully. The generated [CLI batch example](../../output/m6-batch.json) loads its project relative to the manifest. Reports, paths, render timing, and comparison metrics are recorded in [report.json](../../output/report.json). Successful video jobs retain their frame sequence, WAV mix, encoder log, metadata, and probe record.

The [library prop example](../../output/m6-library-prop.riglab) demonstrates reusable setup artwork with raster resources. The [raw PSD](../../fixtures/media/layered-prop-raw.psd) and [RLE PSD](../../fixtures/media/layered-prop-rle.psd) describe identical original artwork and import to identical layer pixels and ordering.

## Native and packaging evidence

The development-signed macOS bundle launches independently of Cargo. Native Audio, Mouth cues, Artwork/library, and Render queue views are captured and inspected, including multiple project tabs. Audio trim is shown in seconds, while authored storage retains exact source sample positions. The signature and property list are checked.

Representative views: [Audio and tabs](../../output/editor-media.png), [Mouth cues](../../output/editor-mouth-cues.png), [Artwork/library](../../output/editor-library.png), and [Render queue](../../output/editor-media-queue.png).

These checks establish native launch, layout, and the audited tab-state operations. Physical AV synchronization, audio-device startup/drift, tablet, native IME, VoiceOver, trackpad gestures, and input-to-display latency still require manual acceptance. Only the current Apple Silicon Mac is verified.

## Current boundaries and next stage

Mouth drafts use amplitude; speech/phoneme recognition is not implemented. Audio preview uses a prepared WAV and a native process rather than an audio-device master clock. Compressed and floating-point audio imports, advanced mixing, and high-quality resampling remain open.

PSD support is deliberately bounded to flat RGB8 raster layers; unsupported Photoshop features are rejected. Library entries reuse setup artwork rather than complete animated rigs. Project tab layout and UI queue contents are session state, and encoding resume is not implemented. Video requires the installed encoder and currently targets lossy H.264/AAC MP4 with white background.

M7 is next: advanced deformation and procedural motion. Broader PSD/media formats, distribution packaging, large production workloads, and Moho parity/input audits remain open.
