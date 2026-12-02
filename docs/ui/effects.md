# Layer effects

> Navigation in 0.31.0: earlier workspace/page names in this guide map to tools and named windows in the Window menu. See the [persistent workspace guide](persistent-workspace.md). Earlier captures show the interface at their recorded milestone.

E1 in **0.27.0** adds an ordered, editable stack of blur, drop shadow and color adjustments. Open [Light & shade](../../output/e1-light-and-shade.riglab), then choose **Draw → Effects**. The same panel is available in Animate and Scene. Properties also has a **Layer effects…** shortcut.

![Shadow controls in the packaged editor](../../output/e1-shadow.png)

## Add and organize a stack

1. Select a path, text, raster/image layer or group in Layers.
2. In Effects, click **+ Blur**, **+ Shadow** or **+ Color**. The new effect is selected.
3. Select its numbered row to inspect parameters; scroll the inspector when the window is short. **Up/Down** changes its position; **Remove** deletes it. These commands each have one Undo step. Scroll the inspector to reach remaining controls in a short window.
4. Toggle **Enabled** to bypass an effect without deleting its settings or animation. **Effect name** lets you enter a name and commit it with **Apply name**.

Filters run from top to bottom. A shadow followed by Color changes both the source and its shadow; putting Color first changes the source before making the shadow. Changes preserve the original paths, text and paint. Copying a layer creates independent effect identities and remaps its animation. Locked layers reject effect and curve changes. Structural stack changes are unavailable during a local action draft; owned effect parameters can be keyed there.

## Parameters and units

| Effect | Controls | Result |
| --- | --- | --- |
| Blur | Enabled; Blur radius **0–64 px** | Softens RGB and alpha together. Radius is the Gaussian standard deviation, approximated by three variance-matched box passes. Zero bypasses the pass. |
| Shadow | Enabled; radius **0–64 px**; offset X/Y **−1024–1024 px**; RGBA color; opacity **0–1** | Blurs source alpha, translates it, colors it and composites it behind the source. Zero opacity or transparent shadow color bypasses the effect. |
| Color | Enabled; exposure **−8–8 EV**; contrast **0–4×**; saturation **0–4×** | Exposure multiplies linear RGB by 2^EV. Contrast uses a linear 0.18 pivot. Saturation uses Rec.709 luminance. Alpha stays unchanged. Defaults 0 EV/1×/1× bypass the pass. |

Radius and offset use the layer's **local pixels**. Scaling or rotating the layer also scales or rotates its effects; camera zoom affects their displayed size. A group effect sees the combined rendered children. Its own drawing clip and mask apply first, its filters next, and its opacity/blend last. An ancestor clip still clips that final result. Selecting a filter halo uses rendered alpha and includes its extent in transform bounds.

## Animate a parameter

1. Switch to **Animate** and seek a frame.
2. Press the parameter's **Key** button to insert its current value. When the first key is later than the shot start, the editor also inserts an anchor using the setup default at the start.
3. Move to another frame, enable **Auto-key**, and change the value. With Auto-key off, only an existing key at the current frame can change.
4. Open **Keyframes** or **Curves** to find the effect's named channel group, select keys, retime them and adjust values/easing. Radius, opacity and other bounded values clamp when an easing curve overshoots. Enabled uses Step interpolation.

![Animated raster blur](../../output/e1-paint.png)

In the practice project, **Coral card → Drop shadow → Shadow offset** moves across frames 0, 12 and 23. **Blue paint → Gaussian blur → Blur radius** changes from 1 to 8 and back. Set Setup to change the defaults; keyed parameters in Animate continue to use their keyed values.

## Luminance masks

Select **Luminance reveal** in the practice scene. Under **Group compositing**, choose a direct child as the mask source, then choose **Alpha** or **Luminance · linear light**, with optional **Invert mask**. The source supplies the matte and is excluded from the group's visible artwork. The source can itself be a group, so several shapes can build one matte. Blend modes remain Normal, Multiply, Screen and Overlay.

![Luminance mask and source selection](../../output/e1-mask.png)

Alpha uses source transparency. Luminance multiplies source alpha by linear-light Rec.709 brightness: white reveals, black hides, and gray partially reveals. An sRGB gray of 0.5 reveals about 21%, rather than 50%; source color affects brightness. Inverting reverses coverage. Transparent matte areas remain transparent before inversion. Existing projects keep their Alpha behavior when migrated. Mask source/mode/inversion are setup properties; animate the matte's ordinary layer channels for a changing reveal.

## Preview quality and export

**Full** uses the displayed resolution. **Draft · half resolution** reduces offscreen resolution; **Bypass filters** temporarily skips blur/shadow/color while retaining masks and normal composition. A viewport badge shows the active choice. Quality belongs to the editor tab and never changes saved document content. **Every export uses Full**, including when Draft or Bypass is active.

![Compact effects workspace](../../output/e1-compact.png)

Limits are explicit: eight filters per layer, 256 per document, eight nested offscreen passes, 4096 pixels per surface side, 4,194,304 pixels per surface, 16,777,216 offscreen pixels per frame, and a conservative 256 MiB working-surface budget. A failing render reports the limit instead of silently reducing export quality or cropping the effect. Reduce layer bounds, radius/offset or stack complexity; Draft can help interactive review. Full export still needs to fit its own budget.

The shared effect pass processes floating-point, linear-light premultiplied color, then returns to the existing **8-bit sRGB renderer boundary**. PNG16/EXR export does not recover precision or highlights already lost at that boundary. Blur is an approximation; larger production workloads and physical interaction acceptance remain separate work. See the [evaluation contract](../architecture/effects.md) and [verification record](../research/e1-results.md).
