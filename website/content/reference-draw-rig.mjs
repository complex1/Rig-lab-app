// Verified against Rig Lab 0.13.0 UI and architecture contracts. User-facing data only.
export default [
  {
    "id": "workspace",
    "title": "Find your way around Rig Lab",
    "category": "Start here",
    "summary": "Learn where tools live, which mode changes artwork, and how to keep a project moving from drawing to delivery.",
    "workspace": "Top workspace bar",
    "mode": "Both",
    "status": "Available",
    "image": "workspace",
    "caption": "Top workspace bar: the current tool panel and canvas context in Rig Lab 0.13.0.",
    "shortcuts": [
      "Cmd+1…5",
      "F"
    ],
    "steps": [
      "Open a project or SVG through File → Open. A project tab identifies the document you are editing.",
      "Choose Draw, Rig, Animate, Scene, or Deliver for the task you are doing. Inspect the relevant tabs on the right.",
      "Check Setup/Animate, the current tool, Camera/World, frame, and Auto-key before making an edit.",
      "Use Help → Workflow or UI components & icons when you need an in-app reference."
    ],
    "properties": [
      {
        "name": "Draw",
        "value": "Drawing / Assets / Properties",
        "effect": "Create vector artwork, manage drawings/styles/effects, import artwork, or inspect the selected layer."
      },
      {
        "name": "Rig",
        "value": "Skeleton / Binding / Controls / Deform",
        "effect": "Build rest bones, bind vector shapes, edit weights, and configure deformation controls."
      },
      {
        "name": "Animate",
        "value": "Properties / Actions / Motion / Audio",
        "effect": "Create poses and property keys, place actions, and coordinate motion and sound."
      },
      {
        "name": "Scene",
        "value": "Camera / Tracking",
        "effect": "Frame the shot, organize depth planes, or review and bake tracked reference motion."
      },
      {
        "name": "Deliver",
        "value": "Output / Render queue",
        "effect": "Choose image output settings and export stills, sequences, or frozen jobs."
      }
    ],
    "sections": [
      {
        "title": "Workspaces and modes are different",
        "paragraphs": [
          "A workspace changes the tools around the canvas. Setup changes rest artwork, bone construction and bindings; Animate edits the shot at its current frame. Draw and Rig initially choose Setup, while Animate, Scene and Deliver initially choose Animate. You may override the mode explicitly.",
          "The left hierarchy, center canvas, right inspector and bottom timeline stay in stable regions. Feature forms scroll within the inspector. Project tabs have independent documents and histories; workspace tabs only organize the current document."
        ]
      },
      {
        "title": "Keep the canvas readable",
        "paragraphs": [
          "The header identifies the current tool and view. Fit returns to a useful framing. Tool hints and disabled controls explain prerequisites. Layout sizes and the last workspace are remembered separately from the project; View → Reset workspace layout restores standard sizes."
        ]
      }
    ],
    "pitfalls": [
      {
        "problem": "A tool seems missing",
        "solution": "Choose its workspace and inspector tab; long forms scroll. Search this reference by the task or property name."
      },
      {
        "problem": "A drag makes a key unexpectedly",
        "solution": "Check Animate mode and Auto-key beside transport. Switch to Setup only when you intend to edit the rest artwork."
      }
    ],
    "limits": [
      "This is the macOS development preview. Windows/Linux packaging and full physical/accessibility acceptance are still future work."
    ],
    "related": [
      "layers",
      "select",
      "skeleton",
      "timeline",
      "projects",
      "shortcuts"
    ]
  },
  {
    "id": "layers",
    "title": "Layers, groups, visibility and locks",
    "category": "Start here",
    "summary": "Use the hierarchy to select precisely, organize a character, and control which artwork can be seen or edited.",
    "workspace": "Left Layers panel; Draw → Properties",
    "mode": "Both",
    "status": "Available",
    "image": "layers",
    "caption": "Left Layers panel; Draw → Properties: the current tool panel and canvas context in Rig Lab 0.13.0.",
    "shortcuts": [],
    "steps": [
      "Choose Layers on the left. Expand a group using its disclosure control.",
      "Type part of a name in Filter layers to reveal matching objects and their ancestors.",
      "Select one row to inspect that layer. Use eye/lock icons for visibility and edit protection.",
      "In Setup, use the plus, duplicate, up/down and delete actions, or the row context menu for a linked copy. Rename and reparent through Properties."
    ],
    "properties": [
      {
        "name": "Disclosure",
        "value": "Expanded/collapsed group",
        "effect": "Changes the tree display without changing artwork. Selection reveals its ancestor path."
      },
      {
        "name": "Filter layers",
        "value": "Name text",
        "effect": "Filters the hierarchy; it does not hide artwork in the rendered scene."
      },
      {
        "name": "Eye / Visible",
        "value": "Boolean",
        "effect": "Hides a layer and descendants. In Animate, supported visibility changes are ordinary Step keys."
      },
      {
        "name": "Lock / Locked",
        "value": "Boolean",
        "effect": "Blocks edits on the layer and descendants. An inherited lock must be removed on the ancestor."
      },
      {
        "name": "Duplicate / linked copy",
        "value": "Independent or shared geometry",
        "effect": "Duplicate creates fresh vector geometry. A linked copy shares geometry while retaining separate placement, paints and binding."
      },
      {
        "name": "Transform and parent",
        "value": "Setup parent group selector",
        "effect": "Moves the selected layer into a different group while preserving its rest world placement."
      },
      {
        "name": "Opacity",
        "value": "Group value 0–1",
        "effect": "Changes the composited group opacity; in Animate it follows ordinary keying rules."
      }
    ],
    "sections": [
      {
        "title": "Build a useful hierarchy",
        "paragraphs": [
          "Keep parts you want to transform together under a named group, such as Head or Left arm. A vector path holds editable geometry; an image remains raster artwork. A group can own opacity and compositing effects. Layer order determines overlap when depth sorting is not in control.",
          "Reparenting changes future transform inheritance even though current rest placement is preserved. Do it in Setup, then test existing animation. Deleting a layer removes dependent resources or controls where required; Undo restores the preceding state and stable identities."
        ]
      },
      {
        "title": "Understand shared geometry",
        "paragraphs": [
          "Editing a linked shape’s points also changes the shared source geometry. Bindings and point weights remain specific to the shape. Use an independent duplicate when you need different outlines. There is one selected layer at a time; timeline multi-key selection is a separate concept."
        ]
      }
    ],
    "pitfalls": [
      {
        "problem": "The selected layer cannot be changed",
        "solution": "Inspect its lock and the locks of its parent groups. A locked alias can also protect shared vector geometry."
      },
      {
        "problem": "The canvas cannot pick a shape",
        "solution": "It may be hidden, fully masked out, behind other content, or outside a reference interval. Select it directly in Layers."
      }
    ],
    "limits": [
      "Layer multi-selection, alignment/distribution, and independent copied skeleton instances are not implemented."
    ],
    "related": [
      "select",
      "move",
      "compositing",
      "svg-import",
      "projects"
    ]
  },
  {
    "id": "select",
    "title": "Select artwork and inspect it",
    "category": "Draw",
    "summary": "Select a shape, image or group without moving its points or adding animation keys.",
    "workspace": "Tool rail → Select; Properties",
    "mode": "Both",
    "status": "Available",
    "image": "select",
    "caption": "Tool rail → Select; Properties: the current tool panel and canvas context in Rig Lab 0.13.0.",
    "shortcuts": [
      "V"
    ],
    "steps": [
      "Press V or choose Select in the rail.",
      "Click visible artwork on the canvas, or choose an exact layer row. Use the hierarchy for groups and occluded objects.",
      "Read the selected layer name and bounds, then choose a transform tool, Points, or a context-specific inspector.",
      "Click a timeline channel when you want its animated value; layer and bone selection are retained separately."
    ],
    "properties": [
      {
        "name": "Selected layer",
        "value": "One layer or group",
        "effect": "Drives the layer inspector and context-aware actions. Selection itself creates no keys."
      },
      {
        "name": "Bounds",
        "value": "Outline around selected artwork",
        "effect": "Shows the selected vector, image or group; projected camera views use the same evaluated scene."
      },
      {
        "name": "Layers / Skeleton",
        "value": "Hierarchy context",
        "effect": "Layers prioritizes artwork properties; Skeleton prioritizes bone properties."
      },
      {
        "name": "Camera / World",
        "value": "Viewport choice",
        "effect": "Camera displays the composed shot. World makes direct rig and deformation manipulation available."
      },
      {
        "name": "Locked selection",
        "value": "Muted or disabled editing guidance",
        "effect": "You may inspect locked content, but its authored data remains protected."
      }
    ],
    "sections": [
      {
        "title": "Separate choosing from editing",
        "paragraphs": [
          "Select is deliberately different from Points (A) and Move (G). Clicking a vector is not a point-edit operation. This separation helps you inspect and navigate a busy character without accidentally changing its rest shape or adding a key.",
          "The hierarchy follows a newly selected object by revealing its ancestors and scrolling it into view. This is especially useful when a small facial feature or nested sleeve has many sibling layers. Names truncated in narrow panels have full hover labels."
        ]
      },
      {
        "title": "Picking follows what is rendered",
        "paragraphs": [
          "Invisible ancestors, zero-opacity groups, compound holes, clipping and alpha masks affect picking. A mask source is not picked through the normal visible-content pass; choose it in Layers. Camera picking follows projected planes, not an unprojected approximation.",
          "When bone overlays are enabled, bone selection and tip posing take their own context. Use the Skeleton list to choose a bone unambiguously and Layers to return to artwork properties."
        ]
      }
    ],
    "pitfalls": [
      {
        "problem": "I selected artwork but cannot move points",
        "solution": "Press A and enter Setup. V only selects in the UX2 workflow."
      },
      {
        "problem": "The wrong object is selected on a busy canvas",
        "solution": "Choose the named object in Layers. Expand its parent groups or filter by name."
      }
    ],
    "limits": [
      "Only one artwork layer/group is selected at a time. Rectangle selection of multiple layers is future work."
    ],
    "related": [
      "layers",
      "move",
      "points",
      "camera",
      "fk-ik"
    ]
  },
  {
    "id": "move",
    "title": "Move layers and groups",
    "category": "Draw",
    "summary": "Translate artwork precisely in parent, local-gizmo or world coordinates.",
    "workspace": "Tool rail / selected-layer Properties",
    "mode": "Both",
    "status": "Available",
    "image": "move",
    "caption": "Tool rail / selected-layer Properties: the current tool panel and canvas context in Rig Lab 0.13.0.",
    "shortcuts": [
      "G",
      "Shift",
      "Control",
      "Escape"
    ],
    "steps": [
      "Select artwork or a group, then press G.",
      "Check Setup/Animate and the coordinate label beside position.",
      "Drag the artwork or an X/Y arrow. Hold Shift for one-axis movement; enable Snap or hold Control for snapping.",
      "Type exact X/Y values when placement must be precise. Release to commit or Escape to cancel."
    ],
    "properties": [
      {
        "name": "Axes",
        "value": "Local / World",
        "effect": "Changes gizmo directions and position-field coordinate display. Local drags follow the selected artwork; World uses document axes."
      },
      {
        "name": "Pivot",
        "value": "Center / Origin / custom marker",
        "effect": "Sets the point held fixed during rotation/scaling. Drag the amber marker for a custom pivot; placement is UI-only."
      },
      {
        "name": "Position",
        "value": "X / Y in parent px or world px",
        "effect": "Specifies the layer origin in the named coordinate space. Do not confuse this with the pivot location."
      },
      {
        "name": "Rotation",
        "value": "Degrees",
        "effect": "Setup uses parent-space orientation; Animate uses an unwrapped offset from the rest transform."
      },
      {
        "name": "Scale",
        "value": "Positive X / Y percentages",
        "effect": "Setup shows local-axis scale; Animate shows multipliers relative to rest, where 100% is unchanged."
      },
      {
        "name": "Uniform scale",
        "value": "On / off; Shift temporarily constrains",
        "effect": "Keeps the two scale factors proportional."
      },
      {
        "name": "Snap and Grid",
        "value": "Toggle; 0.1–1000 px grid",
        "effect": "Snaps drag movement deltas. Rotation snaps by 15° and scale factors by 10% increments."
      },
      {
        "name": "Key transforms here",
        "value": "Explicit position / rotation / scale keys",
        "effect": "Inserts the three current transform channels even with Auto-key off."
      }
    ],
    "sections": [
      {
        "title": "How the transform is interpreted",
        "paragraphs": [
          "Move compensates for the evaluated parent transform. In Camera view it first unprojects the selected plane, so the pointer and artwork stay aligned through camera pan, roll, zoom and hierarchy transforms.",
          "Local movement snapping measures deltas along the artwork axes. World position fields instead describe document-space origin coordinates. Numeric fields keep precise values rather than forcing them onto the drag grid."
        ]
      },
      {
        "title": "Setup and animation behavior",
        "paragraphs": [
          "Setup edits the rest matrix while retaining the original geometry. Animate leaves that matrix intact and writes ordinary property keys. Auto-key creates keys only for changed properties; otherwise insert transform keys at this frame first. Existing outgoing interpolation is retained when a transform updates a key.",
          "A drag or completed numeric edit is one undo transaction. Returning to the starting transform cancels keys created by that gesture. Selection and pivot placement do not author keys. Locked or driven layers explain why editing is unavailable."
        ]
      }
    ],
    "pitfalls": [
      {
        "problem": "Nothing changes with Auto-key off",
        "solution": "Use Key transforms here before editing this frame, or enable Auto-key. A pivot operation can need both position and rotation/scale keys."
      },
      {
        "problem": "A rigged part cannot be transformed in Animate",
        "solution": "Use Setup for bone-bound artwork/group transforms, or pose the skeleton. Active action/procedural drivers need their own controls."
      }
    ],
    "limits": [
      "Single-layer/group transforms only. Animated mirroring and shear are not supported; positive animation scale is 0.001–1000 per axis."
    ],
    "related": [
      "select",
      "rotate",
      "scale",
      "layers",
      "keyframes"
    ]
  },
  {
    "id": "rotate",
    "title": "Rotate around a chosen pivot",
    "category": "Draw",
    "summary": "Turn a layer with an on-canvas rotation handle or a precise angle field.",
    "workspace": "Tool rail / selected-layer Properties",
    "mode": "Both",
    "status": "Available",
    "image": "rotate",
    "caption": "Tool rail / selected-layer Properties: the current tool panel and canvas context in Rig Lab 0.13.0.",
    "shortcuts": [
      "R",
      "Shift",
      "Escape"
    ],
    "steps": [
      "Select the layer or group and press R.",
      "Choose Center, Origin, or drag the amber pivot to a custom position.",
      "Drag the rotation handle or around the pivot. Hold Shift for 15° increments.",
      "Use the degree field for a precise angle; in Animate, use an unwrapped angle when you want deliberate full turns."
    ],
    "properties": [
      {
        "name": "Axes",
        "value": "Local / World",
        "effect": "Changes gizmo directions and position-field coordinate display. Local drags follow the selected artwork; World uses document axes."
      },
      {
        "name": "Pivot",
        "value": "Center / Origin / custom marker",
        "effect": "Sets the point held fixed during rotation/scaling. Drag the amber marker for a custom pivot; placement is UI-only."
      },
      {
        "name": "Position",
        "value": "X / Y in parent px or world px",
        "effect": "Specifies the layer origin in the named coordinate space. Do not confuse this with the pivot location."
      },
      {
        "name": "Rotation",
        "value": "Degrees",
        "effect": "Setup uses parent-space orientation; Animate uses an unwrapped offset from the rest transform."
      },
      {
        "name": "Scale",
        "value": "Positive X / Y percentages",
        "effect": "Setup shows local-axis scale; Animate shows multipliers relative to rest, where 100% is unchanged."
      },
      {
        "name": "Uniform scale",
        "value": "On / off; Shift temporarily constrains",
        "effect": "Keeps the two scale factors proportional."
      },
      {
        "name": "Snap and Grid",
        "value": "Toggle; 0.1–1000 px grid",
        "effect": "Snaps drag movement deltas. Rotation snaps by 15° and scale factors by 10% increments."
      },
      {
        "name": "Key transforms here",
        "value": "Explicit position / rotation / scale keys",
        "effect": "Inserts the three current transform channels even with Auto-key off."
      }
    ],
    "sections": [
      {
        "title": "How the transform is interpreted",
        "paragraphs": [
          "Rotation compensates translation so the chosen pivot remains fixed at the edited frame. In Animate this may change both rotation and position channels; Auto-key off requires a key for every channel that must change.",
          "The saved result is ordinary rotation and position data, not a permanently authored pivot. Changing selection resets the custom pivot. Local rotation can preserve a rest matrix with imported reflection or shear; certain world rotations would introduce animated shear and are rejected with guidance."
        ]
      },
      {
        "title": "Setup and animation behavior",
        "paragraphs": [
          "Setup edits the rest matrix while retaining the original geometry. Animate leaves that matrix intact and writes ordinary property keys. Auto-key creates keys only for changed properties; otherwise insert transform keys at this frame first. Existing outgoing interpolation is retained when a transform updates a key.",
          "A drag or completed numeric edit is one undo transaction. Returning to the starting transform cancels keys created by that gesture. Selection and pivot placement do not author keys. Locked or driven layers explain why editing is unavailable."
        ]
      }
    ],
    "pitfalls": [
      {
        "problem": "Nothing changes with Auto-key off",
        "solution": "Use Key transforms here before editing this frame, or enable Auto-key. A pivot operation can need both position and rotation/scale keys."
      },
      {
        "problem": "A rigged part cannot be transformed in Animate",
        "solution": "Use Setup for bone-bound artwork/group transforms, or pose the skeleton. Active action/procedural drivers need their own controls."
      }
    ],
    "limits": [
      "Single-layer/group transforms only. Animated mirroring and shear are not supported; positive animation scale is 0.001–1000 per axis."
    ],
    "related": [
      "move",
      "scale",
      "turning",
      "keyframes",
      "curves"
    ]
  },
  {
    "id": "scale",
    "title": "Scale artwork and animation",
    "category": "Draw",
    "summary": "Resize vectors, images or groups with corner handles and local-axis percentages.",
    "workspace": "Tool rail / selected-layer Properties",
    "mode": "Both",
    "status": "Available",
    "image": "scale",
    "caption": "Tool rail / selected-layer Properties: the current tool panel and canvas context in Rig Lab 0.13.0.",
    "shortcuts": [
      "S",
      "Shift",
      "Control",
      "Escape"
    ],
    "steps": [
      "Select artwork or a group and press S without Command.",
      "Choose the pivot and Local/World axes. Leave Uniform scale on for proportional resizing.",
      "Drag a corner. Clear Uniform scale for independent factors, or hold Shift to keep proportions temporarily.",
      "Type X/Y percentages for exact sizes. Check the result in Animate, then undo/cancel if the pose changes unexpectedly."
    ],
    "properties": [
      {
        "name": "Axes",
        "value": "Local / World",
        "effect": "Changes gizmo directions and position-field coordinate display. Local drags follow the selected artwork; World uses document axes."
      },
      {
        "name": "Pivot",
        "value": "Center / Origin / custom marker",
        "effect": "Sets the point held fixed during rotation/scaling. Drag the amber marker for a custom pivot; placement is UI-only."
      },
      {
        "name": "Position",
        "value": "X / Y in parent px or world px",
        "effect": "Specifies the layer origin in the named coordinate space. Do not confuse this with the pivot location."
      },
      {
        "name": "Rotation",
        "value": "Degrees",
        "effect": "Setup uses parent-space orientation; Animate uses an unwrapped offset from the rest transform."
      },
      {
        "name": "Scale",
        "value": "Positive X / Y percentages",
        "effect": "Setup shows local-axis scale; Animate shows multipliers relative to rest, where 100% is unchanged."
      },
      {
        "name": "Uniform scale",
        "value": "On / off; Shift temporarily constrains",
        "effect": "Keeps the two scale factors proportional."
      },
      {
        "name": "Snap and Grid",
        "value": "Toggle; 0.1–1000 px grid",
        "effect": "Snaps drag movement deltas. Rotation snaps by 15° and scale factors by 10% increments."
      },
      {
        "name": "Key transforms here",
        "value": "Explicit position / rotation / scale keys",
        "effect": "Inserts the three current transform channels even with Auto-key off."
      }
    ],
    "sections": [
      {
        "title": "How the transform is interpreted",
        "paragraphs": [
          "Animate scale is a positive multiplier after animated rotation: 100% preserves the rest size. Setup changes the underlying rest matrix instead. Imported mirrored artwork keeps its reflected rest axes. Crossing a pivot does not create a flip.",
          "The active pivot is kept fixed by compensating position, so scaling may key position as well as scale. Very small imported rest scales are shown without being automatically clamped merely by inspection. Choose Uniform scale when world-axis nonuniform scaling would require unsupported animated shear."
        ]
      },
      {
        "title": "Setup and animation behavior",
        "paragraphs": [
          "Setup edits the rest matrix while retaining the original geometry. Animate leaves that matrix intact and writes ordinary property keys. Auto-key creates keys only for changed properties; otherwise insert transform keys at this frame first. Existing outgoing interpolation is retained when a transform updates a key.",
          "A drag or completed numeric edit is one undo transaction. Returning to the starting transform cancels keys created by that gesture. Selection and pivot placement do not author keys. Locked or driven layers explain why editing is unavailable."
        ]
      }
    ],
    "pitfalls": [
      {
        "problem": "Nothing changes with Auto-key off",
        "solution": "Use Key transforms here before editing this frame, or enable Auto-key. A pivot operation can need both position and rotation/scale keys."
      },
      {
        "problem": "A rigged part cannot be transformed in Animate",
        "solution": "Use Setup for bone-bound artwork/group transforms, or pose the skeleton. Active action/procedural drivers need their own controls."
      }
    ],
    "limits": [
      "Single-layer/group transforms only. Animated mirroring and shear are not supported; positive animation scale is 0.001–1000 per axis."
    ],
    "related": [
      "move",
      "rotate",
      "layers",
      "keyframes",
      "perspective"
    ]
  },
  {
    "id": "points",
    "title": "Edit vector anchors and handles",
    "category": "Draw",
    "summary": "Refine a vector outline in Setup while keeping stable anchor and handle identities.",
    "workspace": "Tool rail → Points; Draw → Properties",
    "mode": "Setup",
    "status": "Available",
    "image": "points",
    "caption": "Tool rail → Points; Draw → Properties: the current tool panel and canvas context in Rig Lab 0.13.0.",
    "shortcuts": [
      "A",
      "Alt",
      "Escape",
      "Cmd+Z"
    ],
    "steps": [
      "Select a vector shape in Layers. Enter Setup, then press A.",
      "Drag an anchor square to change the contour; its adjacent handles normally move with it.",
      "Drag a circular handle to refine a curve. Hold Alt when you need an independent-point move.",
      "Use Escape to cancel the active edit, or Cmd+Z after release. Test the rig after changing rest artwork."
    ],
    "properties": [
      {
        "name": "Anchor squares",
        "value": "Persistent contour positions",
        "effect": "Move the outline’s structural points. Adjacent handles follow unless the independent-point behavior is requested."
      },
      {
        "name": "Handle circles",
        "value": "Cubic-curve controls",
        "effect": "Change curve direction and shape without selecting another layer."
      },
      {
        "name": "Alt",
        "value": "Independent-point modifier",
        "effect": "Lets a point move without the normal adjacent-handle follow behavior and exposes point IDs on the canvas."
      },
      {
        "name": "Setup",
        "value": "Required editing mode",
        "effect": "Changes rest geometry rather than adding a point-animation key."
      },
      {
        "name": "Linked geometry",
        "value": "Shared source curve",
        "effect": "Point changes affect every shape referencing this geometry; bindings and evaluated corrective deltas remain shape-specific."
      }
    ],
    "sections": [
      {
        "title": "Shape editing versus deformation",
        "paragraphs": [
          "Points edits the authored curve. It is different from weight painting, corrective sculpting and cage animation, which change how a shape is evaluated. Use Points for a silhouette that should be different in every pose; use a corrective when only a bent joint needs repair.",
          "Dragging is coalesced into a single undo transaction. Geometry identities remain stable, so existing point-offset channels, weights and correction references continue addressing the same points. Escape restores the start of the active edit."
        ]
      },
      {
        "title": "Choose the correct object and view",
        "paragraphs": [
          "A selected group or image has no editable vector anchors. Expand the group and choose a path first. Use World view for direct geometry/rig editing when a project has an active camera; Camera view is the composed shot.",
          "Point positions are converted through the shape’s layer world transform before being stored locally. This matters for artwork imported with nested, reflected or nonuniform transforms. Start with modest edits and inspect both the rest silhouette and animated bends."
        ]
      }
    ],
    "pitfalls": [
      {
        "problem": "V does not expose movable anchors",
        "solution": "Choose the Points rail tool or press A in Setup. Select is intentionally a separate tool."
      },
      {
        "problem": "A copy changed at the same time",
        "solution": "It is probably a linked geometry copy. Make an independent duplicate when you need a different source outline."
      }
    ],
    "limits": [
      "Existing-path topology editing, shared-edge fill construction, point insertion/removal and a full Bezier authoring toolbox are future work."
    ],
    "related": [
      "select",
      "pencil",
      "pen",
      "weights",
      "correctives"
    ]
  },
  {
    "id": "pencil",
    "title": "Pencil: freehand vector paths",
    "category": "Draw",
    "summary": "Turn a pointer drag into an editable vector path, with optional smoothing and closure.",
    "workspace": "Draw → Drawing → Draw",
    "mode": "Both",
    "status": "Available",
    "image": "drawing",
    "caption": "Draw → Drawing → Draw: the current tool panel and canvas context in Rig Lab 0.13.0.",
    "shortcuts": [
      "P",
      "Escape"
    ],
    "steps": [
      "Choose Draw → Drawing → Draw, then Pencil.",
      "Choose an unlocked destination group or create a drawing layer and cell. Set Fill, Stroke and Width.",
      "Drag on the canvas and release to finish. Use Close pencil / pen path for an explicitly closed contour.",
      "Choose Points (A) in Setup to refine anchors and handles after creation."
    ],
    "properties": [
      {
        "name": "Destination group",
        "value": "An unlocked group or the held drawing cell",
        "effect": "New artwork is inserted into this group. Its parent transform is accounted for; choosing a group exits the active drawing-layer target."
      },
      {
        "name": "Fill and color",
        "value": "Enabled/disabled; RGBA color",
        "effect": "Adds a solid interior. Alpha controls transparency. A linked style can supply the actual paints instead."
      },
      {
        "name": "Stroke and color",
        "value": "Enabled/disabled; RGBA color",
        "effect": "Draws a uniform outline around the new path. Disable it for a clean silhouette."
      },
      {
        "name": "Width",
        "value": "0.1–200 document units",
        "effect": "Sets the uniform stroke width before layer transforms. It is not a pressure or speed response."
      },
      {
        "name": "Linked style",
        "value": "Selected style or brush paints",
        "effect": "New shapes can share a reusable fill and outline. Use brush paints instead removes the style choice for subsequent drawings."
      },
      {
        "name": "Smooth pencil / pen curves",
        "value": "On / off",
        "effect": "Converts the recorded sequence into cubic curves using neighboring-point tangents."
      },
      {
        "name": "Close pencil / pen path",
        "value": "On / off",
        "effect": "Connects the last point to the first. This also closes the stroke, not just the fill interior."
      },
      {
        "name": "Draft points",
        "value": "Up to 4,096 input points",
        "effect": "A live input count. Pencil samples after approximately two document units of pointer travel."
      }
    ],
    "sections": [
      {
        "title": "What the tool creates",
        "paragraphs": [
          "Pencil records a path, not pixels. The committed result is ordinary vector geometry with persistent anchors and handles, so it can be renamed, grouped, rigged, saved and exported like imported SVG paths. It starts unbound: drawing over an arm does not automatically attach the new shape to its bones.",
          "Smoothing is a useful first pass for clothing contours and organic details, but it is not a guaranteed error-bounded fit to your gesture. Try a smaller number of deliberate curves for clean silhouettes. Extremely short gestures may not supply two points and therefore create no shape."
        ]
      },
      {
        "title": "Commit and continue",
        "paragraphs": [
          "New paths are authored artwork, not Auto-key property edits. In a held drawing cell, new marks belong to that cell and appear wherever the cell is exposed. To draw a different frame, create/duplicate a cell first rather than modifying a held drawing by accident.",
          "Release commits drag tools; Pen has an explicit finish action. Completed drawing commands support Undo and project/recovery storage. Inspect the Layers tree immediately after a new shape so you know which group or cell owns it.",
          "Drawing is easiest in Setup. If you deliberately draw while in Animate with an enabled shot camera, choose World view first; Camera view prioritizes composed-shot selection and camera interactions. Pause playback before starting a path."
        ]
      }
    ],
    "pitfalls": [
      {
        "problem": "Nothing is created",
        "solution": "Choose a destination group or create a nonblank cell; check the destination and ancestors are unlocked. A draft needs at least two points."
      },
      {
        "problem": "The color does not match the brush swatch",
        "solution": "A linked style may be supplying paints. Use brush paints instead before creating the next shape, or edit/detach the style."
      }
    ],
    "limits": [
      "Uniform vector drawing only. Pressure-sensitive width, raster painting and sophisticated topology editing are not available."
    ],
    "related": [
      "points",
      "brush",
      "styles",
      "exposures",
      "layers"
    ]
  },
  {
    "id": "pen",
    "title": "Pen: click a controlled outline",
    "category": "Draw",
    "summary": "Build an open or closed path by placing points, then finish it explicitly.",
    "workspace": "Draw → Drawing → Draw",
    "mode": "Both",
    "status": "Available",
    "image": "drawing",
    "caption": "Draw → Drawing → Draw: the current tool panel and canvas context in Rig Lab 0.13.0.",
    "shortcuts": [
      "P",
      "Escape",
      "Enter"
    ],
    "steps": [
      "Choose Draw → Drawing → Draw → Pen.",
      "Set the destination group, paints, closure and smoothing before finishing.",
      "Click successive outline positions. Press Enter, double-click, or choose Finish path to commit.",
      "Use Cancel draft or Escape to abandon the unfinished path, then use Points in Setup for refinement."
    ],
    "properties": [
      {
        "name": "Destination group",
        "value": "An unlocked group or the held drawing cell",
        "effect": "New artwork is inserted into this group. Its parent transform is accounted for; choosing a group exits the active drawing-layer target."
      },
      {
        "name": "Fill and color",
        "value": "Enabled/disabled; RGBA color",
        "effect": "Adds a solid interior. Alpha controls transparency. A linked style can supply the actual paints instead."
      },
      {
        "name": "Stroke and color",
        "value": "Enabled/disabled; RGBA color",
        "effect": "Draws a uniform outline around the new path. Disable it for a clean silhouette."
      },
      {
        "name": "Width",
        "value": "0.1–200 document units",
        "effect": "Sets the uniform stroke width before layer transforms. It is not a pressure or speed response."
      },
      {
        "name": "Linked style",
        "value": "Selected style or brush paints",
        "effect": "New shapes can share a reusable fill and outline. Use brush paints instead removes the style choice for subsequent drawings."
      },
      {
        "name": "Finish path",
        "value": "At least two draft points",
        "effect": "Commits the clicked sequence as a single new vector shape."
      },
      {
        "name": "Cancel draft / Escape",
        "value": "Unfinished input",
        "effect": "Discards the draft without creating authored geometry."
      },
      {
        "name": "Smooth pencil / pen curves",
        "value": "On / off",
        "effect": "Uses neighboring-point tangents to make cubic segments instead of a hard polyline."
      },
      {
        "name": "Close pencil / pen path",
        "value": "On / off",
        "effect": "Adds an explicit closing contour segment."
      }
    ],
    "sections": [
      {
        "title": "What the tool creates",
        "paragraphs": [
          "The current Pen is a click-to-place polyline/smoothed-path tool. It does not offer a full click-and-drag tangent-placement workflow. For a straight-sided object, turn smoothing off; for a soft outline, turn it on and refine the generated handles afterward.",
          "The live draft is temporary workspace state. Saving a project does not turn an unfinished Pen draft into a saved path. Finish it before changing projects if you want to retain it. Each committed path becomes its own selectable layer under the chosen group."
        ]
      },
      {
        "title": "Commit and continue",
        "paragraphs": [
          "New paths are authored artwork, not Auto-key property edits. In a held drawing cell, new marks belong to that cell and appear wherever the cell is exposed. To draw a different frame, create/duplicate a cell first rather than modifying a held drawing by accident.",
          "Release commits drag tools; Pen has an explicit finish action. Completed drawing commands support Undo and project/recovery storage. Inspect the Layers tree immediately after a new shape so you know which group or cell owns it.",
          "Drawing is easiest in Setup. If you deliberately draw while in Animate with an enabled shot camera, choose World view first; Camera view prioritizes composed-shot selection and camera interactions. Pause playback before starting a path."
        ]
      }
    ],
    "pitfalls": [
      {
        "problem": "Nothing is created",
        "solution": "Choose a destination group or create a nonblank cell; check the destination and ancestors are unlocked. A draft needs at least two points."
      },
      {
        "problem": "The color does not match the brush swatch",
        "solution": "A linked style may be supplying paints. Use brush paints instead before creating the next shape, or edit/detach the style."
      }
    ],
    "limits": [
      "Uniform vector drawing only. Pressure-sensitive width, raster painting and sophisticated topology editing are not available."
    ],
    "related": [
      "points",
      "brush",
      "styles",
      "exposures",
      "layers"
    ]
  },
  {
    "id": "rectangle",
    "title": "Rectangle: create a clean vector block",
    "category": "Draw",
    "summary": "Drag an ordinary closed rectangular path for props, labels and character construction.",
    "workspace": "Draw → Drawing → Draw",
    "mode": "Both",
    "status": "Available",
    "image": "drawing",
    "caption": "Draw → Drawing → Draw: the current tool panel and canvas context in Rig Lab 0.13.0.",
    "shortcuts": [
      "P",
      "Escape"
    ],
    "steps": [
      "Choose Draw → Drawing → Draw → Rectangle.",
      "Choose the destination and configure fill/stroke paints.",
      "Drag between two opposite corners and release.",
      "Rename the new layer, then use Move/Rotate/Scale or Points in Setup to refine its placement or outline."
    ],
    "properties": [
      {
        "name": "Destination group",
        "value": "An unlocked group or the held drawing cell",
        "effect": "New artwork is inserted into this group. Its parent transform is accounted for; choosing a group exits the active drawing-layer target."
      },
      {
        "name": "Fill and color",
        "value": "Enabled/disabled; RGBA color",
        "effect": "Adds a solid interior. Alpha controls transparency. A linked style can supply the actual paints instead."
      },
      {
        "name": "Stroke and color",
        "value": "Enabled/disabled; RGBA color",
        "effect": "Draws a uniform outline around the new path. Disable it for a clean silhouette."
      },
      {
        "name": "Width",
        "value": "0.1–200 document units",
        "effect": "Sets the uniform stroke width before layer transforms. It is not a pressure or speed response."
      },
      {
        "name": "Linked style",
        "value": "Selected style or brush paints",
        "effect": "New shapes can share a reusable fill and outline. Use brush paints instead removes the style choice for subsequent drawings."
      },
      {
        "name": "Drag corners",
        "value": "Two opposite canvas positions",
        "effect": "Defines the rectangle bounds in the destination’s local coordinate system."
      },
      {
        "name": "Close / Smooth settings",
        "value": "Not used by Rectangle",
        "effect": "Rectangle always creates its closed outline; these switches are for Pencil/Pen."
      },
      {
        "name": "Result",
        "value": "Editable path, not a live rectangle object",
        "effect": "Subsequent geometry edits use ordinary anchors; there is no persistent width/height/radius widget."
      }
    ],
    "sections": [
      {
        "title": "What the tool creates",
        "paragraphs": [
          "Rectangle is useful for a torso block, parcel, shoe sole or graphic panel. Configure paints before drawing, because the brush settings are creation settings, not a live connection to every previously drawn object. A selected reusable style can supply the new shape’s paints.",
          "The canvas drag is converted through the destination group transform. A rotated or scaled parent therefore affects the result you see. Use a neutral group when you want a simple scene-aligned construction, then transform the completed shape afterward."
        ]
      },
      {
        "title": "Commit and continue",
        "paragraphs": [
          "New paths are authored artwork, not Auto-key property edits. In a held drawing cell, new marks belong to that cell and appear wherever the cell is exposed. To draw a different frame, create/duplicate a cell first rather than modifying a held drawing by accident.",
          "Release commits drag tools; Pen has an explicit finish action. Completed drawing commands support Undo and project/recovery storage. Inspect the Layers tree immediately after a new shape so you know which group or cell owns it.",
          "Drawing is easiest in Setup. If you deliberately draw while in Animate with an enabled shot camera, choose World view first; Camera view prioritizes composed-shot selection and camera interactions. Pause playback before starting a path."
        ]
      }
    ],
    "pitfalls": [
      {
        "problem": "Nothing is created",
        "solution": "Choose a destination group or create a nonblank cell; check the destination and ancestors are unlocked. A draft needs at least two points."
      },
      {
        "problem": "The color does not match the brush swatch",
        "solution": "A linked style may be supplying paints. Use brush paints instead before creating the next shape, or edit/detach the style."
      }
    ],
    "limits": [
      "Uniform vector drawing only. Pressure-sensitive width, raster painting and sophisticated topology editing are not available."
    ],
    "related": [
      "points",
      "brush",
      "styles",
      "exposures",
      "layers"
    ]
  },
  {
    "id": "ellipse",
    "title": "Ellipse: circles and rounded forms",
    "category": "Draw",
    "summary": "Create a closed, four-cubic ellipse that remains editable as vector geometry.",
    "workspace": "Draw → Drawing → Draw",
    "mode": "Both",
    "status": "Available",
    "image": "drawing",
    "caption": "Draw → Drawing → Draw: the current tool panel and canvas context in Rig Lab 0.13.0.",
    "shortcuts": [
      "P",
      "Escape"
    ],
    "steps": [
      "Choose Draw → Drawing → Draw → Ellipse.",
      "Set Fill, Stroke, Width and an unlocked destination.",
      "Drag between opposite corners of the desired bounding rectangle, then release.",
      "Rename the ellipse and refine it with Points or transform handles; duplicate it for matching character features."
    ],
    "properties": [
      {
        "name": "Destination group",
        "value": "An unlocked group or the held drawing cell",
        "effect": "New artwork is inserted into this group. Its parent transform is accounted for; choosing a group exits the active drawing-layer target."
      },
      {
        "name": "Fill and color",
        "value": "Enabled/disabled; RGBA color",
        "effect": "Adds a solid interior. Alpha controls transparency. A linked style can supply the actual paints instead."
      },
      {
        "name": "Stroke and color",
        "value": "Enabled/disabled; RGBA color",
        "effect": "Draws a uniform outline around the new path. Disable it for a clean silhouette."
      },
      {
        "name": "Width",
        "value": "0.1–200 document units",
        "effect": "Sets the uniform stroke width before layer transforms. It is not a pressure or speed response."
      },
      {
        "name": "Linked style",
        "value": "Selected style or brush paints",
        "effect": "New shapes can share a reusable fill and outline. Use brush paints instead removes the style choice for subsequent drawings."
      },
      {
        "name": "Drag bounds",
        "value": "Opposite corners",
        "effect": "Defines the ellipse’s horizontal and vertical extent."
      },
      {
        "name": "Curve representation",
        "value": "Four cubic segments",
        "effect": "The result has ordinary anchors and handles for later outline editing."
      },
      {
        "name": "Close / Smooth settings",
        "value": "Not used by Ellipse",
        "effect": "The ellipse is already closed and curved; these switches affect Pencil/Pen only."
      }
    ],
    "sections": [
      {
        "title": "What the tool creates",
        "paragraphs": [
          "Ellipse builds a vector form rather than stamping a bitmap. It is useful for heads, eyes, badges, joint overlaps and shadows. The committed shape works with normal fills, outlines, style links, point weights, masks, layers and export.",
          "The current drawing UI does not promise a Shift-to-perfect-circle constraint. For a circle, drag approximately square bounds and refine with existing point/transform tools, or import a precise SVG circle. A live parametric radius editor is not retained after creation."
        ]
      },
      {
        "title": "Commit and continue",
        "paragraphs": [
          "New paths are authored artwork, not Auto-key property edits. In a held drawing cell, new marks belong to that cell and appear wherever the cell is exposed. To draw a different frame, create/duplicate a cell first rather than modifying a held drawing by accident.",
          "Release commits drag tools; Pen has an explicit finish action. Completed drawing commands support Undo and project/recovery storage. Inspect the Layers tree immediately after a new shape so you know which group or cell owns it.",
          "Drawing is easiest in Setup. If you deliberately draw while in Animate with an enabled shot camera, choose World view first; Camera view prioritizes composed-shot selection and camera interactions. Pause playback before starting a path."
        ]
      }
    ],
    "pitfalls": [
      {
        "problem": "Nothing is created",
        "solution": "Choose a destination group or create a nonblank cell; check the destination and ancestors are unlocked. A draft needs at least two points."
      },
      {
        "problem": "The color does not match the brush swatch",
        "solution": "A linked style may be supplying paints. Use brush paints instead before creating the next shape, or edit/detach the style."
      }
    ],
    "limits": [
      "Uniform vector drawing only. Pressure-sensitive width, raster painting and sophisticated topology editing are not available."
    ],
    "related": [
      "points",
      "brush",
      "styles",
      "exposures",
      "layers"
    ]
  },
  {
    "id": "brush",
    "title": "Brush paints and uniform outlines",
    "category": "Draw",
    "summary": "Choose the fill and outline used for new vector shapes, or apply a uniform stroke to selected artwork.",
    "workspace": "Draw → Drawing → Draw",
    "mode": "Both",
    "status": "Partial",
    "image": "drawing",
    "caption": "Draw → Drawing → Draw: the current tool panel and canvas context in Rig Lab 0.13.0.",
    "shortcuts": [],
    "steps": [
      "Select a drawing mode, then enable Fill and/or Stroke. Open the associated color swatches.",
      "Set Width in document units; draw a test shape in an unlocked group.",
      "For a selected vector, choose Apply brush stroke to selected shape to replace its outline with the current brush stroke.",
      "Create a reusable style if several parts should share paints, or detach a linked shape before making a local outline edit."
    ],
    "properties": [
      {
        "name": "Destination group",
        "value": "An unlocked group or the held drawing cell",
        "effect": "New artwork is inserted into this group. Its parent transform is accounted for; choosing a group exits the active drawing-layer target."
      },
      {
        "name": "Fill and color",
        "value": "Enabled/disabled; RGBA color",
        "effect": "Adds a solid interior. Alpha controls transparency. A linked style can supply the actual paints instead."
      },
      {
        "name": "Stroke and color",
        "value": "Enabled/disabled; RGBA color",
        "effect": "Draws a uniform outline around the new path. Disable it for a clean silhouette."
      },
      {
        "name": "Width",
        "value": "0.1–200 document units",
        "effect": "Sets the uniform stroke width before layer transforms. It is not a pressure or speed response."
      },
      {
        "name": "Linked style",
        "value": "Selected style or brush paints",
        "effect": "New shapes can share a reusable fill and outline. Use brush paints instead removes the style choice for subsequent drawings."
      },
      {
        "name": "Apply brush stroke to selected shape",
        "value": "Selected vector path",
        "effect": "Replaces the selected path’s outline. With Stroke off, the brush outline is absent."
      },
      {
        "name": "Current width",
        "value": "Readout",
        "effect": "Reports the selected path’s existing outline width; it is separate from the next-shape brush setting."
      }
    ],
    "sections": [
      {
        "title": "What “brush” means in this release",
        "paragraphs": [
          "Rig Lab currently uses the term brush paints for vector fill and a uniform outline. There is no bitmap brush-tip library, texture stamp, pressure curve, opacity-by-speed engine, or tablet variable-width ink. Use these controls for clean line work rather than expecting a digital-painting brush system.",
          "The chosen width is defined in the shape’s local geometry before its layer transforms. A nonuniformly scaled layer can make the outline look different horizontally and vertically. Weighted and cage deformation also affect the expanded outline; inspect deep bends for folds."
        ]
      },
      {
        "title": "A repeatable ink setup",
        "paragraphs": [
          "Choose a solid, opaque Stroke, turn Fill off for detail lines, and use a modest Width. Test at the intended output size rather than judging only a heavily zoomed viewport. For filled silhouettes, enable Fill and decide whether the outline belongs in the style.",
          "Brush settings do not automatically recolor existing shapes. Applying a selected outline is an authored undoable edit, while updating a reusable style changes all its linked shapes. Stroke-width animation is not exposed as a typed channel."
        ]
      }
    ],
    "pitfalls": [
      {
        "problem": "Changing Width did not update an old shape",
        "solution": "Use Apply brush stroke to selected shape, or update its linked style. The drawing controls primarily configure subsequent shapes."
      },
      {
        "problem": "An outline edit is rejected",
        "solution": "The path may be style-linked or protected by a lock. Detach its style for a local edit and check inherited locks."
      }
    ],
    "limits": [
      "No raster/pressure brush engine, variable-width editor, brush presets library or stroke-width animation."
    ],
    "related": [
      "pencil",
      "pen",
      "styles",
      "texture",
      "compositing"
    ]
  },
  {
    "id": "texture",
    "title": "Texture artwork: supported approaches",
    "category": "Draw",
    "summary": "Bring texture in as artwork or build vector patterns; bitmap painting and UV texture editing are not available yet.",
    "workspace": "Draw → Assets; Drawing → Compositing",
    "mode": "Both",
    "status": "Partial",
    "image": "assets",
    "caption": "Draw → Assets; Drawing → Compositing: the current tool panel and canvas context in Rig Lab 0.13.0.",
    "shortcuts": [],
    "steps": [
      "Create or obtain an original texture PNG in an external painting tool. Prepare transparency and the desired dimensions there.",
      "Use Draw → Assets to import the PNG or a supported raster PSD into the scene.",
      "Place the image and a vector silhouette under one group. In Drawing → Compositing, choose the silhouette direct child as the group’s alpha mask.",
      "Transform the image to position the texture, test the mask, and export a frame to review the result at output size."
    ],
    "properties": [
      {
        "name": "Imported PNG",
        "value": "Raster image layer with alpha",
        "effect": "Retains pixels as packaged artwork. It does not become editable vector points."
      },
      {
        "name": "Supported PSD",
        "value": "Flat 8-bit RGB raster-layer subset",
        "effect": "Imports supported layer images, names, offsets, alpha, visibility, opacity and supported blending."
      },
      {
        "name": "Mask source",
        "value": "Direct child of the effect group",
        "effect": "Uses rendered alpha to reveal the texture/content; the source itself is excluded from the visible content pass."
      },
      {
        "name": "Invert alpha mask",
        "value": "Boolean",
        "effect": "Keeps the complementary alpha coverage."
      },
      {
        "name": "Blend",
        "value": "Normal / Multiply / Screen / Overlay",
        "effect": "Combines the isolated group with preceding artwork."
      },
      {
        "name": "Image transform",
        "value": "Move / Rotate / Scale",
        "effect": "Places the texture without changing its source pixels."
      }
    ],
    "sections": [
      {
        "title": "Make a textured garment without a paint engine",
        "paragraphs": [
          "A practical current workflow is a raster texture clipped by a vector garment silhouette. Keep both under a clear group, and select the mask from Layers when you need to edit it. The mask can be an image, vector, or nested group, but it must be a direct child of its owner.",
          "You can also draw small vector speckles or stripes and organize them under a masked group. That is ordinary vector artwork, not a procedural pattern fill. Duplicating geometry and using styles can keep such construction manageable."
        ]
      },
      {
        "title": "Plan for deformation",
        "paragraphs": [
          "A static texture image does not acquire a vector bone binding because its mask is rigged. The image and mask may move or deform differently. For simple shots, transform the complete prop/group or animate supported raster perspective controls; inspect every pose.",
          "If you need a texture painted onto a skinned mesh with UVs, that feature is not implemented. Prepare an appropriate sequence externally or choose a vector treatment that the current deformation pipeline supports."
        ]
      }
    ],
    "pitfalls": [
      {
        "problem": "The texture appears outside the silhouette",
        "solution": "Put both under the effect group and choose the silhouette as a direct-child alpha mask. Check the source is visible and has nonzero alpha."
      },
      {
        "problem": "The source silhouette disappeared",
        "solution": "A mask source is intentionally removed from the group’s normal content pass. Duplicate it separately if you also need a visible outline."
      }
    ],
    "limits": [
      "No bitmap texture painting, repeating pattern-fill editor, UV coordinates, or bone-skinned raster texture mesh."
    ],
    "related": [
      "brush",
      "raster-import",
      "compositing",
      "perspective",
      "layers"
    ]
  },
  {
    "id": "exposures",
    "title": "Drawing cells, holds and onion skins",
    "category": "Draw",
    "summary": "Create frame-by-frame drawings using explicit cell holds, blank exposures and editor-only neighboring-frame guides.",
    "workspace": "Draw → Drawing → Exposures",
    "mode": "Both",
    "status": "Available",
    "image": "exposures",
    "caption": "Draw → Drawing → Exposures: the current tool panel and canvas context in Rig Lab 0.13.0.",
    "shortcuts": [],
    "steps": [
      "Create New drawing layer + cell, or select a group and use Use selected group as drawing layer.",
      "Choose the drawing layer and seek to the frame where a new drawing should begin.",
      "Use New blank cell, Duplicate held cell, Blank exposure, or expose an existing cell here.",
      "Edit the table to retime holds, and enable Onion skins while paused to compare neighboring samples."
    ],
    "properties": [
      {
        "name": "Drawing layer",
        "value": "Group containing cell groups",
        "effect": "The exposure schedule chooses one cell or Blank at each sample."
      },
      {
        "name": "New blank cell",
        "value": "At current frame",
        "effect": "Creates an independent empty cell and exposes it from this frame."
      },
      {
        "name": "Duplicate held cell",
        "value": "At current frame",
        "effect": "Copies the current drawing with independent geometry so changes do not alter the original held cell."
      },
      {
        "name": "Blank exposure",
        "value": "At current frame",
        "effect": "Hides all cells until another exposure entry selects one."
      },
      {
        "name": "Expose an existing cell here",
        "value": "Cell selector",
        "effect": "Reuses a saved cell instead of creating duplicate artwork."
      },
      {
        "name": "Exposure frame / Remove",
        "value": "Table controls",
        "effect": "Moves or deletes an exposure entry; an occupied destination is rejected."
      },
      {
        "name": "Onion skins / Neighbors / Spacing",
        "value": "1–3 samples each side; 1–120 frames",
        "effect": "Previous samples appear red, following samples blue. These guides do not enter export."
      }
    ],
    "sections": [
      {
        "title": "A hold is a rule, not another copy",
        "paragraphs": [
          "An exposure entry holds until the next entry. Before the first entry the drawing is blank. Drawing into the active cell changes that cell everywhere it is exposed, so duplicate it before drawing a variation. Removing an exposure lets the preceding rule hold longer.",
          "The exposure table is separate from ordinary position or angle key tracks. Cell visibility still respects ordinary hidden ancestors and child visibility. A drawing layer cannot also be a switch group, and its own mask is restricted; use a parent group or individual cell for effects."
        ]
      },
      {
        "title": "Use onion skins deliberately",
        "paragraphs": [
          "Onions sample only the selected drawing layer, not the entire character. A held cell may repeat in neighboring samples, so change spacing or inspect exposure boundaries when the guides seem identical. Playback suppresses them, and neither frame images nor exported sequences contain the tinted guides."
        ]
      }
    ],
    "pitfalls": [
      {
        "problem": "My earlier drawing changed too",
        "solution": "You edited a reused held cell. Undo, then Duplicate held cell at the desired frame."
      },
      {
        "problem": "Moving an entry fails",
        "solution": "There is already an exposure at the destination. Choose an unused frame or remove/change that entry first."
      }
    ],
    "limits": [
      "No full X-sheet, automatic inbetweens, or multi-row exposure selection in the main timeline."
    ],
    "related": [
      "pencil",
      "pen",
      "layers",
      "switches",
      "timeline"
    ]
  },
  {
    "id": "styles",
    "title": "Reusable vector styles",
    "category": "Draw",
    "summary": "Share a named fill and outline across shapes while keeping their geometry and animation independent.",
    "workspace": "Draw → Drawing → Styles",
    "mode": "Both",
    "status": "Available",
    "image": "styles",
    "caption": "Draw → Drawing → Styles: the current tool panel and canvas context in Rig Lab 0.13.0.",
    "shortcuts": [],
    "steps": [
      "Configure brush Fill, Stroke and Width in the drawing controls.",
      "Enter a style name and choose Create style from brush.",
      "Select a style, then select a vector shape and choose Link selected shape; subsequent drawings can also use the active style.",
      "Change the style paints and choose Update style from these paints, or detach a shape before a local paint edit."
    ],
    "properties": [
      {
        "name": "Style name",
        "value": "Text",
        "effect": "Names a reusable paint resource for identification."
      },
      {
        "name": "Create style from brush",
        "value": "Current solid fill and outline",
        "effect": "Creates one shared style without rewriting shape geometry."
      },
      {
        "name": "Style list / linked-shape count",
        "value": "Resource selection and usage",
        "effect": "Shows which style is active and how many shapes depend on it."
      },
      {
        "name": "Fill / Stroke / Width",
        "value": "Solid colors; width 0.1–200",
        "effect": "Edits the candidate paints that Update style applies to all linked shapes."
      },
      {
        "name": "Link selected shape",
        "value": "Selected vector path",
        "effect": "Associates its evaluated paints with the selected style."
      },
      {
        "name": "Detach selected shape, keep paints",
        "value": "Linked vector path",
        "effect": "Materializes the current style appearance locally, then removes the link."
      },
      {
        "name": "Delete unused style",
        "value": "Only unreferenced resource",
        "effect": "Removes an unused style; active links prevent deletion."
      }
    ],
    "sections": [
      {
        "title": "Use a style for a design decision",
        "paragraphs": [
          "A character’s common outline or jacket color is a good style candidate. A style link shares paints, not geometry, bones, or a pose. Two differently shaped sleeves can therefore share the same ink without their outlines becoming identical.",
          "Styles resolve before animated fill channels. A solid fill key can override the style at its sample, which explains why changing a style may not visibly recolor an already keyed object. Inspect the fill-color track before assuming the link has failed."
        ]
      },
      {
        "title": "Make local exceptions explicitly",
        "paragraphs": [
          "A style-linked shape cannot have its fill or outline edited as an independent local paint. Detach first when one highlight needs a different treatment. Detaching keeps the current visible style paints, so it does not intentionally revert to an old fallback appearance.",
          "Updating a style used by locked artwork is rejected. Unlock the affected shapes or detach/reorganize your style use deliberately. Styles and their links survive normal save, recovery, drawing holds and artwork reuse."
        ]
      }
    ],
    "pitfalls": [
      {
        "problem": "Update did not affect one shape",
        "solution": "Check it is linked to that style and that a fill-color animation track is not overriding the result."
      },
      {
        "problem": "Delete unused style is rejected",
        "solution": "At least one shape still references it. Detach those shapes or keep the resource."
      }
    ],
    "limits": [
      "The editor authors solid fills and uniform outlines. No style-property or stroke-width animation UI; imported gradient representation is retained where supported."
    ],
    "related": [
      "brush",
      "layers",
      "image-export",
      "keyframes"
    ]
  },
  {
    "id": "compositing",
    "title": "Group blend modes and alpha masks",
    "category": "Draw",
    "summary": "Combine artwork through group opacity, four blend modes, and a direct-child rendered-alpha mask.",
    "workspace": "Draw → Drawing → Compositing",
    "mode": "Both",
    "status": "Available",
    "image": "compositing",
    "caption": "Draw → Drawing → Compositing: the current tool panel and canvas context in Rig Lab 0.13.0.",
    "shortcuts": [],
    "steps": [
      "Select a group in Layers, with the content and intended mask source inside it.",
      "Choose Normal, Multiply, Screen or Overlay in Compositing.",
      "Choose one direct child as the alpha mask; enable Invert alpha mask for the complement.",
      "Select the mask source in Layers to edit it. Use Remove group effect to return the group to ordinary compositing."
    ],
    "properties": [
      {
        "name": "Blend mode",
        "value": "Normal / Multiply / Screen / Overlay",
        "effect": "Composites the isolated group against preceding siblings; the background affects the result."
      },
      {
        "name": "Alpha mask",
        "value": "None or one direct child",
        "effect": "The source’s rendered alpha controls the coverage of the other children. The source does not paint visibly."
      },
      {
        "name": "Invert alpha mask",
        "value": "Boolean",
        "effect": "Subtracts the source alpha instead of retaining its covered area."
      },
      {
        "name": "Group opacity",
        "value": "0–1 in Properties",
        "effect": "Controls the isolated group’s transparency and can be keyed in Animate."
      },
      {
        "name": "Source visibility / alpha",
        "value": "Evaluated mask artwork",
        "effect": "A hidden/transparent normal mask can hide the whole result; source color itself does not define coverage."
      },
      {
        "name": "Remove group effect",
        "value": "Action",
        "effect": "Removes the stored blend/mask effect definition."
      }
    ],
    "sections": [
      {
        "title": "Understand the order",
        "paragraphs": [
          "Rig Lab isolates the group, draws content excluding its mask source, applies the rendered source alpha, then composites the result. Image alpha, gradients, opacity, supported transforms and animation can contribute to the mask. A white shape is not special; an opaque black shape masks with the same coverage.",
          "Normal masking retains covered content; inverted masking removes it. Partial alpha makes partial coverage. A mask may be a vector, image or nested group, but it must belong directly to the group that owns the effect."
        ]
      },
      {
        "title": "Picking, history and structure",
        "paragraphs": [
          "Fully masked-out content cannot be picked on the canvas. The mask source is intentionally excluded from ordinary content picking, so use Layers to select it. These are rendering-consistent selection rules, not missing geometry.",
          "Change or remove a mask before reparenting its source out of its group. Deleting the source removes the mask and leaves the content; Undo restores the prior definition. Preview and exports consume the same effect operations."
        ]
      }
    ],
    "pitfalls": [
      {
        "problem": "The whole group vanished",
        "solution": "Check the normal mask source’s eye, opacity, alpha, position and shape. Temporarily choose No mask to isolate the cause."
      },
      {
        "problem": "I need both the silhouette and its mask",
        "solution": "The chosen source is not visible content. Keep a separate visible outline or duplicate outside the masking relationship."
      }
    ],
    "limits": [
      "No luminance masks, blur/shadow filters, arbitrary blend modes or supported SVG-mask import."
    ],
    "related": [
      "texture",
      "layers",
      "styles",
      "multiplane",
      "image-export"
    ]
  },
  {
    "id": "svg-import",
    "title": "Import editable SVG artwork",
    "category": "Draw",
    "summary": "Bring vector paths and layer structure into Rig Lab, then inspect what was supported before rigging.",
    "workspace": "File → Open; Help → Project",
    "mode": "Both",
    "status": "Available",
    "image": "assets",
    "caption": "File → Open; Help → Project: the current tool panel and canvas context in Rig Lab 0.13.0.",
    "shortcuts": [],
    "steps": [
      "Prepare an original SVG with clear groups and element names. Keep a separate original file.",
      "Choose File → Open and select the SVG. It opens as an imported project tab.",
      "Inspect Layers, gradients, clips, outlines and the canvas. Read import diagnostics under Help → Project.",
      "Save As a .riglab project before rigging; use Points and layer transforms to refine supported artwork."
    ],
    "properties": [
      {
        "name": "SVG file",
        "value": "Up to 8 MB input",
        "effect": "Creates an editable application scene; the source remains a reference inside the project package."
      },
      {
        "name": "Groups / source element IDs",
        "value": "Imported structure",
        "effect": "Names and hierarchy help identify body parts and later binding targets."
      },
      {
        "name": "Path geometry",
        "value": "Persistent anchors, handles and contours",
        "effect": "Supports later point editing, rigging and animation without depending on the original SVG on disk."
      },
      {
        "name": "Fills and outlines",
        "value": "Supported solid/gradient paints and stroke representation",
        "effect": "Retained according to the importer’s supported subset; inspect diagnostics for unsupported constructs."
      },
      {
        "name": "Embedded images",
        "value": "Raster artwork",
        "effect": "Imported images do not become editable vector paths."
      },
      {
        "name": "Project information",
        "value": "Diagnostics and source context",
        "effect": "Explains unsupported features rather than silently promising full SVG round-trip fidelity."
      }
    ],
    "sections": [
      {
        "title": "Design for rigging",
        "paragraphs": [
          "Split limbs and facial features into sensible named parts. Keep a flexible sleeve as a vector contour if it should bend, and put rigid props in their own shapes/groups. A carefully organized SVG makes the Skeleton/Binding steps easier than a single flattened illustration.",
          "Imported nested transforms are retained in layer coordinates. Reflection and nonuniform scaling are supported by the scene model, but they make local axes different from world axes. Read position labels when transforming the imported character."
        ]
      },
      {
        "title": "Import is not a live external link",
        "paragraphs": [
          "Once imported, edits belong to the Rig Lab document. Replacing the original SVG outside the app does not update the current project automatically. Save the editable state as a .riglab package with geometry, rigs, tracks and supported resources.",
          "Inspect a representative rest frame and extreme pose before committing to a long animation. Supported shape rendering does not imply editable text, native raster painting, or support for every SVG mask/filter construct. Keep a visual reference from your source application for comparison."
        ]
      }
    ],
    "pitfalls": [
      {
        "problem": "The artwork differs from the source application",
        "solution": "Read the import diagnostics and simplify unsupported filters, masks, live text or complex constructs in the source editor."
      },
      {
        "problem": "An image has no vector handles",
        "solution": "It is raster artwork. Use image transforms, an appropriate supported deformation, or replace it with actual vector paths."
      }
    ],
    "limits": [
      "An SVG import is a supported subset, not a lossless general SVG editor or .moho project importer."
    ],
    "related": [
      "layers",
      "points",
      "skeleton",
      "raster-import",
      "projects"
    ]
  },
  {
    "id": "skeleton",
    "title": "Create, parent and edit bones",
    "category": "Rig",
    "summary": "Build rest chains that describe where joints are and how their children inherit motion.",
    "workspace": "Rig → Skeleton",
    "mode": "Setup",
    "status": "Available",
    "image": "skeleton",
    "caption": "Rig → Skeleton: the current tool panel and canvas context in Rig Lab 0.13.0.",
    "shortcuts": [
      "B",
      "Alt",
      "Cmd+Z"
    ],
    "steps": [
      "Enter Setup and choose Rig → Skeleton. Choose New root, then drag from the intended joint toward the bone tip.",
      "Keep that bone selected and choose Draw bone again to add a child at its tip; use Alt for a separate root.",
      "Name the bones and edit their parent, head coordinates, Length and Rest angle in the inspector.",
      "Use Snap head to parent tip for a connected joint, then test a pose in Animate before binding detailed artwork."
    ],
    "properties": [
      {
        "name": "New root / Alt",
        "value": "Independent bone root",
        "effect": "Creates a chain whose head is in document space rather than parent-bone space."
      },
      {
        "name": "Parent",
        "value": "Root or a permitted bone",
        "effect": "Changes rest inheritance while preserving rest placement; descendants are excluded to prevent cycles."
      },
      {
        "name": "Head X / Y",
        "value": "Parent-space coordinates",
        "effect": "Root heads use document space. Child heads use the selected parent’s local head frame."
      },
      {
        "name": "Length",
        "value": "0.01–10,000 document units",
        "effect": "Runs along positive local X toward the tip. Attached children move with a changed parent length."
      },
      {
        "name": "Rest angle",
        "value": "Degrees",
        "effect": "Sets the bone’s default orientation; pose angles are separate offsets."
      },
      {
        "name": "Snap head to parent tip",
        "value": "Connected child",
        "effect": "Attaches an offset head while preserving its rest orientation; useful for two-bone IK."
      },
      {
        "name": "Angle limits",
        "value": "Min −360…0°, Max 0…360°",
        "effect": "Clamps pose rotation; zero rest pose must remain legal."
      },
      {
        "name": "Delete branch",
        "value": "Selected bone and descendants",
        "effect": "Cleans dependent keys/bindings as required; Undo restores the rig."
      }
    ],
    "sections": [
      {
        "title": "Build structure before posing",
        "paragraphs": [
          "Use Setup for anatomy and joint placement, not for the shot’s changing pose. A child inherits its parent’s rotation, so an upper arm can carry a forearm and wrist. Positive canvas rotation follows the downward Y axis.",
          "Reparenting preserves the rest-space appearance but can change an existing animated result because inheritance changes. Make a saved checkpoint, reparent deliberately, and review important poses. Children whose heads were attached to the old tip follow a parent length edit; arbitrary offset heads keep their offset."
        ]
      },
      {
        "title": "Rest bones do not bind artwork automatically",
        "paragraphs": [
          "A visible skeleton is only a control structure. Vector paths require rigid binding or point weights before they follow the bones. Establish a connected chain, name it clearly, then move to Binding and test a simple bend before refining weights."
        ]
      }
    ],
    "pitfalls": [
      {
        "problem": "The next bone starts in the wrong place",
        "solution": "Choose New root or hold Alt for a separate chain. A selected parent otherwise supplies its tip as the head."
      },
      {
        "problem": "Two-bone IK will not solve the joint",
        "solution": "Check that the child head is actually at its parent tip; use Snap head to parent tip in Setup."
      }
    ],
    "limits": [
      "Up to 512 bones and 64 hierarchy levels. No zero-length control bones or arbitrary constraint networks."
    ],
    "related": [
      "binding",
      "weights",
      "fk-ik",
      "ik-targets",
      "layers"
    ]
  },
  {
    "id": "binding",
    "title": "Rigid binding and automatic weights",
    "category": "Rig",
    "summary": "Explicitly connect a selected vector shape to one bone or a controlled set of deforming bones.",
    "workspace": "Rig → Binding",
    "mode": "Setup",
    "status": "Available",
    "image": "binding",
    "caption": "Rig → Binding: the current tool panel and canvas context in Rig Lab 0.13.0.",
    "shortcuts": [],
    "steps": [
      "Select a bone in Skeleton, then select the vector shape in Layers; the bone selection is retained separately.",
      "For a rigid part, choose Rigid to bone. For a flexible part, expand Allowed bones for auto weights.",
      "Select only the relevant chain, or use All bones, then choose Apply auto weights.",
      "Enter Animate, pose the joint, inspect the silhouette and outline, then return to Point weights for local corrections."
    ],
    "properties": [
      {
        "name": "Binding readout",
        "value": "Unbound / Rigid / Weighted / Legacy spatial",
        "effect": "Explains how the selected path currently follows the skeleton."
      },
      {
        "name": "Rigid to bone",
        "value": "Selected bone",
        "effect": "Applies one bone’s full skin transform to the entire shape; useful for props or hard parts."
      },
      {
        "name": "Unbind",
        "value": "Selected vector shape",
        "effect": "Removes the shape’s bone binding; it does not delete the bones or geometry."
      },
      {
        "name": "Allowed bones",
        "value": "Nonempty checked set",
        "effect": "Restricts which bones automatic weighting may use. It prevents unrelated nearby limbs from influencing the shape."
      },
      {
        "name": "All bones",
        "value": "Selection helper",
        "effect": "Selects every bone as an allowed influence candidate."
      },
      {
        "name": "Apply auto weights",
        "value": "Replaces current binding/weights",
        "effect": "Computes normalized point influences from rest-bone distance. Existing manual corrections on this shape are replaced."
      }
    ],
    "sections": [
      {
        "title": "Choose rigid or flexible intentionally",
        "paragraphs": [
          "A rigid binding keeps the part affine: the entire glove, shoe or prop follows a single bone. Weighted binding lets different anchors and handles follow different bones, allowing a sleeve to bend across an elbow. It is not necessary to weight every small rigid detail.",
          "Automatic weighting uses the rest skeleton and up to four nearest allowed influences per point. Narrowing the allowed set is often more effective than trying to repair an accidental influence from a nearby leg or opposite arm afterward."
        ]
      },
      {
        "title": "Binding is per shape",
        "paragraphs": [
          "Selecting a group does not implicitly bind every descendant. Choose the vector path whose geometry needs to follow the bones. Linked shapes can share geometry and retain separate bindings and point weights. New native drawings begin unbound even when placed over already rigged content.",
          "Legacy imported demo weights retain an older spatial scheme for compatibility. Apply auto weights converts a chosen legacy shape to editable point weights. Binding changes are authored, undoable and preserved by save/recovery; they are not pose keys."
        ]
      }
    ],
    "pitfalls": [
      {
        "problem": "The bones move but the shape does not",
        "solution": "Check the correct vector path has a binding and the influencing bones are in its allowed set."
      },
      {
        "problem": "Manual fixes disappeared",
        "solution": "Apply auto weights explicitly replaces manual weights for this shape. Undo, then continue local corrections instead of recomputing."
      }
    ],
    "limits": [
      "Bone bindings here apply to vector shapes. Raster texture skinning and group-wide automatic binding are not provided by this panel."
    ],
    "related": [
      "skeleton",
      "weights",
      "fk-ik",
      "correctives",
      "mesh-pins"
    ]
  },
  {
    "id": "weights",
    "title": "Inspect and correct point weights",
    "category": "Rig",
    "summary": "Control how each anchor and handle blends the permitted bone influences.",
    "workspace": "Rig → Binding; Weight tool",
    "mode": "Both",
    "status": "Available",
    "image": "weights",
    "caption": "Rig → Binding; Weight tool: the current tool panel and canvas context in Rig Lab 0.13.0.",
    "shortcuts": [
      "W",
      "Escape"
    ],
    "steps": [
      "Apply auto weights to the selected vector shape if it is unbound or uses legacy spatial weights.",
      "Choose Point weights or press W, then click a displayed anchor or handle.",
      "Adjust the named bone influence sliders, or choose Assign 100% to selected bone.",
      "Test a bent pose, inspect the selected-bone weight colors, and repeat. Use Include adjacent handles to keep related curve controls together."
    ],
    "properties": [
      {
        "name": "Point weights",
        "value": "Tool mode",
        "effect": "Click a visible point to inspect the shape-specific influence list."
      },
      {
        "name": "Bone influence sliders",
        "value": "Normalized 0–1 weights",
        "effect": "Changing one influence rescales the others. The result remains a positive normalized blend."
      },
      {
        "name": "Include adjacent handles",
        "value": "Boolean",
        "effect": "When correcting an anchor, also applies the intended weight change to its adjacent curve handles."
      },
      {
        "name": "Assign 100% to selected bone",
        "value": "Selected allowed bone",
        "effect": "Makes the current point rigidly follow that bone within this shape’s weighting model."
      },
      {
        "name": "Selected bone overlay",
        "value": "Color feedback",
        "effect": "Shows that bone’s influence on the displayed points, helping locate unintended transitions."
      },
      {
        "name": "Allowed bones",
        "value": "Binding membership",
        "effect": "Only permitted bones participate. Change this set before recomputing automatic weights."
      }
    ],
    "sections": [
      {
        "title": "Think in a transition region",
        "paragraphs": [
          "A flexible elbow should have a controlled progression of influence rather than an abrupt unrelated switch. Anchors set the main contour, while cubic handles influence the interpolated deformation between anchors. Correct both when a curve segment kinks despite reasonable anchor colors.",
          "The slider values are normalized together: increasing one bone is not adding extra total influence. Zero contributions are removed, and the remaining influences are rescaled. A single allowed influence effectively remains 100%."
        ]
      },
      {
        "title": "Weights are setup data even during inspection",
        "paragraphs": [
          "You can inspect and correct weights in Setup or Animate. Corrections change the binding data used by the shot; they do not create a time-varying weight key. Pose the character to reveal a problem, adjust modestly, and check the rest pose plus another extreme.",
          "Different linked shapes can keep independent weights although their source curve is shared. Undo restores the preceding weight state. Avoid Apply auto weights after a manual pass unless you intentionally want to replace that work. Deep folds may require a corrective rather than more weight adjustment."
        ]
      }
    ],
    "pitfalls": [
      {
        "problem": "No influence sliders appear",
        "solution": "Select a vector with Weighted binding, enable Point weights, and click one of its displayed points."
      },
      {
        "problem": "The bend still collapses with sensible weights",
        "solution": "Linear blend skinning has limits. Improve topology if possible, narrow allowed bones, or add a pose-driven corrective."
      }
    ],
    "limits": [
      "No time-varying weight painting or pressure-based weight brush. Manual editing is per persistent anchor/handle."
    ],
    "related": [
      "binding",
      "points",
      "correctives",
      "fk-ik"
    ]
  },
  {
    "id": "fk-ik",
    "title": "Pose with FK or two-bone IK",
    "category": "Rig",
    "summary": "Rotate a local joint directly or place a connected chain’s endpoint at a target.",
    "workspace": "Rig → Skeleton in Animate; bone inspector",
    "mode": "Animate",
    "status": "Available",
    "image": "skeleton",
    "caption": "Rig → Skeleton in Animate; bone inspector: the current tool panel and canvas context in Rig Lab 0.13.0.",
    "shortcuts": [
      "K",
      "Escape"
    ],
    "steps": [
      "Set up and bind a connected bone chain first, then switch to Animate and World view.",
      "Select the bone and seek to the desired frame. Enable Auto-key or explicitly insert pose keys with K.",
      "Choose FK tip and drag the tip, or change the FK degree slider for direct rotation.",
      "For a connected child, choose Two-bone IK and drag its tip; use Reverse IK bend when the desired knee/elbow direction differs."
    ],
    "properties": [
      {
        "name": "FK slider",
        "value": "Clamped pose-angle degrees",
        "effect": "Changes rotation relative to the rest bone and inherited parent frame."
      },
      {
        "name": "FK tip",
        "value": "Tip-drag mode",
        "effect": "Converts the tip direction to a local bone pose angle."
      },
      {
        "name": "Two-bone IK",
        "value": "Connected child-tip mode",
        "effect": "Solves the selected child and its parent toward the pointer while respecting their chain structure."
      },
      {
        "name": "Reverse IK bend",
        "value": "Boolean",
        "effect": "Chooses the alternate bend direction, subject to limits."
      },
      {
        "name": "Angle limits",
        "value": "Pose bounds",
        "effect": "Can prevent a goal being reached. Limits do not rewrite the rest skeleton."
      },
      {
        "name": "Reset skeleton pose",
        "value": "Zero pose request",
        "effect": "A reset shortcut is present in this preview, but a keyed reset should be checked explicitly. The reliable workflow is to set the relevant FK angles to 0° and record Key pose."
      },
      {
        "name": "Key pose / K",
        "value": "Explicit complete skeleton keys",
        "effect": "Establishes current-frame pose keys even when Auto-key is off."
      }
    ],
    "sections": [
      {
        "title": "Use the mode that matches the task",
        "paragraphs": [
          "FK is useful for deliberate joint arcs and overlapping motion: choose the local angle you want, then refine timing. Two-bone IK is useful for placing a hand or foot, because the endpoint is the direct manipulation target. Root tips fall back to FK because no two-link parent chain exists.",
          "The simple two-bone mode is not a permanent pin controller. For an endpoint that should remain solved while other controls change, create a persistent IK target instead. A persistent target owns its solved angles, so edit that goal rather than fighting the driven angle keys."
        ]
      },
      {
        "title": "Keys are authored deliberately",
        "paragraphs": [
          "Auto-key on inserts or updates changed angle channels and anchors new tracks at shot In when needed. With it off, pose edits require current-frame keys. Seeking/playback alone does not author a pose. Each drag is one undo transaction, and Escape cancels.",
          "Unreachable targets are projected to a finite solution. With angle limits, the endpoint may miss the pointer; this is a constrained result rather than a promise that every target is reachable."
        ]
      }
    ],
    "pitfalls": [
      {
        "problem": "Dragging does nothing with Auto-key off",
        "solution": "Press K to insert pose keys here, or turn Auto-key on before posing."
      },
      {
        "problem": "The endpoint bends the wrong way or cannot reach",
        "solution": "Try Reverse IK bend, inspect limits, and verify the child head is snapped to the parent tip."
      }
    ],
    "limits": [
      "Analytic two-link IK requires connected joints. Persistent targets handle 2–32 connected bones but arbitrary constraint networks are not supported.",
      "The current Reset skeleton pose shortcut does not reliably reset existing keyed poses; use explicit zero-angle pose keys and verify the sample."
    ],
    "related": [
      "skeleton",
      "binding",
      "ik-targets",
      "keyframes",
      "actions"
    ]
  },
  {
    "id": "actions",
    "title": "Capture and place reusable actions",
    "category": "Rig",
    "summary": "Turn existing shot tracks into reusable sampled motion, then place and blend timed clips.",
    "workspace": "Animate → Actions; Rig → Controls → Actions",
    "mode": "Both",
    "status": "Available",
    "image": "actions",
    "caption": "Animate → Actions; Rig → Controls → Actions: the current tool panel and canvas context in Rig Lab 0.13.0.",
    "shortcuts": [],
    "steps": [
      "Author and check the source shot tracks over the desired shot range.",
      "Enter an action name. Enable Capture all shot tracks, or select relevant keys/active track, then choose Capture action.",
      "Select the captured action and use Place here at the current frame.",
      "Select its placed clip and adjust timing, repeats, priority, blend and weight; review the full interval before export."
    ],
    "properties": [
      {
        "name": "Action name / Rename selected action",
        "value": "Text",
        "effect": "Identifies a reusable captured motion resource."
      },
      {
        "name": "Capture all shot tracks",
        "value": "Boolean",
        "effect": "Captures eligible tracks across the shot; otherwise selected-key tracks or the active track are used."
      },
      {
        "name": "Place here",
        "value": "Current timeline frame",
        "effect": "Creates an independently timed clip of the selected action."
      },
      {
        "name": "In / Out",
        "value": "Half-open clip interval",
        "effect": "Defines playback placement and duration; Out itself is excluded."
      },
      {
        "name": "Repeats",
        "value": "1–100",
        "effect": "Maps the action repeatedly across the clip interval."
      },
      {
        "name": "Priority",
        "value": "Integer ordering",
        "effect": "Later/higher ordering contributions see earlier clip results; equal priorities use stable clip identity ordering."
      },
      {
        "name": "Enabled",
        "value": "Boolean",
        "effect": "Temporarily removes the clip from evaluation without deleting it."
      },
      {
        "name": "Blend",
        "value": "Replace / Add relative to captured start",
        "effect": "Replace blends toward action values; Additive adds differences from the captured reference."
      },
      {
        "name": "Weight / Key weight",
        "value": "0–1",
        "effect": "Setup changes the base weight; Animate uses weight keys under normal Auto-key rules. Key weight inserts explicitly."
      },
      {
        "name": "Remove clip / Delete action",
        "value": "Separate actions",
        "effect": "Removing a placement keeps its source action; deleting an action also removes dependent placements."
      }
    ],
    "sections": [
      {
        "title": "A capture samples channels, not a rendered performance",
        "paragraphs": [
          "Capture allocates independent action tracks and keys at integer frames across the current shot. It leaves the original shot keys editable. Numeric captures interpolate linearly between sampled values, while discrete choices use Step. The original subframe easing is not preserved exactly.",
          "The capture does not bake the final solved IK/deformed picture. Decide which control channels should drive reuse, and test the placed result against the source. Keep actions on their originating rig; unrelated-rig retargeting is not available."
        ]
      },
      {
        "title": "Blend with intent",
        "paragraphs": [
          "A clip’s time stretches to its In/Out span. Repeats wrap the sampled action; the final local sample holds at each end boundary. Replace can override ordinary shot values, while Additive is useful for a relative accent layered over a base motion.",
          "Weights and priorities can hide a perfectly valid source track. If direct transform tools report an action-driven layer, edit or disable the responsible clip rather than adding keys that the action immediately overrides."
        ]
      }
    ],
    "pitfalls": [
      {
        "problem": "The clip looks different from the source",
        "solution": "Check captured tracks, shot range, repeat count, weight, blend and other active clip priorities."
      },
      {
        "problem": "Direct layer edits do not take effect",
        "solution": "An enabled action may drive those transform channels. Disable it or edit the source/control workflow."
      }
    ],
    "limits": [
      "No separate editable action timeline, general rig retargeting, or full rig instancing. Capture is integer-frame channel sampling."
    ],
    "related": [
      "timeline",
      "keyframes",
      "curves",
      "fk-ik",
      "switches"
    ]
  },
  {
    "id": "correctives",
    "title": "Bone-driven corrective shapes",
    "category": "Rig",
    "summary": "Repair a particular joint bend with shape-specific offsets that fade in from a driving bone angle.",
    "workspace": "Rig → Controls → Correctives",
    "mode": "Both",
    "status": "Available",
    "image": "correctives",
    "caption": "Rig → Controls → Correctives: the current tool panel and canvas context in Rig Lab 0.13.0.",
    "shortcuts": [],
    "steps": [
      "Select the affected vector shape and its driving bone, then choose Add corrective for shape + bone.",
      "Set the corrective name, Rest and Full angles, and leave Enabled on. Pose near the full-angle condition.",
      "In Animate and World view choose Sculpt points in posed view, then drag anchors or handles.",
      "Inspect the numeric local delta if needed. Check the correction at rest, halfway, full bend and the opposite pose."
    ],
    "properties": [
      {
        "name": "Name / Enabled",
        "value": "Text / Boolean",
        "effect": "Identifies the corrective and temporarily includes/excludes it."
      },
      {
        "name": "Rest angle",
        "value": "Driving pose degrees",
        "effect": "The corrective has zero influence at this end of the angular interval."
      },
      {
        "name": "Full angle",
        "value": "Driving pose degrees, distinct from Rest",
        "effect": "The correction reaches full strength here; it can be below Rest for a negative bend."
      },
      {
        "name": "Current influence",
        "value": "Percentage readout",
        "effect": "Reports the smooth angle-driven blend, using solved bone angles."
      },
      {
        "name": "Sculpt points in posed view",
        "value": "Animate tool",
        "effect": "Maps pointer edits back into local corrective offsets when the deformation can be inverted."
      },
      {
        "name": "Point X / Y local delta",
        "value": "Selected persistent point",
        "effect": "Edits the stored offset independently of source geometry."
      },
      {
        "name": "Clear point correction / Delete corrective",
        "value": "Point or complete control",
        "effect": "Removes a selected delta, or removes the entire driver and its corrections."
      }
    ],
    "sections": [
      {
        "title": "Repair one condition rather than every pose",
        "paragraphs": [
          "A corrective does not replace the source contour. It stores local offsets for a particular shape and persistent points. Influence increases smoothly between Rest and Full, and multiple contributions add before skinning. This makes an elbow repair appear as the joint bends and disappear near rest.",
          "Because the driver reads solved angles, a persistent IK target can activate a correction without manually keying a separate weight. Keep a useful interval between Rest and Full and test both increasing and decreasing bends."
        ]
      },
      {
        "title": "Sculpt when the mapping is meaningful",
        "paragraphs": [
          "Pose near Full before sculpting. At negligible influence, a small visible edit would require an excessive stored offset; the app asks you to pose toward the driver instead. Source geometry and other linked shapes’ correction sets stay independent.",
          "Posed inverse sculpting is unavailable for legacy analytic weights, collapsed skin transforms, or active post-skin deformations on that shape. Use numeric local deltas, convert eligible weights, or disable the conflicting post-deformation while authoring. Save a checkpoint before a large correction pass."
        ]
      }
    ],
    "pitfalls": [
      {
        "problem": "Sculpting asks me to pose first",
        "solution": "Move the driving bone toward the Full angle so influence is nonzero and useful."
      },
      {
        "problem": "The inverse edit is rejected",
        "solution": "Check for legacy spatial weights, collapsed skinning, cages/pins or other post-deformations. Numeric delta editing remains the alternative."
      }
    ],
    "limits": [
      "Correctives do not guarantee volume preservation or provide an arbitrary driver graph; point topology must remain valid."
    ],
    "related": [
      "weights",
      "fk-ik",
      "mesh-pins",
      "ik-targets"
    ]
  },
  {
    "id": "mesh-pins",
    "title": "Vector cages and deformation pins",
    "category": "Rig",
    "summary": "Add a fixed-footprint cage or a smooth radial pin adjustment after skeletal deformation.",
    "workspace": "Rig → Controls → Mesh / pins",
    "mode": "Both",
    "status": "Available",
    "image": "mesh",
    "caption": "Rig → Controls → Mesh / pins: the current tool panel and canvas context in Rig Lab 0.13.0.",
    "shortcuts": [],
    "steps": [
      "Select a vector shape and choose Add 3 × 3 cage or Add pin.",
      "For a cage, enable Show cage vertices and select a vertex. Enter Animate, then drag or edit its offsets.",
      "For a pin, set its name, enabled state and Radius, then animate its target X/Y.",
      "Insert explicit vertex/pin keys when Auto-key is off, and review the entire interval for folds or unexpected coverage."
    ],
    "properties": [
      {
        "name": "Add 3 × 3 cage",
        "value": "Selected vector shape",
        "effect": "Creates fixed triangle topology with nine persistent vertices around the shape."
      },
      {
        "name": "Show cage vertices",
        "value": "Viewport toggle",
        "effect": "Displays handles without changing exported artwork."
      },
      {
        "name": "Cage enabled",
        "value": "Boolean",
        "effect": "Includes/excludes the cage from evaluation."
      },
      {
        "name": "Vertex / X offset / Y offset",
        "value": "Layer-local vertex displacement",
        "effect": "Moves a chosen cage vertex; Animate edits its typed offset channel."
      },
      {
        "name": "Key selected vertex",
        "value": "Explicit current-frame key",
        "effect": "Establishes a vertex key regardless of Auto-key state."
      },
      {
        "name": "Pin name / Pin enabled",
        "value": "Text / Boolean",
        "effect": "Identifies and enables a radial deformation control."
      },
      {
        "name": "Radius",
        "value": "0.01–1,000,000 document units",
        "effect": "Sets the smooth radial influence footprint around the pin’s rest position."
      },
      {
        "name": "Pin X / Y / Key pin",
        "value": "Base document rig coordinates",
        "effect": "Moves/keys the pin target; animated root motion is accounted for."
      },
      {
        "name": "Delete cage / Delete pin",
        "value": "Control removal",
        "effect": "Removes that control and dependent animation, with normal Undo support."
      }
    ],
    "sections": [
      {
        "title": "Cages and pins solve different problems",
        "paragraphs": [
          "A cage interpolates vertex offsets within its rest triangles after skinning. Points outside that fixed rest footprint remain unchanged. It is appropriate for local contour adjustments, but moving artwork outside the cage coverage will not magically carry the cage with it.",
          "A pin applies a smooth radial displacement around a rest location. Its radius controls the affected area, and multiple pin contributions add from the same source point rather than depending on traversal order. The UI creates a pin for the selected vector shape."
        ]
      },
      {
        "title": "Review motion, not only valid endpoints",
        "paragraphs": [
          "Collapsed, inverted or nearly collapsed cage triangles are rejected. Valid keyframes do not guarantee every in-between is valid: aggressive Bezier overshoot can fold a triangle between keys. The evaluator reports an invalid sample and export aborts rather than producing an unchecked frame.",
          "Create controls in a stable setup, then animate offsets/targets with normal Auto-key rules. These controls retain source curve topology and are separate from Points rest edits. Raster images and UV textures are not supported by this vector cage."
        ]
      }
    ],
    "pitfalls": [
      {
        "problem": "A cage seems to stop affecting a moving part",
        "solution": "The rest footprint is fixed in layer space. Keep the evaluated artwork inside its coverage or use a more appropriate control."
      },
      {
        "problem": "Export fails between apparently good keys",
        "solution": "Check the sampled cage triangles and easing between those keys. Reduce offsets or overshoot."
      }
    ],
    "limits": [
      "Vector cages only; no arbitrary mesh topology editor, UV mapping or raster Smart Warp equivalent."
    ],
    "related": [
      "correctives",
      "weights",
      "keyframes",
      "curves",
      "perspective"
    ]
  },
  {
    "id": "ik-targets",
    "title": "Persistent IK targets",
    "category": "Rig",
    "summary": "Keep a connected chain solved toward a reusable, animatable endpoint with bounded stretch and explicit diagnostics.",
    "workspace": "Rig → Controls → IK targets",
    "mode": "Both",
    "status": "Available",
    "image": "ik",
    "caption": "Rig → Controls → IK targets: the current tool panel and canvas context in Rig Lab 0.13.0.",
    "shortcuts": [],
    "steps": [
      "Select the chain’s tip bone and choose an ancestor as the chain root. Ensure every joint is connected.",
      "Choose Pin chain tip here to create a goal at the current endpoint.",
      "Set its name, Enabled, Reverse bend preference, Maximum stretch and Iterations.",
      "In Animate, move the visible target or edit Target X/Y. Use Key target explicitly if Auto-key is off, then inspect any solver diagnostic."
    ],
    "properties": [
      {
        "name": "Chain root",
        "value": "Ancestor of selected tip",
        "effect": "Defines the connected 2–32-bone chain solved by this target."
      },
      {
        "name": "Pin chain tip here",
        "value": "Create control",
        "effect": "Uses the current endpoint as the initial goal rather than moving the rest skeleton."
      },
      {
        "name": "Name / Enabled",
        "value": "Text / Boolean",
        "effect": "Identifies the target and includes/excludes its solving."
      },
      {
        "name": "Reverse bend preference",
        "value": "Boolean",
        "effect": "Chooses the preferred bend hemisphere; authored joint limits take precedence."
      },
      {
        "name": "Maximum stretch",
        "value": "1–3",
        "effect": "Bounds uniform transient length scaling along the chain. 1 keeps rest lengths."
      },
      {
        "name": "Iterations",
        "value": "1–128",
        "effect": "Limits coordinate-descent refinement for longer or constrained chains."
      },
      {
        "name": "Target X / Y",
        "value": "Base document rig coordinates",
        "effect": "Defines the goal; root motion and viewport conversion are accounted for."
      },
      {
        "name": "Key target",
        "value": "Explicit current-frame position key",
        "effect": "Works independently of Auto-key; ordinary changes otherwise follow Auto-key rules."
      },
      {
        "name": "Delete target",
        "value": "Control removal",
        "effect": "Removes the persistent solver control and dependent target tracks."
      }
    ],
    "sections": [
      {
        "title": "A goal is a control, not a rest-bone edit",
        "paragraphs": [
          "The solver produces disposable pose angles and transient length scales while retaining the authored rest skeleton. Move the goal for hands or feet that should remain pinned while you adjust other controls. FK angle edits on the driven chain can be overwritten by the solver; the bone inspector directs you to the target.",
          "Limits and bend preferences can prevent an exact reach. A residual above 0.1 document units is reported as a constrained or unreached goal. Increasing iterations can refine a difficult chain, but it is not a guarantee of a global optimum."
        ]
      },
      {
        "title": "Keep solver ownership clear",
        "paragraphs": [
          "Independent chains are supported. Enabled IK chains cannot share bones or form the restricted ancestry dependencies that would create order-dependent solving. Disable/delete a conflicting target before creating another controller for the same chain.",
          "Set stretch conservatively and review weighted artwork at extended poses. A target’s key moves the goal; it does not add a permanently longer rest bone. Save/recovery and Undo retain the target, settings and position track."
        ]
      }
    ],
    "pitfalls": [
      {
        "problem": "Creating the target is rejected",
        "solution": "Check root/tip ancestry, connected heads, positive bone lengths, chain size, and overlap with enabled IK targets."
      },
      {
        "problem": "The hand misses the target",
        "solution": "Read diagnostics, check angle limits and reach, then adjust bend preference, permitted stretch or iteration bound."
      }
    ],
    "limits": [
      "No general constraint network, overlapping enabled chains, zero-length control bones, or animated parent switching."
    ],
    "related": [
      "skeleton",
      "fk-ik",
      "binding",
      "correctives",
      "keyframes"
    ]
  },
  {
    "id": "switches",
    "title": "Switch layers and alternate drawings",
    "category": "Rig",
    "summary": "Choose exactly one direct child of a group, or none, and key discrete changes for mouths, hands and view substitutions.",
    "workspace": "Rig → Controls → Switches; Animate → Actions → Switches",
    "mode": "Both",
    "status": "Available",
    "image": "switches",
    "caption": "Rig → Controls → Switches; Animate → Actions → Switches: the current tool panel and canvas context in Rig Lab 0.13.0.",
    "shortcuts": [],
    "steps": [
      "Put alternative drawings in one named group and select that group in Layers.",
      "Choose Make selected group a switch.",
      "In Setup choose the default child. In Animate seek to a frame and choose the child for that moment.",
      "Review changes by stepping across their frames; use None for no active child, or Remove switch behavior to restore an ordinary group."
    ],
    "properties": [
      {
        "name": "Make selected group a switch",
        "value": "Selected group",
        "effect": "Creates switch behavior without merging the child artwork."
      },
      {
        "name": "Child selector",
        "value": "One direct child or None",
        "effect": "Chooses the only child permitted by this switch at the evaluated sample."
      },
      {
        "name": "Setup selection",
        "value": "Saved default",
        "effect": "Defines the group’s base choice when no animation overrides it."
      },
      {
        "name": "Animate selection",
        "value": "Explicit Step choice key",
        "effect": "Choosing a different child inserts a discrete key at the current frame."
      },
      {
        "name": "Remove switch behavior",
        "value": "Group control removal",
        "effect": "Removes switching and its dependent behavior, retaining the artwork through normal command semantics."
      },
      {
        "name": "Child visibility / parent visibility",
        "value": "Existing layer state",
        "effect": "Switch choice does not override a hidden ancestor or make an independently hidden child visible."
      }
    ],
    "sections": [
      {
        "title": "Plan a discrete substitution",
        "paragraphs": [
          "Use switches for an open/closed mouth, hand shape, blink or front/side drawing choice. The change happens at a keyed frame; it does not interpolate the contours between alternatives. A thoughtfully named group makes the timeline’s choice channel easier to understand.",
          "The source alternatives remain ordinary child layers/groups with their own vector artwork and transforms. Select a child in Layers to edit it. Avoid confusing a switch group with a drawing-exposure layer: a group cannot own both selection mechanisms."
        ]
      },
      {
        "title": "Integrate switches with other animation",
        "paragraphs": [
          "Switch channels require Step interpolation, so an in-between frame continues showing the current choice until the next key. Mouth-cue workflows may apply their own evaluated choices after existing control/drawing evaluation; inspect cues if a manual mouth choice seems overridden.",
          "Ordinary visibility, masking and parent state still apply after you choose a child. Choosing a hidden alternative can therefore produce an empty result. These group choices, their keys and child identities are included in saved projects and recovery."
        ]
      }
    ],
    "pitfalls": [
      {
        "problem": "I expected the shape to morph",
        "solution": "A switch is a discrete substitution. Add intermediate drawings and keys, or use supported point/deformation animation for an actual continuous change."
      },
      {
        "problem": "The selected alternative stays invisible",
        "solution": "Check the child eye, parent visibility/opacity and mask state. A switch does not override those states."
      }
    ],
    "limits": [
      "No automatic shape interpolation. Drawing exposures and switch behavior cannot coexist on the same group."
    ],
    "related": [
      "exposures",
      "lip-sync",
      "turning",
      "keyframes",
      "layers"
    ]
  }
];
