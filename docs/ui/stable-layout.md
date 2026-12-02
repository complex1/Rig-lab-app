# W2 workspace layout contract

W2 makes panel layout presentation state. Resizing, docking, tab selection and presets must not modify artwork, keys, history, frame, editing mode or pending drawings.

## Canvas view

The initial canvas fit establishes a scale for each open document. Resizing docks or the application preserves that scale, zoom multiplier and pan. Switching document tabs restores each document’s view. **Fit Canvas / Home** explicitly fits the current available canvas and recenters it. Layout reset and presets preserve the view.

## Dock groups

The tool palette stays on the left. W2 provides three fixed tab groups rather than an arbitrary split-tree editor. All other panels can join **Upper right**, **Lower right** or **Bottom** tab groups, float or hide. Select a tab to reveal its panel. Drag a tab to another group, a tab position or a labeled drop target. Right-click a tab or use its placement menu for an explicit destination. Escape cancels docking.

Only the selected panel in a group supplies its visible content. A fixed-height tab strip scrolls horizontally. Hiding the active panel reveals a surviving tab; hiding the final tab releases that dock’s space. Window menu entries reveal panels and recover hidden/collapsed content.

## Dimensions and recovery

Right width, upper-group height and bottom height have independent visible resize handles. Double-click a handle to restore that dimension. Containers fill their allocated space regardless of current tool content. Small viewports clamp the displayed dimensions while preserving the requested sizes for a larger viewport. The canvas retains a useful minimum area at supported window sizes. The native application minimum is 1040 × 700 logical pixels; automated layout checks also stress smaller 800 × 600 containers.

Floating bounds are constrained to the current application viewport after resizing or restoration. Automatic recovery must not overwrite larger preferred bounds. Actual user move/resize gestures update the saved bounds.

## Presets and custom layouts

Window → Workspace layouts includes **Standard**, **Drawing**, **Rigging**, **Animation** and **Delivery**. They organize panels without changing Setup/Animate, tool, frame or project. Save Current Layout records a named layout; saved layouts can be restored or removed. Restore Default Layout returns the default dock arrangement.

Workspace preferences migrate from W1 layout version1 to version2. Existing dimensions, placements and floating bounds are retained. Project schema20/container2 remains unchanged.

Verified in 0.33.0 / build 34: 389 Rust tests and 561 native UI checks pass, including 28 W2 checks. The signed app repeats all 28 layout checks. Native screenshots cover all five presets, a compact window and floating recovery. The synthetic matrix covers 800 × 600 through 1920 × 1080 at 1×/2× scaling; physical monitor hot-plug was not exercised. See the [W2 delivery record](../research/w2-results.md) and [machine-readable results](../../output/w2-checks.json).
