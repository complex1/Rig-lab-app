# SVG rigging and animation engine

Build an editable vector animation engine with a desktop editor around it. SVG is an input and interchange format; the project document owns artwork, rigs, channels, actions, and assets. Rendering an imported SVG image and moving that image is only a cutout preview, not the required vector rigging engine.

These are proposed architecture decisions. Moho's internal data structures and evaluation algorithms are not assumed.

The main workspace implements M1 scene editing, M2 rigging, M3 animation/export, M4 character controls, M5 drawing/compositing, M6 audio/cues, bounded PSD import, tabs, artwork reuse, and video/batch jobs, M7 bounded deformation/procedural motion, M8A camera/multiplane depth, M8B video references/reviewed tracking, and M8C color/image output. The [color/output contract](color-formats.md), [video/tracking contract](video-tracking.md), [scene/camera contract](scene-camera.md), [procedural motion contract](procedural-motion.md), [production media contract](production-media.md), [drawing/compositing contract](drawing-compositing.md), [character-control contract](character-controls.md), [animation contract](animation.md), [rigging contract](rigging.md), [M6 results](../research/m6-results.md), and [project format](project-format.md) record current behavior. General driver graphs, raster meshes, full physics, and broader structures below remain proposals where they exceed these contracts.

The [UX2 transform contract](../ui/transforms.md) in 0.13.0 adds layer scale animation in schema 12 and reuses existing command/history/evaluation rules.

The 0.12.0 [UX1 design system](../ui/design-system.md) reorganizes native feature controls into docked task workspaces. It preserves this engine and document contract; workspace/layout preferences are UI state.

[D1 vector ink](../ui/brushes.md) expands pressure strokes to existing vector geometry. [D2 raster painting](raster-painting.md) adds source-pixel layers, sparse tile commands and schema-13 package/recovery data. Both use the shared evaluated display list; pending strokes stay outside authored state.

[D3 fill/topology](fill-topology.md) adds identity-preserving geometry commands, binding repair, explicit point-animation cleanup and transient vector/pixel fill previews. Results use the existing schema-13 geometry, paints and raster tiles.

## System boundaries

| Component | Owns | Must not own |
| --- | --- | --- |
| Document | Stable IDs, layer hierarchy, source paths, rigs, bindings, tracks, actions, asset references | GPU handles or transient selection |
| Editing service | Commands, validation, transactions, undo and redo | Widget state |
| Evaluation engine | A frame snapshot calculated from document and time | Changes to authored data |
| Renderer | Drawing evaluated paths, paints, images, groups, and clips | Keyframe or rig authoring logic |
| Editor | Tools, selection, viewport, panels, input focus | A second animation evaluator |
| Storage | Manifest versions, assets, migrations, atomic saves, recovery | Render caches as required source data |
| Export worker | Frame sampling, render requests, encoding, progress, cancellation | Interactive UI state |

Use ordinary typed collections with stable IDs first. Introduce an ECS or a general node editor only if measured needs justify it. Keep the engine runnable without opening a window.

## Document and evaluated state

The authored document contains:

- Project dimensions, rational frame rate, shot range, color policy, and format version.
- Ordered layers: groups, vector artwork, raster artwork, and rig containers initially; switches, audio, video, references, and drawing exposures later.
- Curve geometry with stable path, point, segment, and handle IDs; closed and open contours; shapes referencing geometry with their own fill rules, paints, strokes, and draw order.
- Rigs with stable bone IDs, parents, setup transforms, pose defaults, limits, targets, and binding ownership.
- Bindings with their mode, rest-space mapping, normalized weights, and influence exclusions.
- Typed animation channels keyed by an object ID and property ID rather than a panel label or array index.
- Actions and driver relationships as they enter the roadmap.

An evaluated frame contains resolved transforms, solved bones, deformed geometry, visibility, draw order, paints, clip operations, and bounds. It is disposable. Evaluation and scrubbing must not rewrite the setup pose or generate authored keys.

Keep shape definitions separate from curve geometry. Multiple shapes can reference the same points or oriented edge loops while retaining different fills, strokes, and stacking positions. Imported SVG paths can begin as independent geometry, but native drawing must have a route to shared points, hidden edges, and fills assembled from multiple curves. Key geometry once by persistent point ID even when several shapes reference it. This avoids making the SVG path container a permanent limit on the drawing engine.

Separate `SetupPose` from animation time. The UI can present a familiar setup or frame-zero affordance, but rest transforms are not an ordinary frame that interpolation can accidentally modify. The detailed reference audit decides the final frame-number presentation.

## SVG import

### Parsing and normalization

Read the source XML for authoring information such as IDs, labels, groups, metadata, and original bytes. Use usvg for supported SVG normalization and resolved rendering semantics, then convert into our mutable scene model. Its parser resolves paths, CSS, references, and other supported constructs, while unsupported constructs may be ignored. Therefore perform our own preflight and diagnostics before normalization. [usvg parser documentation](https://github.com/linebender/resvg/blob/main/crates/usvg/src/lib.rs).

Prove source-to-normalized-node mapping in M0. A normalizer may simplify groups or expand instances; original hierarchy and layer identity must not depend on every source group surviving unchanged. If a construct cannot be mapped reliably, report the limitation and retain the original asset rather than silently claiming editable fidelity.

Normalize geometric primitives into lines and cubic Bézier segments. Convert quadratics exactly and approximate arcs with a stated tolerance. Preserve contour closure, winding, compound paths, and fill rules. SVG defines both compound paths and distinct line, curve, and arc commands. [SVG path specification](https://www.w3.org/TR/SVG2/paths.html).

Treat SVG groups as candidate editor groups, using labels where available. SVG has no universal authoring-layer convention across applications. Retain source IDs separately from our stable object IDs, including provenance for expanded instances.

### Initial support contract

| SVG construct | First usable release behavior |
| --- | --- |
| Paths and basic shapes | Editable normalized paths |
| Groups and transforms | Editable hierarchy with preserved appearance |
| Solid fills and ordinary strokes | Editable paint and stroke properties |
| Linear and radial gradients | Editable basic gradients; record unsupported paint features |
| Simple clip paths | Preserve vector clipping in the declared subset |
| Group opacity | Composite the group as a unit rather than changing every child's alpha |
| Embedded PNG and JPEG | Imported raster assets, initially rigidly attached |
| Text | Native D4 text layers retain source and portable glyph caches; SVG text import still requires outlines. Missing font replacement is explicit. |
| Instances and symbols | Expand to independently editable objects with provenance |
| Alpha and luminance masks | M5; first release reports and offers static preservation or rejects affected import |
| Filters, patterns, markers, complex blend behavior | Per-feature support report; static preservation where feasible |
| Script and SVG animation | Not executed or imported as animation channels |
| External assets | Explicit local resolution and packaging; no automatic network fetching |

Offer a clear import outcome: editable within the supported subset, statically preserved with identified limitations, or rejected with a useful explanation. Never silently drop unsupported content. Keep original source bytes available for reimport and diagnosis.

resvg is useful for comparing the static imported appearance, but its own scope is static SVG. It does not supply editable scene ownership, bone animation, or arbitrary SVG animation playback. [resvg overview](https://github.com/linebender/resvg).

## Coordinates and transforms

Use document units equivalent to pixels, with positive X right and positive Y down. Use double precision for authoring and CPU geometry; convert to GPU representations at the rendering boundary. Keep screen pixels, device pixels, document space, layer space, and rig space explicit.

Implement viewport, `viewBox`, aspect ratio, and nested transform behavior as import semantics. These are separate from the editor's pan and zoom. [SVG coordinate specification](https://www.w3.org/TR/SVG2/coords.html).

Store affine matrices for imported artwork, including skew and reflection. Do not force every imported matrix into rotation and scale without preserving the remaining affine component. Define pivot and transform composition consistently for native edits.

For bound artwork, use one rig coordinate system. Let:

```text
p                 = authored point in artwork-local coordinates
C_layer(t)        = authored artwork-local to rig transform, excluding bone transforms
G_i_bind          = bone i setup transform in rig coordinates
G_i_pose(t)       = bone i solved transform in rig coordinates
D_i(t)            = G_i_pose(t) * inverse(G_i_bind)
q(t)              = C_layer(t) * p(t)
q_deformed(t)     = sum_i weight_i(p) * (D_i(t) * q(t))
p_world(t)        = rig_to_world(t) * q_deformed(t)
```

Weights are calculated in the setup configuration and remain attached to source geometry. Artwork transforms are applied before skinning; move the rig container to move the whole character. The imported group hierarchy contributes to `C_layer`, and the rig's world transform is applied once. This explicitly defines the interaction between animated artwork transforms and bones.

Unbound artwork uses its ordinary layer-to-world transform. Reject singular bind matrices. Test mirrored rigs, nested transforms, nonuniform scaling, and reparenting so that transforms cannot be applied twice.

## Bone solving and binding

Start with parented FK, analytic two-bone IK, joint-angle limits, an explicit bend direction, and reach clamping. Store rest length independently of current pose. Give zero-length control bones a separate controller role; do not send them through a limb solver.

M4 implements persistent connected chains, bend preferences, bounded stretch, and separate vector pin controllers. Target-parent switching and general constraint networks remain later work. Solvers report residuals and reject invalid configurations, with bounded iterations where iteration is needed.

Implement binding in this order:

1. **Rigid layer binding:** all geometry follows one bone. This validates transforms and gives a usable cutout workflow.
2. **Point binding:** selected points and their handles follow explicit influences.
3. **Weighted binding:** seed weights from distance to bone segments, restrict candidate bones to the binding's allowed set, normalize, and expose manual correction.
4. **Meshes and cages:** introduce a separate deformation stage for raster and vector artwork after the direct vector path is stable.

Automatic distance weights are a starting heuristic. Overlapping arms and torsos require influence exclusions and manual repair. Start with a maximum of four stored influences per point; preserve a way to change this representation later. A point with no valid influences remains unchanged in rig space and is highlighted for repair.

## Curve deformation and joint quality

Linear blend skinning supplies a baseline deformation, not a guarantee of good joints. Blending can collapse volume around a deep bend. Corrective shapes and editable weights are required for useful character animation.

Keep the authored Bézier topology independent of the render approximation. Merely deforming a cubic's four control points approximates a spatially varying deformation field. Establish a visual error tolerance and, where needed, subdivide the evaluated curve without changing authored point IDs.

Specify how influence weights interpolate along each curve segment, and evaluate that same field for added samples. Adaptive subdivision cannot improve deformation if it simply resamples an already distorted cubic without reevaluating the weights and transforms.

Treat anchors and tangent handles coherently. Test tangent continuity at shared anchors, closed contour seams, holes, sharp corners, and open strokes. Define whether stroke width stays in artwork units, scales with a transform, or is explicitly animated; variable-width deformation is a later extension.

For the first release, gradients follow the authored layer transform and are not individually warped by each bone. A later mesh-material path can deform paint coordinates with artwork. Record this as a fidelity boundary rather than implying that every paint effect follows geometry identically to Moho.

Meshes must retain source curves and their attachment coordinates. They cannot permanently replace the editable project with triangles. Perspective quad mapping and ordinary triangle interpolation also need distinct semantics.

## Animation evaluation

Evaluate a requested frame through one ordered pipeline:

| Step | Output |
| --- | --- |
| 1. Resolve document and time | Defaults, selected action context, exact sample time |
| 2. Sample authored tracks | Local bone controls, transforms, artwork properties, switches |
| 3. Evaluate control drivers | Acyclic control relationships affecting pose |
| 4. Solve skeleton | FK, IK, limits, targets, final rig-space transforms |
| 5. Evaluate corrective drivers | Artwork corrections from solved controls or angles |
| 6. Evaluate source geometry | Point animation and corrective offsets with stable topology |
| 7. Apply deformation | Binding, then any explicitly ordered cage or curve stages |
| 8. Resolve scene drawing | Visibility, ordering, paint, groups, clipping, camera |
| 9. Render or inspect | Shared frame used by viewport, hit testing, and export |

Separate control drivers from corrective geometry drivers. In the first driver implementation, corrective outputs cannot feed back into the bone controls whose solved angles they read. Validate dependencies and reject cycles rather than relying on repeated evaluation until results appear stable.

Define driver composition: scalar channels receive explicit replace or additive behavior; point corrections add deltas in a declared space. Multiple contributions must be ordered or combined by a documented rule. Smart Bone style controls require an action system and this dependency model, not a special angle slider patched into the renderer.

Store animation time and frame rate rationally. Integer frame keys are the first UI, while the evaluator accepts subframe samples for later audio synchronization and motion blur. Define angle unwrapping, step keys, linear keys, easing, curve handles, and cycle endpoints explicitly.

Use half-open shot and export ranges internally: `[start, end)`. A UI with an inclusive End field converts it to the internal exclusive end. At 24 fps, `[0, 120)` samples frames 0 through 119 and produces five seconds of output. Setup is separate and never an exported animation frame; user-visible animation numbering can use a documented offset.

Point morphs require matching topology and point IDs. Topology edits must either migrate affected keys and bindings with a defined mapping or require a deliberate destructive edit decision. Ordinary point movement must not invalidate tracks.

Future dynamics use fixed simulation steps, reproducible seeds, checkpoints, and optional baked channels. Random frame access must reconstruct the same state as sequential playback. Keep stateful simulation separate from the otherwise stateless evaluation path.

## Rendering and interaction

The renderer consumes a display list of evaluated paths, images, paint, and nested compositing operations. Preview and export use the same evaluator and primary renderer, with explicit quality settings.

Preserve fill rules and draw order. Isolate group opacity and masks at the correct compositing boundary. Use premultiplied alpha internally with an explicit initial sRGB policy, and test conversion to exported straight-alpha PNG. M8C adds explicit output conversion and tagged PNG/linear EXR around this 8-bit sRGB renderer; wide-gamut authoring and linear-light compositing remain future work.

Use a shared GPU device where supported by the selected renderer and UI integration. Keep drawing tools, bones, selection outlines, and handles in an overlay pass so they never appear in exported artwork.

Hit testing uses evaluated geometry and the inverse viewport transform, with a spatial bounds index for pruning. Respect visibility, locking, and supported clipping. Do not attempt selection against setup geometry while displaying a deformed pose.

Cache import normalization, immutable asset content, curve subdivision, and render resources by document revision and relevant inputs. Profile before moving bone solving or skinning to GPU compute. A GPU rasterizer alone does not make the whole editing pipeline responsive.

## Editing and storage

Every edit goes through a validated command. A pointer drag is a preview transaction that commits as one undo entry; Escape cancels it. Structural commands include the dependent tracks and bindings so deleting and undoing a bone restores a consistent project.

Use a versioned package containing a JSON manifest and deduplicated embedded assets. Store persistent IDs and relative package references. Keep caches optional and reproducible. Use atomic replacement for saves, preserve the last valid project, and provide autosave recovery independent of normal save completion.

Bound import size, nesting, decoded image memory, and package extraction paths. Validate nonfinite coordinates, missing references, cycles, and schema versions at the boundary. These checks protect both interactive editing and unattended export from malformed projects.

Schema migrations need small fixture projects and explicit upgrade rules. Do not serialize internal GPU objects or rely on Rust memory layouts as the on-disk format.

## Proposed code layout

Create this workspace only after M0 resolves the stack:

```text
crates/
  document/        authored scene, stable IDs, validation
  editing/         commands, transactions, history
  svg_import/      source metadata, normalization, diagnostics
  rigging/         bone solving, bindings, deformers
  animation/       tracks, actions, drivers, frame evaluation
  rendering/       display list and selected backend adapter
  project_io/      package storage, migration, recovery
  export/          frame jobs and encoding adapters
apps/
  editor/          native workspace and tools
  render_cli/      headless regression and export runner
fixtures/          original SVGs, rigs, projects, reference images
```

Dependencies flow from the applications toward the core. The document module must not depend on the editor or renderer. Share types through narrow public APIs, and keep module boundaries small enough to revise during the first working workflow.

These boundaries can begin as modules in fewer crates during the first prototype. Split crates when the dependency direction or build behavior benefits; the directory sketch is not a requirement to create ten mostly empty packages immediately.

## D4 text authoring

[Editable text](editable-text.md) uses Parley/Fontique/HarfRust for authoring-time Unicode layout and Skrifa for unhinted vector glyphs. The shared display list, picking and exports consume cached geometry. Schema 14 retains text metadata without local font binaries; missing fonts never reflow saved output automatically. Convert to outlines before point editing.

## F1 frame-by-frame authoring

[Exposure operations](frame-by-frame.md) validate sparse timing changes and independent cell copies on a candidate document, then commit one batch. Virtualized grid selection, the project-local clipboard and ghost placements remain editor state. Magnetic ghosts use distinct neighboring exposures; Shift & Trace transforms only the onion display list. Normal playback/export uses the unchanged frame evaluator. Schema 14/container 2 remain current.

## R1 textured deformation

[Raster meshes](raster-deformation.md) extend the existing mesh/animation evaluator to painted and imported images. Offset keys, bone skinning and radial pins produce one validated final mesh, shared by inverse picking, selection bounds and texture rasterization. Identity bypasses resampling; deformed preview and CPU/GPU/export consume the same bounded premultiplied bitmap. Schema 15 retains UVs and normalized bone weights without changing the package container.
