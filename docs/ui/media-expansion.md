# Media expansion

> Navigation in 0.31.0: earlier workspace/page names in this guide map to tools and named windows in the Window menu. See the [persistent workspace guide](persistent-workspace.md). Earlier captures show the interface at their recorded milestone.

MD1 in **0.28.0** adds broader audio imports, reviewable microphone takes, phonetic mouth timing and more PSD layer features. Open [Dialogue Studio](../../output/md1-dialogue-studio.riglab), then **Animate → Audio**. Its original Nori artwork has nine mouth drawings, locally synthesized example dialogue and imported PSD props. Play the shot to see the applied cues; the project embeds its playback audio and original files.

![Audio and original-source review](../../output/md1-audio.png)

## Import audio

1. Choose **Audio clips → Preview audio file** and select a local WAV, AIFF, MP3, AAC/M4A, FLAC, Ogg/Vorbis, Opus or CAF file.
2. Review its waveform, duration, decoded sample format, original format and import frame. Preparing a file does not change the project. Cancel review to leave it untouched.
3. Click **Import audio**. One Undo removes the clip and its newly introduced resources.
4. Select the clip to change its start, gain/mute and source trim. Timeline placement uses shot frames; source In/Out uses sample frames internally and seconds in the inspector. The source end is exclusive.
5. Expand **Original source** to inspect the embedded original and save a byte-for-byte copy to a new filename. **Source & trim** describes the decoded audio used for playback and export. Neither depends on the source file remaining on disk.

Native mono/stereo PCM16 WAV retains its sample bytes/rate. Other supported files use the local FFmpeg installation to create 48 kHz stereo PCM16. Source bytes are retained separately, including high-bit-depth, floating-point and compressed sources. Normalized playback has 16-bit precision; keeping a 24-bit/float original does not make the current mixer high precision. Import supports the first audio stream; multichannel inputs downmix to stereo. Decoder failures remain import errors rather than partially inserted clips.

The supplied Mac already has the FFmpeg adapter available. On another Mac, install FFmpeg as for video export. Codec availability follows that installation. Inputs and decoded sources are limited to 64 MiB each and ten minutes; decoded audio plus retained original media share a 128 MiB document budget. A converted file that exceeds a limit is rejected, with no silent truncation. The existing project package ceiling also applies. See the [source contract](../architecture/media-expansion.md).

## Record a voice take

Choose **Record** inside Animate → Audio.

1. Seek the intended insertion frame and choose a maximum take length of **1–120 seconds**.
2. Click **Start recording**. The app uses the system default microphone; macOS requests access if necessary. Change the default input in System Settings when you need another device. Denied permission or an unavailable device leaves the project unchanged.
3. Watch elapsed time and peak **dBFS**. **Stop & review** finalizes a 48 kHz mono PCM16 WAV. The maximum duration also stops capture. **Cancel recording** discards the session.
4. Name the completed take and use **Audition take** to listen. **Insert take** creates one audio clip at the frame captured when recording started. You can move the clip afterward in Audio clips. **Discard take** retires its temporary files.

![A take awaiting insertion](../../output/md1-take.png)

A completed take remains temporary until inserted. Saving the project does not insert it. Close protection asks you to insert or discard a pending take; active capture must stop/cancel before changing project tabs. Completed takes and phonetic reviews follow their existing project tabs during the session. Recording and speech drafts are not restored across application restarts. The screenshot uses an example take; automated checks did not activate a microphone. Physical device/permission-dialog/latency acceptance remains open.

## Make phonetic lip sync

**Lip sync → Phonetic draft** produces editable timing based on recognized speech sounds, using the optional local Rhubarb tool. It emits **visemes**—mouth shapes that group similar sounds—not a word transcript or individual phoneme transcription. The original amplitude and CSV tools remain under **Manual / amplitude**.

1. Prepare a mouth switch group with direct child drawings. The practice scene's **Mouth shapes** group contains **A–H and X**. Expand **Targets** to choose the audio clip and mouth switch.
2. Choose **Phonetic** for language-independent sound analysis, or **English / PocketSphinx**. Optional dialog text can help English analysis. Only the selected source trim is analyzed; generated seconds begin at that trim's start.
3. Click **Analyze speech**. It runs locally and can be cancelled. The project stays unchanged while it works. Alternatively, import Rhubarb JSON describing the same trimmed recording, with seconds starting at zero.
4. Expand **Mouth mapping** and assign the detected shapes to direct child drawings or Blank. Several shapes may use the same drawing. **Match exact A–X drawing names** supplies unique exact-name matches. Map first: changing a mapping rebuilds the generated timing.
5. When a result is ready, review actions appear first. Enable **Preview draft on stage**, click the timing strip to seek, or use a row's **Seek** button. Inspect the animation while the source document stays unchanged.
6. Page through the rows, edit **In/Out frames** and mouth choices, and remove unwanted rows. Ranges are `[In, Out)` and must not overlap on a mouth switch. Short sound spans can collapse when quantized to shot frames.
7. Choose **Replace this clip's existing mouth cues** only when you want replacement on this clip/switch. Cues from other clips are retained and can still cause an overlap conflict. Apply remains disabled for an invalid or stale plan.
8. Click **Apply reviewed cues**. This is one Undo step, independent of Auto-key. Labels, clip references and final frame timing persist in the project. Ordinary switch channels remain intact and resume outside active cues. Discard draft cancels the candidate.

![Phonetic review, Apply and timing strip](../../output/md1-review.png)

| Shape | Typical use |
| --- | --- |
| A | Closed pressure for M/B/P |
| B | Teeth/consonants and some EE sounds |
| C | Open E/AE |
| D | Wide open A |
| E | Rounded O |
| F | Puckered U |
| G | Teeth against lip for F/V |
| H | Raised tongue for L |
| X | Rest |

These are drawing conventions; review the fit for your character. Recognition does not supply a calibrated confidence score. Changing authored project data after analysis invalidates the draft; changing the selected clip or switch also blocks Apply. Locked mouth layers reject cue edits. A pending review protects project close until Apply or Discard. The manual page also edits applied cue ranges and mouth choices, with Undo, rather than requiring removal/recreation. Muting audio retains mouth animation, matching the existing cue contract.

### Speech tool setup

**Speech tool setup** links to the [official Rhubarb release](https://github.com/DanielSWolf/rhubarb-lip-sync/releases/tag/v1.14.0). Keep its executable and `res` models together, then use **Choose Rhubarb executable…** if it is not detected. A chosen path belongs to the current tab's session. The official macOS build uses Intel code and may require Rosetta on Apple Silicon.

For repository development, [scripts/install-rhubarb](../../scripts/install-rhubarb) installs the pinned 1.14.0 release with checksum verification under the local development toolchain. `RIG_LAB_RHUBARB` can override discovery. Rhubarb and FFmpeg are external tools, not embedded in the application. Recognizer installation needs a download; subsequent analysis runs locally without uploading audio. [Upstream usage and shape conventions](https://github.com/DanielSWolf/rhubarb-lip-sync/blob/v1.14.0/README.adoc).

## Import layered PSD artwork

Use **Draw → Assets → Preview artwork file**, review the hierarchy/thumbnail and diagnostics, then **Insert artwork** or **Open new tab**.

![Grouped PSD import review](../../output/md1-psd.png)

The supported PSD v1 subset is **8-bit RGB** with raw, PackBits, ZIP or ZIP-prediction channels; nested Normal folders; full-opacity pass-through folders; Unicode names; offsets; visibility; opacity; Normal/Multiply/Screen/Overlay blending; and simple raster pixel masks. A raster mask's offset, background, inversion and disabled flag are applied to the imported PNG alpha. This preserves the masked pixels; the Photoshop mask is baked rather than becoming a separately editable Rig Lab mask. The original PSD remains available through Original source. Tagged RGB ICC pixels use the established sRGB normalization path; untagged pixels are assigned sRGB.

PSB, CMYK/higher bit depth, clipping layers, folder/vector/real masks, density/feather, pass-through opacity below 100%, live text/effects, adjustments and custom blend ranges still require conversion. Unsupported appearance features produce an error. This is broader layered-raster support, not general Photoshop document compatibility. The parser follows the [Adobe file format specification](https://www.adobe.com/devnet-apps/photoshop/fileformatashtml/).

The limits are 128 layer records, 32 folder levels, 4096 pixels per side and 128 MiB for source/decoded-layer budgets, within the shared media and package limits. Copies, artwork-library captures and complete rig packages retain source provenance with remapped owner IDs. Removing the final owner can retire an original; Undo restores it.

![Compact native review](../../output/md1-compact.png)

Inspectors scroll in short windows. The timeline points to mouth cues when a shot has cue animation without ordinary animation channels. [Verification](../research/md1-results.md) records automated evidence and physical acceptance boundaries. [TR1 tracking expansion](tracking-expansion.md) is now available in 0.29.0.
