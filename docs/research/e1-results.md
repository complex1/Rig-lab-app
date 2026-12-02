# E1 effects results

Recorded **1 December 2026** on the current Apple Silicon Mac. Application **0.27.0**, bundle build **28**, document schema **17**, package container **2**.

## Delivered

**Draw, Animate and Scene → Effects** provide ordered blur, drop shadow and color-adjustment stacks on artwork and groups. Stable effect identities, typed parameter forms/units, enable toggles, naming, reorder/removal and grouped animation channels integrate with history, locks, duplication, complete character packages and scoped actions. Parameter drags commit once. Explicit Key and Auto-key preserve the established distinction between changing defaults, editing existing keys and inserting new keys.

Group compositing adds **Luminance** alongside Alpha masks and existing blends/inversion. White/black/gray mattes use linear-light Rec.709 brightness multiplied by alpha. Clips and masks precede a group's filters; opacity/blend follow them. Filtered halos participate in conservative bounds and alpha picking. Legacy alpha-mask behavior survives migration.

Both renderers and export use shared bounded offscreen preparation. Blur approximates a Gaussian through three variance-matched box passes; shadow uses blurred alpha, fractional local offset and colored composition behind the source; Color adjusts linear exposure/contrast/saturation. Processing uses linear-light floating-point premultiplied color before returning to the established 8-bit sRGB renderer. **Full, Draft and Bypass** are editor-only tab choices; exports always use Full.

The native controls include compact parameter rows with adjacent Key buttons, labeled compositing forms and a viewport quality badge outside the fitted artwork. The original [Light & shade practice scene](../../output/e1-light-and-shade.riglab) contains editable text, vectors and textured raster paint, an animated shadow, animated blur and a four-stripe luminance matte. [Authoring guide and captures](../ui/effects.md) · [Evaluation/storage contract](../architecture/effects.md).

## Verification

- **319 workspace tests pass**, including **23 E1 additions**: nine scene-core tests cover order/identities, validation/limits/atomic failure, locked key and curve commands, bounded typed interpolation, dependency pruning, layer duplication, character packages, masks and deletion/Undo. Twelve renderer tests cover byte-exact identity bypass, linear-light blur, transparent halos and picking/bounds, ordinary/rotated shadows, stack order, group opacity, luminance/inversion, color, preview modes and allocation limits. Two project-io tests cover frozen schema-16 migration plus schema-17 save/recovery and mislabeled-payload rejection.
- **22 E1 native checks pass**, including synthetic Add/reorder/remove buttons, numeric dragging and exact Undo/Redo, explicit Key, Auto-key off/on, grouped curve retiming, lock rejection, dependent-channel cleanup, actual project-tab quality isolation, independent layer copies and save/reopen. [Effects audit](../../output/e1-effects-audit.json).
- All **403 earlier native checks pass**, for **425 combined**: characters 23; raster meshes 38; frame-by-frame 35; text 31; topology 39; raster paint 30; brushes 19; layers 24; delivery 21; assets 17; forms 50; drawing 29; timeline 20; transforms 14; rigging 13. Forms render **184 states / 368 frames**. All **20 workspace routes** and the existing tab guards pass.
- **24 Full-quality CPU-exported frames match preview bytes exactly**, while the audit tab retains Draft quality. There are **23 distinct frames** in the deliberately returning animation. Three GPU samples at frames 0, 12 and 23, rendered at 240×150, meet the declared mean absolute byte-error bound of **2** on the 0–255 scale; exact measured values are in the [check summary](../../output/e1-checks.json).
- Strict Clippy and formatting pass. The signed macOS bundle verifies and its binary UUID matches the release binary. No dependencies were added. [Build verification](../../output/e1-build-verification.json).
- Five screenshots from the packaged editor cover shadow controls, animated paint, luminance masking, Draft quality and a compact window. They were visually reviewed after correcting the animation-view mode and badge placement. The practice scene, frozen schema-16 fixture and earlier C1/R1/F1/D4 practice files retain their recorded bytes. [Capture record](../../output/e1-native-captures.json).

## Boundaries

Filter limits are eight per layer and 256 per document. Offscreen limits are eight active nesting levels, 4096 pixels per side, 4,194,304 pixels per surface, 16,777,216 offscreen pixels per frame and a conservative 256 MiB working-surface budget. Exceeding a limit reports an error; export never silently selects Draft or crops the filter. Effects are rasterized at the current output scale and are not cached between frames. Large scene performance still needs measurement.

Blur is a Gaussian approximation. The existing 8-bit sRGB render boundary remains; PNG16/EXR do not imply end-to-end HDR or extra source precision. Mask source/mode/inversion are static setup properties; matte-layer channels provide animation. Bypass affects preview rendering while document picking continues to use Full-quality effects. General shader/plugin effects, arbitrary driver graphs and physical animator/input acceptance remain outside this initial release. The full calibrated M8C audit was not repeated.

**MD1 media expansion** is next in the [feature program](../plan/feature-expansion.md).
