# Persistent workspace specification

Status: implementation contract for the first workspace slice; per-tool parity remains gated in the [checklist](checklist.md). Evidence: current manual sections 3, 9.02, 9.06, 10.08, 13 and 16, indexed in [sources](moho-sources.md). Original outline icons and the existing dark/teal theme are retained.

## Workspace

One editing surface replaces the Draw/Rig/Animate/Scene/Deliver page strip. The application menu and document tabs remain at the top. A compact contextual options row changes with the active tool. A grouped icon palette occupies the left; Style/properties and Layers share the right dock; Timeline occupies the bottom. Tools do not require opening their old feature pages.

The Window menu exposes Tools, Layers, Style, Timeline, Actions, Library, Audio, Effects, Camera, Tracking, Deformation, Characters and Delivery. Each core panel supports docked, floating and hidden placement; advanced panels are floating by default. Panel context menus expose the same placement commands. Resize/collapse and restore-default-layout affect preferences only. Tool activation, selection, opening/closing a panel and layout changes never author keys or dirty the project.

## State and architecture

- The workspace manager owns document/tab context and layout preferences.
- A panel manager renders one instance of each panel, docked or floating, with persisted placement and floating bounds.
- The tool registry defines identity, group, original icon, shortcut, supported context, disabled reason and existing interaction adapter.
- The command registry defines menu grouping, enabled/checked state, shortcut and a single invocation path. Menus and shortcuts use it.
- Existing drawing, point, transform, skeleton, layer and timeline controllers remain responsible for gestures and engine commands. No engine operations are copied into panel renderers.
- Existing history remains the sole authored-state transaction manager. Finish/cancel active gestures before tool switches. Temporary rig-test poses are cleared on leaving their tool.
- Selection remains scoped to points, bones, layers or keys. Keyboard handling gives text input, dialogs and the focused editing surface priority.

## Options and properties

Show only active-tool options above the canvas. Drawing options include the relevant shape/freehand mode, fill/stroke and width; point options include handles/snap; bone options include bone selection and the active operation. Extra settings belong in popovers or the Style/properties panel. Tooltips hold explanations and modifiers; persistent tutorials and engineering status do not occupy canvas space.

Properties follow the active selection/tool. Bone operations show bone properties; drawing shows paints; layer operations show transforms; selected text exposes text properties. Scene/effects/media tools remain available in named auxiliary panels until their own interaction refactoring is verified. This preserves features without presenting every system simultaneously.

## Compatibility gates

The engine stores frame-zero animation keys independently of setup state. Do not silently reinterpret them as setup or shift serialized timing during shell work. A complete Moho frame-0 adapter is a separate workflow migration and stays pending until timeline, actions, exposures, audio, tracking and export all agree.

Moho vector layers can contain multiple shapes with independently selected points. The current document represents a shape as a path node and a container as a group. A group labelled Vector is not complete vector-layer parity. Existing point handles and topology operations are preserved; multi-point marquee/lasso, transform-box parity and animated point manipulation require their own controller work.

The current skeleton is global or owned by registered characters, rather than every group being a true Moho bone layer. Do not manufacture empty 'Bone layers' that fail to own bones. Pin bones, influence radii and automatic-binding semantics require engine work before claiming their equivalent tools.

The current scene camera supports pan/zoom/roll/distance and root-plane tilt; it does not supply Moho's complete orbit/track model. Auxiliary controls keep their accurate names.

## Validation

Check menu/tool dispatch, disabled tools, text-input guards, layout changes without document/history changes, persisted placement, native pointer gestures and all existing engine/native audits. Capture drawing, rigging, animation, auxiliary windows and a compact layout. Tutorial parity requires complete manual journeys; synthetic button checks alone do not establish it.
