# D4 editable text results

Recorded **30 November 2026** on the current Apple Silicon Mac. Application **0.23.0**, bundle build **24**, document schema **14**, package container **2**.

## Delivered

Draw → Drawing → Text creates and edits native text layers. Controls include multiline Unicode content, searchable bundled/system font families, size, weight, italic, wrapping width, direction-aware alignment, line height and letter spacing. Canvas placement creates a preview; Finish commits once and Cancel/Escape discards it. Properties offers Edit text and Convert to outlines. Layers identify text with an original T icon.

Text retains its content/settings and a vector glyph cache with exact font identities. Picking, playback and exports use those glyphs and preserve appearance when fonts are unavailable. Missing or changed font files require explicit replacement before reshaping. Conversion keeps appearance and removes only editable text metadata; Undo restores it. Direct point edits/animation and weighted binding require conversion first. Whole-layer transforms, paints and animation remain available.

The native input field supports Unicode typing, multiline Enter, IME preedit/commit and safe character deletion. Unconfirmed candidates are discarded when leaving the field or switching tabs. Font families refresh correctly when returning to a project. Pending drafts follow tabs, remain outside saves/exports and reject finishing against changed or locked sources. Preview feedback follows the new glyph bounds. Shared font blobs keep the inspector's Japanese and other fallback glyphs readable without copying font files.

[Workflow/control guide](../ui/editable-text.md) · [Data/shaping contract](../architecture/editable-text.md).

## Verification

- **255 workspace tests pass**, including ten new tests: three scene-core cases for reshape/history/conversion, independent duplicates/deletion and protected caches; two project-io cases for frozen schema-13 migration and portable text save/recovery; five editor cases for deterministic outlines, wrapping/alignment/spacing/style, missing fonts/limits, combining/complex scripts and multilingual inspector-font coverage. On this Mac the shaping checks cover Greek, Cyrillic, Arabic, Hebrew, Devanagari, Japanese and combining marks.
- **31 native D4 cases pass** with synthetic pointer, keyboard and IME events through the actual drawing/text handlers. They cover preview placement/rendering, save/export exclusion, creation and exact undo/redo, Unicode typing, Enter, IME commit/cancel/blur, Backspace/Escape, layout updates, conversion appearance, protected point tools, no-ops, locks, stale sources, explicit missing-font replacement, tab drafts/fonts/composition, Setup guards, independent copies, glyph picking, compact read-only forms, persistence and outputs. [D4 audit](../../output/d4-input-audit.json).
- **Three animated CPU-exported frames match the committed preview bytes exactly** and are distinct. The 240×160 CPU/GPU comparison records mean absolute byte error **0.0205013021** on the 0–255 channel scale, below the declared bound of 2. The full calibrated M8C output audit was not repeated.
- All earlier regressions pass: **39 topology**, **30 raster**, **19 brush**, **24 layer**, **21 delivery**, **17 media**, **50 form**, **29 drawing**, **20 timeline**, **14 transform** and **13 rigging** cases. Including D4, this is **307 native cases**, plus **16 workspace routes** and the general tab guards. Forms retain **184 configurations / 368 rendered frames**; D4 additionally renders its form at 280/340/440 px widths. Reports: [topology](../../output/d4-topology-audit.json), [raster](../../output/d4-raster-audit.json), [brush](../../output/d4-brush-audit.json), [layers](../../output/d4-layers-audit.json), [delivery](../../output/d4-delivery-audit.json), [media](../../output/d4-assets-audit.json), [forms](../../output/d4-forms-audit.json), [drawing](../../output/d4-drawing-audit.json), [timeline](../../output/d4-timeline-audit.json), [transforms](../../output/d4-transform-audit.json), [rigging](../../output/d4-rigging-audit.json), [routes](../../output/d4-workspace-audit.json), [tabs](../../output/d4-tabs-audit.json).
- Formatting and strict workspace Clippy pass. The local Mac bundle is ad-hoc signed and verified, and its build identity matches the release executable. [Build verification](../../output/d4-build-verification.json).
- Four packaged native captures cover the selected text layer, editable preview, multilingual content and 1040×700 editing. Capture runs preserve the practice-file hash. [Capture record](../../output/d4-native-captures.json) · [Check summary](../../output/d4-checks.json).
- The text dependency/font inventory and retained notices are included in the local bundle. Local system/user font binaries are not embedded in projects. [Inventory](../../third_party/d4-notices.json).

## Bounds and remaining acceptance

Each source allows **16,384 UTF-8 bytes / 4,096 Unicode scalars / 256 lines**. Each layer allows **8,192 shaped glyphs / 65,536 outline commands / 128 resolved font identities**. A document allows 256 text layers within the existing global entity bound. Input font supplements retain at most 16 faces / 64 MiB using shared blobs. The [contract](../architecture/editable-text.md) lists numeric layout bounds.

Physical macOS input-method/candidate-window operation, accessibility and advanced bidirectional caret/selection behavior in the inspector remain acceptance work. Larger production loads and broader font-format coverage remain open. This initial release uses one style per text object, monochrome outline glyphs and explicit conversion before point-based rigging/animation. Rich text, text-on-path, color/bitmap emoji, font embedding/subsetting and editable SVG text import remain extensions. Current SVG import still asks for outlined text.

D1–D4 now have initial working drawing releases. **F1 full frame-by-frame workflow is next** in the [feature program](../plan/feature-expansion.md); the other requested feature families remain planned. Existing project sources, user windows and the learning website are preserved.

## Practice and native views

Open [Type Studio](../../output/d4-text.riglab). Edit the headline, rewrap the story, inspect the mixed-script block, animate a whole layer or undo an outline conversion. The [guide](../ui/editable-text.md) walks through each control and workflow.

![Selected editable text](../../output/d4-text.png)

![Pending text preview](../../output/d4-text-preview.png)

[Multilingual editor](../../output/d4-text-unicode.png) · [Compact editing](../../output/d4-text-compact.png)

```sh
./scripts/editor test --workspace --locked
./scripts/editor clippy --workspace --all-targets --locked -- -D warnings
./scripts/editor fmt --all -- --check
./scripts/package-editor
./target/release/rig-lab-editor --audit-text --audit-topology --audit-raster --audit-brush --audit-layers --audit-delivery --audit-assets --audit-forms --audit-drawing --audit-timeline --audit-rigging --audit-transforms --audit-workspaces --audit-tabs --smoke-test /tmp/d4-native.png --recovery-dir /tmp/d4-recovery
```

Use new owned paths. The delivery regression requires installed FFmpeg. Audits create their own practice scene and refuse to overwrite an existing fixture. `--text-preview` prepares a read-only synthetic view only with `--smoke-test`.
