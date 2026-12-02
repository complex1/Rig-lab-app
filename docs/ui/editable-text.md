# Editable text · D4

> Navigation in 0.31.0: earlier workspace/page names in this guide map to tools and named windows in the Window menu. See the [persistent workspace guide](persistent-workspace.md). Earlier captures show the interface at their recorded milestone.

Rig Lab **0.23.0** adds editable text layers. Open [Type Studio](../../output/d4-text.riglab) to try content, multilingual shaping and layout. Work in **Setup**.

## Create text

1. Open **Draw → Drawing → Text**. Click **New text · place on canvas**. The drawing-tool menu also has **Editable text**.
2. Enter content in the multiline field and choose a font. Enter creates a new line. Pick the new-text color and destination group/cell.
3. Click the canvas to place the layout's top-left origin. A **TEXT PREVIEW** appears; the project is still unchanged.
4. Adjust text or layout and review the canvas. Click **Finish** to create one editable layer. **Cancel/Escape** discards it. One Undo removes the layer.

An input method can compose a candidate in the field. Finish stays unavailable while composition is active; commit the candidate first. Backspace/Delete in the field edits characters. Neither key deletes a layer while typing.

![Editable text workspace](../../output/d4-text.png)

## Edit an existing layer

Select a text layer in Layers; its icon is a **T**. Properties and the Text panel show **Edit text** and **Convert to outlines**. Click Edit text, change content/settings, then Finish. The layer keeps its name, placement, paints and whole-layer animation. A single Undo restores the previous text and glyph geometry. Finishing unchanged text creates no undo entry.

To change an existing text layer's color or outline, finish the text preview and use Properties or Styles. New-text color applies when placing a new layer. Move, rotate, scale and animate text using normal layer tools. The saved outline cache supplies picking and rendering, including fonts that are unavailable on another machine.

![Pending text edit](../../output/d4-text-preview.png)

## Controls and their effects

| Control | Effect |
| --- | --- |
| Content | Unicode text, explicit newlines and tabs; up to 4,096 characters / 256 lines |
| Font family | Search bundled and installed families; choosing a different family is an explicit replacement |
| Size | Font em size in layer pixels, 1–1,024 px; layer scale is separate |
| Weight | Requested weight, 1–1,000; selects an installed/variable face or nearest available weight; unsupported synthetic bold is reported |
| Italic | Uses an available italic face or synthetic slant |
| Start / Center / End | Align each line; Start/End follow the paragraph's text direction |
| Wrap to width | Enable word wrapping within the chosen layer-space width; explicit newlines still break lines |
| Line height | Baseline spacing relative to font size, 0.5–4 em |
| Letter spacing | Additional cluster spacing, −20…100 px; use with care for connected scripts |
| Refresh installed fonts | Rescan this Mac after installing/changing fonts and refresh availability feedback |
| Allow available-font replacement | Allow changed font files or missing fallback faces to be replaced; choose/install a missing primary family first |
| Layout summary | Computed dimensions and shaped glyph count; missing/unsupported glyphs and font diagnostics appear below |

Spacing and font policy live under **Spacing & font availability**. A font's actual outlines can extend beyond its advance/layout box; the origin is the layout top, not the topmost ink. Wrapping does not resize the layer transform.

## Fonts and portable projects

**Ubuntu Light** and **Hack Regular** are bundled. Other faces come from installed fonts on this Mac. Rig Lab stores text/settings, exact font fingerprints and generated vector glyphs, without embedding local font files in the project. A project therefore keeps its appearance when opened without its original fonts.

Missing or changed fonts appear in the selected-text summary. The app preserves the saved glyphs. To reshape, install the original font and Refresh, choose another family, or explicitly allow available-font replacement when the primary family is still available. A completely missing primary family must be selected or installed first. Review the preview before Finish. Undo restores the previous source and glyph cache.

The canvas shapes mixed scripts, combining marks, bidirectional runs and font fallbacks. The inspector is a plain text field; advanced bidirectional caret/selection and physical input-method behavior still require device acceptance. Missing glyphs and color/bitmap-only glyphs produce visible placeholders and feedback; choose a font with monochrome vector outlines. This release uses one style per text object.

## Convert to outlines

Select the text layer and choose **Convert to outlines** in Properties or Text. The visible geometry remains exactly the same, and the layer becomes an ordinary vector shape. Use **Points · A** for point editing, topology tools, weighted binding or corrective/point animation. **Undo restores editable text**, including its source and font metadata.

Before conversion, direct point editing, shared geometry, weighted binding and point animation are blocked to protect the generated glyph cache. Text duplication creates independent editable copies; layer/cell deletion and undo retain the expected metadata behavior.

## Drafts and files

Text previews follow project tabs. Leaving the text field or switching tabs cancels an unconfirmed IME candidate while retaining the draft's preceding content. Finish rechecks the original source, destination transform, frame, exposure and locks. If any changed, the draft remains and reports the reason. Restore the source or cancel. Pending previews stay outside saves, recovery and exports. Finish or cancel before closing a pending project.

The new file is **schema 14 / container 2**. Earlier projects migrate without changing their originals. Each text layer is bounded to 8,192 glyphs / 65,536 outline commands; split large passages into separate layers. Rich text, text-on-path, color emoji, font packaging and editable SVG text import remain later work.

[Compact view](../../output/d4-text-compact.png) · [Unicode layout](../../output/d4-text-unicode.png) · [Engine contract](../architecture/editable-text.md) · [Verification](../research/d4-text-results.md)
