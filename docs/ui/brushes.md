# Vector brush · D1

> Navigation in 0.31.0: earlier workspace/page names in this guide map to tools and named windows in the Window menu. See the [persistent workspace guide](persistent-workspace.md). Earlier captures show the interface at their recorded milestone.

Rig Lab **0.20.0** adds a round, pressure-sensitive vector-ink tool. Open **Draw → Drawing → Draw**, then choose **Vector brush** from the drawing-tool menu. [D2 raster painting](raster-painting.md) adds a separate pixel brush/eraser. Textured vector brushes and editable parametric width handles remain later drawing work in the [complete feature roadmap](../plan/feature-expansion.md).

## Draw ink

Drag to draw a stroke, or click for a round dot. Release finishes one undoable shape. Escape cancels the draft. The amber silhouette shows temporary ink width; it is absent from saved projects and exports. The committed shape uses Brush color, including its alpha.

| Control | Behavior |
| --- | --- |
| Round ink / Marker / Tapered | Apply starter settings for a round brush, a broader pressure response or tapered ends |
| Brush color | Sets the next stroke's solid RGBA paint |
| Diameter | Maximum brush diameter, in destination-layer pixels |
| Use tablet pressure | Uses reported tablet/touch pressure; unavailable samples use full pressure |
| Min pressure width | Lower width ratio at zero pressure, before optional end taper |
| Response | Power curve applied to pressure: 1 is linear; larger values require more pressure for a broad stroke |
| Start/End taper | Independently narrow the ends over the chosen fraction of stroke length; also work with a mouse |
| Smoothing | Blends interior positions toward neighboring samples while keeping stroke endpoints |

The input-status summary sits above the brush presets. Scroll within the inspector to reach additional settings and expand **Response & taper** for advanced controls. Mouse input does not provide tablet pressure. With pressure unavailable, the interface says that the mouse uses full width; choose Tapered or edit the taper settings for explicit variable ends. Disabling Use tablet pressure gives uniform pressure while retaining taper behavior. These are distinct input/profile choices, not simulated hardware pressure.

Settings, color, pressure policy, destination and its transform are captured at gesture start. Changes to editor defaults do not rewrite a pending stroke. A missing, locked or transformed destination rejects finishing and keeps the draft available. Pressure samples and draft settings follow their project tab in memory; they are not recovery/saved project data. A cancelled touch clears the draft without creating artwork.

A stroke accepts up to **1,024 samples**. Extra pointer motion is not recorded after that bound; the status reports the limit both during the draft and after committing. Release and start another stroke for longer ink. This is an explicit bounded first brush engine, not a production-scale stroke performance claim.

## What is saved

Ink expands to ordinary filled vector contours with round caps/joins. Consistent nonzero winding means overlapping pieces inside one stroke receive one fill-opacity application; separate strokes can blend with each other. Resulting artwork can use existing layer transforms, point editing, bone binding, animation, masks, project saves and exports. Stroke creation, undo and redo preserve the established geometry identities.

The file stores the expanded vector geometry. It does not retain an editable centerline/pressure profile. Changing Diameter affects the next stroke; use normal point/layer editing on committed artwork. Brush color is captured independently of a linked outline style. D1 used document schema **12**, container **2**, without a persisted brush object. D2 now saves schema **13** for separate raster layers; vector ink retains this expanded-geometry representation.

## macOS tablet input

A per-window AppKit local monitor observes tablet-point events and tablet-subtype mouse down/up/drag events, then returns the original event for normal dispatch. Ordinary mouse and trackpad-force events are not labeled pen pressure. Stale samples expire; native window ownership prevents pressure from another editor window being used here. The tool also accepts pressure-bearing touch events supplied by the UI integration.

The native monitor is software-tested and installed successfully on the current Mac. **Physical tablet/driver pressure and latency have not yet been accepted.** Waiting for tablet pressure means no usable recent sample has reached the tool; an adapter error is shown separately. This adapter does not use a global event monitor or record input from other applications.

Apple documents the valid pressure-bearing event types and the normalized pressure property in [NSEvent pressure](https://developer.apple.com/documentation/appkit/nsevent/pressure), and app-local observation in [NSEvent local monitors](https://developer.apple.com/documentation/appkit/nsevent/addlocalmonitorforevents%28matching%3Ahandler%3A%29). The pinned egui/winit source was inspected before adding the adapter; its existing macOS pointer path does not forward this tablet pressure to the editor.

## Practice

Open [Brush Studio](../../output/d1-brushes.riglab). It contains an original pressure ribbon, tapered sweep, translucent marker and three pressure dots. Choose Vector brush and draw alongside them. Existing study marks are already committed vector shapes; they do not retain editable brush settings.

[Verification and native views](../research/d1-brush-results.md) record actual tests and limits.

```sh
./target/release/rig-lab-editor --project output/d1-brushes.riglab --workspace draw --draw-tool brush
./target/release/rig-lab-editor --audit-brush --smoke-test /tmp/d1-native.png --recovery-dir /tmp/d1-recovery
```

Use new owned audit paths. The audit writes `d1-native.tabs.brush.json`, creates a separate `d1-native.brush.riglab` and adjacent small frame exports, and refuses to overwrite an existing practice fixture. Automated synthetic pressure checks do not substitute for physical tablet acceptance.
