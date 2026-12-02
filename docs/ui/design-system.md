# Rig Lab design system · Graphite

This is the implemented UI foundation in **0.25.0 (R1 raster deformation), introduced in 0.12.0 (UX1)**. It replaces the milestone-by-milestone collection of floating tool windows with stable workspaces and a shared visual language. Document schema is 15 for raster meshes, editable text and raster tiles; UI preferences are separate from animation data. The source remains private and the first platform macOS.

The reference implementation is `apps/editor/src/ui/design.rs`, with workspace routing in `workspace.rs` and reusable chrome in `shell.rs`. Review the live library through **Help → UI components & icons** or `--style-guide`. It contains actual native widgets, states, color roles, and the complete icon family.

## Principles

1. Keep artwork central. Routine tools belong in a dock, not over the canvas.
2. Organize by the animator's task: Draw, Rig, Animate, Scene, Deliver.
3. Expose the workspace, editing mode, tool, selection, and keying state explicitly.
4. Give a section a clear title and keep its next action close to the relevant settings.
5. Use consistent widgets and units; explain complexity progressively through hints, tooltips, and collapsed details.
6. Preserve authored behavior. Navigation and layout changes must not create keys, rewrite geometry, or enter document undo history.

## Color tokens

| Role | Value | Use |
| --- | --- | --- |
| Background | `#13171C` | Viewport, tool rail, menu/status bars, input wells |
| Panel | `#1B2027` | Hierarchy, inspector, timeline |
| Raised | `#232A32` | Secondary actions, hover surfaces |
| Border | `#313A45` | Panel boundaries and control outlines |
| Paper | `#FFFFFF` | Transparent artwork's display backdrop; absent from export |
| Text | `#E1E7EE` | Primary content |
| Muted | `#97A5B5` | Labels, units, secondary information |
| Teal | `#63D0B9` | Selection, active workspace, primary action |
| Amber | `#EFB965` | Auto-key and keyframe emphasis |
| Error | `#F58085` | Failure status and recovery guidance |

Selection uses a tinted background and an explicit label/underline. Keyframes retain shape distinctions. State must remain understandable without color alone. Automated checks verify at least 4.5:1 contrast for the tested primary/muted/accent token combinations and primary-action text; they do not certify the entire app's accessibility or disabled text.

## Typography, geometry, and spacing

Use the bundled egui proportional family consistently: body/buttons 12 pt, supporting text 10.5 pt, section labels 10 pt, panel headings 14–16 pt. Timeline values and coordinates use an 11 pt monospace role. Tool captions use 8.5 pt alongside a labeled hover target. Sizes are logical points and scale with the native display.

The spacing base is 4 pt, with 8 pt as the common gap, 10–12 pt panel padding, and restrained 4 pt corners. Buttons and numeric fields have 28 pt minimum interaction height. Avoid oversized headings and rounded pills for every control. Menu items are flat; primary actions are filled; compact tool buttons show selection and hover states.

## Component contract

| Component | Required behavior |
| --- | --- |
| Primary action | Verb label, teal fill, dark text, one clear next step in its context |
| Secondary action | Quiet raised surface; never compete with the primary action |
| Icon button | Original geometry, stable hit target, hover label and accessible button name |
| Workspace tab | Icon + task label, active tint/underline, documented shortcut |
| Tool rail item | Icon + short caption, selected state, explanation of prerequisites |
| Inspector tabs | Only tabs relevant to the active workspace; one body at a time |
| Section label | Short semantic title; supporting copy remains subordinate |
| Numeric field | Explicit property/unit, precise typing and dragging, existing transaction/Auto-key rules |
| Slider | Paired with a readable value when precision matters; bounded range |
| Disclosure | Real expand/collapse behavior; state is UI-only |
| Hierarchy row | Stable document/node identity, separate selection/drag and pinned eye/lock targets, indentation, Cmd/Shift selection, current authored visibility and full-name tooltip |
| Hint / empty state | Explain the current state and a concrete next action |
| Status | Concise result or actionable failure; full text on hover |
| Progress | Actual job progress and cancellation; never imply a frozen queue follows subsequent edits |
| Media card | Proportional artwork or trimmed-source waveform, readable name, content/source summary and explicit selection |
| Import review | Mark as not imported, show prepared-source details, expose apply/cancel, retain failed reviews and guard project ownership |
| Audio overview | Show source peaks before gain/mute, distinguish cue intervals/playhead, seek without changing authored timing |

Use `design::button`, `icon_button`, `section`, and `hint`, plus the shared egui style. New reusable components belong in this module rather than ad-hoc implementations in feature panels. UX6 adds `property`, `number`, `xy`, `frame_range`, `slider`, `summary`, `advanced`, and `key_button`: labeled field responses, explicit units, non-mutating inspection, ratio/multiplier display and UI-only disclosures. See the [property form contract](properties.md). The [UX3 rigging workflow](rigging.md) uses the same components for guided setup, binding feedback and temporary test poses. The [UX5 drawing workflow](drawing.md) adds contextual tool options, transient draft states, anchor/handle markers and held-cell feedback. [D1 vector ink](brushes.md) adds diameter/response/taper forms, explicit pressure/fallback status and temporary width silhouettes. [UX6 standardizes feature forms](properties.md) across camera, motion, controls, audio, tracking and delivery; [UX7 asset/audio context](assets-audio.md) adds thumbnail cards, staged reviews, source-state summaries and navigable waveforms. [UX8 delivery history](delivery.md) adds immutable snapshot summaries, per-job outcomes, explicit persistence errors and checks against saved output. Broader physical input/accessibility and feature parity work continues through the UX backlog.

## Icons

The implemented set has **44 original outline icons** on a 24-unit grid with consistent 1.5 pt strokes, rendered as vector geometry. It covers selection, drawing, rigging, weights, keys, camera, export, layers, groups, images, visibility, locking, structural edits, file/history actions, transport, settings, fit, curves, audio, tracking, status, search, and help.

The matching original macOS app mark is retained as [SVG source](../../apps/editor/assets/rig-lab-icon.svg) and bundled as `RigLab.icns`. Rebuild it with `python3 scripts/build-app-icon.py` on macOS.

Do not substitute emoji, missing Unicode glyphs, or unrelated icon families. Icon-only controls need a name and tooltip. Important navigation retains text. The catalog includes reserved semantic icons for reuse; their presence alone does not imply a feature exists. Move/Rotate/Scale and separate point editing are implemented through the [UX2 workflow](transforms.md).

## Layout and persistence

The fixed order is menu/actions → project tabs → workspaces. The working area contains a left hierarchy, slim tool rail, central viewport with tool/view context, and right inspector. A resizable bottom timeline switches between grouped keyframes and curves with a shared channel browser/filter. [UX4](timeline.md) adds marquee selection, explicit per-channel actions and value/easing graphs. Compact curve layouts reserve canvas space and scroll their editor content. Routine camera, tracking, drawing, controls, motion, audio/assets, color, and queue content is docked. Dialogs remain for file choices, shot/export settings, unsaved changes, recovery, and help.

Normal and compact native captures cover 1320×940 and 1040×700 logical windows. Inspector content scrolls; long names truncate with tooltips. The [Layers panel](layers.md) is collapsible/filterable and follows selection by revealing ancestors and the active row. It supports ordered multi-layer drag/drop, a pinned root drop target and atomic delete/duplicate operations. Curves use a separately sized scrollable timeline pane.

Workspace/page, editing mode, hierarchy/inspector widths, and the keyframe timeline height are stored separately in `~/Library/Application Support/Rig Lab/Preferences/workspace-v1.json`. Writes replace an owned temporary file atomically. Invalid, unsupported, or corrupt preferences fall back to safe defaults. Tree filtering/disclosure and transient drafts are not persisted to this file. View → Reset workspace layout restores standard sizes. Different windows have independent live layout; the last normally closed window writes preferences. Native smoke runs skip preference loading/writing.

## Interaction and validation

Keep document commands, history, Auto-key, workers, and save/recovery behavior authoritative. UI navigation commits an existing edit before changing context; changing workspaces stops playback. Switching a tool tab within the same workspace preserves playback unless another operation requires stopping it. Leaving tracking point-pick mode or pressing Escape clears it. Workspace and tool shortcuts are suspended for typing and dialogs.

See the [workflow map](workflows.md), [UX1 results](../research/ux1-results.md), and [prioritized UX backlog](ux-backlog.md). Native captures establish launch and visible layout, not physical tablet/trackpad feel, VoiceOver completion, IME acceptance, calibrated display matching, or production-scene performance.

D4 adds a Text layer icon and multiline content editor, searchable font family selector, unit-aware font/layout controls, pending-composition feedback and the existing Finish/Cancel pattern. [Text controls](editable-text.md) use the same inspector and advanced disclosure as drawing tools.

F1 adds a virtualized exposure grid as a third timeline mode, precise From/Through range fields, grouped timing commands and amber move previews. Magnetic onion colors and advanced Shift & Trace use the shared property/disclosure controls. [Frame-by-frame workflow](frame-by-frame.md).

R1 adds source/pose mesh controls inside Rig → Controls → Mesh / pins. Original drawn edges/vertex handles, selected vertices, rejected-preview colors, explicit source coordinates/UVs, normalized weight forms and advanced topology/removal disclosures follow the shared language. [Raster mesh workflow](raster-deformation.md).

## W1 desktop density

The 0.31.0 persistent shell retains the dark/teal palette and original outline icons. Its controls use compact spacing, a single contextual tool row, grouped icon tools, right-side Style/Layers and a compact Timeline. Auxiliary controller forms are retained for subsequent workflow refactoring. Panel arrows are drawn with outline geometry, not font-dependent glyphs. See the [workspace specification](../refactoring/workspace-specification.md).
