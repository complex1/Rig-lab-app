# M8C color and image output results

Recorded **28 November 2026** on the current Apple M1 Pro Mac using Metal, Rust 1.95.0, and installed FFmpeg 8.0. Application **0.11.0** uses document schema **11** in the unchanged version-2 package. The already locked `moxcms` 0.8.1 is now a direct dependency; no additional package was resolved. Its exact notices and dependency license texts are bundled.

M8C delivers explicit color/output defaults, per-job overrides, tagged sRGB/Display P3 PNG, PNG16, linear float32 OpenEXR, and ICC conversion for standalone PNG imports. **M8 remains in progress.** M8D versioned scripting is next; live systems follow later.

## Delivered workflow and scope

Press **Output** in the project bar to choose the project's profile and image format. Frame image follows those defaults. Export sequence and the Media render queue can override them; queued jobs retain a frozen document and settings. Defaults participate in normal undo, independent tabs, packages, migration, and recovery.

PNG uses straight RGBA with an sRGB chunk or embedded Display P3 ICC profile. PNG16 stores converted samples at 16-bit depth. EXR uses linear premultiplied RGBA, float32 channels, explicit D65 primaries, and uncompressed scanlines. The built-in ICC payload is padded for ColorSync and given a fixed creation date for reproducible output.

Standalone PNG import expands supported pixel types and converts RGB/grayscale ICC profiles into packaged 8-bit sRGB artwork, retaining alpha and reporting conversion/clipping. Full-range sRGB-transfer CICP supports sRGB/P3 primaries and takes precedence over ICC. Unreadable or unsupported color metadata fails with a diagnostic. Untagged input is assumed sRGB.

The existing renderer, canvas, artwork colors, interpolation, and compositing remain **8-bit encoded sRGB SDR**. Output conversion preserves appearance in profile-aware viewers; it does not add source precision, wide-gamut authoring, HDR, linear-light compositing, or calibrated monitor proofing. Existing packaged assets, SVG-embedded images, PSD, and video retain their prior input interpretation. Read the [full contract and limits](../architecture/color-formats.md).

## Automated evidence

**190 workspace tests pass.** Formatting and strict Clippy (`-D warnings`) pass. The full M0–M8C headless verifier preserves earlier fidelity, rigging, drawing, tracking, audio, package, recovery, and export checks.

New test coverage includes:

- Known sRGB/P3 conversion values, transfer breakpoints, neutral colors, encoded-versus-linear alpha handling, and tagged/legacy output behavior.
- True 16-bit conversion, ICC round trips, P3-to-sRGB clipping, palette/gray expansion, alpha preservation, metadata precedence, and unreadable/unsupported profile diagnostics.
- Reproducible ICC metadata, profile alignment, atomic image replacement, extension mismatch, failed destination preservation, and owned temporary-file cleanup.
- EXR sequence extension/metadata and cancellation cleanup.
- Per-project output history without geometry/ID changes; schema-10 migration and future-schema rejection.
- Output settings retained with packaged media and recovery, plus batch JSON overrides and independent snapshots.

The [M8C report](../../output/m8c-report.json) and [combined report](../../output/report.json) record the executable audit:

| Check | Observed result |
| --- | --- |
| Shot | `[0,120)` at 24/1 fps, 960 × 720, five seconds |
| Tagged P3 PNG16 | All 120 exported frames byte-match same-frame encoded CPU preview |
| Inverse color conversion | Six PNG16 samples convert back to identical 8-bit sRGB pixels (threshold ≤2/255) |
| CPU/GPU | Frames 0, 24, 40, 46, 71, 119 pass mean <1/255 and p95 ≤8/255 |
| Independent EXR decode | FFmpeg reads a 2×2 float32 test with correct channel order, orientation, linear P3 values, and associated alpha |
| EXR tolerance | Maximum float error about 0.000000060 (threshold <0.000001) |
| Mixed image batch | Tagged PNG16 and linear P3 EXR jobs retain their formats and metadata |
| Package/recovery | Exact document equality, including media, camera, tracking, and output defaults |
| Legacy output | Frozen schema-10 frame 46 remains byte-identical after migration |
| MP4 | H.264, 120 decoded frames, 24/1 fps, five seconds; limited-range BT.709 primaries/matrix with sRGB transfer |
| Audio | Existing 48 kHz stereo AAC mix retained |
| Mutation | Evaluation/export leave the authored document and allocator unchanged |

Covered-channel CPU/GPU mean errors span approximately 0.0052–0.0278/255, with p95 maximum-channel error at most 1/255. These checks concern a small fixture rather than production-size performance or calibrated output.

macOS ColorSync also recognizes the padded built-in Display P3 profile. Converting the exported frame to the system sRGB profile reproduces the reference 8-bit RGBA pixels; the [native check record](../../output/m8c-native-checks.json) retains the observed comparison. This is a numerical file-conversion check, not a calibrated screen or cross-player visual acceptance test.

The example [Courier · color output](../../output/m8c-color.riglab) retains M8B's reviewed parcel attachment, original footage snapshots, camera, courier, and audio, with P3/PNG16 defaults. Compare [tagged P3 PNG16](../../output/m8c-p3-16.png), [tagged sRGB PNG8](../../output/m8c-srgb-8.png), and [linear P3 EXR](../../output/m8c-linear-p3.exr). [MP4 preview](../../output/m8c-preview.mp4) uses the separately documented fixed video policy.

## Native app and packaging

The ad-hoc-signed local Apple Silicon app launches with the [Color and output panel](../../output/editor-color-output.png). The captured defaults and retained shot are checked visually; engine/API tests establish editing, file conversion, and persistence behavior. Physical pointer/tablet feel, IME, accessibility, calibrated display matching, device AV sync, Intel Macs, and other platforms remain acceptance work.

The app executable is replaced atomically and earlier running windows are preserved. A new example is copied into Application Support without overwriting a modified example. FFmpeg remains external. The source remains private and the app free to use, with macOS first. Distribution signing/notarization and a complete exact-version distribution audit remain release work.

## Reproduction

```sh
./scripts/editor fmt --all -- --check
./scripts/editor test --workspace --locked
./scripts/editor clippy --workspace --all-targets --locked -- -D warnings
./scripts/package-editor
./target/release/rig-lab-editor --verify output
./target/release/rig-lab-editor --verify-color output
./target/release/rig-lab-editor --project output/m8c-color.riglab --color --frame 46
```

The M8C-only verifier needs the M8B example; the full verifier generates it. FFmpeg and ffprobe are required for the EXR/video audit. Native smoke checks use disposable temporary project/recovery paths. EXR import, compression, half-float, deep/multilayer data, arbitrary profile selection for output, wide-gamut source authoring, and HDR rendering remain outside M8C.
