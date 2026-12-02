export default [
  {
    "id": "timeline",
    "kind": "reference",
    "chapter": "animation",
    "title": "Timeline modes and playback",
    "summary": "Read channels, navigate time and choose the correct animation editor.",
    "difficulty": "Beginner",
    "minutes": 8,
    "intro": [
      "Window → Timeline opens the persistent bottom panel. Its modes are Channels, Motion Graph, Exposures and Action Clips. They show different authored data; changing modes does not convert one animation type into another.",
      "Playback samples the shot. It does not create keys or bake procedural motion."
    ],
    "options": [
      {
        "name": "Mode",
        "default": "Channels",
        "range": "Channels / Motion Graph / Exposures / Action Clips",
        "effect": "Selects typed keys, numeric curves, held drawing cells or reusable action clips.",
        "source": "apps/editor/src/ui/timeline_ui.rs"
      },
      {
        "name": "Frame",
        "default": "Shot In",
        "range": "Integer shot frame",
        "effect": "Seeks exactly; the number is a frame index rather than elapsed seconds.",
        "source": "apps/editor/src/ui/timeline_ui.rs"
      },
      {
        "name": "Auto-key",
        "default": "On",
        "range": "On / Off",
        "effect": "Allows supported edits to create keys. Selection and seeking never create keys.",
        "source": "apps/editor/src/ui/timeline_ui.rs"
      },
      {
        "name": "Loop",
        "default": "On",
        "range": "On / Off",
        "effect": "Wraps playback inside In…Out−1 without duplicating animation.",
        "source": "apps/editor/src/ui/timeline_ui.rs"
      },
      {
        "name": "Options",
        "default": "Collapsed",
        "range": "Open / closed",
        "effect": "Reveals search, filters, interpolation, key operations, snapping and view fitting.",
        "source": "apps/editor/src/ui/timeline_ui.rs"
      },
      {
        "name": "All channels / Selected object",
        "default": "All channels",
        "range": "Object scope",
        "effect": "Selected groups include animated descendants; associated controllers follow selection.",
        "source": "apps/editor/src/ui/timeline_ui.rs"
      },
      {
        "name": "Search",
        "default": "Empty",
        "range": "Names and channel labels",
        "effect": "Matches object, channel and controller names. Excluded tracks leave key selection.",
        "source": "apps/editor/src/ui/timeline_ui.rs"
      },
      {
        "name": "Timeline height",
        "default": "Channels about 220 px",
        "range": "Resizable",
        "effect": "Motion Graph starts taller; panel borders, collapse and float controls are view-only.",
        "source": "apps/editor/src/ui/timeline_ui.rs"
      }
    ],
    "interactions": [
      "Choose the relevant layer, bone or channel first; inherited locks still protect authored changes.",
      "Use Undo for completed edits and Escape for an active preview."
    ],
    "steps": [
      {
        "title": "Set the context",
        "body": "Choose Setup or Animate and read Auto-key before posing. Space tap starts/stops playback; a Space pan gesture does not start playback on release."
      },
      {
        "title": "Find motion",
        "body": "Choose Channels, expand object/bone/controller groups and select a property. Use the plus control to key its sampled value explicitly."
      },
      {
        "title": "Navigate",
        "body": "Left/Right steps one frame; Shift changes the step to ten. Use ruler seeking or an exact Frame value, then review the shot."
      }
    ],
    "sections": [
      {
        "title": "Groups and collapsed summaries",
        "paragraphs": [
          "Channel grouping follows artwork hierarchy, bones, camera and named controllers. Collapsing retains selection and summarizes key markers; selecting a summary selects that group’s keys at that frame. Hover labels expose full ownership when short names are ambiguous.",
          "Fit shot, Fit keys and Fit selection change the visible time range rather than trimming the shot. Off-shot keys remain authored. Search/collapse/time zoom and panel layout are editor state, separate from project data."
        ]
      },
      {
        "title": "Playback and exports",
        "paragraphs": [
          "A default 0…120 range at 24 fps contains 120 frames and lasts five seconds. Slow display can skip preview frames to follow the clock; export still renders each requested integer frame. Sound preview and offline audio timing are separate from physical device synchronization."
        ]
      }
    ],
    "pitfalls": [
      {
        "problem": "The row I expected is missing.",
        "solution": "Clear search and choose All channels. Expand its owner group or insert the property’s first key."
      },
      {
        "problem": "The graph shows the wrong kind of data.",
        "solution": "Use Channels for typed keys, Exposures for drawing holds and Action Clips for reusable action ranges."
      }
    ],
    "demo": "timeline",
    "exampleProject": "ux4-timeline.riglab",
    "limits": [
      "Action Clips is not a general layer-time sequencer.",
      "Physical playback/input/AV latency and complete keyboard-accessibility acceptance remain separate."
    ],
    "related": [
      "key-selection-retiming",
      "curves",
      "exposure-sheet",
      "action-clips",
      "project-settings"
    ],
    "sourceFiles": [
      "apps/editor/src/ui/timeline_ui.rs",
      "apps/editor/src/ui/desktop.rs",
      "docs/ui/persistent-workspace.md",
      "docs/ui/timeline.md"
    ],
    "screen": "timeline"
  },
  {
    "id": "key-selection-retiming",
    "kind": "reference",
    "chapter": "animation",
    "title": "Select, move and duplicate keys",
    "summary": "Use grouped key selection and atomic timing previews without overwriting neighboring motion.",
    "difficulty": "Intermediate",
    "minutes": 8,
    "intro": [
      "Channels mode edits ordinary typed keyframes. Key selection is distinct from the Layers panel’s layer selection. The timeline must have focus for its keyboard actions."
    ],
    "options": [
      {
        "name": "Snap",
        "default": "1 frame",
        "range": "1–120 frame delta",
        "effect": "Quantizes movement distance; off-grid keys do not jump when picked up.",
        "source": "apps/editor/src/ui/timeline_ui.rs"
      },
      {
        "name": "Selection",
        "default": "None",
        "range": "Single / add / toggle / rectangle",
        "effect": "Click selects; Shift/Cmd toggles keys. Empty-space dragging creates a marquee, with Shift add or Cmd toggle.",
        "source": "apps/editor/src/ui/timeline_ui.rs"
      },
      {
        "name": "Offset",
        "default": "0 frames",
        "range": "Signed valid frame delta",
        "effect": "Key actions moves or duplicates the complete selection precisely.",
        "source": "apps/editor/src/ui/timeline_ui.rs"
      },
      {
        "name": "Interpolation",
        "default": "Smooth for new numeric keys",
        "range": "Step / Linear / Smooth / Bézier / Mixed",
        "effect": "Changes selected outgoing segments. A selection containing discrete tracks permits Step only.",
        "source": "apps/editor/src/ui/timeline_ui.rs"
      },
      {
        "name": "Time view",
        "default": "Shot range initially",
        "range": "Fit shot / keys / selection; Zoom; Earlier/Later",
        "effect": "Affects visibility, not authored frame positions.",
        "source": "apps/editor/src/ui/timeline_ui.rs"
      },
      {
        "name": "Delete keys",
        "default": "Explicit action",
        "range": "Selected keys",
        "effect": "Removes keys; an emptied track returns to its Setup/base value.",
        "source": "apps/editor/src/ui/timeline_ui.rs"
      }
    ],
    "interactions": [
      "Choose the relevant layer, bone or channel first; inherited locks still protect authored changes.",
      "Use Undo for completed edits and Escape for an active preview."
    ],
    "steps": [
      {
        "title": "Select deliberately",
        "body": "Click a diamond, Shift/Cmd toggle others, or box-select across rows. Collapsed-group summary markers select all keys at that frame in the group."
      },
      {
        "title": "Preview timing",
        "body": "Drag selected keys together. Hold Option/Alt when the drag begins to duplicate; changing the modifier later does not change that intent."
      },
      {
        "title": "Commit or cancel",
        "body": "Release commits one undo entry. Escape or returning to the starting frame creates no edit. Use numeric Offset for exact retiming."
      }
    ],
    "sections": [
      {
        "title": "Collisions are protected",
        "paragraphs": [
          "Occupied destinations, negative/out-of-range frames and locked targets reject the complete command. No other track is left half-moved. Duplication selects newly allocated key identities, while Undo/Redo retains those identities.",
          "Keys outside the visible time range can remain selected; the count reports them. Zooming does not silently drop a selection. Filtering by object/search does remove excluded tracks, so review the count before a multi-channel move."
        ]
      },
      {
        "title": "Keyboard ownership",
        "paragraphs": [
          "With timeline focus, Cmd+A selects displayed keys, including collapsed summaries. Delete/Backspace removes keys even in Setup and does not delete artwork. Alt+Left/Right nudges by Snap; Shift multiplies that step by ten. Text fields retain normal typing."
        ]
      }
    ],
    "pitfalls": [
      {
        "problem": "Nothing happens when I press Delete.",
        "solution": "Click the key area to focus it and confirm the selected-key count."
      },
      {
        "problem": "A duplicate is rejected.",
        "solution": "Move to unused destination frames, reduce the offset or exclude the colliding key."
      }
    ],
    "demo": "timeline",
    "exampleProject": "ux4-timeline.riglab",
    "limits": [
      "Supported key locations are integer frames in [0, 1,000,000).",
      "There is no silent collision replacement; delete or move the conflicting destination explicitly."
    ],
    "related": [
      "timeline",
      "curves",
      "interpolation",
      "first-animation"
    ],
    "sourceFiles": [
      "apps/editor/src/ui/timeline_ui.rs",
      "apps/editor/src/timeline.rs",
      "docs/ui/timeline.md"
    ],
    "screen": "timeline"
  },
  {
    "id": "curves",
    "kind": "reference",
    "chapter": "animation",
    "title": "Motion Graph: edit values and time",
    "summary": "Edit one key’s actual channel value and time while keeping segment easing separate.",
    "difficulty": "Intermediate",
    "minutes": 8,
    "intro": [
      "Open Timeline → Motion Graph. The channel browser remains visible, so you can choose a numeric property without returning to Channels. Value curves show authored channel samples, not necessarily the final result after action mixing, IK or correctives."
    ],
    "options": [
      {
        "name": "Graph mode",
        "default": "Value curve",
        "range": "Value curve / Segment easing",
        "effect": "Separates actual key values from normalized interpolation handles.",
        "source": "apps/editor/src/ui/graph_ui.rs"
      },
      {
        "name": "Component",
        "default": "Value or first component",
        "range": "Value / X / Y / R / G / B / A",
        "effect": "Chooses which component is displayed and edited; other vector/color components are preserved.",
        "source": "apps/editor/src/ui/graph_ui.rs"
      },
      {
        "name": "Key frame",
        "default": "Selected key frame",
        "range": "Existing valid integer frame",
        "effect": "Changes the selected key’s location; destination collisions reject the edit.",
        "source": "apps/editor/src/ui/graph_ui.rs"
      },
      {
        "name": "Key value",
        "default": "Authored component",
        "range": "Channel-specific bounds",
        "effect": "Angles display degrees, positions pixels, scale/zoom multipliers and normalized channels 0–1.",
        "source": "apps/editor/src/ui/graph_ui.rs"
      },
      {
        "name": "Segment",
        "default": "Selected/nearby outgoing segment",
        "range": "Previous / next / picker",
        "effect": "Identifies which interval owns easing.",
        "source": "apps/editor/src/ui/graph_ui.rs"
      },
      {
        "name": "Search/scope",
        "default": "Shared timeline state",
        "range": "All / selected; text search",
        "effect": "Finds object, bone and controller channels.",
        "source": "apps/editor/src/ui/graph_ui.rs"
      }
    ],
    "interactions": [
      "Choose the relevant layer, bone or channel first; inherited locks still protect authored changes.",
      "Use Undo for completed edits and Escape for an active preview."
    ],
    "steps": [
      {
        "title": "Choose a channel",
        "body": "Select a numeric row in the graph-side browser. A single numeric key can be edited in Value curve."
      },
      {
        "title": "Edit a key",
        "body": "Select a plotted key and drag it to change time/component. Shift constrains the dominant axis. Exact numeric fields provide precision."
      },
      {
        "title": "Inspect the result",
        "body": "Release commits once. Escape cancels the preview. Scrub the actual scene to check downstream drivers and constraints."
      }
    ],
    "sections": [
      {
        "title": "Values versus solved motion",
        "paragraphs": [
          "The graph displays the channel’s stored sampling before character drivers. An IK target, spring, action clip or angle-driven corrective can change the final artwork without changing the underlying curve. Compare the graph with the stage rather than assuming a plotted angle equals the solved bone angle.",
          "Existing-key edits are explicit and do not depend on Auto-key. Other components, interpolation and key identity survive a value drag. Locks and invalid evaluated constraints still reject changes."
        ]
      },
      {
        "title": "How to shape a segment",
        "paragraphs": [
          "Use Segment easing for speed profiles between two keys. It requires a following key and shares normalized easing across components. The value editor does not expose independent per-component spatial tangents. Fit keys includes keys outside a trimmed shot; fitting never deletes or retimes them."
        ]
      }
    ],
    "pitfalls": [
      {
        "problem": "No curve appears.",
        "solution": "Choose a numeric channel; switch/visibility choices explain their Step behavior instead."
      },
      {
        "problem": "A bone does not follow the plotted angle.",
        "solution": "Check its IK/action/spring drivers and limits; the graph is the authored channel, not the final solved pose."
      }
    ],
    "demo": "motion-curves",
    "exampleProject": "ux4-timeline.riglab",
    "limits": [
      "No independent per-component value tangent system or arbitrary spatial path editor is provided by this graph."
    ],
    "related": [
      "interpolation",
      "key-selection-retiming",
      "actions",
      "constraints-fk-ik"
    ],
    "sourceFiles": [
      "apps/editor/src/ui/graph_ui.rs",
      "apps/editor/src/ui/timeline_ui.rs",
      "docs/ui/timeline.md"
    ],
    "screen": "curves"
  },
  {
    "id": "interpolation",
    "kind": "reference",
    "chapter": "animation",
    "title": "Interpolation, easing and full turns",
    "summary": "Control how one key leads to the next, including overshoot and unwrapped rotation.",
    "difficulty": "Intermediate",
    "minutes": 8,
    "intro": [
      "Each key owns its outgoing interpolation. The next key still supplies the ending value. Interpolation therefore changes the in-between pace, not the endpoints or a layer’s spatial path by itself."
    ],
    "options": [
      {
        "name": "New numeric key interpolation",
        "default": "Smooth",
        "range": "Step / Linear / Smooth / Bézier",
        "effect": "Step holds, Linear changes at constant normalized speed, Smooth eases in/out and Bézier adds handles.",
        "source": "apps/editor/src/ui/graph_ui.rs"
      },
      {
        "name": "Discrete channels",
        "default": "Step",
        "range": "Step only",
        "effect": "Visibility, switches and alternate-rig choices cannot blend continuously.",
        "source": "apps/editor/src/ui/graph_ui.rs"
      },
      {
        "name": "Out time",
        "default": "Depends on selected easing",
        "range": "0 to In time",
        "effect": "Horizontal normalized coordinate of the first Bézier handle.",
        "source": "apps/editor/src/ui/graph_ui.rs"
      },
      {
        "name": "In time",
        "default": "Depends on selected easing",
        "range": "Out time to 1",
        "effect": "Incoming normalized time coordinate; ordered handles prevent time reversal.",
        "source": "apps/editor/src/ui/graph_ui.rs"
      },
      {
        "name": "Handle values",
        "default": "Default ease shape",
        "range": "−4 to 5",
        "effect": "Allows anticipation/overshoot outside endpoint values; bounded channels still clamp.",
        "source": "apps/editor/src/ui/graph_ui.rs"
      },
      {
        "name": "Rotation path",
        "default": "Unwrapped",
        "range": "Unwrapped / Shortest where exposed",
        "effect": "Unwrapped preserves full revolutions; Shortest interpolates the nearest angular route.",
        "source": "apps/editor/src/ui/graph_ui.rs"
      }
    ],
    "interactions": [
      "Choose the relevant layer, bone or channel first; inherited locks still protect authored changes.",
      "Use Undo for completed edits and Escape for an active preview."
    ],
    "steps": [
      {
        "title": "Compare basic modes",
        "body": "Select numeric keys, choose Linear or Smooth and play the same interval. Use Step for a drawing/switch change."
      },
      {
        "title": "Adjust normalized easing",
        "body": "Choose Segment easing, then drag handles or type Out/In values. Review both this interval and its neighbors."
      },
      {
        "title": "Preserve a revolution",
        "body": "For a deliberate 360° turn, use an unwrapped rotation channel and inspect exact degree values rather than merely matching endpoint orientation."
      }
    ],
    "sections": [
      {
        "title": "Shared easing and clamping",
        "paragraphs": [
          "A vector’s components share normalized easing, so changing its easing affects X and Y together. Overshoot is meaningful for position or rotation, but opacity, scale, camera zoom and effect parameters have valid ranges. Their sampling clamps to those ranges. A constrained camera or deformation can still fail at an intermediate sample even when both endpoints are valid."
        ]
      },
      {
        "title": "Undo and selection",
        "paragraphs": [
          "Handle drags preview first and create one interpolation edit on release; Escape restores the initial shape. Numeric edits use normal field transactions. A mixed selection reports Mixed; separate numeric keys from discrete choices before applying a non-Step interpolation."
        ]
      }
    ],
    "pitfalls": [
      {
        "problem": "The curve will not overshoot opacity.",
        "solution": "Opacity remains within its valid range. Use another channel or additional keys for the intended visual change."
      },
      {
        "problem": "A full turn takes a short path.",
        "solution": "Choose Unwrapped and verify that the endpoint carries the intended revolution count."
      }
    ],
    "demo": "interpolation",
    "exampleProject": "ux4-timeline.riglab",
    "limits": [
      "Normalized easing is shared by a channel’s components, not separate spatial Bézier tangents."
    ],
    "related": [
      "curves",
      "key-selection-retiming",
      "spatial-rotation",
      "layer-transforms"
    ],
    "sourceFiles": [
      "apps/editor/src/ui/graph_ui.rs",
      "crates/scene-core/src/animation.rs",
      "docs/ui/timeline.md"
    ],
    "screen": "curves"
  },
  {
    "id": "actions",
    "kind": "reference",
    "chapter": "character rigs",
    "title": "Capture reusable actions",
    "summary": "Turn selected shot tracks into reusable motion without removing the source keys.",
    "difficulty": "Intermediate",
    "minutes": 8,
    "intro": [
      "Open Window → Actions and choose Actions in the view selector. Select a reusable action to edit its keys or place a clip at the playhead. Use Capture… to turn shot motion into an action."
    ],
    "options": [
      {
        "name": "Action name",
        "default": "Selected action name or proposed label",
        "range": "Nonempty name",
        "effect": "Labels the reusable motion. Use More → Rename action for the selected action.",
        "source": "apps/editor/src/ui/controls_ui.rs"
      },
      {
        "name": "Capture all shot tracks",
        "default": "Choose explicitly in Capture…",
        "range": "Capture selected tracks / Capture all shot tracks",
        "effect": "Capture selected tracks uses tracks containing selected keys, falling back to the active track. Capture all includes all eligible shot tracks.",
        "source": "apps/editor/src/ui/controls_ui.rs"
      },
      {
        "name": "Capture action",
        "default": "Explicit action",
        "range": "Eligible tracks across the shot",
        "effect": "Samples chosen tracks into a reusable action while preserving original shot keys.",
        "source": "apps/editor/src/ui/controls_ui.rs"
      },
      {
        "name": "Owner",
        "default": "Captured scope or selected character/set",
        "range": "Unscoped / bone-set branch",
        "effect": "Scoped actions accept only channels owned by their set.",
        "source": "apps/editor/src/ui/controls_ui.rs"
      },
      {
        "name": "Edit keys",
        "default": "Explicit action",
        "range": "Selected action",
        "effect": "Opens an isolated local-frame action draft.",
        "source": "apps/editor/src/ui/controls_ui.rs"
      },
      {
        "name": "Place at the current frame",
        "default": "Current playhead",
        "range": "Valid shot frame",
        "effect": "Places a clip referencing the selected action at the playhead and opens Action Clips with the new clip selected.",
        "source": "apps/editor/src/ui/controls_ui.rs"
      }
    ],
    "interactions": [
      "Choose the relevant layer, bone or channel first; inherited locks still protect authored changes.",
      "Use Undo for completed edits and Escape for an active preview."
    ],
    "steps": [
      {
        "title": "Choose the motion",
        "body": "For new character motion, choose New action. Use New options… for a custom name or a different bone set. For existing shot motion, select its keys and open Capture…."
      },
      {
        "title": "Name and edit one action",
        "body": "Select the reusable action. Double-click it or choose Edit keys to open a local draft. Rename it from More."
      },
      {
        "title": "Place the action",
        "body": "Set the playhead and choose Place at the displayed frame. Use Placed clips to adjust the new clip."
      }
    ],
    "sections": [
      {
        "title": "Capture is non-destructive",
        "paragraphs": [
          "Source shot keys remain editable after capture. An action is separate authored data with its own tracks and frame-zero reference used for additive mixing. Editing a placed clip changes timing/mixing; editing the action changes every clip that references it.",
          "Capturing everything can unintentionally include camera, color or unrelated character tracks. Prefer a focused selection when building a walk, blink or gesture. Action-weight tracks are not captured as recursively placed action control."
        ]
      },
      {
        "title": "Which action workflow to choose",
        "paragraphs": [
          "Create a scoped empty action for clean character-specific motion and use the local editor to author it. Retargeting can transfer reviewed bone-angle motion to another set, but it does not automatically transfer meshes, point tracks or foot-contact solutions. Save after applying local drafts; transient draft work is not recovery data."
        ]
      }
    ],
    "pitfalls": [
      {
        "problem": "Capture reports no useful tracks.",
        "solution": "Select keys or activate a channel before using Capture selected tracks. Use Capture all shot tracks for a whole-shot action."
      },
      {
        "problem": "My placed action changes an unrelated property.",
        "solution": "Edit the action or recapture a narrower track set."
      }
    ],
    "demo": "timeline",
    "exampleProject": "c1-character-studio.riglab",
    "limits": [
      "Scoped actions cannot edit rest structure; captured legacy actions retain their original scope."
    ],
    "related": [
      "action-editor",
      "action-clips",
      "retargeting",
      "timeline"
    ],
    "sourceFiles": [
      "apps/editor/src/ui/controls_ui.rs",
      "apps/editor/src/ui/character_ui.rs",
      "docs/ui/character-workflow.md"
    ],
    "screen": "actions"
  },
  {
    "id": "action-editor",
    "kind": "guide",
    "chapter": "character rigs",
    "title": "Author an action in local time",
    "summary": "Use an isolated action draft with Apply/Cancel instead of editing the shot by accident.",
    "difficulty": "Intermediate",
    "minutes": 8,
    "intro": [
      "Choose New action with a focused character bone set or use New options… to pick one. Double-click an existing action or choose Edit keys to work in its local timeline. Apply changes to the reusable action when finished."
    ],
    "options": [
      {
        "name": "Character / bone set",
        "default": "Focused set when available",
        "range": "Registered set / legacy scope",
        "effect": "Chooses the channels permitted in a scoped action.",
        "source": "apps/editor/src/ui/character_ui.rs"
      },
      {
        "name": "Action name",
        "default": "Existing or new label",
        "range": "Nonempty",
        "effect": "Names the reusable result.",
        "source": "apps/editor/src/ui/character_ui.rs"
      },
      {
        "name": "Duration",
        "default": "Existing action duration",
        "range": "Positive local frame interval",
        "effect": "Keys must remain inside this range; the shot’s rate and canvas stay unchanged.",
        "source": "apps/editor/src/ui/character_ui.rs"
      },
      {
        "name": "Auto-key",
        "default": "On when a draft starts",
        "range": "On / Off",
        "effect": "Ordinary animation-key rules apply inside the draft.",
        "source": "apps/editor/src/ui/character_ui.rs"
      },
      {
        "name": "Apply action",
        "default": "Explicit commit",
        "range": "Validated draft",
        "effect": "Replaces the reusable action and frame-zero references in one shot-history entry.",
        "source": "apps/editor/src/ui/character_ui.rs"
      },
      {
        "name": "Cancel draft",
        "default": "Explicit discard",
        "range": "Current draft",
        "effect": "Restores the original document, history and allocator without applying transient work.",
        "source": "apps/editor/src/ui/character_ui.rs"
      }
    ],
    "interactions": [
      "Choose the relevant layer, bone or channel first; inherited locks still protect authored changes.",
      "Use Undo for completed edits and Escape for an active preview."
    ],
    "steps": [
      {
        "title": "Open the draft",
        "body": "Choose a set and New action or Edit keys on an existing action. Confirm ACTION/local frames before posing."
      },
      {
        "title": "Animate locally",
        "body": "Create pose/property keys with the canvas, fields and Motion Graph. Rest artwork, binding and skeleton changes are guarded."
      },
      {
        "title": "Apply before saving",
        "body": "Apply action to update all placed clips, or Cancel draft to discard it. Save the authored project only after resolving the draft."
      }
    ],
    "sections": [
      {
        "title": "Scope protects the shot",
        "paragraphs": [
          "The draft proxy removes placed clips and substitutes action tracks for shot tracks. A scoped action activates its own set for preview and accepts animation operations in that scope. It is not a second independent project; structural rest edits belong to the shot after Apply/Cancel."
        ]
      },
      {
        "title": "Tabs and recovery",
        "paragraphs": [
          "Drafts follow their project tabs during the session. Switching away suspends the proxy so recovery/save never writes it as if it were the shot. Save, rig export and Close require Apply/Cancel. Recovery checkpoints preserve the authored source shot, so a restart does not recover un-applied local work. Undo while drafting affects the draft; applying creates a single source-shot operation."
        ]
      }
    ],
    "pitfalls": [
      {
        "problem": "A structural tool is unavailable.",
        "solution": "Finish or cancel the action draft before changing bones, artwork or bindings."
      },
      {
        "problem": "My draft did not survive relaunch.",
        "solution": "Only Apply makes it authored reusable motion; session drafts are not recovery data."
      }
    ],
    "demo": "timeline",
    "exampleProject": "c1-character-studio.riglab",
    "limits": [
      "Changing action duration affects all clips using it.",
      "No independent layer-time sequencer or automatic motion cleanup is implied."
    ],
    "related": [
      "actions",
      "action-clips",
      "character-library",
      "curves"
    ],
    "sourceFiles": [
      "apps/editor/src/ui/character_ui.rs",
      "crates/scene-core/src/characters.rs",
      "docs/architecture/character-workflow.md"
    ],
    "screen": "actions"
  },
  {
    "id": "action-clips",
    "kind": "reference",
    "chapter": "character rigs",
    "title": "Arrange and mix action clips",
    "summary": "Move, stretch and layer reusable motion on the shot timeline.",
    "difficulty": "Intermediate",
    "minutes": 8,
    "intro": [
      "Timeline → Action Clips displays placed actions as bars in their action rows. These ranges reference reusable actions; they are not isolated key copies or a general layer-time Sequencer.",
      "In the Actions panel choose Placed clips. Select a clip to change Enabled, Repeats or Weight. Expand Timing and mixing for Start, End, Priority and Blend."
    ],
    "options": [
      {
        "name": "Start",
        "default": "Playhead at placement",
        "range": "0 to frame limit",
        "effect": "Positions the clip on the shot.",
        "source": "apps/editor/src/ui/character_ui.rs"
      },
      {
        "name": "End (exclusive)",
        "default": "Start + action duration at placement",
        "range": "After Start",
        "effect": "Fits the source action into the clip interval.",
        "source": "apps/editor/src/ui/character_ui.rs"
      },
      {
        "name": "Repeats",
        "default": "1",
        "range": "1–100",
        "effect": "Repeats the local action within the placed range.",
        "source": "apps/editor/src/ui/character_ui.rs"
      },
      {
        "name": "Enabled",
        "default": "On",
        "range": "On / Off",
        "effect": "Bypasses the clip without deleting its range/settings.",
        "source": "apps/editor/src/ui/character_ui.rs"
      },
      {
        "name": "Weight",
        "default": "1",
        "range": "0–1",
        "effect": "Controls contribution and can have an ordinary ActionWeight track.",
        "source": "apps/editor/src/ui/character_ui.rs"
      },
      {
        "name": "Blend",
        "default": "Replace",
        "range": "Replace / Additive",
        "effect": "Replace mixes toward the sample; Additive applies differences from the stored local-frame-zero reference.",
        "source": "apps/editor/src/ui/character_ui.rs"
      },
      {
        "name": "Priority",
        "default": "One above the current highest priority (first clip 1)",
        "range": "Signed integer",
        "effect": "Higher priorities apply later when clips overlap.",
        "source": "apps/editor/src/ui/character_ui.rs"
      },
      {
        "name": "Remove clip",
        "default": "Explicit deletion",
        "range": "Selected clip",
        "effect": "Removes this placement, preserving the reusable action.",
        "source": "apps/editor/src/ui/character_ui.rs"
      }
    ],
    "interactions": [
      "Choose the relevant layer, bone or channel first; inherited locks still protect authored changes.",
      "Use Undo for completed edits and Escape for an active preview."
    ],
    "steps": [
      {
        "title": "Place",
        "body": "Choose Place at the current frame in Actions at the desired shot frame."
      },
      {
        "title": "Arrange",
        "body": "Click a bar; drag the body to move or either edge to trim. Release commits once and Escape cancels."
      },
      {
        "title": "Mix",
        "body": "Inspect weight, blend and priority. Compare overlapping motion at several frames rather than only the endpoints."
      }
    ],
    "sections": [
      {
        "title": "Trimming changes speed",
        "paragraphs": [
          "A clip maps its full local action into its placed duration and repeat count. Trimming an edge changes fitting/playback speed; it is not a source-in trim that merely hides early motion. Moving keeps the source and repeat count."
        ]
      },
      {
        "title": "Preview and references",
        "paragraphs": [
          "A drag builds a separate range candidate. Escape, seeking or navigation discards an unfinished preview. Once committed, the source action remains shared: Apply action changes all placements. Additive behavior depends on the action’s frame-zero reference; review it if a repeated gesture adds an unexpected offset. Weight is keyable in the ordinary graph, while bar editing arranges clip timing."
        ]
      }
    ],
    "pitfalls": [
      {
        "problem": "Trimming makes the motion faster.",
        "solution": "That is the current fit-to-range behavior; author a different action or duration for source timing you need."
      },
      {
        "problem": "A clip appears overridden.",
        "solution": "Inspect Enabled, Weight, priority, other overlapping actions and ordinary shot channels."
      }
    ],
    "demo": "timeline",
    "exampleProject": "c1-character-studio.riglab",
    "limits": [
      "No source-in trimming, motion-capture solver or foot-contact stabilization."
    ],
    "related": [
      "actions",
      "action-editor",
      "key-selection-retiming",
      "retargeting"
    ],
    "sourceFiles": [
      "apps/editor/src/ui/character_ui.rs",
      "apps/editor/src/ui/controls_ui.rs",
      "crates/scene-core/src/editing/advanced_edit.rs"
    ],
    "screen": "actions"
  },
  {
    "id": "character-library",
    "kind": "reference",
    "chapter": "character rigs",
    "title": "Reusable complete characters",
    "summary": "Register, duplicate, export and import a complete rig with its owned dependencies.",
    "difficulty": "Intermediate",
    "minutes": 8,
    "intro": [
      "Window → Characters manages complete rigs. This differs from Library, which saves static Setup artwork without skeleton bindings or shot motion. A registered character owns one or more independent bone sets."
    ],
    "options": [
      {
        "name": "Character name",
        "default": "Entered before registration",
        "range": "Nonempty",
        "effect": "Labels the new character container.",
        "source": "apps/editor/src/ui/character_ui.rs"
      },
      {
        "name": "Create from selected group",
        "default": "Selected Setup group",
        "range": "Valid ownership",
        "effect": "Wraps artwork and its complete used bone trees into a registered character with Main set.",
        "source": "apps/editor/src/ui/character_ui.rs"
      },
      {
        "name": "Duplicate rig",
        "default": "Explicit action",
        "range": "Selected rig",
        "effect": "Creates independent artwork, bones, controls, actions and clips, initially offset horizontally.",
        "source": "apps/editor/src/ui/character_ui.rs"
      },
      {
        "name": "Export rig…",
        "default": "Selected character",
        "range": "New .riglab file",
        "effect": "Writes a standalone character document with local owned dependencies.",
        "source": "apps/editor/src/ui/character_ui.rs"
      },
      {
        "name": "Import rig file…",
        "default": "Reviewed source file",
        "range": "Same frame rate as shot",
        "effect": "Inserts the full rig with fresh typed identities, preserving the destination project.",
        "source": "apps/editor/src/ui/character_ui.rs"
      },
      {
        "name": "Rename / Delete",
        "default": "Explicit commands",
        "range": "Owned character",
        "effect": "Changes the name or removes its complete owned structure with Undo.",
        "source": "apps/editor/src/ui/character_ui.rs"
      }
    ],
    "interactions": [
      "Choose the relevant layer, bone or channel first; inherited locks still protect authored changes.",
      "Use Undo for completed edits and Escape for an active preview."
    ],
    "steps": [
      {
        "title": "Prepare ownership",
        "body": "Place the character below one artwork group, bind only its own bones and make external masks/paths local."
      },
      {
        "title": "Register",
        "body": "In Setup select that group, enter a name and Create from selected group."
      },
      {
        "title": "Reuse",
        "body": "Duplicate or export the rig. Import into a matching-rate shot, inspect its Setup pose and move the container to place it."
      }
    ],
    "sections": [
      {
        "title": "Placement follows the character",
        "paragraphs": [
          "Move/rotate/scale the registered container to place the rig; skin matrices, bone handles, IK and pins follow the character-placement delta. Its direct children are reserved bone-set branches, so put ordinary art inside a branch. Bones cannot drive artwork in another registered character/set."
        ]
      },
      {
        "title": "What a rig file includes",
        "paragraphs": [
          "It retains owned geometry, textures/paint, cached text, bones, controls, actions, clips, relevant keys and resource provenance. Unrelated camera/depth and audio are deliberately omitted. Static ancestor placement is retained; external masks, paths, mixed external actions or animated/compositing ancestors must be localized. Validation rejects unsupported external dependencies rather than silently detaching them."
        ]
      }
    ],
    "pitfalls": [
      {
        "problem": "Registration rejects a shared skeleton.",
        "solution": "Separate cross-character bindings or register the complete intended owned structure."
      },
      {
        "problem": "Import rejects timing.",
        "solution": "Use a destination shot with the same frame rate; import does not silently stretch the rig’s timing."
      }
    ],
    "demo": "parenting",
    "exampleProject": "c1-character-studio.riglab",
    "limits": [
      "At most 32 characters and 16 sets per character.",
      "Unsupported spatial/3D dependencies cannot be captured as if they were ordinary 2D rigs; use a complete project for a full scene."
    ],
    "related": [
      "alternate-skeletons",
      "retargeting",
      "actions",
      "skeletal-basics",
      "project-files"
    ],
    "sourceFiles": [
      "apps/editor/src/ui/character_ui.rs",
      "crates/scene-core/src/characters.rs",
      "docs/ui/character-workflow.md"
    ],
    "screen": "actions"
  },
  {
    "id": "alternate-skeletons",
    "kind": "reference",
    "chapter": "character rigs",
    "title": "Independent alternate bone sets",
    "summary": "Create separate front/side designs and skeletons inside one reusable character.",
    "difficulty": "Intermediate",
    "minutes": 8,
    "intro": [
      "Characters → Copy set creates a new branch with fresh bones and controls. Unlike the older shared-bone pose/binding variants in Deformation, these sets have independent rest skeletons."
    ],
    "options": [
      {
        "name": "Active set",
        "default": "Main on registration",
        "range": "Registered set branch",
        "effect": "Setup changes the default; Animate writes a Step switch choice according to Auto-key.",
        "source": "apps/editor/src/ui/character_ui.rs"
      },
      {
        "name": "Copy set",
        "default": "Explicit action",
        "range": "Selected set",
        "effect": "Copies artwork, skeleton, bindings, controls and action tracks with independent identities.",
        "source": "apps/editor/src/ui/character_ui.rs"
      },
      {
        "name": "Set name",
        "default": "Copied/generated label",
        "range": "Nonempty",
        "effect": "Identifies the design/skeleton variant.",
        "source": "apps/editor/src/ui/character_ui.rs"
      },
      {
        "name": "Remove set",
        "default": "Explicit action",
        "range": "At least one set must remain",
        "effect": "Deletes the set’s bones, controls and action dependencies with Undo.",
        "source": "apps/editor/src/ui/character_ui.rs"
      },
      {
        "name": "Ordinary switch visibility",
        "default": "Authored visibility retained",
        "range": "Step selection",
        "effect": "Inactive branches are hidden; a selected branch still honors its own visibility/keyed state.",
        "source": "apps/editor/src/ui/character_ui.rs"
      }
    ],
    "interactions": [
      "Choose the relevant layer, bone or channel first; inherited locks still protect authored changes.",
      "Use Undo for completed edits and Escape for an active preview."
    ],
    "steps": [
      {
        "title": "Copy",
        "body": "Register a character and choose Copy set beside the starting branch."
      },
      {
        "title": "Redesign in Setup",
        "body": "Select the new set and edit its rest bones, binding and artwork without changing the source set."
      },
      {
        "title": "Switch in Animate",
        "body": "Key a deliberate facing change. Inspect both silhouettes and transition timing; set choices do not blend skeletons."
      }
    ],
    "sections": [
      {
        "title": "Ownership is explicit",
        "paragraphs": [
          "Complete parent trees cannot cross set ownership. Adding child bones extends the selected set automatically. To move bound vector artwork to another set, unbind it, move it and bind to the destination set’s bones. Removing the last bone tree requires removing its set/character instead of leaving broken ownership."
        ]
      },
      {
        "title": "Animation and visibility",
        "paragraphs": [
          "Hidden sets retain their tracks and resources. Selecting another set changes visible art and overlays; it does not erase the inactive skeleton’s animation. Use action scopes and retargeting to manage motion for the new proportions. A Step switch can pop unless the artwork registration, pose and facing change are authored to match."
        ]
      }
    ],
    "pitfalls": [
      {
        "problem": "The new branch still uses the old set’s bones.",
        "solution": "Use Characters → Copy set for independence, not an ordinary layer copy or shared-bone variant."
      },
      {
        "problem": "The chosen set is invisible.",
        "solution": "Check the branch’s authored visibility and any visibility track in addition to switch selection."
      }
    ],
    "demo": "parenting",
    "exampleProject": "c1-character-studio.riglab",
    "limits": [
      "Set transitions are discrete; there is no interpolation between skeleton definitions."
    ],
    "related": [
      "character-library",
      "retargeting",
      "switches",
      "skeletal-basics"
    ],
    "sourceFiles": [
      "apps/editor/src/ui/character_ui.rs",
      "crates/scene-core/src/characters.rs",
      "docs/architecture/character-workflow.md"
    ],
    "screen": "switches"
  },
  {
    "id": "retargeting",
    "kind": "guide",
    "chapter": "character rigs",
    "title": "Review bone-motion retargeting",
    "summary": "Map a source action to another bone set and apply an independent reviewed action.",
    "difficulty": "Advanced",
    "minutes": 12,
    "intro": [
      "Window → Characters → Retarget transfers local BoneAngle motion only. It preserves the source action and requires explicit mapping/review instead of guessing humanoid roles or solving contacts."
    ],
    "options": [
      {
        "name": "Source action",
        "default": "User selection",
        "range": "Existing reusable action",
        "effect": "Supplies angle tracks and their local duration/interpolation.",
        "source": "apps/editor/src/ui/character_ui.rs"
      },
      {
        "name": "Target set",
        "default": "User selection",
        "range": "Different registered bone set",
        "effect": "Supplies the destination rest skeleton and proportions.",
        "source": "apps/editor/src/ui/character_ui.rs"
      },
      {
        "name": "Match unique bone names",
        "default": "Explicit suggestion",
        "range": "Case/punctuation-insensitive unique names",
        "effect": "Fills unambiguous mappings; every animated source bone still needs one unique target.",
        "source": "apps/editor/src/ui/character_ui.rs"
      },
      {
        "name": "Bone motion only",
        "default": "Off until confirmed",
        "range": "Explicit omission consent",
        "effect": "Required when non-bone source tracks would be excluded.",
        "source": "apps/editor/src/ui/character_ui.rs"
      },
      {
        "name": "Clamp keys to target angle limits",
        "default": "Off until confirmed",
        "range": "Explicit clamping consent",
        "effect": "Allows a reviewed motion range to fit destination limits.",
        "source": "apps/editor/src/ui/character_ui.rs"
      },
      {
        "name": "Preview retarget",
        "default": "Explicit candidate",
        "range": "Valid complete mapping",
        "effect": "Builds a detached preview and reports mapped/excluded/clamped data.",
        "source": "apps/editor/src/ui/character_ui.rs"
      },
      {
        "name": "Local preview frame",
        "default": "0",
        "range": "Action-local range",
        "effect": "Scrubs the reviewed thumbnail without writing authored motion.",
        "source": "apps/editor/src/ui/character_ui.rs"
      },
      {
        "name": "Apply as new action",
        "default": "Explicit commit",
        "range": "Current, validated preview",
        "effect": "Creates fresh action/track/key identities as one history edit.",
        "source": "apps/editor/src/ui/character_ui.rs"
      }
    ],
    "interactions": [
      "Choose the relevant layer, bone or channel first; inherited locks still protect authored changes.",
      "Use Undo for completed edits and Escape for an active preview."
    ],
    "steps": [
      {
        "title": "Map",
        "body": "Choose source and destination, suggest unique-name matches and resolve missing/ambiguous menus."
      },
      {
        "title": "Review",
        "body": "Confirm omissions/clamping only if intended, then Preview retarget and scrub the whole local action."
      },
      {
        "title": "Apply",
        "body": "Apply as new action. Edit its local keys if target proportions require a different pose or timing."
      }
    ],
    "sections": [
      {
        "title": "What transfers",
        "paragraphs": [
          "Local rotation offsets, interpolation and rotation-path choices transfer; the target’s rest skeleton supplies placement and proportions. Parent/child mapping relationships must agree, and two source bones cannot use one target. Point, mesh, IK, layer and other non-bone channels are omitted only after consent."
        ]
      },
      {
        "title": "Candidate safety",
        "paragraphs": [
          "A preview is tied to the source history revision. Editing the project after preview invalidates Apply and requires another review. Edit mapping returns to input choices. The source action stays unchanged, while the new result can be independently edited or placed on the shot."
        ]
      }
    ],
    "pitfalls": [
      {
        "problem": "Apply becomes unavailable.",
        "solution": "The project or mapping changed; rebuild Preview retarget."
      },
      {
        "problem": "Feet slide or limbs point incorrectly.",
        "solution": "This is local-angle transfer without foot-contact solving or orientation calibration. Adjust the new action or map a more compatible skeleton."
      }
    ],
    "demo": "rotation",
    "exampleProject": "c1-character-studio.riglab",
    "limits": [
      "No humanoid inference, orientation calibration, source-in trimming, motion-capture solver or automatic foot locking."
    ],
    "related": [
      "character-library",
      "action-editor",
      "action-clips",
      "constraints-fk-ik"
    ],
    "sourceFiles": [
      "apps/editor/src/ui/character_ui.rs",
      "crates/scene-core/src/characters.rs",
      "docs/ui/character-workflow.md"
    ],
    "screen": "actions"
  },
  {
    "id": "smart-bone-correctives",
    "kind": "reference",
    "chapter": "character rigs",
    "title": "Angle-driven corrective shapes",
    "summary": "Sculpt a deformation that fades in as a chosen bone approaches a chosen angle.",
    "difficulty": "Intermediate",
    "minutes": 8,
    "intro": [
      "Window → Actions → Correctives creates a correction for selected vector artwork and one driving bone. This is the current smart-bone-style capability: angle-driven point deltas, not a general bone-driven property graph."
    ],
    "options": [
      {
        "name": "Name",
        "default": "Generated corrective label",
        "range": "Text",
        "effect": "Identifies the correction independently of the source layer.",
        "source": "apps/editor/src/ui/controls_ui.rs"
      },
      {
        "name": "Enabled",
        "default": "On",
        "range": "On / Off",
        "effect": "Bypasses influence without deleting stored point deltas.",
        "source": "apps/editor/src/ui/controls_ui.rs"
      },
      {
        "name": "Rest angle",
        "default": "0° on creation",
        "range": "Finite degree value",
        "effect": "Defines the zero-influence end of the driver interval.",
        "source": "apps/editor/src/ui/controls_ui.rs"
      },
      {
        "name": "Full angle",
        "default": "Current nonzero pose or −90° fallback",
        "range": "Must differ from Rest",
        "effect": "Defines where the stored correction reaches full influence.",
        "source": "apps/editor/src/ui/controls_ui.rs"
      },
      {
        "name": "Current influence",
        "default": "Computed",
        "range": "0–100%",
        "effect": "Reports the eased clamped response to the evaluated driving angle.",
        "source": "apps/editor/src/ui/controls_ui.rs"
      },
      {
        "name": "Sculpt points in posed view",
        "default": "Off",
        "range": "Animate mode",
        "effect": "Activates corrective point editing without rewriting the source curve.",
        "source": "apps/editor/src/ui/controls_ui.rs"
      },
      {
        "name": "Delta X/Y",
        "default": "0 until sculpted",
        "range": "Local pixel offset",
        "effect": "Edits one persistent point’s stored full-influence displacement.",
        "source": "apps/editor/src/ui/controls_ui.rs"
      }
    ],
    "interactions": [
      "Select the intended owner and use Setup for defaults or Animate for supported keys.",
      "Escape cancels an active gesture; completed authored edits use Undo."
    ],
    "steps": [
      {
        "title": "Create",
        "body": "Select vector artwork and a driving bone, then Add corrective for shape + bone."
      },
      {
        "title": "Pose and sculpt",
        "body": "Enter Animate, pose near Full angle and choose Sculpt points in posed view. Drag anchors/handles or type a local delta."
      },
      {
        "title": "Review the range",
        "body": "Scrub through rest, partial and full influence. Save after checking deformation together with skinning and other controls."
      }
    ],
    "sections": [
      {
        "title": "How influence works",
        "paragraphs": [
          "The driving bone’s resolved angle is normalized between Rest and Full, clamped and eased. At zero influence the source shape is unchanged; at full influence the correction’s stored deltas are applied. Reverse the interval intentionally for the opposite bend. Rest and Full must not be identical."
        ]
      },
      {
        "title": "Separate from source and keys",
        "paragraphs": [
          "Corrections remain separate from the base control points, so several poses can share the same editable source. Pose keys drive the bone; the corrective is a response, not another hand-drawn frame. Existing mesh/pin/skin deformation still affects the displayed result. Convert editable text to outlines before point-based correction. Inherited locks and character-set ownership remain authoritative."
        ]
      }
    ],
    "pitfalls": [
      {
        "problem": "Sculpting has little visible effect.",
        "solution": "Pose closer to Full angle and inspect Current influence."
      },
      {
        "problem": "The wrong bend activates it.",
        "solution": "Check the driving bone, angle signs and Rest/Full interval rather than changing the source points."
      }
    ],
    "demo": "smart-bone",
    "exampleProject": "m4-character.riglab",
    "limits": [
      "One-bone angle-driven point deltas only; no arbitrary smart-bone action/property graph.",
      "Weighted editable text and direct text point corrections require outline conversion."
    ],
    "related": [
      "skeletal-basics",
      "constraints-fk-ik",
      "vector-mesh-pins",
      "action-editor"
    ],
    "sourceFiles": [
      "apps/editor/src/ui/controls_ui.rs",
      "crates/scene-core/src/advanced/mod.rs",
      "docs/architecture/character-controls.md"
    ],
    "screen": "correctives"
  },
  {
    "id": "vector-mesh-pins",
    "kind": "reference",
    "chapter": "deformation",
    "title": "Vector cages and radial pins",
    "summary": "Add a control cage or soft pin deformation while preserving the original path.",
    "difficulty": "Intermediate",
    "minutes": 8,
    "intro": [
      "Window → Actions → Mesh / pins retains vector cages and document-space radial pins. Raster/image sources use the separate textured mesh workflow rather than pretending a vector cage edits pixels."
    ],
    "options": [
      {
        "name": "Add 3 × 3 cage",
        "default": "Nine vertices",
        "range": "Vector path",
        "effect": "Creates a triangulated cage around the path bounds, padded by 12 local units.",
        "source": "apps/editor/src/ui/controls_ui.rs"
      },
      {
        "name": "Show cage vertices",
        "default": "On after creation",
        "range": "View toggle",
        "effect": "Shows edit handles; it is separate from actual Cage enabled state.",
        "source": "apps/editor/src/ui/controls_ui.rs"
      },
      {
        "name": "Cage enabled",
        "default": "On",
        "range": "On / Off",
        "effect": "Bypasses or applies the cage while retaining vertices/keys.",
        "source": "apps/editor/src/ui/controls_ui.rs"
      },
      {
        "name": "Vertex",
        "default": "First/selected stable vertex",
        "range": "Cage vertex list",
        "effect": "Chooses the offset to inspect or key.",
        "source": "apps/editor/src/ui/controls_ui.rs"
      },
      {
        "name": "Offset X/Y",
        "default": "0,0",
        "range": "Local pixel offset",
        "effect": "Moves the cage vertex; supported animation uses MeshVertex tracks.",
        "source": "apps/editor/src/ui/controls_ui.rs"
      },
      {
        "name": "Add pin",
        "default": "At selected shape center",
        "range": "Supported vector owner",
        "effect": "Creates a radial pin with its rest/target initially coincident.",
        "source": "apps/editor/src/ui/controls_ui.rs"
      },
      {
        "name": "Pin radius",
        "default": "70 px",
        "range": "0.01–1,000,000 px",
        "effect": "Controls document-space falloff; larger values spread the deformation.",
        "source": "apps/editor/src/ui/controls_ui.rs"
      },
      {
        "name": "Pin enabled / Position",
        "default": "On / rest center",
        "range": "On/off; X/Y",
        "effect": "Changes whether the pin acts and where its soft target sits.",
        "source": "apps/editor/src/ui/controls_ui.rs"
      },
      {
        "name": "Key selected vertex / Key pin",
        "default": "Explicit action",
        "range": "Animate",
        "effect": "Creates the ordinary controller key even with Auto-key off.",
        "source": "apps/editor/src/ui/controls_ui.rs"
      }
    ],
    "interactions": [
      "Select the intended owner and use Setup for defaults or Animate for supported keys.",
      "Escape cancels an active gesture; completed authored edits use Undo."
    ],
    "steps": [
      {
        "title": "Choose a source",
        "body": "Select an ordinary vector path. Add a cage or pin and confirm its owner."
      },
      {
        "title": "Adjust gently",
        "body": "Choose a cage vertex or pin, inspect coordinates and use world-view handles where required."
      },
      {
        "title": "Animate and test",
        "body": "Create explicit keys or enable Auto-key, then inspect in-between poses for folds before export."
      }
    ],
    "sections": [
      {
        "title": "Order and coordinates",
        "paragraphs": [
          "Vector deformation proceeds through skinning, cage, curver/quad and pins in the defined pipeline. Cage offsets are local to the shape; radial pin targets/falloff use document space before scene placement adjustments. Two controls with similar-looking coordinates can therefore have different effects after parenting."
        ]
      },
      {
        "title": "Preserve valid motion",
        "paragraphs": [
          "A cage is not unrestricted topology editing. Keep its triangles usable and avoid collapsing a region with large offset or small-radius pin movement. Numeric key insertion and pointer edits use normal history, save/recovery and typed channels. Editable text must become outlines for point-based deformation. Raster meshes have their own source/UV topology and bone-weight controls."
        ]
      }
    ],
    "pitfalls": [
      {
        "problem": "The drawing folds or export reports an invalid mesh.",
        "solution": "Reduce the offset, enlarge pin radius or add intermediate valid keys."
      },
      {
        "problem": "Hiding handles did not disable deformation.",
        "solution": "Show cage vertices is a view setting; use Cage enabled or Pin enabled to bypass the actual control."
      }
    ],
    "demo": "mesh",
    "exampleProject": "m4-character.riglab",
    "limits": [
      "Vector cage creation is the bounded 3×3 convenience grid; textured raster topology is documented separately.",
      "A pin is radial deformation, not a rigid-body joint or automatic skin binding."
    ],
    "related": [
      "raster-mesh",
      "raster-mesh-pins",
      "smart-bone-correctives",
      "point-binding"
    ],
    "sourceFiles": [
      "apps/editor/src/ui/controls_ui.rs",
      "crates/scene-core/src/editing/advanced_edit.rs",
      "docs/architecture/character-controls.md"
    ],
    "screen": "mesh"
  },
  {
    "id": "switches",
    "kind": "reference",
    "chapter": "character rigs",
    "title": "Switch drawings and visibility holds",
    "summary": "Choose one direct child at a time for mouths, eyes, hands or discrete design changes.",
    "difficulty": "Intermediate",
    "minutes": 8,
    "intro": [
      "Window → Actions → Switches configures ordinary artwork groups as switch groups. Registered character containers also use switch channels for active bone sets; manage their structure through Characters."
    ],
    "options": [
      {
        "name": "Switch group",
        "default": "Selected group",
        "range": "Existing compatible group",
        "effect": "Owns direct-child choices.",
        "source": "apps/editor/src/ui/controls_ui.rs"
      },
      {
        "name": "Selected child",
        "default": "Chosen default or None",
        "range": "Direct child / None",
        "effect": "Selects the drawing shown; None makes the switch blank.",
        "source": "apps/editor/src/ui/controls_ui.rs"
      },
      {
        "name": "Choice key",
        "default": "Step",
        "range": "Discrete frame choice",
        "effect": "Holds the selected child until the next choice key.",
        "source": "apps/editor/src/ui/controls_ui.rs"
      },
      {
        "name": "Auto-key",
        "default": "Editor state",
        "range": "On / Off",
        "effect": "Ordinary Animate choice edits need a key policy; explicit Key actions can insert.",
        "source": "apps/editor/src/ui/controls_ui.rs"
      },
      {
        "name": "Child visibility",
        "default": "Authored child state",
        "range": "Visible / hidden; optional track",
        "effect": "A chosen child can still be hidden by its own visibility.",
        "source": "apps/editor/src/ui/controls_ui.rs"
      },
      {
        "name": "Mouth cue override",
        "default": "Only during active cue/clip",
        "range": "Existing cues",
        "effect": "Audio mouth cues temporarily override ordinary switch sampling.",
        "source": "apps/editor/src/ui/controls_ui.rs"
      }
    ],
    "interactions": [
      "Select the intended owner and use Setup for defaults or Animate for supported keys.",
      "Escape cancels an active gesture; completed authored edits use Undo."
    ],
    "steps": [
      {
        "title": "Group the alternatives",
        "body": "Place alternate mouth/eye/hand drawings as direct children of one group with consistent registration."
      },
      {
        "title": "Configure",
        "body": "Choose the switch group and Setup default. Use None when a deliberate blank is needed."
      },
      {
        "title": "Key changes",
        "body": "Switch to Animate and key changes at exact frames. Review the silhouette because choices do not interpolate."
      }
    ],
    "sections": [
      {
        "title": "Registration matters",
        "paragraphs": [
          "A switch is a held choice, not a morph. If children have different origins or proportions the drawing can pop. Prepare matching registration and deliberate transition drawings, then use pose motion and timing to support the change."
        ]
      },
      {
        "title": "Overlapping systems",
        "paragraphs": [
          "Ordinary switch keys resume outside active mouth cues. Drawing exposures and alternate rigs are separate ownership systems; avoid assigning incompatible systems to the same group. Deleting a child prunes invalid choices and cues; Undo restores their identities and source artwork. Complete character sets should be copied/removed through their owned commands."
        ]
      }
    ],
    "pitfalls": [
      {
        "problem": "The selected drawing does not appear.",
        "solution": "Check the child’s own visibility, parent visibility and active audio mouth cues."
      },
      {
        "problem": "The group is rejected.",
        "solution": "Check existing drawing/alternate-character ownership and use the appropriate dedicated workflow."
      }
    ],
    "demo": "timeline",
    "exampleProject": "c1-character-studio.riglab",
    "limits": [
      "Choices are discrete Step values; no automatic shape morph or character-turn interpolation."
    ],
    "related": [
      "alternate-skeletons",
      "phonetic-lip-sync",
      "exposure-sheet",
      "layer-management"
    ],
    "sourceFiles": [
      "apps/editor/src/ui/controls_ui.rs",
      "crates/scene-core/src/advanced/mod.rs",
      "docs/architecture/character-controls.md"
    ],
    "screen": "switches"
  },
  {
    "id": "raster-brush",
    "kind": "reference",
    "chapter": "raster & textures",
    "title": "Paint and erase editable pixels",
    "summary": "Use a round source-pixel brush with pressure, hardness, flow and one-stroke undo.",
    "difficulty": "Intermediate",
    "minutes": 8,
    "intro": [
      "Draw → New Paint Layer creates a tiled raster layer in Setup and activates Raster Paint. Choose Raster Eraser to remove alpha from that layer. The source stays editable even when later animated through a mesh.",
      "Choose Raster Paint and use New paint layer above the canvas when no paint layer is selected. The app creates a layer and makes it the paint target. Use Paint layer options for layer management."
    ],
    "options": [
      {
        "name": "New paint width / height",
        "default": "800 × 600",
        "range": "1–2048 px per side",
        "effect": "Sets source dimensions for a new paint layer, separate from document size.",
        "source": "apps/editor/src/ui/raster_ui.rs"
      },
      {
        "name": "Diameter",
        "default": "32 px",
        "range": "1–512 px",
        "effect": "Sets maximum brush width in source-layer pixels.",
        "source": "apps/editor/src/ui/raster_ui.rs"
      },
      {
        "name": "Hardness",
        "default": "80%",
        "range": "0–100%",
        "effect": "Controls the round dab’s soft edge.",
        "source": "apps/editor/src/ui/raster_ui.rs"
      },
      {
        "name": "Flow per dab",
        "default": "100%",
        "range": "0–100%",
        "effect": "Scales coverage for each resampled dab; overlaps accumulate within one stroke.",
        "source": "apps/editor/src/ui/raster_ui.rs"
      },
      {
        "name": "Paint color",
        "default": "Dark teal RGBA",
        "range": "RGBA 0–1",
        "effect": "Paint alpha multiplies brush coverage; erasing does not inherit paint-color alpha.",
        "source": "apps/editor/src/ui/raster_ui.rs"
      },
      {
        "name": "Use tablet pressure",
        "default": "On",
        "range": "On / Off",
        "effect": "Uses supplied pressure when available; mouse/missing pressure uses full width.",
        "source": "apps/editor/src/ui/raster_ui.rs"
      },
      {
        "name": "Min pressure width",
        "default": "20%",
        "range": "5–100%",
        "effect": "Prevents light pressure from reducing diameter below this fraction.",
        "source": "apps/editor/src/ui/raster_ui.rs"
      },
      {
        "name": "Dab spacing",
        "default": "20%",
        "range": "5–50%",
        "effect": "Sets sampling spacing relative to brush width.",
        "source": "apps/editor/src/ui/raster_ui.rs"
      },
      {
        "name": "Clear pixels",
        "default": "Explicit action",
        "range": "Selected Setup paint layer",
        "effect": "Clears the source tiles as one reversible operation.",
        "source": "apps/editor/src/ui/raster_ui.rs"
      }
    ],
    "interactions": [
      "Select the intended owner and use Setup for defaults or Animate for supported keys.",
      "Escape cancels an active gesture; completed authored edits use Undo."
    ],
    "steps": [
      {
        "title": "Prepare",
        "body": "Select/ create a visible unlocked paint layer in Setup; a blank exposure must first receive a cell."
      },
      {
        "title": "Paint",
        "body": "Set brush/color and draw. Release or Finish commits one changed stroke; Escape cancels pending pixels."
      },
      {
        "title": "Inspect",
        "body": "Use Eraser for alpha removal, undo the completed stroke if needed, then save the committed project."
      }
    ],
    "sections": [
      {
        "title": "Pending versus committed pixels",
        "paragraphs": [
          "A stroke preview freezes target, placement and brush settings. It appears on the stage but stays outside saves, recovery and exports until committed. A changed/hidden/locked/moved target can block Finish while retaining the draft for correction or Cancel. Settings/creation are disabled during pending work."
        ]
      },
      {
        "title": "Capacity and input",
        "paragraphs": [
          "Raster layers use sparse 64×64 RGBA8 tiles and copy-on-write history. Copies can share bytes initially but future pixel edits stay independent. Painting affects every exposure that reuses that same cell. Stroke sample/dab/pixel-visit bounds can stop growth at a valid preview; release and continue with another stroke rather than assuming unlimited input."
        ]
      }
    ],
    "pitfalls": [
      {
        "problem": "I cannot paint in Animate.",
        "solution": "Source-pixel authoring requires Setup; animate the layer, exposures or mesh afterward."
      },
      {
        "problem": "The brush seems fully wide with a mouse.",
        "solution": "That is the documented missing-pressure fallback, not a simulated pressure curve."
      }
    ],
    "demo": "transforms",
    "exampleProject": "d2-paint.riglab",
    "limits": [
      "64 paint layers and 64 MiB aggregate full-canvas capacity; 2048 px source dimensions.",
      "No user bitmap brush tips, bristle simulation, source resizing, high-depth painting or per-pixel key animation. Physical tablet latency remains unverified."
    ],
    "related": [
      "raster-textures",
      "raster-bucket",
      "raster-mesh",
      "exposure-sheet"
    ],
    "sourceFiles": [
      "apps/editor/src/ui/raster_ui.rs",
      "crates/scene-core/src/raster.rs",
      "docs/architecture/raster-painting.md"
    ],
    "screen": "raster"
  },
  {
    "id": "raster-textures",
    "kind": "reference",
    "chapter": "raster & textures",
    "title": "Texture, presets and stroke blending",
    "summary": "Create grain or canvas coverage and build paint with repeatable blend behavior.",
    "difficulty": "Intermediate",
    "minutes": 8,
    "intro": [
      "Raster Paint → Style exposes Solid, Grain and Canvas procedural textures plus Normal, Multiply and Screen stroke blending. These settings affect new pixels; changing a preset does not restyle pixels already committed."
    ],
    "options": [
      {
        "name": "Texture",
        "default": "Solid",
        "range": "Solid / Grain / Canvas",
        "effect": "Modulates dab coverage with deterministic layer-pixel patterns.",
        "source": "apps/editor/src/ui/raster_ui.rs"
      },
      {
        "name": "Stroke blend",
        "default": "Normal",
        "range": "Normal / Multiply / Screen",
        "effect": "Composites new paint into existing source pixels using the current 8-bit working space.",
        "source": "apps/editor/src/ui/raster_ui.rs"
      },
      {
        "name": "Hard round preset",
        "default": "Hardness 85%, Flow 100%",
        "range": "Preset action",
        "effect": "Sets solid coverage with a firm edge.",
        "source": "apps/editor/src/ui/raster_ui.rs"
      },
      {
        "name": "Soft round preset",
        "default": "Hardness 10%, Flow 25%",
        "range": "Preset action",
        "effect": "Builds a soft solid stroke gradually.",
        "source": "apps/editor/src/ui/raster_ui.rs"
      },
      {
        "name": "Grain preset",
        "default": "Hardness 85%, Flow 20%",
        "range": "Preset action",
        "effect": "Selects grain coverage for broken textured marks.",
        "source": "apps/editor/src/ui/raster_ui.rs"
      },
      {
        "name": "Canvas preset",
        "default": "Hardness 85%, Flow 25%",
        "range": "Preset action",
        "effect": "Selects a procedural woven coverage pattern.",
        "source": "apps/editor/src/ui/raster_ui.rs"
      },
      {
        "name": "Paint alpha / Flow",
        "default": "RGBA alpha / per-dab flow",
        "range": "0–100%",
        "effect": "Both affect painted coverage; repeated dabs can build density.",
        "source": "apps/editor/src/ui/raster_ui.rs"
      }
    ],
    "interactions": [
      "Select the intended owner and use Setup for defaults or Animate for supported keys.",
      "Escape cancels an active gesture; completed authored edits use Undo."
    ],
    "steps": [
      {
        "title": "Compare presets",
        "body": "On a test paint layer, paint separate marks with each preset and identical color/diameter."
      },
      {
        "title": "Build texture",
        "body": "Use lower Flow, several strokes and a deliberate blend mode. Inspect at 100% source scale."
      },
      {
        "title": "Preserve flexibility",
        "body": "Keep texture on a separate layer or cell when you may need independent masks/effects or timing."
      }
    ],
    "sections": [
      {
        "title": "Pixels versus layer effects",
        "paragraphs": [
          "Stroke blend bakes the selected compositing result into this paint layer’s pixels. Group blend and masks operate later on the rendered layer and remain independently editable. Use the latter for a reversible whole-layer look instead of expecting a brush preset to alter old paint."
        ]
      },
      {
        "title": "Determinism and scaling",
        "paragraphs": [
          "Grain/Canvas are original procedural masks tied to layer-pixel coordinates, not imported brush assets. Parent/layer scaling enlarges both artwork and its painted texture. Wider delivery formats cannot create source detail beyond RGBA8; use an appropriate source canvas before painting. Eraser reduces existing alpha using its coverage and flow."
        ]
      }
    ],
    "pitfalls": [
      {
        "problem": "Changing Texture did not change the old stroke.",
        "solution": "Texture is a brush setting for new strokes, not an effect stack on committed pixels."
      },
      {
        "problem": "The texture looks coarse after scaling.",
        "solution": "It is source-pixel coverage. Paint at a suitable resolution or reduce enlargement."
      }
    ],
    "demo": "masking",
    "exampleProject": "d2-paint.riglab",
    "limits": [
      "No imported texture-tip library, editable node texture graph, PBR material painting or physically simulated bristles."
    ],
    "related": [
      "raster-brush",
      "layer-effects",
      "luminance-masks",
      "raster-mesh"
    ],
    "sourceFiles": [
      "apps/editor/src/ui/raster_ui.rs",
      "crates/scene-core/src/raster.rs",
      "docs/architecture/raster-painting.md"
    ],
    "screen": "raster"
  },
  {
    "id": "raster-bucket",
    "kind": "reference",
    "chapter": "raster & textures",
    "title": "Contiguous raster bucket fill",
    "summary": "Preview a tolerance-based pixel fill before committing it to the selected paint layer.",
    "difficulty": "Intermediate",
    "minutes": 8,
    "intro": [
      "Raster Bucket is separate from Vector Region Fill. It operates on an editable paint surface in Setup; it does not recolor a general imported image or close vector gaps automatically."
    ],
    "options": [
      {
        "name": "Target",
        "default": "Current paint layer/cell",
        "range": "Editable raster surface",
        "effect": "Determines which source pixels are considered and changed.",
        "source": "apps/editor/src/ui/fill_ui.rs"
      },
      {
        "name": "Tolerance",
        "default": "16",
        "range": "0–255",
        "effect": "Broadens accepted source-pixel color differences; larger values can cross boundaries.",
        "source": "apps/editor/src/ui/fill_ui.rs"
      },
      {
        "name": "Paint color",
        "default": "Current raster color",
        "range": "Straight RGBA",
        "effect": "Supplies replacement coverage/color for the accepted contiguous region.",
        "source": "apps/editor/src/ui/fill_ui.rs"
      },
      {
        "name": "Preview progress",
        "default": "Incremental",
        "range": "Until completion or Cancel",
        "effect": "Grows a staged connected region without editing authored tiles.",
        "source": "apps/editor/src/ui/fill_ui.rs"
      },
      {
        "name": "Finish fill",
        "default": "Explicit commit",
        "range": "Completed valid candidate",
        "effect": "Applies changed tiles as one undoable edit.",
        "source": "apps/editor/src/ui/fill_ui.rs"
      },
      {
        "name": "Cancel",
        "default": "Explicit discard",
        "range": "Pending fill",
        "effect": "Restores committed source pixels without writing history.",
        "source": "apps/editor/src/ui/fill_ui.rs"
      }
    ],
    "interactions": [
      "Select the intended owner and use Setup for defaults or Animate for supported keys.",
      "Escape cancels an active gesture; completed authored edits use Undo."
    ],
    "steps": [
      {
        "title": "Choose the surface",
        "body": "Use Setup, select a visible unlocked paint layer and activate Raster Bucket."
      },
      {
        "title": "Seed and review",
        "body": "Set tolerance/color and click inside the intended region. Let the incremental preview complete and inspect leaks."
      },
      {
        "title": "Commit",
        "body": "Finish the fill, or cancel and try a lower tolerance or repair the boundary first."
      }
    ],
    "sections": [
      {
        "title": "Why a fill can leak",
        "paragraphs": [
          "Contiguous fill follows accepted neighboring pixels; an opening in an outline can connect an interior to the outside. Higher tolerance accepts more colors rather than inventing a closed boundary. Test on a duplicate/cell when learning, and keep the preview until its extent is clear."
        ]
      },
      {
        "title": "Draft safety",
        "paragraphs": [
          "Pending vector/raster/text/fill edits block conflicting exposure destination/timing changes. A fill candidate captures its target and source state; a stale/locked/changed owner must be corrected or cancelled rather than silently applying elsewhere. Only committed tiles enter the project, recovery and export; a zero-change result does not add history."
        ]
      }
    ],
    "pitfalls": [
      {
        "problem": "The whole background fills.",
        "solution": "Lower tolerance, repair pixel gaps or choose a more isolated seed."
      },
      {
        "problem": "The control is disabled on an imported PNG.",
        "solution": "Choose an editable paint layer; image placement/deformation does not automatically convert it into a paint surface."
      }
    ],
    "demo": "masking",
    "exampleProject": "d3-topology.riglab",
    "limits": [
      "Source-pixel contiguous fill only; no automatic vector enclosure repair or global replace-all color tool.",
      "Shared raster/project resource budgets apply."
    ],
    "related": [
      "raster-brush",
      "raster-textures",
      "topology",
      "exposure-sheet"
    ],
    "sourceFiles": [
      "apps/editor/src/ui/fill_ui.rs",
      "apps/editor/src/ui/raster_ui.rs",
      "crates/scene-core/src/raster.rs",
      "docs/architecture/fill-topology.md"
    ],
    "screen": "raster"
  },
  {
    "id": "editable-text",
    "kind": "reference",
    "chapter": "text",
    "title": "Create and reshape editable text",
    "summary": "Keep Unicode content and layout editable while rendering a portable vector glyph cache.",
    "difficulty": "Intermediate",
    "minutes": 8,
    "intro": [
      "Choose Insert Text from the Draw tools in Setup. Click the canvas to capture placement, edit the multiline source and review the shaped result before Finish. Editing existing text preserves layer placement, paints and whole-layer animation."
    ],
    "options": [
      {
        "name": "Content",
        "default": "New text",
        "range": "4096 Unicode scalars / 256 lines / 16,384 UTF-8 bytes",
        "effect": "Stores the editable source. Enter inserts a line while its text field is focused.",
        "source": "apps/editor/src/ui/text_ui.rs"
      },
      {
        "name": "Font family",
        "default": "Ubuntu",
        "range": "Installed/fallback families",
        "effect": "Chooses a family; the resolved font identities are recorded with the glyph cache.",
        "source": "apps/editor/src/ui/text_ui.rs"
      },
      {
        "name": "Size",
        "default": "48 px",
        "range": "1–1024 px",
        "effect": "Changes shaped glyph size rather than a layer transform.",
        "source": "apps/editor/src/ui/text_ui.rs"
      },
      {
        "name": "Weight",
        "default": "300",
        "range": "1–1000",
        "effect": "Requests an available/nearest face; unavailable synthetic bold is reported.",
        "source": "apps/editor/src/ui/text_ui.rs"
      },
      {
        "name": "Italic",
        "default": "Off",
        "range": "On / Off",
        "effect": "Requests italic/slant supported by shaping.",
        "source": "apps/editor/src/ui/text_ui.rs"
      },
      {
        "name": "Align",
        "default": "Start",
        "range": "Start / Center / End",
        "effect": "Uses direction-aware line alignment.",
        "source": "apps/editor/src/ui/text_ui.rs"
      },
      {
        "name": "Wrap to width",
        "default": "Off",
        "range": "Width 1–8192 px",
        "effect": "Enables layout wrapping without inserting manual source line breaks.",
        "source": "apps/editor/src/ui/text_ui.rs"
      },
      {
        "name": "Line height",
        "default": "1.25 em",
        "range": "0.5–4 em",
        "effect": "Sets baseline spacing between lines.",
        "source": "apps/editor/src/ui/text_ui.rs"
      },
      {
        "name": "Letter spacing",
        "default": "0 px",
        "range": "−20 to 100 px",
        "effect": "Adds inter-character layout spacing.",
        "source": "apps/editor/src/ui/text_ui.rs"
      },
      {
        "name": "New text color",
        "default": "Current fill color",
        "range": "RGBA",
        "effect": "Sets paint for new text; existing text retains its current paints.",
        "source": "apps/editor/src/ui/text_ui.rs"
      }
    ],
    "interactions": [
      "Use Setup for source/default editing and Animate only for supported pose/property keys.",
      "Pending previews stay outside authored saves and exports until their explicit commit."
    ],
    "steps": [
      {
        "title": "Draft",
        "body": "Choose Insert Text, click placement and enter content. Inspect font, missing-glyph feedback and wrap."
      },
      {
        "title": "Finish",
        "body": "Commit only after shaping succeeds and the target remains visible/unlocked. Escape cancels; active IME preedit must complete first."
      },
      {
        "title": "Animate",
        "body": "Move/rotate/scale the entire text layer normally. For point editing, use the explicit outline conversion workflow."
      }
    ],
    "sections": [
      {
        "title": "Shaped layout, not placeholder labels",
        "paragraphs": [
          "Complex-script shaping, fallback and bidirectional layout generate positioned monochrome vector glyphs. Playback/export use those stored outlines rather than reshaping through whatever fonts happen to be installed later."
        ]
      },
      {
        "title": "Source editing and constraints",
        "paragraphs": [
          "The text layer owns its generated geometry. Direct point edits, weighted point rigging, point tracks and correctives would conflict with reshaping and are rejected until conversion. Rigid whole-layer binding and ordinary layer animation remain available. A pending text draft follows its tab in memory but does not become recovery data until Finish."
        ]
      }
    ],
    "pitfalls": [
      {
        "problem": "Finish is disabled during composition.",
        "solution": "Commit or cancel the IME candidate before finishing the text object."
      },
      {
        "problem": "A character becomes a box.",
        "solution": "Choose a font with supported monochrome outlines and review missing-glyph diagnostics."
      }
    ],
    "demo": null,
    "exampleProject": "d4-text.riglab",
    "limits": [
      "No color/bitmap emoji renderer, rich text ranges, text-on-path, per-character animation or font embedding.",
      "Physical macOS IME/caret/accessibility operation remains separate acceptance work."
    ],
    "related": [
      "text-portability",
      "layer-transforms",
      "layer-effects",
      "vector-basics"
    ],
    "sourceFiles": [
      "apps/editor/src/ui/text_ui.rs",
      "crates/scene-core/src/text.rs",
      "docs/architecture/editable-text.md"
    ],
    "screen": "text"
  },
  {
    "id": "text-portability",
    "kind": "reference",
    "chapter": "text",
    "title": "Fonts, missing faces and outlines",
    "summary": "Preserve appearance across machines and make font replacement or outline conversion deliberate.",
    "difficulty": "Intermediate",
    "minutes": 8,
    "intro": [
      "Text files store Unicode/layout settings plus a validated vector glyph cache and font fingerprints. System/user font files are not embedded. Opening, playback, recovery and export never silently reflow saved text."
    ],
    "options": [
      {
        "name": "Refresh installed fonts",
        "default": "Explicit action",
        "range": "Available system fonts",
        "effect": "Refreshes cached font availability and family choices.",
        "source": "apps/editor/src/ui/text_ui.rs"
      },
      {
        "name": "Missing/changed font notice",
        "default": "Computed",
        "range": "Stored fingerprint comparison",
        "effect": "Warns that exact font identities are unavailable while saved outlines still render.",
        "source": "apps/editor/src/ui/text_ui.rs"
      },
      {
        "name": "Explicit replacement family",
        "default": "User choice",
        "range": "Installed/fallback font",
        "effect": "Allows reshaping only after a deliberate replacement choice.",
        "source": "apps/editor/src/ui/text_ui.rs"
      },
      {
        "name": "Edit text",
        "default": "Selected editable text",
        "range": "Setup / visible / unlocked",
        "effect": "Starts a reviewed reshape draft preserving layer identity, placement and paints.",
        "source": "apps/editor/src/ui/text_ui.rs"
      },
      {
        "name": "Convert to outlines",
        "default": "Explicit action",
        "range": "Editable text in Setup",
        "effect": "Removes text metadata while retaining visible geometry; Undo restores editable text.",
        "source": "apps/editor/src/ui/text_ui.rs"
      },
      {
        "name": "Resolved glyph feedback",
        "default": "Computed",
        "range": "Glyph counts / warnings",
        "effect": "Reports missing or unsupported glyphs rather than silently claiming full type support.",
        "source": "apps/editor/src/ui/text_ui.rs"
      }
    ],
    "interactions": [
      "Use Setup for source/default editing and Animate only for supported pose/property keys.",
      "Pending previews stay outside authored saves and exports until their explicit commit."
    ],
    "steps": [
      {
        "title": "Check portability",
        "body": "Open the project and inspect font notices. Confirm cached appearance before editing text."
      },
      {
        "title": "Replace intentionally",
        "body": "Refresh font discovery and choose the desired available family before reshaping a missing-font layer."
      },
      {
        "title": "Convert when needed",
        "body": "Use Convert to outlines before weighted binding, point animation or manual glyph contour edits. Save a separate editable copy if useful."
      }
    ],
    "sections": [
      {
        "title": "Why appearance survives",
        "paragraphs": [
          "The cache contains portable vector commands and recorded layout. A missing font does not force a substitute during rendering, so a supplied title can remain visually stable on another machine. The price is that future source edits need a suitable font or explicit replacement. Font files themselves remain outside the project."
        ]
      },
      {
        "title": "After conversion",
        "paragraphs": [
          "An outlined title behaves like ordinary vector artwork: point tools, topology and supported rigging become available. It no longer has editable text source/layout controls. Conversion is a reversible command, but a later save/reopen preserves the converted state. Duplicated editable text owns an independent cache even when linked geometry was requested."
        ]
      }
    ],
    "pitfalls": [
      {
        "problem": "The title looks correct but cannot reshape.",
        "solution": "Its original font is missing/changed. Choose an explicit replacement rather than expecting automatic substitution."
      },
      {
        "problem": "Point editing is rejected.",
        "solution": "Convert the text to ordinary outlines first; do not try to modify its generated cache behind the text object."
      }
    ],
    "demo": null,
    "exampleProject": "d4-text.riglab",
    "limits": [
      "Projects retain geometry and font identities, not system/user font files or licensing rights.",
      "No native editable SVG text import; convert external SVG text to outlines before that import."
    ],
    "related": [
      "editable-text",
      "topology",
      "point-binding",
      "project-files"
    ],
    "sourceFiles": [
      "apps/editor/src/ui/text_ui.rs",
      "apps/editor/src/text_engine.rs",
      "crates/scene-core/src/text.rs"
    ],
    "screen": "text"
  },
  {
    "id": "exposure-sheet",
    "kind": "reference",
    "chapter": "frame-by-frame",
    "title": "Drawing cells, holds and blanks",
    "summary": "Read a drawing-layer exposure sheet and distinguish reused artwork from independent cells.",
    "difficulty": "Intermediate",
    "minutes": 8,
    "intro": [
      "Timeline → Exposures presents columns for drawing layers and rows for frames. A sparse exposure entry chooses a direct child cell or an explicit Blank; it holds until the next entry. Cells may contain vectors, editable text or tiled paint."
    ],
    "options": [
      {
        "name": "Current drawing",
        "default": "Selected drawing layer",
        "range": "Compatible group",
        "effect": "Determines the cell that receives drawing/paint input.",
        "source": "apps/editor/src/ui/sheet_ui.rs"
      },
      {
        "name": "Selection",
        "default": "Current column/frame",
        "range": "Bounded columns and frame interval",
        "effect": "Defines timing operations rather than ordinary keyframe selection.",
        "source": "apps/editor/src/ui/sheet_ui.rs"
      },
      {
        "name": "From / Through",
        "default": "Selected span",
        "range": "Inclusive UI end",
        "effect": "Describes the selected frame range; commands use an exclusive internal end.",
        "source": "apps/editor/src/ui/sheet_ui.rs"
      },
      {
        "name": "New blank cell",
        "default": "Explicit action",
        "range": "Current frame",
        "effect": "Creates independent empty artwork and a new exposure.",
        "source": "apps/editor/src/ui/sheet_ui.rs"
      },
      {
        "name": "Duplicate held cell",
        "default": "Explicit action",
        "range": "Current held source",
        "effect": "Creates independent copied artwork instead of another shared hold.",
        "source": "apps/editor/src/ui/sheet_ui.rs"
      },
      {
        "name": "Blank exposure",
        "default": "Explicit action",
        "range": "Current frame/span",
        "effect": "Displays no cell while retaining the source cell artwork elsewhere.",
        "source": "apps/editor/src/ui/sheet_ui.rs"
      },
      {
        "name": "Cell spacing",
        "default": "2 frames",
        "range": "1–120 frames",
        "effect": "Controls generated cell spacing and custom exposure-duration operations.",
        "source": "apps/editor/src/ui/sheet_ui.rs"
      }
    ],
    "interactions": [
      "Use Setup for source/default editing and Animate only for supported pose/property keys.",
      "Pending previews stay outside authored saves and exports until their explicit commit."
    ],
    "steps": [
      {
        "title": "Create a drawing layer",
        "body": "Create a drawing layer/cell, or convert a compatible selected group using the drawing/exposure controls."
      },
      {
        "title": "Draw the first cell",
        "body": "Double-click the desired sheet cell or use its draw action to enter Setup drawing."
      },
      {
        "title": "Choose reuse or independence",
        "body": "Hold a cell when the same art should persist; duplicate it when the next drawing must change independently."
      }
    ],
    "sections": [
      {
        "title": "Shared holds are intentional",
        "paragraphs": [
          "Two exposures referencing one cell display the same source artwork. Painting or editing that cell updates every reused occurrence. Duplicate held cell or Independent paste creates a separate artwork identity for a new pose. A Blank is timing data, not deleted art."
        ]
      },
      {
        "title": "Destination safety",
        "paragraphs": [
          "Changing the active cell retargets vector/text/raster tools; a blank frame clears stale paint targets. Pending drawing, text, raster, bucket or region previews block destination/timing changes, so a stroke cannot silently land in a different cell. Sheet selection/options are tab-local editor state, while cells and sparse exposure marks save normally."
        ]
      }
    ],
    "pitfalls": [
      {
        "problem": "Editing one frame changed another.",
        "solution": "They reuse the same cell. Duplicate the held cell for independent artwork."
      },
      {
        "problem": "I cannot draw on a blank frame.",
        "solution": "Create/select a cell at that frame first, then return to its drawing destination."
      }
    ],
    "demo": "timeline",
    "exampleProject": "f1-timing.riglab",
    "limits": [
      "At most 256 target columns and 256 new/cloned cells per operation, within ordinary scene/resource budgets.",
      "Sheet timing is not bone/layer animation retiming."
    ],
    "related": [
      "exposure-retiming",
      "onion-shift-trace",
      "raster-brush",
      "editable-text"
    ],
    "sourceFiles": [
      "apps/editor/src/ui/sheet_ui.rs",
      "crates/scene-core/src/exposure.rs",
      "docs/architecture/frame-by-frame.md"
    ],
    "screen": "exposures"
  },
  {
    "id": "exposure-retiming",
    "kind": "reference",
    "chapter": "frame-by-frame",
    "title": "Copy, repeat and ripple exposures",
    "summary": "Retime drawing columns with bounded operations that preserve ordinary animation tracks.",
    "difficulty": "Intermediate",
    "minutes": 8,
    "intro": [
      "Exposure-sheet operations act on selected drawing columns only. Ripple does not move bone/layer/camera keys, action clips, audio or shot boundaries. Read that scope before changing synchronized timing."
    ],
    "options": [
      {
        "name": "Independent paste",
        "default": "Off",
        "range": "On / Off",
        "effect": "Off reuses cell references within a column; On clones source artwork. Cross-column paste always clones.",
        "source": "apps/editor/src/ui/sheet_ui.rs"
      },
      {
        "name": "Replace destination",
        "default": "Off",
        "range": "On / Off",
        "effect": "Explicitly permits Paste into occupied timing. Move always protects occupied destination outside its source.",
        "source": "apps/editor/src/ui/sheet_ui.rs"
      },
      {
        "name": "Cell spacing / duration",
        "default": "2 frames",
        "range": "1–120 frames",
        "effect": "Generates cells or retimes selected exposure segments.",
        "source": "apps/editor/src/ui/sheet_ui.rs"
      },
      {
        "name": "Move to frame",
        "default": "0",
        "range": "Valid shot frame index",
        "effect": "Moves selected sparse timing after destination validation.",
        "source": "apps/editor/src/ui/sheet_ui.rs"
      },
      {
        "name": "Repeat range after selection",
        "default": "Explicit action",
        "range": "Selected span",
        "effect": "Repeats held/blank timing directly after the selection.",
        "source": "apps/editor/src/ui/sheet_ui.rs"
      },
      {
        "name": "Hold first cells",
        "default": "Explicit action",
        "range": "Selected span",
        "effect": "Extends the initial selected cell through the span.",
        "source": "apps/editor/src/ui/sheet_ui.rs"
      },
      {
        "name": "Reverse selected timing",
        "default": "Explicit action",
        "range": "Selected columns/span",
        "effect": "Reverses exposure timing while preserving sparse boundaries.",
        "source": "apps/editor/src/ui/sheet_ui.rs"
      },
      {
        "name": "Insert blank/held frames; Delete and close",
        "default": "Explicit ripple action",
        "range": "Selected columns only",
        "effect": "Shifts later exposure entries while leaving other animation systems unchanged.",
        "source": "apps/editor/src/ui/sheet_ui.rs"
      }
    ],
    "interactions": [
      "Use Setup for source/default editing and Animate only for supported pose/property keys.",
      "Pending previews stay outside authored saves and exports until their explicit commit."
    ],
    "steps": [
      {
        "title": "Select and copy",
        "body": "Select columns/frames and Copy. The clipboard holds live cell references for this project, not an exported artwork snapshot."
      },
      {
        "title": "Paste safely",
        "body": "Choose independent/replacement policy. Review the destination before Paste or Repeat."
      },
      {
        "title": "Retime",
        "body": "Use Cells & timing for holds, reverse, durations, insertion/deletion or exact movement. Undo the entire operation if synchronization is wrong."
      }
    ],
    "sections": [
      {
        "title": "Boundaries are restored",
        "paragraphs": [
          "Range edits sample the starting exposure, preserve meaningful internal boundaries and restore original timing at the exclusive end. An operation is validated on a candidate before applying, so invalid locks, references, capacities or collisions do not leave partial columns changed."
        ]
      },
      {
        "title": "Gestures and focus",
        "paragraphs": [
          "Moving a range previews a destination rectangle and commits once on release. Escape discards it; a stale history revision rejects it. Sheet shortcuts apply only with sheet focus and no text editor. N/D create blank/duplicated cells and enter Setup drawing; arrows navigate columns/frames."
        ]
      }
    ],
    "pitfalls": [
      {
        "problem": "The audio no longer lines up after ripple.",
        "solution": "Exposure ripple intentionally does not shift audio or ordinary keys; coordinate those systems explicitly."
      },
      {
        "problem": "Paste fails on occupied frames.",
        "solution": "Choose an empty span or deliberately enable Replace destination. Move has no overwrite mode."
      }
    ],
    "demo": "timeline",
    "exampleProject": "f1-timing.riglab",
    "limits": [
      "Clipboard is project-local and transient; source cells must still exist when pasting.",
      "Clipboard marks are bounded to 65,536 and frame positions remain below 1,000,000."
    ],
    "related": [
      "exposure-sheet",
      "timeline",
      "audio-clips",
      "onion-shift-trace"
    ],
    "sourceFiles": [
      "apps/editor/src/ui/sheet_ui.rs",
      "crates/scene-core/src/exposure.rs",
      "docs/architecture/frame-by-frame.md"
    ],
    "screen": "exposures"
  },
  {
    "id": "onion-shift-trace",
    "kind": "reference",
    "chapter": "frame-by-frame",
    "title": "Onion skins and Shift & Trace",
    "summary": "Compare neighboring drawings and reposition ghosts without changing authored artwork.",
    "difficulty": "Intermediate",
    "minutes": 8,
    "intro": [
      "Onion controls show past/future drawings while you work. Magnetic selection means neighboring distinct cell entries, not optical-flow alignment or automatic character matching. Ghosts disappear during playback and normal export."
    ],
    "options": [
      {
        "name": "Show onion skins",
        "default": "Off",
        "range": "On / Off",
        "effect": "Enables editor-only ghost rendering.",
        "source": "apps/editor/src/ui/onion_ui.rs"
      },
      {
        "name": "Magnetic",
        "default": "On",
        "range": "Neighboring cells / fixed spacing",
        "effect": "Skips the current cell, repeated holds and blank entries; fixed spacing samples exact frame offsets.",
        "source": "apps/editor/src/ui/onion_ui.rs"
      },
      {
        "name": "Each side",
        "default": "1",
        "range": "1–3",
        "effect": "Sets the maximum past/future ghost count.",
        "source": "apps/editor/src/ui/onion_ui.rs"
      },
      {
        "name": "Spacing",
        "default": "12 frames",
        "range": "1–120; fixed mode only",
        "effect": "Sets exact frame offsets when Magnetic is disabled.",
        "source": "apps/editor/src/ui/onion_ui.rs"
      },
      {
        "name": "Past / future color and opacity",
        "default": "Red / blue; 28% alpha",
        "range": "RGBA",
        "effect": "Tints sides independently while retaining source coverage.",
        "source": "apps/editor/src/ui/onion_ui.rs"
      },
      {
        "name": "Trace side",
        "default": "Past",
        "range": "Past / Future",
        "effect": "Chooses which ghost placement is edited.",
        "source": "apps/editor/src/ui/onion_ui.rs"
      },
      {
        "name": "Offset / Rotation / Scale",
        "default": "0,0 / 0° / 1×",
        "range": "±1,000,000 px / ±360° / 0.05–20×",
        "effect": "Transforms the ghost, not a scene node.",
        "source": "apps/editor/src/ui/onion_ui.rs"
      },
      {
        "name": "Pivot",
        "default": "Canvas center on activation",
        "range": "Finite scene X/Y",
        "effect": "Sets the center for trace rotation/scale.",
        "source": "apps/editor/src/ui/onion_ui.rs"
      },
      {
        "name": "Trace tool",
        "default": "Off",
        "range": "Move / Rotate / Scale / Pivot",
        "effect": "Enables canvas ghost-placement gestures.",
        "source": "apps/editor/src/ui/onion_ui.rs"
      }
    ],
    "interactions": [
      "Use Setup for source/default editing and Animate only for supported pose/property keys.",
      "Pending previews stay outside authored saves and exports until their explicit commit."
    ],
    "steps": [
      {
        "title": "Show context",
        "body": "Activate a drawing cell and onion skins; choose Magnetic or fixed sample spacing."
      },
      {
        "title": "Set readability",
        "body": "Adjust side count, colors and alpha without overwhelming the current drawing."
      },
      {
        "title": "Trace deliberately",
        "body": "Choose a side and move/rotate/scale its ghosts. Escape restores the starting placement."
      }
    ],
    "sections": [
      {
        "title": "View-only by design",
        "paragraphs": [
          "Ghost placement is not a hidden layer transform, pose key or Undo entry. Its values live in editor state and do not enter project packages, recovery or normal rendered output. This lets you align a previous pose as a reference without accidentally shifting source art."
        ]
      },
      {
        "title": "Frame selection",
        "paragraphs": [
          "Magnetic searches distinct cells on each side within the shot. A long hold is one source, not many different drawings. Setup uses rest evaluation; Animate can show evaluated neighboring poses, so test the chosen context. Pan gestures are consumed as workspace navigation while ghost editing rather than authoring camera/rig motion."
        ]
      }
    ],
    "pitfalls": [
      {
        "problem": "There are fewer ghosts than requested.",
        "solution": "There may not be enough distinct nonblank neighboring cells; inspect holds and shot boundaries."
      },
      {
        "problem": "My trace movement did not export.",
        "solution": "That is intentional. Move authored artwork separately if the change belongs in the animation."
      }
    ],
    "demo": "transforms",
    "exampleProject": "f1-timing.riglab",
    "limits": [
      "No automatic spatial registration, object matching or optical-flow onion alignment."
    ],
    "related": [
      "exposure-sheet",
      "exposure-retiming",
      "canvas-navigation",
      "setup-and-frame-zero"
    ],
    "sourceFiles": [
      "apps/editor/src/ui/onion_ui.rs",
      "apps/editor/src/onion.rs",
      "docs/architecture/frame-by-frame.md"
    ],
    "screen": "onions"
  },
  {
    "id": "raster-mesh",
    "kind": "reference",
    "chapter": "deformation",
    "title": "Source topology for image and paint meshes",
    "summary": "Build a triangulated UV mesh before adding animation, without resampling the original pixels.",
    "difficulty": "Intermediate",
    "minutes": 8,
    "intro": [
      "Select a PNG/image or paint layer and choose Rig raster mesh in Properties, then use Window → Actions → Mesh / pins. Setup edits source topology; Animate poses offsets. A textured mesh is different from the older vector cage."
    ],
    "options": [
      {
        "name": "Grid Columns / Rows",
        "default": "4 × 4",
        "range": "2–16 vertices per side",
        "effect": "Creates an initial full-rectangle source mesh.",
        "source": "apps/editor/src/ui/texture_mesh_ui.rs"
      },
      {
        "name": "Source vertex tool",
        "default": "Move vertices",
        "range": "Move / Add-split / Flip / Remove",
        "effect": "Edits source sampling topology in Setup.",
        "source": "apps/editor/src/ui/texture_mesh_ui.rs"
      },
      {
        "name": "Source position",
        "default": "Original grid point",
        "range": "Layer-pixel X/Y",
        "effect": "Moves rest coordinates and normalized UVs together, preserving canonical source pixels.",
        "source": "apps/editor/src/ui/texture_mesh_ui.rs"
      },
      {
        "name": "Select all / Shift-click",
        "default": "None selected initially",
        "range": "Vertex selection",
        "effect": "Selects multiple vertices for common operations.",
        "source": "apps/editor/src/ui/texture_mesh_ui.rs"
      },
      {
        "name": "Deformation enabled",
        "default": "On",
        "range": "On / Off",
        "effect": "Bypasses posing while retaining mesh data/keys.",
        "source": "apps/editor/src/ui/texture_mesh_ui.rs"
      },
      {
        "name": "Show mesh",
        "default": "View state",
        "range": "On / Off",
        "effect": "Shows source/evaluated overlays without enabling/disabling deformation.",
        "source": "apps/editor/src/ui/texture_mesh_ui.rs"
      },
      {
        "name": "Remove mesh",
        "default": "Explicit action",
        "range": "Owner mesh",
        "effect": "Removes mesh-dependent vertex/pin controls/tracks with Undo.",
        "source": "apps/editor/src/ui/texture_mesh_ui.rs"
      }
    ],
    "interactions": [
      "Use Setup for source/default editing and Animate only for supported pose/property keys.",
      "Pending previews stay outside authored saves and exports until their explicit commit."
    ],
    "steps": [
      {
        "title": "Create a modest grid",
        "body": "Use Setup and a small grid, then Create raster mesh. Confirm the owner and source dimensions."
      },
      {
        "title": "Adapt topology",
        "body": "Split faces/edges, flip valid interior diagonals or remove interior points where the artwork needs control."
      },
      {
        "title": "Finish before animation",
        "body": "Once mesh vertex tracks exist, source topology is locked. Remove those tracks explicitly before rebuilding."
      }
    ],
    "sections": [
      {
        "title": "Topology does not paint",
        "paragraphs": [
          "Source points and UVs move together. A canonical undeformed mesh therefore retains original source pixels rather than warping them. Interior source points may move while the mesh covers the full rectangle; boundary points stay on their edge and corners preserve coverage."
        ]
      },
      {
        "title": "Validity and animation",
        "paragraphs": [
          "No holes, duplicate faces, crossings or collapsed triangles are accepted. Surviving vertex identities remain stable. A new vertex interpolates UVs/default offsets and fully bound influences; any unbound face corner makes it initially unbound. Existing vertex animation protects its point inventory instead of being silently discarded by topology tools."
        ]
      }
    ],
    "pitfalls": [
      {
        "problem": "Remove point is rejected.",
        "solution": "Boundary points are protected; choose an interior vertex with valid retriangulation."
      },
      {
        "problem": "Topology tools are disabled.",
        "solution": "Remove the mesh’s shot/action vertex tracks explicitly or recreate the mesh before reauthoring poses."
      }
    ],
    "demo": "mesh",
    "exampleProject": "r1-woven-motion.riglab",
    "limits": [
      "One textured mesh per layer, 256 vertices / 512 triangles; no UV atlases or texture seams.",
      "A raster mesh cannot coexist with a curve/four-corner warp on the same owner."
    ],
    "related": [
      "raster-mesh-pins",
      "raster-brush",
      "point-binding",
      "procedural-deformers"
    ],
    "sourceFiles": [
      "apps/editor/src/ui/texture_mesh_ui.rs",
      "crates/scene-core/src/texture_mesh.rs",
      "docs/architecture/raster-deformation.md"
    ],
    "screen": "mesh"
  },
  {
    "id": "raster-mesh-pins",
    "kind": "reference",
    "chapter": "deformation",
    "title": "Pose raster vertices, weights and pins",
    "summary": "Animate a textured mesh through offsets, normalized bone weights and radial pins.",
    "difficulty": "Intermediate",
    "minutes": 8,
    "intro": [
      "Animate poses the raster mesh without changing embedded PNGs or paint tiles. Vertex offsets are applied first, then bone skinning and pins. The canvas solves through current influences so the evaluated handle follows the pointer."
    ],
    "options": [
      {
        "name": "Pose vertices",
        "default": "Vertex mode",
        "range": "Animate",
        "effect": "Activates cancellable multi-vertex offset drags; Shift constrains an axis.",
        "source": "apps/editor/src/ui/texture_mesh_ui.rs"
      },
      {
        "name": "Vertex offset",
        "default": "0,0",
        "range": "Layer-pixel X/Y",
        "effect": "Edits raw displacement before bone/pin effects.",
        "source": "apps/editor/src/ui/texture_mesh_ui.rs"
      },
      {
        "name": "Key selected vertices here",
        "default": "Explicit action",
        "range": "Animate",
        "effect": "Keys all selected vertices even with Auto-key off.",
        "source": "apps/editor/src/ui/texture_mesh_ui.rs"
      },
      {
        "name": "Reset selected offsets",
        "default": "Explicit zero-key action",
        "range": "Animate",
        "effect": "Keys zero offsets; does not remove tracks or bone/pin influences.",
        "source": "apps/editor/src/ui/texture_mesh_ui.rs"
      },
      {
        "name": "Chosen bones",
        "default": "None",
        "range": "Up to eight",
        "effect": "Limits automatic/manual influences to a deliberate set.",
        "source": "apps/editor/src/ui/texture_mesh_ui.rs"
      },
      {
        "name": "Auto bind entire mesh",
        "default": "Explicit action",
        "range": "Setup",
        "effect": "Replaces mesh weights with distance-based influences from chosen rest bone segments.",
        "source": "apps/editor/src/ui/texture_mesh_ui.rs"
      },
      {
        "name": "Blend / 100% / Unbind",
        "default": "Explicit actions",
        "range": "Selected vertices",
        "effect": "Creates equal initial blend, rigid single-bone influence, or layer-following unbound points.",
        "source": "apps/editor/src/ui/texture_mesh_ui.rs"
      },
      {
        "name": "Apply weights to selection",
        "default": "Normalized draft",
        "range": "Positive percentages sum to 100%",
        "effect": "Applies active-vertex percentages across selected vertices.",
        "source": "apps/editor/src/ui/texture_mesh_ui.rs"
      },
      {
        "name": "Pin radius",
        "default": "Created control value",
        "range": "Positive scene pixels",
        "effect": "Sets radial falloff after bone skinning; too small a radius can fold faces.",
        "source": "apps/editor/src/ui/texture_mesh_ui.rs"
      },
      {
        "name": "Key pin",
        "default": "Explicit action",
        "range": "Animate",
        "effect": "Stores pin position under ordinary Auto-key/key rules.",
        "source": "apps/editor/src/ui/texture_mesh_ui.rs"
      }
    ],
    "interactions": [
      "Use Setup for source/default editing and Animate only for supported pose/property keys.",
      "Pending previews stay outside authored saves and exports until their explicit commit."
    ],
    "steps": [
      {
        "title": "Bind in Setup",
        "body": "Create the skeleton first, choose bones and auto-bind or apply reviewed percentages."
      },
      {
        "title": "Pose in Animate",
        "body": "Select vertices/pins and create keys. Release a valid preview to commit once; Escape discards it."
      },
      {
        "title": "Review all frames",
        "body": "Inspect intermediate triangles, not only keyed endpoints. Save/export uses committed valid poses only."
      }
    ],
    "sections": [
      {
        "title": "Preview safety",
        "paragraphs": [
          "Gestures capture owner, mode, frame and history revision. A separate candidate validates triangle orientation, crossings and memory bounds before release. Red rejected feedback leaves the original project intact; navigation, seeking or stale history cancels the preview. Returning to the start creates no key."
        ]
      },
      {
        "title": "Pins and pixels",
        "paragraphs": [
          "In Setup a pin places its rest center; in Animate it adds radial deformation after bone weights. Multiple pins add influence. Painting still edits the same unwarped source surface. Duplicating a raster layer creates independent mesh/vertex/key identities but still references its document’s bones."
        ]
      }
    ],
    "pitfalls": [
      {
        "problem": "A valid endpoint fails between keys.",
        "solution": "Reduce the vertex/pin motion, adjust easing or add valid intermediate keys."
      },
      {
        "problem": "Reset did not restore the original image.",
        "solution": "Zero offsets leave bone and pin deformation active. Inspect those controls or disable deformation."
      }
    ],
    "demo": "influence",
    "exampleProject": "r1-woven-motion.riglab",
    "limits": [
      "Eight positive influences per bound vertex; folded/collapsed meshes are rejected.",
      "Deformed output is bounded to 4096 px/side, 4 megapixels/layer and 16 megapixels/frame."
    ],
    "related": [
      "raster-mesh",
      "skeletal-basics",
      "binding",
      "curves"
    ],
    "sourceFiles": [
      "apps/editor/src/ui/texture_mesh_ui.rs",
      "crates/scene-core/src/texture_mesh.rs",
      "docs/ui/raster-deformation.md"
    ],
    "screen": "mesh"
  },
  {
    "id": "layer-effects",
    "kind": "reference",
    "chapter": "effects",
    "title": "Ordered blur, shadow and color effects",
    "summary": "Apply non-destructive filters in local pixel units and animate their parameters.",
    "difficulty": "Intermediate",
    "minutes": 8,
    "intro": [
      "Window → Effects opens an ordered stack for selected artwork or groups. Add Blur, Shadow or Color, select its row and inspect settings. Filters run top to bottom; reordering changes the rendered result."
    ],
    "options": [
      {
        "name": "Blur radius",
        "default": "6 px when added",
        "range": "0–64 px",
        "effect": "Gaussian-sigma approximation softens RGB and alpha; zero bypasses the pass.",
        "source": "apps/editor/src/ui/effects_ui.rs"
      },
      {
        "name": "Shadow radius / Offset",
        "default": "8 px / 8,10 px",
        "range": "0–64 / ±1024 local px",
        "effect": "Blurs source alpha, shifts and places it behind the original.",
        "source": "apps/editor/src/ui/effects_ui.rs"
      },
      {
        "name": "Shadow color / Opacity",
        "default": "Dark blue-gray / 55%",
        "range": "RGBA / 0–1",
        "effect": "Tints and attenuates the shadow.",
        "source": "apps/editor/src/ui/effects_ui.rs"
      },
      {
        "name": "Color Exposure",
        "default": "0 EV",
        "range": "−8 to 8 EV",
        "effect": "Multiplies linear RGB by 2^EV.",
        "source": "apps/editor/src/ui/effects_ui.rs"
      },
      {
        "name": "Contrast / Saturation",
        "default": "1× / 1×",
        "range": "0–4×",
        "effect": "Contrast pivots around linear 0.18; saturation moves around Rec.709 luminance.",
        "source": "apps/editor/src/ui/effects_ui.rs"
      },
      {
        "name": "Enabled",
        "default": "On",
        "range": "On / Off",
        "effect": "Bypasses this filter while preserving definitions and keys.",
        "source": "apps/editor/src/ui/effects_ui.rs"
      },
      {
        "name": "Name / Apply name",
        "default": "Type-derived label",
        "range": "Up to 256 bytes",
        "effect": "Gives the stack row and channel a useful identity.",
        "source": "apps/editor/src/ui/effects_ui.rs"
      },
      {
        "name": "Up / Down / Remove",
        "default": "Explicit actions",
        "range": "Stack order",
        "effect": "Reorders or deletes the effect and dependent invalid tracks, with Undo.",
        "source": "apps/editor/src/ui/effects_ui.rs"
      },
      {
        "name": "Preview quality",
        "default": "Full",
        "range": "Full / Draft half-res / Bypass",
        "effect": "View-only; every export requests Full.",
        "source": "apps/editor/src/ui/effects_ui.rs"
      }
    ],
    "interactions": [
      "Use Setup for source/default editing and Animate only for supported pose/property keys.",
      "Pending previews stay outside authored saves and exports until their explicit commit."
    ],
    "steps": [
      {
        "title": "Add and order",
        "body": "Select the owner, add a filter and compare its order with neighboring effects."
      },
      {
        "title": "Animate",
        "body": "In Animate, key the parameter explicitly, seek and use Auto-key or edit existing keys."
      },
      {
        "title": "Check Full output",
        "body": "Return to Full or export a frame; Draft/Bypass are not saved output policies."
      }
    ],
    "sections": [
      {
        "title": "Local units and composition",
        "paragraphs": [
          "Scaling/rotating a layer also scales/rotates radius and offset on screen. A group effect sees its combined children after its own clips/mask; its opacity/blend applies afterward. An ancestor clip can still trim the final halo."
        ]
      },
      {
        "title": "Precision and budgets",
        "paragraphs": [
          "Effects process linear-light premultiplied floats, then return to the 8-bit sRGB renderer boundary. Color leaves alpha unchanged. Full-quality picking includes halos even if preview filters are bypassed. Large bounds, padding and nested stacks can exceed offscreen budgets; errors do not silently downgrade export quality."
        ]
      }
    ],
    "pitfalls": [
      {
        "problem": "Export differs from Bypass preview.",
        "solution": "Exports always use Full. Restore Full for a matching review."
      },
      {
        "problem": "A large shadow exceeds a budget.",
        "solution": "Reduce local bounds, radius/offset or stack nesting; Draft can help review but Full export still needs to fit."
      }
    ],
    "demo": "masking",
    "exampleProject": "e1-light-and-shade.riglab",
    "limits": [
      "Eight filters per layer, 256/document, eight active nesting levels and 256 MiB conservative working budget.",
      "No HDR renderer, PBR lighting or physically exact lens/blur guarantee."
    ],
    "related": [
      "luminance-masks",
      "curves",
      "output-color",
      "export-images-video"
    ],
    "sourceFiles": [
      "apps/editor/src/ui/effects_ui.rs",
      "crates/scene-core/src/effects.rs",
      "docs/architecture/effects.md"
    ],
    "screen": "effects"
  },
  {
    "id": "luminance-masks",
    "kind": "reference",
    "chapter": "effects",
    "title": "Alpha and linear-luminance masks",
    "summary": "Build an animated reveal from a direct child’s transparency or brightness.",
    "difficulty": "Intermediate",
    "minutes": 8,
    "intro": [
      "Window → Effects → Group compositing retains Normal/Multiply/Screen/Overlay and mask controls. A mask source is a direct child of the masked group and is excluded from the ordinary visible siblings."
    ],
    "options": [
      {
        "name": "Mask source",
        "default": "No mask",
        "range": "Direct child / group",
        "effect": "Supplies the matte; a child group can combine several shapes.",
        "source": "apps/editor/src/ui/effects_ui.rs"
      },
      {
        "name": "Mask mode",
        "default": "Alpha",
        "range": "Alpha / Luminance · linear light",
        "effect": "Alpha uses coverage; Luminance multiplies source alpha by linear Rec.709 brightness.",
        "source": "apps/editor/src/ui/effects_ui.rs"
      },
      {
        "name": "Invert mask",
        "default": "Off",
        "range": "On / Off",
        "effect": "Reverses resulting coverage according to the compositor’s mask operation.",
        "source": "apps/editor/src/ui/effects_ui.rs"
      },
      {
        "name": "Group blend",
        "default": "Normal",
        "range": "Normal / Multiply / Screen / Overlay",
        "effect": "Combines the isolated group with surrounding artwork.",
        "source": "apps/editor/src/ui/effects_ui.rs"
      },
      {
        "name": "Matte artwork properties",
        "default": "Existing values",
        "range": "Ordinary supported channels",
        "effect": "Animate its position/opacity/fill/effects for changing reveals; source/mode are setup relationships.",
        "source": "apps/editor/src/ui/effects_ui.rs"
      }
    ],
    "interactions": [
      "Use Setup for source/default editing and Animate only for supported pose/property keys.",
      "Pending previews stay outside authored saves and exports until their explicit commit."
    ],
    "steps": [
      {
        "title": "Organize",
        "body": "Put visible art and a dedicated matte inside one group."
      },
      {
        "title": "Assign",
        "body": "Select the parent group, choose the child source and Alpha or Luminance."
      },
      {
        "title": "Test contrast",
        "body": "Use white, black and gray examples, then animate the matte’s normal supported channels."
      }
    ],
    "sections": [
      {
        "title": "Gray is not linear coverage",
        "paragraphs": [
          "In luminance mode, encoded sRGB is decoded before weighting brightness. An sRGB gray of 0.5 reveals about 21%, not 50%. Source color and transparency both matter. The source’s own effects render before its matte contribution, and picking uses the same coverage rule."
        ]
      },
      {
        "title": "Keep scope local",
        "paragraphs": [
          "Place masks/clips inside a root plane for camera/depth scenes. Independent 3D root planes use Normal blending; keep internal blend/mask structures within a plane. A preview-only reference cannot serve as an export matte unless included in output. Save/Undo retains relationships; removing source artwork prunes invalid dependencies rather than silently choosing another child."
        ]
      }
    ],
    "pitfalls": [
      {
        "problem": "The mask drawing disappeared.",
        "solution": "It is now the matte source and is excluded from ordinary sibling rendering."
      },
      {
        "problem": "A gray matte reveals less than expected.",
        "solution": "Luminance is measured in linear light. Use a brighter gray or Alpha mode if coverage is the intended control."
      }
    ],
    "demo": "masking",
    "exampleProject": "e1-light-and-shade.riglab",
    "limits": [
      "Mask source/mode/inversion are setup relationships; animate the source artwork instead.",
      "No arbitrary cross-plane root mask or general node compositor."
    ],
    "related": [
      "masking-blending",
      "layer-effects",
      "multiplane",
      "video-reference"
    ],
    "sourceFiles": [
      "apps/editor/src/ui/effects_ui.rs",
      "crates/scene-core/src/effects.rs",
      "docs/ui/effects.md"
    ],
    "screen": "effects"
  },
  {
    "id": "audio-clips",
    "kind": "reference",
    "chapter": "media",
    "title": "Audio clips, source trim and waveform",
    "summary": "Import a local sound, review its conversion, and place the trimmed source against shot frames.",
    "difficulty": "Intermediate",
    "minutes": 8,
    "intro": [
      "Open Window → Audio / Recording → Audio clips. Preview audio file prepares a waveform and import report before changing the project. Import audio creates the clip and newly introduced resources as one Undo step.",
      "Timeline Start uses shot frames. Source In/Out uses the recording’s sample frames internally and seconds in the inspector. The source end is exclusive. Moving a clip also moves its linked mouth cues."
    ],
    "options": [
      {
        "name": "Sound preview",
        "default": "On",
        "range": "On / Off",
        "effect": "Enables editor sound preview; this does not mute exported audio.",
        "source": "apps/editor/src/ui/audio_browser_ui.rs"
      },
      {
        "name": "Gain",
        "default": "1×",
        "range": "0–4×",
        "effect": "Scales this clip before mixing. High overlapping gains can clip the mixed result.",
        "source": "apps/editor/src/ui/audio_browser_ui.rs"
      },
      {
        "name": "Mute",
        "default": "Off",
        "range": "On / Off",
        "effect": "Silences this clip without removing its mouth animation.",
        "source": "apps/editor/src/ui/audio_browser_ui.rs"
      },
      {
        "name": "Start",
        "default": "Current frame on import",
        "range": "Shot frames",
        "effect": "Positions the source trim in the shot; linked cue positions move with it.",
        "source": "apps/editor/src/ui/audio_browser_ui.rs"
      },
      {
        "name": "Source In / Out",
        "default": "Entire recording",
        "range": "Valid nonempty source interval",
        "effect": "Selects playback samples; cue activity is gated by the resulting clip interval.",
        "source": "apps/editor/src/ui/audio_browser_ui.rs"
      },
      {
        "name": "Original source",
        "default": "Retained for supported audio import",
        "range": "Read-only inventory / save copy",
        "effect": "Keeps the original compressed or higher precision file separately from playback PCM.",
        "source": "apps/editor/src/ui/audio_browser_ui.rs"
      }
    ],
    "interactions": [
      "Preparation, analysis and stage previews leave the authored project unchanged until the named Import, Insert, Apply or Bake action.",
      "Completed project edits support Undo; save the project after accepting the result."
    ],
    "steps": [
      {
        "title": "Preview",
        "body": "Choose Preview audio file and inspect duration, waveform, decoded format and insertion frame. Cancel review leaves the project untouched."
      },
      {
        "title": "Import",
        "body": "Click Import audio, then select its clip. Seek, trim and adjust gain while checking neighboring clips."
      },
      {
        "title": "Verify",
        "body": "Play the shot and check an exported movie in a player. Save the project to package the playback source and retained original."
      }
    ],
    "sections": [
      {
        "title": "What is stored",
        "paragraphs": [
          "Native mono/stereo PCM16 WAV at 8–192 kHz retains its sample bytes and rate. Other supported inputs use the local FFmpeg adapter to decode the first audio stream into 48 kHz stereo PCM16; multichannel recordings downmix. WAV/WAVE, AIFF, MP3, AAC/M4A, FLAC, Ogg, Opus and CAF depend on decoder availability.",
          "The original file remains a separate provenance resource. Keeping a 24-bit or float original does not give the current PCM16 playback mixer that precision. Reopening a saved project does not require the original disk file."
        ]
      },
      {
        "title": "Timing and cues",
        "paragraphs": [
          "Trimming retains cue records, but cues outside the active clip interval do not drive the mouth. Muting retains mouth motion. The waveform is trim-aware and can seek the shot; preview device timing is not proof of physical picture/sound synchronization."
        ]
      }
    ],
    "pitfalls": [
      {
        "problem": "Import reports a budget error.",
        "solution": "Shorten or downmix the recording externally. The app rejects over-budget conversion without truncating it."
      },
      {
        "problem": "The mouth moves while the voice is muted.",
        "solution": "Mute controls sound. Edit or remove the linked mouth cues separately when that is intended."
      }
    ],
    "demo": null,
    "exampleProject": "md1-dialogue-studio.riglab",
    "limits": [
      "Inputs and decoded sources are each limited to 64 MiB and ten minutes. Decoded audio plus retained original media share a 128 MiB document budget.",
      "Decoder failures leave the project unchanged. There is no multitrack audio workstation, device-latency calibration or sample-level editing workflow."
    ],
    "related": [
      "voice-recording",
      "phonetic-lip-sync",
      "export-images-video",
      "timeline"
    ],
    "sourceFiles": [
      "apps/editor/src/ui/audio_browser_ui.rs",
      "apps/editor/src/audio_import.rs",
      "docs/ui/media-expansion.md"
    ],
    "screen": "audio"
  },
  {
    "id": "voice-recording",
    "kind": "guide",
    "chapter": "media",
    "title": "Record and review a voice take",
    "summary": "Capture the default microphone, audition a temporary take, and insert it deliberately.",
    "difficulty": "Beginner",
    "minutes": 8,
    "intro": [
      "Open Window → Audio / Recording → Record after returning from an action draft to the shot. A recording is a temporary session take until Insert take creates an audio clip.",
      "The app records the system default microphone. macOS may request microphone access; choose a different default input in System Settings before starting."
    ],
    "options": [
      {
        "name": "Maximum take length",
        "default": "30 seconds when the panel initializes",
        "range": "1–120 seconds",
        "effect": "Stops capture at the limit; it does not trim an already inserted clip.",
        "source": "apps/editor/src/ui/media_expansion_ui.rs"
      },
      {
        "name": "Input device",
        "default": "System default microphone",
        "range": "macOS default input",
        "effect": "Uses the operating system’s selected capture source.",
        "source": "apps/editor/src/ui/media_expansion_ui.rs"
      },
      {
        "name": "Inserted frame",
        "default": "Frame captured at Start recording",
        "range": "Shot frame",
        "effect": "Seeking during review does not change this captured insertion point.",
        "source": "apps/editor/src/ui/media_expansion_ui.rs"
      },
      {
        "name": "Recorded format",
        "default": "48 kHz mono PCM16 WAV",
        "range": "Fixed",
        "effect": "Packages the finalized take for ordinary audio playback.",
        "source": "apps/editor/src/ui/media_expansion_ui.rs"
      },
      {
        "name": "Take name",
        "default": "Voice take",
        "range": "Text",
        "effect": "Names the clip when inserted.",
        "source": "apps/editor/src/ui/media_expansion_ui.rs"
      },
      {
        "name": "Peak meter",
        "default": "Live dBFS",
        "range": "Capture feedback",
        "effect": "Shows signal level; it does not certify noise removal or calibrated loudness.",
        "source": "apps/editor/src/ui/media_expansion_ui.rs"
      }
    ],
    "interactions": [
      "Preparation, analysis and stage previews leave the authored project unchanged until the named Import, Insert, Apply or Bake action.",
      "Completed project edits support Undo; save the project after accepting the result."
    ],
    "steps": [
      {
        "title": "Prepare",
        "body": "Seek the intended start frame, set a duration and click Start recording. Verify the peak meter responds to the desired microphone."
      },
      {
        "title": "Review",
        "body": "Choose Stop & review, or let the duration limit stop capture. Name the take and use Audition take."
      },
      {
        "title": "Insert or discard",
        "body": "Insert take creates one undoable clip at the captured frame. Discard take removes the temporary take; Cancel recording discards an active capture."
      }
    ],
    "sections": [
      {
        "title": "Session ownership",
        "paragraphs": [
          "Active capture must stop or cancel before changing project tabs. A completed take stays with its original tab during the session and close protection asks for Insert or Discard. Saving the project does not silently insert temporary audio.",
          "Completed recording drafts are not restored after restarting the app. Insert a take and save the project before relying on it as project media. Once inserted, move/trim/mute it through Audio clips."
        ]
      },
      {
        "title": "Checking the result",
        "paragraphs": [
          "Audition the finalized take before insertion, then listen with the shot and inspect the waveform. A silent or distorted take should be discarded and recorded again after correcting the input. There is no automatic denoiser, compressor, input-device picker or latency compensation control in this recording panel."
        ]
      }
    ],
    "pitfalls": [
      {
        "problem": "Start fails or the take is silent.",
        "solution": "Check macOS microphone permission and the system default input, then start a fresh take."
      },
      {
        "problem": "Saving did not preserve a pending take.",
        "solution": "Insert the take first. The temporary review is session state, not an embedded project resource."
      }
    ],
    "demo": null,
    "exampleProject": "md1-dialogue-studio.riglab",
    "limits": [
      "Microphone capture and permission dialogs require physical-device validation; example takes and automated tests do not establish device latency.",
      "Only one active capture or pending take is allowed in this tab. Recording is bounded to 120 seconds."
    ],
    "related": [
      "audio-clips",
      "phonetic-lip-sync",
      "project-files"
    ],
    "sourceFiles": [
      "apps/editor/src/ui/media_expansion_ui.rs",
      "apps/editor/src/recording.rs",
      "docs/ui/media-expansion.md"
    ],
    "screen": "audio"
  },
  {
    "id": "phonetic-lip-sync",
    "kind": "guide",
    "chapter": "media",
    "title": "Phonetic lip sync and mouth-cue review",
    "summary": "Generate local visemes, map them to drawings, then review every timing decision before Apply.",
    "difficulty": "Advanced",
    "minutes": 15,
    "intro": [
      "Prepare an audio clip and a switch group with direct-child mouth drawings. Open Window → Audio / Recording → Lip sync → Phonetic draft. Recognition proposes mouth-shape timing; it does not create a word transcript or rig the face.",
      "The optional external Rhubarb tool analyzes the selected source trim locally. Speech tool setup provides executable selection. Keep its executable and models together; the macOS Intel build may require Rosetta on Apple Silicon."
    ],
    "options": [
      {
        "name": "Recognizer",
        "default": "Phonetic · language independent",
        "range": "Phonetic / English · PocketSphinx",
        "effect": "Chooses sound analysis; optional dialogue text assists the English recognizer.",
        "source": "apps/editor/src/ui/media_expansion_ui.rs"
      },
      {
        "name": "Mouth mapping",
        "default": "Empty until assigned or exact-name matched",
        "range": "A–H / X → direct child or Blank",
        "effect": "Several visemes may share one drawing. Remapping rebuilds generated timing.",
        "source": "apps/editor/src/ui/media_expansion_ui.rs"
      },
      {
        "name": "Preview draft on stage",
        "default": "Off",
        "range": "On / Off",
        "effect": "Shows candidate mouths without authoring cues or exporting them.",
        "source": "apps/editor/src/ui/media_expansion_ui.rs"
      },
      {
        "name": "Replace this clip’s existing mouth cues",
        "default": "Off",
        "range": "On / Off",
        "effect": "Replaces only this clip/switch’s cues on Apply; other clips remain and may conflict.",
        "source": "apps/editor/src/ui/media_expansion_ui.rs"
      },
      {
        "name": "Cue In / Out",
        "default": "Recognition quantized to shot frames",
        "range": "Nonoverlapping [In, Out)",
        "effect": "Changes the reviewed active span; short sounds can collapse at the shot rate.",
        "source": "apps/editor/src/ui/media_expansion_ui.rs"
      },
      {
        "name": "Manual / amplitude",
        "default": "Retained alternative",
        "range": "Amplitude / CSV / manual editing",
        "effect": "Provides nonphonetic generation and editing of applied cue ranges and mouth choices.",
        "source": "apps/editor/src/ui/media_expansion_ui.rs"
      }
    ],
    "interactions": [
      "Preparation, analysis and stage previews leave the authored project unchanged until the named Import, Insert, Apply or Bake action.",
      "Completed project edits support Undo; save the project after accepting the result."
    ],
    "steps": [
      {
        "title": "Analyze",
        "body": "Choose clip and mouth switch in Targets, choose a recognizer and Analyze speech. Cancel stops analysis. Alternatively import Rhubarb JSON for the same trim, with seconds beginning at zero."
      },
      {
        "title": "Map and inspect",
        "body": "Assign A–H/X or use Match exact A–X drawing names for unique exact matches. Enable stage preview, seek with the strip or row buttons, then edit or remove rows."
      },
      {
        "title": "Apply",
        "body": "Resolve overlap and stale-plan diagnostics, then Apply reviewed cues. This is one Undo independent of Auto-key. Save to retain labels, timing and clip links."
      }
    ],
    "sections": [
      {
        "title": "Drawing conventions",
        "paragraphs": [
          "A: closed M/B/P; B: teeth/consonants and EE; C: open E/AE; D: wide A; E: rounded O; F: puckered U; G: teeth against lip F/V; H: raised tongue L; X: rest. These labels describe a drawing convention, not a guarantee that a recognizer chose the best expression.",
          "Use fewer shared drawings for a simple face, or distinct direct children for the complete set. Face controllers and bone correctives can animate other features alongside these discrete mouth choices."
        ]
      },
      {
        "title": "Precedence and review safety",
        "paragraphs": [
          "Applied cues drive the switch only in their active clip intervals. Ordinary switch channels remain and resume outside cues. Muting sound retains mouths; moving the clip moves its cues. Authored edits after analysis invalidate its revision, and changing clip/switch blocks Apply. Locked targets reject edits.",
          "A pending review protects closing until Apply or Discard, but is not restart recovery. Recognition does not supply a calibrated confidence score."
        ]
      }
    ],
    "pitfalls": [
      {
        "problem": "Apply is disabled.",
        "solution": "Resolve overlapping spans, missing mappings, locks or stale context. Reanalyze after changing the source document."
      },
      {
        "problem": "A JSON result does not line up.",
        "solution": "Use the same source trim and zero-based seconds relative to its start; do not import full-recording offsets against a shorter trim."
      }
    ],
    "demo": null,
    "exampleProject": "md1-dialogue-studio.riglab",
    "limits": [
      "Rhubarb is an optional external dependency, not bundled. Analysis runs locally after installation.",
      "This is viseme timing, not transcription, emotion inference, a facial controller graph or automatic facial rig construction."
    ],
    "related": [
      "switches",
      "audio-clips",
      "voice-recording",
      "smart-bone-correctives"
    ],
    "sourceFiles": [
      "apps/editor/src/ui/media_expansion_ui.rs",
      "apps/editor/src/speech.rs",
      "docs/ui/media-expansion.md"
    ],
    "screen": "audio"
  },
  {
    "id": "asset-import-review",
    "kind": "reference",
    "chapter": "media",
    "title": "Artwork import, library captures and original sources",
    "summary": "Review PNG, SVG and layered PSD assets before inserting; distinguish reusable artwork from a complete rig.",
    "difficulty": "Intermediate",
    "minutes": 8,
    "intro": [
      "Open Window → Library and use Preview artwork file. Preparing an import shows a thumbnail, hierarchy and diagnostics without changing the project. Insert artwork commits to the active project; Open new tab creates a separate project.",
      "Project, Starters and Library show different asset sources. A static artwork capture stores Setup artwork, rather than capturing the shot’s animation, bone bindings or audio. Use Characters for a complete reusable rig."
    ],
    "options": [
      {
        "name": "Import result",
        "default": "Review before insertion",
        "range": "Insert artwork / Open new tab / Cancel",
        "effect": "Makes the destination explicit; failed conversion does not insert a partial tree.",
        "source": "apps/editor/src/ui/media_browser_ui.rs"
      },
      {
        "name": "PNG interpretation",
        "default": "Normalize to 8-bit sRGB",
        "range": "Supported profile metadata / assumed sRGB",
        "effect": "Preserves alpha while reducing imported precision to the asset format.",
        "source": "apps/editor/src/ui/media_browser_ui.rs"
      },
      {
        "name": "PSD layers",
        "default": "Supported raster subset",
        "range": "Visibility, opacity, offsets, supported blends and folders",
        "effect": "Creates editable layer structure around normalized raster resources.",
        "source": "apps/editor/src/ui/media_browser_ui.rs"
      },
      {
        "name": "PSD pixel masks",
        "default": "Baked into PNG alpha",
        "range": "Supported simple raster mask only",
        "effect": "Preserves appearance without creating a separately editable Photoshop mask.",
        "source": "apps/editor/src/ui/media_browser_ui.rs"
      },
      {
        "name": "Original source",
        "default": "Retained for supported PSD/media sources",
        "range": "Inventory / save byte-for-byte copy",
        "effect": "Preserves provenance separately from the normalized artwork.",
        "source": "apps/editor/src/ui/media_browser_ui.rs"
      },
      {
        "name": "Static library capture",
        "default": "Setup artwork",
        "range": "Project / Starters / Library workflow",
        "effect": "Reuses artwork; complete character animation dependencies require a rig package.",
        "source": "apps/editor/src/ui/media_browser_ui.rs"
      }
    ],
    "interactions": [
      "Preparation, analysis and stage previews leave the authored project unchanged until the named Import, Insert, Apply or Bake action.",
      "Completed project edits support Undo; save the project after accepting the result."
    ],
    "steps": [
      {
        "title": "Inspect",
        "body": "Preview a local file and read diagnostics rather than assuming a generic file extension guarantees compatibility."
      },
      {
        "title": "Insert",
        "body": "Choose the active parent/destination, Insert artwork, then inspect imported layer names, bounds, masks and blends."
      },
      {
        "title": "Reuse",
        "body": "Capture static artwork for props, or use Characters for bones/actions. Save the project to embed normalized resources and retained provenance."
      }
    ],
    "sections": [
      {
        "title": "Layered PSD subset",
        "paragraphs": [
          "PSD v1, 8-bit RGB supports raw, PackBits, ZIP and ZIP-prediction channels; nested Normal folders; full-opacity pass-through folders; Unicode names; offsets; visibility; opacity; Normal/Multiply/Screen/Overlay. Supported pixel-mask offset, background, inversion and disabled flags are baked into alpha.",
          "PSB, CMYK, higher-bit-depth PSD, clipping layers, folder/vector/real masks, density/feather, reduced-opacity pass-through, live text/effects, adjustments and custom blend ranges require conversion. Unsupported appearance features report errors."
        ]
      },
      {
        "title": "Color and source ownership",
        "paragraphs": [
          "Tagged standalone PNG is converted from supported ICC/CICP metadata to sRGB; untagged pixels assume sRGB. HDR/unsupported tags reject with diagnostics. PNG16 does not remain 16-bit in the canvas. A normalized standalone PNG does not retain its original ICC/file as an editable alternate.",
          "PSD originals and supported media originals follow their owners through copies, library captures and rig packages. Removing the last owner can retire a source; Undo restores it. Full spatial scenes should be saved as projects, because static/character captures report unsupported 3D dependencies."
        ]
      }
    ],
    "pitfalls": [
      {
        "problem": "The PSD preview rejects the document.",
        "solution": "Flatten unsupported appearance features externally and export the supported raster subset or PNG layers."
      },
      {
        "problem": "A library item lost its animation.",
        "solution": "Use a complete Character package for rigs/actions. Static artwork captures intentionally store Setup content."
      }
    ],
    "demo": null,
    "exampleProject": null,
    "limits": [
      "PSD: 128 layer records, 32 folder levels, 4096 pixels per side, 128 MiB source/decoded-layer budgets within shared project limits.",
      "Standalone PNG: 32 MB compressed, 4096 pixels per side, bounded decoding; animated PNG is unsupported. SVG has its own supported subset."
    ],
    "related": [
      "character-library",
      "layer-types",
      "raster-brush",
      "output-color"
    ],
    "sourceFiles": [
      "apps/editor/src/ui/media_browser_ui.rs",
      "apps/editor/src/psd.rs",
      "docs/ui/media-expansion.md",
      "docs/architecture/color-formats.md"
    ],
    "screen": "import"
  },
  {
    "id": "video-reference",
    "kind": "reference",
    "chapter": "media",
    "title": "Import, trim and place a video reference",
    "summary": "Package a short silent frame sequence for tracing, tracking or scene reference.",
    "difficulty": "Intermediate",
    "minutes": 8,
    "intro": [
      "Open Window → Tracking → Reference / analyze → Import local reference. Import video at current frame decodes a bounded local segment through FFmpeg and packages normalized silent PNG frames.",
      "The original movie container is not embedded. A saved project reopens from its packaged frames without decoding the original again. Audio from the movie is not imported by this workflow."
    ],
    "options": [
      {
        "name": "Source In",
        "default": "0 seconds",
        "range": "0–86,400 seconds",
        "effect": "Chooses the source movie’s decode start.",
        "source": "apps/editor/src/video_io.rs"
      },
      {
        "name": "Seconds",
        "default": "min(5, 240 ÷ shot fps)",
        "range": "0.05–10 seconds",
        "effect": "Requests a short segment; total normalized frame count must remain at most 240.",
        "source": "apps/editor/src/video_io.rs"
      },
      {
        "name": "Decode rate",
        "default": "min(shot fps, 60)",
        "range": "1–60 fps",
        "effect": "Sets normalized reference sampling rather than changing the shot rate.",
        "source": "apps/editor/src/video_io.rs"
      },
      {
        "name": "Maximum size",
        "default": "960×720",
        "range": "Width 32–1280; height 32–720",
        "effect": "Bounds decoding dimensions while preserving the import’s image sizing rules.",
        "source": "apps/editor/src/video_io.rs"
      },
      {
        "name": "Timeline Start",
        "default": "Current frame at import",
        "range": "Shot frame",
        "effect": "Places the reference’s normalized sequence in the shot.",
        "source": "apps/editor/src/video_io.rs"
      },
      {
        "name": "Reference only (omit in exports)",
        "default": "On",
        "range": "On / Off",
        "effect": "Keeps guide footage out of output. Disable only when footage belongs in the final image.",
        "source": "apps/editor/src/video_io.rs"
      },
      {
        "name": "Source trim",
        "default": "Full imported sequence",
        "range": "Nonempty normalized source interval",
        "effect": "Selects packaged reference frames; changed timing invalidates dependent analysis.",
        "source": "apps/editor/src/video_io.rs"
      }
    ],
    "interactions": [
      "Preparation, analysis and stage previews leave the authored project unchanged until the named Import, Insert, Apply or Bake action.",
      "Completed project edits support Undo; save the project after accepting the result."
    ],
    "steps": [
      {
        "title": "Prepare",
        "body": "Seek the insertion frame, set source start, duration, rate and maximum size, then import the local movie."
      },
      {
        "title": "Place",
        "body": "Select the resulting reference layer. Check active timing and use ordinary transforms to position it against the artwork."
      },
      {
        "title": "Track or draw",
        "body": "Analyze source-image motion in Tracking, or use the footage as a guide. Save the project after a successful import."
      }
    ],
    "sections": [
      {
        "title": "Playback and project size",
        "paragraphs": [
          "The reference is hidden outside its active interval; it does not hold its last frame forever. Reference timing uses the shot’s rational rate against the packaged source sequence. Repeated seeks are deterministic and do not require a live decoder.",
          "Import must fit 240 frames and the 64 MiB packaged-reference frame budget. Source input is bounded to 512 MiB and decoding has a 60-second deadline. Lower dimensions, shorten the interval or reduce decode rate if the report exceeds a budget."
        ]
      },
      {
        "title": "Reference versus output",
        "paragraphs": [
          "Reference only is an authored policy, not merely an overlay toggle. It excludes the footage from exports while leaving it visible for editing. Tracking markers and candidate attachment previews are always editor guides. To export an attachment, bake its accepted motion; to include the footage, also disable Reference only."
        ]
      }
    ],
    "pitfalls": [
      {
        "problem": "Video imports but there is no sound.",
        "solution": "This reference importer is silent. Import the sound separately through Audio clips if it is needed."
      },
      {
        "problem": "The tracked motion no longer matches after trimming.",
        "solution": "Reference timing changes invalidate analysis. Reanalyze and rebake the affected interval."
      }
    ],
    "demo": null,
    "exampleProject": null,
    "limits": [
      "FFmpeg is required for initial movie import. Supported codecs follow that installation.",
      "This is a short normalized reference sequence, not a general nonlinear video editor or unlimited movie streaming layer."
    ],
    "related": [
      "point-tracking",
      "region-tracking",
      "tracking-review-bake",
      "audio-clips"
    ],
    "sourceFiles": [
      "apps/editor/src/video_io.rs",
      "apps/editor/src/ui/tracking_ui.rs",
      "docs/architecture/video-tracking.md"
    ],
    "screen": "tracking"
  },
  {
    "id": "point-tracking",
    "kind": "reference",
    "chapter": "scene",
    "title": "Track a point in reference footage",
    "summary": "Analyze a textured patch as translation, then keep measurements separate from accepted animation.",
    "difficulty": "Intermediate",
    "minutes": 8,
    "intro": [
      "Import a short video reference, then open Window → Tracking → Reference / analyze. Point / translation measures the X/Y motion of one textured patch. It does not estimate rotation, scale, perspective or a 3D camera.",
      "Analysis runs forward and backward from the current seed frame and creates a Pending review. It leaves artwork motion unchanged. Work in Animate, with the seed frame inside the chosen range."
    ],
    "options": [
      {
        "name": "Model",
        "default": "Point / translation",
        "range": "Point / translation; other models available",
        "effect": "Selects fixed-patch translation analysis.",
        "source": "apps/editor/src/ui/tracking_ui.rs"
      },
      {
        "name": "Analysis In / Out",
        "default": "Reference active interval, otherwise shot range",
        "range": "[In, Out) inside the reference",
        "effect": "Bounds the integer frames to analyze.",
        "source": "apps/editor/src/ui/tracking_ui.rs"
      },
      {
        "name": "Seed X / Y",
        "default": "Reference image center, or selected draft seed",
        "range": "Source-image pixels",
        "effect": "Locates the patch before stage placement and camera projection.",
        "source": "apps/editor/src/ui/tracking_ui.rs"
      },
      {
        "name": "Patch radius",
        "default": "8 pixels",
        "range": "4–16 pixels",
        "effect": "Controls the sampled patch area; more area can add texture or mix independently moving objects.",
        "source": "apps/editor/src/ui/tracking_ui.rs"
      },
      {
        "name": "Search radius",
        "default": "24 pixels",
        "range": "2–64 pixels",
        "effect": "Bounds per-step displacement search; it is not a guarantee of recovery after a lost target.",
        "source": "apps/editor/src/ui/tracking_ui.rs"
      },
      {
        "name": "Acceptance threshold",
        "default": "0.85",
        "range": "UI 0.6–1.0; correlation scores −1…1",
        "effect": "Bulk-accepts eligible Pending samples above this score without overriding explicit rejection.",
        "source": "apps/editor/src/ui/tracking_ui.rs"
      }
    ],
    "interactions": [
      "Setup changes defaults; Animate edits use supported current-frame channels and the visible Auto-key policy.",
      "Analysis and candidate previews do not author motion. Apply or Bake is a deliberate undoable operation."
    ],
    "steps": [
      {
        "title": "Choose a seed",
        "body": "Pick a unique high-contrast detail visible across the range. Use Pick seed on reference in canvas, or type source-pixel coordinates; Escape cancels picking."
      },
      {
        "title": "Analyze",
        "body": "Choose the interval and Analyze from current frame. Cancel job stops the worker without writing artwork keys."
      },
      {
        "title": "Review",
        "body": "Open Review / bake, inspect low scores and drift, correct samples and explicitly accept the interval before attaching a target."
      }
    ],
    "sections": [
      {
        "title": "Source pixels versus canvas pixels",
        "paragraphs": [
          "The seed is expressed in the normalized reference image, even if that layer is moved, scaled, warped or camera-projected. The stage picker performs the coordinate conversion. A source point near an image boundary can leave too little room for the patch/search and fail.",
          "The tracker compares grayscale texture. Repeated patterns, flat color, blur, sudden motion, illumination changes and occlusion can create plausible wrong matches. A high score is similarity evidence, not semantic identification of the intended object."
        ]
      },
      {
        "title": "Saving and timing",
        "paragraphs": [
          "Successful drafts and their review decisions are authored project data, saved with packaged reference frames. A result completed while another tab is active waits for its originating project. Changing reference timing, decoded inventory or shot rate invalidates related analysis; changing placement can instead require attachment rebaking."
        ]
      }
    ],
    "pitfalls": [
      {
        "problem": "The patch follows a neighboring pattern.",
        "solution": "Choose a more distinctive patch, shorten the range, correct the review, or switch to a region model when rotation/scale matters."
      },
      {
        "problem": "The stage moves but the target does not export.",
        "solution": "Analysis and stage attachment preview are separate from authored keys. Complete accepted-motion baking."
      }
    ],
    "demo": null,
    "exampleProject": null,
    "limits": [
      "At most 240 packaged reference frames; point tracking only measures translation.",
      "This is not full object recognition, a deformation tracker, automatic occlusion reconstruction or camera solving."
    ],
    "related": [
      "video-reference",
      "region-tracking",
      "tracking-review-bake"
    ],
    "sourceFiles": [
      "apps/editor/src/ui/tracking_ui.rs",
      "apps/editor/src/video_io.rs",
      "docs/architecture/video-tracking.md"
    ],
    "screen": "tracking"
  },
  {
    "id": "region-tracking",
    "kind": "reference",
    "chapter": "scene",
    "title": "Track rotation, scale or a planar surface",
    "summary": "Choose a coherent region and inspect transform diagnostics before accepting its motion.",
    "difficulty": "Advanced",
    "minutes": 8,
    "intro": [
      "Window → Tracking offers Position / rotation / scale and Planar surface alongside Point / translation. Similarity measures a rigid region’s center, angle and uniform scale. Planar estimates a perspective quad on one plane.",
      "Use a region on one material surface. A rectangle spanning a moving character and its background cannot be represented by one coherent transform. These models track image motion; they do not reconstruct depth or 3D camera motion."
    ],
    "options": [
      {
        "name": "Model",
        "default": "Point / translation until changed",
        "range": "Position / rotation / scale / Planar surface",
        "effect": "Similarity bakes transform channels; Planar bakes four perspective corners.",
        "source": "apps/editor/src/ui/tracking_ui.rs"
      },
      {
        "name": "Region width / height",
        "default": "112×72 pixels",
        "range": "32–1024 pixels, subject to image bounds",
        "effect": "Spreads features across the seed region. Keep the region within the image and at least 20 pixels away from its edges.",
        "source": "apps/editor/src/ui/tracking_ui.rs"
      },
      {
        "name": "Seed",
        "default": "Reference center or draft seed",
        "range": "Source-image pixels",
        "effect": "Centers the region at the chosen current frame.",
        "source": "apps/editor/src/ui/tracking_ui.rs"
      },
      {
        "name": "Search radius",
        "default": "24 pixels",
        "range": "2–64 pixels",
        "effect": "Rejects excessive local displacement; larger values do not provide global redetection.",
        "source": "apps/editor/src/ui/tracking_ui.rs"
      },
      {
        "name": "Patch radius",
        "default": "8 pixels",
        "range": "Point mode only",
        "effect": "Does not change the region model’s internal feature-patch settings.",
        "source": "apps/editor/src/ui/tracking_ui.rs"
      },
      {
        "name": "Analysis deadline",
        "default": "120 seconds",
        "range": "Bounded job",
        "effect": "Reports a work-limit failure; shorten or simplify the analysis rather than accepting partial invented motion.",
        "source": "apps/editor/src/ui/tracking_ui.rs"
      }
    ],
    "interactions": [
      "Setup changes defaults; Animate edits use supported current-frame channels and the visible Auto-key policy.",
      "Analysis and candidate previews do not author motion. Apply or Bake is a deliberate undoable operation."
    ],
    "steps": [
      {
        "title": "Frame the region",
        "body": "Seek a clear seed frame. Select the intended model, pick the region center and size it around textured points distributed across the same surface."
      },
      {
        "title": "Analyze",
        "body": "Choose a short [In, Out) interval and Analyze from current frame. Inspect diagnostics once the Pending draft is ready."
      },
      {
        "title": "Inspect a gap",
        "body": "Seek an Uncertain or Occluded frame. Compare its footprint with visible evidence before correcting and accepting it."
      }
    ],
    "sections": [
      {
        "title": "Reading diagnostics",
        "paragraphs": [
          "Region rows show Tracked, Uncertain or Occluded, feature/inlier counts and fit RMS in source pixels. The correlation score remains −1…1, rather than a percentage confidence. A good score with too little coherent geometry is not enough.",
          "When a reliable solve is missing, the previous good footprint is displayed as a correction starting point. It is not measured motion behind an occluder. Uncertain/occluded samples require correction before acceptance even with a low threshold."
        ]
      },
      {
        "title": "Choosing a model",
        "paragraphs": [
          "Similarity is appropriate for turning/scaling motion representable without shear or reflection. Planar handles perspective changes of a flat surface and requires an eligible vector, image or paint target for attachment. Deforming cloth, faces, glass reflections, strong blur and long occlusion can defeat both.",
          "The solver uses a bounded set of up to 48 features and robust fitting. Abrupt motion outside local alignment limits requires a new segment or manual review, rather than relying on increased search radius to find an unrelated location."
        ]
      }
    ],
    "pitfalls": [
      {
        "problem": "The outline looks stable through a fully hidden interval.",
        "solution": "That may be the retained previous footprint. Correct from justified evidence or exclude the interval; do not treat it as automatic hidden motion recovery."
      },
      {
        "problem": "A region fails immediately.",
        "solution": "Increase useful texture, keep it inside edge margins and avoid multiple independently moving surfaces."
      }
    ],
    "demo": null,
    "exampleProject": "tr1-surface-studio.riglab",
    "limits": [
      "The same 240-frame packaged reference limit applies. Region work has its own bounded analysis budget.",
      "Planar homography is 2D perspective tracking, not a 3D model, mesh solve or articulated body tracker."
    ],
    "related": [
      "point-tracking",
      "tracking-review-bake",
      "video-reference"
    ],
    "sourceFiles": [
      "apps/editor/src/ui/tracking_ui.rs",
      "apps/editor/src/region_tracker.rs",
      "docs/ui/tracking-expansion.md"
    ],
    "screen": "tracking"
  },
  {
    "id": "tracking-review-bake",
    "kind": "guide",
    "chapter": "scene",
    "title": "Review, correct and bake tracked attachments",
    "summary": "Turn accepted measurements into ordinary editable channels with an explicit candidate preview.",
    "difficulty": "Advanced",
    "minutes": 15,
    "intro": [
      "Open Window → Tracking → Review / bake. Step 1 / Review samples handles evidence and corrections; Step 2 / Attach / bake handles target motion. Every integer frame in the bake interval needs an Accepted sample.",
      "Review decisions are saved project data. Preview accepted attachment is a temporary stage candidate. Bake accepted motion to keys writes the candidate as one Undo step, independent of merely viewing it."
    ],
    "options": [
      {
        "name": "Sample status",
        "default": "Pending after analysis or correction",
        "range": "Pending / Accepted / Rejected",
        "effect": "Tracks explicit review; bulk acceptance preserves deliberate rejections.",
        "source": "apps/editor/src/ui/tracking_ui.rs"
      },
      {
        "name": "Acceptance threshold",
        "default": "0.85",
        "range": "0.6–1.0 in the UI",
        "effect": "Accept pending above threshold considers eligible samples only.",
        "source": "apps/editor/src/ui/tracking_ui.rs"
      },
      {
        "name": "Correction",
        "default": "Analyzed center/transform",
        "range": "Center; similarity rotation/scale; planar corners",
        "effect": "Moves the reviewed footprint without replacing original diagnostic scores.",
        "source": "apps/editor/src/ui/tracking_ui.rs"
      },
      {
        "name": "Preserve target offset at bake In",
        "default": "On for a new draft",
        "range": "On / Off",
        "effect": "Retains the target’s initial relationship to the surface; Off fits its origin/rectangle to the reviewed motion.",
        "source": "apps/editor/src/ui/tracking_ui.rs"
      },
      {
        "name": "Extra offset",
        "default": "0, 0 pixels",
        "range": "Target-parent coordinates",
        "effect": "Adds a placement offset to the attachment.",
        "source": "apps/editor/src/ui/tracking_ui.rs"
      },
      {
        "name": "Bake range",
        "default": "Selected draft interval",
        "range": "1–240 integer frames, [In, Out)",
        "effect": "Upserts ordinary keys within the interval and preserves keys outside it.",
        "source": "apps/editor/src/ui/tracking_ui.rs"
      }
    ],
    "interactions": [
      "Setup changes defaults; Animate edits use supported current-frame channels and the visible Auto-key policy.",
      "Analysis and candidate previews do not author motion. Apply or Bake is a deliberate undoable operation."
    ],
    "steps": [
      {
        "title": "Review every gap",
        "body": "Seek using the confidence plot or Previous/Next. Correct center, similarity angle/scale, or planar corners. Every successful correction returns to Pending; explicitly accept it."
      },
      {
        "title": "Choose an eligible target",
        "body": "Select an unlocked, unbound target outside the reference. Use an enclosing group for a character’s similarity motion. Planar requires one vector shape, image or paint layer."
      },
      {
        "title": "Preview and bake",
        "body": "Set offset and interval, Preview accepted attachment, then seek/play. Stop preview restores authored motion. Bake accepted motion to keys commits and Save preserves it."
      }
    ],
    "sections": [
      {
        "title": "Correcting perspective",
        "paragraphs": [
          "Planar corner order is upper left, upper right, lower right, lower left. Keep a convex clockwise quad inside the source image; crossed or collapsed corners reject. Canvas corner picking maps back to source pixels; Escape cancels picking. Original feature/occlusion diagnostics remain visible after corrections."
        ]
      },
      {
        "title": "What baking writes",
        "paragraphs": [
          "Point writes Position. Similarity writes Position, Rotation and Scale. Planar creates a perspective warp if needed and writes four corner channels. The baker evaluates reference placement, parent transforms, camera roll/zoom and depth per frame. Ordinary channels remain editable after baking.",
          "Disable conflicting action/procedural position drivers first. Arbitrary shear/reflection cannot fit similarity channels. A bound shape usually needs an unbound attachment wrapper. Moving reference placement, camera/depth or target geometry afterward can require another bake."
        ]
      },
      {
        "title": "Saving and sharing",
        "paragraphs": [
          "Editing the document or changing draft/range invalidates a candidate preview. Export uses authored channels, so preview must be baked. Save/recovery retains review diagnostics, corrections and acceptance. Export review CSV shares measurements; model-specific region columns include transforms/corners."
        ]
      }
    ],
    "pitfalls": [
      {
        "problem": "Bake reports a gap.",
        "solution": "Accept or correct each integer sample in the requested range, or narrow the range to a fully reviewed segment."
      },
      {
        "problem": "The export contains no tracked motion.",
        "solution": "A stage preview does not export. Bake its accepted motion to ordinary channels first."
      }
    ],
    "demo": null,
    "exampleProject": "tr1-surface-studio.riglab",
    "limits": [
      "No automatic gap interpolation or unsupported hidden-motion reconstruction.",
      "Baking is revision/context checked and may reject incompatible transforms, bindings or deformer dependencies."
    ],
    "related": [
      "region-tracking",
      "point-tracking",
      "procedural-deformers",
      "layer-transforms"
    ],
    "sourceFiles": [
      "apps/editor/src/ui/tracking_ui.rs",
      "crates/scene-core/src/editing/tracking_edit.rs",
      "docs/ui/tracking-expansion.md"
    ],
    "screen": "tracking"
  },
  {
    "id": "camera",
    "kind": "reference",
    "chapter": "scene",
    "title": "Camera pan, zoom, roll and distance",
    "summary": "Compose the shot through a project camera while keeping the drawing workspace independent.",
    "difficulty": "Intermediate",
    "minutes": 8,
    "intro": [
      "Open Window → Camera / 3D → Camera / depth. Enable camera in this project to make camera projection part of the authored shot. Setup edits defaults and displays the world; Animate samples camera keys.",
      "Camera view is a viewport choice. World edit view hides projection while editing, but animated exports still use the enabled project camera. Camera motion is separate from ordinary canvas panning and zooming."
    ],
    "options": [
      {
        "name": "Enable camera in this project",
        "default": "Off in a new 2D project",
        "range": "On / Off",
        "effect": "Enables authored projection and camera channels.",
        "source": "apps/editor/src/ui/scene_ui.rs"
      },
      {
        "name": "Pan",
        "default": "0, 0 pixels",
        "range": "XY position",
        "effect": "Moves the framing through scene coordinates; different depths produce parallax.",
        "source": "apps/editor/src/ui/scene_ui.rs"
      },
      {
        "name": "Zoom",
        "default": "1×",
        "range": "0.05–20×",
        "effect": "Magnifies projection without changing the artwork’s own transform.",
        "source": "apps/editor/src/ui/scene_ui.rs"
      },
      {
        "name": "Roll",
        "default": "0°",
        "range": "−36,000…36,000° in the UI",
        "effect": "Rotates the image plane around the viewing axis.",
        "source": "apps/editor/src/ui/scene_ui.rs"
      },
      {
        "name": "Distance",
        "default": "1,000 scene units",
        "range": "100–10,000",
        "effect": "Changes perspective and parallax rather than orbiting the view.",
        "source": "apps/editor/src/ui/scene_ui.rs"
      },
      {
        "name": "Camera view",
        "default": "On in Animate",
        "range": "On / Off",
        "effect": "Switches projected preview and flat World editing; it does not change output settings.",
        "source": "apps/editor/src/ui/scene_ui.rs"
      },
      {
        "name": "Drag canvas to pan camera",
        "default": "Off",
        "range": "On / Off in Animate",
        "effect": "Makes the camera drag gesture author Pan using the current key policy.",
        "source": "apps/editor/src/ui/scene_ui.rs"
      },
      {
        "name": "Key camera at this frame",
        "default": "Explicit action",
        "range": "Pan / Zoom / Roll / Distance",
        "effect": "Keys all four channels together as one history transaction.",
        "source": "apps/editor/src/ui/scene_ui.rs"
      }
    ],
    "interactions": [
      "Setup changes defaults; Animate edits use supported current-frame channels and the visible Auto-key policy.",
      "Analysis and candidate previews do not author motion. Apply or Bake is a deliberate undoable operation."
    ],
    "steps": [
      {
        "title": "Compose in Setup",
        "body": "Enable the camera and set neutral defaults. Place root planes and ensure clips/masks are contained inside appropriate plane groups."
      },
      {
        "title": "Animate",
        "body": "Switch to Animate and Camera view. Read Auto-key, seek, then edit pan/zoom/roll/distance or explicitly key all camera properties."
      },
      {
        "title": "Refine",
        "body": "Use Timeline and Motion Graph for camera easing. Return to World view for bone, point and deformer editing, then review in Camera view."
      }
    ],
    "sections": [
      {
        "title": "Distance and direction",
        "paragraphs": [
          "Positive depth is farther away. The camera looks along positive Z; roll rotates the image, while pan translates its center. There are no camera yaw/pitch/orbit channels. Current 3D scene support supplies X/Y rotation on root artwork planes and geometry instead.",
          "Layer Move/Rotate/Scale supports camera-aware placement, but a nearly edge-on plane can make inversion ill-conditioned. World view remains the reliable drawing/rigging space."
        ]
      },
      {
        "title": "History and output",
        "paragraphs": [
          "Setup camera changes are ordinary undoable project edits. Animate edits use supported current-frame channels and Auto-key; explicit Key camera creates keys even when automatic creation is off. Dragging groups changes into one edit. Saves, recovery and queue snapshots retain authored camera settings; viewer navigation is separate."
        ]
      }
    ],
    "pitfalls": [
      {
        "problem": "I panned the canvas but the export framing stayed unchanged.",
        "solution": "Use Camera / depth Pan or enable Drag canvas to pan camera in Animate. Ordinary viewport navigation is not a camera edit."
      },
      {
        "problem": "Projection reports a plane crossing its limit.",
        "solution": "Move the plane farther away or increase distance; the legacy camera requires distance + depth to be at least 10."
      }
    ],
    "demo": "camera",
    "exampleProject": null,
    "limits": [
      "No camera orbit/yaw/pitch or lens-distortion solve. Use root-plane X/Y rotation for the available 3D scene workflow.",
      "A disabled camera and a hidden Camera view are different states; read both before comparing preview and export."
    ],
    "related": [
      "multiplane",
      "spatial-rotation",
      "spatial-focus",
      "curves"
    ],
    "sourceFiles": [
      "apps/editor/src/ui/scene_ui.rs",
      "crates/scene-core/src/scene.rs",
      "docs/architecture/scene-camera.md"
    ],
    "screen": "camera"
  },
  {
    "id": "multiplane",
    "kind": "reference",
    "chapter": "scene",
    "title": "Depth planes and parallax",
    "summary": "Organize a character or background as a root plane, then animate camera travel across depths.",
    "difficulty": "Intermediate",
    "minutes": 8,
    "intro": [
      "Every root-level artwork layer or group owns a plane. All descendants share that plane. Use a root group to keep a character’s artwork, skeleton-driven drawing and internal masks together.",
      "Window → Camera / 3D → Camera / depth → Depth planes lets you choose a root owner or Use selected layer’s plane. Positive Z is farther away; equal depths retain authored layer order."
    ],
    "options": [
      {
        "name": "Depth",
        "default": "0 scene units",
        "range": "Legacy channel −900…10,000; camera clearance also applies",
        "effect": "Moves the complete root plane forward/back in projection.",
        "source": "apps/editor/src/ui/scene_ui.rs"
      },
      {
        "name": "Keep size at neutral camera",
        "default": "On",
        "range": "On / Off",
        "effect": "Compensates depth scaling at pan 0, zoom 1, roll 0, distance 1,000; camera travel still creates parallax.",
        "source": "apps/editor/src/ui/scene_ui.rs"
      },
      {
        "name": "Draw distant planes first",
        "default": "On",
        "range": "On / Off",
        "effect": "Uses sampled depth ordering without rearranging the Layers tree. Keep enabled for the depth renderer.",
        "source": "apps/editor/src/ui/scene_ui.rs"
      },
      {
        "name": "Use selected layer’s plane",
        "default": "Resolves the selected root ancestor",
        "range": "Existing root owners",
        "effect": "Selects the controlling plane rather than giving every child an independent depth.",
        "source": "apps/editor/src/ui/scene_ui.rs"
      },
      {
        "name": "Animate depth",
        "default": "Setup default until keyed",
        "range": "Current-frame Layer Depth channel",
        "effect": "Moves a whole plane over time with Auto-key or explicit channel keys.",
        "source": "apps/editor/src/ui/scene_ui.rs"
      }
    ],
    "interactions": [
      "Setup changes defaults; Animate edits use supported current-frame channels and the visible Auto-key policy.",
      "Analysis and candidate previews do not author motion. Apply or Bake is a deliberate undoable operation."
    ],
    "steps": [
      {
        "title": "Group by plane",
        "body": "Put foreground, character and background in separate root groups. Keep masks/clips and boolean dependencies internal to the group they affect."
      },
      {
        "title": "Set depth",
        "body": "Assign positive depth to background and nearer depth to foreground. Leave Keep size on when preserving the neutral layout is useful."
      },
      {
        "title": "Test parallax",
        "body": "Enable the project camera, switch to Animate / Camera view and animate Pan. Near and far planes now travel at different apparent rates."
      }
    ],
    "sections": [
      {
        "title": "Size compensation",
        "paragraphs": [
          "Keep size is calibrated to the neutral camera rather than every sampled camera distance. Changing distance, zoom or plane depth can still alter apparent size. With it off, farther artwork shrinks through perspective directly.",
          "Depth sorting changes rendering order, not the editable hierarchy. Ties are stable. Do not drag Layers rows expecting that to override unequal projected depths."
        ]
      },
      {
        "title": "Hierarchy boundaries",
        "paragraphs": [
          "Configured planes must remain root-owned. Remove their depth/spatial configuration before reparenting inside another plane. Descendant clips and masks remain 2D within the plane. Independent root clips/masks require grouping before camera use.",
          "For SC1 tilt and geometry, root ownership also defines a 3D surface boundary. Root planes use Normal blending; put Multiply/Screen/Overlay compositing inside a plane group. Save a full project to preserve the entire depth scene."
        ]
      }
    ],
    "pitfalls": [
      {
        "problem": "A child depth control affects the whole character.",
        "solution": "Its root ancestor owns the plane. Split independent elements into separate root groups when they truly need distinct depths."
      },
      {
        "problem": "Parallax seems absent.",
        "solution": "Enable the camera and use Animate / Camera view; then pan the camera rather than the viewport."
      }
    ],
    "demo": "parallax",
    "exampleProject": null,
    "limits": [
      "This is root-plane depth, not hierarchical 3D transforms or 3D bone skinning.",
      "Legacy nonspatial projection requires camera distance + plane depth ≥10; SC1 also applies near/far clipping."
    ],
    "related": [
      "camera",
      "spatial-rotation",
      "spatial-focus",
      "masking-blending"
    ],
    "sourceFiles": [
      "apps/editor/src/ui/scene_ui.rs",
      "crates/scene-core/src/scene.rs",
      "docs/architecture/scene-camera.md"
    ],
    "screen": "camera"
  },
  {
    "id": "spatial-rotation",
    "kind": "guide",
    "chapter": "scene",
    "title": "Rotate artwork in 3D space",
    "summary": "Tilt a complete root artwork plane on X/Y, while keeping its internal drawing and rig workflow 2D.",
    "difficulty": "Advanced",
    "minutes": 12,
    "intro": [
      "Current Rig Lab supports actual X/Y rotation of root artwork planes through Window → Camera / 3D → 3D scene → Transform. Enable 3D scene, choose a root plane and Add X/Y rotation controls.",
      "This turns a flat rendered plane in perspective. It does not automatically create unseen side/back character drawings or turn a 2D skeleton into a 3D skeleton. An enclosing root group keeps a character’s internal artwork and rig together."
    ],
    "options": [
      {
        "name": "Rotation X / Y",
        "default": "0°, 0°",
        "range": "−36,000…36,000° in the UI",
        "effect": "Tilts the complete plane; Animate uses angle channels and Auto-key.",
        "source": "apps/editor/src/ui/spatial_ui.rs"
      },
      {
        "name": "Pivot XY",
        "default": "Selected plane bounds center; canvas center fallback",
        "range": "Scene coordinates",
        "effect": "Sets the static hinge for tilt. It is a Setup setting, not an animated pivot channel.",
        "source": "apps/editor/src/ui/spatial_ui.rs"
      },
      {
        "name": "Depth Z",
        "default": "0 unless already configured",
        "range": "−900…10,000 scene units in UI",
        "effect": "Uses the ordinary plane-depth channel.",
        "source": "apps/editor/src/ui/spatial_ui.rs"
      },
      {
        "name": "Scale Z",
        "default": "1×",
        "range": "0.001–1000×",
        "effect": "Scales geometry depth; a flat plane has no modeled thickness.",
        "source": "apps/editor/src/ui/spatial_ui.rs"
      },
      {
        "name": "Show both sides of artwork",
        "default": "On",
        "range": "On / Off",
        "effect": "Shows or culls the back side of a flat artwork surface.",
        "source": "apps/editor/src/ui/spatial_ui.rs"
      },
      {
        "name": "Key X/Y rotation at this frame",
        "default": "Explicit action",
        "range": "Both angle channels",
        "effect": "Writes both current tilt angles as one transaction.",
        "source": "apps/editor/src/ui/spatial_ui.rs"
      },
      {
        "name": "Position XY / Z rotation / XY scale",
        "default": "Ordinary layer transform",
        "range": "Existing transform channels",
        "effect": "Combines 2D layer transforms with root-plane tilt.",
        "source": "apps/editor/src/ui/spatial_ui.rs"
      }
    ],
    "interactions": [
      "Setup edits defaults; Animate uses supported current-frame keys and the visible Auto-key policy.",
      "Explicit key/insert operations and completed drags support Undo. Save the project to retain authored settings."
    ],
    "steps": [
      {
        "title": "Create a plane",
        "body": "Place the character or prop inside one root group and enable 3D scene. Use selected layer’s plane to choose its root owner."
      },
      {
        "title": "Set and key tilt",
        "body": "Add controls, set a useful Setup pivot, then switch to Animate / Camera view. Drag the orientation widget or enter degrees. Key X/Y explicitly when needed."
      },
      {
        "title": "Finish the turn",
        "body": "Review side views and the reverse face. Use authored alternate drawings or switches where a flat card no longer communicates the intended volume."
      }
    ],
    "sections": [
      {
        "title": "Turning a character",
        "paragraphs": [
          "For a graphic card turn, rotate the complete root plane and animate roll/depth/scale with the camera as needed. For a drawn character turn, prepare front/three-quarter/profile/back artwork and key switches or captured branches; use correctives for controlled local shape changes.",
          "A perspective quad can reshape a drawing without a spatial pose. Choose it for image-plane distortion or tracked planar attachment. It is not interchangeable with modeled volume. Root-plane X/Y rotation is available now, while arbitrary 3D mesh modeling and 3D bone skinning remain outside the app."
        ]
      },
      {
        "title": "View and precision",
        "paragraphs": [
          "World view keeps ordinary artwork flat for drawing and rigging. Camera view shows perspective and depth clipping; exports use the project camera. The camera’s viewing direction remains positive Z—there are no orbit/yaw/pitch camera channels.",
          "The shared depth prepass runs at native canvas size, up to 2048×2048. Larger delivery dimensions resample that resolved image. Nearly edge-on planes are difficult to pick/invert; return to World view for source edits."
        ]
      }
    ],
    "pitfalls": [
      {
        "problem": "A 90° turn makes the character almost disappear.",
        "solution": "A flat plane has no side volume. Switch to a side drawing or use geometry designed to have volume."
      },
      {
        "problem": "The nested layer cannot own an independent 3D pose.",
        "solution": "Choose its root plane, or reorganize truly separate surfaces as root groups before configuring depth."
      }
    ],
    "demo": "rotation",
    "exampleProject": "sc1-depth-studio.riglab",
    "limits": [
      "At most 64 root spatial poses; no hierarchical 3D transforms or 3D bone skinning.",
      "Independent root planes use Normal blending. Keep masks and other blends inside a plane group."
    ],
    "related": [
      "camera",
      "multiplane",
      "switches",
      "smart-bone-correctives",
      "geometry-3d"
    ],
    "sourceFiles": [
      "apps/editor/src/ui/spatial_ui.rs",
      "crates/scene-core/src/spatial.rs",
      "docs/ui/spatial-scenes.md"
    ],
    "screen": "3d"
  },
  {
    "id": "geometry-3d",
    "kind": "reference",
    "chapter": "scene",
    "title": "Cubes, solid materials and OBJ review",
    "summary": "Add a bounded solid model, inspect its source conversion, and animate its root transform.",
    "difficulty": "Advanced",
    "minutes": 8,
    "intro": [
      "Window → Camera / 3D → 3D scene → Geometry offers Add cube and Preview OBJ geometry. A cube or inserted OBJ receives its own root group, pose and depth entry in one Undo step.",
      "This is an object placement and flat-shaded material workflow. There is no editable 3D topology modeler, UV painter or 3D skeleton in the editor."
    ],
    "options": [
      {
        "name": "Add cube",
        "default": "120 scene units per side",
        "range": "Fixed UI creation size",
        "effect": "Creates a centered solid cube with pose controls.",
        "source": "apps/editor/src/ui/spatial_ui.rs"
      },
      {
        "name": "Import fit size",
        "default": "160 scene units",
        "range": "1–2000",
        "effect": "Centers imported geometry and fits its longest side to this size.",
        "source": "apps/editor/src/ui/spatial_ui.rs"
      },
      {
        "name": "Convert OBJ Y-up to canvas Y-down",
        "default": "On",
        "range": "On / Off",
        "effect": "Converts source coordinates and corrects winding consistently.",
        "source": "apps/editor/src/ui/spatial_ui.rs"
      },
      {
        "name": "Material color",
        "default": "Teal for a new cube: RGB 0.08, 0.65, 0.57",
        "range": "Solid color",
        "effect": "Uses one flat-shaded material with fixed lighting; texture/MTL materials are not loaded.",
        "source": "apps/editor/src/ui/spatial_ui.rs"
      },
      {
        "name": "Show back faces",
        "default": "Off for cube geometry",
        "range": "On / Off",
        "effect": "Controls geometry back-face rendering separately from artwork-plane sidedness.",
        "source": "apps/editor/src/ui/spatial_ui.rs"
      },
      {
        "name": "Group opacity",
        "default": "1",
        "range": "0–1",
        "effect": "Fades the model’s nearest visible surface; it does not create physically transparent glass.",
        "source": "apps/editor/src/ui/spatial_ui.rs"
      },
      {
        "name": "Original source",
        "default": "Retained for imported OBJ",
        "range": "Read-only / save copy",
        "effect": "Preserves byte-for-byte provenance alongside normalized geometry.",
        "source": "apps/editor/src/ui/spatial_ui.rs"
      }
    ],
    "interactions": [
      "Setup edits defaults; Animate uses supported current-frame keys and the visible Auto-key policy.",
      "Explicit key/insert operations and completed drags support Undo. Save the project to retain authored settings."
    ],
    "steps": [
      {
        "title": "Prepare",
        "body": "Use Add cube, or choose import fit/axis settings and Preview OBJ geometry. Preparing a review does not change the project."
      },
      {
        "title": "Review",
        "body": "Inspect the shaded thumbnail, vertex/triangle counts, original bounds and conversion notes. Changing fit/axis settings rebuilds review from its original byte snapshot."
      },
      {
        "title": "Insert and animate",
        "body": "Insert reviewed geometry, then use Transform for root placement/tilt and Timeline for keys. Discard review cancels the import candidate."
      }
    ],
    "sections": [
      {
        "title": "Supported OBJ subset",
        "paragraphs": [
          "UTF-8 geometry-only OBJ accepts triangles and convex planar quads, positive/negative indices and references to previously declared vertices. Object/group records merge into one imported object. Valid normal/UV references are checked, but rendering calculates flat normals and uses solid material.",
          "External material libraries, usemtl, textures, freeform surfaces and larger polygons require conversion. The importer rejects unsupported appearance rather than silently pretending to reproduce it."
        ]
      },
      {
        "title": "Scene integration",
        "paragraphs": [
          "Geometry uses the shared camera, depth intersections, near/far clipping and focus. Its root group supports ordinary transform channels, visibility, copy and delete; Undo restores exact geometry/resources. Full project saves preserve the scene.",
          "Root geometry has no general 2D filter/mask stack, PBR materials, editable lights, cast shadows, refraction or smooth normals. Geometry imports are session reviews until Insert, so save the authored project after insertion."
        ]
      }
    ],
    "pitfalls": [
      {
        "problem": "An OBJ with textures is rejected.",
        "solution": "Export geometry-only triangles/convex planar quads and remove external material references, then choose a solid material in the editor."
      },
      {
        "problem": "A large model loses detail in high-resolution delivery.",
        "solution": "The current depth prepass is limited to the native canvas, up to 2048×2048; larger exports resample it."
      }
    ],
    "demo": null,
    "exampleProject": "sc1-depth-studio.riglab",
    "limits": [
      "OBJ source ≤2 MiB, 4096 vertices / 8192 triangles per object; 16 geometry objects and 16,384 triangles per scene.",
      "At most four visible transparent/compositing fragments may overlap a depth sample; excessive work is reported as a budget error."
    ],
    "related": [
      "spatial-rotation",
      "spatial-focus",
      "camera",
      "asset-import-review"
    ],
    "sourceFiles": [
      "apps/editor/src/ui/spatial_ui.rs",
      "apps/editor/src/obj_import.rs",
      "crates/scene-core/src/spatial.rs",
      "docs/ui/spatial-scenes.md"
    ],
    "screen": "3d"
  },
  {
    "id": "spatial-focus",
    "kind": "reference",
    "chapter": "scene",
    "title": "Depth of field, focus picking and clipping",
    "summary": "Animate a bounded focus pull and keep geometry inside the visible camera interval.",
    "difficulty": "Advanced",
    "minutes": 8,
    "intro": [
      "Enable a 3D scene, then open Window → Camera / 3D → 3D scene → Focus / clip. These controls operate on camera-distance surfaces resolved by the depth renderer.",
      "Depth of field is a bounded post-process approximation. It can help separate layers, but it does not reproduce physical lens bokeh or recover unseen surfaces."
    ],
    "options": [
      {
        "name": "Depth of field",
        "default": "Off",
        "range": "On / Off",
        "effect": "Enables focus-dependent blur after depth resolution.",
        "source": "apps/editor/src/ui/spatial_ui.rs"
      },
      {
        "name": "Focus distance",
        "default": "1000 scene units",
        "range": "1–30,000",
        "effect": "Chooses camera distance that remains sharp.",
        "source": "apps/editor/src/ui/spatial_ui.rs"
      },
      {
        "name": "Aperture blur",
        "default": "0 native-canvas pixels",
        "range": "0–64; resulting blur capped at 24 pixels",
        "effect": "Increases softness away from focus; zero remains sharp.",
        "source": "apps/editor/src/ui/spatial_ui.rs"
      },
      {
        "name": "Near clip",
        "default": "10 scene units",
        "range": "1–1000",
        "effect": "Clips surfaces too close to the camera before projection.",
        "source": "apps/editor/src/ui/spatial_ui.rs"
      },
      {
        "name": "Far clip",
        "default": "20,000 scene units",
        "range": "2–30,000; must exceed Near by more than 1",
        "effect": "Clips distant surfaces before projection.",
        "source": "apps/editor/src/ui/spatial_ui.rs"
      },
      {
        "name": "Pick focus on visible surface",
        "default": "Off until invoked",
        "range": "Animate / Camera view",
        "effect": "Clicks visible surface depth and creates an explicit focus key; Escape cancels.",
        "source": "apps/editor/src/ui/spatial_ui.rs"
      },
      {
        "name": "Key focus / aperture",
        "default": "Explicit action",
        "range": "Both scalar channels",
        "effect": "Keys current focus and aperture together.",
        "source": "apps/editor/src/ui/spatial_ui.rs"
      }
    ],
    "interactions": [
      "Setup edits defaults; Animate uses supported current-frame keys and the visible Auto-key policy.",
      "Explicit key/insert operations and completed drags support Undo. Save the project to retain authored settings."
    ],
    "steps": [
      {
        "title": "Set the scene",
        "body": "Separate root planes or geometry by depth, enable the camera and switch to Animate / Camera view."
      },
      {
        "title": "Focus",
        "body": "Enable Depth of field, choose a nonzero aperture and Pick focus on visible surface. Seek later and pick another surface to create a focus pull."
      },
      {
        "title": "Inspect edges",
        "body": "Play through occlusions and inspect clipped surfaces. Adjust aperture or staging when depth-edge artifacts become distracting, then export a short test."
      }
    ],
    "sections": [
      {
        "title": "What picking measures",
        "paragraphs": [
          "Focus picking follows the visible surface before blur. A soft halo is not new geometry and does not become a pick target. Click a clear interior point rather than a blurred boundary. Explicit picking creates a normal focus key even when automatic key creation is off.",
          "Setup changes defaults. Animate numeric edits follow Auto-key/current channels; explicit Key focus / aperture writes both. Near/far and depth-of-field enablement are scene settings rather than an automatic camera solver."
        ]
      },
      {
        "title": "Clipping and quality",
        "paragraphs": [
          "Geometry and tilted artwork are clipped before projection, and cut geometry is not capped. A model can appear open where the near plane slices it. Move the clip plane or model when a closed silhouette is required.",
          "The resolved depth image is shared by preview backends and exports. Enabled 3D rendering forces full effect quality; draft/bypass choices return when disabled. Occlusion and translucent edges may show approximate focus artifacts. Larger exports cannot recover detail beyond the native prepass."
        ]
      }
    ],
    "pitfalls": [
      {
        "problem": "Clicking a blurred halo focuses the wrong plane.",
        "solution": "Pick a visible surface interior; the picker uses preblur geometry."
      },
      {
        "problem": "A clipped cube has no closing face.",
        "solution": "Clipping does not create caps. Change near/far distance or reposition the cube."
      }
    ],
    "demo": null,
    "exampleProject": "sc1-depth-studio.riglab",
    "limits": [
      "Depth of field is not a calibrated physical lens simulation, and blur is capped at 24 native pixels.",
      "Canvas size is bounded to 2048×2048 for the depth prepass; excessive overlap or geometry reports a budget error."
    ],
    "related": [
      "geometry-3d",
      "spatial-rotation",
      "camera",
      "export-images-video"
    ],
    "sourceFiles": [
      "apps/editor/src/ui/spatial_ui.rs",
      "apps/editor/src/spatial_render.rs",
      "crates/scene-core/src/spatial.rs",
      "docs/ui/spatial-scenes.md"
    ],
    "screen": "3d"
  },
  {
    "id": "output-color",
    "kind": "reference",
    "chapter": "delivery",
    "title": "Image formats, profiles and alpha",
    "summary": "Choose tagged PNG or linear EXR deliberately, without mistaking file depth for authoring precision.",
    "difficulty": "Intermediate",
    "minutes": 8,
    "intro": [
      "Open Window → Output settings. Image format and profile are undoable project defaults saved with the document; image-sequence and queue jobs can override them. The default remains PNG8 with untagged sRGB interpretation.",
      "The canvas and normalized image assets remain 8-bit encoded sRGB SDR. E1 effects use linear float intermediates locally, then return to that finished canvas image. Higher-depth output does not recover lost precision or create HDR artwork."
    ],
    "options": [
      {
        "name": "Image format",
        "default": "PNG · 8-bit RGBA",
        "range": "PNG8 / PNG16 / OpenEXR float32",
        "effect": "Chooses sample encoding and extension.",
        "source": "apps/editor/src/ui/color_ui.rs"
      },
      {
        "name": "Profile",
        "default": "sRGB · untagged legacy",
        "range": "Untagged sRGB / Tagged sRGB / Tagged Display P3",
        "effect": "Labels or converts the completed image, rather than changing paints or preview gamut.",
        "source": "apps/editor/src/ui/color_ui.rs"
      },
      {
        "name": "PNG alpha",
        "default": "Straight RGBA",
        "range": "Fixed",
        "effect": "Stores unassociated encoded RGB; fully transparent pixels have zero RGB.",
        "source": "apps/editor/src/ui/color_ui.rs"
      },
      {
        "name": "EXR alpha",
        "default": "Linear premultiplied RGBA",
        "range": "Float32, fixed",
        "effect": "Linearizes and converts RGB, then associates it with alpha for compositing.",
        "source": "apps/editor/src/ui/color_ui.rs"
      },
      {
        "name": "EXR layout",
        "default": "Single part, uncompressed scanlines",
        "range": "Fixed",
        "effect": "Writes full-frame windows, unit pixel aspect and explicit chromaticities.",
        "source": "apps/editor/src/ui/color_ui.rs"
      },
      {
        "name": "MP4 policy",
        "default": "Separate opaque sRGB/BT.709 delivery",
        "range": "Unaffected by image settings",
        "effect": "PNG/P3/EXR options do not change the movie pipeline.",
        "source": "apps/editor/src/ui/color_ui.rs"
      }
    ],
    "interactions": [
      "Setup edits defaults; Animate uses supported current-frame keys and the visible Auto-key policy.",
      "Explicit key/insert operations and completed drags support Undo. Save the project to retain authored settings."
    ],
    "steps": [
      {
        "title": "Choose the destination",
        "body": "Use tagged sRGB PNG for an explicitly identified standard-gamut image. Choose PNG16 or EXR when the receiving workflow requires that encoding."
      },
      {
        "title": "Set defaults",
        "body": "Select format/profile, then save the project. Check per-job overrides before queuing a delivery."
      },
      {
        "title": "Inspect externally",
        "body": "Open the saved output in a compatible color-managed viewer; inspect alpha in a compositor and read output metadata when sharing."
      }
    ],
    "sections": [
      {
        "title": "What the profile does",
        "paragraphs": [
          "Tagged sRGB PNG writes an sRGB identification chunk. Display P3 converts finished sRGB colors to P3 primaries with the sRGB transfer curve and embeds a profile. A color-managed viewer should preserve appearance; selecting P3 does not expand the original artwork’s gamut.",
          "EXR stores linear sRGB or linear P3 with chromaticities. Untagged legacy selection still yields identified linear sRGB for EXR. PNG16 stores converted encoded samples at 16 bits, but the underlying rendered information is still the current canvas precision."
        ]
      },
      {
        "title": "Input is a separate normalization step",
        "paragraphs": [
          "Standalone PNG import supports bounded RGB/grayscale ICC conversion and an accepted CICP subset. Unsupported HDR or unreadable profiles fail with diagnostics rather than silently changing interpretation. Input normalizes to the renderer’s 8-bit sRGB asset format.",
          "Existing embedded PNGs inside SVG and packaged legacy assets have their own established interpretation. Do not assume every container’s metadata follows the standalone PNG conversion path."
        ]
      }
    ],
    "pitfalls": [
      {
        "problem": "The P3 file looks oversaturated in one app.",
        "solution": "Check whether that viewer honors the embedded profile. Compare in a color-managed viewer before changing artwork."
      },
      {
        "problem": "An EXR has no in-app thumbnail.",
        "solution": "Use Open exported frame in an EXR-capable external viewer; the editor does not synthesize a misleading preview."
      }
    ],
    "demo": null,
    "exampleProject": "m8c-color.riglab",
    "limits": [
      "No HDR rendering, wide-gamut authoring, monitor soft proofing, OCIO/ACES or calibrated display-match guarantee.",
      "No EXR import, half-float, compression, AOV layers or deep pixels."
    ],
    "related": [
      "export-images-video",
      "delivery-history",
      "asset-import-review",
      "layer-effects"
    ],
    "sourceFiles": [
      "apps/editor/src/ui/color_ui.rs",
      "crates/scene-core/src/color.rs",
      "docs/architecture/color-formats.md"
    ],
    "screen": "output"
  },
  {
    "id": "delivery-history",
    "kind": "reference",
    "chapter": "delivery",
    "title": "Render queue snapshots and delivery history",
    "summary": "Freeze jobs deliberately, then inspect the saved files independently of the live canvas.",
    "difficulty": "Intermediate",
    "minutes": 8,
    "intro": [
      "Window → Delivery contains Queue and History & output. Queue captures an immutable project snapshot; later artwork, camera or builder changes cannot change that job. A card identifies source project/revision, capture time and unique snapshot ID.",
      "Pending snapshots live only in the current window. Submitting Choose folder & render creates persisted job records, but history stores metadata/outcomes rather than restorable document snapshots."
    ],
    "options": [
      {
        "name": "New job kind",
        "default": "MP4",
        "range": "MP4 / image sequence",
        "effect": "Chooses separate movie or image delivery policies.",
        "source": "apps/editor/src/ui/delivery_ui.rs"
      },
      {
        "name": "Range / dimensions",
        "default": "Current shot and document size",
        "range": "1–10,000 frames; 1–4096 pixels per side",
        "effect": "Captured with each snapshot; MP4 dimensions must also be even.",
        "source": "apps/editor/src/ui/delivery_ui.rs"
      },
      {
        "name": "Pending queue",
        "default": "Empty",
        "range": "Up to 32 snapshots",
        "effect": "Remove pending cards before submission when they are no longer needed.",
        "source": "apps/editor/src/ui/delivery_ui.rs"
      },
      {
        "name": "History filter",
        "default": "All jobs",
        "range": "All / active project / completed / needs attention",
        "effect": "Filters records without changing documents or output.",
        "source": "apps/editor/src/ui/delivery_ui.rs"
      },
      {
        "name": "History search",
        "default": "Empty",
        "range": "Project name / snapshot ID",
        "effect": "Distinguishes similarly named captures.",
        "source": "apps/editor/src/ui/delivery_ui.rs"
      },
      {
        "name": "Refresh",
        "default": "Explicit action",
        "range": "Persisted records from editor windows",
        "effect": "Updates other-window status and output availability.",
        "source": "apps/editor/src/ui/delivery_ui.rs"
      },
      {
        "name": "Check output again",
        "default": "Explicit action",
        "range": "Recorded destination",
        "effect": "Rechecks saved files after a move, deletion or external change.",
        "source": "apps/editor/src/ui/delivery_ui.rs"
      }
    ],
    "interactions": [
      "Setup edits defaults; Animate uses supported current-frame keys and the visible Auto-key policy.",
      "Explicit key/insert operations and completed drags support Undo. Save the project to retain authored settings."
    ],
    "steps": [
      {
        "title": "Capture",
        "body": "Set kind/range/resolution and image overrides where applicable. Add the current project snapshot, then inspect its card before editing further."
      },
      {
        "title": "Render",
        "body": "Choose a new batch destination and render. Editing/project switching can continue while the worker uses captured documents."
      },
      {
        "title": "Review saved output",
        "body": "Select a completed record. Inspect saved PNG thumbnail, open EXR externally, or open the movie in a player. Reveal its folder/manifest when diagnosing a mismatch."
      }
    ],
    "sections": [
      {
        "title": "States and cancellation",
        "paragraphs": [
          "Queued and Rendering describe submitted work; Completed, Failed, Cancelled, Skipped and Interrupted describe outcomes. Cancel retains earlier completed jobs, removes only the active job’s owned partial files and marks later unstarted jobs Skipped. A completed job is not relabeled merely because cancellation arrives later.",
          "Interrupted means an earlier session ended before a terminal result was recorded. Jobs are not automatically resumed or rerendered. Inspect surviving output before preparing a new snapshot."
        ]
      },
      {
        "title": "Review is bounded evidence",
        "paragraphs": [
          "PNG sequence review checks manifest and first/last frames; it does not decode every intermediate image. MP4 checks file/manifest presence and policy, not full decode quality or physical AV sync. A missing output remains an availability error while the historical Completed outcome stays intact.",
          "History reads the newest 200 persisted records plus this window’s records; a 10,000-record scan ceiling reports an error. Persistence errors do not stop rendering. Retry saving history retries this window’s records after correcting the filesystem problem."
        ]
      }
    ],
    "pitfalls": [
      {
        "problem": "My unstarted queue disappeared after restart.",
        "solution": "Pending snapshots are window memory. Submit them before closing; history itself cannot restore snapshots."
      },
      {
        "problem": "Completed output is missing.",
        "solution": "Use Check output again and inspect the recorded path. The editor neither searches for moved files nor recreates deleted output."
      }
    ],
    "demo": null,
    "exampleProject": "ux8-delivery.riglab",
    "limits": [
      "History has no resume, retry-render or rerender-from-snapshot action.",
      "Output previews are visual checks, not calibrated color, HDR or physical sound synchronization proofs."
    ],
    "related": [
      "export-images-video",
      "output-color",
      "project-files"
    ],
    "sourceFiles": [
      "apps/editor/src/ui/delivery_ui.rs",
      "apps/editor/src/delivery.rs",
      "docs/ui/delivery.md"
    ],
    "screen": "delivery"
  },
  {
    "id": "export-images-video",
    "kind": "guide",
    "chapter": "delivery",
    "title": "Export a frame, image sequence or MP4",
    "summary": "Choose a delivery format, freeze the intended shot, and review the actual saved result.",
    "difficulty": "Intermediate",
    "minutes": 12,
    "intro": [
      "Window → Output settings offers Export current frame and Export image sequence. Window → Delivery queues captured snapshots for image sequences or MP4. Exports evaluate authored motion rather than editor handles, onion skins or uncommitted tracking/speech candidates.",
      "Current-frame output distinguishes Setup rest/world artwork from the animated view. A sequence evaluates every requested integer frame through the animated renderer, including enabled camera, rigs and procedural effects."
    ],
    "options": [
      {
        "name": "Sequence In / Out",
        "default": "Shot range",
        "range": "1–10,000 frames, [In, Out)",
        "effect": "Out is excluded; shot rate determines duration without changing the number of exported samples.",
        "source": "apps/editor/src/sequence.rs"
      },
      {
        "name": "Image dimensions",
        "default": "Document canvas size",
        "range": "1–4096 pixels per side",
        "effect": "Uniformly fits/centers the canvas into the requested rectangle.",
        "source": "apps/editor/src/sequence.rs"
      },
      {
        "name": "Background",
        "default": "Transparent for images",
        "range": "Transparent / white",
        "effect": "White removes image alpha; MP4 is always opaque white.",
        "source": "apps/editor/src/sequence.rs"
      },
      {
        "name": "Renderer",
        "default": "CPU for a new sequence",
        "range": "CPU / GPU",
        "effect": "Chooses output backend; the 3D depth prepass remains shared and CPU-resolved.",
        "source": "apps/editor/src/sequence.rs"
      },
      {
        "name": "Image format / profile",
        "default": "Project defaults",
        "range": "PNG8 / PNG16 / EXR32 and supported profiles",
        "effect": "Can override each image job without changing the document defaults.",
        "source": "apps/editor/src/sequence.rs"
      },
      {
        "name": "MP4 encoding",
        "default": "H.264 picture / AAC sound",
        "range": "Even width and height; fixed pipeline",
        "effect": "Uses opaque sRGB delivery, BT.709 matrix/primaries and sRGB transfer.",
        "source": "apps/editor/src/sequence.rs"
      },
      {
        "name": "Audio export",
        "default": "Clip timing/gain/mute mix",
        "range": "48 kHz stereo movie mix",
        "effect": "Respects the selected frame interval and rational shot rate; silent jobs follow their recorded policy.",
        "source": "apps/editor/src/sequence.rs"
      }
    ],
    "interactions": [
      "Read Setup/Animate and Auto-key before changing a sampled property; explicit keys create channels deliberately.",
      "Completed authored changes support Undo. Stage handles and review candidates are omitted from exports."
    ],
    "steps": [
      {
        "title": "Test a short range",
        "body": "Export a few frames or queue a tiny snapshot first. Read format, profile, dimensions, frame count, duration, audio and background before rendering."
      },
      {
        "title": "Choose a new folder",
        "body": "Sequence/movie exports require a new destination and do not overwrite existing output directories. Current-frame filenames must match .png or .exr."
      },
      {
        "title": "Review saved output",
        "body": "Use Delivery history to open the actual saved PNG, external EXR or movie, then inspect beginning/end timing, alpha and sound in the receiving workflow."
      }
    ],
    "sections": [
      {
        "title": "Snapshots and cancellation",
        "paragraphs": [
          "Sequence/queue workers use captured documents; further live edits do not alter the export. Saving afterward preserves the edited project, not a mutation of an existing queued snapshot. Cancel removes only the active job’s owned partial output, retaining earlier completed queue results.",
          "Current-frame encoding uses an owned sibling temporary and atomic destination replacement. Failed evaluation, encoding, filesystem work or invalid interpolated deformer state reports an error; it does not silently skip a bad frame."
        ]
      },
      {
        "title": "Boundaries",
        "paragraphs": [
          "FFmpeg is required for movie encoding. Image-only P3/EXR options do not apply to MP4. Normalized sound and rational duration do not establish physical AV sync across players/devices.",
          "SC1 scenes resolve at native canvas size up to 2048×2048 before larger delivery resampling. Higher PNG/EXR sample precision cannot recover detail already quantized by the canvas."
        ]
      }
    ],
    "pitfalls": [
      {
        "problem": "The end pose is absent.",
        "solution": "Out is exclusive. Include the intended final integer frame by setting Out one frame later."
      },
      {
        "problem": "A review preview did not appear in output.",
        "solution": "Apply mouth cues, insert media and bake tracked motion first. Uncommitted candidates are intentionally outside authored output."
      }
    ],
    "demo": null,
    "exampleProject": "ux8-delivery.riglab",
    "limits": [
      "No general NLE, arbitrary video codecs, HDR rendering or alpha-channel movie output.",
      "Physical AV sync and calibrated color acceptance remain external checks; file/manifest success does not certify them."
    ],
    "related": [
      "delivery-history",
      "output-color",
      "audio-clips",
      "camera"
    ],
    "sourceFiles": [
      "apps/editor/src/sequence.rs",
      "apps/editor/src/media_jobs.rs",
      "apps/editor/src/ui/color_ui.rs",
      "docs/ui/delivery.md"
    ],
    "screen": "delivery"
  },
  {
    "id": "procedural-deformers",
    "kind": "reference",
    "chapter": "animation",
    "title": "Curvers, perspective quads and live shape combinations",
    "summary": "Choose the right local deformation or closed-shape operation and inspect its ownership rules.",
    "difficulty": "Advanced",
    "minutes": 12,
    "intro": [
      "Open Window → Deformation. Deform contains Curver and perspective quad; Rigs / shapes contains captured branches and shape combinations. Select an eligible layer before creating a control.",
      "Curver bends one vector shape along a cubic. Quad maps a vector, image or paint rectangle through perspective. Boolean combinations build a generated vector from closed sibling inputs. These solve different problems and have different animation channels."
    ],
    "options": [
      {
        "name": "Curver Enabled / Fit curve length",
        "default": "On / On",
        "range": "On / Off",
        "effect": "Fit stretches the rest axis along the full curve; Off preserves traveled distance.",
        "source": "apps/editor/src/ui/motion_ui.rs"
      },
      {
        "name": "Curver Normal width",
        "default": "1×",
        "range": "0.01–10×",
        "effect": "Scales displacement normal to the curve rather than along it.",
        "source": "apps/editor/src/ui/motion_ui.rs"
      },
      {
        "name": "Curver knots",
        "default": "Four collinear points across shape bounds",
        "range": "Shape-local XY pixels",
        "effect": "Two endpoints and two cubic controls; Setup edits defaults, Animate keys each knot.",
        "source": "apps/editor/src/ui/motion_ui.rs"
      },
      {
        "name": "Quad corners",
        "default": "Original local bounds",
        "range": "Top left, top right, bottom right, bottom left",
        "effect": "Must remain convex and nondegenerate; each corner has an XY channel and explicit Key corner.",
        "source": "apps/editor/src/ui/motion_ui.rs"
      },
      {
        "name": "Combination operation",
        "default": "Chosen at creation",
        "range": "Union / Intersection / Difference / Xor",
        "effect": "Difference is ordered A-minus-B; input order matters.",
        "source": "apps/editor/src/ui/motion_ui.rs"
      },
      {
        "name": "Hide source layers in Animate",
        "default": "On",
        "range": "On / Off",
        "effect": "Keeps sources editable in Setup while showing the generated result in Animate.",
        "source": "apps/editor/src/ui/motion_ui.rs"
      },
      {
        "name": "Generated paint",
        "default": "Copied from first source at creation",
        "range": "Ordinary result style",
        "effect": "Does not dynamically copy every future source style edit.",
        "source": "apps/editor/src/ui/motion_ui.rs"
      }
    ],
    "interactions": [
      "Read Setup/Animate and Auto-key before changing a sampled property; explicit keys create channels deliberately.",
      "Completed authored changes support Undo. Stage handles and review candidates are omitted from exports."
    ],
    "steps": [
      {
        "title": "Choose the operation",
        "body": "Use a Curver for a ribbon-like vector, a Quad for a surface card, or at least two closed sibling vectors for a shape combination."
      },
      {
        "title": "Animate source controls",
        "body": "In World view drag the four local handles or enter coordinates. Read Auto-key; explicit Key knot/Key corner creates the selected channel."
      },
      {
        "title": "Validate the result",
        "body": "Scrub between keys for folds or collapsed quads. For a standalone Boolean path, Convert current result to editable path samples the current frame as one Undo."
      }
    ],
    "sections": [
      {
        "title": "Order and dependencies",
        "paragraphs": [
          "Vector deformation evaluates skin → cage → curver → quad → pins. Curver and Quad cannot coexist with a raster mesh on the same owner. Editable text needs conversion to outlines before vector-only operations. Quad image sampling is bounded local rasterization, so extreme magnification can reveal its resolution.",
          "Boolean inputs/output must be distinct siblings and share plane depth. Sources are fully evaluated before combination; deform inputs rather than generated output. Generated results cannot own skinning, point channels, cages, pins, curver/quad/boil or position drivers."
        ]
      },
      {
        "title": "Captured branches versus character bone sets",
        "paragraphs": [
          "The retained captured-branch control stores shared-hierarchy pose defaults and branch bindings. It uses Step choices and shot/action bone keys can override those defaults. It is separate from current independent character skeleton sets; use Characters for those.",
          "Deleting a combination input also deletes dependent generated results; Undo restores them. Static conversion is not topology-changing animation baking. Invalid interpolated geometry may fail evaluation/export, so inspect the whole interval."
        ]
      }
    ],
    "pitfalls": [
      {
        "problem": "The quad folds between valid endpoints.",
        "solution": "Convex endpoints do not guarantee valid interpolation. Add safe intermediate corner keys and inspect all frames."
      },
      {
        "problem": "The generated result rejects a deformer.",
        "solution": "Deform its editable input shapes or convert the current Boolean result to a static editable path first."
      }
    ],
    "demo": "motion-curves",
    "exampleProject": "m7-motion.riglab",
    "limits": [
      "Curver is vector-only with a horizontal bounds-derived rest axis, not automatic centerline extraction.",
      "Boolean inputs ≤20,000 flattened vertices each; generated result ≤50,000. No nested feedback."
    ],
    "related": [
      "raster-mesh",
      "vector-mesh-pins",
      "tracking-review-bake",
      "alternate-skeletons"
    ],
    "sourceFiles": [
      "apps/editor/src/ui/motion_ui.rs",
      "crates/scene-core/src/editing/motion_edit.rs",
      "docs/architecture/procedural-motion.md"
    ],
    "screen": "mesh"
  },
  {
    "id": "procedural-motion",
    "kind": "reference",
    "chapter": "animation",
    "title": "Path following, angular springs and point-mass motion",
    "summary": "Use deterministic drivers for secondary movement, then bake deliberately when ordinary keys are needed.",
    "difficulty": "Advanced",
    "minutes": 12,
    "intro": [
      "Window → Deformation → Motion creates a path follower or point-mass body for the selected layer, or angular dynamics for a selected bone. These are bounded procedural drivers, not general rigid-body simulation.",
      "Driver settings are authored global parameters rather than ordinary per-frame parameter channels, except Path progress. Evaluation is deterministic across seeking and export; it does not modify the source project or accumulate playback state."
    ],
    "options": [
      {
        "name": "Path progress",
        "default": "0",
        "range": "0–1",
        "effect": "Moves along the flattened guide by arc length; Setup default or Animate scalar key.",
        "source": "apps/editor/src/ui/motion_ui.rs"
      },
      {
        "name": "Align to tangent / Wrap progress at 1",
        "default": "On / Off",
        "range": "On / Off",
        "effect": "Composes path tangent orientation with the target transform; optional wrap changes progress behavior.",
        "source": "apps/editor/src/ui/motion_ui.rs"
      },
      {
        "name": "Path offset / angle",
        "default": "0, 0 pixels / 0°",
        "range": "Parent-space offset and alignment angle",
        "effect": "Places the target relative to its guide.",
        "source": "apps/editor/src/ui/motion_ui.rs"
      },
      {
        "name": "Spring stiffness / damping",
        "default": "60 /s² / 8 /s",
        "range": "0–400 / 0–80",
        "effect": "Pulls toward authored bone angle and damps oscillation.",
        "source": "apps/editor/src/ui/motion_ui.rs"
      },
      {
        "name": "Parent inertia / angular gravity",
        "default": "0.15× / 2 rad/s²",
        "range": "0–2× / −20…20 rad/s²",
        "effect": "Adds parent angular-acceleration response and angular gravity.",
        "source": "apps/editor/src/ui/motion_ui.rs"
      },
      {
        "name": "Body velocity / gravity / wind",
        "default": "35,−120 px/s / 0,360 px/s² / 0,0",
        "range": "Parent-space vectors",
        "effect": "Starts the point mass at its layer origin and applies acceleration.",
        "source": "apps/editor/src/ui/motion_ui.rs"
      },
      {
        "name": "Body drag / bounce / radius",
        "default": "0.1 /s / 0.55 / 12 px",
        "range": "0–20 /s / 0–1 / 0–500 px",
        "effect": "Damps velocity and controls origin-radius collision with the floor.",
        "source": "apps/editor/src/ui/motion_ui.rs"
      },
      {
        "name": "Floor collision / Floor Y",
        "default": "On / canvas height−20",
        "range": "On / Off; Y −1,000,000…1,000,000",
        "effect": "Tests a horizontal floor in target-parent coordinates.",
        "source": "apps/editor/src/ui/motion_ui.rs"
      }
    ],
    "interactions": [
      "Read Setup/Animate and Auto-key before changing a sampled property; explicit keys create channels deliberately.",
      "Completed authored changes support Undo. Stage handles and review candidates are omitted from exports."
    ],
    "steps": [
      {
        "title": "Prepare ownership",
        "body": "Make target and path siblings for a follower. Center body artwork around its origin. Choose a non-IK bone for springs and resolve conflicts before enabling."
      },
      {
        "title": "Tune and key",
        "body": "Key Path progress from start to end for travel. Animate the authored bone target for spring response. Seek/play repeatedly to inspect overshoot and limits."
      },
      {
        "title": "Bake when ready",
        "body": "Choose a 1–600-frame [In, Out) Bake range. Bake writes ordinary motion as one Undo and disables that selected driver globally."
      }
    ],
    "sections": [
      {
        "title": "Driver precedence",
        "paragraphs": [
          "Enabled path following owns evaluated position; ordinary position tracks resume when disabled. Enabled bodies reject conflicting position tracks/actions. No follower chains or nested position-driver graph is supported. Springs exclude IK chains and their ancestors; parent spring solutions are not recursively coupled."
        ]
      },
      {
        "title": "Simulation and baking",
        "paragraphs": [
          "Springs and point masses replay from Shot In at 120 Hz, limited to 60 seconds from In, 16 dynamic bones and 32 bodies. Changing Shot In restarts simulation from authored defaults. Body collisions are floor-only: no body/body contact, torque, joints or rigid silhouettes.",
          "Spring bake writes Bone angle; Body writes local Position; Path writes local Position and unwrapped Rotation. It samples integer frames, so interpolation approximates procedural subframes. Outside a partial bake, existing tracks or endpoint holds apply because disabling the driver affects the whole shot."
        ]
      }
    ],
    "pitfalls": [
      {
        "problem": "The simulation fails late in a long shot.",
        "solution": "It is bounded to 60 seconds from Shot In. Work within the supported interval and bake an appropriate segment."
      },
      {
        "problem": "A limb rejects spring creation.",
        "solution": "Remove its IK conflict or choose a secondary bone outside IK chains and their ancestors."
      }
    ],
    "demo": "motion-curves",
    "exampleProject": "m7-motion.riglab",
    "limits": [
      "Bake work also obeys 250,000 node-frame and 2,000,000 point-frame budgets.",
      "No recursive spring coupling, general force graph or body-to-body collision system."
    ],
    "related": [
      "curves",
      "constraints-fk-ik",
      "procedural-deformers",
      "particles"
    ],
    "sourceFiles": [
      "apps/editor/src/ui/motion_ui.rs",
      "crates/scene-core/src/editing/motion_edit.rs",
      "crates/scene-core/src/motion/simulation.rs",
      "docs/architecture/procedural-motion.md"
    ],
    "screen": "timeline"
  },
  {
    "id": "particles",
    "kind": "reference",
    "chapter": "animation",
    "title": "Seeded particles and editable actor baking",
    "summary": "Create repeatable circle particles, tune their parent-space forces, and respect live/bake budgets.",
    "difficulty": "Intermediate",
    "minutes": 8,
    "intro": [
      "Window → Deformation → Particles creates a Particle emitter group below the selected parent. Particles are analytical seeded circles, using the same evaluation for preview, random seeking and exports.",
      "Global emitter settings define the whole system; animate the emitter group’s ordinary transform for shot motion. The emitter-origin handle edits its local origin. It is not a general per-particle expression or instancing graph."
    ],
    "options": [
      {
        "name": "Birth start / end",
        "default": "Shot In / Out",
        "range": "[start, end), end excluded",
        "effect": "Controls when new circles are born; existing particles live to their lifetime.",
        "source": "apps/editor/src/ui/motion_ui.rs"
      },
      {
        "name": "Birth rate",
        "default": "6 per second",
        "range": "1–120/s",
        "effect": "Combines with lifetime; rate × lifetime must not exceed 512.",
        "source": "apps/editor/src/ui/motion_ui.rs"
      },
      {
        "name": "Lifetime",
        "default": "1.4 seconds",
        "range": "0.05–10 seconds",
        "effect": "Sets each circle’s lifespan and fade progression.",
        "source": "apps/editor/src/ui/motion_ui.rs"
      },
      {
        "name": "Origin / spread",
        "default": "80,80 / 24,8 pixels",
        "range": "Emitter-group coordinates",
        "effect": "Sets birth position and seeded position variation.",
        "source": "apps/editor/src/ui/motion_ui.rs"
      },
      {
        "name": "Velocity / cone",
        "default": "30,−80 px/s / about 40.1°",
        "range": "Cone 0–360°",
        "effect": "Sets initial motion and direction variation; the stored initial cone is 0.7 radians.",
        "source": "apps/editor/src/ui/motion_ui.rs"
      },
      {
        "name": "Gravity / wind",
        "default": "0,60 / 15,0 px/s²",
        "range": "Emitter-group coordinates",
        "effect": "Accelerates analytical trajectories.",
        "source": "apps/editor/src/ui/motion_ui.rs"
      },
      {
        "name": "Drag",
        "default": "0.2 /s",
        "range": "0–20 /s",
        "effect": "Damps particle travel.",
        "source": "apps/editor/src/ui/motion_ui.rs"
      },
      {
        "name": "Radius / color",
        "default": "4 px / RGBA 1,0.65,0.3,1",
        "range": "0.1–200 px / color",
        "effect": "Controls circle appearance, with seeded radius variation and lifetime alpha fade.",
        "source": "apps/editor/src/ui/motion_ui.rs"
      },
      {
        "name": "Seed",
        "default": "1",
        "range": "Unsigned 64-bit integer",
        "effect": "Reproduces the same pattern on every seek and copy.",
        "source": "apps/editor/src/ui/motion_ui.rs"
      }
    ],
    "interactions": [
      "Read Setup/Animate and Auto-key before changing a sampled property; explicit keys create channels deliberately.",
      "Completed authored changes support Undo. Stage handles and review candidates are omitted from exports."
    ],
    "steps": [
      {
        "title": "Create",
        "body": "Choose a parent and add an emitter. Read Birth start/end and make sure the current frame is inside a visible lifetime."
      },
      {
        "title": "Tune",
        "body": "Set origin/spread, velocity/cone, gravity/wind and drag. Adjust rate/lifetime together to remain within the live-particle budget."
      },
      {
        "title": "Bake if necessary",
        "body": "Set a short range and Bake motion to editable keys. Inspect the generated actor groups before saving; Undo restores the live source."
      }
    ],
    "sections": [
      {
        "title": "Coordinates and repetition",
        "paragraphs": [
          "Spread, forces and velocity use the emitter group’s coordinates, so transforming the group transforms the whole system. A fixed seed is independent of controller IDs: copies retain the pattern until settings or seed change. Seeking does not advance a mutable random generator."
        ]
      },
      {
        "title": "What baking creates",
        "paragraphs": [
          "A bake creates editable actor groups containing circle artwork with visibility, position and opacity keys, and disables the source emitter. The operation is atomic and rejects an excessive candidate without partial output.",
          "The range is 1–600 integer frames, with at most 200 actors and 100,000 particle keys, plus shared document work budgets. A live emitter can therefore preview successfully while a long bake exceeds actor/key limits. Shorten the range or lower rate/lifetime."
        ]
      }
    ],
    "pitfalls": [
      {
        "problem": "There are no particles after changing the frame.",
        "solution": "Check the birth interval and lifetime; a frame before births or after all deaths is legitimately empty."
      },
      {
        "problem": "The live system works but bake fails.",
        "solution": "Baking has a stricter actor/key budget than live sampling. Reduce the range or emission density."
      }
    ],
    "demo": null,
    "exampleProject": "m7-motion.riglab",
    "limits": [
      "At most 16 emitters and 512 live particles per emitter.",
      "No image instances, fluids, inter-particle collision, arbitrary forces or particle-driven rigid bodies."
    ],
    "related": [
      "procedural-motion",
      "timeline",
      "export-images-video"
    ],
    "sourceFiles": [
      "apps/editor/src/ui/motion_ui.rs",
      "crates/scene-core/src/editing/motion_edit.rs",
      "crates/scene-core/src/motion.rs",
      "docs/architecture/procedural-motion.md"
    ],
    "screen": "effects"
  },
  {
    "id": "line-boil",
    "kind": "reference",
    "chapter": "animation",
    "title": "Held line boil and point-key baking",
    "summary": "Add controlled repeatable vector jitter while preserving the source drawing.",
    "difficulty": "Intermediate",
    "minutes": 8,
    "intro": [
      "Select a vector shape and open Window → Deformation → Motion → Line boil. The control adds seeded local anchor offsets and moves adjacent handles coherently, rather than destructively rewriting the source topology.",
      "Line boil is useful for a lightly unsettled outline or held hand-drawn feel. It is separate from raster brush texture, frame-by-frame drawing replacements and whole-character transform noise."
    ],
    "options": [
      {
        "name": "Enabled",
        "default": "On",
        "range": "On / Off",
        "effect": "Applies or bypasses the selected boil driver.",
        "source": "apps/editor/src/ui/motion_ui.rs"
      },
      {
        "name": "Amplitude",
        "default": "1.5 pixels",
        "range": "0–50 local pixels",
        "effect": "Sets maximum scale of seeded anchor displacement before keyed Amount.",
        "source": "apps/editor/src/ui/motion_ui.rs"
      },
      {
        "name": "Hold",
        "default": "2 frames",
        "range": "1–120 frames",
        "effect": "Holds a jitter sample for this many frames, rather than continuously changing every subframe.",
        "source": "apps/editor/src/ui/motion_ui.rs"
      },
      {
        "name": "Seed",
        "default": "1",
        "range": "Unsigned 64-bit integer",
        "effect": "Selects a repeatable jitter pattern independent of copied controller identities.",
        "source": "apps/editor/src/ui/motion_ui.rs"
      },
      {
        "name": "Amount",
        "default": "1 without a key",
        "range": "0–1 scalar channel in Animate",
        "effect": "Scales the boil through the shot. Zero suppresses displacement without deleting the driver.",
        "source": "apps/editor/src/ui/motion_ui.rs"
      },
      {
        "name": "Key amount",
        "default": "Explicit action",
        "range": "Current-frame Amount key",
        "effect": "Creates the scalar key deliberately even when Auto-key creation is off.",
        "source": "apps/editor/src/ui/motion_ui.rs"
      },
      {
        "name": "Bake range",
        "default": "Shot range when initialized",
        "range": "1–600 integer frames, [In, Out)",
        "effect": "Converts sampled boil to ordinary point offsets and disables the selected driver.",
        "source": "apps/editor/src/ui/motion_ui.rs"
      }
    ],
    "interactions": [
      "Read Setup/Animate and Auto-key before changing a sampled property; explicit keys create channels deliberately.",
      "Completed authored changes support Undo. Stage handles and review candidates are omitted from exports."
    ],
    "steps": [
      {
        "title": "Set the character",
        "body": "Use a stable vector topology and a modest amplitude. Set Hold to match the desired cadence; two-frame holds give a different feel from smooth noise."
      },
      {
        "title": "Control emphasis",
        "body": "Switch to Animate, explicitly key Amount at zero where the drawing should settle, and key a stronger value during motion. Read interpolation around the transition."
      },
      {
        "title": "Bake for editing",
        "body": "Bake a reviewed interval if individual point keys are needed. Inspect both inside and outside the interval, then save. One Undo restores the live control and prior tracks."
      }
    ],
    "sections": [
      {
        "title": "Pattern and deformation order",
        "paragraphs": [
          "The hash uses seed, held-frame tick and anchor ordinal. Adjacent Bezier handles share their anchor’s displacement to keep the contour locally coherent. Editing topology can change anchor ordinals and therefore the visible pattern even with the same seed.",
          "The live boil is evaluated with ordinary motion/corrective data before downstream geometry mapping. Source points stay intact, so turning the driver off restores the underlying drawing rather than a baked noisy path."
        ]
      },
      {
        "title": "Baking without losing the base pose",
        "paragraphs": [
          "A boil bake writes point-offset keys while retaining existing animated offsets and separate correctives. It samples the source before changing it and installs one atomic undoable result. It is bounded by 100,000 boil keys and shared 2,000,000 point-frame / 250,000 node-frame work budgets.",
          "The selected driver is disabled for the entire shot. A partial bake therefore changes behavior outside its range to existing tracks or endpoint holds. Integer-key interpolation is an approximation between samples; it need not reproduce the held procedural subframe exactly."
        ]
      }
    ],
    "pitfalls": [
      {
        "problem": "The seed changed appearance after adding points.",
        "solution": "The seed is stable, but topology changes anchor ordinals. Finalize topology before matching a specific boil pattern."
      },
      {
        "problem": "The whole character looks distorted.",
        "solution": "Reduce amplitude/amount, or limit the effect to selected vector layers. Use frame-by-frame replacements for deliberate silhouette changes."
      }
    ],
    "demo": "points",
    "exampleProject": "m7-motion.riglab",
    "limits": [
      "Vector point jitter only; no raster line extraction, automatic inbetween drawing or full brush simulation.",
      "A generated live Boolean output cannot own boil; deform its inputs or convert it to a static editable path."
    ],
    "related": [
      "procedural-deformers",
      "topology",
      "exposure-sheet",
      "raster-textures"
    ],
    "sourceFiles": [
      "apps/editor/src/ui/motion_ui.rs",
      "crates/scene-core/src/editing/motion_edit.rs",
      "crates/scene-core/src/motion.rs",
      "docs/architecture/procedural-motion.md"
    ],
    "screen": "effects"
  }
];
