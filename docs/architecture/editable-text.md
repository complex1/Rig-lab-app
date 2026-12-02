# Editable text · D4

Rig Lab 0.23.0 uses document schema **14**, container **2**. Text is authored as Unicode content and layout settings, with a portable vector glyph cache. Fonts are resolved only when the user creates or reshapes text. Playback, picking, thumbnails, CPU/GPU rendering, recovery and export use the stored geometry.

## Document and authoring contract

`Artwork.texts` maps a layer ID to a `TextObject`. Its source stores content, font family, size, weight, italic, line height, letter spacing, optional wrapping width and direction-aware Start/Center/End alignment. Metadata records resolved font family/file SHA-256/collection index, layout dimensions, glyph count, missing glyph count, diagnostics and an outline hash.

The node remains a normal filled path, owns its cached geometry exclusively and uses normal placement, paints and layer animation. The cache hash validates its line/cubic/close commands. Direct point editing, shared geometry, point animation, correctives and weighted binding are rejected while the layer is editable text. Whole-layer animation and existing rigid binding remain available. Convert to outlines before using point-based rigging or editing. Text copies have independent source/cache data even when linked duplication is requested; a copied cell retains editable text.

`TextEdit::Create`, `Update` and `ConvertToOutlines` are validated history commands. Reshaping retains layer and geometry IDs and replaces the generated control-point set. Update preserves paints, placement and whole-layer animation. Conversion removes only the text metadata, preserves the rendered outline geometry and can be undone exactly. Layer deletion prunes metadata; undo restores it. An unchanged source/cache adds no history entry.

## Shaping and font policy

The editor uses pinned [Parley 0.13.0](https://docs.rs/parley/0.13.0/parley/) with its HarfRust shaping, bidirectional layout, fallback and complex-script line breaking, and [Skrifa 0.49.0](https://docs.rs/skrifa/0.49.0/skrifa/) for unhinted monochrome glyph outlines. Quadratics become mathematically equivalent cubic segments. Parley's positioned glyphs supply baseline and advance; the outline adapter changes font Y-up coordinates to scene Y-down coordinates. Font variation coordinates and suggested italic skew are applied. Weight selects available/nearest faces; a requested synthetic bold is reported and is not silently manufactured.

Ubuntu Light and Hack Regular come from the already pinned `epaint_default_fonts` package and are bundled with their notices. Other faces are discovered through Fontique's macOS system-font backend. This release does not copy system/user font files into projects. The manifest stores font identities and geometry only. The inspector can refresh installed fonts. Missing or changed exact font identities are reported; they never trigger reflow at load/export. Editing such text requires an explicit replacement choice. Font availability results are cached until refresh.

Missing characters and glyphs with no supported monochrome vector outline produce a count/feedback and a visible fallback glyph/box. Color/bitmap emoji rendering, rich text with multiple style ranges, text-on-path, native editable SVG `<text>` import, per-character animation, font embedding/subsetting and optical font-axis controls remain extensions. Existing SVG import still asks for text converted to outlines.

## Drafts, input and persistence

Text authoring works in Setup. A canvas click captures destination, inverse placement, frame, color and shaped text. Existing-text editing additionally captures its node, geometry and metadata. Changes update a preview document; the authored document remains unchanged until Finish. Finish revalidates source, parent, placement, visibility, locks, exposure and frame. Stale/invalid drafts remain available for correction or cancellation. Drafts follow tabs in memory and stay outside save/recovery/export. Pending drafts use the existing close guard.

The inspector uses egui's native text-input adapter and multiline TextEdit. Enter inserts a line while focused. IME preedit blocks Finish; Commit accepts the full Unicode candidate. Escape cancels, and text-field Backspace/Delete do not delete a layer. Resolved fonts supplement the inspector input family through shared blobs, capped at 16 faces / 64 MiB without copying font files. The canvas uses the shaped layout. Bidirectional caret/selection behavior in the plain inspector field and physical macOS input-method operation remain acceptance work; synthetic events verify the software path.

Schemas 1–13 migrate to 14 with empty text metadata, preserving existing artwork/tiles/identities. Schema-13 documents that already contain text metadata are rejected instead of being treated as legacy data. The archive remains container 2, with no new binary entry type. Unknown future schemas fail without modifying the source. The frozen [schema-13 fixture](../../fixtures/legacy-v13.riglab) covers the preceding D3 artwork and raster representation.

## Bounds

Each text source allows 16,384 UTF-8 bytes, 4,096 Unicode scalars and 256 lines. A layer allows 8,192 shaped glyphs, 65,536 outline commands and 128 resolved font identities. A document allows 256 editable text layers, within the existing global 500,000-entity bound. Font size is 1–1,024 px, wrapping width 1–8,192 px, line height 0.5–4 em and letter spacing −20…100 px. These are initial bounds rather than a production-load certification.

[Workflow and controls](../ui/editable-text.md) · [Verification](../research/d4-text-results.md)
