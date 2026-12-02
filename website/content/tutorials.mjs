export default [
  {
    "id": "first-animation",
    "title": "Animate your first scene",
    "summary": "Learn the workspace by editing the parcel in Transform Studio, then review and save a short animation.",
    "difficulty": "Beginner",
    "duration": "20–30 min (estimate)",
    "image": "move",
    "goals": [
      "Find selection, Properties, the timeline and the current editing mode.",
      "Create or update position, rotation and scale keys deliberately.",
      "Review a shot, cancel a mistaken gesture and save your own copy."
    ],
    "prerequisites": [
      "The current macOS development preview of Rig Lab.",
      "The Transform Studio practice project below. No drawing or rigging experience is required."
    ],
    "downloads": [
      {
        "label": "Transform Studio practice project",
        "file": "transform-studio"
      }
    ],
    "steps": [
      {
        "id": "open-copy",
        "title": "Open the example and save a working copy",
        "paragraphs": [
          "Download Transform Studio, open Rig Lab, and choose File → Open. Select the .riglab file. The example already contains parcel keys; this exercise edits a real existing shot rather than starting from an empty timeline.",
          "Choose File → Save as and give the copy a name such as My first parcel animation. This preserves the downloaded example as a comparison. Project tabs are documents; Draw, Rig and Animate are workspaces inside the active document."
        ],
        "actions": [
          "Open the practice project.",
          "Save a separate .riglab copy.",
          "Choose Animate at the top of the window."
        ],
        "image": "workspace",
        "caption": "The native workspace separates the project tab, task workspaces, canvas, layer hierarchy, inspector and timeline.",
        "check": "The active project has your own filename and the Animate workspace is selected."
      },
      {
        "id": "select-parcel",
        "title": "Select the parcel without changing it",
        "paragraphs": [
          "Press V and select the group named Parcel · transform me in Layers. Filtering Layers by Parcel is useful if the character hierarchy is long. A group selection keeps the box, tape and label together.",
          "The artwork bounds, selected hierarchy row and Properties inspector refer to the same object. Selecting, seeking and fitting the view do not create animation keys. Press F if the scene is difficult to see."
        ],
        "actions": [
          "Select Parcel · transform me.",
          "Open Animate → Properties if another inspector tab is active.",
          "Notice the selected bounds and transform section."
        ],
        "image": "layers",
        "caption": "Layers and the selected-object inspector provide a stable place to confirm which object an edit will affect.",
        "check": "The whole parcel is outlined; the character is not the active transform target."
      },
      {
        "id": "anchor",
        "title": "Establish the starting pose at frame zero",
        "paragraphs": [
          "Keep the explicit mode switch on Animate. Set the frame field to 0 and leave Auto-key on. Setup changes the rest artwork; Animate changes values at the current frame.",
          "In Layer transform, choose Center for the pivot and click Key transforms here. This explicitly records position, rotation and scale, even when you have not changed their displayed values. Existing keys at the frame are updated rather than duplicated."
        ],
        "actions": [
          "Seek to frame 0.",
          "Confirm Animate mode and Auto-key on.",
          "Click Key transforms here."
        ],
        "image": "move",
        "caption": "The transform inspector contains the mode-independent axes and pivot choices plus the explicit transform-key action.",
        "check": "Position, rotation and scale channels are visible in the timeline, with a starting key at frame 0."
      },
      {
        "id": "move",
        "title": "Move the parcel at a later frame",
        "paragraphs": [
          "Seek to frame 30. Press G, then drag the parcel body a short distance up and to the right. Dragging an X or Y arrow constrains movement to that axis; holding Shift while dragging the body constrains the dominant axis.",
          "You can type precise values into Position instead. The label tells you whether the fields use parent pixels or world pixels. This practice group has an uncomplicated parent, so start with Local axes. One completed drag creates one undo entry."
        ],
        "actions": [
          "Seek to 30 before editing.",
          "Move the parcel by a small, visible amount.",
          "Try Cmd+Z once, then redo with Shift+Cmd+Z."
        ],
        "image": "move",
        "caption": "Move shows directional handles on the selected parcel and numeric position fields in Properties.",
        "check": "Seeking between frames 0 and 30 changes the parcel position while the character remains in place.",
        "tip": "Begin dragging from the parcel body rather than the amber pivot marker; dragging that marker moves the pivot, not the artwork."
      },
      {
        "id": "rotate-scale",
        "title": "Add rotation and scale around the center",
        "paragraphs": [
          "At frame 30, press R and drag around the amber center pivot. Start with a modest rotation. Holding Shift snaps the drag to 15° increments. The numeric rotation in Animate is an offset from the rest transform, so 0° means the original authored orientation.",
          "Press S and drag a corner handle to make the parcel slightly larger. Uniform scale begins enabled; around 110% is enough for this exercise. Pivot compensation may also change position so the chosen center stays fixed."
        ],
        "actions": [
          "Rotate the parcel slightly.",
          "Scale it to roughly 110% of its rest size.",
          "Leave the pivot at Center for now."
        ],
        "image": "scale",
        "caption": "Scale exposes corner handles and separate numeric scale values relative to the rest artwork.",
        "check": "The parcel grows and turns around its center rather than swinging around the document origin."
      },
      {
        "id": "middle-pose",
        "title": "Shape the motion with another pose",
        "paragraphs": [
          "Seek to frame 60, move the parcel down or left, and choose a different rotation or a smaller scale. These are design choices, not required coordinates: use the artwork bounds to judge the result. The sample already contains later keys, so the remainder of its motion stays visible.",
          "Try one deliberately wrong drag, press Escape before releasing, and confirm the gesture disappears. Auto-key checks all changed channels together. With Auto-key off, missing keys at the current frame block the edit instead of silently changing the rest artwork."
        ],
        "actions": [
          "Set a distinct pose at frame 60.",
          "Test Escape during a drag.",
          "Keep Auto-key on while learning this workflow."
        ],
        "image": "rotate",
        "caption": "The rotation handle identifies the pivot and gives an obvious canvas control for the selected group.",
        "check": "The motion has a clear start, a lifted pose and a different middle pose; cancelling a drag restores its preceding values."
      },
      {
        "id": "timing",
        "title": "Review the timing and easing",
        "paragraphs": [
          "Press Space to play, then pause. Scrub the ruler and examine the motion at several frames, especially immediately around 30 and 60. The timeline samples the current shot; playback does not author more keys.",
          "Select parcel keys and choose Smooth for eased motion or Linear for constant interpolation between their values. Curves gives a second view of easing. Avoid adding many keys before deciding whether the current motion actually needs them."
        ],
        "actions": [
          "Play and pause the shot.",
          "Scrub the ruler slowly.",
          "Compare Smooth and Linear on a selected segment."
        ],
        "image": "move",
        "caption": "The timeline places transport, Auto-key, interpolation and key operations together with the shot channels.",
        "check": "The motion remains understandable when viewed at normal playback speed, not only at its key poses."
      },
      {
        "id": "save-review",
        "title": "Save, reopen and make a preview image",
        "paragraphs": [
          "Save the .riglab copy, close that project tab when convenient, and reopen it to confirm the keys survive. The saved project contains editable artwork and animation; an exported image is only a rendered result.",
          "For a quick still, seek to a useful Animate frame and choose Deliver → Output → Export current frame. For the complete shot, continue with the delivery tutorial, which explains ranges, image sequences and video snapshots."
        ],
        "actions": [
          "Save your copy.",
          "Reopen it and check frames 0, 30 and 60.",
          "Export one current frame from Deliver → Output."
        ],
        "image": "output",
        "caption": "Deliver → Output is the starting point for a rendered current frame or image sequence.",
        "check": "The reopened project preserves your motion and the exported still matches the chosen Animate frame."
      }
    ],
    "related": [
      "workspace",
      "select",
      "move",
      "rotate",
      "scale",
      "keyframes",
      "curves",
      "projects"
    ],
    "next": "draw-character",
    "troubleshooting": [
      {
        "problem": "The parcel does not move, or the inspector says a key is missing.",
        "solution": "Confirm Animate mode, the Parcel group selection and Auto-key on. With Auto-key off, use Key transforms here at the current frame before editing."
      },
      {
        "problem": "Dragging the center marker moves a crosshair instead of the parcel.",
        "solution": "The amber marker is the pivot. Drag the artwork body or X/Y arrow for movement."
      },
      {
        "problem": "The artwork changes at every frame.",
        "solution": "Check whether the edit was made in Setup. Undo an unintended rest edit and make the animation change in Animate at a chosen frame."
      }
    ]
  },
  {
    "id": "draw-character",
    "title": "Draw a complete vector character",
    "summary": "Build Nova from simple shapes and pen paths, organize the body parts, then prepare clean artwork for rigging.",
    "difficulty": "Beginner",
    "duration": "45–75 min (estimate)",
    "image": "character-art",
    "goals": [
      "Build a readable full-body character using current native drawing tools.",
      "Keep moving body parts on separate, named vector layers.",
      "Use point editing and shared styles without accidentally drawing animation keys."
    ],
    "prerequisites": [
      "A new 960 × 720 Rig Lab document.",
      "A mouse or trackpad is enough. Pressure-sensitive painting is not required.",
      "Use the finished Nova artwork as a visual reference or a starting point for later tutorials."
    ],
    "downloads": [
      {
        "label": "Nova finished artwork",
        "file": "character-art"
      }
    ],
    "steps": [
      {
        "id": "blank",
        "title": "Start with an empty project and one character group",
        "paragraphs": [
          "Choose File → New project, then Draw. Confirm Setup mode so the work defines the rest artwork. A new project starts at 960 × 720; use the timeline settings button if you need to inspect the canvas dimensions.",
          "In Layers, click the plus icon labeled New group. Rename the selected group Nova in Properties. Return to Draw → Drawing → Draw and choose Nova in the destination-group menu. This keeps the body parts together without merging their geometry."
        ],
        "actions": [
          "Create a new project.",
          "Create and name the Nova group.",
          "Choose it as the drawing destination."
        ],
        "image": "drawing",
        "caption": "The Draw inspector offers shape modes, a destination group and fill/stroke settings.",
        "check": "New shapes appear inside Nova in the layer hierarchy, and the document is in Setup."
      },
      {
        "id": "silhouette",
        "title": "Block in the head and torso",
        "paragraphs": [
          "Enable Fill, choose a skin color, and choose Ellipse. Drag a head near the upper-middle of the canvas. Switch to Rectangle for a simple torso, or use Pen for a tapered jacket: click its corners, enable Close pencil / pen path, and finish with Enter or Finish path.",
          "Keep the figure large enough to inspect. In the practice artwork, Nova is centered around x480, with the head above the torso and space below for the legs. The exact coordinates are a drawing aid, not a constraint."
        ],
        "actions": [
          "Draw the head silhouette and name it Head silhouette.",
          "Draw the body and name it Torso.",
          "Use different flat colors to distinguish skin and clothing."
        ],
        "image": "character-shapes",
        "caption": "The blocked-in character establishes a simple silhouette before rigging details are added.",
        "check": "The character reads as a head and body at a small view size; the shapes are separate layers."
      },
      {
        "id": "arms",
        "title": "Draw arms as separate moving pieces",
        "paragraphs": [
          "Use Pen or narrow rectangles for an upper arm and forearm on each side, then Ellipse or a rounded pen shape for each hand. Allow a little overlap at shoulders and elbows so a rotated joint does not reveal a gap.",
          "Name the artwork paths Back upper sleeve, Back forearm, Back hand, Front upper sleeve, Front forearm and Front hand. Front and Back are role names for the example, not a required layer-type setting. Bone names later distinguish upper arms from their sleeve artwork."
        ],
        "actions": [
          "Create upper-arm, forearm and hand paths for both sides.",
          "Overlap pieces slightly at the joints.",
          "Rename each path before adding more detail."
        ],
        "image": "character-art",
        "caption": "Nova keeps articulated body parts separate so the rigging exercise can bind and test them independently.",
        "check": "Selecting a forearm highlights only that path, not the torso or the entire character."
      },
      {
        "id": "legs",
        "title": "Add thighs, shins and feet",
        "paragraphs": [
          "Draw a thigh, shin and foot for each leg, again leaving small overlaps at knees and ankles. Keep the feet broad enough that you can judge contact with the ground during a walk cycle.",
          "Use the artwork names Back thigh artwork, Back shin artwork, Back shoe, Front thigh artwork, Front shin artwork and Front shoe to match the practice project. Their left/right positions on the screen can differ from a character’s anatomical left/right; consistent labels matter more than choosing a naming convention."
        ],
        "actions": [
          "Build both leg chains from three separate shapes.",
          "Make the knee and ankle joins readable.",
          "Check the feet against a common ground level."
        ],
        "image": "character-art",
        "caption": "The complete standing artwork provides distinct leg segments and feet for the later walk exercise.",
        "check": "The figure has two complete arms and two complete legs, with named parts and a coherent standing silhouette."
      },
      {
        "id": "face",
        "title": "Add a face and a small amount of detail",
        "paragraphs": [
          "Use small filled ellipses for eyes and a Pen path for the mouth. A short stroke can provide a nose or clothing seam. Use Stroke width deliberately: the brush produces a uniform vector outline rather than a pressure-varying painted mark.",
          "Create a group named Head inside Nova and put Head silhouette, hair and face details inside it through their Setup parent menus. This organizes the head without merging its paths; the rigging exercise will bind each visible head path. Keep clothing accents as named paths. Detail is useful only if the silhouette already works."
        ],
        "actions": [
          "Add eyes and a mouth.",
          "Group the head silhouette, hair and face details inside Head.",
          "Use the Layers ordering controls and watch the canvas to place back limbs behind the torso."
        ],
        "image": "character-art",
        "caption": "Finished Nova artwork combines flat vector parts with restrained face and clothing details.",
        "check": "The eyes and mouth are visible, and layer overlap is intentional around shoulders and hips."
      },
      {
        "id": "points",
        "title": "Refine contours with the Points tool",
        "paragraphs": [
          "Press A in Setup to activate Points. Select a vector shape and drag an anchor or handle. Anchors are square and handles are circular. Moving an anchor normally carries its adjacent handles; hold Alt for independent movement.",
          "Use this to soften the head, taper a sleeve or adjust a foot. Press Escape during a mistaken edit to cancel it. In UX2, V selects artwork and G moves layers; use A when you intend to change a path’s actual points."
        ],
        "actions": [
          "Select a large clothing shape.",
          "Refine a few anchors or handles with A.",
          "Undo once to compare before and after."
        ],
        "image": "points",
        "caption": "Point editing exposes the anchors and handles of the selected vector shape in Setup.",
        "check": "Only the selected contour changes; the whole layer does not accidentally translate."
      },
      {
        "id": "styles",
        "title": "Create a small reusable palette",
        "paragraphs": [
          "Set the drawing Fill, Stroke and Width to a combination you want to reuse. Open Drawing → Styles, type a name such as Jacket teal, and click Create style from brush. Select a clothing shape and click Link selected shape. Repeat the linking action for each intended path.",
          "Updating a style affects all linked shapes. Detach selected shape, keep paints creates an independent paint choice when one part needs an exception. Gradients imported from SVG may be retained, but this exercise uses the solid paints exposed by the current native style editor."
        ],
        "actions": [
          "Create a named clothing style.",
          "Link several intended paths.",
          "Change its paint, click Update style from these paints, and check every linked part."
        ],
        "image": "styles",
        "caption": "Reusable vector styles keep a character’s linked fills and outlines consistent.",
        "check": "A style change updates the intended clothing parts together and leaves unlinked skin shapes alone."
      },
      {
        "id": "organize",
        "title": "Check the hierarchy and rigging readiness",
        "paragraphs": [
          "Filter Layers by forearm, shin or foot to verify the names are unambiguous. Toggle visibility to identify any stray or duplicate paths. Lock a background or guide if you added one, but leave character pieces unlocked for binding.",
          "Place a part in another group through the parent menu in Setup Properties rather than assuming a drag-and-drop layer workflow. Reparenting preserves its world placement. Avoid combining all limbs into a single path simply to tidy the list; a useful hierarchy keeps their motion independent."
        ],
        "actions": [
          "Confirm all body-part names.",
          "Inspect visibility and overlap.",
          "Save as Nova artwork.riglab."
        ],
        "image": "layers",
        "caption": "The searchable hierarchy helps identify and organize individual shapes before rigging.",
        "check": "You can select every moving part independently and save/reopen the complete character without missing pieces."
      },
      {
        "id": "handoff",
        "title": "Compare the finished artwork and keep a clean master",
        "paragraphs": [
          "Open the supplied finished artwork in another project tab if you want a comparison. Its role is to show a rig-ready organization, not to require an exact copy of Nova’s proportions.",
          "Keep the artwork-only file, then create a separate Save as copy before adding bones. This gives you a clean rest-art master and a dedicated rigging project. Continue with the rigging course when the silhouettes, joints and names are ready."
        ],
        "actions": [
          "Compare your own design with the finished artwork.",
          "Save a separate rigging copy.",
          "Continue to Build and test a character rig."
        ],
        "image": "character-art",
        "caption": "The finished artwork is the starting point for the separate rigging practice project.",
        "check": "You have a saved artwork master and a second file ready for bones."
      }
    ],
    "related": [
      "pencil",
      "ellipse",
      "rectangle",
      "pen",
      "points",
      "layers",
      "styles",
      "brush"
    ],
    "next": "rig-character",
    "troubleshooting": [
      {
        "problem": "A new shape appears in the wrong place in the hierarchy.",
        "solution": "Check the drawing destination group. In Setup, use the parent menu to move the shape while preserving its world placement."
      },
      {
        "problem": "V no longer drags the path’s points.",
        "solution": "That is intentional in UX2. Use A for Points in Setup and G for whole-layer movement."
      },
      {
        "problem": "Changing a fill affects several parts unexpectedly.",
        "solution": "Inspect linked styles. Update a shared style deliberately, or detach the selected shape while keeping its paints before making an independent change."
      }
    ]
  },
  {
    "id": "rig-character",
    "title": "Build and test a character rig",
    "summary": "Create a connected two-bone arm, bind the artwork, then extend the same method to Nova’s legs and body.",
    "difficulty": "Beginner to intermediate",
    "duration": "45–60 min (estimate)",
    "image": "character-bones",
    "goals": [
      "Place and name rest bones without posing them accidentally.",
      "Choose rigid binding for separate cutout parts and weights for continuous shapes.",
      "Test FK and connected two-bone IK before animating a shot."
    ],
    "prerequisites": [
      "The Nova artwork project, or your own named vector body parts.",
      "Use a Save as copy before changing the rig.",
      "The supplied rigged project is a completed comparison, not a rigging wizard."
    ],
    "downloads": [
      {
        "label": "Nova artwork to rig",
        "file": "character-art"
      },
      {
        "label": "Nova completed rig",
        "file": "character-rig"
      }
    ],
    "steps": [
      {
        "id": "rest",
        "title": "Inspect the rest artwork and open Skeleton",
        "paragraphs": [
          "Open the artwork copy, choose Rig → Skeleton and confirm Setup. The left Skeleton list selects bones; Layers selects artwork. Those selections are retained separately, which is useful when binding a chosen shape to a chosen bone.",
          "Check the elbow, knee and ankle overlaps before placing bones. A rig can transform existing geometry, but it cannot invent missing joint coverage. Keep the character in its neutral rest arrangement while building the skeleton."
        ],
        "actions": [
          "Open Rig → Skeleton.",
          "Confirm Setup mode.",
          "Fit the artwork and inspect all joint locations."
        ],
        "image": "character-art",
        "caption": "The unrigged artwork gives clear shoulder, elbow, hip and knee locations for the rest skeleton.",
        "check": "The rest character is visible and no pose animation has been authored."
      },
      {
        "id": "upper-arm",
        "title": "Draw the first upper-arm bone",
        "paragraphs": [
          "Click New root, or use B and hold Alt while starting an independent root. Drag from the shoulder toward the elbow, then release. The drag defines a head, length and rest angle.",
          "Select the new bone in Skeleton and name it Front upper arm. In Setup the inspector edits rest properties: Length changes the bone’s extent; Rest changes its authored orientation; Head in parent space positions its head relative to its parent. A root has no parent."
        ],
        "actions": [
          "Draw shoulder to elbow.",
          "Name the bone Front upper arm.",
          "Adjust its tip and rest properties to match the artwork."
        ],
        "image": "skeleton",
        "caption": "Skeleton exposes rest-bone creation, naming, parenting, head position, length and angle.",
        "check": "The upper-arm bone points from the shoulder joint to the elbow, rather than from the elbow back to the shoulder."
      },
      {
        "id": "forearm",
        "title": "Create a connected forearm child",
        "paragraphs": [
          "Keep Front upper arm selected, choose + Draw bone and drag toward the wrist. The selected parent’s tip supplies the new head. Name the child Front forearm.",
          "Connected heads matter for the simple two-bone IK mode. If the child was placed with a gap, select it and use Snap head to parent tip. That action attaches the joint while preserving the child’s rest orientation. Reparenting by itself preserves placement; it does not guarantee a connected joint."
        ],
        "actions": [
          "Create Front forearm as a child.",
          "Confirm the indentation in Skeleton.",
          "Snap the child head to the parent tip if needed."
        ],
        "image": "character-bones",
        "caption": "The staged skeleton shows named chains aligned to the articulated character parts.",
        "check": "The forearm head coincides with the upper-arm tip and the forearm tip reaches the wrist."
      },
      {
        "id": "rigid-bind",
        "title": "Bind separate cutout pieces to the intended bone",
        "paragraphs": [
          "Select the bone Front upper arm in Skeleton, switch the left panel to Layers, and select the artwork path Front upper sleeve. Open Rig → Binding and scroll to ARTWORK BINDING if necessary. Click Rigid to bone. The bone and artwork deliberately have different names.",
          "Repeat for the forearm. The hand can follow the forearm rigidly if it does not need its own bone. Repeat the operation for any separate clothing or detail paths that should follow that segment. Binding a vector path does not automatically bind its sibling paths."
        ],
        "actions": [
          "Bind Front upper sleeve to the bone Front upper arm.",
          "Bind the forearm and hand paths to Front forearm.",
          "Check the displayed binding summary for each path."
        ],
        "image": "binding",
        "caption": "The binding inspector applies rigid or weighted binding to the selected artwork while retaining the selected bone.",
        "check": "Each selected arm piece reports a rigid binding to its intended bone."
      },
      {
        "id": "first-test",
        "title": "Test FK before building the remaining skeleton",
        "paragraphs": [
          "Switch the explicit mode to Animate and use World view for bone handles. Select Front upper arm in Skeleton. The FK slider changes its pose relative to rest; FK tip lets you drag a bone tip to rotate that bone.",
          "Leave Auto-key on for this test, seek to frame 0 first and make only a small bend. Undo the test changes if you want to keep the rigging file free of test keys. If artwork stays behind, a path was not bound; if the wrong part follows, inspect the selected bone and binding rather than rebuilding everything."
        ],
        "actions": [
          "Choose Animate mode and World view.",
          "Rotate the upper arm, then the forearm.",
          "Undo the test pose changes."
        ],
        "image": "character-bound",
        "caption": "The bound-character stage is ready to test whether the intended shapes follow their bone chains.",
        "check": "Upper-arm motion carries the forearm through the chain, and the hand follows the forearm."
      },
      {
        "id": "weights",
        "title": "Understand when automatic and manual weights help",
        "paragraphs": [
          "Nova’s separate cutout pieces can remain rigid. A continuous sleeve or other single vector path crossing a joint is a different case: it can blend between two bones instead of following just one.",
          "For such a continuous path, return to Setup, open Allowed bones for auto weights, choose only the relevant upper-arm and forearm bones, then click Apply auto weights. This replaces that path’s manual weights. Use W or Point weights to inspect anchors; adjust influence sliders and Include adjacent handles where the curve needs matching tangents. Do not apply every bone in a full-body rig without a reason.",
          "The staged first-arm example demonstrates a weighted Front forearm influenced by the upper-arm/forearm pair, alongside a rigid upper sleeve and hand. The completed full rig uses separate rigid limb parts for an easy cutout walk. A continuous flexible sleeve is a design alternative, not a prerequisite for completing Nova."
        ],
        "actions": [
          "Keep the separate Nova pieces rigid for this exercise.",
          "Use the weighted workflow only on a continuous path crossing a joint.",
          "Test and correct an elbow bend before continuing."
        ],
        "image": "weights",
        "caption": "The weight tool exposes per-point influences for weighted vector artwork; it is an alternative to rigid cutout binding.",
        "check": "You can explain why a rigid forearm and a continuous flexible sleeve need different binding choices.",
        "tip": "Assign 100% to selected bone is useful for a point that should follow one allowed bone completely; the tool normalizes the remaining influences."
      },
      {
        "id": "legs-body",
        "title": "Extend the same method to legs and the rest of the body",
        "paragraphs": [
          "Return to Setup. Build Back thigh → Back shin → Back foot and Front thigh → Front shin → Front foot, with each shin head at its thigh tip. Place feet along the sole direction. Add torso/head and opposite-arm bones as needed, then bind each corresponding path.",
          "The supplied rig also demonstrates named Hip root, Torso and Head bones. You can first create independent branches and then use the parent menu to organize them; reparenting preserves their rest placement. Do not snap an intentionally offset shoulder or hip head onto a parent tip just to remove the offset."
        ],
        "actions": [
          "Create and name both leg chains.",
          "Create the remaining arm and body bones.",
          "Bind all visible body and detail paths, then save."
        ],
        "image": "character-bones",
        "caption": "The completed rest skeleton has named body and limb branches rather than anonymous bones.",
        "check": "Every moving artwork path has an intentional binding, and unrelated limbs do not influence one another."
      },
      {
        "id": "ik",
        "title": "Test the connected two-bone IK mode",
        "paragraphs": [
          "In Animate and World view, select a shin or forearm whose parent forms a connected two-bone chain. Choose Two-bone IK in the bone inspector and drag the selected child’s tip. The solver changes both joint angles to approach the pointer.",
          "Use Reverse IK bend if the knee or elbow bends the wrong way. Keep the target within the chain’s reach for the first test. This immediate mode is different from the persistent IK targets in Controls; those can solve a longer named chain after angle keys and require their own target animation."
        ],
        "actions": [
          "Choose a connected shin or forearm.",
          "Try Two-bone IK and Reverse IK bend.",
          "Undo test keys and return to a clean neutral frame if desired."
        ],
        "image": "ik",
        "caption": "The IK targets inspector is the separate persistent-target workflow; immediate FK / Two-bone IK is selected in the bone inspector.",
        "check": "The parent and child rotate together, and undo restores the prior pose."
      },
      {
        "id": "rig-audit",
        "title": "Run a final rig check and save the rig master",
        "paragraphs": [
          "Bend every knee and elbow through its expected range. Look for uncovered joints, unintended influences, flipped bend directions and details that fail to follow. Add Angle limits only where they help; a limit that excludes a needed pose will clamp the result.",
          "Save the rig master and reopen it. Keep rest-art fixes in Setup and posing in Animate. In UX2, layer transforms on bone-bound artwork are intentionally handled in Setup; use the rig controls for animated motion instead of trying to move a bound limb with G."
        ],
        "actions": [
          "Check all major joints.",
          "Save and reopen the rig.",
          "Create a separate copy for the walk cycle."
        ],
        "image": "character-bound",
        "caption": "The finished bound character is the reusable master for posing and the walk-cycle exercise.",
        "check": "The reopened rig retains bone names, hierarchy and bindings, and each limb still passes its bend test."
      }
    ],
    "related": [
      "skeleton",
      "binding",
      "weights",
      "fk-ik",
      "ik-targets",
      "correctives",
      "projects"
    ],
    "next": "walk-cycle",
    "troubleshooting": [
      {
        "problem": "The art stays still while the bone moves.",
        "solution": "Select the individual path and verify its binding. Binding one path does not automatically bind its siblings, and a saved raster image is not a weighted vector sleeve."
      },
      {
        "problem": "Two-bone IK is unavailable or produces an unexpected joint.",
        "solution": "Select the child of a connected two-bone chain, confirm the parent, and snap the child head to the parent tip in Setup when that joint should be connected."
      },
      {
        "problem": "An elbow caves in after automatic weights.",
        "solution": "Limit allowed bones to the relevant chain, then inspect and correct the points and adjacent handles. Reapplying auto weights replaces existing manual corrections."
      }
    ]
  },
  {
    "id": "walk-cycle",
    "title": "Create a 24-frame walk cycle",
    "summary": "Pose an in-place walk, refine its contact and passing phases, and export a seamless one-second loop.",
    "difficulty": "Intermediate",
    "duration": "60–90 min (estimate)",
    "image": "walk-contact",
    "goals": [
      "Create a readable sequence of contact and passing poses.",
      "Use keys, interpolation and frame stepping to control a loop.",
      "Understand the exclusive shot Out and avoid exporting a duplicate closing frame."
    ],
    "prerequisites": [
      "The completed Nova rig or the supplied walk-cycle project.",
      "Familiarity with selecting bones, FK posing and basic keying.",
      "This is an in-place stylized walk. Foot planting still needs manual review; there is no automatic walk-cycle generator or ground-contact solver."
    ],
    "downloads": [
      {
        "label": "Nova rig to animate",
        "file": "character-rig"
      },
      {
        "label": "Completed walk-cycle study",
        "file": "walk-cycle"
      }
    ],
    "steps": [
      {
        "id": "range",
        "title": "Prepare a range that can hold the closing key",
        "paragraphs": [
          "Save a new copy of the rig. Open Shot settings from the timeline’s settings button. Set In 0, Out 25 and FPS 24/1 while authoring. Out is exclusive, so a temporary Out of 25 lets the frame field reach 24.",
          "The final loop will export frames 0–23. Frame 24 is a retained closing pose equal to frame 0, used to make the interpolation meet the start. You will shorten Out to 24 after placing it."
        ],
        "actions": [
          "Save as Nova walk study.riglab.",
          "Set the temporary shot to [0,25) at 24/1 fps.",
          "Choose Animate mode, World view and Auto-key on."
        ],
        "image": "shot",
        "caption": "The timeline’s settings button opens Shot settings; the walk practice range shown here is frames 0–23.",
        "check": "The frame field can seek to 24 and playback is in Animate mode."
      },
      {
        "id": "contact",
        "title": "Build the first contact pose at frame zero",
        "paragraphs": [
          "Seek to 0. Pose one thigh forward and the other backward so the feet form a clear stride. A starting suggestion is roughly 15–25° of opposite thigh motion; the correct sign and amount depend on each bone’s rest orientation. Bend the knees just enough to avoid a rigid scissor look.",
          "Counter-rotate the feet so their soles have a useful relationship to the ground. Swing the opposite arm forward. Use modest torso/head counter-rotation for balance. These are local pose angles, not absolute world orientations. Press K to record a complete pose."
        ],
        "actions": [
          "Make the front/back leg silhouettes clearly different.",
          "Set foot and arm angles.",
          "Press K at frame 0."
        ],
        "image": "walk-contact",
        "caption": "The contact study shows the two legs in opposite parts of the stride with a clear supporting-ground relationship.",
        "check": "The silhouette reads as a stride and all intended bone channels have a frame-0 pose key."
      },
      {
        "id": "passing",
        "title": "Create the first passing pose at frame six",
        "paragraphs": [
          "Seek to 6. Bring the passing leg toward the body center, bend its knee and lift its foot enough to clear the ground. The supporting leg is more extended. Move the arms toward their halfway swing positions.",
          "Avoid letting a foot flip as you compensate for parent rotations. Check the foot in world view while adjusting the foot bone’s local angle. Press K again when the pose is coherent; the complete pose makes later refinement easier to reason about."
        ],
        "actions": [
          "Pose frame 6 as the legs pass.",
          "Check clearance of the moving foot.",
          "Key the complete pose with K."
        ],
        "image": "walk-passing",
        "caption": "The passing study emphasizes a bent moving leg and a readable supporting leg.",
        "check": "The moving foot clears the ground and the legs do not merge into an unreadable shape."
      },
      {
        "id": "opposite",
        "title": "Reverse the roles at frame twelve",
        "paragraphs": [
          "Seek to 12 and construct the opposite contact: the leg that was back is now forward, and the arm swing reverses. Use the first contact as a visual comparison, not a demand for perfectly mirrored numeric signs.",
          "The rest axes, shoulder offsets and foot shapes may be asymmetric. Adjust each local angle until the opposite contact has similar stride length and weight. Press K to store the pose."
        ],
        "actions": [
          "Create the opposite stride at 12.",
          "Reverse the arm swing.",
          "Compare the two contact silhouettes."
        ],
        "image": "walk-opposite",
        "caption": "The opposite contact exchanges the front/back roles of the two leg chains.",
        "check": "Frames 0 and 12 have similar visual stride strength, with the supporting sides exchanged."
      },
      {
        "id": "second-pass",
        "title": "Add the second passing pose at frame eighteen",
        "paragraphs": [
          "Seek to 18 and repeat the passing logic with the other leg. Keep the body’s visual balance similar to frame 6 while exchanging the leg and arm roles.",
          "Scrub between 12 and 18 while posing. This catches a knee that bends through the wrong direction or a foot that clips the other leg before you spend time on more keys. Press K once the pose reads correctly."
        ],
        "actions": [
          "Pose and key frame 18.",
          "Scrub the second half slowly.",
          "Correct bend direction and foot clearance."
        ],
        "image": "walk-passing",
        "caption": "Use the passing-pose principles again for the second half, with the legs exchanging roles.",
        "check": "The two halves have comparable timing and the passing foot remains clear of the ground."
      },
      {
        "id": "close",
        "title": "Make frame twenty-four exactly match the start",
        "paragraphs": [
          "Seek back to 0 and note or copy the intended bone angle values. Then seek to 24 and reproduce that complete pose, pressing K. If you are using the completed practice file, the supplied closing keys already provide this comparison.",
          "For a precise duplicate through key operations, select only the frame-0 keys you want to duplicate, use Key actions with Offset 24, and choose Duplicate by offset. Do not include other frames or duplicate onto existing frame-24 keys: collisions are rejected rather than overwriting silently."
        ],
        "actions": [
          "Make the closing pose equal to frame 0.",
          "Use a carefully selected offset duplicate or reproduce the values.",
          "Check each foot and hand at the seam."
        ],
        "image": "walk-timeline",
        "caption": "The walk study’s docked channel curves provide a second view of timing; the duplicate closing pose is retained at frame 24 outside the final export range.",
        "check": "Jumping between 0 and 24 produces no visible change in the character pose."
      },
      {
        "id": "breakdowns",
        "title": "Add down/up breakdowns only where they improve the walk",
        "paragraphs": [
          "Review frames 3, 9, 15 and 21. You can key a slightly more compressed supporting leg after contact and a clearer lift before the next contact. Small torso or Hip root rotations can add weight shift; they are not a substitute for a translation-based pelvis controller.",
          "Use the rig’s available controls and judge the silhouette. The current basic bone pose channels are angular, and this lesson does not assume a dedicated hip-height or automatic foot-lock control. Add K only after the breakdown improves the motion; unnecessary full-pose keys can make timing harder to edit."
        ],
        "actions": [
          "Inspect the four optional breakdown frames.",
          "Add small, intentional knee, foot and body-angle adjustments.",
          "Keep a version before adding extra keys for comparison."
        ],
        "image": "walk-passing",
        "caption": "Breakdowns refine leg compression and clearance between the major contact and passing poses.",
        "check": "The added poses improve weight and clarity rather than introducing extra bumps or abrupt changes."
      },
      {
        "id": "plant-easing",
        "title": "Refine planted feet and channel easing",
        "paragraphs": [
          "Scrub one frame at a time with Left/Right. Compare each supporting foot against a fixed point on the ground. Correct foot angle and joint poses where it slides, penetrates or lifts too early. Connected two-bone IK can help place an ankle, but the solver does not remember an automatic ground contact across the shot.",
          "Select the relevant keys and compare Linear with Smooth. Smooth pauses at each segment endpoint, which can make an over-keyed walk stop-and-go. Use Curves for deliberate easing and review the motion at speed; a mathematically smooth curve is not automatically a convincing step."
        ],
        "actions": [
          "Review every support interval frame by frame.",
          "Correct the foot with FK or connected two-bone IK.",
          "Tune interpolation on the affected channels."
        ],
        "image": "curves",
        "caption": "The docked curve view helps inspect the easing of selected animation channels while foot placement is reviewed on the canvas.",
        "check": "No obvious support-foot slip or unexpected easing pause remains in the one-second cycle."
      },
      {
        "id": "loop-export",
        "title": "Trim to twenty-four exported frames and test the seam",
        "paragraphs": [
          "Return to Shot settings and set Out to 24. This retains the closing keys at 24 but exports only frames 0–23. Enable Loop and watch several repetitions. A duplicate exported frame at the end would create an avoidable hold.",
          "Save and reopen the project, then export an image sequence from Deliver → Output with In 0, Out 24. It should contain exactly 24 frames at 24 fps. Continue to the delivery course to package a video or queue additional versions."
        ],
        "actions": [
          "Change Out from 25 to 24.",
          "Loop playback and inspect the seam.",
          "Save and export exactly [0,24)."
        ],
        "image": "walk-timeline",
        "caption": "The completed walk’s channel curves are reviewed alongside a half-open 24-frame shot range.",
        "check": "The exported sequence contains 24 images, and the loop returns smoothly from frame 23 to frame 0."
      }
    ],
    "related": [
      "shot",
      "timeline",
      "keyframes",
      "curves",
      "skeleton",
      "fk-ik",
      "image-export",
      "actions"
    ],
    "next": "textures-and-brushes",
    "troubleshooting": [
      {
        "problem": "The frame field will not reach 24.",
        "solution": "Temporarily set Shot Out to 25 while authoring the closing key. Set it back to 24 for a 24-image export."
      },
      {
        "problem": "The loop pauses at its seam.",
        "solution": "Compare poses 0 and 24 exactly, export only 0–23, and inspect interpolation near the endpoints. Do not export a duplicate frame 24."
      },
      {
        "problem": "The support foot slides even though the joint angles are smooth.",
        "solution": "Smooth angles do not guarantee a planted world-space foot. Review each support interval frame by frame and adjust the relevant leg and foot poses or connected IK target position."
      }
    ]
  },
  {
    "id": "textures-and-brushes",
    "title": "Style strokes and mask a texture",
    "summary": "Use the vector brush settings that exist today, then combine raster artwork with an alpha mask for a textured jacket.",
    "difficulty": "Beginner to intermediate",
    "duration": "30–45 min (estimate)",
    "image": "texture-mask",
    "goals": [
      "Control a uniform vector stroke and reuse its style.",
      "Import a texture image without replacing the current project.",
      "Clip texture to a silhouette through a direct-child alpha mask and choose a blend mode."
    ],
    "prerequisites": [
      "Nova artwork or another unrigged vector character.",
      "A PNG texture you have the right to use, or the provided texture practice assets.",
      "Rig Lab currently has no bitmap painting canvas, pressure-sensitive brush engine or texture-brush preset editor. This tutorial uses the implemented alternatives."
    ],
    "downloads": [
      {
        "label": "Texture and masking practice project",
        "file": "texture-art"
      },
      {
        "label": "Practice grain texture PNG",
        "file": "texture-image"
      }
    ],
    "steps": [
      {
        "id": "stroke",
        "title": "Create a clean vector stroke",
        "paragraphs": [
          "Choose Draw and Setup, then Drawing → Draw. Enable Stroke, choose its color and set Width. Choose Pencil for a dragged path or Pen for placed points. Turn Fill off for an open seam or detail line.",
          "Width is uniform along the vector outline and is measured in artwork units; it is not tablet pressure. Smooth pencil / pen curves changes the curve construction for new paths, while Close pencil / pen path connects the end back to the start."
        ],
        "actions": [
          "Draw a short clothing seam or decorative line.",
          "Try a small width such as 2–4.",
          "Finish a pen path with Enter or Finish path."
        ],
        "image": "drawing",
        "caption": "The native drawing options expose fill, uniform stroke, width, closure and curve smoothing.",
        "check": "The mark is a selectable vector path with the intended outline, not a painted bitmap layer."
      },
      {
        "id": "apply-outline",
        "title": "Apply the current brush outline to an existing path",
        "paragraphs": [
          "Select a vector shape in Layers, return to the Draw tab, and use Apply brush stroke to selected shape. This explicitly applies the current outline settings to that path. Merely changing the brush controls configures future drawing; it does not repaint every existing shape.",
          "Use Cmd+Z to compare before and after. If a shape is linked to a reusable style, detach it when you want an independent paint change, or update the shared style when all linked parts should change together."
        ],
        "actions": [
          "Select one existing clothing path.",
          "Apply the brush stroke deliberately.",
          "Undo and redo to inspect the difference."
        ],
        "image": "drawing",
        "caption": "The drawing pane includes a selected-shape outline action in addition to settings for future marks.",
        "check": "Only the intended shape receives the outline change."
      },
      {
        "id": "shared-style",
        "title": "Save the look as a reusable vector style",
        "paragraphs": [
          "Open Drawing → Styles, type a useful style name and choose Create style from brush. Link selected shape assigns that style to one selected vector path; repeat for the other clothing parts that should match.",
          "Change the style controls and click Update style from these paints to update all linked shapes. A style provides fill and outline consistency; it is not a raster texture or a procedural noise material."
        ],
        "actions": [
          "Create a clothing or seam style.",
          "Link the intended paths.",
          "Update the style once and inspect its linked-shape count."
        ],
        "image": "styles",
        "caption": "Styles share vector paints across linked shapes and make later palette changes deliberate.",
        "check": "A shared style change updates the intended set of paths together."
      },
      {
        "id": "import-texture",
        "title": "Insert a raster texture into the current scene",
        "paragraphs": [
          "Download the practice grain PNG, choose Draw → Assets and Import PSD / PNG into this scene, and select the PNG. Use the import-into-scene action rather than Open PSD / PNG in new tab, which creates a separate document.",
          "The texture remains raster artwork. Use Setup and G/R/S to place it over the jacket at a useful scale. A small texture enlarged too far will reveal its pixels; a vector silhouette does not turn the image into a resolution-independent material."
        ],
        "actions": [
          "Import the PNG into the active scene.",
          "Name the inserted artwork clearly.",
          "Position it over the jacket in Setup."
        ],
        "image": "texture-import",
        "caption": "The imported texture is a real image layer inserted into the artwork scene.",
        "check": "The texture appears in the same project as Nova, with the original vector clothing still present."
      },
      {
        "id": "mask-group",
        "title": "Create a dedicated texture group and mask silhouette",
        "paragraphs": [
          "Keep the original colored Torso outside the new effect group as the base. Create a group named Jacket texture. Duplicate the Torso silhouette, rename the duplicate Jacket silhouette mask, and put that duplicate inside the group alongside the imported texture artwork.",
          "Use the parent menu in Setup Properties to reparent the layers. The mask must be a direct child of Jacket texture; the texture may be another direct child group containing its image. Reparenting preserves world placement, so inspect the overlap rather than repositioning everything from memory."
        ],
        "actions": [
          "Create Jacket texture.",
          "Put Jacket silhouette mask and the texture inside the new group.",
          "Keep the original base-color clothing outside and behind the texture group."
        ],
        "image": "texture-mask",
        "caption": "The masking practice groups a silhouette with texture content while retaining the character’s base artwork.",
        "check": "The group has a clear silhouette child for the mask and separate texture content; the base jacket remains visible behind it."
      },
      {
        "id": "choose-mask",
        "title": "Use the silhouette as an alpha mask",
        "paragraphs": [
          "Select Jacket texture and open Draw → Drawing → Compositing. Choose the silhouette child in the alpha-mask menu. Its rendered alpha now clips the other children, and the mask child itself is excluded from the group’s visible content.",
          "A fully opaque silhouette reveals the texture inside its shape. Transparent parts hide it. Leave Invert alpha mask off for an ordinary jacket clip; enabling it reverses which regions are revealed. This is an alpha operation, not a grayscale-luminance mask."
        ],
        "actions": [
          "Select the effect group, not the image alone.",
          "Choose Jacket silhouette mask as the alpha-mask source.",
          "Check that texture outside the jacket disappears."
        ],
        "image": "texture-mask",
        "caption": "The texture-mask stage demonstrates an alpha-clipped group rather than a painted texture brush.",
        "check": "The texture is confined to the jacket silhouette and the mask is not rendered as a second visible jacket shape."
      },
      {
        "id": "blend",
        "title": "Choose a blend mode that serves the artwork",
        "paragraphs": [
          "Start with Normal to verify the mask. Then compare Multiply for dark texture or Screen for light marks. Overlay increases contrast around the underlying tones and may be too strong for a subtle fabric effect.",
          "Blend behavior depends on the texture’s actual colors and alpha. Keep the original character readable. Group opacity can reduce an effect, but evaluate it against the composition instead of assuming one numeric value fits every texture."
        ],
        "actions": [
          "Compare Normal, Multiply, Screen and Overlay.",
          "Choose the least distracting result.",
          "Adjust the texture group’s opacity if needed."
        ],
        "image": "compositing",
        "caption": "Compositing offers four group blend modes and an explicit alpha-mask source.",
        "check": "The jacket retains its color and silhouette, with texture acting as detail rather than overwhelming it."
      },
      {
        "id": "save-texture",
        "title": "Save and check the textured result in output",
        "paragraphs": [
          "Save the project and reopen it. Imported image resources, mask references and vector styles are packaged with the .riglab file, so the project should not depend on the PNG’s original folder afterward.",
          "Export a current Animate frame to compare the mask and blend result outside the editor. The viewport’s selection, points and rig guides are editing aids; they do not belong in the rendered image. Raster mesh deformation is not implemented, so do not expect a texture image to bend like weighted vector sleeve geometry."
        ],
        "actions": [
          "Save and reopen the project.",
          "Export one current frame.",
          "Inspect the jacket at the intended output size."
        ],
        "image": "texture-mask",
        "caption": "The completed texture treatment remains editable as grouped artwork, image content and an alpha mask.",
        "check": "The reopened project and exported image retain the same masked texture without relying on an external file path."
      }
    ],
    "related": [
      "brush",
      "texture",
      "styles",
      "raster-import",
      "compositing",
      "asset-library",
      "image-export"
    ],
    "next": "turn-character",
    "troubleshooting": [
      {
        "problem": "The texture covers the whole canvas.",
        "solution": "Check that the intended effect group is selected, the silhouette is a direct child, and that child is chosen as the alpha-mask source."
      },
      {
        "problem": "The mask shape appears as an extra colored jacket.",
        "solution": "The chosen mask child should be excluded from visible content. Confirm you chose the duplicate inside the effect group, not a separate original silhouette outside it."
      },
      {
        "problem": "The texture fails to bend with a rigged sleeve.",
        "solution": "The current raster artwork does not gain vector skinning or raster mesh deformation. Keep this exercise on a static jacket area, use rigidly moving cutout content where supported, or author vector detail for a flexible vector limb."
      }
    ]
  },
  {
    "id": "turn-character",
    "title": "Create a graphic character turn",
    "summary": "Author front, quarter and side views, switch between them, and add restrained 2.5D presentation without pretending the app has a 3D modeler.",
    "difficulty": "Intermediate",
    "duration": "45–75 min (estimate)",
    "image": "turn-quarter",
    "goals": [
      "Build alternate view drawings with a consistent pivot and silhouette.",
      "Animate an explicit Step switch between front, quarter and side views.",
      "Understand where camera depth, roll and perspective help—and where true 3D rotation is unavailable."
    ],
    "prerequisites": [
      "The character artwork or the supplied turn study.",
      "Comfort with drawing groups, point editing and basic keying.",
      "This is a drawn-view turn. Rig Lab currently has no true yaw/pitch rotation, 3D mesh modeler or 3D file import."
    ],
    "downloads": [
      {
        "label": "Nova graphic turn study",
        "file": "character-turn"
      },
      {
        "label": "Nova artwork",
        "file": "character-art"
      }
    ],
    "steps": [
      {
        "id": "plan-views",
        "title": "Plan a drawn turn, not a hidden 3D object",
        "paragraphs": [
          "Decide which views communicate the action. This exercise uses Front, Quarter and Side head drawings. A switch replaces one drawing with another; the software does not infer the unseen side of a face or interpolate a 3D head from a flat image.",
          "Open a working copy of the artwork in Setup. The supplied turn project provides finished views for comparison. If you create a full-body turn later, draw or capture each body branch deliberately rather than expecting the camera to reveal unpainted geometry."
        ],
        "actions": [
          "Choose front, quarter and side as the three authored views.",
          "Save a separate turn-study file.",
          "Keep the rest artwork in Setup while creating variants."
        ],
        "image": "turn-front",
        "caption": "The front stage establishes the first authored view used in the graphic turn.",
        "check": "You have a clear plan for three drawings and understand that the turn uses replacement artwork."
      },
      {
        "id": "view-groups",
        "title": "Create the view hierarchy with a shared origin",
        "paragraphs": [
          "Start from the supplied artwork’s Head group. Select Nova and use New group to create Head views inside it. Select Head, use its Setup parent menu to put it inside Head views, and rename it Front. This retains the visible placement while changing the organization.",
          "Use the ordinary Duplicate layer action on Front twice, then rename the independent copies Quarter and Side. Avoid linked copies when the path geometry must differ. Head views should now have exactly those three direct child groups, each containing a complete head drawing.",
          "Keep a consistent neck attachment and apparent head scale. Toggle the variants’ visibility temporarily while drawing, then restore visibility before enabling the switch. A switch will choose among the three direct children, not among deeply nested individual eye paths."
        ],
        "actions": [
          "Create Head views and reparent/rename the original Head group as Front.",
          "Duplicate Front independently as Quarter and Side.",
          "Confirm all three complete drawings share a useful neck attachment."
        ],
        "image": "layers",
        "caption": "A named hierarchy makes the three direct-child view drawings easy to identify before enabling switch behavior.",
        "check": "Each direct child is a complete view and selecting Head views does not merge their geometry."
      },
      {
        "id": "quarter",
        "title": "Draw the quarter view with deliberate facial spacing",
        "paragraphs": [
          "Use A in Setup to adjust the duplicated head contour, or draw a new contour with Pen. Move the far eye toward the face edge, change the nose profile, and adjust the hair and ear silhouette. A convincing quarter view needs redesigned spacing, not just a uniform horizontal squeeze.",
          "Use G/R/S in Setup for small placement and scale corrections. Keep changes confined to the Quarter child. Reusing a clothing or skin style can preserve colors while the geometry differs."
        ],
        "actions": [
          "Author the Quarter contour and feature positions.",
          "Check the face at the same display size as Front.",
          "Keep the neck attachment aligned."
        ],
        "image": "turn-quarter",
        "caption": "The quarter stage is a separately authored drawing with changed facial proportions and silhouette.",
        "check": "The quarter view reads as a direction change and does not visibly jump away from its attachment point."
      },
      {
        "id": "side",
        "title": "Create the side silhouette",
        "paragraphs": [
          "Draw the forehead, nose, mouth and chin profile as intentional shapes. Hide the far eye when appropriate and simplify features that are not visible from the side. Preserve the character’s color palette and overall head volume.",
          "Do not add a second visible eye merely to match the front drawing’s layer count. Switch children may contain different numbers of paths. The important requirement is a coherent view with a useful shared attachment point."
        ],
        "actions": [
          "Author the Side child as a complete profile.",
          "Review nose, eye and hair placement.",
          "Compare all three views against the same neck position."
        ],
        "image": "turn-side",
        "caption": "The side stage supplies actual profile artwork rather than an unsupported yaw operation.",
        "check": "The profile reads cleanly and all three views still feel like the same character."
      },
      {
        "id": "enable-switch",
        "title": "Make the parent group a switch",
        "paragraphs": [
          "Select Head views, open Rig → Controls → Switches, and click Make selected group a switch. With Setup active, choose Front as the default child. Only the selected direct child contributes its artwork; None intentionally hides every view.",
          "This does not delete the unused children. Their geometry remains editable in the project and can be selected in Layers. If an individual child’s own visibility is off, selecting it in the switch does not override that visibility setting."
        ],
        "actions": [
          "Configure Head views as a switch.",
          "Choose Front as its Setup default.",
          "Confirm the other drawings remain in the hierarchy."
        ],
        "image": "turn-front",
        "caption": "The front view is the default state of a switch whose other authored children remain available in the project.",
        "check": "Exactly one complete head view is rendered, with the others retained as alternate children."
      },
      {
        "id": "key-turn",
        "title": "Key the three choices in Animate",
        "paragraphs": [
          "Switch to Animate and use the same Controls → Switches page. Choose Front at frame 0, Quarter at frame 8 and Side at frame 16. Choosing a different switch child in Animate inserts a Step key explicitly.",
          "If Front already matches the current choice at frame 0, use Animate → Properties → Add layer channel to add/select its switch-child channel and use + Key channel here. An unchanged dropdown choice by itself does not guarantee a new key. Switch channels are discrete, so they do not use Smooth interpolation between different drawings."
        ],
        "actions": [
          "Record Front at 0, Quarter at 8 and Side at 16.",
          "Add an explicit initial switch key if necessary.",
          "Scrub and confirm each choice holds until the next key."
        ],
        "image": "timeline",
        "caption": "The timeline holds discrete switch choices; the drawings change at authored keyframes rather than rotating through a 3D surface.",
        "check": "The head changes at the intended frames, with no accidental blank interval between views."
      },
      {
        "id": "presentation",
        "title": "Add optional camera depth or roll with the right expectations",
        "paragraphs": [
          "Scene → Camera can frame the shot with pan, zoom, roll and distance. Depth separates front-facing planes for parallax. These controls can make the presentation more dimensional, but roll rotates the composition in its own plane; it does not turn the head’s left side toward the camera.",
          "For depth, use separate root-level scene groups and Add depth controls on the intended plane. Positive Z is farther away and negative Z is nearer. Keep size at neutral camera can preserve the original layout while camera pan reveals parallax. Keep near-limit errors and sorting changes visible during review."
        ],
        "actions": [
          "Try a small camera pan or zoom on a copy.",
          "Compare Camera view with World edit view.",
          "Use plane depth only when the scene hierarchy calls for it."
        ],
        "image": "camera",
        "caption": "The Camera inspector provides 2.5D framing and depth controls, distinct from the authored head-view switch.",
        "check": "You can identify which effect comes from replacing artwork and which comes from camera framing."
      },
      {
        "id": "polish-turn",
        "title": "Polish the view changes and save the study",
        "paragraphs": [
          "Watch the turn at speed and adjust the switch timing to suit the action. Add extra drawn quarter views when a three-view change feels too abrupt; the solution is more authored artwork or deliberate timing, not an unavailable 3D-rotation property.",
          "Perspective quads can skew supported artwork and alternate rig branches can hold different pose/binding captures, but neither generates unseen anatomy. Finish by saving, reopening and exporting a short preview to check the turn without selection guides."
        ],
        "actions": [
          "Review the head attachment and silhouette at every change.",
          "Adjust timings or author another view when needed.",
          "Save and export a short preview."
        ],
        "image": "turn-quarter",
        "caption": "The final graphic turn combines deliberate view drawings with controlled timing and optional 2.5D framing.",
        "check": "The preview communicates the intended turn and the project retains each editable alternate view."
      }
    ],
    "related": [
      "turning",
      "switches",
      "alternate-rigs",
      "perspective",
      "camera",
      "multiplane",
      "keyframes"
    ],
    "next": "export-shot",
    "troubleshooting": [
      {
        "problem": "The head disappears when changing a view.",
        "solution": "Check the switch choice is not None, the chosen child is a direct child of Head views, and that child’s own visibility is enabled."
      },
      {
        "problem": "The head jumps when switching from Front to Quarter.",
        "solution": "Compare the artwork’s local attachment point, placement and scale. Re-align the authored drawings in Setup rather than hiding the jump with extra camera keys."
      },
      {
        "problem": "Camera roll does not reveal the side of the face.",
        "solution": "Roll is an in-plane camera rotation. Use the authored Side drawing or another drawn view; true 3D yaw/pitch is not implemented."
      }
    ]
  },
  {
    "id": "export-shot",
    "title": "Deliver a finished shot",
    "summary": "Verify the editable project, choose the right image format, and render image or video snapshots with clear ranges and output checks.",
    "difficulty": "Beginner to intermediate",
    "duration": "20–35 min (estimate)",
    "image": "output",
    "goals": [
      "Save an editable master and verify the exact frame range.",
      "Choose PNG8, PNG16 or EXR according to the receiving workflow.",
      "Render a frozen image/video job and review the actual output."
    ],
    "prerequisites": [
      "An animated project such as Transform Studio or Nova’s walk study.",
      "Writable output storage with room for the image sequence.",
      "Video encoding requires an externally installed FFmpeg; it is not bundled with the current development preview. PCM16 WAV is the supported audio import format."
    ],
    "downloads": [
      {
        "label": "Transform Studio shot",
        "file": "transform-studio"
      },
      {
        "label": "24-frame walk study",
        "file": "walk-cycle"
      }
    ],
    "steps": [
      {
        "id": "master",
        "title": "Save and verify the editable master",
        "paragraphs": [
          "Save the .riglab project before delivery, then reopen it if you have made a major structural change. Review an early, middle and late frame. Confirm the intended project tab is active; the current frame and selection do not identify a project by themselves.",
          "The project is the editable master. Image sequences and MP4s are output files, so keep the .riglab copy even after a successful render. Recovery is useful for interrupted work but does not replace choosing a clear saved filename."
        ],
        "actions": [
          "Save the master.",
          "Confirm the active project tab.",
          "Review several frames for missing artwork or broken bindings."
        ],
        "image": "workspace",
        "caption": "Project tabs keep separate documents and histories; verify the intended document before creating a delivery snapshot.",
        "check": "The saved project reopens with its artwork, rig, keys and intended frame settings."
      },
      {
        "id": "range",
        "title": "Set the exact range, rate and dimensions",
        "paragraphs": [
          "Open Shot settings from the timeline. In is included and Out is excluded: [0,120) at 24/1 fps is five seconds and contains 120 images. The walk study uses [0,24), with its closing key at 24 retained but not exported.",
          "Set the canvas/output dimensions deliberately. Export dialogs and queue jobs can have their own range and size overrides, so checking the project alone is not enough. Changing FPS retains frame positions and changes their duration; it does not automatically retime every key to preserve seconds."
        ],
        "actions": [
          "Check In, exclusive Out and FPS.",
          "Confirm the intended dimensions.",
          "Count the expected frames as Out minus In."
        ],
        "image": "shot",
        "caption": "The timeline’s settings button opens Shot settings; the walk practice range shown here is frames 0–23.",
        "check": "You can state the expected frame count and duration before starting the render."
      },
      {
        "id": "camera",
        "title": "Check the actual output composition",
        "paragraphs": [
          "Enter Animate and review Camera view when the authored camera is enabled. World view is an editing space; Animate exports still use the project camera even when you are editing in World view.",
          "Look at the canvas edges, foreground planes, masks, blend modes and reference layers. A video reference marked Reference only is omitted from exports. Onion skins and selection/rig guides are editor aids and are not part of the delivered image."
        ],
        "actions": [
          "Inspect Camera view at representative frames.",
          "Verify whether reference footage should be included.",
          "Check edges, masks and foreground overlap."
        ],
        "image": "camera-world",
        "caption": "World edit view and authored camera output serve different purposes; review the composed shot before delivery.",
        "check": "The intended artwork is framed correctly and no essential element depends on an editor-only overlay."
      },
      {
        "id": "format",
        "title": "Choose image format and color profile",
        "paragraphs": [
          "Choose Deliver → Output. PNG8 is a practical first delivery with transparency. PNG16 stores higher-depth output values; Display P3 output converts the completed image and embeds its profile. EXR stores linear premultiplied RGBA for a receiving compositing workflow.",
          "The current renderer authors and composites in 8-bit encoded sRGB SDR. Choosing PNG16 or float EXR does not add lost drawing precision, HDR lighting or wide-gamut authoring. Use tagged sRGB for a straightforward baseline, and confirm a profile-aware receiving tool when choosing Display P3."
        ],
        "actions": [
          "Choose the requested format and profile.",
          "Use PNG8 + sRGB for the first comparison if there is no external requirement.",
          "Agree on straight PNG alpha versus premultiplied linear EXR with the receiving workflow."
        ],
        "image": "output",
        "caption": "Deliver → Output exposes project image-profile and format defaults, with explicit renderer limits.",
        "check": "The chosen format matches the receiving application and you know how it interprets alpha and color."
      },
      {
        "id": "test-still",
        "title": "Export and inspect a current frame first",
        "paragraphs": [
          "Seek to a representative Animate frame and choose Export current frame. Open the result in a suitable image viewer or compositor. Check appearance, transparency and framing at the intended size before rendering the complete range.",
          "Profile handling differs across viewers. Compare a tagged image in a color-aware application rather than judging a Display P3 conversion in a tool that ignores its profile. This is a workflow check, not a calibrated-monitor certification."
        ],
        "actions": [
          "Export one useful frame.",
          "Inspect the image dimensions, alpha and appearance.",
          "Correct project or output settings before the full render."
        ],
        "image": "output",
        "caption": "A current-frame export is a small, concrete check of the intended delivery settings.",
        "check": "The exported still has the expected content, dimensions and transparency."
      },
      {
        "id": "sequence",
        "title": "Render an image sequence to a new folder",
        "paragraphs": [
          "Choose Export image sequence. Review its In, Out, dimensions, color/format and GPU setting; those values may override project defaults. Choose a new destination folder so an existing render is not replaced.",
          "Each integer frame is sampled through the same frame evaluator as preview. Watch progress and let the job finish. Cancellation or failure cleans files owned by the current job where possible; it is not a resume system. A completed sequence has its frame files and sequence summary."
        ],
        "actions": [
          "Review every override in the export dialog.",
          "Render into a new folder.",
          "Confirm the number of image files equals Out minus In."
        ],
        "image": "output",
        "caption": "The output workflow begins from project defaults and allows per-export settings before rendering.",
        "check": "The sequence is complete, contains the expected number of frames, and its first/last images match the intended range."
      },
      {
        "id": "audio-video",
        "title": "Prepare sound and a video snapshot when needed",
        "paragraphs": [
          "For sound, choose Animate → Audio → Audio clips and Import PCM16 WAV at current frame. Set the clip Start frame, Source In/Out, Gain and Mute deliberately. The waveform is a timing aid; test playback, but inspect the final encoded result separately.",
          "For video, choose Deliver → Render queue, select MP4 + audio and Use current shot range and size. MP4 uses an opaque white-backed sRGB pipeline with H.264 video and AAC sound; image profile/format settings do not change that policy. Use even dimensions, such as 960 × 720."
        ],
        "actions": [
          "Import and align supported WAV audio if required.",
          "Choose MP4 + audio in Render queue.",
          "Check the range and even output dimensions."
        ],
        "image": "audio",
        "caption": "Audio clips expose timing, trims, gain and mute independently of the video render settings.",
        "check": "The sound clip aligns with the shot and the video settings meet the current encoder requirements."
      },
      {
        "id": "snapshot",
        "title": "Add the frozen job and render the queue",
        "paragraphs": [
          "Click Add current project snapshot. The queued job captures the document and output settings at that moment; later live edits do not revise the queued snapshot. Add another snapshot only when you intend another version.",
          "Choose Render queue and an output parent folder. Jobs run sequentially, and failures are recorded per job rather than silently reported as success. Keep a note of which job represents the approved version; the current UI queue is not a persistent production job-history database."
        ],
        "actions": [
          "Add the intended snapshot.",
          "Render the queue.",
          "Read the final job status and output location."
        ],
        "image": "queue",
        "caption": "The render queue stores frozen image/video jobs so output does not follow later edits accidentally.",
        "check": "The intended job completes, and its settings match the version you meant to deliver."
      },
      {
        "id": "review-delivery",
        "title": "Review the files, then archive the project with them",
        "paragraphs": [
          "Play the completed MP4 in a normal media player. Check the start/end, frame cadence, white background where applicable, sound presence and audible timing. H.264/AAC are lossy, so decoded MP4 pixels are not expected to be byte-identical to the PNG source frames.",
          "Keep the editable .riglab master, the approved output and enough naming/context to reproduce the delivery. Reopen the master once more if the shot is important. A successful encode is only one part of delivery; the final check is whether the actual file communicates the intended animation."
        ],
        "actions": [
          "Review the actual rendered images or video.",
          "Check sound and the loop seam where applicable.",
          "Keep the editable master and approved deliverables together."
        ],
        "image": "queue",
        "caption": "Completed output should be reviewed alongside its frozen-job settings and editable project master.",
        "check": "The delivered files open successfully, match the approved shot and are accompanied by the editable project."
      }
    ],
    "related": [
      "projects",
      "shot",
      "camera",
      "output-color",
      "image-export",
      "video-export",
      "render-queue",
      "audio"
    ],
    "next": null,
    "troubleshooting": [
      {
        "problem": "There is one extra image or the loop holds on its first pose.",
        "solution": "Check exclusive Out. A 24-frame loop is [0,24), even when a closing key is stored at frame 24."
      },
      {
        "problem": "The queue renders an older version of the shot.",
        "solution": "Queued jobs are frozen snapshots. Remove the obsolete job and add a new current project snapshot after the intended edits."
      },
      {
        "problem": "MP4 fails to encode.",
        "solution": "Check the reported encoder diagnostic, FFmpeg availability, a new writable destination, even dimensions, and valid range/settings. Keep the image sequence as a rendering check."
      },
      {
        "problem": "The video background is white instead of transparent.",
        "solution": "The current MP4 pipeline is opaque. Deliver PNG or EXR images when transparency is required."
      }
    ]
  }
];
