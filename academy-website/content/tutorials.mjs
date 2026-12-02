export default [
  {
    "id": "simple-face",
    "kind": "tutorial",
    "chapter": "drawing",
    "title": "Draw a simple face",
    "summary": "Use three shape types, selected paints and a clear layer hierarchy to create a readable face.",
    "difficulty": "Beginner",
    "minutes": 20,
    "intro": "A small face is a useful first project: there are few moving parts, but it teaches the persistent workspace, finished vector paths and deliberate selection. Use the supplied starter if you want the same canvas as the screenshots. Times in this academy are estimates, not measured completion requirements. The supplied starter already contains the Head silhouette; inspect and refine it before adding the missing features. If you want to draw the silhouette from scratch, do that in a separate blank copy.",
    "prerequisites": [
      "Rig Lab 0.31 or later with the persistent workspace.",
      "Read Workspace and Setup versus frame zero."
    ],
    "objectives": [
      "Draw an ellipse and an open mouth path.",
      "Distinguish shape selection from point editing.",
      "Name and save a small editable project."
    ],
    "steps": [
      {
        "title": "Prepare the workspace",
        "layer": "Face",
        "tool": "Layers; Setup; Window menu",
        "action": "Open the starter and use Save as for your own copy. Keep Setup active. Inspect the existing Face group and Head in Layers before drawing anything. Open Layers and Style / Properties from Window if either is hidden; Home restores the canvas view.",
        "values": "Suggested canvas 960 × 720; no animation keys required.",
        "expected": "A clean drawing destination and a predictable view.",
        "verify": "Selecting the Face group highlights that group in Layers.",
        "fix": "If a panel is missing, use Window → Restore Default Layout rather than creating a second project.",
        "screen": "simple-face-start",
        "stage": "start"
      },
      {
        "title": "Inspect or redraw the head silhouette",
        "layer": "Head inside Face",
        "tool": "Draw Shape / Ellipse",
        "action": "The starter already supplies Head. Select it with Select Shape (Q), inspect its Fill in Style and refine it with Edit Points (T). To practice Ellipse from scratch, use a separate blank document or deliberately remove the supplied Head first; do not leave two overlapping heads.",
        "values": "Suggested skin #EFBD99; outline #263B45 at 2–3 px; Shift constrains a circle.",
        "expected": "One intended closed, filled Head shape remains inside Face.",
        "verify": "Use Select Shape (Q) and confirm only Head is selected.",
        "fix": "If only an outline appears, enable Fill; if the shape was created elsewhere, drag it into Face in Layers.",
        "screen": "simple-face-start",
        "stage": "start"
      },
      {
        "title": "Add and duplicate the eyes",
        "layer": "Eye left; Eye right",
        "tool": "Ellipse; Layers Duplicate",
        "action": "Continue the starter by adding one small dark ellipse. Name it Eye left, duplicate it independently in Layers, place the copy with Move Layer and name it Eye right. If continuing from the checkpoint, inspect the existing eyes rather than adding another pair.",
        "values": "Two equal eyes; dark fill #263B45; leave comfortable space from the head edge.",
        "expected": "Two separate editable eye shapes.",
        "verify": "Toggle each eye’s visibility to identify the correct path.",
        "fix": "Do not edit Head points to move an eye; select the eye layer before moving it.",
        "screen": "simple-face-checkpoint",
        "stage": "checkpoint"
      },
      {
        "title": "Draw the mouth",
        "layer": "Mouth",
        "tool": "Pen Path (A); Style",
        "action": "Turn Fill off and Stroke on. Click a small open mouth path and finish with Return. Use Edit Points (T) to adjust its anchors or handles; pressing Q only selects the finished shape.",
        "values": "Suggested stroke 3 px; Close path off for a smile line.",
        "expected": "A visible open vector mouth.",
        "verify": "The mouth has no accidental filled triangle.",
        "fix": "Cancel an unfinished path with Escape before switching tools; turn Fill off if the mouth looks like a wedge.",
        "screen": "simple-face-checkpoint",
        "stage": "checkpoint"
      },
      {
        "title": "Balance the expression",
        "layer": "Face and its children",
        "tool": "Select Shape; Move Layer; Edit Points",
        "action": "Adjust eye spacing and mouth placement while checking the face at a smaller zoom. Keep the contour and face details separately named so later blinking or expressions do not require redrawing the head.",
        "values": "Small changes of a few scene pixels are enough; use selected-layer numeric fields for precision.",
        "expected": "A readable expression and a clean hierarchy.",
        "verify": "Hide and show Face: all facial artwork travels together.",
        "fix": "If a detail stays visible, it is outside the intended group; reparent it in Layers.",
        "screen": "simple-face-finished",
        "stage": "finished"
      },
      {
        "title": "Save and reopen",
        "layer": "Face",
        "tool": "File → Save; Project Information",
        "action": "Save the editable .riglab project. Open it again and select the individual paths. No rendered PNG is needed to preserve the artwork; the project is the editable master.",
        "values": "Use a distinct filename such as Face practice.riglab.",
        "expected": "A reusable, editable face rather than a flattened picture.",
        "verify": "Head, both eyes and Mouth retain their names and paints after reopen.",
        "fix": "If an imported older starter opens as migrated/unsaved, choose Save as to preserve the original.",
        "screen": "simple-face-finished",
        "stage": "finished"
      }
    ],
    "sections": [
      {
        "title": "Why separate shapes matter",
        "paragraphs": [
          "A finished head and an eye can share the same appearance while remaining different objects. Independent parts make selection, visibility and later switch animation understandable."
        ]
      },
      {
        "title": "Current drawing vocabulary",
        "paragraphs": [
          "Freehand (F) draws a uniform vector path, Pen Path (A) places anchors, Edit Points (T) edits the chosen path, and Select Shape (Q) chooses finished artwork. These are the current workspace shortcuts."
        ]
      }
    ],
    "pitfalls": [
      {
        "problem": "Clicking does not move the mouth points.",
        "solution": "Choose Edit Points, stay in Setup and select the Mouth path. Shape selection and point manipulation are separate tools."
      },
      {
        "problem": "The face has many accidental duplicate lines.",
        "solution": "Finish or cancel the current path before changing tools. Delete only the selected unwanted paths, with Undo available."
      }
    ],
    "exercises": [
      "Create a second expression by duplicating Face and moving only its eyes and mouth.",
      "Make an open mouth as a filled ellipse while keeping the smile line as a separate hidden alternative."
    ],
    "demo": {
      "type": "native-stages",
      "start": "simple-face-start",
      "checkpoint": "simple-face-checkpoint",
      "finished": "simple-face-finished",
      "caption": "Compare the real starter, checkpoint and completed native project states."
    },
    "related": [
      "workspace",
      "vector-basics",
      "fill-stroke-styles",
      "layer-management",
      "blinking-eyes"
    ],
    "sourceFiles": [
      "docs/ui/persistent-workspace.md",
      "apps/editor/src/ui/tools.rs",
      "apps/editor/src/ui/art_ui.rs"
    ]
  },
  {
    "id": "cartoon-character",
    "kind": "tutorial",
    "chapter": "layers",
    "title": "Construct a complete cartoon character",
    "summary": "Build Nova from named, overlapping vector body parts ready for later rigging.",
    "difficulty": "Beginner",
    "minutes": 50,
    "intro": "A rig cannot repair a silhouette that is difficult to read or invent artwork missing behind a joint. Build the character as a collection of intentional parts before placing a skeleton. The practice character uses flat colors and simple overlap instead of requiring advanced illustration techniques. The starter already has the simple head/face and torso block-in. Use those existing shapes as the starting design and add the missing articulated limbs.",
    "prerequisites": [
      "Complete Simple face or open the supplied artwork starter.",
      "Understand Setup and basic Layers selection."
    ],
    "objectives": [
      "Create distinct head, torso, limb and foot artwork.",
      "Control painter order and joint overlap.",
      "Keep a clean artwork-only master."
    ],
    "steps": [
      {
        "title": "Block the silhouette",
        "layer": "Nova; Head; Torso",
        "tool": "Setup; Ellipse; Pen Path",
        "action": "Open the starter and save your own copy. Inspect the existing Nova group, head/face and Torso instead of drawing another set on top. Refine the block-in with Setup tools and keep enough room below it for the legs.",
        "values": "Suggested canvas 960 × 720; Head above Torso; leave room below for two legs.",
        "expected": "The existing head and body remain a single readable block-in, ready for additional parts.",
        "verify": "The character is recognizable when the view is reduced.",
        "fix": "If the figure is cramped, adjust the whole group with Move/Scale Layer in Setup before adding details.",
        "screen": "cartoon-character-start",
        "stage": "start"
      },
      {
        "title": "Build articulated arms",
        "layer": "Front upper sleeve; Front forearm; Front hand; Back counterparts",
        "tool": "Pen Path; Ellipse; Layers",
        "action": "Create each upper sleeve, forearm and hand as a separate path. Allow slight overlap around the elbow and shoulder so rotating a cutout part later will not expose the background.",
        "values": "Use the supplied Nova part names; keep front/back roles consistent.",
        "expected": "Both arms have three distinct moving pieces.",
        "verify": "Select a forearm: its sleeve and hand should not become the same selected path.",
        "fix": "If pieces were combined accidentally, return to the starter or redraw the few paths rather than assuming a bone can split one shape.",
        "screen": "cartoon-character-start",
        "stage": "start"
      },
      {
        "title": "Add legs and feet",
        "layer": "Front thigh artwork; Front shin artwork; Front shoe; Back counterparts",
        "tool": "Pen Path; Layers order",
        "action": "Draw two leg chains with small knee and ankle overlaps. Use separate shoes. Reorder the back parts behind the torso and inspect the canvas instead of assuming every arrow means “bring forward.”",
        "values": "Feet share a ground level; suggested knee overlap about 15–25 px at this canvas size.",
        "expected": "Separate legs with no obvious standing gaps.",
        "verify": "Temporarily hide the front leg to inspect the back leg coverage.",
        "fix": "A gap under a knee usually needs more source overlap, not more animation keys.",
        "screen": "cartoon-character-checkpoint",
        "stage": "checkpoint"
      },
      {
        "title": "Organize the head and detail",
        "layer": "Head group and its child paths",
        "tool": "New group; drag/drop parenting; Style",
        "action": "Keep the head silhouette, hair and face paths in Head. Put clothing seams near the corresponding limb in the hierarchy. Use meaningful names and the filter field to find parts quickly.",
        "values": "Head is a group; its visible child paths remain independently editable.",
        "expected": "A hierarchy that explains the drawing.",
        "verify": "Hiding Head hides every face detail, and hiding a sleeve does not hide the whole arm.",
        "fix": "If a detail stays behind, drag it under the intended parent while preserving its placement.",
        "screen": "cartoon-character-checkpoint",
        "stage": "checkpoint"
      },
      {
        "title": "Unify the palette",
        "layer": "Torso and sleeve paths",
        "tool": "Style / Properties; reusable styles",
        "action": "Use a small set of fill and outline colors. Create a reusable style from the current paints and link only the intended clothing paths. Detach a path when it needs an independent exception.",
        "values": "Suggested teal clothing #63D0B9; dark contours #286B64; skin #EFBD99.",
        "expected": "Consistent clothing paints without merging geometry.",
        "verify": "Changing the clothing style affects clothing, not the eyes or skin.",
        "fix": "Inspect style links before changing a paint that unexpectedly affects several paths.",
        "screen": "cartoon-character-finished",
        "stage": "finished"
      },
      {
        "title": "Create a rigging copy",
        "layer": "Nova",
        "tool": "File → Save as; Layers inspection",
        "action": "Save an artwork-only master and a second rigging copy. Check each moving path, inherited locks, eye states and group membership before proceeding to bones.",
        "values": "Suggested files Nova artwork.riglab and Nova rig.riglab.",
        "expected": "A stable handoff into rigging.",
        "verify": "All major joints have coverage and every moving part can be selected separately.",
        "fix": "Do not lock limb artwork until binding is complete; locks inherited from a parent also block edits.",
        "screen": "cartoon-character-finished",
        "stage": "finished"
      }
    ],
    "sections": [
      {
        "title": "Artwork names and bone names",
        "paragraphs": [
          "Nova uses artwork such as Front upper sleeve and a later bone named Front upper arm. Keeping those names distinct makes it easier to verify whether the current selection is geometry or a skeleton controller."
        ]
      },
      {
        "title": "Cutout and flexible designs",
        "paragraphs": [
          "Separate overlapping pieces work well with rigid binding. A single sleeve spanning a joint can use blended point weights. Decide which design you need before adding detail."
        ]
      }
    ],
    "pitfalls": [
      {
        "problem": "A limb rotates but reveals a hole.",
        "solution": "Increase the source artwork overlap in Setup, then test the same bend again."
      },
      {
        "problem": "The correct shape cannot be selected.",
        "solution": "Check visible/locked ancestors, use the Layers filter, and select the specific child path rather than its organizing group."
      }
    ],
    "exercises": [
      "Create a second jacket color using a duplicated or detached style.",
      "Compare a rigid two-piece elbow with a separately drawn continuous flexible sleeve."
    ],
    "demo": {
      "type": "native-stages",
      "start": "cartoon-character-start",
      "checkpoint": "cartoon-character-checkpoint",
      "finished": "cartoon-character-finished",
      "caption": "Compare the real starter, checkpoint and completed native project states."
    },
    "related": [
      "layer-types",
      "layer-management",
      "masking-blending",
      "arm-rig",
      "full-body-skeleton"
    ],
    "sourceFiles": [
      "apps/editor/examples/learning-fixtures.rs",
      "docs/ui/layers.md",
      "docs/ui/drawing.md"
    ]
  },
  {
    "id": "bouncing-ball",
    "kind": "tutorial",
    "chapter": "animation",
    "title": "Animate a bouncing ball",
    "summary": "Use position, squash and curve timing to turn a simple circle into a readable bounce.",
    "difficulty": "Beginner",
    "minutes": 30,
    "intro": "A bounce teaches timing before skeleton complexity. The ball is an unbound layer, so normal layer transforms are the right controls. Start with the main vertical motion, then add a restrained squash at contact.",
    "prerequisites": [
      "Know Select Shape and Move/Scale Layer.",
      "Read Timeline and Setup versus frame zero."
    ],
    "objectives": [
      "Create explicit position and scale keys.",
      "Use the ground as a visual contact reference.",
      "Review a loop without exporting its duplicate closing frame."
    ],
    "steps": [
      {
        "title": "Prepare the ball and floor",
        "layer": "Ball; Ground",
        "tool": "Setup; Layers",
        "action": "Open the starter and identify Ball and Ground. Keep the floor locked if useful. Put the ball’s transform pivot at Center and save a working copy.",
        "values": "Ball is an independent unbound layer; suggested shot 24 fps.",
        "expected": "A clean object-animation setup.",
        "verify": "Moving Ball in Setup does not move the floor.",
        "fix": "Do not create bones for this exercise; inspect the selected layer if the whole scene moves.",
        "screen": "bouncing-ball-start",
        "stage": "start"
      },
      {
        "title": "Key the high pose",
        "layer": "Ball",
        "tool": "Animate; Move Layer; Key transforms here",
        "action": "Switch explicitly to Animate, seek to frame 0, enable Auto-key and use Key transforms here. Position the ball above the floor. Establish an authoring range that includes the closing key.",
        "values": "Author In 0 / Out 25 at 24/1 fps; first high pose at 0.",
        "expected": "Position and scale tracks have a clear starting anchor.",
        "verify": "The timeline shows Ball channels and frame-0 keys.",
        "fix": "With Auto-key off, insert transform keys before editing a frame that has no keys.",
        "screen": "bouncing-ball-start",
        "stage": "start"
      },
      {
        "title": "Set the contact pose",
        "layer": "Ball",
        "tool": "Move Layer; Scale Layer",
        "action": "Seek to the contact frame and move the ball so its lower edge touches the floor. Add a modest vertical squash and horizontal expansion around its center; adjust its vertical position afterward so it still touches the ground.",
        "values": "Suggested contact frame 12; scale X 115%, Y 85%; contact center Y = floor Y minus current half-height.",
        "expected": "A compressed contact without floor penetration.",
        "verify": "The silhouette touches the floor rather than hovering or sinking through it.",
        "fix": "A center-pivot squash moves both top and bottom; compensate position instead of accepting a floating squash.",
        "screen": "bouncing-ball-checkpoint",
        "stage": "checkpoint"
      },
      {
        "title": "Space the descent and ascent",
        "layer": "Ball",
        "tool": "Channels; Motion Graph",
        "action": "Add or inspect intermediate poses around frames 6 and 18, then restore the original high pose at 24. Compare Linear and eased segments. The ball should accelerate toward contact and leave it decisively, not pause midair at every key.",
        "values": "Suggested major keys 0, 6, 12, 18, 24; duplicate closing pose equals frame 0.",
        "expected": "Motion spacing explains gravity-like acceleration.",
        "verify": "Step through one frame at a time and compare vertical distances between poses.",
        "fix": "Smooth everywhere can create an unwanted pause at each key; simplify keys and adjust outgoing interpolation.",
        "screen": "bouncing-ball-checkpoint",
        "stage": "checkpoint"
      },
      {
        "title": "Refine recovery from squash",
        "layer": "Ball",
        "tool": "Scale fields; curve/key editing",
        "action": "Return the ball to its normal shape soon after contact rather than leaving it stretched through the whole ascent. Keep scale positive and small enough that the volume change is not distracting.",
        "values": "Suggested scale recovery by frames 14–16; normal size 100% / 100%.",
        "expected": "A short contact accent with a readable round ball in flight.",
        "verify": "Play at normal speed and compare the bounce with squash temporarily removed.",
        "fix": "If the bounce feels rubbery, reduce the squash and shorten its duration before adding more keys.",
        "screen": "bouncing-ball-finished",
        "stage": "finished"
      },
      {
        "title": "Close and export the loop",
        "layer": "Ball",
        "tool": "Timeline Options → Project settings; Delivery",
        "action": "Set final Out to 24, retaining frame 24 as an interpolation endpoint. Loop playback and export exactly [0,24) to a new folder after saving the editable master.",
        "values": "Final In 0 / Out 24; 24 images at 24 fps.",
        "expected": "A seamless one-second loop without a duplicate end image.",
        "verify": "The first and closing poses match, and the exported image count is 24.",
        "fix": "If frame 24 is inaccessible while editing, temporarily use Out 25; restore 24 before rendering.",
        "screen": "bouncing-ball-finished",
        "stage": "finished"
      }
    ],
    "sections": [
      {
        "title": "Timing comes before decoration",
        "paragraphs": [
          "Contact position, acceleration and a clean silhouette carry the bounce. A shadow or face can be added later, but neither fixes a ball that floats above the floor."
        ]
      },
      {
        "title": "A drawn physics exercise",
        "paragraphs": [
          "These keys are deliberately authored. This lesson does not enable the procedural body simulator or claim automatic gravity/ground solving."
        ]
      }
    ],
    "pitfalls": [
      {
        "problem": "The loop has a visible pause.",
        "solution": "Check the duplicate closing pose, exclusive Out and easing near the seam."
      },
      {
        "problem": "The ball deforms while all frames are wrong.",
        "solution": "Confirm Animate rather than Setup before changing the current-frame scale."
      }
    ],
    "exercises": [
      "Make a heavy bounce with a lower apex and shorter contact squash.",
      "Create a lighter bounce by extending the flight interval while keeping the same floor contact."
    ],
    "demo": {
      "type": "native-stages",
      "start": "bouncing-ball-start",
      "checkpoint": "bouncing-ball-checkpoint",
      "finished": "bouncing-ball-finished",
      "caption": "Compare the real starter, checkpoint and completed native project states."
    },
    "related": [
      "timeline",
      "interpolation",
      "curves",
      "layer-transforms",
      "pendulum"
    ],
    "sourceFiles": [
      "apps/editor/src/ui/transform_ui.rs",
      "docs/architecture/animation.md",
      "docs/ui/persistent-workspace.md"
    ]
  },
  {
    "id": "blinking-eyes",
    "kind": "tutorial",
    "chapter": "animation",
    "title": "Make a character blink",
    "summary": "Build Open, Half and Closed eye drawings, then time a short discrete blink.",
    "difficulty": "Beginner",
    "minutes": 25,
    "intro": "A blink is more than shrinking two circles. Separate eye drawings give you explicit shapes and timing, while the head remains stable. This project uses a switch group so the tool behavior is easy to inspect. Inspect the supplied Eyes hierarchy first: it may already contain the alternate drawing groups. Continue the missing setup or keys instead of duplicating existing complete variants.",
    "prerequisites": [
      "Complete Simple face or use the supplied starter.",
      "Know how to create and parent groups."
    ],
    "objectives": [
      "Create a direct-child drawing switch.",
      "Use Step choices rather than numeric interpolation.",
      "Keep a blink short and asymmetric in time."
    ],
    "steps": [
      {
        "title": "Group the eye artwork",
        "layer": "Eyes; Open",
        "tool": "Setup; Layers",
        "action": "Place both open-eye paths inside Open, then put Open inside Eyes. Leave the head, brows and mouth outside Eyes so they stay visible when the eye drawing changes.",
        "values": "Eyes → Open; both eye paths are children of Open.",
        "expected": "A switch-ready hierarchy.",
        "verify": "Hiding Eyes removes only the eye drawings.",
        "fix": "If the entire head disappears, fix the group membership before adding switch behavior.",
        "screen": "blinking-eyes-start",
        "stage": "start"
      },
      {
        "title": "Author the other drawings",
        "layer": "Half; Closed",
        "tool": "Duplicate layer; Edit Points",
        "action": "Duplicate Open independently as Half and Closed. Edit their paths in Setup: Half can be a compressed eyelid shape and Closed a pair of lid strokes. Preserve eye centers and spacing.",
        "values": "Direct children of Eyes: Open, Half, Closed.",
        "expected": "Three complete eye states that align to the same face.",
        "verify": "Show one child at a time and watch for an eye-position jump.",
        "fix": "Do not use linked copies when editing one variant’s geometry must leave the others unchanged.",
        "screen": "blinking-eyes-start",
        "stage": "start"
      },
      {
        "title": "Enable switch behavior",
        "layer": "Eyes",
        "tool": "Window → Actions → Switches",
        "action": "If the selected parent has not already been configured as a switch, select Eyes and choose Make selected group a switch. In Setup choose Open as the default. Restore the child visibility states so the switch, not manual eye toggles, controls the view.",
        "values": "Default child Open; None intentionally shows no eye drawing.",
        "expected": "Exactly one eye state is rendered at a time.",
        "verify": "All three child groups remain in Layers but only the chosen state appears.",
        "fix": "A hidden child stays hidden even when selected by the switch; enable its own visibility.",
        "screen": "blinking-eyes-checkpoint",
        "stage": "checkpoint"
      },
      {
        "title": "Time the blink",
        "layer": "Eyes switch",
        "tool": "Animate; Switches; Channels",
        "action": "Key Open at the beginning, Half shortly before closure, Closed for a short hold, then Half and Open. Add an explicit first switch-channel key if choosing the existing default does not change anything.",
        "values": "Suggested keys: 0 Open, 9 Half, 10 Closed, 12 Half, 13 Open; 24-fps shot.",
        "expected": "A fast close and reopening with readable holds.",
        "verify": "Scrub 8–14 and verify which drawing is held on each frame.",
        "fix": "Use Step for switch channels. Smooth cannot invent an intermediate drawing between Open and Closed.",
        "screen": "blinking-eyes-checkpoint",
        "stage": "checkpoint"
      },
      {
        "title": "Review the expression",
        "layer": "Eyes and Head",
        "tool": "Playback; frame stepping",
        "action": "Play the face at normal speed. Check whether the blink feels intentional and whether the brows or mouth need a separate reaction. Start with one blink, not evenly repeated closure every few frames.",
        "values": "Closed hold around 1–2 frames is a starting suggestion, not a required rule.",
        "expected": "The face stays readable throughout the blink.",
        "verify": "The eye centers do not slide and the whole head does not pulse.",
        "fix": "If the blink looks like a facial collapse, refine Half/Closed artwork instead of only changing timing.",
        "screen": "blinking-eyes-finished",
        "stage": "finished"
      },
      {
        "title": "Save the reusable face",
        "layer": "Eyes",
        "tool": "File → Save; Deliver still/sequence",
        "action": "Save and reopen. Review the switch keys and export a short preview without editor guides. Preserve the three drawings so a later expression can reuse them.",
        "values": "Use your own .riglab working copy; keep the supplied starter unchanged.",
        "expected": "An editable blinking-face project.",
        "verify": "The reopened project retains drawings, default child and switch timing.",
        "fix": "If no animation appears, verify Animate mode and the active project tab before reauthoring keys.",
        "screen": "blinking-eyes-finished",
        "stage": "finished"
      }
    ],
    "sections": [
      {
        "title": "Switches hold a choice",
        "paragraphs": [
          "A switch key chooses one direct child. The drawing holds until the next choice; a blank choice is deliberate rather than a missing texture."
        ]
      },
      {
        "title": "Alternative: exposure animation",
        "paragraphs": [
          "You can also draw a blink with cells and the exposure sheet. The switch exercise teaches reusable feature states; exposures are useful when the entire drawing changes frame by frame."
        ]
      }
    ],
    "pitfalls": [
      {
        "problem": "Only one eye blinks.",
        "solution": "Each state should contain both eyes or a deliberate asymmetric design."
      },
      {
        "problem": "The eye drawing vanishes.",
        "solution": "Check None, child visibility and whether the drawing is a direct switch child."
      }
    ],
    "exercises": [
      "Make a slower tired blink with a longer Half hold.",
      "Create a deliberate one-eye wink as a separate child drawing."
    ],
    "demo": {
      "type": "native-stages",
      "start": "blinking-eyes-start",
      "checkpoint": "blinking-eyes-checkpoint",
      "finished": "blinking-eyes-finished",
      "caption": "Compare the real starter, checkpoint and completed native project states."
    },
    "related": [
      "switches",
      "key-selection-retiming",
      "facial-expressions",
      "simple-face"
    ],
    "sourceFiles": [
      "apps/editor/src/ui/controls_ui.rs",
      "docs/architecture/character-controls.md"
    ]
  },
  {
    "id": "waving-hand",
    "kind": "tutorial",
    "chapter": "animation",
    "title": "Animate a friendly wave",
    "summary": "Use a small arm rig to combine a clear greeting pose with a controlled forearm swing.",
    "difficulty": "Beginner",
    "minutes": 30,
    "intro": "A wave works when the greeting pose is established before the repeated hand motion. The rigged starter lets you focus on timing; the arm-rig project explains how to build the skeleton yourself. The supplied native study uses [0,48), with its last stored pose at frame 47.",
    "prerequisites": [
      "Open the rigged starter or complete Arm rig.",
      "Know the difference between temporary Test Bones and authored Animate poses."
    ],
    "objectives": [
      "Pose upper arm and forearm separately.",
      "Key anticipation, greeting and settle poses.",
      "Check local rotation and Auto-key behavior."
    ],
    "steps": [
      {
        "title": "Identify the arm chain",
        "layer": "Front upper arm; Front forearm",
        "tool": "Window → Skeleton; Pose Bones",
        "action": "Select the front arm bones and confirm the matching artwork follows them. Use Test Bones for an initial bend check, then leave that tool so its temporary angles clear.",
        "values": "Front forearm is a child of Front upper arm; stay in World for bone handles.",
        "expected": "A known working arm rather than an unverified binding.",
        "verify": "A temporary test does not add timeline keys.",
        "fix": "If the hand remains behind, inspect its binding before starting animation.",
        "screen": "waving-hand-start",
        "stage": "start"
      },
      {
        "title": "Record the resting greeting",
        "layer": "Front upper arm and Front forearm",
        "tool": "Animate; Pose Bones; Key pose",
        "action": "Seek frame 0 and record the resting pose. Confirm Auto-key on and choose Key pose for a complete skeleton anchor.",
        "values": "Sample range [0,48) at 24 fps; frame 0 anchors the resting pose.",
        "expected": "A deliberate initial pose.",
        "verify": "The expected bone-angle channels appear in Channels.",
        "fix": "Do not assume a Setup rest pose is an animation key; explicitly key the start.",
        "screen": "waving-hand-start",
        "stage": "start"
      },
      {
        "title": "Lift the arm",
        "layer": "Front upper arm; Front forearm",
        "tool": "Pose Bones; FK controls",
        "action": "At a later frame lift the upper arm and bend the elbow until the hand is beside or above the head. Use the starter’s joint direction; local angle signs differ with rest orientation.",
        "values": "Suggested greeting pose near frame 12; the sample wave uses later extrema at 18,24,30 and36.",
        "expected": "A clear raised-hand silhouette.",
        "verify": "The wrist is visible beside the face and the elbow does not intersect the torso.",
        "fix": "If the elbow bends backward, check the active bone, rest direction and IK bend preference.",
        "screen": "waving-hand-checkpoint",
        "stage": "checkpoint"
      },
      {
        "title": "Add the wave arc",
        "layer": "Front forearm",
        "tool": "Pose Bones; numeric FK; timeline",
        "action": "Keep the upper arm nearly steady while alternating the forearm through a small arc. Key two or three readable extrema rather than shaking every limb.",
        "values": "Suggested extrema around frames 12, 18, 24; ±10–20° around the greeting forearm pose.",
        "expected": "A contained forearm wave.",
        "verify": "The hand follows an arc from the elbow, with a stable shoulder.",
        "fix": "If the motion looks frantic, reduce the angle and increase the interval between reversals.",
        "screen": "waving-hand-checkpoint",
        "stage": "checkpoint"
      },
      {
        "title": "Settle back to rest",
        "layer": "Front arm chain",
        "tool": "Pose Bones; Motion Graph",
        "action": "Add a hold after the final wave, then lower the arm. Inspect outgoing interpolation so the hand eases through reversals without a long pause at every small key.",
        "values": "The supplied study settles at frame 47; use the original resting values as a reference.",
        "expected": "A greeting with a beginning, middle and ending.",
        "verify": "Play at normal speed and confirm the intent is readable without watching the timeline.",
        "fix": "Remove unnecessary keys before trying to repair every bump with extra easing.",
        "screen": "waving-hand-finished",
        "stage": "finished"
      },
      {
        "title": "Save the motion for reuse",
        "layer": "Nova or arm practice",
        "tool": "File → Save; Window → Actions",
        "action": "Save the shot. If you have a registered character, the reusable-rig tutorial shows how to put a scoped wave into the action editor. Otherwise keep this shot as a simple pose exercise.",
        "values": "Apply any open action draft before saving; this basic shot does not require one.",
        "expected": "An editable wave that can be reviewed or developed further.",
        "verify": "Reopening the file retains the pose keys and timing.",
        "fix": "Temporary Test Bones angles do not save or export; make sure the wave was authored in Animate.",
        "screen": "waving-hand-finished",
        "stage": "finished"
      }
    ],
    "sections": [
      {
        "title": "Do not move every controller at once",
        "paragraphs": [
          "A still upper arm gives the viewer a reference for the forearm motion. Add body response only after the wave itself reads clearly."
        ]
      },
      {
        "title": "Local angles are relative to rest",
        "paragraphs": [
          "The same displayed positive offset can move differently on a mirrored or differently oriented limb. Use the visible arc, not a copied sign, to judge the pose."
        ]
      }
    ],
    "pitfalls": [
      {
        "problem": "The preview wave disappears after changing tools.",
        "solution": "You were probably in Test Bones. Switch to Animate and create real pose keys."
      },
      {
        "problem": "Moving the forearm also moves unrelated artwork.",
        "solution": "Review bindings and allowed-bone choices; a wave is not a reason to auto-weight the entire character to the arm."
      }
    ],
    "exercises": [
      "Make a shy wave with smaller amplitude and a longer preparation.",
      "Turn the wave into a reusable scoped action after completing Reusable rig."
    ],
    "demo": {
      "type": "native-stages",
      "start": "waving-hand-start",
      "checkpoint": "waving-hand-checkpoint",
      "finished": "waving-hand-finished",
      "caption": "Compare the real starter, checkpoint and completed native project states."
    },
    "related": [
      "arm-rig",
      "constraints-fk-ik",
      "actions",
      "reusable-rig"
    ],
    "sourceFiles": [
      "apps/editor/src/ui/rig_ui.rs",
      "docs/ui/rigging.md",
      "docs/ui/character-workflow.md"
    ]
  },
  {
    "id": "pendulum",
    "kind": "tutorial",
    "chapter": "animation",
    "title": "Animate a pendulum swing",
    "summary": "Place a hinge pivot, author a small rotation cycle and compare reversal timing.",
    "difficulty": "Beginner",
    "minutes": 25,
    "intro": "The pendulum is a layer-transform timing exercise, not an automatic physics simulation. It teaches why rotation must use the right pivot and why a swing slows near its extremes.",
    "prerequisites": [
      "Know Layer transforms and the timeline."
    ],
    "objectives": [
      "Set a custom pivot without changing artwork.",
      "Animate angular motion with a closing pose.",
      "Compare Linear and eased reversals."
    ],
    "steps": [
      {
        "title": "Inspect the assembled object",
        "layer": "Pendulum",
        "tool": "Setup; Layers",
        "action": "Open the starter and confirm the rod and bob belong to Pendulum. Select the group so a layer rotation moves the complete object.",
        "values": "Keep the fixed mount outside Pendulum.",
        "expected": "One transform target and a stationary hinge reference.",
        "verify": "Hide Pendulum: the mount remains visible.",
        "fix": "If only the bob rotates, select the organizing group rather than the bob path.",
        "screen": "pendulum-start",
        "stage": "start"
      },
      {
        "title": "Place the hinge pivot",
        "layer": "Pendulum",
        "tool": "Rotate Layer; custom pivot",
        "action": "In Setup choose Rotate Layer and position the pivot at the visible top hinge. Pivot placement is editor state; it does not need an animation key. Test a small rotation and undo it.",
        "values": "Use the hinge point, not the object’s bounding-box center.",
        "expected": "The rod rotates about its attachment.",
        "verify": "The top of the rod stays at the mount when you rotate.",
        "fix": "If the whole object orbits, correct the pivot before authoring the cycle.",
        "screen": "pendulum-start",
        "stage": "start"
      },
      {
        "title": "Key the left extreme",
        "layer": "Pendulum",
        "tool": "Animate; Rotate Layer; Key transforms here",
        "action": "Set an authoring range that includes frame 24. At frame 0 rotate to one side and key its transforms. Keep the pivot fixed for the exercise.",
        "values": "Suggested rotation −25°; author Out 25 at 24 fps.",
        "expected": "An initial extreme with an explicit angle key.",
        "verify": "The rod and bob remain connected and the mount is fixed.",
        "fix": "Animated rotation is an offset from the rest transform; do not confuse it with the original source angle.",
        "screen": "pendulum-checkpoint",
        "stage": "checkpoint"
      },
      {
        "title": "Key the opposite extreme and return",
        "layer": "Pendulum",
        "tool": "Rotate Layer; Channels",
        "action": "At frame 12 set the opposite extreme; at 24 return to the initial pose. Use consistent magnitudes while learning before adding damped swings.",
        "values": "Suggested offsets −25° → +25° → −25° at 0 / 12 / 24.",
        "expected": "A complete swing cycle.",
        "verify": "Jump between 0 and 24: the pose matches exactly.",
        "fix": "A closing pose mismatch causes a seam even when the middle looks smooth.",
        "screen": "pendulum-checkpoint",
        "stage": "checkpoint"
      },
      {
        "title": "Shape the reversals",
        "layer": "Pendulum rotation channel",
        "tool": "Motion Graph; interpolation",
        "action": "Compare Linear with an eased curve. A constant-angle-speed swing reverses abruptly; a pendulum-like swing slows near the extremes and is faster around its low point. Keep the curve simple.",
        "values": "Start by comparing Linear and Smooth, then refine Bézier easing deliberately if useful.",
        "expected": "Timing communicates weight and direction changes.",
        "verify": "Watch the bob near the extremes, not only the displayed curve.",
        "fix": "Do not add an extra key at every visual position unless it improves the motion spacing.",
        "screen": "pendulum-finished",
        "stage": "finished"
      },
      {
        "title": "Close the range and export",
        "layer": "Pendulum",
        "tool": "Project settings; Delivery",
        "action": "Set final Out to 24, loop the shot and export 24 frames. Save the editable project separately from its images.",
        "values": "Final range [0,24); 24/1 fps.",
        "expected": "A one-second swing loop.",
        "verify": "The loop has no duplicate exported closing frame or visible pivot drift.",
        "fix": "If the frame control cannot reach the closing key, use the temporary authoring Out 25 again.",
        "screen": "pendulum-finished",
        "stage": "finished"
      }
    ],
    "sections": [
      {
        "title": "Rotation timing and physical simulation are different",
        "paragraphs": [
          "This scene uses hand-authored Layer Rotation keys. Springs and bodies are separate procedural controls; a smooth-looking swing does not mean a physics controller was enabled."
        ]
      },
      {
        "title": "A pivot changes the edit, not the source drawing",
        "paragraphs": [
          "Rotation around a custom pivot can compensate position. Inspect both rotation and position channels if the selected point is meant to stay fixed."
        ]
      }
    ],
    "pitfalls": [
      {
        "problem": "The hinge drifts.",
        "solution": "Set the pivot at the mount and inspect pivot-compensated position values; avoid changing pivots midway through the exercise."
      },
      {
        "problem": "The swing hits the mount.",
        "solution": "Check the group’s geometry and original rest alignment before changing animation timing."
      }
    ],
    "exercises": [
      "Create a second version with decreasing extremes to suggest damping.",
      "Compare a heavy, slow swing with a lighter faster swing using the same drawing."
    ],
    "demo": {
      "type": "native-stages",
      "start": "pendulum-start",
      "checkpoint": "pendulum-checkpoint",
      "finished": "pendulum-finished",
      "caption": "Compare the real starter, checkpoint and completed native project states."
    },
    "related": [
      "layer-transforms",
      "interpolation",
      "curves",
      "bouncing-ball"
    ],
    "sourceFiles": [
      "apps/editor/src/ui/transform_ui.rs",
      "docs/ui/transforms.md"
    ]
  },
  {
    "id": "arm-rig",
    "kind": "tutorial",
    "chapter": "rigging",
    "title": "Build a two-bone arm",
    "summary": "Create a connected arm chain, bind its cutout parts and verify the bend without authoring animation.",
    "difficulty": "Intermediate",
    "minutes": 35,
    "intro": "This is the smallest useful rigging project. You will create a rest skeleton and directly inspect its binding before posing a shot. The temporary Test Bones tool makes it possible to find errors without leaving test keys in the document.",
    "prerequisites": [
      "Know the Layers panel and Setup mode.",
      "Use the supplied unrigged Nova arm or its named artwork paths."
    ],
    "objectives": [
      "Draw and name connected bones.",
      "Bind each vector path to its intended bone.",
      "Compare temporary testing with authored posing."
    ],
    "steps": [
      {
        "title": "Inspect the unbound arm",
        "layer": "Front upper sleeve; Front forearm; Front hand",
        "tool": "Setup; Layers",
        "action": "Open the starter. Select each named vector path and inspect elbow/wrist overlap. Leave the paths unlocked. Choose Add Bone from the Bone tools and open Window → Skeleton.",
        "values": "Artwork and bone selections are independent.",
        "expected": "A ready arm with clear shoulder, elbow and wrist.",
        "verify": "Each moving piece is a selectable child path.",
        "fix": "Binding works on vector paths, not an organizing group; expand the group when necessary.",
        "screen": "arm-rig-start",
        "stage": "start"
      },
      {
        "title": "Draw the upper-arm root",
        "layer": "Front upper arm",
        "tool": "Add Bone",
        "action": "Draw from shoulder to elbow, then name the bone Front upper arm in Style / Properties or Skeleton’s bone properties. Use Alt when you intend another independent root.",
        "values": "Use the artwork’s shoulder/elbow positions; suggested head535,295 and tip575,365 for Nova.",
        "expected": "A correctly oriented root bone.",
        "verify": "Its head is at the shoulder and tip at the elbow.",
        "fix": "If the bone points backward, fix its rest angle/head/tip in Setup rather than posing it into place.",
        "screen": "arm-rig-start",
        "stage": "start"
      },
      {
        "title": "Create the connected forearm",
        "layer": "Front forearm",
        "tool": "Add Bone; Skeleton",
        "action": "Keep the parent selected and draw from its tip toward the wrist. Name the child Front forearm. If the head is offset, use Snap head to parent tip when this joint is intended to be connected.",
        "values": "Suggested wrist561,436; parent Front upper arm.",
        "expected": "A two-bone chain suitable for immediate two-bone IK.",
        "verify": "The forearm is indented beneath the upper arm and their joint is connected.",
        "fix": "Reparenting preserves placement; it does not by itself snap an offset child joint.",
        "screen": "arm-rig-checkpoint",
        "stage": "checkpoint"
      },
      {
        "title": "Bind the artwork deliberately",
        "layer": "Arm paths",
        "tool": "Point Weights; binding properties",
        "action": "Select the upper sleeve path, choose Front upper arm in the bone picker and use Bind rigid to selected bone. Bind Front forearm and Front hand to the forearm bone for a simple cutout result.",
        "values": "Rigid per-piece binding; do not auto-weight all scene bones.",
        "expected": "Every part follows its intended segment.",
        "verify": "The binding summary names the correct bone for each selected path.",
        "fix": "If the wrong bone is listed, change the selected bone and replace the binding as one undoable edit.",
        "screen": "arm-rig-checkpoint",
        "stage": "checkpoint"
      },
      {
        "title": "Test both bend directions",
        "layer": "Front upper arm / forearm",
        "tool": "Test Bones",
        "action": "Activate Test Bones and try −30° / Rest / +30° or a small tip drag. This test excludes shot actions and keys, isolating direct binding. Leave the tool to clear the temporary pose.",
        "values": "Temporary test angles never enter saves, recovery, exports or animation tracks.",
        "expected": "A clean bend without permanently posing the arm.",
        "verify": "Switch away and confirm the artwork returns to rest and no new timeline keys appear.",
        "fix": "Gaps need source overlap; an unmoving hand needs a binding. Do not hide either error with extra test angles.",
        "screen": "arm-rig-finished",
        "stage": "finished"
      },
      {
        "title": "Pose the real rig and save",
        "layer": "Front forearm",
        "tool": "Animate; Pose Bones",
        "action": "Switch to Animate, choose Pose Bones and World view, seek frame 0 and use Key pose. Try FK tip and Two-bone IK on the connected forearm, then undo test animation if you want a clean rig master.",
        "values": "Auto-key on for new poses; Reverse IK bend selects the other elbow direction.",
        "expected": "An arm ready for the Waving hand project.",
        "verify": "Save/reopen and verify names, hierarchy and bindings survive.",
        "fix": "If a pose disappears when leaving Test Bones, that was temporary; author real keys only in Animate.",
        "screen": "arm-rig-finished",
        "stage": "finished"
      }
    ],
    "sections": [
      {
        "title": "Rigid first, weights when needed",
        "paragraphs": [
          "Separate overlapping cutout paths can follow one bone each. A continuous sleeve across an elbow can blend between both arm bones; that is a different artwork design and requires inspecting point influences."
        ]
      },
      {
        "title": "A connected chain is a geometric condition",
        "paragraphs": [
          "An indented hierarchy alone does not prove the child head is at its parent tip. Immediate two-bone IK requires the connected parent/child layout."
        ]
      }
    ],
    "pitfalls": [
      {
        "problem": "Upper arm moves but forearm art stays behind.",
        "solution": "Inspect the forearm path’s binding; parented bones do not automatically bind artwork."
      },
      {
        "problem": "Automatic weights include the other arm.",
        "solution": "Limit candidate bones to the current limb and review replacement before applying."
      }
    ],
    "exercises": [
      "Create a continuous sleeve on a copy and compare Automatic weights against rigid cutouts.",
      "Animate a small wave using the completed arm."
    ],
    "demo": {
      "type": "native-stages",
      "start": "arm-rig-start",
      "checkpoint": "arm-rig-checkpoint",
      "finished": "arm-rig-finished",
      "caption": "Compare the real starter, checkpoint and completed native project states."
    },
    "related": [
      "skeletal-basics",
      "bone-hierarchy",
      "binding",
      "point-binding",
      "constraints-fk-ik",
      "waving-hand"
    ],
    "sourceFiles": [
      "docs/ui/rigging.md",
      "apps/editor/src/ui/rig_workflow_ui.rs",
      "apps/editor/examples/learning-fixtures.rs"
    ]
  },
  {
    "id": "leg-rig",
    "kind": "tutorial",
    "chapter": "rigging",
    "title": "Build and test a leg rig",
    "summary": "Create a thigh–shin–foot chain and check knee bending, sole orientation and reach.",
    "difficulty": "Intermediate",
    "minutes": 35,
    "intro": "A leg adds one practical requirement to the arm exercise: the foot must have a useful relationship to the ground. First make the chain reliable in rest and test poses; a convincing walk comes afterward.",
    "prerequisites": [
      "Complete Arm rig or understand connected bone chains.",
      "Use a named unbound leg starter."
    ],
    "objectives": [
      "Build a connected knee and ankle.",
      "Bind thigh, shin and shoe paths.",
      "Understand knee bend and reachable ankle targets."
    ],
    "steps": [
      {
        "title": "Locate the joints",
        "layer": "Front thigh artwork; Front shin artwork; Front shoe",
        "tool": "Setup; Layers",
        "action": "Open the starter and identify hip, knee, ankle and shoe direction. Check that the knee/ankle are covered by overlapping artwork.",
        "values": "For Nova, approximate joints are hip500,400; knee520,500; ankle515,598.",
        "expected": "A clear rest design.",
        "verify": "The selected artwork names distinguish thigh/shin paths from future bones.",
        "fix": "Correct a source gap in Setup before spending time on a knee controller.",
        "screen": "leg-rig-start",
        "stage": "start"
      },
      {
        "title": "Draw thigh and shin",
        "layer": "Front thigh; Front shin",
        "tool": "Add Bone; Skeleton",
        "action": "Create Front thigh from hip to knee, keep it selected, then create Front shin from knee to ankle. Name each immediately.",
        "values": "Front shin parent = Front thigh; head at the parent tip.",
        "expected": "A connected two-bone leg.",
        "verify": "Selecting the thigh shows the shin as its child.",
        "fix": "Use Snap head to parent tip only when a disconnected knee should be connected.",
        "screen": "leg-rig-start",
        "stage": "start"
      },
      {
        "title": "Add the foot bone",
        "layer": "Front foot",
        "tool": "Add Bone",
        "action": "With the shin selected draw a child from ankle along the shoe toward the toe. Give it a useful rest direction rather than aiming it upward just to match the shin.",
        "values": "Suggested toe555,610 for Nova; small foot-bone length is sufficient.",
        "expected": "A separate control for sole orientation.",
        "verify": "The foot bone begins at the ankle and follows the shoe direction.",
        "fix": "A foot’s local pose angle is relative to its own rest orientation, not a world-horizontal angle.",
        "screen": "leg-rig-checkpoint",
        "stage": "checkpoint"
      },
      {
        "title": "Bind each path",
        "layer": "Thigh, shin, knee overlap, shoe",
        "tool": "Point Weights; rigid binding",
        "action": "Bind the thigh artwork and intended knee-overlap path to the thigh, shin artwork to the shin, and shoe to the foot. Inspect each selected path’s binding summary.",
        "values": "One intended bone per cutout part; no scene-wide automatic weighting.",
        "expected": "A leg whose pieces follow the right joints.",
        "verify": "A shoe rotation affects the shoe without rotating the entire thigh.",
        "fix": "Do not forget a separate knee overlap circle; every visible moving path needs an intentional binding.",
        "screen": "leg-rig-checkpoint",
        "stage": "checkpoint"
      },
      {
        "title": "Test knee and ankle placement",
        "layer": "Front shin / foot",
        "tool": "Test Bones; Pose Bones",
        "action": "Use temporary Test Bones for a direct bind check. For an authored IK test, switch to Animate and Pose Bones, choose the shin and Two-bone IK, then drag the ankle within reach.",
        "values": "Reverse IK bend if needed; keep the first targets within thigh+shin reach.",
        "expected": "The knee bends predictably and the ankle approaches the pointer.",
        "verify": "The chosen joint does not flip unexpectedly and the leg stays connected.",
        "fix": "Two-bone ankle placement does not automatically keep the sole level; adjust the foot bone separately.",
        "screen": "leg-rig-finished",
        "stage": "finished"
      },
      {
        "title": "Check contact and preserve the master",
        "layer": "Front leg",
        "tool": "Frame stepping; Save as",
        "action": "Test one raised foot and one ground contact, then return to a clean rest or undo trial keys. Save a leg-rig master before building the opposite leg or a walk.",
        "values": "Use a ground guide; avoid overstretching a knee for the test.",
        "expected": "A reusable leg ready for animation.",
        "verify": "The reopened file retains rest positions and bindings.",
        "fix": "No automatic foot-lock or ground-contact controller is implied by a successful one-frame IK pose.",
        "screen": "leg-rig-finished",
        "stage": "finished"
      }
    ],
    "sections": [
      {
        "title": "Ankle reach and foot direction are separate",
        "paragraphs": [
          "The two-bone solver can aim a thigh/shin chain at an ankle point. A foot bone gives you a separate local angle for the sole and toe."
        ]
      },
      {
        "title": "Use angle limits after the basics work",
        "paragraphs": [
          "A sensible knee limit can prevent unwanted bending, but a limit that excludes a required pose clamps the solution. Inspect the actual pose after enabling constraints."
        ]
      }
    ],
    "pitfalls": [
      {
        "problem": "The foot flips at a new pose.",
        "solution": "Review its rest direction and local angle; compensate for parent rotations deliberately."
      },
      {
        "problem": "The leg cannot reach the target.",
        "solution": "Check bone lengths and target distance. Move the target within reach before considering a persistent stretch-capable IK controller."
      }
    ],
    "exercises": [
      "Build the opposite leg with distinct names instead of sharing one bone chain.",
      "Compare a forward and reverse bend at the same ankle target."
    ],
    "demo": {
      "type": "native-stages",
      "start": "leg-rig-start",
      "checkpoint": "leg-rig-checkpoint",
      "finished": "leg-rig-finished",
      "caption": "Compare the real starter, checkpoint and completed native project states."
    },
    "related": [
      "bone-hierarchy",
      "binding",
      "constraints-fk-ik",
      "full-body-skeleton",
      "walk-cycle"
    ],
    "sourceFiles": [
      "apps/editor/examples/learning-fixtures.rs",
      "docs/architecture/rigging.md",
      "docs/ui/rigging.md"
    ]
  },
  {
    "id": "full-body-skeleton",
    "kind": "tutorial",
    "chapter": "rigging",
    "title": "Rig Nova’s full body",
    "summary": "Organize body, arm and leg branches around a clear skeleton and bind every moving part.",
    "difficulty": "Intermediate",
    "minutes": 60,
    "intro": "The full-body project scales the same explicit decisions to the whole character. Organization matters more than the number of bones: each branch needs a reason, every path needs an intended owner, and a shared rig must pass an isolated bend test before a shot is animated.",
    "prerequisites": [
      "Complete Arm rig and Leg rig.",
      "Open the finished artwork or the staged skeleton starter."
    ],
    "objectives": [
      "Build a named hierarchy without accidental shared limbs.",
      "Bind torso/head/details as well as limbs.",
      "Audit the complete rig in temporary test and real Animate contexts."
    ],
    "steps": [
      {
        "title": "Inventory the artwork",
        "layer": "Nova and all moving children",
        "tool": "Setup; Layers filter",
        "action": "Open the starter and list the moving paths. Include neck, hair, eyes, hands, shoes and knee-overlap artwork; small details can reveal a missing binding as clearly as a large limb.",
        "values": "Use the supplied Front/Back naming convention consistently.",
        "expected": "A binding checklist before animation.",
        "verify": "Hiding Nova hides every character detail but not the background.",
        "fix": "Move stray details under Nova rather than leaving them as unrelated root layers.",
        "screen": "full-body-skeleton-start",
        "stage": "start"
      },
      {
        "title": "Build the trunk",
        "layer": "Hip root → Torso → Head",
        "tool": "Add Bone; Skeleton",
        "action": "Create the trunk bones and name them. Attach the head chain to the torso. Preserve the intended source placement when reparenting; not every branch head should be snapped to its parent tip.",
        "values": "Nova guide: Hip root near480,400; Torso reaches280Y; Head reaches157Y.",
        "expected": "A clear body hierarchy.",
        "verify": "The head follows a torso test without moving the background.",
        "fix": "An intentional shoulder/hip offset is not a broken connection; only snap joints intended for a connected IK chain.",
        "screen": "full-body-skeleton-start",
        "stage": "start"
      },
      {
        "title": "Connect the limb branches",
        "layer": "Front/Back upper arm, forearm, thigh, shin, foot",
        "tool": "Add Bone; parent picker",
        "action": "Build both arms under the torso and both leg branches under Hip root, retaining their rest placements. Use connected elbow and knee joints inside each limb.",
        "values": "Each side uses independent bone identities and complete names.",
        "expected": "One organized skeleton with distinct front/back branches.",
        "verify": "The opposite limb is not a child of the first arm or first shin by accident.",
        "fix": "Check the parent field when a whole unrelated branch moves during a test.",
        "screen": "full-body-skeleton-checkpoint",
        "stage": "checkpoint"
      },
      {
        "title": "Bind all visible parts",
        "layer": "Each vector path",
        "tool": "Point Weights; binding properties",
        "action": "Apply rigid bindings to the separate Nova cutouts. Bind torso to Torso, every visible head/face path to Head, and details to their intended segment. Use weights only for artwork designed to span a joint.",
        "values": "The Head group is organization; bind its visible path children.",
        "expected": "The complete drawing responds to its skeleton.",
        "verify": "Rotate Head temporarily: eyes, hair and mouth all follow.",
        "fix": "Do not assume selecting a group rigid-binds all its descendants in one click.",
        "screen": "full-body-skeleton-checkpoint",
        "stage": "checkpoint"
      },
      {
        "title": "Audit every branch",
        "layer": "Whole rig",
        "tool": "Test Bones",
        "action": "Test upper/lower limbs and head in both directions. Inspect hidden or muted bones, overlaps and any candidate weights before leaving the temporary test tool.",
        "values": "Use modest ±30° tests first; then the actual range the shot requires.",
        "expected": "No unintended orphan or cross-limb influence.",
        "verify": "Leaving Test Bones restores rest and creates no keys.",
        "fix": "Fix source overlap, parent relationships or bindings instead of hiding faults with a corrective too early.",
        "screen": "full-body-skeleton-finished",
        "stage": "finished"
      },
      {
        "title": "Save and register only when ready",
        "layer": "Nova",
        "tool": "Save as; Window → Characters",
        "action": "Save an artwork master and a rig master. When the skeleton is independent of other characters, use Characters → Create from selected group to give it an owned character container for later duplication and reuse.",
        "values": "Character registration requires a self-contained branch; see Reusable rig before export/import.",
        "expected": "A complete editable rig and a safe reuse path.",
        "verify": "Reopen and check names, hierarchy, binding and a real keyed pose.",
        "fix": "If registration reports external/shared dependencies, resolve them rather than forcing unrelated bones into the character.",
        "screen": "full-body-skeleton-finished",
        "stage": "finished"
      }
    ],
    "sections": [
      {
        "title": "Skeleton ownership",
        "paragraphs": [
          "The first complete rig can be an ordinary skeleton and bound artwork. A registered character adds ownership of complete bone trees and independent sets; it is useful for duplication and reusable actions, not a substitute for good binding."
        ]
      },
      {
        "title": "Test and Animate answer different questions",
        "paragraphs": [
          "Test Bones isolates direct rest binding. Animate includes shot tracks, actions, correctives and other drivers, so test both before calling a full rig ready."
        ]
      }
    ],
    "pitfalls": [
      {
        "problem": "Only face details remain still.",
        "solution": "Bind the separate visible paths inside Head, not merely the organizing group."
      },
      {
        "problem": "A character export reports shared bones.",
        "solution": "Keep one complete bone tree and its artwork inside one character/set ownership boundary."
      }
    ],
    "exercises": [
      "Write a small checklist of every path and its intended bone.",
      "Register and duplicate the completed rig, then confirm one character can pose without changing the other."
    ],
    "demo": {
      "type": "native-stages",
      "start": "full-body-skeleton-start",
      "checkpoint": "full-body-skeleton-checkpoint",
      "finished": "full-body-skeleton-finished",
      "caption": "Compare the real starter, checkpoint and completed native project states."
    },
    "related": [
      "skeletal-basics",
      "bone-hierarchy",
      "binding",
      "character-library",
      "reusable-rig",
      "walk-cycle"
    ],
    "sourceFiles": [
      "apps/editor/examples/learning-fixtures.rs",
      "docs/ui/rigging.md",
      "docs/ui/character-workflow.md"
    ]
  },
  {
    "id": "walk-cycle",
    "kind": "tutorial",
    "chapter": "animation",
    "title": "Create an in-place walk cycle",
    "summary": "Build contact, passing and breakdown poses, then close a 24-frame loop.",
    "difficulty": "Intermediate",
    "minutes": 70,
    "intro": "A walk is a sequence of support decisions, not a preset applied to a skeleton. The staged practice shows a stylized in-place cycle. Start with the major silhouettes and manually review planted feet; the rig does not infer floor contact or automatically correct foot sliding.",
    "prerequisites": [
      "A tested complete rig.",
      "Know Pose Bones, complete pose keys and the timeline."
    ],
    "objectives": [
      "Author alternating contact/passing phases.",
      "Retain a closing key outside the final export range.",
      "Refine support feet and interpolation by frame stepping."
    ],
    "steps": [
      {
        "title": "Prepare the authoring range",
        "layer": "Nova rig",
        "tool": "Animate; Timeline Options → Project settings",
        "action": "Save a new shot copy, use World view and confirm Auto-key. Temporarily include the closing key in the shot so the frame field can reach it.",
        "values": "Author In 0 / Out 25 at 24fps; final range will be [0,24).",
        "expected": "A rig ready for one-second loop authoring.",
        "verify": "Frame24 can be selected while creating the closing pose.",
        "fix": "Out is exclusive; use25 while authoring rather than assuming24 includes frame 24.",
        "screen": "walk-cycle-start",
        "stage": "start"
      },
      {
        "title": "Key the first contact",
        "layer": "Front/Back thigh, shin, foot and opposite arms",
        "tool": "Pose Bones; Key pose",
        "action": "At0 create a clear stride with one leg forward and the other back. Set knee and sole angles and opposite arm swing. Use Key pose to anchor all intended bones.",
        "values": "Starting suggestion: modest 15–25° opposing thigh offsets; adjust signs to the rest axes.",
        "expected": "A readable contact silhouette.",
        "verify": "The feet relate to a shared ground line and the limbs do not merge.",
        "fix": "Copied local signs may be wrong on a differently oriented limb; judge the visible pose.",
        "screen": "walk-cycle-start",
        "stage": "start"
      },
      {
        "title": "Set passing and opposite contact",
        "layer": "Leg and arm chains",
        "tool": "Pose Bones; Channels",
        "action": "At6 bend the moving knee so the foot passes clear of the ground; at12 exchange the roles for the opposite contact. Record complete poses.",
        "values": "Major keys0,6,12; similar visual stride strength on both contacts.",
        "expected": "A coherent first half-cycle.",
        "verify": "Scrub each support interval and inspect the ankle and sole.",
        "fix": "Smooth angle curves do not guarantee a planted world-space foot; correct the pose.",
        "screen": "walk-cycle-checkpoint",
        "stage": "checkpoint"
      },
      {
        "title": "Complete and break down the cycle",
        "layer": "Whole pose",
        "tool": "Pose Bones; Key pose",
        "action": "Add the other passing pose at18 and reproduce frame 0 at 24. Optional3/9/15/21 breakdowns can refine compression, clearance and body-angle response.",
        "values": "Keys0/3/6/9/12/15/18/21/24 in the finished study; frame 24 equals0.",
        "expected": "A complete loop with intentional intermediate poses.",
        "verify": "Jump between0 and24: there is no visible pose change.",
        "fix": "Do not add arbitrary pelvis translation controls that are absent from this basic bone pose; registered character-container transforms are a separate workflow.",
        "screen": "walk-cycle-checkpoint",
        "stage": "checkpoint"
      },
      {
        "title": "Clean up foot contact and curves",
        "layer": "Supporting foot and leg channels",
        "tool": "Motion Graph; frame stepping",
        "action": "Review every integer frame. Fix support-foot drift with local foot/leg corrections or deliberate connected IK posing, then compare outgoing easing. Remove keys that create unnecessary pauses.",
        "values": "Use Linear/Smooth/Bézier according to the segment’s purpose, not one global assumption.",
        "expected": "A walk that reads at speed and holds support convincingly.",
        "verify": "Loop several repetitions and inspect contact, clearance and the seam.",
        "fix": "Persistent IK/actions can override raw angle keys; identify the active driver before editing the wrong channel.",
        "screen": "walk-cycle-finished",
        "stage": "finished"
      },
      {
        "title": "Trim and preserve the result",
        "layer": "Nova walk",
        "tool": "Project settings; Save; Delivery",
        "action": "Set Out 24, retain closing keys24, save/reopen and render a one-second preview. Only frames0–23 belong in the delivered loop.",
        "values": "Final range[0,24);24images;24fps.",
        "expected": "A reusable walk study without a duplicate closing image.",
        "verify": "The export count is24 and the loop has no end hold.",
        "fix": "If you need to edit24 again, temporarily reopen the authoring range to25.",
        "screen": "walk-cycle-finished",
        "stage": "finished"
      }
    ],
    "sections": [
      {
        "title": "A simplified in-place study",
        "paragraphs": [
          "The supplied poses prioritize readable support and passing. They do not claim automatic humanoid retargeting, travel-speed matching or a foot-lock solver."
        ]
      },
      {
        "title": "Where the closing key belongs",
        "paragraphs": [
          "A key can remain beyond the trimmed Out. That retained endpoint closes interpolation while the render range avoids displaying the first pose twice."
        ]
      }
    ],
    "pitfalls": [
      {
        "problem": "The loop pauses on its first pose.",
        "solution": "Check closing pose equality, exclusive Out and interpolation near the seam."
      },
      {
        "problem": "A knee bends the other way.",
        "solution": "Review the chain, rest angles and the chosen two-bone IK bend preference before adding more keys."
      }
    ],
    "exercises": [
      "Create a slower walk by retiming the whole cycle deliberately, then review the feet again.",
      "Make a heavier walk with a longer support feeling and less energetic arm swing."
    ],
    "demo": {
      "type": "native-stages",
      "start": "walk-cycle-start",
      "checkpoint": "walk-cycle-checkpoint",
      "finished": "walk-cycle-finished",
      "caption": "Compare the real starter, checkpoint and completed native project states."
    },
    "related": [
      "timeline",
      "key-selection-retiming",
      "curves",
      "constraints-fk-ik",
      "run-cycle"
    ],
    "sourceFiles": [
      "apps/editor/examples/learning-fixtures.rs",
      "docs/architecture/animation.md",
      "docs/ui/persistent-workspace.md"
    ]
  },
  {
    "id": "head-turn",
    "kind": "tutorial",
    "chapter": "advanced-rigging",
    "title": "Author a readable head turn",
    "summary": "Create front, quarter and side drawings and time them as a discrete character turn.",
    "difficulty": "Intermediate",
    "minutes": 45,
    "intro": "Current Rig Lab can tilt a whole front-facing plane in 3D, but that does not generate the hidden side of a face. This project authors the facial views explicitly and chooses them with a switch; the camera-scene project covers actual X/Y plane rotation separately. Inspect the supplied Head views hierarchy first: it may already contain the alternate drawing groups. Continue the missing setup or keys instead of duplicating existing complete variants.",
    "prerequisites": [
      "Layer groups, point editing and switches.",
      "Use the Nova artwork or supplied view starter."
    ],
    "objectives": [
      "Keep alternate drawings aligned to a neck attachment.",
      "Key discrete view changes.",
      "Distinguish drawn perspective from whole-plane3D tilt."
    ],
    "steps": [
      {
        "title": "Prepare the views container",
        "layer": "Head views",
        "tool": "Setup; Layers",
        "action": "Create Head views inside Nova. Put the original complete head drawing in a child named Front. Duplicate that child independently as Quarter and Side.",
        "values": "Direct children: Front, Quarter, Side; no linked geometry when their contours must differ.",
        "expected": "Three editable alternatives with a shared organizational parent.",
        "verify": "Each child contains a complete head, not just one eye.",
        "fix": "If edits to Quarter change Front, replace the linked copy with an independent duplicate.",
        "screen": "head-turn-start",
        "stage": "start"
      },
      {
        "title": "Align the shared attachment",
        "layer": "Front; Quarter; Side",
        "tool": "Move Layer; Edit Points",
        "action": "Show one child at a time and align its neck attachment and overall volume. Use Setup rather than creating compensating animation keys for an artwork-placement mistake.",
        "values": "Keep the head origin/neck position consistent across views.",
        "expected": "No unintended jump at a view change.",
        "verify": "Toggle variants while watching a fixed neck point.",
        "fix": "A group-center pivot is not proof the attachment aligns; inspect the actual artwork.",
        "screen": "head-turn-start",
        "stage": "start"
      },
      {
        "title": "Redesign the quarter view",
        "layer": "Quarter",
        "tool": "Edit Points (T); Pen Path",
        "action": "Change the contour and facial spacing: compress the far eye, move the nose toward the facing edge and adjust ear/hair overlap. Do not only horizontally scale the front drawing.",
        "values": "Retain the character palette; place features by the intended view.",
        "expected": "An authored quarter view with readable direction.",
        "verify": "At small size it reads as a turn rather than an accidentally skewed face.",
        "fix": "If the silhouette is unclear, simplify features before adding another camera effect.",
        "screen": "head-turn-checkpoint",
        "stage": "checkpoint"
      },
      {
        "title": "Create and switch the side view",
        "layer": "Side; Head views",
        "tool": "Edit Points; Window → Actions → Switches",
        "action": "Author a profile and configure Head views as a switch. Set Front as the Setup default and leave each child’s own visibility enabled.",
        "values": "Side is complete profile art; switch None means blank.",
        "expected": "One view is shown while all remain editable.",
        "verify": "The original head does not appear behind the chosen profile.",
        "fix": "Check hierarchy and hide/remove a separate original Head outside the switch if it overlaps.",
        "screen": "head-turn-checkpoint",
        "stage": "checkpoint"
      },
      {
        "title": "Time the graphic turn",
        "layer": "Head views switch",
        "tool": "Animate; switch channel; Channels",
        "action": "Insert an explicit Front key at 0, Quarter at 8 and Side at 16. Each choice holds until the next key. Add more drawn views if the turn needs finer visual steps.",
        "values": "Suggested Step choices0/8/16; no smooth morph is implied.",
        "expected": "An intentional sequence of visible views.",
        "verify": "Scrub the change frames and inspect neck position and silhouette.",
        "fix": "A switch cannot interpolate unseen anatomy; fix the drawing or add an authored intermediate view.",
        "screen": "head-turn-finished",
        "stage": "finished"
      },
      {
        "title": "Review and save the distinction",
        "layer": "Head views",
        "tool": "Playback; Camera /3D comparison",
        "action": "Save and export the drawn turn. If experimenting with X/Y rotation, place the entire character under one root plane and treat that tilt as a separate scene transform, not an automatic facial redraw.",
        "values": "Whole-plane tilt can rotate X/Y in0.31; the drawn head switch remains discrete.",
        "expected": "A clear, honest turn workflow and an editable set of views.",
        "verify": "The final shot communicates direction without an attachment jump.",
        "fix": "Do not describe a flat-plane yaw as a reconstructed volumetric head or a nested3D bone rig.",
        "screen": "head-turn-finished",
        "stage": "finished"
      }
    ],
    "sections": [
      {
        "title": "Two complementary kinds of turn",
        "paragraphs": [
          "Drawn view changes provide information about the hidden profile. X/Y plane rotation changes how an existing flat drawing is seen. Geometry objects can turn as actual solid geometry, but they are a different source type."
        ]
      },
      {
        "title": "Stable silhouettes beat excessive keys",
        "paragraphs": [
          "A turn can feel smoother with better spacing and one extra view, rather than many replacement keys that reuse almost identical drawings."
        ]
      }
    ],
    "pitfalls": [
      {
        "problem": "The head disappears.",
        "solution": "Check switch None, direct-child selection and each child’s own visibility."
      },
      {
        "problem": "The profile looks like a flattened front face.",
        "solution": "Author the nose, chin, hair and eye silhouette rather than relying entirely on Scale Layer."
      }
    ],
    "exercises": [
      "Add a three-quarter-back view as a new independent switch child.",
      "Compare a drawn quarter view against a separate whole-plane Y tilt in the camera-scene exercise."
    ],
    "demo": {
      "type": "native-stages",
      "start": "head-turn-start",
      "checkpoint": "head-turn-checkpoint",
      "finished": "head-turn-finished",
      "caption": "Compare the real starter, checkpoint and completed native project states."
    },
    "related": [
      "switches",
      "alternate-skeletons",
      "camera",
      "multiplane",
      "camera-scene"
    ],
    "sourceFiles": [
      "apps/editor/examples/learning-fixtures.rs",
      "docs/ui/spatial-scenes.md",
      "apps/editor/src/ui/controls_ui.rs"
    ]
  },
  {
    "id": "facial-expressions",
    "kind": "tutorial",
    "chapter": "advanced-rigging",
    "title": "Create a library of facial expressions",
    "summary": "Design distinct Neutral, Happy and Surprised faces and animate deliberate changes.",
    "difficulty": "Intermediate",
    "minutes": 35,
    "intro": "Expression design begins with the relationship between brows, eyes and mouth. This project uses whole expression drawings in a switch so the result is predictable before you explore bone-driven sculpting. Inspect the supplied Face expressions hierarchy first: it may already contain the alternate drawing groups. Continue the missing setup or keys instead of duplicating existing complete variants.",
    "prerequisites": [
      "Simple face and basic layer parenting.",
      "Read Switches."
    ],
    "objectives": [
      "Author complete coherent expression variants.",
      "Preserve face attachment and palette.",
      "Key and review held expression choices."
    ],
    "steps": [
      {
        "title": "Organize the neutral face",
        "layer": "Face expressions → Neutral",
        "tool": "Setup; Layers",
        "action": "Put the complete neutral facial drawing beneath Neutral inside Face expressions. Keep shared head/body artwork outside the switch unless every variant intentionally includes it.",
        "values": "Choose whether variants contain features-only or complete heads; do not mix the two designs.",
        "expected": "A clear expression boundary.",
        "verify": "Hiding Neutral removes exactly the intended expression artwork.",
        "fix": "If the head vanishes unexpectedly, check what belongs inside each variant.",
        "screen": "facial-expressions-start",
        "stage": "start"
      },
      {
        "title": "Create independent alternatives",
        "layer": "Happy; Surprised",
        "tool": "Duplicate layer; Edit Points",
        "action": "Duplicate Neutral independently and name the new groups Happy and Surprised. Preserve the neck/face attachment and shared style colors.",
        "values": "Independent geometry; identical organizational scale and placement.",
        "expected": "Three variants ready for expression edits.",
        "verify": "Editing one mouth does not change the other variant’s mouth.",
        "fix": "Avoid linked duplicates for intentionally different path geometry.",
        "screen": "facial-expressions-start",
        "stage": "start"
      },
      {
        "title": "Design emotion across the features",
        "layer": "Happy and Surprised",
        "tool": "Edit Points; Move Layer",
        "action": "For Happy coordinate eye/brow shape with the mouth. For Surprised separate the brows, open the eyes and make a suitable mouth silhouette. Judge the whole face rather than changing only one feature.",
        "values": "Use small controlled spacing changes before exaggerated distortion.",
        "expected": "Distinct, coherent emotional states.",
        "verify": "At reduced zoom each expression can be identified without reading its name.",
        "fix": "If a face looks confused, reduce contradictory feature cues instead of adding detail.",
        "screen": "facial-expressions-checkpoint",
        "stage": "checkpoint"
      },
      {
        "title": "Create the expression switch",
        "layer": "Face expressions",
        "tool": "Window → Actions → Switches",
        "action": "Make the selected parent a switch and choose Neutral as its default. Verify that every direct child remains visible so switch choice alone selects the expression.",
        "values": "Children Neutral/Happy/Surprised; blank None only when intentional.",
        "expected": "Exactly one complete expression is shown.",
        "verify": "Switching Happy does not leave a second mouth behind.",
        "fix": "A facial path outside the switch is still visible; move or remove the unintended duplicate.",
        "screen": "facial-expressions-checkpoint",
        "stage": "checkpoint"
      },
      {
        "title": "Animate a thought change",
        "layer": "Face expressions switch",
        "tool": "Animate; Channels; Key channel here",
        "action": "Record Neutral at the beginning, hold it, then change to Happy or Surprised at a motivated moment. Use Step choices; facial replacement is not a numeric blend.",
        "values": "Suggested initial0, reaction12, settle24; adjust timing to the intended idea.",
        "expected": "A readable expression change with a clear beat.",
        "verify": "Play once without scrubbing: the change should read as a reaction, not a flicker.",
        "fix": "If one frame flashesblank, inspect choice None and visibility keys near the change.",
        "screen": "facial-expressions-finished",
        "stage": "finished"
      },
      {
        "title": "Save the expression study",
        "layer": "Expression group",
        "tool": "Save; Characters reuse review",
        "action": "Save and reopen. Keep the expression drawings named for later mouth or character work. When packaging a complete rig, retain local dependencies within its character branch.",
        "values": "Preserve the editable variants, not only a rendered sprite sheet.",
        "expected": "A useful set of repeatable expression states.",
        "verify": "The saved file retains both the default and keyed choices.",
        "fix": "If a character export reports external masks/styles/ancestors, localize the dependency rather than dropping part of the look.",
        "screen": "facial-expressions-finished",
        "stage": "finished"
      }
    ],
    "sections": [
      {
        "title": "Whole expression versus independent switches",
        "paragraphs": [
          "One complete expression switch prevents incompatible eye/mouth combinations. Separate eye and mouth switches offer more combinations but require more review to keep expressions coherent."
        ]
      },
      {
        "title": "Beyond replacement",
        "paragraphs": [
          "Bone-driven corrections can interpolate local point deltas when a driver angle changes. They are a different controller from this discrete expression library."
        ]
      }
    ],
    "pitfalls": [
      {
        "problem": "The face changes location.",
        "solution": "Align artwork attachment in Setup before adjusting shot timing."
      },
      {
        "problem": "A smile remains during Surprised.",
        "solution": "Check for duplicate mouth artwork outside the chosen switch boundary."
      }
    ],
    "exercises": [
      "Create a restrained version and an exaggerated version of the same emotion.",
      "Try an independent eye switch only after the whole-expression version works."
    ],
    "demo": {
      "type": "native-stages",
      "start": "facial-expressions-start",
      "checkpoint": "facial-expressions-checkpoint",
      "finished": "facial-expressions-finished",
      "caption": "Compare the real starter, checkpoint and completed native project states."
    },
    "related": [
      "switches",
      "blinking-eyes",
      "head-turn",
      "facial-correctives"
    ],
    "sourceFiles": [
      "apps/editor/src/ui/controls_ui.rs",
      "docs/architecture/character-controls.md"
    ]
  },
  {
    "id": "mouth-switches",
    "kind": "tutorial",
    "chapter": "advanced-rigging",
    "title": "Build a mouth-switch rig",
    "summary": "Create Rest, Open and Wide mouth drawings and verify their discrete animation before adding sound.",
    "difficulty": "Intermediate",
    "minutes": 30,
    "intro": "A mouth switch is the reusable drawing target for both manual dialogue timing and reviewed speech cues. Build and align the drawings first; audio analysis cannot repair an incorrectly organized mouth group. Inspect the supplied Mouth hierarchy first: it may already contain the alternate drawing groups. Continue the missing setup or keys instead of duplicating existing complete variants.",
    "prerequisites": [
      "Simple face or facial-expression artwork.",
      "Understand direct-child switch choices."
    ],
    "objectives": [
      "Create a mouth-only switch.",
      "Keep feature placement stable between states.",
      "Distinguish switch keys from clip-based mouth cues."
    ],
    "steps": [
      {
        "title": "Separate the mouth",
        "layer": "Mouth group",
        "tool": "Setup; Layers",
        "action": "Create Mouth as a group at the intended face location and put the resting drawing in a direct child named Rest. Keep nose/eyes outside it.",
        "values": "Mouth → Rest; resting artwork shares the face attachment.",
        "expected": "A mouth-only control boundary.",
        "verify": "Hiding Mouth leaves the rest of the face visible.",
        "fix": "If selecting Mouth selects a path rather than a group, rename the old path and create an organizing group.",
        "screen": "mouth-switches-start",
        "stage": "start"
      },
      {
        "title": "Author useful open drawings",
        "layer": "Open; Wide",
        "tool": "Ellipse; Pen Path; Edit Points",
        "action": "Duplicate or draw Open and Wide as independent child groups. Keep them centered at the same mouth location, with enough negative space to read an opening.",
        "values": "Direct children Rest/Open/Wide; simple dark interior and optional lip contour.",
        "expected": "Three aligned readable mouth states.",
        "verify": "Compare the switch children one at a time.",
        "fix": "Do not place an opaque face-colored rectangle over the head unless it is an intentional part of every state.",
        "screen": "mouth-switches-start",
        "stage": "start"
      },
      {
        "title": "Enable the switch",
        "layer": "Mouth",
        "tool": "Window → Actions → Switches",
        "action": "Make Mouth a switch and choose Rest as its Setup default. Leave its child drawings visible.",
        "values": "None is a blank mouth;Rest is the intended visible rest drawing.",
        "expected": "Only one mouth drawing appears.",
        "verify": "The group can choose Rest,Open and Wide independently of the eyes.",
        "fix": "If two mouths show, find a stray path outside Mouth or an incorrectly nested variant.",
        "screen": "mouth-switches-checkpoint",
        "stage": "checkpoint"
      },
      {
        "title": "Test explicit timing",
        "layer": "Mouth switch",
        "tool": "Animate; Channels",
        "action": "Key Rest at 0 and alternate Open/Wide/Rest over a few frames. Insert an explicit starting switch-channel key when the default choice has not changed.",
        "values": "Suggested test:0Rest,6Open,9Wide,12Rest;Step interpolation.",
        "expected": "An ordinary discrete mouth animation.",
        "verify": "Frame stepping shows held choices with no accidental missing state.",
        "fix": "Do not expect Smooth to generate in-between drawings for a switch.",
        "screen": "mouth-switches-checkpoint",
        "stage": "checkpoint"
      },
      {
        "title": "Prepare cue-friendly names",
        "layer": "Mouth and children",
        "tool": "Layers; Audio /Recording targets",
        "action": "Keep unique stable names and a clear Mouth group. The talking-character tutorial can map audio cues to these children. If using Rhubarb A–X conventions later, either name additional drawings accordingly or map the detected visemes explicitly.",
        "values": "A simplified3-mouth rig is valid; mapping may send several visemes to the same drawing.",
        "expected": "A useful target for manual or recognized timing.",
        "verify": "The mouth target menu identifies the intended group, not the whole character.",
        "fix": "Automatic name matching requires exact unique conventions; explicit mapping is safer than guessing.",
        "screen": "mouth-switches-finished",
        "stage": "finished"
      },
      {
        "title": "Save and reset the test",
        "layer": "Mouth",
        "tool": "Undo test keys if desired; Save",
        "action": "Save a mouth-rig master. Keep or remove the short test keys deliberately before adding clip-based cues; ordinary switch animation will resume outside active cues.",
        "values": "Retain Rest/Open/Wide artwork and the switch definition.",
        "expected": "An editable mouth rig ready for sound.",
        "verify": "Reopen and test the default state once more.",
        "fix": "Applied clip cues can override ordinary switch keys during their active ranges; inspect the right driver.",
        "screen": "mouth-switches-finished",
        "stage": "finished"
      }
    ],
    "sections": [
      {
        "title": "Rest is a drawing, None is a blank choice",
        "paragraphs": [
          "Keeping those concepts separate prevents a silent mouth from vanishing unintentionally."
        ]
      },
      {
        "title": "Visemes are drawing conventions",
        "paragraphs": [
          "A recognized sound can map to a shared mouth shape. The current reviewed speech workflow emits viseme timing rather than a word transcript or guaranteed perfect performance."
        ]
      }
    ],
    "pitfalls": [
      {
        "problem": "Lip cues do not visibly change the mouth.",
        "solution": "Confirm the selected clip, switch group, direct-child mapping and the chosen children’s visibility."
      },
      {
        "problem": "Manual switch keys appear ignored.",
        "solution": "Look for active mouth cues, which apply while their referenced audio clip and cue range are active."
      }
    ],
    "exercises": [
      "Add a closed-pressure mouth for M/B/P and compare it with Rest.",
      "Create an asymmetric speaking mouth while retaining a consistent center."
    ],
    "demo": {
      "type": "native-stages",
      "start": "mouth-switches-start",
      "checkpoint": "mouth-switches-checkpoint",
      "finished": "mouth-switches-finished",
      "caption": "Compare the real starter, checkpoint and completed native project states."
    },
    "related": [
      "switches",
      "talking-character",
      "facial-expressions"
    ],
    "sourceFiles": [
      "apps/editor/src/ui/controls_ui.rs",
      "docs/ui/media-expansion.md",
      "docs/architecture/production-media.md"
    ]
  },
  {
    "id": "talking-character",
    "kind": "tutorial",
    "chapter": "animation",
    "title": "Make a talking character",
    "summary": "Practice manual mouth timing with a labeled tone guide, then replace it with real voice for a reviewed dialogue pass.",
    "difficulty": "Intermediate",
    "minutes": 45,
    "intro": "Build a dialogue workflow from a working mouth switch and a short audio clip. The downloadable practice uses a generated timing tone and hand-authored mouth cues: it is an audio/cue demonstration, not recorded speech, a finished spoken performance or phonetic-recognition output. Complete the timing exercise with that tone, then replace it with your own permitted voice recording for real dialogue.",
    "prerequisites": [
      "A working Mouth switch or the supplied starter.",
      "Your own permitted short voice clip for a real dialogue pass; the included tone is only a timing guide.",
      "FFmpeg when the chosen import/video adapter needs conversion; Rhubarb is optional for analysis of actual voice."
    ],
    "objectives": [
      "Preview audio before committing an import.",
      "Align explicit nonoverlapping mouth cues with the selected clip.",
      "Distinguish a tone/manual-cue exercise from an optional reviewed speech-analysis workflow."
    ],
    "steps": [
      {
        "title": "Inspect the mouth and timing guide",
        "layer": "Mouth → Rest / Open / Wide",
        "tool": "Setup; Switches; Audio / Recording",
        "action": "Open the starter, save a copy and inspect the existing mouth drawings. Listen to any supplied audio before describing it: the practice tone marks timing only. Check for existing clips/cues in a checkpoint before importing another copy.",
        "values": "Practice tone is synthetic; Rest/Open/Wide are editable drawings.",
        "expected": "A known mouth target and an honest understanding of the audio source.",
        "verify": "Manual switch choices affect the mouth while the rest of the face stays visible.",
        "fix": "Do not run phonetic analysis on the timing tone and present the result as recognized speech.",
        "screen": "talking-character-start",
        "stage": "start"
      },
      {
        "title": "Preview a real voice or retain the exercise tone",
        "layer": "Selected audio clip",
        "tool": "Window → Audio / Recording → Audio clips",
        "action": "For actual dialogue choose Preview audio file and select your own permitted voice clip. Inspect its waveform, duration, format and insertion frame, then click Import audio. If completing only the supplied exercise, keep the existing timing tone and continue its manual cue pass.",
        "values": "Use a short line of roughly 1–3 seconds initially; review before Import.",
        "expected": "An intentional clip, not an accidental duplicate or an uncommitted review.",
        "verify": "Playback contains the intended tone or voice and starts at the chosen frame.",
        "fix": "Preparing a file does not insert it. Replace or remove an obsolete exercise clip explicitly if its sound should no longer be mixed.",
        "screen": "talking-character-start",
        "stage": "start"
      },
      {
        "title": "Align the clip and mouth target",
        "layer": "Dialogue clip; Mouth switch",
        "tool": "Audio clips; Lip sync targets",
        "action": "Set Start frame, source In/Out, gain and mute deliberately, then choose that clip and the intended Mouth switch in Lip sync. For a new voice recording, rebuild cue timing for that voice rather than keeping the tone’s example timings.",
        "values": "Source Out and cue Out are exclusive; neutral gain is 1.",
        "expected": "The selected sound and mouth group have an explicit timing relationship.",
        "verify": "Seek through the waveform and confirm the intended face is the cue target.",
        "fix": "Moving a clip moves its dependent cues too; do not independently translate the same timings a second time.",
        "screen": "talking-character-checkpoint",
        "stage": "checkpoint"
      },
      {
        "title": "Author or review mouth timing",
        "layer": "Mouth cues",
        "tool": "Lip sync → Manual / amplitude; optional Phonetic draft",
        "action": "For the tone exercise use explicit Rest/Open/Wide cues to demonstrate timing. For real voice, make a manual pass or use installed Rhubarb to analyze the voice, map detected visemes to drawings and review the candidate rows before Apply. These are separate workflows, not evidence that the bundled tone was recognized.",
        "values": "Cue spans [In, Out); no overlap on one mouth switch; several visemes may map to one simple drawing.",
        "expected": "An explainable cue plan with an appropriate source.",
        "verify": "Inspect rests and closures frame by frame; listen to actual voice when judging speech fit.",
        "fix": "Amplitude drafts only follow loudness. They do not recognize phonemes, and even a recognizer draft still needs mapping and review.",
        "screen": "talking-character-checkpoint",
        "stage": "checkpoint"
      },
      {
        "title": "Commit the intended performance",
        "layer": "Mouth and head/torso channels",
        "tool": "Apply reviewed cues; Pose Bones",
        "action": "Apply a valid reviewed voice draft once, or finish the manual cues. Add a small head/body response after the mouth timing reads. The supplied tone/cues can illustrate the commit and override rules but remain a timing exercise.",
        "values": "Check replacement scope for the selected clip; cues from other clips may still conflict.",
        "expected": "Committed editable timing and restrained supporting acting.",
        "verify": "Temporarily mute the sound to inspect the visual beat, then unmute for listening review.",
        "fix": "Muting a clip retains its mouth animation. Edit/remove cues when a rest mouth is intended instead.",
        "screen": "talking-character-finished",
        "stage": "finished"
      },
      {
        "title": "Save and inspect the delivered result",
        "layer": "Talking-character project",
        "tool": "Save; Window → Delivery",
        "action": "Save/reopen and export a preview. With your own voice, play the actual result and inspect audible timing and expression. With the example tone, label the output as a timing study rather than a speech performance.",
        "values": "Keep the editable master; MP4 needs the available external encoder and even dimensions.",
        "expected": "A checked audio/cue project with its source accurately described.",
        "verify": "The exported sound and visible cue timing match the version you meant to render.",
        "fix": "A successful encode does not certify physical audio-device latency or automatically approve lip sync.",
        "screen": "talking-character-finished",
        "stage": "finished"
      }
    ],
    "sections": [
      {
        "title": "What the supplied audio demonstrates",
        "paragraphs": [
          "The generated tone is a reproducible timing guide. Its hand-authored cues exercise clip placement, mouth targeting, holds and saving; they do not demonstrate phonetic accuracy or recorded dialogue."
        ]
      },
      {
        "title": "Optional analysis of actual voice",
        "paragraphs": [
          "With a real voice clip and Rhubarb available, prepare a phonetic draft, map visemes, review its timing and explicitly Apply or Discard. Preparing audio or analyzing a draft does not itself change the authored project."
        ]
      }
    ],
    "pitfalls": [
      {
        "problem": "The mouth still moves after audio is muted.",
        "solution": "Mute affects sound and retains cues. Edit or clear the appropriate cue ranges when a different visual result is required."
      },
      {
        "problem": "A speech draft cannot be applied.",
        "solution": "Check mapping, stale inputs, locks, timing overlaps and the selected clip/switch. Rebuild the review after changing its source."
      }
    ],
    "exercises": [
      "Complete the manual tone exercise, then replace the tone with a short voice clip and retime the mouth deliberately.",
      "Compare a manual voice pass with a reviewed Rhubarb pass without treating either as automatically correct."
    ],
    "demo": {
      "type": "native-stages",
      "start": "talking-character-start",
      "checkpoint": "talking-character-checkpoint",
      "finished": "talking-character-finished",
      "caption": "Compare the real starter, checkpoint and completed native project states."
    },
    "related": [
      "mouth-switches",
      "actions",
      "conversation"
    ],
    "sourceFiles": [
      "docs/ui/media-expansion.md",
      "apps/editor/src/ui/media_expansion_ui.rs",
      "docs/architecture/production-media.md"
    ]
  },
  {
    "id": "reusable-rig",
    "kind": "tutorial",
    "chapter": "advanced-rigging",
    "title": "Package a reusable character rig",
    "summary": "Register a self-contained character, create a scoped action and import an independent copy.",
    "difficulty": "Advanced",
    "minutes": 50,
    "intro": "A reusable rig needs owned artwork, bones and controllers, not just a saved picture. Inspect the supplied starter, register a self-contained character, then verify independent duplication and a scoped action.",
    "prerequisites": [
      "A tested full-body rig.",
      "Understand the action editor and Apply/Cancel."
    ],
    "objectives": [
      "Register a clear character boundary.",
      "Duplicate complete independent rigs.",
      "Apply, export and reimport owned reusable motion."
    ],
    "steps": [
      {
        "title": "Audit the source branch",
        "layer": "Nova group and its bones",
        "tool": "Setup; Layers; Skeleton",
        "action": "Inspect all artwork beneath Nova and the bone trees that drive it. Verify that an unrelated actor or background does not share those bindings. Save a separate reuse study.",
        "values": "One self-contained source character; no accidental external mask/path dependency.",
        "expected": "A clear ownership boundary.",
        "verify": "Testing a Nova bone does not drive unrelated artwork.",
        "fix": "Resolve shared external bindings before registration instead of silently detaching data.",
        "screen": "reusable-rig-start",
        "stage": "start"
      },
      {
        "title": "Register or inspect the character",
        "layer": "Nova / Main set",
        "tool": "Window → Characters",
        "action": "If the starter is not registered, select Nova and choose Create from selected group with a useful name. If it is already registered, inspect the existing definition rather than nesting another character around it.",
        "values": "The initial Main bone set owns complete relevant root bone trees.",
        "expected": "A character container with owned artwork and skeleton.",
        "verify": "Moving the container keeps artwork and handles aligned.",
        "fix": "An ordinary artwork group is not automatically a registered character; confirm its Characters entry.",
        "screen": "reusable-rig-start",
        "stage": "start"
      },
      {
        "title": "Duplicate an independent actor",
        "layer": "Registered Nova",
        "tool": "Characters → Duplicate rig",
        "action": "Make a complete rig duplicate and place its new container beside the source. Test a bone on the duplicate while watching the original. After verifying independence, Undo the temporary duplicate if you want to return to the single-character asset shown in the finished native package.",
        "values": "Fresh identities for artwork, bones, controls and reusable motion.",
        "expected": "Two independent actors.",
        "verify": "The duplicate’s arm pose leaves the original arm unchanged.",
        "fix": "A linked shape copy or artwork-library insertion is not a complete independent-rig duplicate.",
        "screen": "reusable-rig-checkpoint",
        "stage": "checkpoint"
      },
      {
        "title": "Create and apply a scoped action",
        "layer": "Nova Main; Wave action",
        "tool": "Window → Actions; action editor",
        "action": "Choose the intended character/set and create or edit a short wave action in local frames. Finish by Apply action; Cancel discards the draft. Inspect an existing action in a checkpoint rather than creating another with the same purpose accidentally.",
        "values": "Suggested duration 24 local frames; action Auto-key starts enabled.",
        "expected": "Committed reusable motion for the intended set.",
        "verify": "Placing the action uses the newly applied tracks.",
        "fix": "An open action draft is transient; Apply or Cancel before saving or exporting the rig.",
        "screen": "reusable-rig-checkpoint",
        "stage": "checkpoint"
      },
      {
        "title": "Export and import the complete rig",
        "layer": "Selected character",
        "tool": "Characters → Export rig… / Import rig file…",
        "action": "Export to a new .riglab package, then import that file into a compatible shot. Read the import summary and inspect the new character’s placement and ownership.",
        "values": "Source and destination frame rates must agree.",
        "expected": "A portable editable rig asset.",
        "verify": "Imported bones/actions are independent from any existing actor.",
        "fix": "Localize blocked external or animated ancestor dependencies instead of dropping them without review.",
        "screen": "reusable-rig-finished",
        "stage": "finished"
      },
      {
        "title": "Verify an actual reuse",
        "layer": "Imported character",
        "tool": "Action Clips; Save/reopen",
        "action": "Place the scoped action on the imported rig, save/reopen and test another pose. Keep the source rig package separate from the shot that uses it.",
        "values": "Review clip Start, exclusive End, Repeats and mixing.",
        "expected": "A demonstrably reusable rig.",
        "verify": "Only the intended character/set responds to its action.",
        "fix": "If the wrong actor moves, inspect action ownership and the type of duplication used.",
        "screen": "reusable-rig-finished",
        "stage": "finished"
      }
    ],
    "sections": [
      {
        "title": "Independent sets and shared-bone variants differ",
        "paragraphs": [
          "Characters can create independent bone sets with their own skeletons. Older deformation variants retain shared bones. A Step set switch chooses a branch; it does not blend two independent skeletons."
        ]
      },
      {
        "title": "Retargeting is a reviewed mapping",
        "paragraphs": [
          "Bone-name matching supplies suggestions. Current retargeting copies local angle motion with hierarchy checks; it does not infer anatomy, solve foot contact or automatically compensate every difference in rest orientation."
        ]
      },
      {
        "title": "What the finished asset contains",
        "paragraphs": [
          "The supplied finished file contains one registered character with its reusable action/clip data. The independent-duplicate check is a learner exercise; undo that temporary copy when preparing a single-character package."
        ]
      }
    ],
    "pitfalls": [
      {
        "problem": "Registration or export reports a shared dependency.",
        "solution": "Review the indicated bone, mask, path or ancestor and make the intended rig boundary self-contained."
      },
      {
        "problem": "The action appears to target another actor.",
        "solution": "Check action owner and set. Do not compensate with opposite keys on the unintended actor."
      }
    ],
    "exercises": [
      "Export a rig with one scoped wave and import it twice.",
      "Create an alternate independent set and compare its Step switch with an action blend."
    ],
    "demo": {
      "type": "native-stages",
      "start": "reusable-rig-start",
      "checkpoint": "reusable-rig-checkpoint",
      "finished": "reusable-rig-finished",
      "caption": "Compare the real starter, checkpoint and completed native project states."
    },
    "related": [
      "character-library",
      "alternate-skeletons",
      "action-editor",
      "action-clips",
      "retargeting"
    ],
    "sourceFiles": [
      "docs/ui/character-workflow.md",
      "apps/editor/src/ui/character_ui.rs",
      "crates/scene-core/src/editing/character_edit.rs"
    ]
  },
  {
    "id": "facial-correctives",
    "kind": "tutorial",
    "chapter": "advanced-rigging",
    "title": "Sculpt a bone-driven facial corrective",
    "summary": "Use a driver angle to blend a local mouth/cheek correction without replacing the source curve.",
    "difficulty": "Advanced",
    "minutes": 45,
    "intro": "Use a named bone angle to blend a local vector correction. The controller retains source geometry and separate point deltas; it is not a general facial node graph or an arbitrary blendshape editor.",
    "prerequisites": [
      "Know bone pose offsets and vector point editing.",
      "Use the staged facial path and Smile driver."
    ],
    "objectives": [
      "Define meaningful Rest and Full angles.",
      "Sculpt where the corrective has useful influence.",
      "Review neutral, intermediate and full expressions."
    ],
    "steps": [
      {
        "title": "Inspect source and driver",
        "layer": "Mouth or Cheek; Smile driver",
        "tool": "Setup; Layers; Skeleton",
        "action": "Identify the editable facial path and the separate Smile driver bone. Keep the source unlocked and inspect the neutral contour before adding corrections.",
        "values": "The driver is a bone; the target is a vector path.",
        "expected": "Two unambiguous controller selections.",
        "verify": "Selecting the path exposes geometry rather than raster pixels.",
        "fix": "Use the raster-mesh workflow for pixel artwork instead of a vector corrective.",
        "screen": "facial-correctives-start",
        "stage": "start"
      },
      {
        "title": "Pose the full expression",
        "layer": "Smile driver",
        "tool": "Animate; Pose Bones",
        "action": "Seek to the intended expression frame, pose and key the driver near its desired full angle. This must be an authored Animate pose, not a temporary Test Bones angle.",
        "values": "Suggested neutral 0° at 0; full +30° near 12.",
        "expected": "A known full-expression pose.",
        "verify": "The driver’s angle channel has a key at the intended frame.",
        "fix": "Temporary Test Bones excludes ordinary corrective evaluation; leave it before sculpting.",
        "screen": "facial-correctives-start",
        "stage": "start"
      },
      {
        "title": "Create or inspect the corrective",
        "layer": "Facial path plus driver",
        "tool": "Window → Actions → Correctives",
        "action": "If absent, choose Add corrective for shape + bone. Name it and inspect Enabled, Rest angle and Full angle. If the checkpoint already contains it, use that controller instead of creating a duplicate.",
        "values": "Suggested Rest 0° / Full 30° in driver-relative angles.",
        "expected": "An explicit bone-driven correction.",
        "verify": "The displayed influence approaches full at the chosen pose.",
        "fix": "Verify the selected shape and bone before adding another controller.",
        "screen": "facial-correctives-checkpoint",
        "stage": "checkpoint"
      },
      {
        "title": "Sculpt restrained local deltas",
        "layer": "Facial vector points",
        "tool": "Sculpt points in posed view",
        "action": "At useful full influence, activate sculpting and move a few anchors or handles. Compare the same posed frame with the corrective enabled and disabled.",
        "values": "Begin with a few scene pixels; preserve coherent neighboring handles.",
        "expected": "An improved full expression without rewriting the source contour.",
        "verify": "Disabling the corrective reveals the original posed path.",
        "fix": "Near-zero influence is not a suitable sculpting state; return near the Full angle.",
        "screen": "facial-correctives-checkpoint",
        "stage": "checkpoint"
      },
      {
        "title": "Review the full driver range",
        "layer": "Smile driver and correction",
        "tool": "Frame stepping; Motion Graph",
        "action": "Scrub neutral, partial and full angles. Inspect the intermediate face, not only the attractive endpoint, and reduce overcorrection where needed.",
        "values": "Review approximately 0°, 15° and 30° for this suggested range.",
        "expected": "A useful transition through expressions.",
        "verify": "Returning to Rest restores the neutral contour.",
        "fix": "Reduce excessive deltas before layering another corrective over the same problem.",
        "screen": "facial-correctives-finished",
        "stage": "finished"
      },
      {
        "title": "Preserve the controller",
        "layer": "Owned facial path and driver",
        "tool": "Save/reopen; character export review",
        "action": "Save, reopen and repeat the range check. For a reusable character, ensure driver and target are within the intended set boundary.",
        "values": "Source geometry and controller deltas remain editable.",
        "expected": "A retained facial control suitable for acting.",
        "verify": "The reopened file reproduces the neutral/full states.",
        "fix": "If the neutral changed permanently, inspect whether Setup source points were edited instead of posed corrective deltas.",
        "screen": "facial-correctives-finished",
        "stage": "finished"
      }
    ],
    "sections": [
      {
        "title": "What changes during evaluation",
        "paragraphs": [
          "The corrective stores local point deltas and weights them from a bone’s relative pose angle. At its rest condition those deltas need not alter the original contour."
        ]
      },
      {
        "title": "Use explainable drivers",
        "paragraphs": [
          "A clearly named Smile driver and tested angle range are easier to maintain than several anonymous controllers whose effects overlap unpredictably."
        ]
      }
    ],
    "pitfalls": [
      {
        "problem": "Sculpting appears ineffective.",
        "solution": "Check Enabled, the target path, current driver angle and displayed influence; pose near Full."
      },
      {
        "problem": "Neutral geometry changed.",
        "solution": "Undo unintended Setup point edits and use the corrective’s posed sculpt controls."
      }
    ],
    "exercises": [
      "Add a subtle eyebrow correction on a separately named driver.",
      "Compare a discrete Happy switch with a smoothly driven mouth correction."
    ],
    "demo": {
      "type": "native-stages",
      "start": "facial-correctives-start",
      "checkpoint": "facial-correctives-checkpoint",
      "finished": "facial-correctives-finished",
      "caption": "Compare the real starter, checkpoint and completed native project states."
    },
    "related": [
      "smart-bone-correctives",
      "skeletal-basics",
      "facial-expressions",
      "acting"
    ],
    "sourceFiles": [
      "apps/editor/src/ui/controls_ui.rs",
      "docs/architecture/character-controls.md"
    ]
  },
  {
    "id": "limb-mesh",
    "kind": "tutorial",
    "chapter": "advanced-rigging",
    "title": "Deform a flexible limb with a vector cage",
    "summary": "Add a small cage, key restrained offsets and inspect the triangles between poses.",
    "difficulty": "Advanced",
    "minutes": 45,
    "intro": "A small vector cage can add a controlled flexible accent to a limb. It deforms path geometry rather than supplying automatic anatomy. Inspect every sampled pose because valid endpoints do not guarantee valid intermediate triangles.",
    "prerequisites": [
      "An editable vector limb path.",
      "Understand Setup, Animate and explicit keying."
    ],
    "objectives": [
      "Create a small vector cage.",
      "Key deliberate vertex offsets.",
      "Review folds and combined influences."
    ],
    "steps": [
      {
        "title": "Select the intended source",
        "layer": "Front forearm vector path",
        "tool": "Setup; Select Shape",
        "action": "Open the starter and select the individual forearm path. Inspect any existing skin binding and deformation so you know what supplies its current shape.",
        "values": "One vector path, not the whole Nova group or a raster image.",
        "expected": "An unambiguous cage target.",
        "verify": "The selected path has editable vector points.",
        "fix": "For a PNG or paint layer, choose the separate raster-mesh workflow instead.",
        "screen": "limb-mesh-start",
        "stage": "start"
      },
      {
        "title": "Create or inspect a small cage",
        "layer": "Front forearm",
        "tool": "Window → Actions → Mesh / pins",
        "action": "Choose Add 3 × 3 cage if none exists, then show its vertices. In a checkpoint with a cage, inspect that existing mesh rather than adding another.",
        "values": "Nine initial vertices are sufficient for the exercise.",
        "expected": "A visible rest grid around the limb.",
        "verify": "The unposed mesh does not unexpectedly distort the source.",
        "fix": "Temporarily isolate other drivers if you cannot explain the initial shape.",
        "screen": "limb-mesh-start",
        "stage": "start"
      },
      {
        "title": "Establish neutral vertex keys",
        "layer": "Chosen cage vertices",
        "tool": "Animate; Key selected vertex",
        "action": "At frame 0 explicitly key the intended vertices at their current offsets. Confirm Auto-key before editing a new frame.",
        "values": "Neutral offset 0,0 for the chosen vertex channels.",
        "expected": "A clear baseline for deformation.",
        "verify": "Channels identifies the intended mesh vertex targets.",
        "fix": "With Auto-key off, use the explicit key action before trying to change a frame without keys.",
        "screen": "limb-mesh-checkpoint",
        "stage": "checkpoint"
      },
      {
        "title": "Pose a restrained accent",
        "layer": "Middle cage vertices",
        "tool": "Canvas cage handles; Offset fields",
        "action": "At a later frame move a few middle vertices. Use the numeric offset for precision and watch triangle validity while making a soft bend.",
        "values": "Suggested accent near 12; start with 5–10 px offsets.",
        "expected": "A small controlled vector deformation.",
        "verify": "The preview has no collapsed or folded triangles.",
        "fix": "Reduce movement or distribute it across neighboring vertices when invalid feedback appears.",
        "screen": "limb-mesh-checkpoint",
        "stage": "checkpoint"
      },
      {
        "title": "Check the in-between shapes",
        "layer": "Cage and any bone/pin drivers",
        "tool": "Frame stepping; Motion Graph",
        "action": "Review every intermediate frame as well as both endpoints. Skeletal motion, pins and raw vertex offsets can combine into a fold between valid keys.",
        "values": "The practice retains its project range; vertex keys alone do not require trimming it.",
        "expected": "A valid deformation throughout the intended motion.",
        "verify": "The limb retains silhouette and joint coverage at playback speed.",
        "fix": "Simplify overlapping drivers before increasing cage density or adding many repair keys.",
        "screen": "limb-mesh-finished",
        "stage": "finished"
      },
      {
        "title": "Save and compare the effect",
        "layer": "Front forearm cage",
        "tool": "Cage enabled; Save/reopen",
        "action": "Toggle Cage enabled to compare actual deformation, restore it and save. Reopen and export a short preview. Show vertices controls the editing overlay; it does not disable the effect.",
        "values": "Editing grids stay outside rendered output.",
        "expected": "A tested editable mesh study.",
        "verify": "The exported limb deforms as intended without a visible cage overlay.",
        "fix": "If output looks unchanged, inspect Cage enabled and the current authored frame, not only Show vertices.",
        "screen": "limb-mesh-finished",
        "stage": "finished"
      }
    ],
    "sections": [
      {
        "title": "Cage versus raster mesh",
        "paragraphs": [
          "The vector cage changes path geometry. A raster mesh has source positions, UVs and separate topology rules. Use the workflow that matches the selected source."
        ]
      },
      {
        "title": "Invalid geometry is meaningful feedback",
        "paragraphs": [
          "Collapsed or folded triangles are rejected rather than quietly replaced by another shape. Redesign the deformation or timing when the preview reports a fold."
        ]
      }
    ],
    "pitfalls": [
      {
        "problem": "A valid endpoint fails at a midpoint.",
        "solution": "Inspect interpolation and combined bone/pin motion; reduce offsets or adjust timing."
      },
      {
        "problem": "The cage is absent from export.",
        "solution": "That overlay is intentionally absent. Check whether the artwork itself has the intended deformation."
      }
    ],
    "exercises": [
      "Compare a subtle hand accent using fewer cage vertices.",
      "Try a separate raster mesh without assuming its source-topology controls match the vector cage."
    ],
    "demo": {
      "type": "native-stages",
      "start": "limb-mesh-start",
      "checkpoint": "limb-mesh-checkpoint",
      "finished": "limb-mesh-finished",
      "caption": "Compare the real starter, checkpoint and completed native project states."
    },
    "related": [
      "vector-mesh-pins",
      "smart-bone-correctives",
      "constraints-fk-ik"
    ],
    "sourceFiles": [
      "apps/editor/src/ui/controls_ui.rs",
      "docs/architecture/character-controls.md",
      "docs/ui/raster-deformation.md"
    ]
  },
  {
    "id": "run-cycle",
    "kind": "tutorial",
    "chapter": "animation",
    "title": "Design an energetic run cycle",
    "summary": "Create a faster cyclic action with clear contact, recoil and flight silhouettes.",
    "difficulty": "Advanced",
    "minutes": 65,
    "intro": "A run differs from a walk in contact, recoil and flight—not only playback speed. This project uses deliberately authored poses on a tested rig. The finished sample is a 16-frame cycle, with an unexported closing key retained at 16.",
    "prerequisites": [
      "Complete the walk-cycle study.",
      "A tested full-body rig; use a registered character container for any whole-character travel."
    ],
    "objectives": [
      "Create readable contact and flight silhouettes.",
      "Close a shorter cycle cleanly.",
      "Review hand/foot arcs and support intervals."
    ],
    "steps": [
      {
        "title": "Prepare a separate run study",
        "layer": "Nova rig",
        "tool": "Animate; Project settings",
        "action": "Save a new copy. Inspect the starter’s existing shot and keys before changing it. Use World view for bone handles and temporarily reach the closing pose while authoring.",
        "values": "Suggested authoring Out 17; final range [0,16) at 24 fps.",
        "expected": "A clear short-cycle scope.",
        "verify": "Frame 16 is reachable while creating the endpoint.",
        "fix": "Keep the walk master separate so the new timing can be compared or undone safely.",
        "screen": "run-cycle-start",
        "stage": "start"
      },
      {
        "title": "Block the first contact",
        "layer": "Legs, torso and arms",
        "tool": "Pose Bones; Key pose",
        "action": "Create a driving contact with opposite arm swing and a modest torso attitude. Key the complete pose rather than relying on an unkeyed rest state.",
        "values": "First contact at 0; use moderate angles appropriate to the rig’s rest axes.",
        "expected": "A readable running silhouette.",
        "verify": "The support foot and direction of effort are clear.",
        "fix": "Repair merged limb silhouettes before polishing their curves.",
        "screen": "run-cycle-start",
        "stage": "start"
      },
      {
        "title": "Add recoil and flight",
        "layer": "Leg and arm chains",
        "tool": "Pose Bones; Channels",
        "action": "Bend into recoil, then create a clear flight pose. For whole-body travel use a registered character container; do not move bound limb rest matrices as a substitute.",
        "values": "Suggested early breakdowns 2,4,6; visible flight is the goal.",
        "expected": "Run-specific action rather than a sped-up walk.",
        "verify": "At least one interval clearly shows both feet out of support.",
        "fix": "Check the ground reference and actual body pose instead of assuming a high knee automatically means flight.",
        "screen": "run-cycle-checkpoint",
        "stage": "checkpoint"
      },
      {
        "title": "Exchange roles and close",
        "layer": "Whole pose",
        "tool": "Pose Bones; Key pose",
        "action": "Create the opposite contact at half cycle, then its recoil/flight and an exact return to the initial pose. Inspect any existing checkpoint keys before duplicating onto occupied destinations.",
        "values": "Opposite contact around 8; closing pose at 16 equals 0.",
        "expected": "A balanced alternating cycle.",
        "verify": "The two halves have comparable timing and the seam matches.",
        "fix": "Key collisions are rejected; select only the source keys you intend to duplicate.",
        "screen": "run-cycle-checkpoint",
        "stage": "checkpoint"
      },
      {
        "title": "Refine arcs and spacing",
        "layer": "Feet, hands and body channels",
        "tool": "Motion Graph; frame stepping",
        "action": "Check the entire cycle for foot flips, unexpected pauses and shoulder jitter. Keep contact short but readable and flight clear without making every part oscillate equally.",
        "values": "Review all integer frames as well as normal-speed playback.",
        "expected": "An energetic, controlled run.",
        "verify": "Each hand and foot follows a readable arc through reversals.",
        "fix": "Speed does not fix a weak pose; return to the silhouette when necessary.",
        "screen": "run-cycle-finished",
        "stage": "finished"
      },
      {
        "title": "Trim and preserve the loop",
        "layer": "Run shot",
        "tool": "Project settings; Save; Delivery",
        "action": "Set final Out 16, retaining the closing keys at 16. Save/reopen and export 16 images. Add travel or action repeats only after the single-cycle loop works.",
        "values": "Final [0,16); duration 16/24 seconds at 24 fps.",
        "expected": "A checked cyclic run study.",
        "verify": "The export count is 16 with no duplicate closing image.",
        "fix": "Forward travel requires matching stride timing to container speed and reviewing contact again.",
        "screen": "run-cycle-finished",
        "stage": "finished"
      }
    ],
    "sections": [
      {
        "title": "Travel requires the right owner",
        "paragraphs": [
          "A registered character container moves artwork, skin matrices and controllers together. Moving isolated bound parts is not an equivalent whole-character operation."
        ]
      },
      {
        "title": "Give each pose a job",
        "paragraphs": [
          "Contact explains landing, recoil accepts weight and flight separates the run from a walk. Add keys only when they clarify those events."
        ]
      }
    ],
    "pitfalls": [
      {
        "problem": "The run looks like a fast walk.",
        "solution": "Redesign the flight and driving poses instead of only shortening the range."
      },
      {
        "problem": "Feet skid after adding travel.",
        "solution": "Match character-container speed to stride length and timing, then review support frames."
      }
    ],
    "exercises": [
      "Make a restrained jog and an exaggerated sprint from the same rig.",
      "Place a scoped run action in repeated clips only after the single-cycle seam is convincing."
    ],
    "demo": {
      "type": "native-stages",
      "start": "run-cycle-start",
      "checkpoint": "run-cycle-checkpoint",
      "finished": "run-cycle-finished",
      "caption": "Compare the real starter, checkpoint and completed native project states."
    },
    "related": [
      "walk-cycle",
      "actions",
      "action-clips",
      "character-library"
    ],
    "sourceFiles": [
      "apps/editor/examples/learning-fixtures.rs",
      "docs/ui/character-workflow.md",
      "docs/architecture/animation.md"
    ]
  },
  {
    "id": "acting",
    "kind": "tutorial",
    "chapter": "animation",
    "title": "Animate a short acting beat",
    "summary": "Stage an anticipation, thought change, gesture and settle with clear performance choices.",
    "difficulty": "Advanced",
    "minutes": 70,
    "intro": "Plan one simple intention: notice something, decide, then greet or react. The native study is 96 frames. Block broad poses and attention first, then add only secondary motion that supports the performance.",
    "prerequisites": [
      "A tested character with head, arm and expression controls.",
      "Basic pose keying and timeline review."
    ],
    "objectives": [
      "Plan a readable thought before adding detail.",
      "Coordinate silhouette, expression and timing.",
      "Use intentional holds and restrained follow-through."
    ],
    "steps": [
      {
        "title": "Choose one intention",
        "layer": "Nova character",
        "tool": "Shot planning; Layers",
        "action": "Open and save a working copy. State the character’s intention in one sentence and identify the initial attitude, thought change and response. Confirm the intended actor is active.",
        "values": "The sample range is [0,96) at 24 fps.",
        "expected": "A manageable performance brief.",
        "verify": "You can describe the beat without naming the tools.",
        "fix": "Do not combine a walk, speech, jump and camera move before the first acting idea reads.",
        "screen": "acting-start",
        "stage": "start"
      },
      {
        "title": "Block the main silhouettes",
        "layer": "Torso, Head and arm chains",
        "tool": "Animate; Pose Bones; Key pose",
        "action": "Create an initial pose, anticipation, reaction and settle. Use broad head/body relationships and complete pose anchors before fine facial motion.",
        "values": "The native study has keys at 0,12,24,48,60 and95 in [0,96); adjust intentionally rather than adding duplicate poses.",
        "expected": "A shot readable from its principal poses.",
        "verify": "Review the silhouette without watching the key labels.",
        "fix": "If the meaning depends on tiny hand movement, strengthen the attention or body attitude first.",
        "screen": "acting-start",
        "stage": "start"
      },
      {
        "title": "Show the thought change",
        "layer": "Head and expression controls",
        "tool": "Pose Bones; Switches",
        "action": "Choose a motivated head direction or expression before the main response. Coordinate eyeline with the scene’s subject instead of switching expressions at arbitrary intervals.",
        "values": "Use Step for replacement drawings and ordinary angle keys for head poses.",
        "expected": "The gesture has visible motivation.",
        "verify": "There is time to recognize the thought before the large gesture finishes.",
        "fix": "Identify conflicting expression, mouth-cue or action drivers before layering compensating keys.",
        "screen": "acting-checkpoint",
        "stage": "checkpoint"
      },
      {
        "title": "Shape gesture and hold",
        "layer": "Arms and upper body",
        "tool": "Motion Graph; optional Action Clips",
        "action": "Refine the gesture timing and give it a useful hold. If using a scoped action, place and trim its clip deliberately rather than duplicating unrelated keys into occupied channels.",
        "values": "One primary gesture; a hold is an intentional pose, not an accidental pause.",
        "expected": "A controlled motion phrase.",
        "verify": "The held pose remains useful when playback is paused.",
        "fix": "Action-clip trimming fits motion to its range; it is not merely a source-in cut at unchanged speed.",
        "screen": "acting-checkpoint",
        "stage": "checkpoint"
      },
      {
        "title": "Add a restrained settle",
        "layer": "Head, torso and hands",
        "tool": "Pose Bones; curve editing",
        "action": "After the main beat reads, add small follow-through and staggered settling. Keep a hierarchy of movement rather than applying the same oscillation to every joint.",
        "values": "Use a few small offsets and inspect the complete outgoing curves.",
        "expected": "Polish supports the original intention.",
        "verify": "The idea is still clear on a single normal-speed viewing.",
        "fix": "Remove a distracting motion layer before adding another correction.",
        "screen": "acting-finished",
        "stage": "finished"
      },
      {
        "title": "Review as an audience",
        "layer": "Whole shot",
        "tool": "Playback; Save; Delivery",
        "action": "Play the full 96-frame study without touching controls, then inspect a rendered preview. Check the first read, staging and final hold. Save a clearly named editable version.",
        "values": "Retain the [0,96) sample range unless deliberately retiming the shot.",
        "expected": "A complete short acting beat.",
        "verify": "A viewer can describe the intention without reading your plan.",
        "fix": "If the meaning depends on selection overlays or an editor caption, clarify the performance.",
        "screen": "acting-finished",
        "stage": "finished"
      }
    ],
    "sections": [
      {
        "title": "Holds are designed",
        "paragraphs": [
          "A hold may contain small motion, but its pose and intention need to remain clear. An unintended flat curve segment is not automatically an effective acting choice."
        ]
      },
      {
        "title": "Controls do not direct the scene",
        "paragraphs": [
          "Actions, switches and correctives supply specific motion. The animator still chooses when it happens, how strongly it plays and what the character is attending to."
        ]
      }
    ],
    "pitfalls": [
      {
        "problem": "The gesture feels unmotivated.",
        "solution": "Put a clear attention or expression change before it."
      },
      {
        "problem": "Polish makes the performance busy.",
        "solution": "Compare against the blocking and remove motion that competes with the main beat."
      }
    ],
    "exercises": [
      "Make the same greeting read as confident and hesitant through timing and attitude.",
      "Remove half the polish keys and judge whether the thought becomes clearer."
    ],
    "demo": {
      "type": "native-stages",
      "start": "acting-start",
      "checkpoint": "acting-checkpoint",
      "finished": "acting-finished",
      "caption": "Compare the real starter, checkpoint and completed native project states."
    },
    "related": [
      "facial-expressions",
      "actions",
      "action-editor",
      "curves",
      "conversation"
    ],
    "sourceFiles": [
      "docs/ui/character-workflow.md",
      "docs/architecture/animation.md"
    ]
  },
  {
    "id": "conversation",
    "kind": "tutorial",
    "chapter": "scene",
    "title": "Stage a two-character conversation",
    "summary": "Stage independent actors and cue targets with a synthetic timing study, then develop the exchange using your own voice.",
    "difficulty": "Advanced",
    "minutes": 90,
    "intro": "Stage two independent actors so speaking and listening remain readable. The supplied 48-frame native exercise uses a synthetic timing-guide tone and hand-authored mouth cues, not recorded dialogue or recognizer output. Use it to inspect ownership and timing; replace the guide with your own permitted voice clips for a real conversation.",
    "prerequisites": [
      "Complete Talking character and Reusable rig.",
      "Two independent registered actors.",
      "Your own permitted voice clips for actual spoken dialogue; the bundled tone is only an exercise guide."
    ],
    "objectives": [
      "Stage actors without shared skeleton identities.",
      "Keep each mouth target local to its speaker.",
      "Coordinate reactions and inspect the actual delivered sound."
    ],
    "steps": [
      {
        "title": "Place independent actors",
        "layer": "Nova; Nori or the second Nova copy",
        "tool": "Characters; Move Layer",
        "action": "Open the starter and inspect its two actors before importing duplicates. If building separately, import complete registered rigs and place their containers. Test one actor while watching the other.",
        "values": "The sample range is [0,48) at 24 fps.",
        "expected": "Two distinct performance targets.",
        "verify": "Moving or posing one actor leaves the other skeleton unchanged.",
        "fix": "Duplicating only artwork does not create an independent complete rig.",
        "screen": "conversation-start",
        "stage": "start"
      },
      {
        "title": "Establish attention and source sound",
        "layer": "Both actors; timing-guide audio",
        "tool": "Pose Bones; Audio / Recording",
        "action": "Listen to the supplied guide and label it as a timing tone. Block who is attending to whom. For a real dialogue pass, preview and import your own voice clips, then intentionally remove or mute obsolete guide audio.",
        "values": "Keep a clear two-second staging exercise or deliberately extend the range for longer voice.",
        "expected": "Honest source context and a readable actor relationship.",
        "verify": "Both faces are visible and the speaker has gesture space.",
        "fix": "Do not describe hand-authored tone cues as recognized speech; rebuild their timings for a new voice source.",
        "screen": "conversation-start",
        "stage": "start"
      },
      {
        "title": "Map speaking turns",
        "layer": "Dialogue clips; each actor’s Mouth switch",
        "tool": "Audio / Recording; Lip sync",
        "action": "Choose each clip’s correct mouth target and author/review its cues independently. The tone exercise can use explicit manual Rest/Open/Wide choices. Real voice can use manual timing or optional Rhubarb with mapping and review.",
        "values": "Different mouth switches may act simultaneously; overlapping cues on one switch are rejected.",
        "expected": "Each sound interval drives the intended speaker.",
        "verify": "Inspect each target while seeking through the guide or actual line.",
        "fix": "Mute retains visual cues. Edit the cue plan when a still mouth, rather than silent sound, is intended.",
        "screen": "conversation-checkpoint",
        "stage": "checkpoint"
      },
      {
        "title": "Animate the listener",
        "layer": "Listener Head, Torso and expression",
        "tool": "Pose Bones; Switches; optional Action Clips",
        "action": "Add a small attention change, blink or body reaction during the other actor’s turn. Do not make both actors perform large gestures at every audible event.",
        "values": "Use a small number of readable reactions and meaningful rests.",
        "expected": "The listener appears engaged without competing.",
        "verify": "Without sound, the exchange of attention is still clear.",
        "fix": "Reduce a reaction that steals focus from the current speaker.",
        "screen": "conversation-checkpoint",
        "stage": "checkpoint"
      },
      {
        "title": "Refine the handoff",
        "layer": "Both actors and clip timing",
        "tool": "Channels; Motion Graph; cue review",
        "action": "Review gaps/overlaps, eyelines and reactions. For real voice, listen to the actual lines; do not keep synthetic guide timings merely because the sample was valid. Inspect switch defaults outside active cues.",
        "values": "Recheck boundaries after clip start or source-trim changes.",
        "expected": "A coherent exchange rather than unrelated solos.",
        "verify": "A mouth returns appropriately during silence and each reply feels motivated.",
        "fix": "Ordinary switch keys resume outside cues; inspect both sources when a rest looks wrong.",
        "screen": "conversation-finished",
        "stage": "finished"
      },
      {
        "title": "Save and describe the delivery accurately",
        "layer": "Conversation project",
        "tool": "Save/reopen; Delivery",
        "action": "Save and reopen, then export and listen to the actual preview. Label a tone-only render as a timing study. A voice version should contain the intended speakers and reviewed mouth performance.",
        "values": "Final sample [0,48); extend deliberately for replacement lines if required.",
        "expected": "A checked two-character audio/cue scene.",
        "verify": "The exported sound and visible target behavior match the approved version.",
        "fix": "A valid encode is not speech-recognition evidence or a listening approval.",
        "screen": "conversation-finished",
        "stage": "finished"
      }
    ],
    "sections": [
      {
        "title": "What the downloadable sound proves",
        "paragraphs": [
          "The generated tone and manual cues make the exercise reproducible. They demonstrate native audio/cue storage and target separation; they do not demonstrate words, phonetic accuracy or a finished dialogue performance."
        ]
      },
      {
        "title": "Listening is acting",
        "paragraphs": [
          "A listener’s eyeline, hold and reaction motivate the reply. Choose one clear supporting beat instead of constant idle motion on both actors."
        ]
      }
    ],
    "pitfalls": [
      {
        "problem": "The wrong mouth moves.",
        "solution": "Inspect clip-to-switch targets and whether complete imported rigs received independent identities."
      },
      {
        "problem": "An action affects both actors.",
        "solution": "Check action ownership and rig independence rather than adding opposite compensating keys."
      }
    ],
    "exercises": [
      "Replace the timing guide with two permitted voice lines and retime both mouth passes.",
      "Stage one listener avoiding eye contact while keeping the speaker readable."
    ],
    "demo": {
      "type": "native-stages",
      "start": "conversation-start",
      "checkpoint": "conversation-checkpoint",
      "finished": "conversation-finished",
      "caption": "Compare the real starter, checkpoint and completed native project states."
    },
    "related": [
      "talking-character",
      "character-library",
      "action-clips",
      "camera-scene"
    ],
    "sourceFiles": [
      "docs/ui/character-workflow.md",
      "docs/ui/media-expansion.md",
      "docs/architecture/production-media.md"
    ]
  },
  {
    "id": "camera-scene",
    "kind": "tutorial",
    "chapter": "scene",
    "title": "Build a complete camera scene",
    "summary": "Place foreground, character and background planes, then add camera motion and restrained3D depth.",
    "difficulty": "Advanced",
    "minutes": 70,
    "intro": "Combine root-level artwork planes, independent character staging and an authored camera in a 48-frame scene. Current X/Y plane rotation and bounded solid geometry are available, but they do not reconstruct unseen character artwork or provide a nested 3D bone modeler.",
    "prerequisites": [
      "Understand layer groups, the timeline and explicit keying.",
      "Use the supplied root-plane starter or keep character, background and foreground under separate root groups."
    ],
    "objectives": [
      "Set depth and camera framing deliberately.",
      "Compare flat artwork editing with actual whole-plane tilt.",
      "Review clipping, focus and final camera output."
    ],
    "steps": [
      {
        "title": "Inspect the scene hierarchy",
        "layer": "Character; background; foreground root planes",
        "tool": "Setup; Layers; Camera / 3D",
        "action": "Open the starter and identify the scene’s separate root groups. Keep the character artwork/rig together on its intended plane and save a copy before adding scene transforms.",
        "values": "Sample range [0,48) at 24 fps.",
        "expected": "A clear root-plane organization.",
        "verify": "Selecting a child can identify its enclosing root plane.",
        "fix": "Do not move configured root planes beneath another group without resolving their existing depth/3D settings.",
        "screen": "camera-scene-start",
        "stage": "start"
      },
      {
        "title": "Configure depth and camera",
        "layer": "Selected root planes",
        "tool": "Window → Camera / 3D → Camera / depth",
        "action": "Enable the project camera if needed, choose the intended plane and add depth controls. Compare positive/farther and negative/nearer depth with a neutral zero-depth character.",
        "values": "Suggested backdrop +400, character 0, foreground −100 scene units; inspect actual near limits.",
        "expected": "An explainable depth arrangement.",
        "verify": "The character remains framed and foreground/background relationships are intentional.",
        "fix": "A root-level mask across independent planes is ambiguous; keep masks/blending local to the intended plane group.",
        "screen": "camera-scene-start",
        "stage": "start"
      },
      {
        "title": "Animate restrained framing",
        "layer": "Camera",
        "tool": "Animate; Pan Camera; numeric controls",
        "action": "Key the initial camera state, then add a small pan or zoom later in the shot. Compare Camera with World edit view while retaining the authored camera for output.",
        "values": "Suggested keys at 0 and 47 for the 48-frame study; small pan before complex motion.",
        "expected": "A controlled scene move.",
        "verify": "Camera keys appear when using actual camera controls.",
        "fix": "Right-drag or workspace pan moves the editing view, not the authored camera.",
        "screen": "camera-scene-checkpoint",
        "stage": "checkpoint"
      },
      {
        "title": "Try actual whole-plane tilt",
        "layer": "Selected root plane",
        "tool": "Camera / 3D → 3D scene → Transform",
        "action": "Enable the 3D scene if needed, add X/Y rotation controls to the selected artwork plane and make a restrained tilt. The existing drawing remains flat artwork seen in perspective.",
        "values": "Suggested Y rotation 10–20° initially; Setup defaults and Animate keys are distinct.",
        "expected": "Actual perspective of the existing plane.",
        "verify": "The selected plane tilts without pretending to generate a hidden facial drawing.",
        "fix": "Use authored alternate views for unseen anatomy; plane tilt is not nested 3D skeletal modeling.",
        "screen": "camera-scene-checkpoint",
        "stage": "checkpoint"
      },
      {
        "title": "Review sorting, clipping and focus",
        "layer": "Camera and visible planes",
        "tool": "Camera / 3D → Focus / clip",
        "action": "Keep depth sorting enabled and review the near/far interval. Optional Depth of field can use a focused surface and a small Aperture blur; compare against a sharp zero-blur baseline.",
        "values": "Focus uses scene distance; zero aperture blur is sharp.",
        "expected": "Readable depth cues without accidental clipping.",
        "verify": "Important faces remain visible at early, middle and late frames.",
        "fix": "Reduce blur if occlusion/transparent edges distract; the effect is a bounded approximation, not physical lens bokeh.",
        "screen": "camera-scene-finished",
        "stage": "finished"
      },
      {
        "title": "Deliver the authored scene",
        "layer": "Whole scene",
        "tool": "Save/reopen; Window → Delivery",
        "action": "Review the 48-frame shot in Camera view, save and reopen, then render to a new output folder. Inspect the actual result at its intended size.",
        "values": "In 0 / exclusive Out 48; use even dimensions for MP4.",
        "expected": "An editable camera scene with a checked delivery.",
        "verify": "The render matches the intended camera and contains no editor selection or rig guides.",
        "fix": "Read and fix evaluation/near-limit diagnostics instead of hiding an invalid scene behind an editing view.",
        "screen": "camera-scene-finished",
        "stage": "finished"
      }
    ],
    "sections": [
      {
        "title": "World editing versus camera output",
        "paragraphs": [
          "World keeps 2D artwork flat for drawing/rigging and shows geometry orthographically. Camera view shows authored perspective, clipping and focus. Animate exports still use the project camera while you edit in World."
        ]
      },
      {
        "title": "Geometry is available within defined boundaries",
        "paragraphs": [
          "Add cube and reviewed geometry-only OBJ import are current features. Solid material and flat-normal rendering are distinct from UV painting, PBR materials, editable 3D topology and full 3D skeletal skinning, which are not supplied by this exercise."
        ]
      }
    ],
    "pitfalls": [
      {
        "problem": "The view moved but camera keys did not appear.",
        "solution": "Use Pan Camera or camera fields in Animate, not the workspace navigation tool."
      },
      {
        "problem": "A depth or tilt edit is rejected.",
        "solution": "Read the root-plane or near-limit diagnostic and keep the selected content within supported bounds."
      }
    ],
    "exercises": [
      "Compare a camera pan with and without neutral-size compensation.",
      "Add one cube behind the character, inspect visible-surface selection, then undo it."
    ],
    "demo": {
      "type": "native-stages",
      "start": "camera-scene-start",
      "checkpoint": "camera-scene-checkpoint",
      "finished": "camera-scene-finished",
      "caption": "Compare the real starter, checkpoint and completed native project states."
    },
    "related": [
      "camera",
      "multiplane",
      "head-turn",
      "conversation"
    ],
    "sourceFiles": [
      "docs/ui/spatial-scenes.md",
      "docs/architecture/spatial-scenes.md",
      "docs/ui/persistent-workspace.md"
    ]
  }
];
