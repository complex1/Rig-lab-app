# MD1 media expansion results

Recorded **1 December 2026** on the current Apple Silicon Mac. Application **0.28.0**, bundle build **29**, document schema **18**, package container **2**.

## Delivered

**Animate → Audio** adds reviewed imports of AIFF, MP3, AAC/M4A, FLAC, Vorbis/Ogg, Opus, CAF and broader WAV sample formats. The existing PCM16 path retains source samples; other inputs normalize through the local FFmpeg adapter. Original bytes and adapter descriptions are packaged independently of playback WAVs. Original-source inspection/save-copy is also available for imported PSD artwork.

**Record** provides a bounded macOS default-microphone session with elapsed/peak feedback, Stop/Review, audition, explicit one-step Insert and Discard. Recording uses an original packaged Swift/AVFoundation helper. The app does not insert a clip during capture or take review. Active recording protects tab switching, and pending takes protect project close.

**Lip sync → Phonetic draft** adds actual local Rhubarb phonetic/English recognition and JSON interchange, direct-child mouth mapping, a seekable timing strip, an isolated stage candidate, editable cue ranges/drawings and one-step Apply with explicit replacement. Source UUID/revision and target checks reject stale plans; locks and overlap validation remain authoritative. Drafts follow project tabs and protect close. Analysis settings collapse after a result, leaving review actions first. The manual/amplitude workflow remains available and can edit applied cues. Existing switch animation resumes outside the active cue/clip ranges.

PSD v1 imports now support nested Normal/full-opacity pass-through folders, ZIP/prediction channels, empty layers, simple offset/inverted/disabled raster pixel masks and RGB ICC normalization. Masks are baked into imported PNG alpha. Unsupported appearance features remain explicit conversion errors; the original source is retained through copying, artwork-library insertion, complete rig packages, save and recovery.

[Illustrated workflow](../ui/media-expansion.md) · [Storage/adapter contract](../architecture/media-expansion.md) · [Dialogue Studio practice project](../../output/md1-dialogue-studio.riglab).

## Verification

- **340 workspace tests pass**, including **21 MD1 additions**: eight core cases cover trim-relative/rational timing, mapping and span rejection, allocation/atomicity, Apply/Undo/Redo, replacement conflicts, source checksums/cleanup, clip moves and provenance through copied/library artwork. Four PSD cases cover nested order/source bytes, mask flags, bounded ZIP prediction and malformed/unsupported groups. Two audio, two speech and two recording tests cover source preservation, cancellation/output bounds, result validation and owned-session cleanup. Three project-io cases cover frozen schema-17 migration, schema-18 save/recovery/mislabeled rejection and original inventory/path/hash corruption.
- **37 MD1 native checks pass**, including real audio decodes, actual offline phonetic recognition, synthetic Analyze/Apply/seek-strip events, invalid-row and stale-result rejection, explicit replacement, exact Undo/Redo, project-tab review isolation, locked targets, pending-draft/take close guards, and simulated recorder Stop/Insert/Cancel/Discard. Complete rig insertion preserves original-media owners and bytes. [Native audit](../../output/md1-media-expansion-audit.json).
- All **425 previous native checks pass**, for **462 combined**. The existing forms audit still renders **184 states / 368 frames**; all **20 workspace routes** and tab guards pass. [Check summary](../../output/md1-checks.json).
- The local **FFmpeg 8.0** installation successfully decoded generated AIFF, FLAC, MP3, AAC/M4A, Vorbis, Opus, PCM24 WAV, float32 WAV and CAF fixtures. All nine outputs met the declared PCM format/duration bounds and retained exact original bytes. This demonstrates those fixture paths, not every codec variant supported by FFmpeg.
- The official **Rhubarb 1.14.0 Intel macOS build**, running through Rosetta, produced **26 spans across six shapes (A/B/C/E/F/X)** from the normalized original dialogue fixture. English/PocketSphinx was checked separately with matching dialog text; its exact result is recorded in the [English recognizer check](../../output/md1-english-audit.json). These are execution/data-validity checks, not measured speech-recognition accuracy.
- **48 Full-quality CPU-exported frames match preview bytes exactly**, with **six distinct rendered mouth states**. Three GPU samples at 240×150 have mean absolute byte errors **0.032875**, **0.0327361111** and **0.032875** on the 0–255 scale, below the declared bound of 2. The corresponding 48-frame audio mix contains exactly **96,000 stereo sample frames at 48 kHz**.
- Strict Clippy and formatting pass. The app and recorder signatures verify, and the app binary UUID matches the release binary. `flate2` becomes a direct dependency using the already locked version/backend; **no new Cargo package is resolved**. Rhubarb and FFmpeg remain external. [Build record](../../output/md1-build-verification.json) · [Dependency notices](../../third_party/md1-notices.json).
- Five captures from the packaged editor cover audio/source feedback, PSD review, phonetic review, take review and a compact window. The example take shown in the capture comes from the fixture; no microphone was activated. Practice, frozen migration fixtures and earlier E1/C1/R1/F1/D4 project bytes remain unchanged after final verification. [Capture record](../../output/md1-native-captures.json).

## Boundaries

Microphone checks use an owned simulated process and read-only authorization status; **physical recording, permission dialogs and audible input/output acceptance were not exercised**. The bundled helper and UI are implemented, but device acceptance remains required. Real-speaker/language recognition accuracy, AV startup latency/drift, accessibility/input feel and larger production workloads remain open. The generated voice is a local, synthetic fixture, not a recording of a person.

Audio normalization/mixing stays PCM16. PSD support remains 8-bit RGB and layered raster appearance; clipping layers, pass-through opacity below one, complex/folder/vector masks, high bit depths, PSB, live text/effects and adjustments need conversion. The renderer boundary stays 8-bit sRGB. Pending takes/drafts are session state until Insert/Apply; project recovery stores authored media. External tool availability and Rosetta requirements are visible in setup; those binaries/models are not bundled. The full calibrated M8C audit was not repeated.

**TR1 tracking expansion** is next in the [feature program](../plan/feature-expansion.md).
