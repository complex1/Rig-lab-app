# UX7 asset and audio results

Recorded **29 November 2026** on the current Apple Silicon Mac. Application **0.18.0**, document schema **12**, package container **2**. No runtime dependency was added.

## Delivered

The [asset/audio contract](../ui/assets-audio.md) adds Project, Starters and Library collections with search, paging and setup-artwork thumbnails over a transparency checkerboard. Project cards select existing artwork; starter and library cards prepare a review. Lazy background thumbnail jobs use a bounded texture cache. Library load and preview failures remain visible.

Artwork and WAV file imports now prepare a snapshot in the background before the user inserts it. Reviews show the source name, visual preview, dimensions/content counts or duration/rate/channels, and import diagnostics. The user can insert artwork, open an independent unsaved tab, import audio at the captured frame, or cancel. Insertions use the existing validated commands and undo history. Failed insertion retains its review. Switching projects clears pending imports; an owner guard rejects stale reviews. Prepared bytes remain usable if the original file changes or disappears.

Audio cards show the active trimmed source, duration and embedded/muted/zero-gain state. The selected waveform supports shot/clip fit, click/drag seeking and mouth-cue navigation. Source details identify the embedded WAV, byte size and active trim. Source amplitude remains visible before gain/mute. Project images and WAVs are embedded copies; library files remain disk sources until insertion. Persisted source names do not imply live links to original absolute paths.

Media Studio is an original vector study with held drawings, a generated checkerboard image, two synthesized timing clips and three mouth cues. It reuses the original drawing study rather than third-party character artwork. The learning website is unchanged.

## Verification

- **216 workspace tests pass**. Two new tests cover peak preservation, stereo transients, trim/timeline mapping, gain/mute independence, shot-clamped seeking and cropped thumbnail generation without source edits.
- Formatting and strict workspace Clippy with `--all-targets -- -D warnings` pass.
- **17 native media cases pass**: read-only preparation/cancellation; one-command artwork/audio undo and exact redo; project-owner and locked-destination guards; captured import frame and source deduplication; prepared audio after source deletion; unsupported/missing files without edits; library independence; cue navigation; synthetic waveform click/drag seeking; UI-only filtering/fit/selection; mute/zero-gain waveform retention; embedded package round trip; and non-mutating thumbnails. See the [media audit](../../output/ux7-input-audit.json).
- Existing **50 form cases** cover **184 configurations / 368 rendered frames**. All **29 drawing**, **20 timeline**, **14 transform** and **13 rigging** cases pass. All **16 workspace routes** and project-tab checks pass, including clearing import reviews on tab switches. See [forms](../../output/ux7-forms-audit.json), [drawing](../../output/ux7-drawing-audit.json), [timeline](../../output/ux7-timeline-audit.json), [transforms](../../output/ux7-transform-audit.json), [rigging](../../output/ux7-rigging-audit.json), [routes](../../output/ux7-workspace-audit.json) and [tabs](../../output/ux7-tabs-audit.json).
- Eight current-build native captures cover artwork collections, artwork/audio review, audio navigation and compact layouts. Each launch uses owned temporary recovery paths and checks the practice-source hash. The capture library contains only generated test files. See the [capture record](../../output/ux7-native-captures.json).
- The local Mac bundle is rebuilt and ad-hoc signed as **0.18.0**, build **18**. User projects and existing running windows are preserved. See the [check summary](../../output/ux7-checks.json).

These checks cover targeted native interactions and visible layout. Waveforms are binned peak overviews, not sample editors or post-gain mixes. Import review provides a visual waveform, without pre-import sound audition. WAV/PSD compatibility retains its existing limits; the new native audit rejects malformed PSD, while existing parser tests cover supported PSD cases. Physical audio-device latency/output, VoiceOver/IME, tablet/trackpad behavior and production-scene performance remain separate acceptance work. The full calibrated M8C image/video audit was not repeated for this editor change.

## Practice and views

Open [Media Studio](../../output/ux7-media.riglab) using File → Open. Visit Draw → Assets to browse Project/Starters/Library, or Animate → Audio → Audio clips to select Beat.wav, seek on its waveform and inspect its cues. The inspector scrolls in compact layouts. Importing changes the open project; save a separate practice copy if desired.

| View | Native capture |
| --- | --- |
| Project artwork and embedded-source context | [Assets](../../output/ux7-assets.png) |
| Original reusable vectors | [Starters](../../output/ux7-starters.png) |
| Local artwork sources | [Library](../../output/ux7-library.png) |
| PNG snapshot before insertion | [Artwork review](../../output/ux7-artwork-review.png) |
| Trimmed clip cards, waveform and cue intervals | [Audio](../../output/ux7-audio.png) |
| WAV metadata and waveform before import | [Audio review](../../output/ux7-audio-review.png) |
| Project browser at 1040×700 | [Compact assets](../../output/ux7-compact-assets.png) |
| Scrollable audio inspector at 1040×700 | [Compact audio](../../output/ux7-compact-audio.png) |

## Reproduce

```sh
./scripts/editor test --workspace --locked
./scripts/editor clippy --workspace --all-targets --locked -- -D warnings
./scripts/editor fmt --all -- --check
./scripts/package-editor
./target/release/rig-lab-editor --audit-assets --audit-forms --audit-drawing --audit-timeline --audit-rigging --audit-transforms --audit-workspaces --audit-tabs --smoke-test /tmp/ux7-native.png --recovery-dir /tmp/ux7-recovery
./target/release/rig-lab-editor --project output/ux7-media.riglab --media --media-tab 2 --asset-collection starters
```

Use new owned audit paths. Reports follow the smoke prefix (`ux7-native.tabs.assets.json`). The audit creates a separate `ux7-native.assets.riglab` plus a generated `.assets.media` source folder and refuses to overwrite an existing practice file.

The next UX priority is delivery: persistent job history, stronger job summaries and output review. M8D scripting and broader parity work remain behind these usability improvements.
