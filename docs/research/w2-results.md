# Rig Lab 0.33 — W2 stable layout, resizing and docking

Delivered December 2, 2026, as macOS build 34. Open [Rig Lab Editor](../../output/Rig%20Lab%20Editor.app), then choose **Window → Workspace layouts**. The [workspace manual](../../academy-website/dist/manual/workspace.html) includes a current annotated native screenshot and the controls for resizing, docking, fitting and saved layouts.

## Behavior

- Tools stays on the left. All 15 other panels can join Upper right, Lower right or Bottom tab groups, float or hide. Drag tabs between groups or onto another tab to reorder; explicit placement menus provide the same destinations. Escape cancels a dock drag.
- Panel allocations remain stable across tool and timeline-mode changes. Three visible splitters control right width, upper-group height and bottom height. Double-click restores the relevant default dimension. Small windows constrain displayed sizes without overwriting requested sizes.
- Established canvas scale, zoom and pan survive panel and window resizing. Document tabs restore their own view. **Fit / Home / View → Fit Canvas** explicitly fits the available canvas.
- Standard, Drawing, Rigging, Animation and Delivery presets organize panels while preserving the project, editing mode, tool, frame and view. Up to 16 named layouts can be saved, restored and removed.
- Floating panels recover within the application viewport after size changes. Automatic constraints preserve preferred bounds; deliberate move/resize gestures update them. Window menu commands reveal hidden or collapsed panels.
- W1 preferences migrate to layout version 2. Project schema 20 and container 2 remain unchanged.

The layout uses three fixed tab groups. Floating panels remain within the application window; arbitrary split trees and detached OS-level panel windows are outside W2. The native minimum is 1040 × 700 logical pixels.

## Verification

- **389 Rust tests pass**; strict workspace/all-target Clippy and formatting checks pass.
- **561 native UI checks pass**, including **28 W2 checks**. They exercise actual splitter and tab-drag widgets, five presets, view preservation, preference round trips, per-document view restoration and unchanged source/history. Stacked dock hit regions are checked against visible boundaries.
- The signed application separately passes all **28 layout checks**. Its 14 native text/data sections and Mach-O build UUID match the tested release; signing changes the binary signature bytes.
- The synthetic layout matrix covers 800 × 600, 1280 × 800, 1440 × 900 and 1920 × 1080 at 1×/2× scaling. Seven native captures cover every preset, the supported compact window and offscreen floating recovery. Physical monitor hot-plug was not exercised.
- **131 browser checks** and **72,599 static documentation checks** pass. All **117 native UI screenshots** were recaptured with the final binary, preserving source/binary/image provenance. Screenshot overlays use measured native dock geometry. The manual contains 645 authored option rows; lexical control coverage remains separately classified.
- All 73 native learning downloads load, validate and evaluate. All **106 existing project hashes** and **52 engine/project-I/O source fingerprints** remain unchanged. The archived `website/` checkout remains clean.
- All **691 bundled academy files** match the local website. The offline 0.33 ZIP was read back and compared. The app passes strict code-signature verification.

Evidence: [combined results](../../output/w2-checks.json), [native checks](../../output/w2-native-checks.json), [native captures](../../output/w2-layout/captures.json), [manual callout review](../../output/w2-layout/manual-callouts.png), [static validation](../../output/w2-docs-check.json), [browser checks](../../output/w2-browser-check.json), [package verification](../../output/w2-build-verification.json), [preservation](../../output/w2-preservation.json). Native audit outputs are retained under `output/w2-layout/native-audit/`.

The [layout contract](../ui/stable-layout.md) describes the implementation boundaries. The [offline learning archive](../../output/Rig-Lab-Learn-0.33.0.zip) accompanies the app. The previous 0.32 archive is retained as historical evidence.
