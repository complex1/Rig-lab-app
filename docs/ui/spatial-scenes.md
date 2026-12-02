# 3D scene controls

> Navigation in 0.31.0: earlier workspace/page names in this guide map to tools and named windows in the Window menu. See the [persistent workspace guide](persistent-workspace.md). Earlier captures show the interface at their recorded milestone.

SC1 in **0.30.0** adds **Scene → Camera → 3D scene**. Open [Depth Studio](../../output/sc1-depth-studio.riglab) to explore turning geometry, tilted vector artwork and animated focus.

![Depth Studio and the orientation widget](../../output/sc1-cube.png)

## Tilt artwork or geometry

1. Choose **3D scene → Transform**. Enable 3D scene when starting a 2D project. Camera/depth controls remain in the neighboring Camera / depth tab.
2. Select a layer and click **Use selected layer's plane**, or choose a root plane from the list. Groups and descendants share that root plane.
3. Click **Add X/Y rotation controls** for ordinary artwork. The initial pivot uses the selected plane's bounds. Geometry objects receive pose controls automatically.
4. Drag the orientation widget to tilt X/Y, or enter Rotation X/Y in degrees. **Setup** changes defaults. **Animate** uses current-frame values and Auto-key. A drag is one Undo; Esc cancels it.
5. **Key X/Y rotation at this frame** explicitly keys both angle channels. Edit them in the existing timeline/curve editor. Use the angle-path controls when a motion needs an unwrapped full turn.
6. Depth Z is the ordinary depth channel. Position / scale / pivot contains XY placement, geometry Z scale, static pivot and artwork sidedness. Z rotation and X/Y scale use the normal layer transform controls. Pivot/sidedness are setup settings.

![Tilted vector artwork](../../output/sc1-artwork.png)

Use an enclosing root group to keep a character's artwork/rig together on one plane. Root planes support X/Y tilt; nested 3D hierarchy/3D bone skinning are outside this release. Configured planes must remain at the root. Geometry objects have their own root group and remain root-owned.

**Camera view** shows perspective, clipping and focus. **World** keeps 2D artwork flat for drawing/rigging and shows geometry in an orthographic preview. Exports use the project's camera. The camera has pan, distance, zoom and roll; its viewing direction stays along positive Z.

## Create and review geometry

Choose **3D scene → Geometry → Add cube**. The cube receives a material, pose and depth entry as one Undo step. It appears in Layers and supports copying, deletion, visibility, group opacity and ordinary transform channels.

To import an OBJ:

1. Choose a longest-side **Import fit size** in scene units. Enable **Convert OBJ Y-up to canvas Y-down** when the source uses Y-up.
2. Click **Preview OBJ geometry** and choose a local geometry-only OBJ file.
3. Inspect the shaded thumbnail and vertex/triangle counts. Expand **Import details** for original bounds and conversion notes. Changing fit/axis settings rebuilds the review from its original byte snapshot.
4. Click **Insert reviewed geometry**, or **Discard review**. Preparing a file does not change the project; Insert is one Undo.
5. Select the imported object in Geometry to change its solid material color or show back faces. **Original source** exposes the retained original file and a byte-for-byte save-copy action.

![OBJ import review with a geometry thumbnail](../../output/sc1-review.png)

The original [Lantern OBJ](../../fixtures/media/sc1-lantern.obj) is supplied for practice. Geometry support is intentionally defined: triangles and convex planar quads, positive/negative indices and previously declared vertices. Object/group records merge into one object. Valid normals/UV references are reported; rendering uses calculated flat normals and a solid material. Material/texture libraries, freeform surfaces and larger polygons require conversion. Source files stay unchanged.

Limits are 2 MiB source text, 4096 vertices/8192 triangles per object, 16 geometry objects and 16,384 triangles per scene. This is an object transform/material workflow; editable mesh topology, UV painting, smooth/PBR materials and 3D lighting/shadows remain extensions. Group opacity fades a model's visible surface rather than creating a transparent glass material.

![Material controls and source feedback](../../output/sc1-geometry.png)

## Animate focus and clip the scene

Choose **Focus / clip**.

1. Enable **Depth of field**. Focus distance is measured from the camera in scene units.
2. Set **Aperture blur** in native-canvas pixels. Zero gives sharp output; increasing it softens surfaces away from the focus distance. The resulting blur is capped at 24 native pixels.
3. In Animate / Camera view, choose **Pick focus on visible surface** and click the intended surface. This creates an explicit normal focus key. Esc cancels picking.
4. Use Auto-key or **Key focus / aperture** to animate both parameters. Play Depth Studio to see the focus pull while its objects turn.
5. Expand **Near / far clipping** to adjust the visible camera-distance interval. Geometry and tilted artwork clip at those boundaries before projection. Cut surfaces are not capped.

![Focus controls](../../output/sc1-focus.png)

Depth of field uses a bounded post-process approximation. It can show artifacts at occlusion/transparent edges; it does not reproduce physical lens bokeh or hidden surfaces. Picking follows visible geometry before blur, so a soft halo does not become a new pick target.

The depth renderer resolves intersections per pixel. Layer-tree order breaks equal-depth ties. Keep depth sorting enabled. Place Multiply/Screen/Overlay and clips/masks inside an individual plane group; independent root planes use Normal blending. Geometry uses its material/opacity controls rather than layer masks/filters. Full effect quality is used in 3D; Draft/Bypass preview modes return when 3D is disabled.

## Save, reuse and deliver

Save/recovery retains vertices, triangles, material, poses, focus, key identities and original OBJ bytes. Project-tab changes retain the 3D tool section and import review without leaking them into another project. A pending import review remains session state until inserted.

Copying a geometry layer copies its pose, keys and source ownership with fresh identities. Delete and Undo restore the exact model/resources. Capture 2D artwork/complete rigs before assigning spatial poses; the artwork and character libraries report unsupported 3D dependencies explicitly. Full `.riglab` projects preserve complete scenes.

Both preview backends and exports share the same resolved depth image. The 3D prepass currently runs on the CPU at the document canvas resolution, up to **2048×2048**. Larger delivery dimensions resample that image. Budget messages identify excessive geometry, texture size or transparent overlap; group/flatten artwork or reduce the canvas/geometry when needed. At most four visible transparent/compositing layers can overlap a sample.

![Compact 3D controls](../../output/sc1-compact.png)

Read the [measured verification](../research/sc1-results.md) and [implementation contract](../architecture/spatial-scenes.md) for precise limits and acceptance boundaries. **M8D scripting** is next in the [feature program](../plan/feature-expansion.md).
