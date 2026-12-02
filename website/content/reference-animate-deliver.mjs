export default [
  {
    "id": "timeline",
    "title": "The timeline and playback",
    "category": "Animate",
    "summary": "Understand where motion lives, how to seek, and what the transport changes.",
    "workspace": "Animate → bottom Timeline",
    "mode": "Animate",
    "status": "Available",
    "image": "timeline",
    "caption": "The docked timeline shows channel rows, frame positions, key diamonds, playback and Auto-key.",
    "shortcuts": [
      "Space",
      "Left / Right",
      "Shift + Left / Right",
      "Home / End"
    ],
    "steps": [
      "Switch to Animate mode. Read the current frame and Auto-key state before editing.",
      "Click or drag the ruler to seek; use the frame field for an exact integer frame.",
      "Choose All channels or Selected object to reduce the list, then select a channel row.",
      "Use playback and Loop to review the shot, or switch to Curves to refine a selected numeric segment."
    ],
    "properties": [
      {
        "name": "Frame",
        "value": "Integer shot frame",
        "effect": "Seeks without creating keys. The displayed value is a frame number, not elapsed seconds."
      },
      {
        "name": "First / Previous / Next / Last",
        "value": "Transport controls",
        "effect": "Move to the shot boundaries or step by one frame; Shift-arrow steps ten."
      },
      {
        "name": "Play / Loop",
        "value": "Playback state",
        "effect": "Play samples animation in Animate mode. Loop wraps within In to Out; it does not duplicate keys."
      },
      {
        "name": "Auto-key",
        "value": "On / Off",
        "effect": "Controls whether supported edits can create keys. Seeking and selecting never author keys."
      },
      {
        "name": "All channels / Selected object",
        "value": "Row filter",
        "effect": "Filters the visible rows to the selected layer or bone. Hidden rows and their keys still exist."
      },
      {
        "name": "Keyframes / Curves",
        "value": "Timeline view",
        "effect": "Changes the dock presentation, preserving authored data and key selection."
      },
      {
        "name": "Shot settings",
        "value": "Range, rate and canvas",
        "effect": "Opens the shot dialog. Out is exclusive, and the rate defines seconds per frame."
      }
    ],
    "sections": [
      {
        "title": "Read the frame before posing",
        "paragraphs": [
          "A row describes one property: for example a bone angle, a layer position, or a camera zoom. Diamonds mark authored values; the playhead marks the sample being viewed. The artwork between diamonds is evaluated from interpolation rather than a separate stored pose.",
          "The bottom dock can be resized. Long channel lists scroll vertically. Project tabs retain independent current frame and viewport state, so changing a workspace is different from switching to another project."
        ]
      },
      {
        "title": "Playback and output",
        "paragraphs": [
          "At 24 fps, frames 0–119 occupy five seconds. The playback clock may skip display frames if rendering is slow, while image export still samples every requested integer frame. Enable Sound on playback in Audio for the Mac audio preview; verify timing in the rendered movie as well."
        ]
      }
    ],
    "pitfalls": [
      {
        "problem": "The timeline is empty.",
        "solution": "Insert pose keys with K, use Key transforms here for a layer, or add a supported layer channel in Properties."
      },
      {
        "problem": "A channel disappeared after filtering.",
        "solution": "Select All channels; filtering never removes tracks."
      }
    ],
    "limits": [
      "No layer/bone channel folders, box selection or full multitrack audio editing are implemented yet.",
      "Playback feel and device audio synchronization still need physical acceptance."
    ],
    "related": [
      "keyframes",
      "curves",
      "shot",
      "audio",
      "projects"
    ]
  },
  {
    "id": "keyframes",
    "title": "Keys, Auto-key and retiming",
    "category": "Animate",
    "summary": "Record poses and properties, change timing, and preserve existing keys when moving or duplicating.",
    "workspace": "Animate → Properties and Timeline → Key actions",
    "mode": "Animate",
    "status": "Available",
    "image": "timeline",
    "caption": "Keyframe diamonds and Key actions work on authored channels; the example shows position, rotation and scale tracks.",
    "shortcuts": [
      "K",
      "Shift + click",
      "Alt + drag",
      "Delete / Backspace",
      "Escape"
    ],
    "steps": [
      "Seek to a frame and decide whether Auto-key should create new keys.",
      "Use K for the complete skeleton pose, Key transforms here for a selected layer, or Key channel here for the active property.",
      "Click a key and Shift-click more keys. Drag the selection to retime, or Alt-drag to duplicate it.",
      "For exact changes, enter Offset in Key actions and choose Move by offset or Duplicate by offset. Review the entire shot before saving."
    ],
    "properties": [
      {
        "name": "Auto-key on",
        "value": "Create or update",
        "effect": "A supported edit writes changed property keys. A newly created track also receives a base-value anchor at shot In when the first edit is later."
      },
      {
        "name": "Auto-key off",
        "value": "Existing frame keys required",
        "effect": "An edit updates keys already present at this frame. Missing affected keys block the edit; explicit key buttons can insert them."
      },
      {
        "name": "Snap",
        "value": "1–120 frames",
        "effect": "Sets the frame grid used for key dragging. It does not snap artwork positions."
      },
      {
        "name": "Offset",
        "value": "Signed frame count",
        "effect": "Applies an exact retiming or duplication distance to selected keys."
      },
      {
        "name": "Interpolation",
        "value": "Step / Linear / Smooth / Bézier",
        "effect": "Changes how selected keys lead toward the following key. Visibility and switch choices require Step."
      },
      {
        "name": "Delete keys",
        "value": "Selected diamonds",
        "effect": "Removes keys, not the layer. Removing the last key removes the empty track and restores the base property."
      }
    ],
    "sections": [
      {
        "title": "What gets keyed",
        "paragraphs": [
          "K records skeleton pose channels, not every property in the scene. Use a layer’s transform key button for position, rotation and scale, and the active channel’s button for color, visibility or other supported values. With Auto-key off, a pivot-based rotation may require both rotation and position keys because keeping the pivot fixed compensates translation."
        ]
      },
      {
        "title": "Retiming without overwriting",
        "paragraphs": [
          "Moving or duplicating several keys is atomic: a destination collision in a track rejects the operation, rather than replacing another key or moving half the selection. Keys outside a shortened shot remain stored and reappear if you expand the range. A pointer retime is one undo entry; Escape cancels the active drag. Angles can retain multiple revolutions with Unwrapped rotation."
        ]
      }
    ],
    "pitfalls": [
      {
        "problem": "My pose will not change with Auto-key off.",
        "solution": "Insert the required keys at this frame or enable Auto-key. Read the inspector’s message for the affected property."
      },
      {
        "problem": "A retime is rejected.",
        "solution": "Check for existing keys at the destination or negative/out-of-range frames, then choose a different offset."
      }
    ],
    "limits": [
      "Frame positions are whole-number edit locations below 1,000,000. Fractional evaluation exists internally but this editor does not expose subframe key placement."
    ],
    "related": [
      "timeline",
      "curves",
      "move",
      "rotate",
      "scale",
      "shot"
    ]
  },
  {
    "id": "curves",
    "title": "Curves and easing",
    "category": "Animate",
    "summary": "Shape the pace between two keys using interpolation and normalized Bézier handles.",
    "workspace": "Timeline → Curves",
    "mode": "Animate",
    "status": "Available",
    "image": "curves",
    "caption": "The curve dock presents the selected segment, component selector, numerical handle fields and draggable handles.",
    "shortcuts": [
      "Escape",
      "Cmd + Z"
    ],
    "steps": [
      "Create at least two keys on a numeric channel and select its timeline row.",
      "Select the segment’s first key, or seek inside the segment, then open Curves.",
      "Choose a component when the channel contains X/Y coordinates or RGBA color.",
      "Use Bézier handles, edit the Out/In fields or drag the amber handles; preview both the segment and its neighbors."
    ],
    "properties": [
      {
        "name": "Segment",
        "value": "First frame to next frame",
        "effect": "Identifies the outgoing interval being edited. A key owns the interpolation toward its next key."
      },
      {
        "name": "Component",
        "value": "Value / X / Y / R / G / B / A",
        "effect": "Chooses the value component displayed. The normalized easing belongs to the segment, rather than a separate independent timing curve for each component."
      },
      {
        "name": "Out time",
        "value": "0 to In time",
        "effect": "Places the first Bézier handle horizontally in normalized segment time."
      },
      {
        "name": "Out value",
        "value": "−4 to 5",
        "effect": "Sets the outgoing normalized value handle. Beyond the 0–1 endpoint range can produce anticipation or overshoot."
      },
      {
        "name": "In time",
        "value": "Out time to 1",
        "effect": "Places the incoming handle and preserves ordered time handles."
      },
      {
        "name": "In value",
        "value": "−4 to 5",
        "effect": "Controls arrival toward the next key; channel validation still bounds properties such as opacity, zoom and positive scale."
      },
      {
        "name": "Use Bézier handles",
        "value": "Apply current handles",
        "effect": "Converts the chosen outgoing segment to Bézier interpolation."
      }
    ],
    "sections": [
      {
        "title": "Easing is timing, not a motion path",
        "paragraphs": [
          "The upper curve is normalized from segment start to end. The accompanying value presentation follows the actual channel component. This is not a spatial spline editor: moving a layer along an arc requires coordinated X/Y keys or a path follower. Linear has constant normalized speed; Smooth eases in and out; Step holds until the next key."
        ]
      },
      {
        "title": "Overshoot and undo",
        "paragraphs": [
          "Numeric handle edits and pointer drags use normal history. Escape cancels an active handle gesture. Different channel types have different allowed values: opacity remains 0–1 and scale remains positive, so a dramatic normalized ease may be clamped. Camera near-limit or invalid deformation samples can still reject an edit or stop an export."
        ]
      }
    ],
    "pitfalls": [
      {
        "problem": "No curve appears.",
        "solution": "Select a numeric timeline channel containing at least two keys."
      },
      {
        "problem": "The handles do not change a switch.",
        "solution": "Switches and visibility are discrete Step channels; choose an angle, scalar, vector or color track."
      }
    ],
    "limits": [
      "The current dock edits one chosen outgoing segment; it is not a full multi-channel curve canvas with box selection."
    ],
    "related": [
      "timeline",
      "keyframes",
      "path-follow",
      "camera"
    ]
  },
  {
    "id": "shot",
    "title": "Shot range, frame rate and canvas",
    "category": "Animate",
    "summary": "Define the exact frame interval, duration and working dimensions before animating or exporting.",
    "workspace": "Timeline → Shot settings icon",
    "mode": "Both",
    "status": "Available",
    "image": "shot",
    "caption": "The shot settings dialog contains In/Out, the rational rate and canvas width/height.",
    "shortcuts": [],
    "steps": [
      "Open Shot settings from the settings icon on the right of the timeline.",
      "Set In and exclusive Out. For five seconds at 24 fps, use In 0 and Out 120.",
      "Set the frame-rate numerator and denominator; use 24000 / 1001 only when that rate is required.",
      "Set canvas width and height, then apply the dialog and review framing and procedural motion."
    ],
    "properties": [
      {
        "name": "In",
        "value": "First included frame",
        "effect": "Sets the start of playback and default export. It is also the restart point for spring/body simulation."
      },
      {
        "name": "Out",
        "value": "First excluded frame",
        "effect": "Frame Out is not rendered. 0–120 contains 120 frames ending at 119."
      },
      {
        "name": "FPS numerator / denominator",
        "value": "Rational rate, 1–240 fps",
        "effect": "Defines seconds per frame precisely. Changing rate keeps key frame numbers, changing their duration in seconds."
      },
      {
        "name": "Width / Height",
        "value": "1–4096 pixels",
        "effect": "Changes the canvas dimensions used for the shot and default output; it does not resample editable paths into a bitmap."
      },
      {
        "name": "Apply",
        "value": "One authored change",
        "effect": "Commits range, rate and canvas settings through undo. Cancel leaves the project unchanged."
      }
    ],
    "sections": [
      {
        "title": "Plan timing before detailed keys",
        "paragraphs": [
          "A walk keyed every six frames lasts differently at 24 and 30 fps. Set the rate before synchronization work. Trimming the shot hides off-range keys from normal playback but does not delete them; expand the range to recover their context. You can override the output range and dimensions for one export without rewriting the shot defaults."
        ]
      },
      {
        "title": "Review consequences",
        "paragraphs": [
          "Moving In restarts fixed-step springs and physics, so their motion can change even when the visible keys have not moved. Reference video retains duration in seconds when rate changes, subject to whole-frame boundaries, and existing tracking analyses become stale when their timing signature changes. Camera composition also depends on canvas center, so inspect the scene after resizing. Saves and recovery retain these authored settings."
        ]
      }
    ],
    "pitfalls": [
      {
        "problem": "My last pose is missing from export.",
        "solution": "Out is exclusive. If a pose is at frame 120, set Out to at least 121 to include it."
      },
      {
        "problem": "My dynamics changed after trimming.",
        "solution": "Their simulation begins at In; bake a supported range when you need to retain the previous result."
      }
    ],
    "limits": [
      "An image-sequence job is limited to 10,000 frames; procedural simulation has a separate 60-second-from-In limit.",
      "Canvas size changes do not provide a print-layout or automatic character-reflow system."
    ],
    "related": [
      "timeline",
      "keyframes",
      "image-export",
      "video-export",
      "video-reference",
      "springs"
    ]
  },
  {
    "id": "motion-curver",
    "title": "Curve deformer",
    "category": "Animate",
    "summary": "Bend one vector shape along a four-knot cubic while controlling length and normal width.",
    "workspace": "Rig → Deform → Deform, or Animate → Motion → Deform",
    "mode": "Both",
    "status": "Available",
    "image": "motion-deform",
    "caption": "The Deform tab exposes curve and perspective control creation; selecting a curve reveals its knot settings.",
    "shortcuts": [
      "Escape",
      "Cmd + Z"
    ],
    "steps": [
      "Select a vector shape in Layers and choose Add curve deformer.",
      "In Setup, adjust its four knots to establish the default bend and choose length/width behavior.",
      "In Animate, seek to a frame and drag a knot in World view or edit its coordinates; enable Auto-key or insert knot keys.",
      "Scrub between poses, inspect the silhouette and export a test frame before relying on a strong bend."
    ],
    "properties": [
      {
        "name": "Enabled",
        "value": "On / Off",
        "effect": "Applies or bypasses this controller without deleting its defaults or keys."
      },
      {
        "name": "Fit curve length",
        "value": "On / Off",
        "effect": "Fits the straight rest-axis length onto the full curve. Disable it to preserve travel distance instead of stretching to fit."
      },
      {
        "name": "Normal width",
        "value": "0.01–10",
        "effect": "Scales displacement across the curve’s normal direction; smaller values narrow the bent artwork."
      },
      {
        "name": "Knot 1–4",
        "value": "Local X/Y coordinates",
        "effect": "Defines the cubic endpoints and control points. These are shape-local units, not camera pixels."
      },
      {
        "name": "Key knot",
        "value": "Explicit animated key",
        "effect": "Keys that knot at the current frame even when Auto-key is off; ordinary edits follow Auto-key rules."
      }
    ],
    "sections": [
      {
        "title": "Choose a useful source shape",
        "paragraphs": [
          "A curver maps a straight rest axis onto a curve. A ribbon, tail or flexible strip is easier to control than an already complicated silhouette. It affects one vector shape, so several separate shapes need separate controllers or an alternative cage/rig workflow. The four visible handles edit the map; they are not new anchors in the source path."
        ]
      },
      {
        "title": "Combining deformations",
        "paragraphs": [
          "The curve map is applied after skinning and cage deformation, before a perspective quad and pins. This order matters when multiple controllers are enabled: inspect the combined pose rather than adjusting each map in isolation. Setup changes defaults, while Animate writes ordinary knot tracks that save, recover and export with the project. Curver parameters already have editable keys; they do not need the simulation bake action."
        ]
      }
    ],
    "pitfalls": [
      {
        "problem": "The bend seems detached from the pointer.",
        "solution": "Switch to World view for deformer handles and check the selected shape and its parent transforms."
      },
      {
        "problem": "The shape pinches or stretches unexpectedly.",
        "solution": "Check Fit curve length, Normal width and the cubic’s direction; reduce the bend before adding more deformation."
      }
    ],
    "limits": [
      "Vector artwork only; there is no raster curver or automatic centerline extraction.",
      "The renderer uses bounded curve sampling and subdivision; extreme zooms or sharp bends can reveal approximation."
    ],
    "related": [
      "mesh-pins",
      "perspective",
      "points",
      "curves",
      "binding"
    ]
  },
  {
    "id": "perspective",
    "title": "Perspective quad",
    "category": "Animate",
    "summary": "Warp a vector or PNG layer into a convex four-corner shape for signs, cards and perspective effects.",
    "workspace": "Rig → Deform → Deform, or Animate → Motion → Deform",
    "mode": "Both",
    "status": "Available",
    "image": "motion-deform",
    "caption": "The Deform tab includes Add perspective quad; a selected quad exposes its ordered corner coordinates.",
    "shortcuts": [
      "Escape",
      "Cmd + Z"
    ],
    "steps": [
      "Select one vector shape or image layer and choose Add perspective quad.",
      "Use Setup to establish the default four corners in the layer’s local space.",
      "Keep the order top left, top right, bottom right, bottom left. In Animate, create corner keys or use Auto-key while dragging handles in World view.",
      "Check the middle of each transition as well as the endpoints; export a frame to inspect raster sampling."
    ],
    "properties": [
      {
        "name": "Enabled",
        "value": "On / Off",
        "effect": "Bypasses the warp while retaining its source artwork and corner keys."
      },
      {
        "name": "Corner 1–4",
        "value": "Local X/Y pairs",
        "effect": "Maps the source rectangle to the target quad. Corner order must remain consistent and convex."
      },
      {
        "name": "Key corner",
        "value": "Explicit key per corner",
        "effect": "Stores the selected corner at the current frame; coordinates become ordinary vector tracks."
      },
      {
        "name": "Source rectangle",
        "value": "Established from the selected artwork",
        "effect": "Defines the region mapped by the quad. Points outside the original map region retain their own handling rather than creating a general 3D surface."
      }
    ],
    "sections": [
      {
        "title": "Create the illusion of depth",
        "paragraphs": [
          "Narrowing one side of a card gives a perspective cue. The artwork remains a flat layer; there is no thickness, hidden back face, lighting model or camera yaw/pitch. Use alternate drawings or a switch group for a reverse side rather than expecting the quad to reveal one automatically."
        ]
      },
      {
        "title": "Keying and image quality",
        "paragraphs": [
          "Quad corners use the same Auto-key policy, undo and save/recovery as other numeric channels. A crossed, concave or collapsed quad is invalid. Even when two poses are valid, interpolation between them can become invalid, so preview the full range. Raster artwork is inverse-mapped into a temporary premultiplied image with bilinear sampling before display/export. Scaling far beyond that sampling resolution does not create new image detail."
        ]
      }
    ],
    "pitfalls": [
      {
        "problem": "A corner edit is rejected.",
        "solution": "Restore convex order, separate overlapping corners, and avoid passing one edge through another."
      },
      {
        "problem": "The exported animation stops mid-shot.",
        "solution": "Find the failing in-between frame; adjust its corner keys or easing to keep every sampled quad valid."
      }
    ],
    "limits": [
      "Only vector paths and PNG image layers are supported; this is not a raster mesh, 3D modeler or true layer pitch/yaw rotation.",
      "Projected raster bounds are limited to 4096 layer pixels per side."
    ],
    "related": [
      "motion-curver",
      "turning",
      "switches",
      "camera",
      "raster-import"
    ]
  },
  {
    "id": "alternate-rigs",
    "title": "Alternate rig branches",
    "category": "Animate",
    "summary": "Capture discrete artwork branches with pose defaults and bindings, then select them over time.",
    "workspace": "Animate → Motion → Rigs / shapes",
    "mode": "Both",
    "status": "Available",
    "image": "motion-rigs",
    "caption": "The Rigs / shapes tab contains the Rig group and Branch selectors and capture actions.",
    "shortcuts": [
      "Escape",
      "Cmd + Z"
    ],
    "steps": [
      "Prepare a group with direct-child artwork branches that use the existing shared skeleton.",
      "Choose Rig group and Branch, pose the skeleton as needed, and choose New alternate rig.",
      "For another branch, choose Capture / update branch to store that branch’s current pose defaults and Setup bindings.",
      "In Animate, select Active branch and key the choice. Review ordinary bone tracks that may override captured defaults."
    ],
    "properties": [
      {
        "name": "Rig group",
        "value": "Existing group",
        "effect": "Owns the alternate branch controller; it cannot also be a switch or drawing layer."
      },
      {
        "name": "Branch",
        "value": "Direct child",
        "effect": "Identifies the subtree whose bindings and current evaluated pose are captured."
      },
      {
        "name": "Capture / update branch",
        "value": "Replace that capture",
        "effect": "Records the currently evaluated pose plus the branch’s Setup bindings; it is an authored undoable edit."
      },
      {
        "name": "Enabled",
        "value": "On / Off",
        "effect": "Controls whether the captured branch system gates visibility and supplies defaults."
      },
      {
        "name": "Active branch",
        "value": "Captured child / None",
        "effect": "Chooses the visible captured branch. In Animate this is a discrete Step channel."
      },
      {
        "name": "Key active branch",
        "value": "Explicit Step key",
        "effect": "Stores the branch selection at this frame."
      },
      {
        "name": "Remove captured branch",
        "value": "Selected capture",
        "effect": "Removes the capture; it is different from deleting the original artwork layer."
      }
    ],
    "sections": [
      {
        "title": "Defaults versus animation",
        "paragraphs": [
          "A captured branch can hold a useful front or side configuration, but it does not create an unrelated skeleton. All branches share the document’s bone hierarchy. Shot and action bone channels are applied after captured pose defaults, so an existing angle track may deliberately override the pose stored in a branch. This is useful for a repeated pose with different artwork, but requires testing when starting a turn."
        ]
      },
      {
        "title": "Keep transitions deliberate",
        "paragraphs": [
          "Branch choice is held rather than interpolated. Plan a frame where one design changes to the next, using pose, silhouette, scale or a smear drawing to make the change feel continuous. Copies remap internal references; deletion prunes invalid captures and choice keys, and undo restores them. Save the project to retain captures and their stable identities."
        ]
      }
    ],
    "pitfalls": [
      {
        "problem": "Changing branch does not change a keyed bone pose.",
        "solution": "Inspect ordinary bone/action channels; they override captured pose defaults."
      },
      {
        "problem": "The group cannot become an alternate rig.",
        "solution": "Check that it is not already configured as a switch or drawing layer, and that the branch is its direct child."
      }
    ],
    "limits": [
      "No independent skeleton per branch or interpolation between captured rigs.",
      "This is a discrete alternate-branch workflow, not a true 3D turn."
    ],
    "related": [
      "turning",
      "switches",
      "actions",
      "skeleton",
      "keyframes"
    ]
  },
  {
    "id": "booleans",
    "title": "Boolean vector shapes",
    "category": "Animate",
    "summary": "Combine two closed sibling shapes without destroying their editable source geometry.",
    "workspace": "Animate → Motion → Rigs / shapes",
    "mode": "Both",
    "status": "Available",
    "image": "motion-rigs",
    "caption": "The Rigs / shapes tab provides Shape A, Shape B, operation selection and Create combined result.",
    "shortcuts": [
      "Escape",
      "Cmd + Z"
    ],
    "steps": [
      "Prepare two closed vector shapes under the same parent.",
      "Choose Shape A and Shape B, then Union, Intersection, Difference or Xor.",
      "Choose Create combined result and inspect the new output; adjust the sources to change the live result.",
      "When a static editable path is needed, select the combination and choose Convert current result to editable path at the desired frame."
    ],
    "properties": [
      {
        "name": "Shape A / Shape B",
        "value": "Closed sibling paths",
        "effect": "Supplies ordered inputs. Distinct source layers must share the output’s parent/plane."
      },
      {
        "name": "Union",
        "value": "A or B",
        "effect": "Keeps the combined filled area of both shapes."
      },
      {
        "name": "Intersection",
        "value": "A and B",
        "effect": "Keeps only their overlapping filled area."
      },
      {
        "name": "Difference",
        "value": "A minus B",
        "effect": "Subtracts the second shape from the first; swapping A/B changes the result."
      },
      {
        "name": "Xor",
        "value": "A or B, excluding overlap",
        "effect": "Keeps the non-overlapping regions."
      },
      {
        "name": "Hide source layers in Animate",
        "value": "On / Off",
        "effect": "Hides the input artwork in animation while retaining editable sources."
      },
      {
        "name": "Enabled",
        "value": "On / Off",
        "effect": "Enables the generated result; disabling hides the generated output."
      },
      {
        "name": "Convert current result to editable path",
        "value": "Current frame only",
        "effect": "Creates a static ordinary vector result; it is not an animated topology bake."
      }
    ],
    "sections": [
      {
        "title": "Source-first editing",
        "paragraphs": [
          "The generated layer copies its initial paint from the first source. Source geometry remains editable and can have supported deformation. Treat the result as computed artwork: if you need to change its contour directly, convert the current result first. Shared parent and plane rules keep camera/depth and compositing behavior coherent."
        ]
      },
      {
        "title": "Dependencies and history",
        "paragraphs": [
          "Deleting a generated result restores ordinary source visibility. Deleting an input also removes dependent generated results, because their inputs no longer exist. Undo restores the complete relationship. A locked result protects dependent deletion. Combinations are stored with the project, while the polygonal result is computed during evaluation and rendering."
        ]
      }
    ],
    "pitfalls": [
      {
        "problem": "Creation fails despite visible overlap.",
        "solution": "Check that both inputs are closed vector paths, are distinct siblings and share a plane configuration."
      },
      {
        "problem": "I cannot add a deformer to the output.",
        "solution": "Deform the source paths, or convert the current result to ordinary editable artwork first."
      }
    ],
    "limits": [
      "Polygonal, bounded output rather than exact editable Bézier Boolean contours.",
      "No nested combination feedback, skinning, point keys, cages, pins, curvers, quads, boil or position drivers on a live generated output."
    ],
    "related": [
      "points",
      "compositing",
      "multiplane",
      "motion-curver"
    ]
  },
  {
    "id": "path-follow",
    "title": "Follow a path",
    "category": "Animate",
    "summary": "Move a layer along a guide and optionally align it to the guide tangent.",
    "workspace": "Animate → Motion → Motion",
    "mode": "Both",
    "status": "Available",
    "image": "motion-path",
    "caption": "The Motion tab offers a Path guide selector, Follow path and selected-controller properties.",
    "shortcuts": [
      "Escape",
      "Cmd + Z"
    ],
    "steps": [
      "Create a guide vector path and place the target artwork as its sibling.",
      "Select the target layer, choose Path guide and click Follow path.",
      "Set Setup progress/offset/orientation. In Animate, key Progress between 0 and 1 to travel along the guide.",
      "Use Bake motion to editable keys for an independent editable result, then inspect the full shot because baking disables the driver globally."
    ],
    "properties": [
      {
        "name": "Path guide",
        "value": "Sibling vector path",
        "effect": "Supplies the flattened arc-length route; target and guide must have the same parent."
      },
      {
        "name": "Enabled",
        "value": "On / Off",
        "effect": "Makes the follower own evaluated position. Disabling restores ordinary position-track behavior."
      },
      {
        "name": "Progress",
        "value": "0–1",
        "effect": "Selects distance along the path. Equal progress changes cover approximately equal path distance."
      },
      {
        "name": "Align to tangent",
        "value": "On / Off",
        "effect": "Adds path orientation to the target’s authored/animated linear transform."
      },
      {
        "name": "Wrap progress at 1",
        "value": "On / Off",
        "effect": "Wraps the terminal progress back to the start for a loop."
      },
      {
        "name": "Offset",
        "value": "Parent-space X/Y",
        "effect": "Adds displacement in the target and guide’s shared parent coordinates."
      },
      {
        "name": "Angle (radians)",
        "value": "Additional orientation",
        "effect": "Offsets tangent alignment; this field is in radians, unlike the layer rotation field’s degree display."
      },
      {
        "name": "Key progress",
        "value": "Explicit current-frame key",
        "effect": "Creates or updates progress independently of the Auto-key toggle."
      },
      {
        "name": "Bake [In,Out)",
        "value": "1–600 frames",
        "effect": "Writes ordinary position and unwrapped rotation keys and disables the follower."
      }
    ],
    "sections": [
      {
        "title": "Guide motion and artwork motion",
        "paragraphs": [
          "The follower owns the target position while enabled, so dragging a normal position field is not the way to shift its trajectory. Edit the guide, Offset or Progress instead. Tangent alignment composes with the target’s own linear transform, making a pre-rotated arrow or vehicle retain its authored orientation offset."
        ]
      },
      {
        "title": "Timing and baking",
        "paragraphs": [
          "Key progress at two frames to establish travel time, then use easing to change acceleration along the same route. Bake samples integer frames and installs one reversible result. In-between interpolation after baking approximates procedural subframes; existing keys or endpoint holds apply outside the baked interval. Save before converting a long motion study."
        ]
      }
    ],
    "pitfalls": [
      {
        "problem": "Nothing moves when I drag the layer.",
        "solution": "The enabled follower drives position. Change Progress/Offset or disable it."
      },
      {
        "problem": "The target jumps at the end.",
        "solution": "Check Wrap progress at 1 and whether the guide actually has matching endpoints."
      }
    ],
    "limits": [
      "No follower chains or nested position drivers.",
      "The guide is flattened and arc-length sampled, so it is an approximation of the source curve."
    ],
    "related": [
      "curves",
      "keyframes",
      "physics",
      "move",
      "shot"
    ]
  },
  {
    "id": "springs",
    "title": "Bone angular dynamics",
    "category": "Animate",
    "summary": "Add controlled follow-through to a bone using a damped angular spring.",
    "workspace": "Animate → Motion → Motion",
    "mode": "Both",
    "status": "Available",
    "image": "motion-path",
    "caption": "The Motion tab includes Spring bone and Add angular dynamics alongside other procedural controls.",
    "shortcuts": [
      "Escape",
      "Cmd + Z"
    ],
    "steps": [
      "Select a non-IK bone with a useful rest angle and authored pose targets.",
      "Choose it in Spring bone and click Add angular dynamics.",
      "Adjust stiffness, damping, inertia and angular gravity, then scrub from shot In through the result.",
      "Bake a supported range to ordinary angle keys if the motion should become manually editable."
    ],
    "properties": [
      {
        "name": "Spring bone",
        "value": "Existing bone",
        "effect": "Chooses the owner of the angular simulation."
      },
      {
        "name": "Enabled",
        "value": "On / Off",
        "effect": "Applies or bypasses the spring while retaining its parameters."
      },
      {
        "name": "Stiffness",
        "value": "0–400",
        "effect": "Pulls the simulated angle toward the authored target. Larger values return more quickly and can increase oscillation."
      },
      {
        "name": "Damping",
        "value": "0–80",
        "effect": "Reduces oscillation. Too little can keep a bone swinging; more damping settles it sooner."
      },
      {
        "name": "Parent inertia",
        "value": "0–2",
        "effect": "Controls response to the parent’s angular acceleration rather than recursively coupling spring solutions."
      },
      {
        "name": "Angular gravity",
        "value": "−20 to 20",
        "effect": "Adds an angular gravity influence; the sign changes its tendency."
      },
      {
        "name": "Bake [In,Out)",
        "value": "1–600 frames",
        "effect": "Samples into ordinary bone-angle keys and disables the selected driver."
      }
    ],
    "sections": [
      {
        "title": "Targets and follow-through",
        "paragraphs": [
          "A spring responds to the authored pose and parent motion; it is not a free-floating chain solver. Start with a mild target animation before turning dynamics on, then tune one parameter at a time. Existing bone angle limits still constrain the evaluated result. Use it for a small secondary accent such as a leaf, antenna or loose piece rather than expecting automatic whole-character balance."
        ]
      },
      {
        "title": "Deterministic playback",
        "paragraphs": [
          "Simulation replays from shot In at a fixed 120 Hz, so random seeking and export use the same motion calculation. Moving In restarts the motion from its defaults. Settings are global authored parameters, not per-frame spring-setting tracks. Baking writes one reversible result; disabling the driver affects the whole shot, including outside the bake range. Review that range before saving."
        ]
      }
    ],
    "pitfalls": [
      {
        "problem": "The bone cannot receive dynamics.",
        "solution": "IK chains and their ancestors are excluded; choose a separate secondary bone or disable/restructure the conflicting IK control."
      },
      {
        "problem": "The result changes after moving In.",
        "solution": "In is the simulation restart. Keep it fixed or bake the earlier motion before trimming."
      }
    ],
    "limits": [
      "At most 16 dynamic bones and 60 seconds of simulation from shot In.",
      "No recursively coupled spring hierarchy, cloth solver or general rigid-body joint simulation."
    ],
    "related": [
      "skeleton",
      "fk-ik",
      "ik-targets",
      "keyframes",
      "shot"
    ]
  },
  {
    "id": "physics",
    "title": "Point-mass physics",
    "category": "Animate",
    "summary": "Drive a layer origin using velocity, gravity, wind, drag and a simple floor bounce.",
    "workspace": "Animate → Motion → Motion",
    "mode": "Both",
    "status": "Available",
    "image": "motion-path",
    "caption": "Point-mass physics is created from the Motion tab; selecting its entry reveals body parameters.",
    "shortcuts": [
      "Escape",
      "Cmd + Z"
    ],
    "steps": [
      "Center a prop around its local origin and select the layer.",
      "Choose Point-mass physics, then set its initial velocity and forces in parent coordinates.",
      "Enable Floor collision for a ground response; set Floor Y, radius and bounce to match the prop.",
      "Scrub from In and bake the desired interval when you need ordinary editable position keys."
    ],
    "properties": [
      {
        "name": "Enabled",
        "value": "On / Off",
        "effect": "Enables the position driver; physics rejects conflicting position tracks/actions while enabled."
      },
      {
        "name": "Initial velocity",
        "value": "Parent-space X/Y",
        "effect": "Sets initial travel direction and speed. The layer origin is the simulated mass center."
      },
      {
        "name": "Gravity",
        "value": "Parent-space X/Y",
        "effect": "Adds constant acceleration; positive Y typically pulls downward in the canvas coordinate system."
      },
      {
        "name": "Wind force",
        "value": "Parent-space X/Y",
        "effect": "Adds another force component, useful for lateral drift."
      },
      {
        "name": "Drag",
        "value": "0–20",
        "effect": "Applies exponential damping to reduce velocity over time."
      },
      {
        "name": "Bounce",
        "value": "0–1",
        "effect": "Controls retained vertical speed at floor impact, from a dead response to a lively bounce."
      },
      {
        "name": "Floor radius",
        "value": "0–500",
        "effect": "Offsets the collision point below the layer origin; it is a simple radius, not the artwork’s exact shape."
      },
      {
        "name": "Floor collision / Floor Y",
        "value": "Optional parent-space horizontal floor",
        "effect": "Enables floor contact and sets its height."
      },
      {
        "name": "Bake [In,Out)",
        "value": "1–600 frames",
        "effect": "Writes ordinary local-position keys, then disables this driver."
      }
    ],
    "sections": [
      {
        "title": "Prepare the origin",
        "paragraphs": [
          "If a drawing is far from its layer origin, the simulated point can hit the floor while the visible prop seems to float or penetrate. Center the artwork for a straightforward result and choose a radius approximating its lower extent. Parent transforms affect how these coordinates appear in the scene."
        ]
      },
      {
        "title": "Forces and animation",
        "paragraphs": [
          "This is deterministic point motion replayed at 120 Hz from shot In, limited to the supported duration. It does not calculate mass distribution, spin, stacked contacts or rolling. Settings are global authored parameters. A bake is one undoable conversion; it preserves the source for undo, but its disabled driver no longer produces motion outside the chosen interval."
        ]
      }
    ],
    "pitfalls": [
      {
        "problem": "The body fails to enable.",
        "solution": "Remove or disable conflicting position animation/action drivers, or use a separate parent group."
      },
      {
        "problem": "The prop falls through other artwork.",
        "solution": "Only the configured horizontal floor collides; painted scenery and other bodies are not collision geometry."
      }
    ],
    "limits": [
      "At most 32 bodies and 60 seconds from shot In.",
      "No body-to-body contacts, torque, rigid shape collision, joints or friction model."
    ],
    "related": [
      "path-follow",
      "move",
      "shot",
      "keyframes",
      "particles"
    ]
  },
  {
    "id": "particles",
    "title": "Seeded particle emitter",
    "category": "Animate",
    "summary": "Create repeatable bursts and streams of animated circles.",
    "workspace": "Animate → Motion → Particles",
    "mode": "Both",
    "status": "Available",
    "image": "particles",
    "caption": "The Particles tab offers emitter creation and parameters for origin, spread, velocity, lifetime and appearance.",
    "shortcuts": [
      "Escape",
      "Cmd + Z"
    ],
    "steps": [
      "Choose an Emitter parent group and click Create seeded emitter.",
      "Set the birth interval, rate and lifetime, then adjust origin/spread and velocity.",
      "Choose color, radius and seed; add gravity, wind, cone and drag while previewing.",
      "Move/key the ordinary emitter group to position the system, or bake a bounded interval to editable particle actors."
    ],
    "properties": [
      {
        "name": "Emitter parent",
        "value": "Existing group",
        "effect": "Receives a dedicated emitter group, keeping the particle system organized."
      },
      {
        "name": "Enabled",
        "value": "On / Off",
        "effect": "Controls whether particles are generated."
      },
      {
        "name": "Origin / Spread",
        "value": "Local X/Y",
        "effect": "Origin positions births inside the group; Spread distributes their starting positions."
      },
      {
        "name": "Velocity / Cone",
        "value": "Local vector; cone 0–2π radians",
        "effect": "Sets initial direction/speed and angular spread."
      },
      {
        "name": "Gravity / Wind",
        "value": "Local force vectors",
        "effect": "Bends trajectories after birth. They do not move the emitter itself."
      },
      {
        "name": "Birth range [In,Out)",
        "value": "Shot frames",
        "effect": "Restricts birth times; existing particles can continue until the end of their lifetimes."
      },
      {
        "name": "Births / sec",
        "value": "1–120",
        "effect": "Controls density; rate × lifetime may not exceed 512 live particles."
      },
      {
        "name": "Lifetime (s)",
        "value": "0.05–10",
        "effect": "Controls how long each circle remains active before disappearing."
      },
      {
        "name": "Drag",
        "value": "0–20",
        "effect": "Slows moving particles."
      },
      {
        "name": "Radius",
        "value": "0.1–200",
        "effect": "Sets circle size with the implementation’s seeded variation."
      },
      {
        "name": "Seed",
        "value": "Integer",
        "effect": "Reproduces the same pattern across seeks and copies; change it to produce another arrangement."
      },
      {
        "name": "Color",
        "value": "RGBA",
        "effect": "Sets appearance; alpha fades over particle life."
      },
      {
        "name": "Bake [In,Out)",
        "value": "1–600 frames within actor/key budgets",
        "effect": "Creates editable circle groups with visibility, position and opacity keys and disables the emitter."
      }
    ],
    "sections": [
      {
        "title": "Move the system, not just its origin",
        "paragraphs": [
          "Origin is an authored emitter setting rather than a keyed motion channel. Animate the ordinary emitter group’s transform when the whole system should travel. Group local coordinates make the effect reusable inside a larger scene."
        ]
      },
      {
        "title": "Repeatable effects",
        "paragraphs": [
          "Particles use seeded analytical trajectories, so preview and export can reproduce the pattern without a mutable playback cache. An identical seed preserves the arrangement independently of controller identity. Baking converts a chosen interval to normal artwork and keys, with a separate maximum of 200 actors and 100,000 particle keys. Undo restores the procedural version."
        ]
      }
    ],
    "pitfalls": [
      {
        "problem": "Increasing rate is rejected.",
        "solution": "Reduce lifetime or rate so their product is at most 512."
      },
      {
        "problem": "No particles appear at this frame.",
        "solution": "Check Enabled, the birth interval, lifetime, color alpha and the emitter group’s visibility/placement."
      }
    ],
    "limits": [
      "At most 16 emitters; circles only.",
      "No image sprites, inter-particle collisions, fluid behavior or force-node graph."
    ],
    "related": [
      "physics",
      "move",
      "keyframes",
      "image-export"
    ]
  },
  {
    "id": "line-boil",
    "title": "Line boil",
    "category": "Animate",
    "summary": "Add seeded, held variation to vector anchors for a lightly redrawn look.",
    "workspace": "Animate → Motion → Motion",
    "mode": "Both",
    "status": "Available",
    "image": "motion-path",
    "caption": "Line boil is created from the Motion tab; its selected entry exposes amplitude, hold, seed and amount.",
    "shortcuts": [
      "Escape",
      "Cmd + Z"
    ],
    "steps": [
      "Select a vector shape and choose Line boil.",
      "Set a small Amplitude and a Hold frames value, then inspect the contour at several frames.",
      "In Animate, key Amount to fade the effect in or out.",
      "Bake a short interval if you need editable point-offset keys and inspect the animation after the driver is disabled."
    ],
    "properties": [
      {
        "name": "Enabled",
        "value": "On / Off",
        "effect": "Bypasses or applies this shape’s boil controller."
      },
      {
        "name": "Amplitude",
        "value": "0–50 local units",
        "effect": "Sets the maximum scale of random anchor offsets. Small values preserve the design; large values can visibly disrupt it."
      },
      {
        "name": "Hold frames",
        "value": "1–120",
        "effect": "Holds one seeded displacement pattern for this many frames before choosing another."
      },
      {
        "name": "Seed",
        "value": "Integer",
        "effect": "Changes the repeatable pattern without changing the source drawing."
      },
      {
        "name": "Amount",
        "value": "0–1 in Animate",
        "effect": "Scales the effect over time, allowing a keyed transition between still and lively linework."
      },
      {
        "name": "Key amount",
        "value": "Explicit current-frame key",
        "effect": "Stores the amount even when Auto-key is off."
      },
      {
        "name": "Bake [In,Out)",
        "value": "1–600 frames",
        "effect": "Writes point-offset keys retaining existing offsets and separate correctives, then disables boil."
      }
    ],
    "sections": [
      {
        "title": "A variation effect, not a brush",
        "paragraphs": [
          "Boil offsets local anchors and moves their adjacent handles coherently. It does not replace the drawing with newly drawn contours, provide pressure-sensitive strokes or create a textured brush tip. Use a subtle value with the shape’s scale in mind: ten units is a large displacement on a small face detail."
        ]
      },
      {
        "title": "Stable patterns and editing",
        "paragraphs": [
          "The pattern depends on the seed, held-frame tick and anchor order. Deep copies retain the look; changing topology can change anchor ordinals and therefore the pattern. Source geometry stays unchanged during playback. Amount is an ordinary keyable scalar, while amplitude/hold/seed are global parameters. Baking is one undoable conversion, subject to point/key budgets; inspect outside the chosen interval because the source driver is disabled for the whole shot."
        ]
      }
    ],
    "pitfalls": [
      {
        "problem": "The contour flickers too much.",
        "solution": "Lower Amplitude, increase Hold frames, or animate a smaller Amount."
      },
      {
        "problem": "The boil changed after point editing.",
        "solution": "Topology changes can change the anchor ordering used by the seed. Recheck the effect after adding or removing points."
      }
    ],
    "limits": [
      "Local point jitter only; not a complete brush, drawing replacement or raster texture effect.",
      "A boil bake is bounded by 100,000 keys and the shared point/frame budget."
    ],
    "related": [
      "brush",
      "points",
      "exposures",
      "curves",
      "keyframes"
    ]
  },
  {
    "id": "audio",
    "title": "Audio clips and waveform",
    "category": "Animate",
    "summary": "Place PCM16 WAV audio, trim its source, control volume and use the waveform for timing.",
    "workspace": "Animate → Audio → Audio clips",
    "mode": "Both",
    "status": "Available",
    "image": "audio",
    "caption": "Audio clips exposes the sound toggle, clip selection, source timing, gain, mute and waveform.",
    "shortcuts": [],
    "steps": [
      "Seek to the desired shot frame and choose Import PCM16 WAV at current frame.",
      "Select the clip and adjust its Start frame and Source In/Out in seconds.",
      "Set Gain and Mute clip, then enable Sound on playback and review in Animate mode.",
      "Click the waveform to seek and align keys or mouth cues; render an MP4 for an offline timing review."
    ],
    "properties": [
      {
        "name": "Sound on playback",
        "value": "Preview toggle",
        "effect": "Enables the Mac audio preview. This editor setting does not mute exported audio."
      },
      {
        "name": "Clip name",
        "value": "Text",
        "effect": "Labels the selected audio clip without changing its source bytes."
      },
      {
        "name": "Start frame",
        "value": "Shot frame",
        "effect": "Places the trimmed source on the timeline. Moving it also translates its mouth cues when the new ranges remain valid."
      },
      {
        "name": "Source In / Out (s)",
        "value": "Seconds, exclusive Out",
        "effect": "Selects the portion of the source that plays. Trim does not erase authored mouth-cue entries."
      },
      {
        "name": "Gain",
        "value": "0–4",
        "effect": "Multiplies the clip contribution; 1 is unchanged. Overlapping loud clips can clip the mixed output."
      },
      {
        "name": "Mute clip (retain mouth cues)",
        "value": "On / Off",
        "effect": "Silences this clip in playback/export while preserving its mouth animation."
      },
      {
        "name": "Waveform",
        "value": "Per-frame RMS display",
        "effect": "Shows amplitude against the shot range. Clicking seeks; it is not a sample-level audio editor."
      },
      {
        "name": "Remove clip and its cues",
        "value": "Delete selected clip",
        "effect": "Removes dependent cues and unused audio bytes; undo restores them."
      }
    ],
    "sections": [
      {
        "title": "Supported sources and mixing",
        "paragraphs": [
          "Import a 16-bit PCM WAV, mono or stereo, at 8–192 kHz. A compressed MP3/AAC or floating-point WAV needs conversion before import. The project embeds supported source bytes, so the original audio file is not needed after saving. Multiple clips mix to 48 kHz stereo; mono is duplicated and other rates are resampled. Contributions sum and hard-clip rather than using a limiter."
        ]
      },
      {
        "title": "Preview versus final timing",
        "paragraphs": [
          "Playback uses the Mac audio adapter and prepares a mixed WAV for the remaining shot. Seeking, looping, project switches and edits restart the relevant preview. This provides a timing aid, not a guarantee of device-level synchronization or latency. PNG sequences are silent; MP4 includes the offline mix for its chosen frame range."
        ]
      }
    ],
    "pitfalls": [
      {
        "problem": "Import says the audio format is unsupported.",
        "solution": "Convert the file to PCM16 RIFF/WAVE with one or two channels."
      },
      {
        "problem": "The mouth still moves after muting.",
        "solution": "Mute intentionally retains cues. Remove or clear cues separately when you want the mouth animation removed."
      }
    ],
    "limits": [
      "64 MB per source, 128 MB audio total, up to 64 clips/sources and ten minutes per source/mix.",
      "No audio pan, effects chain, compressed-audio import or sample-level editing. Physical AV sync remains unverified."
    ],
    "related": [
      "lip-sync",
      "timeline",
      "video-export",
      "shot"
    ]
  },
  {
    "id": "lip-sync",
    "title": "Mouth cues and amplitude draft",
    "category": "Animate",
    "summary": "Switch between mouth drawings using reviewed frame ranges or a simple audio-amplitude draft.",
    "workspace": "Animate → Audio → Lip sync",
    "mode": "Both",
    "status": "Available",
    "image": "lipsync",
    "caption": "Lip sync selects an audio clip and mouth switch, then exposes cue creation and amplitude-draft controls.",
    "shortcuts": [],
    "steps": [
      "Create a switch group whose direct children are named mouth drawings, then import a supported WAV clip.",
      "Choose the clip and mouth switch, select a drawing or None, set Duration frames and Add cue at current frame.",
      "For a starting draft, choose Open and Closed drawings, set RMS threshold and Sample every frames, and Draft open / closed cues.",
      "Scrub and listen, remove inaccurate cues, and add reviewed replacements or import timing CSV."
    ],
    "properties": [
      {
        "name": "Audio clip",
        "value": "Existing clip",
        "effect": "Connects cues to the clip’s active timeline interval."
      },
      {
        "name": "Mouth switch",
        "value": "Existing switch group",
        "effect": "Receives direct-child mouth choices; overlapping cues on the same switch are rejected."
      },
      {
        "name": "Mouth drawing / None",
        "value": "Direct child or blank",
        "effect": "Selects the drawing shown during a cue; None requests no selected child."
      },
      {
        "name": "Duration frames",
        "value": "1–1200",
        "effect": "Creates a half-open cue beginning at the current frame."
      },
      {
        "name": "Open / Closed",
        "value": "Direct-child drawings",
        "effect": "Supplies the two choices used by the amplitude draft."
      },
      {
        "name": "RMS threshold",
        "value": "0.001–0.5",
        "effect": "Classifies louder samples as open; lower values trigger opening more easily."
      },
      {
        "name": "Sample every frames",
        "value": "1–24",
        "effect": "Sets draft granularity. Larger steps make longer, coarser decisions."
      },
      {
        "name": "Import cue CSV",
        "value": "start,end,mouth",
        "effect": "Imports absolute integer-frame ranges atomically; mouth must match a child name, with None reserved for blank."
      },
      {
        "name": "Clear clip cues / Remove",
        "value": "Cue deletion",
        "effect": "Clears this clip’s cues for the selected group, or removes one entry without deleting the artwork."
      }
    ],
    "sections": [
      {
        "title": "Review every draft",
        "paragraphs": [
          "The amplitude tool detects loudness, not words or phonemes. A quiet vowel, breath, background noise or music can produce the wrong mouth. Use it to establish rough open/closed timing, then correct the choices with the waveform and rendered playback. Adjacent identical classifications are joined into holds."
        ]
      },
      {
        "title": "Cue precedence and edits",
        "paragraphs": [
          "Cues apply after ordinary switch animation while both clip and cue are active. Outside those ranges, existing switch keys resume; the chosen child’s own animated visibility still applies. Muting audio retains mouth cues. Moving a clip translates its cues, while source trimming retains them but limits their active contribution. Save/recovery and undo preserve cue identities and ranges."
        ]
      }
    ],
    "pitfalls": [
      {
        "problem": "A cue will not insert.",
        "solution": "Check overlapping cues on this switch, including cues attached to a different clip."
      },
      {
        "problem": "A named mouth is invisible.",
        "solution": "Confirm it is a direct child, is not hidden by its own visibility animation, and the audio clip is active at this frame."
      }
    ],
    "limits": [
      "No speech-to-text, phoneme recognition or automatic naturalistic lip sync.",
      "CSV is a simple three-field format without quoted-field semantics; cue CSV export is not provided by this mouth tool."
    ],
    "related": [
      "switches",
      "audio",
      "timeline",
      "exposures"
    ]
  },
  {
    "id": "raster-import",
    "title": "PNG and layered PSD import",
    "category": "Draw",
    "summary": "Bring in flat images or a supported subset of layered Photoshop artwork.",
    "workspace": "Draw → Assets",
    "mode": "Both",
    "status": "Available",
    "image": "assets",
    "caption": "Assets provides Open PSD / PNG in new tab and Import PSD / PNG into this scene.",
    "shortcuts": [],
    "steps": [
      "Use Open PSD / PNG in new tab to create a separate unsaved project, or Import into this scene to insert artwork into the active project.",
      "Inspect names, offsets, visibility, opacity and blend appearance before editing.",
      "Select the inserted root group or image and position it with the layer tools.",
      "Save a .riglab project to package the converted PNG layers; keep the original source file separately."
    ],
    "properties": [
      {
        "name": "Open in new tab",
        "value": "PSD / PNG file",
        "effect": "Creates an independent project with its own undo history; the current project stays open."
      },
      {
        "name": "Import into this scene",
        "value": "PSD / PNG file",
        "effect": "Inserts converted artwork as one undoable root-level artwork group."
      },
      {
        "name": "PNG input",
        "value": "Static PNG, up to 4096 pixels/side",
        "effect": "Supports common palette/grayscale/RGB/RGBA and 8/16-bit forms, normalized into 8-bit sRGB assets."
      },
      {
        "name": "PSD layers",
        "value": "1–128 flat raster layers",
        "effect": "Retains supported names, offsets, visibility, opacity and Normal/Multiply/Screen/Overlay blending."
      },
      {
        "name": "Color metadata",
        "value": "Standalone PNG conversion",
        "effect": "Supported RGB/grayscale ICC and accepted sRGB/P3 metadata are interpreted; unsupported/unreadable metadata receives a diagnostic."
      }
    ],
    "sections": [
      {
        "title": "Prepare a compatible PSD",
        "paragraphs": [
          "Use version-1, 8-bit RGB Photoshop files with flat raster layers and raw or PackBits RLE channels. Rasterize unsupported text/effects and simplify group/mask/clipping structures in a copy before importing. PSB, CMYK, higher bit depths, ZIP channel compression, groups and adjustment/effect layers are not silently approximated; unsupported features fail with a conversion explanation."
        ]
      },
      {
        "title": "What is retained",
        "paragraphs": [
          "Each imported PSD raster layer becomes a named group containing a packaged PNG. Pixels and supported appearance survive; editable Photoshop text, vector tools and adjustments do not. The original PSD is read without modification and is not embedded in the project. Standalone PNG normalization can clip out-of-sRGB colors and reduce depth to the current renderer format. Existing SVG-embedded PNGs follow their preceding interpretation rather than this standalone conversion path."
        ]
      }
    ],
    "pitfalls": [
      {
        "problem": "A complex PSD fails to import.",
        "solution": "Save an 8-bit RGB copy with supported flat raster layers, or export the required layers as PNGs."
      },
      {
        "problem": "A high-depth PNG looks no richer in the canvas.",
        "solution": "The current canvas and packaged image resources are 8-bit sRGB; higher source depth is normalized on import."
      }
    ],
    "limits": [
      "PNG compressed input up to 32 MB; PSD/decoded layer budgets and the overall package budget also apply. Animated PNG is rejected.",
      "Raster bone rigging and general raster mesh deformation are not implemented."
    ],
    "related": [
      "asset-library",
      "texture",
      "perspective",
      "output-color",
      "projects"
    ]
  },
  {
    "id": "asset-library",
    "title": "Artwork library",
    "category": "Draw",
    "summary": "Save reusable setup artwork and insert independent copies into other scenes.",
    "workspace": "Draw → Assets",
    "mode": "Both",
    "status": "Available",
    "image": "assets",
    "caption": "Assets includes original starter artwork, Save selected setup artwork to library, Refresh library and insertion entries.",
    "shortcuts": [],
    "steps": [
      "Select the shape or group you want to reuse. Group related artwork first so its contained masks and drawing holds stay together.",
      "Choose Save selected setup artwork to library. A new library file is created without overwriting an existing entry.",
      "In another project, open Assets and Refresh library, then choose Insert for the desired entry.",
      "Move the inserted artwork with G and save the destination project. Undo removes the insertion as one edit."
    ],
    "properties": [
      {
        "name": "Insert Spark / Speech bubble",
        "value": "Original starter artwork",
        "effect": "Adds an editable vector starter to the active scene; it is actual artwork rather than an online search."
      },
      {
        "name": "Save selected setup artwork",
        "value": "Current selection",
        "effect": "Captures setup geometry/world placement, image assets, baked linked-style paints, drawing holds and contained effects."
      },
      {
        "name": "Refresh library",
        "value": "Reload entries",
        "effect": "Rescans the local library list; it does not change authored scene data."
      },
      {
        "name": "Insert entry",
        "value": "Local .riglab artwork package",
        "effect": "Allocates fresh layer/geometry/point/exposure identities, remaps internal effects and deduplicates image resources."
      }
    ],
    "sections": [
      {
        "title": "Use groups as reusable units",
        "paragraphs": [
          "A self-contained prop, badge or facial-feature group is a good library entry. Include an alpha-mask source within the captured subtree if the design depends on it. Insertion retains artwork appearance and setup placement, then you can position the independent copy in the destination. Edits to the copy do not update the original library package automatically."
        ]
      },
      {
        "title": "Artwork, not rig retargeting",
        "paragraphs": [
          "A capture intentionally excludes skeleton bindings, shot tracks, audio and mouth cues. Saving a posed character selection captures its Setup artwork rather than baking the displayed rig pose. This distinction prevents a library prop from importing unrelated animation or replacing a destination skeleton. For a full animated character, open its complete project instead of treating it as an artwork-library item. Video-reference groups and their frame images are rejected as library selections; export a deliberate PNG when a still is needed."
        ]
      }
    ],
    "pitfalls": [
      {
        "problem": "The inserted prop has no animation or rig.",
        "solution": "That is the artwork-library scope. Use the complete source project for those relationships."
      },
      {
        "problem": "An effect changed after saving a small subtree.",
        "solution": "Include its dependent mask/source artwork in the selected group before capturing it."
      }
    ],
    "limits": [
      "Local library browsing is limited to 500 packages.",
      "No online marketplace, retargetable rig/action library or live linked-symbol updates."
    ],
    "related": [
      "raster-import",
      "layers",
      "compositing",
      "projects",
      "svg-import"
    ]
  },
  {
    "id": "camera",
    "title": "Camera framing and animation",
    "category": "Scene",
    "summary": "Frame a shot with pan, zoom, roll and distance while keeping world editing separate.",
    "workspace": "Scene → Camera",
    "mode": "Both",
    "status": "Available",
    "image": "camera",
    "caption": "The camera inspector contains output enablement, Camera/World preview, pan, zoom, roll, distance and keying.",
    "shortcuts": [],
    "steps": [
      "Open Scene → Camera and enable the camera in this project.",
      "Use Setup for neutral defaults. Switch to Animate, seek and enable Auto-key or Key camera at this frame.",
      "Adjust pan, zoom, roll and distance; optionally enable Drag canvas to pan camera.",
      "Review Camera view for composition and World view for bones/points/deformer work, then render a test frame."
    ],
    "properties": [
      {
        "name": "Enable camera in this project",
        "value": "Authored on/off",
        "effect": "Controls projected output without deleting camera/depth keys when disabled."
      },
      {
        "name": "Camera view",
        "value": "Preview choice",
        "effect": "Displays the composed shot; World hides projection for editing but Animate exports retain the authored camera."
      },
      {
        "name": "Drag canvas to pan camera",
        "value": "Optional interaction",
        "effect": "Turns canvas dragging into a camera pan in its camera context; the Z=0 plane sets its calibration."
      },
      {
        "name": "Pan X/Y",
        "value": "Offset from neutral canvas center",
        "effect": "Moving camera X right moves artwork left; Y follows the same camera-versus-artwork relationship."
      },
      {
        "name": "Zoom",
        "value": "0.05–20",
        "effect": "Magnifies all planes uniformly."
      },
      {
        "name": "Roll (degrees)",
        "value": "In-plane camera angle",
        "effect": "Rotates the view around its center; it is not pitch/yaw around a 3D object."
      },
      {
        "name": "Distance",
        "value": "100–10,000",
        "effect": "Moves the camera toward/away from the planes and changes relative perspective scale."
      },
      {
        "name": "Key camera at this frame",
        "value": "All four channels",
        "effect": "Explicitly keys pan, zoom, roll and distance as one history operation."
      }
    ],
    "sections": [
      {
        "title": "Two views, one exported camera",
        "paragraphs": [
          "World view is an editing aid. It does not disable the project camera in exported animation. Use it for rig and deformation handles; UX2 Move/Rotate/Scale additionally supports camera-aware layer transforms directly in Camera view. Middle/Space dragging pans the viewport, not the authored camera."
        ]
      },
      {
        "title": "Keying and constraints",
        "paragraphs": [
          "Camera fields use ordinary channels, interpolation, undo, save and recovery. With Auto-key off, add camera keys first. Zoom changes every plane uniformly, while distance depends on depth, so they can produce different parallax. A plane must remain at least ten units beyond the near limit; invalid edits roll back and invalid interpolated samples can stop rendering. Setup current-frame export remains a Setup/world snapshot."
        ]
      }
    ],
    "pitfalls": [
      {
        "problem": "The export differs from World view.",
        "solution": "Switch to Camera view to review the composed shot; Animate export uses the authored camera."
      },
      {
        "problem": "Depth blocks a distance change.",
        "solution": "Increase distance or move the offending plane so distance plus depth is at least 10."
      }
    ],
    "limits": [
      "Front-facing 2.5D planes only: no true pitch/yaw, 3D meshes or depth of field.",
      "Physical camera-pan/trackpad feel still needs acceptance."
    ],
    "related": [
      "multiplane",
      "turning",
      "keyframes",
      "image-export",
      "move"
    ]
  },
  {
    "id": "multiplane",
    "title": "Depth planes and parallax",
    "category": "Scene",
    "summary": "Give background, character and foreground groups different camera responses.",
    "workspace": "Scene → Camera → Root-level depth planes",
    "mode": "Both",
    "status": "Available",
    "image": "camera",
    "caption": "The Camera inspector includes the plane selector and depth controls; scroll below camera framing for the depth overview.",
    "shortcuts": [],
    "steps": [
      "Organize background, character and foreground as separate root-level groups.",
      "Select a layer and choose Use selected layer’s plane, or select a root child from the plane list.",
      "Choose Add depth controls. Set Depth Z and decide whether Keep size at neutral camera is appropriate.",
      "Enable Draw distant planes first, then animate camera pan or plane depth to review parallax."
    ],
    "properties": [
      {
        "name": "Plane owner",
        "value": "Root-level layer/group",
        "effect": "All descendants share that owner’s plane. Unconfigured root children use Z=0."
      },
      {
        "name": "Depth Z",
        "value": "−900 to 10,000",
        "effect": "Positive values are farther away, negative values nearer. Nearer planes generally show stronger perspective/parallax."
      },
      {
        "name": "Keep size at neutral camera",
        "value": "Global plane setting",
        "effect": "Preserves the original 2D layout at pan 0, zoom 1, roll 0 and distance 1000 while allowing depth-dependent pan motion."
      },
      {
        "name": "Draw distant planes first",
        "value": "Depth sorting",
        "effect": "Renders far planes first and keeps authored order at equal depth; it does not rearrange the layer tree."
      },
      {
        "name": "Key plane depth",
        "value": "Explicit key",
        "effect": "Stores Z at this frame in Animate; Auto-key applies to ordinary depth edits."
      },
      {
        "name": "Remove plane depth and its keys",
        "value": "Return to Z=0",
        "effect": "Removes the explicit depth setting and associated tracks as an undoable edit."
      }
    ],
    "sections": [
      {
        "title": "Plan depth at group boundaries",
        "paragraphs": [
          "A character and its rigged parts normally belong to one root-level plane group. Putting separate limbs on different planes can split the character’s perspective response. Moving an internal layer between groups changes which plane it inherits. Remove explicit root depth before reparenting a configured plane into another group."
        ]
      },
      {
        "title": "Composition and validation",
        "paragraphs": [
          "Depth sorting changes rendered order and therefore blending/overlap, but Layers still displays the authored hierarchy. Root-level clips and alpha masks cannot span unrelated planes: move them inside a plane group. Live Boolean inputs and their result need matching plane configuration. Zoom is uniform; distance changes relative perspective factors. Every evaluated sample must satisfy distance plus depth ≥ 10. Copying a plane remaps its depth tracks, and undo restores deleted settings and keys."
        ]
      }
    ],
    "pitfalls": [
      {
        "problem": "A layer has no independent depth field.",
        "solution": "Its containing root child owns the plane. Use selected layer’s plane to locate it."
      },
      {
        "problem": "Enabling the camera is rejected.",
        "solution": "Move root masks/clips or particles into dedicated plane groups and check near-limit depth values."
      }
    ],
    "limits": [
      "Up to 1024 explicitly configured front-facing planes.",
      "No intersecting 3D geometry, camera orbit, pitch/yaw or depth-of-field renderer."
    ],
    "related": [
      "camera",
      "layers",
      "compositing",
      "booleans",
      "turning"
    ]
  },
  {
    "id": "video-reference",
    "title": "Video reference import",
    "category": "Scene",
    "summary": "Bring a short silent reference segment into a packaged project for timing and tracking.",
    "workspace": "Scene → Tracking → Reference / analyze",
    "mode": "Both",
    "status": "Available",
    "image": "tracking-import",
    "caption": "Reference / analyze shows source import timing, decoded size, reference selection and analysis settings.",
    "shortcuts": [],
    "steps": [
      "Seek to the timeline frame where the reference should begin. Set Source In, Seconds and maximum decoded dimensions.",
      "Choose Import video at current frame and select a local video; wait for decoding or cancel the job.",
      "Select the resulting reference and review Timeline start and source-frame In/Out trim.",
      "Leave Reference only enabled for a guide, or disable it deliberately if the footage belongs in final output."
    ],
    "properties": [
      {
        "name": "Source In (s)",
        "value": "0–86,400 seconds",
        "effect": "Chooses the position within the original container before decoding."
      },
      {
        "name": "Seconds",
        "value": "0.05–10",
        "effect": "Requests a bounded segment; decoded output must still fit the frame and resource limits."
      },
      {
        "name": "Max size",
        "value": "Width 32–1280; height 32–720",
        "effect": "Fits the decoded reference with preserved display aspect ratio."
      },
      {
        "name": "Decode rate",
        "value": "Shot-derived, up to 60 fps",
        "effect": "Normalizes reference timing; high-rate shots sample/hold a bounded reference rate."
      },
      {
        "name": "Timeline start",
        "value": "Shot frame",
        "effect": "Positions the stored reference interval independently of the source container."
      },
      {
        "name": "Source frames [In,Out)",
        "value": "Decoded frame indices",
        "effect": "Trims the stored segment. It disappears outside its active interval rather than holding the last frame."
      },
      {
        "name": "Reference only (omit in exports)",
        "value": "On by default",
        "effect": "Keeps footage editor-visible while omitting it from frame, sequence, movie and batch output."
      },
      {
        "name": "Select reference layer / Go to start",
        "value": "Navigation",
        "effect": "Finds its group or seeks without creating animation keys."
      }
    ],
    "sections": [
      {
        "title": "Portable project reference",
        "paragraphs": [
          "Import requires installed FFmpeg, but the normalized PNG frames are then deduplicated and packaged. Reopening no longer depends on the original movie or a live decoder. The original container is unchanged and is not embedded. Imported references are silent; add a PCM16 WAV separately when audio timing is required."
        ]
      },
      {
        "title": "Timing changes and export",
        "paragraphs": [
          "Changing source trims, decoded timing or shot rate can stale existing tracking analyses. Placement, opacity and supported quad warps remain ordinary scene operations. Preview-only reference imagery cannot be an export mask source: include it in output or remove that mask relationship. The tracking trail itself is always an editor guide, never rendered artwork."
        ]
      }
    ],
    "pitfalls": [
      {
        "problem": "Import cannot start.",
        "solution": "Install a supported FFmpeg executable and choose a smaller segment/dimension budget."
      },
      {
        "problem": "The video vanished after its final frame.",
        "solution": "The active source interval ends there. Extend the trim only within decoded frames or import another segment."
      }
    ],
    "limits": [
      "At most 240 decoded frames, 10 seconds, 1280×720 and a 64 MB packaged reference budget; a 512 MB input limit and decoder deadline also apply.",
      "No audio import from the video, continuous long-video streaming or codec-independent guarantee."
    ],
    "related": [
      "tracking",
      "audio",
      "perspective",
      "camera",
      "video-export"
    ]
  },
  {
    "id": "tracking",
    "title": "Analyze, review and bake tracking",
    "category": "Scene",
    "summary": "Track one textured patch, explicitly review its samples, and bake accepted translation into layer keys.",
    "workspace": "Scene → Tracking → Reference / analyze and Review / bake",
    "mode": "Animate",
    "status": "Available",
    "image": "tracking-review",
    "caption": "Review / bake shows draft scores, sample acceptance/corrections, target selection and bake controls.",
    "shortcuts": [],
    "steps": [
      "Choose a reference, set Analyze In/Out, and seek to a seed frame inside that range. Pick a stable textured source-image detail.",
      "Choose patch/search radius and Analyze. Every resulting sample starts Pending.",
      "Open Review / bake. Seek through the score plot and samples; correct X/Y where necessary, then explicitly accept each usable result.",
      "Choose an unbound target outside the reference, set offsets and a fully accepted bake range, then Bake accepted range to position keys."
    ],
    "properties": [
      {
        "name": "Seed pixel",
        "value": "Source-image X/Y",
        "effect": "Measured from the source’s upper left, X right and Y down. Canvas picking inverts reference placement, camera and quad mapping."
      },
      {
        "name": "Patch radius",
        "value": "4–16 pixels",
        "effect": "Defines the fixed template’s footprint; a larger patch needs more stable surrounding detail."
      },
      {
        "name": "Search radius",
        "value": "2–64 pixels/frame",
        "effect": "Limits per-frame candidate travel. Larger searches cost more and can match repeated textures."
      },
      {
        "name": "Analyze [In,Out)",
        "value": "Up to 240 timeline frames",
        "effect": "All frames must be inside the active reference and include the seed."
      },
      {
        "name": "Accept pending above threshold",
        "value": "Explicit review action",
        "effect": "Accepts qualifying Pending samples only; preserves rejections. Correlation scores run −1 to 1, not percentages."
      },
      {
        "name": "Pixel X/Y correction",
        "value": "Current sample",
        "effect": "Changes its point, marks it corrected and resets it to Pending; accept it again after inspection."
      },
      {
        "name": "Target layer",
        "value": "Unbound layer/group outside reference",
        "effect": "Receives ordinary position keys; disable conflicting position/action drivers first."
      },
      {
        "name": "Preserve target offset at bake In",
        "value": "On / Off",
        "effect": "Keeps the target’s initial placement, or places its origin directly on the reviewed point."
      },
      {
        "name": "Extra offset",
        "value": "Target-parent X/Y",
        "effect": "Adds a deliberate attachment offset in parent coordinates."
      },
      {
        "name": "Bake [In,Out)",
        "value": "1–240 accepted frames",
        "effect": "Requires every integer frame to be Accepted, replaces in-range position keys and preserves outside keys."
      },
      {
        "name": "Export review CSV",
        "value": "frame,x,y,score,review,corrected",
        "effect": "Exports review evidence; this tracker does not import review CSV."
      }
    ],
    "sections": [
      {
        "title": "Review is part of the tool",
        "paragraphs": [
          "The fixed grayscale tracker estimates translation only. A high score is a correlation measure, not proof that it followed the intended object. Blur, rotation, scale, occlusion and repeating textures need careful review or another seed. Analysis runs on a snapshot and installs a draft only when its source signature remains current; it does not silently animate artwork."
        ]
      },
      {
        "title": "What baking means",
        "paragraphs": [
          "Baking converts the reviewed screen point through reference/quad/camera/depth and target-parent coordinates, producing ordinary Linear layer-position keys as one undo operation. These are editable keys, not a live relationship. Later placement or camera changes can require rebaking. Timing/source changes stale the draft and block baking; a missing, rejected or pending sample blocks the whole requested range."
        ]
      }
    ],
    "pitfalls": [
      {
        "problem": "Bake is disabled or fails.",
        "solution": "Check draft freshness, the target and its locks/drivers, then accept every frame in the requested range."
      },
      {
        "problem": "The tracked point is right but the object is offset.",
        "solution": "Check the target’s local origin, Preserve offset and Extra offset; the attachment is to the origin, not the graphic’s visual center."
      }
    ],
    "limits": [
      "No optical flow, rotation/scale/perspective estimation, object recognition or camera solving.",
      "Review overlays are editor-only and real-footage accuracy is not established by the synthetic example."
    ],
    "related": [
      "video-reference",
      "keyframes",
      "camera",
      "multiplane",
      "move"
    ]
  },
  {
    "id": "output-color",
    "title": "Output profiles and image formats",
    "category": "Deliver",
    "summary": "Choose tagged sRGB, Display P3, PNG depth or linear OpenEXR without changing the artwork’s working space.",
    "workspace": "Deliver → Output",
    "mode": "Both",
    "status": "Available",
    "image": "output",
    "caption": "Output presents project color-profile and image-format defaults, the shot summary and export actions.",
    "shortcuts": [],
    "steps": [
      "Choose a profile and image format in Deliver → Output.",
      "Use tagged sRGB for clearly identified standard-gamut PNG delivery, or choose Display P3 when the receiving workflow needs that profile.",
      "Choose PNG8/PNG16 for straight-alpha PNGs, or OpenEXR for a linear premultiplied exchange file.",
      "Export and inspect the result in a color-managed receiving application, checking alpha conventions as well as color."
    ],
    "properties": [
      {
        "name": "sRGB · untagged legacy",
        "value": "Legacy profile",
        "effect": "Preserves existing untagged PNG8 output behavior; receiving applications must assume sRGB."
      },
      {
        "name": "sRGB · tagged",
        "value": "Standard gamut",
        "effect": "Adds explicit sRGB identification to PNG; EXR uses linear sRGB primaries/chromaticities."
      },
      {
        "name": "Display P3 · tagged",
        "value": "Converted output",
        "effect": "Converts the completed sRGB image to P3. PNG embeds an ICC profile; EXR records linear P3 chromaticities."
      },
      {
        "name": "PNG8",
        "value": "8-bit straight RGBA",
        "effect": "Standard image output with unassociated encoded RGB and transparency."
      },
      {
        "name": "PNG16",
        "value": "16-bit straight RGBA",
        "effect": "Writes higher-depth converted samples but does not recover precision already lost in the 8-bit renderer."
      },
      {
        "name": "OpenEXR",
        "value": "Float32 linear premultiplied RGBA",
        "effect": "Stores RGB multiplied by alpha after linearization/conversion, with chromaticities; use a compatible compositor."
      },
      {
        "name": "Project defaults versus job overrides",
        "value": "Saved settings / snapshot settings",
        "effect": "Current frame uses defaults. A sequence/queue job can override them without changing the defaults."
      }
    ],
    "sections": [
      {
        "title": "Working color stays the same",
        "paragraphs": [
          "The canvas, fills, gradients, color keys and compositing remain 8-bit encoded sRGB SDR. Selecting Display P3 does not change the meaning of authored paint values or unlock wide-gamut drawing. PNG conversion decodes sRGB, changes primaries and encodes the destination transfer; a color-managed viewer should preserve appearance rather than making the picture artificially more saturated."
        ]
      },
      {
        "title": "Alpha and video conventions",
        "paragraphs": [
          "PNG uses straight RGBA; fully transparent RGB is zeroed. EXR is linear premultiplied RGBA, one uncompressed scanline part. Tell the receiving compositor the appropriate association to avoid dark or bright edges. MP4 always uses its own opaque sRGB/BT.709 delivery policy and ignores these image-only format/profile choices. Changing project defaults is undoable, saved and recovered; it does not mutate source images or invalidate tracking analysis."
        ]
      }
    ],
    "pitfalls": [
      {
        "problem": "P3 output looks different in one viewer.",
        "solution": "Use a profile-aware viewer and verify its color/alpha interpretation before changing artwork colors."
      },
      {
        "problem": "EXR does not look like the PNG in a generic image app.",
        "solution": "Check linear transfer, primaries and premultiplied-alpha handling in a compositor that supports the file."
      }
    ],
    "limits": [
      "No HDR, wide-gamut authoring, linear-light blending, monitor soft proofing or calibrated display guarantee.",
      "No EXR import, half-float, compression, layers/AOVs or deep pixels."
    ],
    "related": [
      "image-export",
      "video-export",
      "raster-import",
      "render-queue"
    ]
  },
  {
    "id": "image-export",
    "title": "Export a frame or image sequence",
    "category": "Deliver",
    "summary": "Render the current view or an exact shot interval to PNG8, PNG16 or OpenEXR.",
    "workspace": "Deliver → Output → Export current frame / Export image sequence",
    "mode": "Both",
    "status": "Available",
    "image": "output",
    "caption": "Image delivery exposes the current-frame and sequence actions; the sequence dialog adds range, size and renderer choices.",
    "shortcuts": [],
    "steps": [
      "For a still, choose profile/format, seek to the desired frame and choose Export current frame. Use the matching .png or .exr extension.",
      "For animation, choose Export image sequence and check In/Out, width/height, profile and format.",
      "Choose transparency or Opaque white background, then select CPU or GPU rendering.",
      "Choose a parent folder. The app creates a new output folder, renders every included integer frame and writes completion metadata."
    ],
    "properties": [
      {
        "name": "In / Out (exclusive)",
        "value": "Integer frame range",
        "effect": "Renders In through Out−1. Use 0/120 for exactly 120 images."
      },
      {
        "name": "Width / Height",
        "value": "1–4096 pixels",
        "effect": "Fits artwork proportionally without stretching; extra margins follow the alpha/background policy."
      },
      {
        "name": "Profile / Format",
        "value": "Job overrides",
        "effect": "Starts from project defaults; choose PNG8, PNG16 or float EXR with sRGB/P3 settings."
      },
      {
        "name": "Opaque white background",
        "value": "On / Off",
        "effect": "Composites onto white for opaque delivery; otherwise retains supported transparency."
      },
      {
        "name": "Use GPU renderer",
        "value": "On / Off",
        "effect": "Selects GPU instead of CPU for this job; the evaluated scene is shared."
      },
      {
        "name": "Progress / Cancel export",
        "value": "Job state",
        "effect": "Reports completed frames and requests cancellation, with cleanup of that job’s partial files."
      }
    ],
    "sections": [
      {
        "title": "Choose the correct editing mode",
        "paragraphs": [
          "In Animate, export uses the authored camera, rig pose, channels, exposures, cues and procedural controls at the requested frame. World editing does not switch off the export camera. In Setup, current-frame export is a rest/world snapshot. Editor handles, tracking trails and onion skins are absent from rendered output. PNG/EXR sequences carry no audio."
        ]
      },
      {
        "title": "Keep the output traceable",
        "paragraphs": [
          "The app captures a document snapshot when starting a job, so live editing does not change frames halfway through a sequence. Frames use absolute shot numbers such as frame_000040.png. A final sequence.json records the completed interval, rate, dimensions, alpha/renderer and image encoding. Treat that completion file as confirmation rather than assuming a partially filled folder is finished. Existing destinations are not replaced by a sequence job."
        ]
      }
    ],
    "pitfalls": [
      {
        "problem": "The final frame is absent.",
        "solution": "Out is exclusive; increase Out by one if you intend to include that frame."
      },
      {
        "problem": "Rendering stops at a deformation pose.",
        "solution": "Inspect that sample for an invalid quad/camera near limit or another evaluation error, correct the animation and export to a new folder."
      }
    ],
    "limits": [
      "At most 10,000 frames per sequence.",
      "No resumable partial export; failed/cancelled work cleans owned partial files, while a process crash may leave incomplete files."
    ],
    "related": [
      "output-color",
      "shot",
      "camera",
      "render-queue",
      "video-export"
    ]
  },
  {
    "id": "video-export",
    "title": "Export MP4 with audio",
    "category": "Deliver",
    "summary": "Create a review movie using the scene renderer, offline audio mix and an installed FFmpeg encoder.",
    "workspace": "Deliver → Render queue → MP4 + audio",
    "mode": "Animate",
    "status": "Available",
    "image": "queue",
    "caption": "Render queue provides MP4 + audio, per-job range/size and Add current project snapshot.",
    "shortcuts": [],
    "steps": [
      "Install an available FFmpeg encoder on the Mac before attempting video output.",
      "Choose MP4 + audio in Render queue and Use current shot range and size, or enter a deliberate override.",
      "Use even width and height, add the current project snapshot, then Render queue into a chosen parent folder.",
      "Open the finished movie and review timing, framing and sound; keep the output job folder for its metadata and source frames."
    ],
    "properties": [
      {
        "name": "MP4 + audio",
        "value": "H.264 video / AAC audio",
        "effect": "Selects the current supported movie format, rather than an image sequence."
      },
      {
        "name": "In / Out",
        "value": "Half-open frame interval",
        "effect": "Defines exact rendered video frames and the matching offline audio interval."
      },
      {
        "name": "Width / Height",
        "value": "Even dimensions, up to 4096",
        "effect": "Required by this encoding path; choose 960×720 or another appropriate even size."
      },
      {
        "name": "GPU rendering",
        "value": "On / Off",
        "effect": "Chooses the scene frame backend before encoding; it does not change codec settings."
      },
      {
        "name": "Image profile/format settings",
        "value": "Not applied to MP4",
        "effect": "Video uses opaque sRGB frames converted to limited-range YUV with BT.709 primaries/matrix and sRGB transfer."
      },
      {
        "name": "Add current project snapshot",
        "value": "Freeze job",
        "effect": "Captures artwork, animation, audio and settings at enqueue time; later edits need a new snapshot."
      }
    ],
    "sections": [
      {
        "title": "An offline movie pipeline",
        "paragraphs": [
          "The job renders the requested frames, composites onto white, mixes the selected interval to 48 kHz stereo PCM and then encodes H.264/AAC. Source transparency is therefore not preserved in MP4. Lossy compression means decoded movie pixels are not byte-identical to the image sequence; inspect a frame export when judging exact artwork edges."
        ]
      },
      {
        "title": "Review and cancellation",
        "paragraphs": [
          "A successful folder retains the movie, source frames, encoder log, video metadata and an audio mix when needed. Existing movie destinations are not overwritten. Cancel stops the active encoder and cleans that job’s partial output while preserving completed batch jobs. The audio mix is timed from the rational shot rate, but device playback latency and synchronization across different players still require review. These limitations are separate from deterministic offline frame counts."
        ]
      }
    ],
    "pitfalls": [
      {
        "problem": "Video export reports no encoder.",
        "solution": "Install FFmpeg or configure the existing encoder location; the application does not bundle it."
      },
      {
        "problem": "The job rejects my dimensions.",
        "solution": "Choose even width and height for H.264 output."
      }
    ],
    "limits": [
      "Only the current H.264/AAC MP4 adapter is exposed; no embedded encoder, arbitrary codec/container menu or transparent movie output.",
      "PNG/EXR profile changes do not change MP4 delivery."
    ],
    "related": [
      "render-queue",
      "audio",
      "shot",
      "image-export",
      "output-color"
    ]
  },
  {
    "id": "render-queue",
    "title": "Snapshot render queue",
    "category": "Deliver",
    "summary": "Queue independent image or movie jobs while continuing to edit the application.",
    "workspace": "Deliver → Render queue",
    "mode": "Both",
    "status": "Available",
    "image": "queue",
    "caption": "Each queue row describes its frozen project, range, output type, image format/profile and a Remove action.",
    "shortcuts": [],
    "steps": [
      "Choose Image sequence or MP4 + audio and set the range, dimensions and renderer.",
      "For image jobs, choose format/profile. Choose Add current project snapshot to freeze the job.",
      "Repeat for another project or setting; inspect each row rather than assuming later field changes updated earlier jobs.",
      "Render queue into a parent folder and follow progress. Cancel only when the active run should stop."
    ],
    "properties": [
      {
        "name": "Use current shot range and size",
        "value": "Copy defaults into fields",
        "effect": "Refreshes the draft job settings from the active project; it does not alter snapshots already queued."
      },
      {
        "name": "Image sequence / MP4 + audio",
        "value": "Per-job output type",
        "effect": "Determines whether image profile/format or fixed movie output policy applies."
      },
      {
        "name": "In / Out and Width / Height",
        "value": "Per-job overrides",
        "effect": "Freeze an interval and output size independent of later shot changes."
      },
      {
        "name": "GPU rendering",
        "value": "Per-job choice",
        "effect": "Chooses the rendering backend captured with this snapshot."
      },
      {
        "name": "Add current project snapshot",
        "value": "Up to 32 jobs",
        "effect": "Copies the document and output settings. Later scene changes are not live-linked."
      },
      {
        "name": "Remove",
        "value": "Pending row",
        "effect": "Removes a queued snapshot without changing its source project."
      },
      {
        "name": "Render queue / Cancel running queue",
        "value": "Sequential execution",
        "effect": "Runs jobs in order; cancellation stops current work but retains completed outputs."
      },
      {
        "name": "Reveal last output folder",
        "value": "Completed/running destination",
        "effect": "Opens the saved output location when it exists."
      }
    ],
    "sections": [
      {
        "title": "Snapshots make repeated delivery predictable",
        "paragraphs": [
          "Make one job for a transparent PNG sequence, another for a smaller MP4 review, or capture several projects. Editing the live project while jobs run is supported because jobs own independent snapshots. To render a newer edit, enqueue a fresh snapshot rather than renaming an old row or assuming it follows the document."
        ]
      },
      {
        "title": "Failures and retention",
        "paragraphs": [
          "Jobs run sequentially. A failure is recorded and later jobs may continue; check batch.json for each outcome. Cancelling retains completed jobs and cleans files owned by the current partial job. Closing a source project tab does not destroy an already captured queue snapshot. Queue state itself is session-only, so save projects and record delivery settings separately before quitting. An app/process crash can leave an incomplete output folder."
        ]
      }
    ],
    "pitfalls": [
      {
        "problem": "The rendered movie lacks my newest edit.",
        "solution": "It was captured before that edit. Add a new current-project snapshot."
      },
      {
        "problem": "Render queue is unavailable.",
        "solution": "Add at least one job and wait for another active image export/queue run to finish."
      }
    ],
    "limits": [
      "Maximum 32 snapshots per queue; image/frame/package limits still apply to each job.",
      "No persistent queue history or resume-after-crash workflow."
    ],
    "related": [
      "image-export",
      "video-export",
      "output-color",
      "projects",
      "shot"
    ]
  },
  {
    "id": "projects",
    "title": "Projects, tabs, saves and recovery",
    "category": "Start here",
    "summary": "Keep artwork, animation and media together while managing independent open projects.",
    "workspace": "File menu and project tabs",
    "mode": "Both",
    "status": "Available",
    "image": "workspace",
    "caption": "Project tabs sit above task workspaces; the save state and File menu apply to the active project.",
    "shortcuts": [
      "Cmd + N",
      "Cmd + O",
      "Cmd + S",
      "Shift + Cmd + S",
      "Cmd + Z"
    ],
    "steps": [
      "Use File → New project for a blank 960×720 document, or Open for supported artwork/projects.",
      "Keep related work in separate project tabs as needed. A workspace changes tools; a project tab changes documents.",
      "Save as .riglab to package authored artwork, rigging, channels, references and supported resources.",
      "After a crash, use the recovery dialog to open an unsaved recovered copy and save it to a deliberate new destination."
    ],
    "properties": [
      {
        "name": "New / Open",
        "value": "Cmd+N / Cmd+O",
        "effect": "Creates or opens another project without discarding the current tab."
      },
      {
        "name": "Save / Save as",
        "value": "Cmd+S / Shift+Cmd+S",
        "effect": "Writes the project package; Save as establishes a separate destination."
      },
      {
        "name": "Project tab",
        "value": "Independent document",
        "effect": "Retains its own history, frame, mode, selected layer, viewport and dirty state."
      },
      {
        "name": "Close tab",
        "value": "× or File command",
        "effect": "Uses Save, Discard or Cancel for unsaved changes."
      },
      {
        "name": "Recover as new project",
        "value": "Inactive-session checkpoint",
        "effect": "Opens an unsaved copy with a new identity; it does not silently overwrite the original project."
      },
      {
        "name": "Discard checkpoint / Later",
        "value": "Recovery choices",
        "effect": "Deletes the selected recovery record or postpones the choice; unreadable records remain available for inspection."
      }
    ],
    "sections": [
      {
        "title": "What the package contains",
        "paragraphs": [
          "A .riglab file retains editable geometry, rigs, animation, controls, image assets, WAV audio and decoded reference frames. Original SVG source is retained when available; a PSD is converted to layer PNGs rather than preserving its full original Photoshop model. UI tool choices and transient drawing drafts are not authored project data. The current format is schema 12 inside a version-2 package; older supported projects migrate without modifying their source files."
        ]
      },
      {
        "title": "Avoid conflicting saves",
        "paragraphs": [
          "Tabs have independent undo histories. Switching commits current edits, stops playback and checkpoints dirty work. An already-open document identity activates its existing tab instead of opening a conflicting duplicate in that window. Saving uses atomic replacement and checks whether a known file changed externally. If another window/application changed it, use Save as to preserve both versions. Closing a window checks remaining dirty tabs and cancels active exports before completing."
        ]
      }
    ],
    "pitfalls": [
      {
        "problem": "Save asks for a new location after opening an older project.",
        "solution": "The migrated/recovered document is an unsaved copy; choose a new .riglab destination."
      },
      {
        "problem": "A save reports an external change.",
        "solution": "Preserve the current work with Save as, then compare the files rather than overwriting blindly."
      }
    ],
    "limits": [
      "Up to 16 project tabs per window.",
      "Session tabs and unfinished drawing drafts do not restore as a persistent project-tab layout."
    ],
    "related": [
      "workspace",
      "svg-import",
      "raster-import",
      "asset-library",
      "shortcuts"
    ]
  },
  {
    "id": "shortcuts",
    "title": "Keyboard and navigation reference",
    "category": "Start here",
    "summary": "Use a consistent set of workspace, tool, timeline and history shortcuts.",
    "workspace": "All workspaces; Help → Shortcuts",
    "mode": "Both",
    "status": "Available",
    "image": "workspace",
    "caption": "The workspace shell keeps mode, tool, save state and timeline transport visible; Help contains the live shortcut guide.",
    "shortcuts": [
      "Cmd + 1…5",
      "V / G / R / S",
      "A / P / B / W",
      "Space",
      "F",
      "K",
      "Escape"
    ],
    "steps": [
      "Choose a workspace with Cmd+1 through Cmd+5, then confirm Setup or Animate mode.",
      "Use the tool shortcut for the action you want; select artwork before transforming it.",
      "Use timeline shortcuts to seek or play, then insert only the intended type of key.",
      "Use Escape to cancel an active gesture and Cmd+Z to undo completed authored edits."
    ],
    "properties": [
      {
        "name": "Cmd+1 / 2 / 3 / 4 / 5",
        "value": "Draw / Rig / Animate / Scene / Deliver",
        "effect": "Changes task context; Draw/Rig normally enter Setup while the others start in Animate."
      },
      {
        "name": "V / G / R / S",
        "value": "Select / Move / Rotate / Scale",
        "effect": "Select is separate from layer transforms; transforms route to Properties while retaining the editing mode."
      },
      {
        "name": "A / P / B / W",
        "value": "Points / Draw / Bone / Weight",
        "effect": "Points requires Setup; Bone routes to rest-bone authoring and Weight to binding inspection."
      },
      {
        "name": "F",
        "value": "Fit canvas",
        "effect": "Resets viewport fit/pan; it does not resize artwork or change output dimensions."
      },
      {
        "name": "Space",
        "value": "Play/pause in Animate",
        "effect": "Reviews animation. Holding Space with a canvas drag provides viewport panning in supported canvas contexts."
      },
      {
        "name": "Left / Right; Shift",
        "value": "One frame; ten frames",
        "effect": "Seeks within the shot. Home/End goes to the first/last included frame."
      },
      {
        "name": "K",
        "value": "Key complete skeleton pose",
        "effect": "Does not key every layer or camera property; use explicit property buttons for those."
      },
      {
        "name": "Cmd+Z / Shift+Cmd+Z",
        "value": "Undo / Redo",
        "effect": "Moves through the active project’s authored history."
      },
      {
        "name": "Cmd+S / Shift+Cmd+S",
        "value": "Save / Save as",
        "effect": "Normal macOS file commands; Cmd+O opens and Cmd+N creates a project."
      },
      {
        "name": "Escape",
        "value": "Cancel active edit",
        "effect": "Cancels a drag/draft/seed pick rather than committing it; a completed edit needs Undo."
      }
    ],
    "sections": [
      {
        "title": "Focus and modifiers",
        "paragraphs": [
          "Typing fields keep their text input. Tool/workspace shortcuts are suspended while relevant dialogs or text fields own focus, so a letter typed into a layer name should not change the tool. Shift-click adds key selection, Alt-drag duplicates selected keys, and Control temporarily enables transform snapping. Shift constrains a layer move or snaps rotation to 15 degrees; with Scale it preserves proportions."
        ]
      },
      {
        "title": "Use visible context",
        "paragraphs": [
          "The same shortcut can require the right mode or selection. W exposes weights but does not bind an arbitrary image; A edits supported vector points in Setup; S chooses Scale unless the macOS command modifier makes Cmd+S a save. Read the tool hint, mode and Auto-key indicator before a large editing gesture."
        ]
      }
    ],
    "pitfalls": [
      {
        "problem": "A tool letter did nothing.",
        "solution": "Finish text editing or close the modal, then confirm the tool’s mode/selection prerequisite."
      },
      {
        "problem": "K did not key a layer transform.",
        "solution": "Use Key transforms here for position/rotation/scale. K is the skeleton-pose command."
      }
    ],
    "limits": [
      "Full keyboard-only traversal, IME and VoiceOver acceptance are still open.",
      "Shortcuts describe implemented commands, not every common convention from other animation apps."
    ],
    "related": [
      "workspace",
      "projects",
      "keyframes",
      "move",
      "points"
    ]
  },
  {
    "id": "turning",
    "title": "2.5D scenes and character turns",
    "category": "Scene",
    "summary": "Create the impression of a turn using drawings and perspective, while understanding the current 3D boundary.",
    "workspace": "Scene → Camera; Rig → Controls; Animate → Motion",
    "mode": "Both",
    "status": "Partial",
    "image": "camera-world",
    "caption": "World view exposes flat scene artwork; camera depth and drawn branches can provide a 2.5D turn workflow.",
    "shortcuts": [],
    "steps": [
      "Decide whether you need a flat spin, parallax scene, perspective card or character-facing change; these are different tasks.",
      "For a flat spin, use layer Rotate or camera Roll. For parallax, separate root planes and animate camera pan/depth.",
      "For a character-facing turn, prepare matching front, quarter and side artwork under a switch or alternate-rig group. Pose and key the transitions deliberately.",
      "Use a valid perspective quad for a sign/card effect. Scrub the entire transition and export a test before refining timing."
    ],
    "properties": [
      {
        "name": "Layer Rotate",
        "value": "In-plane angle",
        "effect": "Rotates flat artwork around its chosen pivot; it does not reveal a hidden side of the character."
      },
      {
        "name": "Camera Roll",
        "value": "In-plane view angle",
        "effect": "Spins the composed scene without changing which side of a drawing is visible."
      },
      {
        "name": "Pan / Zoom / Distance / Depth",
        "value": "Front-facing plane projection",
        "effect": "Creates depth-dependent scale and parallax, while all planes remain front-facing."
      },
      {
        "name": "Perspective quad",
        "value": "Four convex local corners",
        "effect": "Creates a projective distortion for a vector/image layer, useful for cards and signs."
      },
      {
        "name": "Switch child",
        "value": "Step choice of drawing",
        "effect": "Changes visible artwork at a chosen frame; prepare the back/side drawing explicitly."
      },
      {
        "name": "Alternate rig branch",
        "value": "Captured child/bindings/pose defaults",
        "effect": "Changes a captured branch on a shared skeleton; ordinary bone tracks can override its defaults."
      }
    ],
    "sections": [
      {
        "title": "What a turn requires",
        "paragraphs": [
          "A 2D drawing contains no automatic side or back geometry. A convincing character turn is therefore an authored animation problem: change the silhouette, overlap, eyes and facial placement across planned views, and time the drawing changes while the pose moves. Shape edits, corrective offsets and alternate drawings can help, but the current app does not provide a single automatic head-turn or 3D-rotate widget."
        ]
      },
      {
        "title": "A practical approach",
        "paragraphs": [
          "Start with three coherent drawings sharing comparable origins and proportions. Choose a front-to-quarter-to-side order and key Step branch changes at intentional transition frames. Animate ordinary unbound parent position/rotation/positive scale or bone pose to support the motion, while respecting bound-layer transform rules. For a turning card, narrow the quad while keeping it convex and switch to a separately drawn reverse face near the edge-on pose; do not collapse/cross the quad or scale through zero. Save intermediate projects so the drawing and rig decisions remain editable."
        ]
      }
    ],
    "pitfalls": [
      {
        "problem": "I cannot find pitch or yaw.",
        "solution": "They are not implemented. Choose the appropriate 2D/2.5D workflow rather than searching for an unavailable 3D control."
      },
      {
        "problem": "My turn pops at a branch change.",
        "solution": "Match registration and silhouette, add a transition drawing, and adjust the pose and change frame; switches hold discrete choices."
      }
    ],
    "limits": [
      "True pitch/yaw layer rotation, camera orbit, 3D mesh import/modeling, automatic hidden surfaces, lighting and depth of field are not implemented.",
      "These are authored 2D/2.5D alternatives, not a claim of full Moho 3D-turn parity."
    ],
    "related": [
      "camera",
      "multiplane",
      "perspective",
      "alternate-rigs",
      "switches",
      "correctives",
      "rotate"
    ]
  }
];
