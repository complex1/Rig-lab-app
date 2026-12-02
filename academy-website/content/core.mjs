// Source-reviewed manual; W2 workspace behavior refreshed for 0.33.
export default [
  {
    "kind": "guide",
    "chapter": "getting-started",
    "difficulty": "Beginner",
    "minutes": 4,
    "location": "File, Tools, Window, Timeline",
    "mode": "Setup and Animate",
    "shortcuts": [],
    "supports": [
      "Local .riglab projects",
      "Vector, image and paint artwork"
    ],
    "requires": [],
    "intro": [
      "Rig Lab is a local 2D animation editor. You draw or import artwork, organize its layers, add a skeleton, attach the artwork, then create timed poses and export a shot. Your work stays in native local projects.",
      "This academy follows the current persistent workspace. The document schema is 20 and the native package container is version 2. Earlier workspace screenshots and shortcut tables can describe older interfaces; the tool pages here use the current registry."
    ],
    "options": [],
    "interactions": [],
    "steps": [
      {
        "title": "Start with an empty stage",
        "layer": "Document root",
        "tool": "Select Shape",
        "action": "Choose File → New.",
        "values": "Default canvas 960 × 720; shot 0..120 at 24 fps.",
        "expected": "A new Untitled document opens in Setup.",
        "verify": "The Setup button is active; there are no authored animation keys.",
        "fix": "If an existing document appears, activate the new document’s tab.",
        "screen": "workspace"
      },
      {
        "title": "Follow the construction order",
        "layer": "New artwork group",
        "tool": "Rectangle",
        "action": "Draw a simple filled shape, then read Skeletal basics before adding a rig.",
        "values": "Enable Fill; keep a visible stroke.",
        "expected": "You have one visible piece of source artwork.",
        "verify": "Select it in Layers and inspect its bounds.",
        "fix": "If a blank exposure is selected, create a cell or select a normal group.",
        "screen": "drawing"
      }
    ],
    "sections": [
      {
        "title": "Choose a learning path",
        "paragraphs": [
          "Begin with Workspace, Vector basics and Layers. Continue through Add Bone, Binding and Test Bones. Then animate with Pose Bones and the typed Timeline.",
          "Use the downloadable project library for checkpoints. Interactive academy diagrams are educational simulations; the editor remains the authority for exact evaluation and file behavior."
        ]
      },
      {
        "title": "What the current editor supports",
        "paragraphs": [
          "Uniform vector drawing, pressure-expanded vector ink, point/handle editing, source topology changes, raster paint, editable text, skeletons and weighted skinning are implemented. Advanced named windows expose actions, correctives, mesh deformation, characters, scene controls and delivery."
        ],
        "bullets": [
          "There is no ordinary Moho Bone Layer type: bones live in a document skeleton, with character bone sets for organization.",
          "Setup is an editing context separate from animation frame 0.",
          "Edit Points selects and moves one point at a time in Setup. Multi-point lasso transforms and a Moho shared curve-network workflow are not implemented."
        ]
      }
    ],
    "pitfalls": [
      {
        "problem": "Expecting every Moho tutorial step to map one-to-one",
        "solution": "Use Rig Lab tool pages. Similar concepts can use different objects, limits and interactions."
      }
    ],
    "demo": "bones",
    "limits": [
      "Native .moho project opening and complete Moho workflow parity are not implemented.",
      "The current packaged desktop target is macOS; Windows and Linux distribution are later work."
    ],
    "related": [
      "workspace",
      "vector-basics",
      "skeletal-basics",
      "setup-and-frame-zero"
    ],
    "sourceFiles": [
      "README.md",
      "apps/editor/README.md",
      "apps/editor/src/ui/tools.rs",
      "apps/editor/src/ui/tabs_ui.rs",
      "crates/scene-core/src/document.rs"
    ],
    "id": "welcome",
    "title": "Meet Rig Lab",
    "summary": "Learn the offline drawing, rigging and animation workflow, and choose your first practice route."
  },
  {
    "kind": "guide",
    "chapter": "getting-started",
    "difficulty": "Beginner",
    "minutes": 4,
    "location": "macOS Finder / local application bundle",
    "mode": "Setup and Animate",
    "shortcuts": [],
    "supports": [
      "macOS Apple Silicon development bundle"
    ],
    "requires": [],
    "intro": [
      "For this checkout, the current desktop bundle is output/Rig Lab Editor.app. Open that bundle from Finder, or use the commands below if you maintain the private source checkout. The compiled application runs without Cargo.",
      "The repository’s launcher selects an isolated Rust toolchain for development. Do not distribute the source checkout as part of a learning-site download."
    ],
    "options": [],
    "interactions": [],
    "steps": [
      {
        "title": "Launch the packaged application",
        "layer": "No layer",
        "tool": "Finder",
        "action": "Open output/Rig Lab Editor.app from the repository’s output folder.",
        "values": "Use the current Editor bundle, not the historical prototype app.",
        "expected": "The native editor opens with its persistent tools, properties, layers and timeline.",
        "verify": "Check that File, Draw, Bone, Animation, View, Window and Help menus are present.",
        "fix": "Build the current bundle if it is missing; do not assume a prototype binary is current.",
        "screen": "workspace"
      },
      {
        "title": "Create a clean document",
        "layer": "Document root",
        "tool": "Select Shape",
        "action": "Choose File → New.",
        "values": "Cmd/Ctrl+N.",
        "expected": "An Untitled tab opens in Setup.",
        "verify": "The white stage and empty hierarchy are visible.",
        "fix": "Use Window → Restore Default Layout if panels were hidden.",
        "screen": "workspace"
      }
    ],
    "sections": [
      {
        "title": "For maintainers of the local checkout",
        "paragraphs": [
          "Run ./scripts/editor run --release --locked from the repository root to launch the current editor. Run ./scripts/package-editor to build the current application bundle, then open \"output/Rig Lab Editor.app\".",
          "The bundle is signed for local Apple Silicon development. Public distribution packaging and other desktop platforms are not established by this checkout."
        ]
      },
      {
        "title": "Recover the workspace",
        "paragraphs": [
          "Window → Restore Default Layout brings back Tools, Style / Properties, Layers and Timeline. Help → Workflow Guide gives an in-app overview. Help → Recovery Files opens available local recovery candidates."
        ]
      }
    ],
    "pitfalls": [
      {
        "problem": "Launching the old prototype",
        "solution": "Use the bundle named Rig Lab Editor.app. The prototype’s Rig Lab.app and its interface belong to an older milestone."
      }
    ],
    "demo": "transforms",
    "limits": [
      "No installer download, automatic updater or Windows/Linux installer is established here."
    ],
    "related": [
      "welcome",
      "workspace",
      "project-files"
    ],
    "sourceFiles": [
      "apps/editor/README.md",
      "scripts/editor",
      "scripts/package-editor",
      "apps/editor/src/ui/commands.rs"
    ],
    "id": "install-launch",
    "title": "Install and launch",
    "summary": "Open the locally packaged desktop application and distinguish the app from the development launcher."
  },
  {
    "kind": "guide",
    "chapter": "getting-started",
    "difficulty": "Beginner",
    "minutes": 8,
    "location": "Tools palette; context bar; Window menu",
    "mode": "Setup and Animate",
    "shortcuts": [
      "Cmd/Ctrl+Shift+E: Tools",
      "Cmd/Ctrl+Shift+K: Layers",
      "Cmd/Ctrl+K: Actions",
      "Cmd/Ctrl+Shift+L: Library"
    ],
    "supports": [
      "All documents"
    ],
    "requires": [],
    "intro": [
      "The tool palette stays on the left. Every other panel can join the Upper right, Lower right or Bottom tab group, float or hide. Selecting a tab reveals its content. Window menu entries reopen or reveal their panels.",
      "Panel sizes belong to the workspace, independently of the selected tool and project. Changing tools preserves container sizes; opening Motion Graph preserves the bottom height. Content scrolls within its assigned panel.",
      "Resizing the window or docks preserves the established canvas scale, zoom and pan. Fit Canvas (Home, or Fit in the context bar) explicitly fits and centers the current available canvas. Each open document restores its own view.",
      "Window → Workspace layouts offers Standard, Drawing, Rigging, Animation and Delivery presets. A preset changes panel arrangement and sizes while preserving Setup/Animate, current frame, active tool and authored data.",
      "Press F1 to see Keyboard Shortcuts. Press Command+/ or use Help → Find a Command to search by command or tool name. The command finder shows the assigned key and explains unavailable commands."
    ],
    "options": [
      {
        "name": "Right dock width",
        "default": "310 px in Standard",
        "range": "240–500 logical px",
        "effect": "Drag the vertical handle beside the canvas. A small viewport temporarily limits the displayed width while preserving the requested size."
      },
      {
        "name": "Upper group height",
        "default": "260 px in Standard",
        "range": "120–600 logical px; limited by available space",
        "effect": "Drag the handle between Upper right and Lower right. Tool changes keep this allocation stable."
      },
      {
        "name": "Bottom height",
        "default": "220 px in Standard",
        "range": "170–480 logical px; limited by available space",
        "effect": "Drag the top edge of the Bottom group. Channels, Motion Graph, Exposures and Action Clips share this size."
      },
      {
        "name": "Panel placement",
        "default": "Core panels docked; other panels initially hidden",
        "range": "Upper right / Lower right / Bottom / Float / Hide",
        "effect": "Right-click a tab or use its Panel menu. Drag tabs between groups or onto labeled drop targets. The palette returns to its left rail."
      },
      {
        "name": "Active tab",
        "default": "Properties; Layers; Timeline",
        "range": "Open panels in each group",
        "effect": "Shows one panel per group. The horizontally scrolling tab strip retains a fixed height. Drag a tab onto another tab to reorder it."
      },
      {
        "name": "Collapse group",
        "default": "Expanded",
        "range": "Expanded / Collapsed",
        "effect": "Use the chevron at the group header. Expanded dimensions are retained for reopening."
      },
      {
        "name": "Workspace layouts",
        "default": "Standard",
        "range": "Standard / Drawing / Rigging / Animation / Delivery; named saved layouts",
        "effect": "Use Window → Workspace layouts. Save Current Layout stores the current panel arrangement and requested dimensions. Up to16 saved names are supported; an existing name replaces that snapshot."
      },
      {
        "name": "Fit Canvas",
        "default": "Initial fit on opening",
        "range": "Home / Fit button / View menu",
        "effect": "Explicitly reset view pan and zoom and fit the available canvas. Panel resizing and layout presets preserve the established view."
      },
      {
        "name": "Reset a size",
        "default": "Standard dimension",
        "range": "Double-click a resize handle",
        "effect": "Restores that dock width or height. Restore Default Layout resets the overall arrangement."
      }
    ],
    "interactions": [
      {
        "action": "Drag a visible dock resize handle",
        "result": "Resize the allocated panel space while preserving canvas scale. Double-click the handle to reset this dimension."
      },
      {
        "action": "Right-click a tab or open Panel",
        "result": "Choose Upper right, Lower right, Bottom, Float or Hide. The tool palette docks on its left rail."
      },
      {
        "action": "Drag a tab to another tab or labeled destination",
        "result": "Reorder tabs or move the panel to that dock group. Escape cancels the docking gesture."
      },
      {
        "action": "Window → Restore Default Layout",
        "result": "Restore the default arrangement and dimensions while preserving the project and canvas view."
      }
    ],
    "steps": [
      {
        "title": "Choose a layout",
        "layer": "Any selected artwork",
        "tool": "Current tool",
        "action": "Open Window → Workspace layouts and choose Drawing or Rigging.",
        "values": "The project, frame and Setup/Animate state are preserved.",
        "expected": "Relevant panels become tabs in predictable groups.",
        "verify": "Inspect the active mode, frame and unchanged artwork.",
        "fix": "Choose Standard or Restore Default Layout to return to the basic arrangement.",
        "screen": "workspace"
      },
      {
        "title": "Resize while keeping your view",
        "layer": "Same artwork",
        "tool": "Any tool",
        "action": "Pan or zoom the canvas, then drag a dock resize handle.",
        "values": "Keep the zoom label and a recognizable landmark in view.",
        "expected": "The panel allocation changes while the view scale stays fixed.",
        "verify": "Changing tools keeps the same dock dimensions.",
        "fix": "Use Fit Canvas to deliberately recenter and fit the current canvas.",
        "screen": "drawing"
      },
      {
        "title": "Dock another panel",
        "layer": "Any artwork",
        "tool": "Window menu",
        "action": "Open Actions, then drag its tab to Lower right or use Panel → Dock · Lower right.",
        "values": "Escape cancels an in-progress dock drag.",
        "expected": "The panel joins the destination tab group.",
        "verify": "Select the surviving tabs; closing one reveals another.",
        "fix": "Window → Actions reveals it again if hidden.",
        "screen": "actions"
      },
      {
        "title": "Save and recover your arrangement",
        "layer": "Any artwork",
        "tool": "Workspace layouts",
        "action": "Choose Save Current Layout, enter a name and click Save. Select the name later to restore it.",
        "values": "Use a descriptive name such as My animation desk.",
        "expected": "The named arrangement survives application restart.",
        "verify": "Confirm active tabs and requested sizes after restoration.",
        "fix": "Automatic viewport clamping recovers an offscreen floating window without overwriting preferred large bounds.",
        "screen": "workspace"
      }
    ],
    "sections": [
      {
        "title": "Floating panels",
        "paragraphs": [
          "Use Panel → Float, then move or resize the floating panel. Drag to dock inside a floating panel reveals labeled destinations. The tool palette has its own Dock tool palette button. Closing a panel hides it; Window reveals it.",
          "Bounds recover within the current application viewport after a window/display size change. Automatic recovery preserves preferred dimensions; deliberate move/resize gestures update the saved bounds."
        ]
      },
      {
        "title": "Layouts and documents",
        "paragraphs": [
          "Layout preferences are independent of native project files and Undo history. Switching document tabs restores the view associated with each document. W1 workspace preferences migrate with existing dimensions, placements and floating bounds.",
          "The selected panel supplies focus for its context. Select the intended editor before using layer, timeline or exposure-sheet shortcuts."
        ]
      }
    ],
    "pitfalls": [
      {
        "problem": "A shortcut changes the wrong selection",
        "solution": "Click the relevant panel or the canvas before using context-sensitive keys."
      },
      {
        "problem": "A hidden panel seems missing from the application",
        "solution": "Reopen it from Window or restore the default layout."
      }
    ],
    "demo": "transforms",
    "limits": [
      "The tool palette returns to the left rail. Other panels dock in three tab groups: Upper right, Lower right and Bottom.",
      "The native app minimum is 1040 × 700 logical pixels. Content scrolls within its assigned panel at smaller window sizes."
    ],
    "related": [
      "canvas-navigation",
      "layer-management",
      "setup-and-frame-zero"
    ],
    "sourceFiles": [
      "apps/editor/src/ui/layout_ui.rs",
      "apps/editor/src/ui/panels.rs",
      "apps/editor/src/ui/workspace.rs",
      "apps/editor/src/ui/desktop.rs",
      "apps/editor/src/ui/tabs_ui.rs"
    ],
    "id": "workspace",
    "title": "Stable layouts, resizing and docking",
    "summary": "Arrange tabbed panels, preserve your canvas view and save a workspace that fits the task.",
    "screen": "workspace"
  },
  {
    "kind": "guide",
    "chapter": "getting-started",
    "difficulty": "Beginner",
    "minutes": 6,
    "location": "File menu and document tabs",
    "mode": "Setup and Animate",
    "shortcuts": [
      "Cmd/Ctrl+N: New",
      "Cmd/Ctrl+O: Open",
      "Cmd/Ctrl+S: Save",
      "Cmd/Ctrl+Shift+S: Save As",
      "Cmd/Ctrl+W: Close Document",
      "Cmd/Ctrl+Z: Undo",
      "Cmd/Ctrl+Shift+Z: Redo"
    ],
    "supports": [
      ".riglab native package",
      "Supported legacy .riglab.json documents",
      "SVG through the importer"
    ],
    "requires": [],
    "intro": [
      "File → New opens an Untitled 960 × 720 project in Setup. File → Open opens supported artwork or an existing project in a document tab. Use the native .riglab format to preserve editable project data; an exported image is a rendered result.",
      "Save stores the authored document. Temporary drawing previews, Test Bones angles, viewport pan/zoom and panel layout are not authored animation. Finish drafts deliberately before saving a checkpoint."
    ],
    "options": [],
    "interactions": [],
    "steps": [
      {
        "title": "Start a project",
        "layer": "Document root",
        "tool": "Select Shape",
        "action": "Choose File → New, then File → Project Information to inspect its identity.",
        "values": "Name your practice project.",
        "expected": "A clean document tab has its own history and file state.",
        "verify": "The menu status distinguishes Modified and Saved.",
        "fix": "Use the active tab title to ensure you are editing the intended document.",
        "screen": "workspace"
      },
      {
        "title": "Save the first checkpoint",
        "layer": "Any artwork",
        "tool": "Select Shape",
        "action": "Choose File → Save As and select a local destination.",
        "values": "Use a .riglab filename such as first-character.riglab.",
        "expected": "The native project is written with its editable data.",
        "verify": "Close and reopen it, then inspect layers, bones and timeline.",
        "fix": "If a save fails, read the status message and choose a writable local folder.",
        "screen": "workspace"
      },
      {
        "title": "Recover after an interruption",
        "layer": "Recovered document",
        "tool": "Select Shape",
        "action": "Choose Help → Recovery Files, inspect candidates and open the intended recovery.",
        "values": "Use a distinct Save As destination for recovered work.",
        "expected": "The recovered authored state opens for review.",
        "verify": "Compare the timestamp and visible content before replacing a checkpoint.",
        "fix": "If no candidate exists, open the latest explicit saved file.",
        "screen": "workspace"
      }
    ],
    "sections": [
      {
        "title": "Tabs and unsaved changes",
        "paragraphs": [
          "Document tabs preserve independent project and editing state. Closing or replacing dirty work uses the app’s unsaved-change flow. Save explicitly before importing a large change or trying a new rigging strategy.",
          "Legacy projects migrate on open. Use Save As for a migrated file so the original remains available. Schema 20/container 2 is the current data boundary; a lower application version may not understand newer data."
        ]
      },
      {
        "title": "Undo as a checkpoint tool",
        "paragraphs": [
          "Drawing commits, layer operations, binding changes and property gestures use the existing undo history. A completed drag normally creates one undoable edit. View navigation and temporary Test Bones poses do not create authored changes."
        ]
      }
    ],
    "pitfalls": [
      {
        "problem": "Saving an amber preview and expecting it to become artwork",
        "solution": "Use Finish first. Cancel intentionally discards the preview."
      },
      {
        "problem": "Expecting a PNG or video to reopen as an editable rig",
        "solution": "Save a native .riglab project as well as the rendered delivery."
      }
    ],
    "demo": "transforms",
    "limits": [
      "Native .moho projects are not supported.",
      "Recovery availability depends on actual local recovery records; it is not a substitute for explicit saves."
    ],
    "related": [
      "project-settings",
      "setup-and-frame-zero",
      "welcome"
    ],
    "sourceFiles": [
      "apps/editor/src/ui/tabs_ui.rs",
      "apps/editor/src/ui/commands.rs",
      "crates/project-io/src/lib.rs",
      "crates/scene-core/src/document.rs"
    ],
    "id": "project-files",
    "title": "Create, open and save projects",
    "summary": "Keep editable artwork, rigs, keys and embedded assets together in native local project files."
  },
  {
    "kind": "guide",
    "chapter": "getting-started",
    "difficulty": "Beginner",
    "minutes": 6,
    "location": "File → Project Settings…",
    "mode": "Setup and Animate",
    "shortcuts": [
      "Cmd/Ctrl+Shift+P: Project Settings"
    ],
    "supports": [
      "All projects"
    ],
    "requires": [],
    "intro": [
      "Project Settings opens the Shot settings dialog. Canvas size sets the document’s working dimensions; the shot sets which frames playback/export covers. Out is exclusive: 0..120 contains frames 0 through 119.",
      "FPS is a numerator and denominator. 24 / 1 means 24 fps; 24000 / 1001 is a fractional frame rate. Changing the rate changes the duration of an existing frame count."
    ],
    "options": [
      {
        "name": "In",
        "default": "0",
        "range": "0–MAX_FRAME−1; must precede Out",
        "effect": "First shot frame."
      },
      {
        "name": "Out",
        "default": "120",
        "range": "1–MAX_FRAME; must exceed In",
        "effect": "Exclusive end of playback/export range."
      },
      {
        "name": "FPS numerator",
        "default": "24",
        "range": "1–240,000",
        "effect": "Numerator of the frame-rate fraction."
      },
      {
        "name": "FPS denominator",
        "default": "1",
        "range": "1–100,000",
        "effect": "Denominator; the resulting rate must be 1–240 fps."
      },
      {
        "name": "Width / Height",
        "default": "960 / 720 px for File → New",
        "range": "1–4096 px",
        "effect": "Document canvas size. Individual rendering features can impose tighter limits, such as the 2048 × 2048 3D prepass."
      },
      {
        "name": "Apply / Cancel",
        "default": "Dialog draft",
        "range": "Buttons",
        "effect": "Apply batches shot and canvas edits into one change; Cancel leaves authored values intact."
      }
    ],
    "interactions": [],
    "steps": [
      {
        "title": "Choose an easy practice shot",
        "layer": "Document root",
        "tool": "Select Shape",
        "action": "Open File → Project Settings.",
        "values": "In 0; Out 48; FPS 24 / 1; Width 960; Height 720.",
        "expected": "The shot spans 48 frames, or two seconds.",
        "verify": "Reopen the dialog and confirm the values.",
        "fix": "If Apply leaves the dialog open, check In < Out and a valid 1–240 fps ratio.",
        "screen": "project-settings"
      },
      {
        "title": "Check the last included frame",
        "layer": "Any artwork",
        "tool": "Select Shape",
        "action": "Switch to Animate and seek within the shot.",
        "values": "For 0..48 the last included frame is 47.",
        "expected": "Playback loops or stops within the configured range.",
        "verify": "Place a test key at frame 47 and inspect the final pose.",
        "fix": "Extend Out if the intended final frame lies at or beyond it.",
        "screen": "timeline"
      }
    ],
    "sections": [
      {
        "title": "Timing before detail",
        "paragraphs": [
          "Choose shot length before building reusable timing examples. Increasing canvas size does not add points or rig detail; it changes the stage coordinate extent.",
          "Output settings can choose a delivery size separately. Use the delivery reference when exporting rather than assuming every export uses the preview’s display size."
        ]
      }
    ],
    "pitfalls": [
      {
        "problem": "The final key is missing from an export",
        "solution": "Place it before Out or increase Out by one."
      },
      {
        "problem": "A two-second sequence takes a different duration after changing FPS",
        "solution": "Duration equals (Out − In) × denominator / numerator. Recheck timing after rate changes."
      }
    ],
    "demo": "timeline",
    "limits": [],
    "related": [
      "first-animation",
      "project-files",
      "setup-and-frame-zero"
    ],
    "sourceFiles": [
      "apps/editor/src/ui/animation_ui.rs",
      "apps/editor/src/ui/commands.rs",
      "crates/scene-core/src/animation.rs"
    ],
    "id": "project-settings",
    "title": "Project size and shot timing",
    "summary": "Set canvas dimensions, rational frame rate and the exclusive shot Out frame."
  },
  {
    "kind": "guide",
    "chapter": "getting-started",
    "difficulty": "Beginner",
    "minutes": 7,
    "location": "Setup / Animate above the canvas; Animation menu",
    "mode": "Setup and Animate",
    "shortcuts": [],
    "supports": [
      "Source artwork",
      "Skeletons and bindings",
      "Animation tracks"
    ],
    "requires": [],
    "intro": [
      "Setup edits the rest design: source vector points, bone heads/lengths/rest angles, bindings and source pixels. Animate evaluates the current frame and edits supported animation channels. Setup is a separate context; moving the playhead to frame 0 does not enter Setup.",
      "Animation frame 0 can contain ordinary keys. A project with In 0 includes frame 0 in the shot. Treat rest placement as the neutral construction state, then create a deliberate starting animation pose at the shot In frame."
    ],
    "options": [
      {
        "name": "Setup / Animate",
        "default": "New blank project: Setup",
        "range": "Two explicit modes",
        "effect": "The active mode governs authoring. A disabled tool does not silently switch modes."
      },
      {
        "name": "Auto-key",
        "default": "On initially",
        "range": "On / Off",
        "effect": "In Animate, create missing supported keys when on. When off, edits requiring missing keys can be rejected; explicitly insert keys or enable Auto-key."
      }
    ],
    "interactions": [],
    "steps": [
      {
        "title": "Build a rest state",
        "layer": "A vector body part",
        "tool": "Edit Points",
        "action": "Click Setup and adjust an anchor or Bézier handle.",
        "values": "T; one selected point at a time.",
        "expected": "The source geometry changes.",
        "verify": "Switch to another animation frame and confirm the source change remains.",
        "fix": "If T is disabled, select a visible unlocked vector shape and leave any draft.",
        "screen": "points"
      },
      {
        "title": "Author a frame-zero pose",
        "layer": "An unbound vector layer",
        "tool": "Move Layer",
        "action": "Switch to Animate, set frame 0 and drag the layer.",
        "values": "Auto-key On.",
        "expected": "LayerPosition receives animation data; rest geometry remains intact.",
        "verify": "Return to Setup to compare with rest placement.",
        "fix": "Use an unbound shape; bone-bound artwork is posed through bones.",
        "screen": "timeline"
      },
      {
        "title": "Test without keys",
        "layer": "Bound vector artwork",
        "tool": "Test Bones",
        "action": "Enter Setup and choose Test Bones, then drag a tip.",
        "values": "Use +30° and −30° if helpful.",
        "expected": "A temporary FK deformation appears.",
        "verify": "Switch to another tool; the preview returns to rest.",
        "fix": "Test Bones needs bones and cannot run inside an action draft.",
        "screen": "rig-test"
      }
    ],
    "sections": [
      {
        "title": "What to edit where",
        "paragraphs": [
          "Edit Points and Insert Anchor require Setup. Point Weights and Add Bone require Setup. Raster source paint/fill and editable text creation/editing require Setup even when the palette can be activated elsewhere.",
          "Pose Bones in Setup edits rest bone shape through head/tip controls. In Animate it changes pose angles (or enabled target goals). Use Test Bones to inspect a bend without touching either rest or shot keys."
        ]
      },
      {
        "title": "Source edits affect reused artwork",
        "paragraphs": [
          "A held drawing cell or linked geometry can be visible on multiple frames. Changing its source changes every place it is reused. Create an independent cell/copy when you need distinct artwork."
        ]
      }
    ],
    "pitfalls": [
      {
        "problem": "Dragging a point at frame 0 is unavailable",
        "solution": "Frame 0 is still Animate. Click Setup before source point editing."
      },
      {
        "problem": "A bone angle reset does not return the final solved character to rest",
        "solution": "Reset skeleton pose writes zero angle values, but enabled IK targets, actions and procedural drivers can still contribute."
      }
    ],
    "demo": "timeline",
    "limits": [],
    "related": [
      "tool-test-bones",
      "tool-pose-bones",
      "project-settings"
    ],
    "sourceFiles": [
      "apps/editor/src/ui/tools.rs",
      "apps/editor/src/ui/commands.rs",
      "apps/editor/src/ui/rig_workflow_ui.rs",
      "apps/editor/src/ui.rs"
    ],
    "id": "setup-and-frame-zero",
    "title": "Setup, Animate and frame zero",
    "summary": "Separate rest artwork and rig construction from timed poses, including a valid animation frame 0."
  },
  {
    "kind": "guide",
    "chapter": "getting-started",
    "difficulty": "Beginner",
    "minutes": 5,
    "location": "Workspace tool group; View menu; canvas",
    "mode": "Setup and Animate",
    "shortcuts": [
      "Home: Fit Canvas",
      "Right-drag: pan workspace",
      "Shift+right-drag: zoom workspace",
      "Space-drag: pan",
      "Space tap: Play / Stop in Animate"
    ],
    "supports": [
      "All visible scenes"
    ],
    "requires": [],
    "intro": [
      "Workspace navigation changes what you see on the monitor. It does not move artwork or author camera keys. Use Pan Workspace and Zoom Workspace, or the temporary gestures available with other tools.",
      "Camera-enabled projects expose World and Camera view above the stage. Pan Camera is a separate animation tool; it moves the authored project camera."
    ],
    "options": [
      {
        "name": "Workspace zoom",
        "default": "Reset view baseline",
        "range": "0.2–5× navigation multiplier",
        "effect": "Zoom Workspace and Shift+right-drag use horizontal movement with an exponential response."
      },
      {
        "name": "World / Camera",
        "default": "Current view",
        "range": "Camera view available when the camera is enabled",
        "effect": "Choose an editing view. Pose Bones selects World view for the current bone controller."
      }
    ],
    "interactions": [
      {
        "action": "Right-drag anywhere on the canvas",
        "result": "Pan the workspace; playback stops while navigating."
      },
      {
        "action": "Shift+right-drag horizontally",
        "result": "Zoom without changing layer transforms or camera keys."
      },
      {
        "action": "Hold Space and drag",
        "result": "Pan. Releasing Space after a pan does not start playback."
      },
      {
        "action": "Tap Space without dragging",
        "result": "Play/stop the shot in Animate, unless a draft or focused input prevents it."
      },
      {
        "action": "Press Home",
        "result": "Reset workspace zoom/pan."
      }
    ],
    "steps": [
      {
        "title": "Inspect a joint",
        "layer": "Bound arm artwork",
        "tool": "Zoom Workspace",
        "action": "Drag right across the canvas to zoom in.",
        "values": "Zoom stays within 0.2–5×.",
        "expected": "The joint is larger on screen.",
        "verify": "Layer position and timeline keys are unchanged.",
        "fix": "Use Home if you lose the stage.",
        "screen": "workspace"
      },
      {
        "title": "Move around the enlarged artwork",
        "layer": "Same artwork",
        "tool": "Pan Workspace",
        "action": "Drag the stage until the elbow is centered.",
        "values": "Or right-drag with your current editing tool.",
        "expected": "Only the viewport shifts.",
        "verify": "Return with Home and compare the artwork’s saved placement.",
        "fix": "Release Space before drawing a stroke.",
        "screen": "workspace"
      }
    ],
    "sections": [
      {
        "title": "Rotation and input limits",
        "paragraphs": [
          "The persistent workspace supplies pan and zoom, not a general canvas-rotation tool. Camera roll is an authored scene property and should not be used merely to rotate your drawing surface.",
          "Physical tablet, trackpad and accessibility acceptance remain separate from synthetic input tests; check actual device behavior before relying on a production workflow."
        ]
      }
    ],
    "pitfalls": [
      {
        "problem": "The camera moves when you only want a closer view",
        "solution": "Choose Zoom Workspace, not Pan Camera; inspect whether CameraPan is the active tool."
      },
      {
        "problem": "Pressing Space while typing inserts text",
        "solution": "Leave the text field before using playback/navigation shortcuts."
      }
    ],
    "demo": "camera",
    "limits": [
      "No authored workspace-rotation tool is registered."
    ],
    "related": [
      "tool-pan-view",
      "tool-zoom-view",
      "tool-camera-pan",
      "workspace"
    ],
    "sourceFiles": [
      "apps/editor/src/ui/desktop.rs",
      "apps/editor/src/ui/tools.rs",
      "apps/editor/src/ui/commands.rs"
    ],
    "id": "canvas-navigation",
    "title": "Navigate the canvas",
    "summary": "Pan and zoom your workspace while keeping camera animation separate."
  },
  {
    "kind": "guide",
    "chapter": "drawing",
    "difficulty": "Beginner",
    "minutes": 8,
    "location": "Draw palette and Layers",
    "mode": "Setup and Animate",
    "shortcuts": [],
    "supports": [
      "Vector Path nodes"
    ],
    "requires": [],
    "intro": [
      "A vector shape references a geometry containing contours, anchors and optional cubic Bézier handles. Fill and outline belong to the shape. Groups hold shapes and provide hierarchy; there is no single monolithic “vector layer” containing an unlimited Moho curve network.",
      "Use Pen Path to place a path, Freehand to sample a uniform-width path, or Rectangle/Ellipse for clean primitives. Pressure Ink expands a variable-width gesture into ordinary filled contours. Each completed draw creates a new shape in the selected destination group or drawing cell."
    ],
    "options": [],
    "interactions": [],
    "steps": [
      {
        "title": "Create the destination",
        "layer": "A normal group",
        "tool": "Select Shape",
        "action": "Choose Draw → New Group and rename it Face.",
        "values": "Use a visible unlocked group.",
        "expected": "A container appears in Layers.",
        "verify": "Select Face before choosing a drawing tool.",
        "fix": "Expand the group if its children are hidden in the list.",
        "screen": "layers"
      },
      {
        "title": "Build the face silhouette",
        "layer": "Face group",
        "tool": "Draw Shape / Ellipse",
        "action": "Enable Fill, choose a skin color and drag an ellipse.",
        "values": "Use a larger vertical ellipse for the head.",
        "expected": "The head is a distinct vector shape.",
        "verify": "Q selects the head and Style displays its paints.",
        "fix": "If no shape appears, enable a fill or visible stroke and verify the destination.",
        "screen": "shapes"
      },
      {
        "title": "Add editable features",
        "layer": "Face group",
        "tool": "Pen Path",
        "action": "Draw a short three-point mouth and finish with Enter.",
        "values": "Fill Off; Stroke On; width 4 px; Smooth On.",
        "expected": "A separate curve appears.",
        "verify": "T in Setup reveals square anchors and circular handles.",
        "fix": "Select the mouth Path row rather than the Face group.",
        "screen": "curves"
      },
      {
        "title": "Refine a contour",
        "layer": "Mouth vector shape",
        "tool": "Edit Points",
        "action": "Drag one circular handle to change the curve.",
        "values": "Handles On; Move attached handles On.",
        "expected": "The curve changes without moving the whole head.",
        "verify": "Undo once and compare the silhouette.",
        "fix": "If text was selected, edit text or convert to outlines first.",
        "screen": "points"
      }
    ],
    "sections": [
      {
        "title": "Drawing in a character workflow",
        "paragraphs": [
          "Keep eyes, mouth, hands and limbs as named shapes or groups. Use simpler contours with enough points around a bend; too few points leave a sharp elbow, while an excessive number makes weight correction harder.",
          "Finish each draft before switching tools. Amber previews are temporary. Pen supports click placement and later handle editing; it is not a click-drag tangent pen or a Moho shared curve-network editor."
        ]
      },
      {
        "title": "Source reuse",
        "paragraphs": [
          "Independent duplicates can be reshaped separately. Linked copies share geometry, so moving a source point or splitting an edge affects every linked user. Their layer placement can remain separate."
        ]
      }
    ],
    "pitfalls": [
      {
        "problem": "Trying to edit a group’s points",
        "solution": "Expand the group and select an actual vector shape."
      },
      {
        "problem": "A fill closes an unwanted open silhouette",
        "solution": "Use Closed deliberately or draw a clean closed boundary; inspect the contour before region filling."
      }
    ],
    "demo": "curves",
    "limits": [
      "No multi-point/lasso editing or animated point dragging is provided by Edit Points.",
      "No standalone curvature tool, tangent-lock mode or shared curve-network tool is registered."
    ],
    "related": [
      "tool-pen",
      "tool-freehand",
      "tool-ellipse",
      "tool-edit-points",
      "topology"
    ],
    "sourceFiles": [
      "apps/editor/src/ui/art_ui.rs",
      "apps/editor/src/ui/points_ui.rs",
      "crates/scene-core/src/drawing.rs",
      "crates/scene-core/src/document.rs"
    ],
    "id": "vector-basics",
    "title": "Vector artwork from anchors and curves",
    "summary": "Understand shapes, contours, anchors and Bézier handles before drawing character parts.",
    "exampleProject": "simple-face"
  },
  {
    "kind": "tool",
    "chapter": "drawing",
    "difficulty": "Beginner",
    "minutes": 7,
    "location": "Tools → Fill → Select Shape",
    "mode": "Setup or Animate",
    "shortcuts": [
      "V, or Q"
    ],
    "supports": [
      "Vector paths",
      "Groups through Layers",
      "Images",
      "Raster paint layers",
      "Editable text"
    ],
    "requires": [
      "Finish or cancel any pending drawing before changing tools."
    ],
    "intro": [
      "Select Shape uses the editor’s existing artwork hit testing. A click selects artwork and shows its bounds; Style / Properties follows that selection. Use the Layers tree for an exact nested group or overlapping part.",
      "Selection does not create keys or move points. When inspecting a live frame, the displayed artwork is the evaluated frame; editability still depends on locks, drivers and source type."
    ],
    "options": [
      {
        "name": "Name",
        "default": "Selected layer name",
        "range": "Text",
        "effect": "Rename the active selected layer in Style."
      },
      {
        "name": "Fill",
        "default": "Shape’s existing state",
        "range": "On / Off and RGBA",
        "effect": "Enable or change a vector shape’s solid fill. Editing a linked style requires its own style workflow."
      },
      {
        "name": "Stroke",
        "default": "Shape’s existing state",
        "range": "On / Off and RGBA",
        "effect": "Enable or change an ordinary vector outline."
      },
      {
        "name": "Width",
        "default": "Existing width; fallback 4 px",
        "range": "0.1–200 px",
        "effect": "Set the selected vector outline width."
      },
      {
        "name": "Opacity",
        "default": "Group’s existing opacity",
        "range": "0–1",
        "effect": "Group opacity; available when a group is selected."
      },
      {
        "name": "Edit text…",
        "default": "Editable text selected",
        "range": "Button",
        "effect": "Open text authoring for source text."
      },
      {
        "name": "Raster mesh…",
        "default": "Image or paint layer selected",
        "range": "Button",
        "effect": "Open the selected raster/image deformation controls."
      },
      {
        "name": "Layer settings…",
        "default": "Selection present",
        "range": "Button",
        "effect": "Open detailed transforms, parent, properties and group compositing."
      }
    ],
    "interactions": [
      {
        "action": "Click visible artwork",
        "result": "Select the hit shape/layer and clear point selection."
      },
      {
        "action": "Click an exact row in Layers",
        "result": "Select that shape/group even when artwork overlaps."
      },
      {
        "action": "Right-drag / Shift+right-drag",
        "result": "Pan / zoom the workspace without editing the selection."
      }
    ],
    "steps": [
      {
        "title": "Select a face feature",
        "layer": "Mouth Path",
        "tool": "Select Shape",
        "action": "Press Q and click the mouth stroke.",
        "values": "Click within its painted/hit-tested area.",
        "expected": "The mouth has an outlined selection box.",
        "verify": "Its name and paints appear in Style.",
        "fix": "Choose its row in Layers if another part wins the click.",
        "screen": "shapes"
      },
      {
        "title": "Inspect without moving",
        "layer": "Mouth Path",
        "tool": "Select Shape",
        "action": "Click another shape and return to the mouth.",
        "values": "No drag transform tool.",
        "expected": "Selection changes; geometry and keys stay unchanged.",
        "verify": "Inspect Timeline and Undo availability.",
        "fix": "If bones intercept a click, use Q or choose the layer row.",
        "screen": "layers"
      },
      {
        "title": "Adjust a simple fill",
        "layer": "An unlinked filled Path",
        "tool": "Select Shape",
        "action": "Change Fill color in Style.",
        "values": "Choose a new RGBA color in Setup.",
        "expected": "The selected shape changes color.",
        "verify": "Undo and redo once to confirm the intended shape.",
        "fix": "Detach a linked style before local paint changes.",
        "screen": "shapes"
      }
    ],
    "sections": [
      {
        "title": "Usage tip",
        "paragraphs": [
          "Select Shape is a good inspection tool between authoring steps. Use Move Layer for movement and Edit Points for contour changes; clear naming in Layers makes precise selection faster."
        ]
      }
    ],
    "pitfalls": [
      {
        "problem": "A click finds the wrong overlapping piece",
        "solution": "Select the named layer in Layers; check visible parents and exposure state."
      },
      {
        "problem": "Selecting several layers changes only one property",
        "solution": "Properties act on the active layer. Bulk selection supports structural layer operations, not a shared multi-layer transform gizmo."
      }
    ],
    "demo": "transforms",
    "limits": [],
    "related": [
      "tool-edit-points",
      "tool-move-layer",
      "layer-management",
      "fill-stroke-styles"
    ],
    "sourceFiles": [
      "apps/editor/src/ui/tools.rs",
      "apps/editor/src/ui/desktop.rs",
      "apps/editor/src/ui.rs",
      "apps/editor/src/picking.rs"
    ],
    "id": "tool-select-shape",
    "toolId": "SelectShape",
    "icon": "Pointer",
    "title": "Select Shape",
    "summary": "Pick artwork and inspect its local paints without authoring a transform."
  },
  {
    "kind": "tool",
    "chapter": "drawing",
    "difficulty": "Beginner",
    "minutes": 7,
    "location": "Tools → Draw → Edit Points",
    "mode": "Setup only",
    "shortcuts": [
      "T",
      "Shift-drag: constrain to canvas X/Y",
      "Alt/Option-drag: leave attached handles",
      "Cmd/Ctrl-click: choose a second anchor for topology",
      "Delete/Backspace: delete selected point",
      "Escape: cancel drag / clear point selection"
    ],
    "supports": [
      "Vector Path geometry; ordinary outlines after text conversion"
    ],
    "requires": [
      "Setup mode.",
      "A visible unlocked vector shape and unlocked linked users.",
      "The chosen drawing cell must be exposed; transforms must be invertible.",
      "Finish any pending drawing."
    ],
    "intro": [
      "Square controls are anchors and circular controls are Bézier handles. Click one to inspect it, then drag it or enter local X/Y coordinates. Shift constrains the drag in canvas axes; Alt/Option leaves attached handles where they were.",
      "A point drag is previewed until release. Escape discards the active preview. The released change affects the source geometry, including linked copies and every frame reusing that source."
    ],
    "options": [
      {
        "name": "Handles",
        "default": "On",
        "range": "On / Off",
        "effect": "Show circular Bézier control handles and their guides; anchors remain square."
      },
      {
        "name": "Auto snap / Anchor snap",
        "default": "Off",
        "range": "On / Off",
        "effect": "Snap a dragged anchor to another anchor of the selected geometry within 10 screen pixels. This aligns positions; it does not weld identities."
      },
      {
        "name": "Edit points / Insert anchor",
        "default": "Edit points",
        "range": "Two modes",
        "effect": "Choose dragging existing controls or splitting an existing edge. The Insert Anchor palette tool chooses the second mode."
      },
      {
        "name": "Move attached handles",
        "default": "On",
        "range": "On / Off",
        "effect": "Moving an anchor also moves its attached handles. Hold Alt/Option during a drag to leave them in place."
      },
      {
        "name": "Grid snap",
        "default": "Off",
        "range": "On / Off",
        "effect": "Quantize drag displacement in canvas axes."
      },
      {
        "name": "Grid spacing",
        "default": "10 px",
        "range": "0.1–1000 px",
        "effect": "Grid step used when Grid snap is enabled; numeric coordinates retain their entered precision."
      },
      {
        "name": "Point IDs",
        "default": "Off",
        "range": "On / Off",
        "effect": "Show persistent control-point identifiers. These identifiers are useful when checking shared geometry and bindings."
      },
      {
        "name": "Position X / Y",
        "default": "Selected point’s local coordinates",
        "range": "−1,000,000–1,000,000 px",
        "effect": "Edit the selected anchor or handle numerically, with up to three displayed decimals. The position belongs to the shape’s local space."
      },
      {
        "name": "Contour",
        "default": "First available contour",
        "range": "Contours in the selected geometry",
        "effect": "Choose the contour to open or close."
      },
      {
        "name": "Split position",
        "default": "50%",
        "range": "0.1–99.9%",
        "effect": "Position on the inspected edge. Canvas insertion uses the closest parameter to the click."
      },
      {
        "name": "Insert anchor",
        "default": "No edge selected",
        "range": "Selected interior edge",
        "effect": "Split a line or cubic. Cubic subdivision preserves the existing curve."
      },
      {
        "name": "Delete point",
        "default": "No point selected",
        "range": "Selected anchor or handle",
        "effect": "Delete an anchor and join its surviving neighbors with a straight edge; deleting a handle straightens its segment."
      },
      {
        "name": "Open contour / Close contour",
        "default": "Matches selected contour",
        "range": "Open / Closed",
        "effect": "Change closure explicitly; this is not a pixel gap closer."
      },
      {
        "name": "Second anchor",
        "default": "None",
        "range": "Cmd/Ctrl-click another anchor",
        "effect": "Choose a same-shape pair for Join endpoints or Weld anchors."
      },
      {
        "name": "Weld tolerance",
        "default": "1 px",
        "range": "0.000001–100 px",
        "effect": "Weld shares the first anchor identity within this tolerance; coincident open ends are joined."
      },
      {
        "name": "Join endpoints",
        "default": "No pair selected",
        "range": "Two open endpoints",
        "effect": "Connect eligible open ends; inspect contour closure afterward."
      },
      {
        "name": "Repair tolerance",
        "default": "0.01 px",
        "range": "0.000001–20 px",
        "effect": "Threshold for Repair collapsed edges & seams."
      },
      {
        "name": "Remove point tracks/correctives and empty actions/clips",
        "default": "Off",
        "range": "Explicit cleanup checkbox when dependencies exist",
        "effect": "Topology changes with point-animation or corrective dependencies are blocked until this cleanup is chosen. Undo restores removed data."
      }
    ],
    "interactions": [
      {
        "action": "Click an anchor or handle",
        "result": "Select a single control point and display local coordinates."
      },
      {
        "action": "Drag the selected control",
        "result": "Preview a move; release commits one edit."
      },
      {
        "action": "Cmd/Ctrl-click another anchor",
        "result": "Choose a secondary anchor for Join/Weld; this is not multi-point transform selection."
      },
      {
        "action": "Click an edge",
        "result": "Inspect its split parameter; use Insert Anchor to split directly."
      }
    ],
    "steps": [
      {
        "title": "Expose editable controls",
        "layer": "A curved vector shape",
        "tool": "Edit Points",
        "action": "Click Setup, select its Path row and press T.",
        "values": "Handles On.",
        "expected": "Anchors, handles and guides become visible.",
        "verify": "A square anchor and circular handles can be identified.",
        "fix": "Show/unlock the shape and all linked users; choose the current cell exposure.",
        "screen": "points"
      },
      {
        "title": "Move a contour corner",
        "layer": "Same Path",
        "tool": "Edit Points",
        "action": "Drag one square anchor while holding Shift.",
        "values": "Move attached handles On.",
        "expected": "The anchor moves on canvas X or Y; its handles follow.",
        "verify": "Release and Undo once to test the single edit.",
        "fix": "If the whole layer moves, activate T after selecting the Path.",
        "screen": "points"
      },
      {
        "title": "Tune the curvature",
        "layer": "Same Path",
        "tool": "Edit Points",
        "action": "Drag one circular handle, then inspect Position X/Y.",
        "values": "Coordinates are shape-local px.",
        "expected": "The adjacent cubic curve changes.",
        "verify": "Compare the curve’s tangent near the anchor.",
        "fix": "Turn Handles On; imported straight segments may have no handles.",
        "screen": "curves"
      },
      {
        "title": "Make a precise adjustment",
        "layer": "Same Path and selected point",
        "tool": "Edit Points",
        "action": "Enter a small X or Y change in Style / Properties.",
        "values": "For example add 5 px to X.",
        "expected": "Only the chosen point and configured attached handles change.",
        "verify": "Check the point coordinate and outline.",
        "fix": "Do not enter world coordinates into the local fields.",
        "screen": "points"
      }
    ],
    "sections": [
      {
        "title": "Professional usage",
        "paragraphs": [
          "Keep the major contour anchors stable and use handles to refine a smooth outline. Use the coordinate fields when exact local placement matters, and reserve anchor snap for alignment before a deliberate weld.",
          "An anchor and its handles can have different skin weights. Keep adjacent-handle behavior consistent between geometry editing and weight correction to avoid odd tangents at a bend."
        ]
      }
    ],
    "pitfalls": [
      {
        "problem": "T is disabled at frame 0",
        "solution": "Click Setup. Frame 0 is an ordinary animation frame."
      },
      {
        "problem": "Point movement changes a second shape",
        "solution": "They share geometry. Create an independent duplicate for a different contour."
      },
      {
        "problem": "A locked linked copy prevents editing",
        "solution": "Unlock every user of that geometry, not only the active shape."
      },
      {
        "problem": "Deleting a handle changes the whole segment to a line",
        "solution": "That is the implemented deletion rule. Undo, then move the handle if you wanted a curvature change."
      }
    ],
    "demo": "curves",
    "limits": [
      "Single-point editing only; there is no multi-point marquee/lasso transform.",
      "No animated point drag or dedicated curvature/tangent-lock tool.",
      "Editable text must be converted to outlines before point edits."
    ],
    "related": [
      "tool-insert-anchor",
      "tool-pen",
      "topology",
      "point-binding"
    ],
    "sourceFiles": [
      "apps/editor/src/ui/points_ui.rs",
      "apps/editor/src/ui/topology_ui.rs",
      "apps/editor/src/drawing.rs",
      "crates/scene-core/src/editing/topology_edit.rs"
    ],
    "id": "tool-edit-points",
    "toolId": "EditPoints",
    "icon": "Points",
    "title": "Edit Points",
    "summary": "Move one vector anchor or Bézier handle in Setup, with attached-handle, axis and snap controls.",
    "exampleProject": "simple-face"
  },
  {
    "kind": "tool",
    "chapter": "drawing",
    "difficulty": "Beginner",
    "minutes": 7,
    "location": "Tools → Draw → Insert Anchor",
    "mode": "Setup only",
    "shortcuts": [
      "No dedicated activation key",
      "Escape: cancel/clear point selection"
    ],
    "supports": [
      "Vector Path geometry"
    ],
    "requires": [
      "Setup mode.",
      "An exposed visible unlocked vector shape; linked users must also be editable.",
      "Review point-animation/corrective dependencies before topology changes."
    ],
    "intro": [
      "Insert Anchor adds an anchor at the clicked interior location on an existing edge. Cubic subdivision is exact, so a successful split preserves the visible curve. A click needs to be within 10 screen pixels of an edge, away from its endpoints.",
      "Use the Topology inspector for an exact Split position. All shapes and clipping users sharing the geometry change together; weighted bindings interpolate influences for inserted controls."
    ],
    "options": [
      {
        "name": "Handles",
        "default": "On",
        "range": "On / Off",
        "effect": "Show circular Bézier control handles and their guides; anchors remain square."
      },
      {
        "name": "Auto snap / Anchor snap",
        "default": "Off",
        "range": "On / Off",
        "effect": "Snap a dragged anchor to another anchor of the selected geometry within 10 screen pixels. This aligns positions; it does not weld identities."
      },
      {
        "name": "Edit points / Insert anchor",
        "default": "Edit points",
        "range": "Two modes",
        "effect": "Choose dragging existing controls or splitting an existing edge. The Insert Anchor palette tool chooses the second mode."
      },
      {
        "name": "Move attached handles",
        "default": "On",
        "range": "On / Off",
        "effect": "Moving an anchor also moves its attached handles. Hold Alt/Option during a drag to leave them in place."
      },
      {
        "name": "Grid snap",
        "default": "Off",
        "range": "On / Off",
        "effect": "Quantize drag displacement in canvas axes."
      },
      {
        "name": "Grid spacing",
        "default": "10 px",
        "range": "0.1–1000 px",
        "effect": "Grid step used when Grid snap is enabled; numeric coordinates retain their entered precision."
      },
      {
        "name": "Point IDs",
        "default": "Off",
        "range": "On / Off",
        "effect": "Show persistent control-point identifiers. These identifiers are useful when checking shared geometry and bindings."
      },
      {
        "name": "Position X / Y",
        "default": "Selected point’s local coordinates",
        "range": "−1,000,000–1,000,000 px",
        "effect": "Edit the selected anchor or handle numerically, with up to three displayed decimals. The position belongs to the shape’s local space."
      },
      {
        "name": "Contour",
        "default": "First available contour",
        "range": "Contours in the selected geometry",
        "effect": "Choose the contour to open or close."
      },
      {
        "name": "Split position",
        "default": "50%",
        "range": "0.1–99.9%",
        "effect": "Position on the inspected edge. Canvas insertion uses the closest parameter to the click."
      },
      {
        "name": "Insert anchor",
        "default": "No edge selected",
        "range": "Selected interior edge",
        "effect": "Split a line or cubic. Cubic subdivision preserves the existing curve."
      },
      {
        "name": "Delete point",
        "default": "No point selected",
        "range": "Selected anchor or handle",
        "effect": "Delete an anchor and join its surviving neighbors with a straight edge; deleting a handle straightens its segment."
      },
      {
        "name": "Open contour / Close contour",
        "default": "Matches selected contour",
        "range": "Open / Closed",
        "effect": "Change closure explicitly; this is not a pixel gap closer."
      },
      {
        "name": "Second anchor",
        "default": "None",
        "range": "Cmd/Ctrl-click another anchor",
        "effect": "Choose a same-shape pair for Join endpoints or Weld anchors."
      },
      {
        "name": "Weld tolerance",
        "default": "1 px",
        "range": "0.000001–100 px",
        "effect": "Weld shares the first anchor identity within this tolerance; coincident open ends are joined."
      },
      {
        "name": "Join endpoints",
        "default": "No pair selected",
        "range": "Two open endpoints",
        "effect": "Connect eligible open ends; inspect contour closure afterward."
      },
      {
        "name": "Repair tolerance",
        "default": "0.01 px",
        "range": "0.000001–20 px",
        "effect": "Threshold for Repair collapsed edges & seams."
      },
      {
        "name": "Remove point tracks/correctives and empty actions/clips",
        "default": "Off",
        "range": "Explicit cleanup checkbox when dependencies exist",
        "effect": "Topology changes with point-animation or corrective dependencies are blocked until this cleanup is chosen. Undo restores removed data."
      }
    ],
    "interactions": [
      {
        "action": "Hover near an edge",
        "result": "Highlight the candidate edge and split marker."
      },
      {
        "action": "Click the edge interior",
        "result": "Split at the closest curve parameter and select the new anchor."
      },
      {
        "action": "Use Topology → Split position, then Insert anchor",
        "result": "Split at the entered percentage on the inspected edge."
      }
    ],
    "steps": [
      {
        "title": "Choose the source edge",
        "layer": "A curved arm Path",
        "tool": "Insert Anchor",
        "action": "In Setup select the Path and activate Insert Anchor from Draw.",
        "values": "Zoom close enough to distinguish the edge.",
        "expected": "A hovered interior edge highlights.",
        "verify": "The split marker follows the candidate parameter.",
        "fix": "Choose the correct shape and avoid an endpoint or a blank exposure.",
        "screen": "points"
      },
      {
        "title": "Add a bend control",
        "layer": "Same Path",
        "tool": "Insert Anchor",
        "action": "Click halfway along the desired curve.",
        "values": "Or enter Split position 50% and click Insert anchor.",
        "expected": "A new anchor appears without changing the silhouette.",
        "verify": "Use T and inspect the new anchor/handles.",
        "fix": "If dependencies block the edit, inspect Shared geometry & animation before choosing cleanup.",
        "screen": "points"
      },
      {
        "title": "Verify deformation data",
        "layer": "Bound arm Path",
        "tool": "Point Weights",
        "action": "Choose Point Weights and click the inserted control.",
        "values": "Keep the same allowed bones.",
        "expected": "Its weights are present and normalized.",
        "verify": "Test Bones shows a continuous bend.",
        "fix": "Undo the topology change if you need to preserve existing point tracks/correctives.",
        "screen": "weights"
      }
    ],
    "sections": [
      {
        "title": "Choose topology early",
        "paragraphs": [
          "Add enough bend controls before animating. If point tracks, action point tracks or correctives already depend on this geometry, the explicit cleanup checkbox removes affected dependencies and empty actions/clips; it is an undoable but material edit.",
          "Identical shared edges, including reversed edges, subdivide together. Anchor snap only matches coordinates; use Weld anchors separately if identities must merge."
        ]
      }
    ],
    "pitfalls": [
      {
        "problem": "Clicking an endpoint adds nothing",
        "solution": "Insert into the edge interior; the controller excludes parameters very near 0 and 1."
      },
      {
        "problem": "The silhouette changes after insertion",
        "solution": "An exact cubic split should preserve it. Undo and check whether you also moved a point or selected a different edge."
      },
      {
        "problem": "Insertion is blocked on animated artwork",
        "solution": "Review the dependency counts; create an independent source or explicitly authorize the inspector cleanup."
      }
    ],
    "demo": "points",
    "limits": [],
    "related": [
      "tool-edit-points",
      "topology",
      "point-binding"
    ],
    "sourceFiles": [
      "apps/editor/src/ui/tools.rs",
      "apps/editor/src/ui/topology_ui.rs",
      "crates/scene-core/src/topology.rs",
      "crates/scene-core/src/editing/topology_edit.rs"
    ],
    "id": "tool-insert-anchor",
    "toolId": "InsertAnchor",
    "icon": "Plus",
    "title": "Insert Anchor",
    "summary": "Split an existing line or cubic edge without redrawing the contour."
  },
  {
    "kind": "tool",
    "chapter": "drawing",
    "difficulty": "Beginner",
    "minutes": 7,
    "location": "Tools → Draw → Pen Path",
    "mode": "Setup recommended for source artwork; draws into the current destination/exposed cell",
    "shortcuts": [
      "A",
      "Enter/Return: finish",
      "Backspace/Delete: remove last draft point",
      "Escape: cancel",
      "Double-click: finish",
      "[ / ]: decrease / increase the active size"
    ],
    "supports": [
      "New vector shapes inside groups or exposed drawing cells"
    ],
    "requires": [
      "A visible unlocked destination group/cell with an invertible transform.",
      "At least Fill, Stroke or a saved style enabled.",
      "No pending draft from another tool."
    ],
    "intro": [
      "Click to place anchors. Pen Path can make a straight or smoothed open/closed curve; after finishing, use Edit Points to refine actual Bézier handles. This is the current partial Add Point mapping, not a Moho curve-network tool.",
      "The draft captures its destination, paints, smooth/closed state and view context when the first point is placed. Changing tools is blocked until you finish or cancel it."
    ],
    "options": [
      {
        "name": "Fill",
        "default": "Off",
        "range": "On / Off",
        "effect": "Create a fill on new artwork. Fill color initially uses RGBA 0.95, 0.48, 0.24, 1; a saved style can supply a different fill."
      },
      {
        "name": "Stroke",
        "default": "On",
        "range": "On / Off",
        "effect": "Create an outline. Initial stroke RGBA is 0.16, 0.35, 0.32, 1."
      },
      {
        "name": "Stroke width",
        "default": "4 px",
        "range": "0.1–200 px",
        "effect": "Width of the ordinary vector outline; enabled when Stroke is on."
      },
      {
        "name": "Fill and Stroke color",
        "default": "Orange fill; dark teal stroke",
        "range": "RGBA including alpha",
        "effect": "Set the next shape’s paints in Style / Properties. Settings are captured when the draft starts."
      },
      {
        "name": "Saved styles",
        "default": "None selected",
        "range": "Project styles",
        "effect": "Create, select, update, link or detach a reusable vector style in the Saved styles disclosure. A selected style takes precedence over local paints."
      },
      {
        "name": "Finish / Cancel",
        "default": "No draft",
        "range": "During a draft",
        "effect": "Finish commits one drawing; Cancel or Escape discards it. Finish or cancel before switching tools."
      },
      {
        "name": "Smooth",
        "default": "On",
        "range": "On / Off",
        "effect": "Generate a smooth curve through the sampled anchor positions; turn off for straight connected segments."
      },
      {
        "name": "Closed",
        "default": "Off",
        "range": "On / Off",
        "effect": "Finish as a closed contour. With three or more draft points you can also click near the first anchor to close."
      },
      {
        "name": "Remove last point",
        "default": "Available during a draft",
        "range": "Button or Backspace",
        "effect": "Remove the final pending anchor."
      },
      {
        "name": "Close & finish",
        "default": "Available in the retained drawing form with ≥3 points",
        "range": "Button",
        "effect": "Close the path and commit the drawing."
      }
    ],
    "interactions": [
      {
        "action": "Click on the canvas",
        "result": "Start a draft or append an anchor."
      },
      {
        "action": "Click within 8 screen pixels of the first point after at least three points",
        "result": "Close and finish the contour."
      },
      {
        "action": "Double-click or Enter",
        "result": "Finish using the chosen closure setting."
      },
      {
        "action": "Backspace",
        "result": "Remove the last pending anchor; committed artwork is unchanged."
      },
      {
        "action": "Escape",
        "result": "Cancel the pending path."
      }
    ],
    "steps": [
      {
        "title": "Set the mouth style",
        "layer": "Face group",
        "tool": "Pen Path",
        "action": "Press A, turn Fill Off and Stroke On.",
        "values": "Width 4 px; Smooth On; Closed Off.",
        "expected": "The next path will be a visible open curve.",
        "verify": "The Style colors and context bar show the intended settings.",
        "fix": "Select Face or its cell rather than a blank exposure layer.",
        "screen": "drawing"
      },
      {
        "title": "Place the curve",
        "layer": "Face group",
        "tool": "Pen Path",
        "action": "Click left mouth corner, a lower middle point and right corner.",
        "values": "Three distinct points; do not click the first point to finish.",
        "expected": "An amber open path is previewed.",
        "verify": "The draft is visible before the project changes.",
        "fix": "Use Backspace to remove a misplaced last anchor.",
        "screen": "curves"
      },
      {
        "title": "Finish and refine",
        "layer": "New mouth Path",
        "tool": "Pen Path, then Edit Points",
        "action": "Press Enter; click Setup and press T if necessary.",
        "values": "Keep Handles On.",
        "expected": "The path commits; editable controls appear with T.",
        "verify": "Undo once removes the completed draw.",
        "fix": "If Enter is going into text, leave the focused field first.",
        "screen": "points"
      }
    ],
    "sections": [
      {
        "title": "Professional usage",
        "paragraphs": [
          "Place anchors at meaningful contour changes instead of tracing every pixel. For a sharp graphic corner, draw with Smooth Off; for a soft face feature, start with Smooth On and refine the generated handles afterward."
        ]
      }
    ],
    "pitfalls": [
      {
        "problem": "A nearly closed shape does not region-fill",
        "solution": "Close it deliberately. Visual proximity is not contour closure."
      },
      {
        "problem": "Dragging a new pen anchor does not define its tangent",
        "solution": "This pen uses click placement; finish and edit Bézier handles with T."
      },
      {
        "problem": "A path is invisible",
        "solution": "Enable an opaque fill or stroke, or select a style that contains visible paint."
      }
    ],
    "demo": "points",
    "limits": [
      "Maximum 4096 sampled draft points.",
      "No dedicated tangent-on-creation gesture or cross-shape shared curve-network operation."
    ],
    "related": [
      "tool-freehand",
      "tool-edit-points",
      "tool-vector-fill",
      "vector-basics"
    ],
    "sourceFiles": [
      "apps/editor/src/ui/tools.rs",
      "apps/editor/src/ui/art_ui.rs",
      "crates/scene-core/src/drawing.rs"
    ],
    "id": "tool-pen",
    "toolId": "Pen",
    "icon": "Pen",
    "title": "Pen Path",
    "summary": "Place a path one anchor at a time, review its draft and finish it explicitly.",
    "exampleProject": "simple-face"
  },
  {
    "kind": "tool",
    "chapter": "drawing",
    "difficulty": "Beginner",
    "minutes": 7,
    "location": "Tools → Draw → Freehand",
    "mode": "Current drawing destination/exposure; Setup recommended for source design",
    "shortcuts": [
      "F",
      "Escape: cancel current stroke",
      "[ / ]: decrease / increase the active size"
    ],
    "supports": [
      "New vector Paths in groups or exposed cells"
    ],
    "requires": [
      "A visible unlocked drawing destination.",
      "A visible fill, stroke or saved style."
    ],
    "intro": [
      "Freehand samples your drag and commits on release. It uses a uniform ordinary outline width, unlike Pressure Ink, whose varying width becomes a filled silhouette. The retained drawing form calls this mode Pencil.",
      "Use Smooth to soften the sampled path and Closed to connect its ends. Both settings are captured when the stroke starts."
    ],
    "options": [
      {
        "name": "Fill",
        "default": "Off",
        "range": "On / Off",
        "effect": "Create a fill on new artwork. Fill color initially uses RGBA 0.95, 0.48, 0.24, 1; a saved style can supply a different fill."
      },
      {
        "name": "Stroke",
        "default": "On",
        "range": "On / Off",
        "effect": "Create an outline. Initial stroke RGBA is 0.16, 0.35, 0.32, 1."
      },
      {
        "name": "Stroke width",
        "default": "4 px",
        "range": "0.1–200 px",
        "effect": "Width of the ordinary vector outline; enabled when Stroke is on."
      },
      {
        "name": "Fill and Stroke color",
        "default": "Orange fill; dark teal stroke",
        "range": "RGBA including alpha",
        "effect": "Set the next shape’s paints in Style / Properties. Settings are captured when the draft starts."
      },
      {
        "name": "Saved styles",
        "default": "None selected",
        "range": "Project styles",
        "effect": "Create, select, update, link or detach a reusable vector style in the Saved styles disclosure. A selected style takes precedence over local paints."
      },
      {
        "name": "Finish / Cancel",
        "default": "No draft",
        "range": "During a draft",
        "effect": "Finish commits one drawing; Cancel or Escape discards it. Finish or cancel before switching tools."
      },
      {
        "name": "Smooth",
        "default": "On",
        "range": "On / Off",
        "effect": "Create a smoothed curve instead of straight sampled segments."
      },
      {
        "name": "Closed",
        "default": "Off",
        "range": "On / Off",
        "effect": "Close the finished path; use deliberately for a silhouette."
      }
    ],
    "interactions": [
      {
        "action": "Primary-button drag",
        "result": "Sample the stroke; visible draft follows the gesture."
      },
      {
        "action": "Release",
        "result": "Commit one vector shape and one undo step."
      },
      {
        "action": "Escape while drawing",
        "result": "Discard the draft."
      },
      {
        "action": "Space-drag / right-drag",
        "result": "Navigate instead of drawing."
      }
    ],
    "steps": [
      {
        "title": "Choose a line style",
        "layer": "Face group",
        "tool": "Freehand",
        "action": "Press F and configure a dark stroke.",
        "values": "Fill Off; Stroke On; width 4 px; Smooth On.",
        "expected": "The tool is ready for a uniform line.",
        "verify": "Context bar says Freehand.",
        "fix": "Finish any preceding Pen draft.",
        "screen": "drawing"
      },
      {
        "title": "Draw a brow",
        "layer": "Face group",
        "tool": "Freehand",
        "action": "Drag a short curved eyebrow and release.",
        "values": "Keep the gesture short and clean.",
        "expected": "A new vector path appears.",
        "verify": "Select it with Q, then inspect its controls with T in Setup.",
        "fix": "If the stroke never appears, check the destination and stroke alpha.",
        "screen": "curves"
      },
      {
        "title": "Simplify the result",
        "layer": "New brow Path",
        "tool": "Edit Points",
        "action": "Use T to reposition a small number of controls.",
        "values": "One point at a time.",
        "expected": "A cleaner eyebrow silhouette.",
        "verify": "Compare the rendered curve at normal zoom.",
        "fix": "Use Undo and redraw if the stroke is too dense.",
        "screen": "points"
      }
    ],
    "sections": [
      {
        "title": "Professional usage",
        "paragraphs": [
          "Use freehand for sketch-like contours and expressive eyebrows. Prefer Pen or primitives for clean mechanical shapes, and Pressure Ink when variable width is central to the design."
        ]
      }
    ],
    "pitfalls": [
      {
        "problem": "Tablet pressure does not vary Freehand width",
        "solution": "Choose Pressure Ink for width from pressure."
      },
      {
        "problem": "A closed stroke produces an unexpected interior",
        "solution": "Turn Closed Off for brows/mouth lines and use Fill only for intended silhouettes."
      }
    ],
    "demo": "curves",
    "limits": [
      "Draft sample cap is 4096; samples normally need about 2 document px of movement.",
      "This is vector freehand, not a raster brush."
    ],
    "related": [
      "tool-ink",
      "tool-pen",
      "tool-edit-points"
    ],
    "sourceFiles": [
      "apps/editor/src/ui/art_ui.rs",
      "apps/editor/src/ui/tools.rs",
      "crates/scene-core/src/drawing.rs"
    ],
    "id": "tool-freehand",
    "toolId": "Freehand",
    "icon": "Pen",
    "title": "Freehand",
    "summary": "Draw an ordinary uniform-width vector path with a drag.",
    "exampleProject": "simple-face"
  },
  {
    "kind": "tool",
    "chapter": "drawing",
    "difficulty": "Beginner",
    "minutes": 7,
    "location": "Tools → Draw → Pressure Ink",
    "mode": "Current vector drawing destination/exposure",
    "shortcuts": [
      "I (B also works when a paint layer is not selected)",
      "Escape: cancel",
      "[ / ]: decrease / increase the active size"
    ],
    "supports": [
      "New filled vector Paths"
    ],
    "requires": [
      "Visible unlocked destination group or exposed cell.",
      "A compatible pressure device is optional; a mouse uses full pressure."
    ],
    "intro": [
      "Pressure Ink expands a sampled centerline into a filled vector silhouette. The final artwork uses the brush color as fill and has no ordinary outline; you can edit its resulting anchors, rig it and save it like other vectors.",
      "Pressure affects width. A mouse uses full width, and start/end tapers still provide expressive ends. The device sample appears in Style; waiting for tablet pressure does not block mouse drawing."
    ],
    "options": [
      {
        "name": "Brush color",
        "default": "RGBA 0.16, 0.35, 0.32, 1",
        "range": "RGBA",
        "effect": "Color of the generated filled ink contour."
      },
      {
        "name": "Diameter / Size",
        "default": "12 px",
        "range": "0.1–200 px",
        "effect": "Maximum stroke diameter."
      },
      {
        "name": "Pressure / Use tablet pressure",
        "default": "On",
        "range": "On / Off",
        "effect": "Use available pressure; when off, use uniform pressure before tapering."
      },
      {
        "name": "Min pressure width",
        "default": "10%",
        "range": "1–100%",
        "effect": "Minimum fraction of diameter at low pressure."
      },
      {
        "name": "Response",
        "default": "1×",
        "range": "0.25–4×",
        "effect": "Pressure response exponent; changes how width responds across the pressure range."
      },
      {
        "name": "Start taper",
        "default": "0%",
        "range": "0–100%",
        "effect": "Taper the start over this fraction of the stroke length."
      },
      {
        "name": "End taper",
        "default": "0%",
        "range": "0–100%",
        "effect": "Taper the end over this fraction of the stroke length."
      },
      {
        "name": "Smoothing",
        "default": "35%",
        "range": "0–100%",
        "effect": "Smooth centerline samples before expanding the ink."
      },
      {
        "name": "Round ink",
        "default": "Default InkStyle",
        "range": "Preset",
        "effect": "Reset to 12 px, 10% minimum, response 1, zero tapers, smoothing 35%."
      },
      {
        "name": "Marker",
        "default": "Not initially selected",
        "range": "Preset",
        "effect": "Set diameter 28 px, minimum 55%, response 0.7 and smoothing 15%; other InkStyle fields reset to defaults."
      },
      {
        "name": "Tapered",
        "default": "Not initially selected",
        "range": "Preset",
        "effect": "Set diameter 16 px and both tapers to 30%; other InkStyle fields reset to defaults."
      },
      {
        "name": "Finish / Cancel",
        "default": "During a draft",
        "range": "Buttons or release / Escape",
        "effect": "A stroke or dot commits on release. Cancel discards the preview."
      }
    ],
    "interactions": [
      {
        "action": "Drag with a pen or mouse",
        "result": "Preview expanded ink; pressure samples affect width if enabled."
      },
      {
        "action": "Click without a drag",
        "result": "Create a filled vector dot."
      },
      {
        "action": "Release",
        "result": "Commit the expanded silhouette."
      },
      {
        "action": "Touch cancel / Escape",
        "result": "Discard the temporary stroke."
      }
    ],
    "steps": [
      {
        "title": "Prepare a tapered eyebrow",
        "layer": "Face group",
        "tool": "Pressure Ink",
        "action": "Choose Pressure Ink and click Tapered.",
        "values": "Diameter 16 px; tapers 30% / 30%; choose a dark Brush color.",
        "expected": "The next stroke will narrow at both ends.",
        "verify": "The advanced Response & taper disclosure shows the values.",
        "fix": "Use a visible unlocked group, not the exposure-control row.",
        "screen": "drawing"
      },
      {
        "title": "Draw the gesture",
        "layer": "Face group",
        "tool": "Pressure Ink",
        "action": "Drag an arc above the eye and release.",
        "values": "Use mouse full pressure or varied tablet pressure.",
        "expected": "A filled vector ink brow appears.",
        "verify": "Q selects one new filled shape.",
        "fix": "If the tablet sample is absent, test with mouse and inspect the device status.",
        "screen": "curves"
      },
      {
        "title": "Inspect the silhouette",
        "layer": "Ink Path",
        "tool": "Edit Points",
        "action": "Enter Setup and press T.",
        "values": "Handles On.",
        "expected": "Controls follow the expanded outline, not just the original centerline.",
        "verify": "Move a contour control and Undo.",
        "fix": "Do not expect an editable pressure centerline after commit.",
        "screen": "points"
      }
    ],
    "sections": [
      {
        "title": "Professional usage",
        "paragraphs": [
          "Choose tapers before drawing with a mouse. Keep strokes short enough to inspect their silhouette and use fewer large gestures for readable character features. Since the committed result is filled geometry, line-width changes afterward use contour editing or layer scaling."
        ]
      }
    ],
    "pitfalls": [
      {
        "problem": "Changing ordinary stroke width has no effect on ink thickness",
        "solution": "The result is a filled silhouette. Redraw with a different diameter or edit its outline geometry."
      },
      {
        "problem": "The preview stops collecting samples",
        "solution": "The 1024-sample cap was reached. Release to finish or Escape to discard. Long gestures can be split into multiple strokes."
      }
    ],
    "demo": "curves",
    "limits": [
      "No editable live pressure centerline remains after expansion.",
      "Pressure hardware acceptance depends on the actual device; mouse fallback is implemented."
    ],
    "related": [
      "tool-freehand",
      "tool-edit-points",
      "fill-stroke-styles"
    ],
    "sourceFiles": [
      "apps/editor/src/ui/brush_ui.rs",
      "apps/editor/src/ui/art_ui.rs",
      "crates/scene-core/src/brush.rs"
    ],
    "id": "tool-ink",
    "toolId": "Ink",
    "icon": "Brush",
    "title": "Pressure Ink",
    "summary": "Draw pressure-sensitive or tapered vector ink that becomes editable filled artwork.",
    "exampleProject": "simple-face"
  },
  {
    "kind": "tool",
    "chapter": "drawing",
    "difficulty": "Beginner",
    "minutes": 7,
    "location": "Tools → Draw → Draw Shape / Rectangle",
    "mode": "Current vector drawing destination/exposed cell",
    "shortcuts": [
      "S",
      "Shift: square",
      "Alt/Option: from center",
      "Escape: cancel",
      "[ / ]: decrease / increase the active size"
    ],
    "supports": [
      "New vector Paths in groups/cells"
    ],
    "requires": [
      "Visible unlocked destination group or exposed cell.",
      "Fill, Stroke or a saved style must provide visible paint."
    ],
    "intro": [
      "Drag from one corner of a bounding box to the opposite corner to create a rectangle. Hold Shift for a square; hold Alt/Option to place the initial point at the center. Combine both modifiers for a centered square.",
      "The result is ordinary vector geometry. Release commits it; T in Setup reveals editable anchors and any handles. Palette activation does not change Setup/Animate."
    ],
    "options": [
      {
        "name": "Fill",
        "default": "Off",
        "range": "On / Off",
        "effect": "Create a fill on new artwork. Fill color initially uses RGBA 0.95, 0.48, 0.24, 1; a saved style can supply a different fill."
      },
      {
        "name": "Stroke",
        "default": "On",
        "range": "On / Off",
        "effect": "Create an outline. Initial stroke RGBA is 0.16, 0.35, 0.32, 1."
      },
      {
        "name": "Stroke width",
        "default": "4 px",
        "range": "0.1–200 px",
        "effect": "Width of the ordinary vector outline; enabled when Stroke is on."
      },
      {
        "name": "Fill and Stroke color",
        "default": "Orange fill; dark teal stroke",
        "range": "RGBA including alpha",
        "effect": "Set the next shape’s paints in Style / Properties. Settings are captured when the draft starts."
      },
      {
        "name": "Saved styles",
        "default": "None selected",
        "range": "Project styles",
        "effect": "Create, select, update, link or detach a reusable vector style in the Saved styles disclosure. A selected style takes precedence over local paints."
      },
      {
        "name": "Finish / Cancel",
        "default": "No draft",
        "range": "During a draft",
        "effect": "Finish commits one drawing; Cancel or Escape discards it. Finish or cancel before switching tools."
      },
      {
        "name": "Shift constraint",
        "default": "Off until held",
        "range": "Modifier",
        "effect": "Force equal X/Y extents to make a square. The larger absolute drag extent sets the size."
      },
      {
        "name": "Alt / Option from center",
        "default": "Off until held",
        "range": "Modifier",
        "effect": "Initial click becomes the center; the bounding box grows symmetrically."
      },
      {
        "name": "Square / Shift",
        "default": "Off",
        "range": "Retained drawing-form checkbox",
        "effect": "The retained drawing controller also stores a persistent shape constraint; the W1 compact context bar exposes the modifier in its tooltip."
      },
      {
        "name": "Draw from center / Alt",
        "default": "Off",
        "range": "Retained drawing-form checkbox",
        "effect": "The retained controller can store centered drawing; use Alt/Option directly in the W1 palette flow."
      }
    ],
    "interactions": [
      {
        "action": "Primary-button drag",
        "result": "Preview a rectangle bounding box; release creates a shape."
      },
      {
        "action": "Shift during drag",
        "result": "Constrain to a square."
      },
      {
        "action": "Alt/Option during drag",
        "result": "Draw symmetrically around the initial point."
      }
    ],
    "steps": [
      {
        "title": "Prepare the torso",
        "layer": "Character group",
        "tool": "Draw Shape / Rectangle",
        "action": "Select the destination group and choose Rectangle.",
        "values": "Fill On; Stroke On; width 4 px.",
        "expected": "The tool is ready with visible paints.",
        "verify": "The context bar identifies the correct primitive.",
        "fix": "Choose a normal group or an exposed cell.",
        "screen": "shapes"
      },
      {
        "title": "Create the primitive",
        "layer": "Character group",
        "tool": "Draw Shape / Rectangle",
        "action": "Drag a rectangle; hold Shift for a square.",
        "values": "Use Alt/Option if you know the intended center.",
        "expected": "An amber preview follows the gesture and commits on release.",
        "verify": "Q selects the new Path row.",
        "fix": "Escape and redraw if the bounds are wrong.",
        "screen": "shapes"
      },
      {
        "title": "Refine the design",
        "layer": "New Path",
        "tool": "Edit Points",
        "action": "Click Setup, press T and adjust one anchor or handle.",
        "values": "One selected control point at a time.",
        "expected": "The primitive can become a character-specific silhouette.",
        "verify": "Check the curve at normal zoom and Undo if needed.",
        "fix": "For a transform of the whole shape, use Move/Rotate/Scale instead.",
        "screen": "points"
      }
    ],
    "sections": [
      {
        "title": "Professional usage",
        "paragraphs": [
          "Start rigid torso, prop and cutout limb pieces from rectangles. Add bend controls deliberately before binding if the shape will deform.",
          "Primitive drawing uses the destination group’s coordinate system, so a transformed parent changes how the primitive appears on the stage."
        ]
      }
    ],
    "pitfalls": [
      {
        "problem": "A centered shape appears twice as large as expected",
        "solution": "The drag measures center-to-edge, so the total extent spans both sides."
      },
      {
        "problem": "S draws a rectangle when you expected Scale",
        "solution": "S is the current Rectangle shortcut. Choose Scale Layer from the Layer group."
      }
    ],
    "demo": "transforms",
    "limits": [],
    "related": [
      "tool-edit-points",
      "tool-select-shape",
      "fill-stroke-styles",
      "layer-types"
    ],
    "sourceFiles": [
      "apps/editor/src/ui/tools.rs",
      "apps/editor/src/ui/art_ui.rs",
      "apps/editor/src/drawing.rs",
      "crates/scene-core/src/drawing.rs"
    ],
    "id": "tool-rectangle",
    "toolId": "Rectangle",
    "icon": "Rectangle",
    "title": "Draw Shape / Rectangle",
    "summary": "Drag a clean rectangle, constrain it to a square, or draw outward from its center.",
    "exampleProject": "cartoon-character"
  },
  {
    "kind": "tool",
    "chapter": "drawing",
    "difficulty": "Beginner",
    "minutes": 7,
    "location": "Tools → Draw → Draw Shape / Ellipse",
    "mode": "Current vector drawing destination/exposed cell",
    "shortcuts": [
      "O",
      "Shift: circle",
      "Alt/Option: from center",
      "Escape: cancel",
      "[ / ]: decrease / increase the active size"
    ],
    "supports": [
      "New vector Paths in groups/cells"
    ],
    "requires": [
      "Visible unlocked destination group or exposed cell.",
      "Fill, Stroke or a saved style must provide visible paint."
    ],
    "intro": [
      "Drag from one corner of a bounding box to the opposite corner to create a ellipse. Hold Shift for a circle; hold Alt/Option to place the initial point at the center. Combine both modifiers for a centered circle.",
      "The result is ordinary vector geometry. Release commits it; T in Setup reveals editable anchors and any handles. Palette activation does not change Setup/Animate."
    ],
    "options": [
      {
        "name": "Fill",
        "default": "Off",
        "range": "On / Off",
        "effect": "Create a fill on new artwork. Fill color initially uses RGBA 0.95, 0.48, 0.24, 1; a saved style can supply a different fill."
      },
      {
        "name": "Stroke",
        "default": "On",
        "range": "On / Off",
        "effect": "Create an outline. Initial stroke RGBA is 0.16, 0.35, 0.32, 1."
      },
      {
        "name": "Stroke width",
        "default": "4 px",
        "range": "0.1–200 px",
        "effect": "Width of the ordinary vector outline; enabled when Stroke is on."
      },
      {
        "name": "Fill and Stroke color",
        "default": "Orange fill; dark teal stroke",
        "range": "RGBA including alpha",
        "effect": "Set the next shape’s paints in Style / Properties. Settings are captured when the draft starts."
      },
      {
        "name": "Saved styles",
        "default": "None selected",
        "range": "Project styles",
        "effect": "Create, select, update, link or detach a reusable vector style in the Saved styles disclosure. A selected style takes precedence over local paints."
      },
      {
        "name": "Finish / Cancel",
        "default": "No draft",
        "range": "During a draft",
        "effect": "Finish commits one drawing; Cancel or Escape discards it. Finish or cancel before switching tools."
      },
      {
        "name": "Shift constraint",
        "default": "Off until held",
        "range": "Modifier",
        "effect": "Force equal X/Y extents to make a circle. The larger absolute drag extent sets the size."
      },
      {
        "name": "Alt / Option from center",
        "default": "Off until held",
        "range": "Modifier",
        "effect": "Initial click becomes the center; the bounding box grows symmetrically."
      },
      {
        "name": "Circle / Shift",
        "default": "Off",
        "range": "Retained drawing-form checkbox",
        "effect": "The retained drawing controller also stores a persistent shape constraint; the W1 compact context bar exposes the modifier in its tooltip."
      },
      {
        "name": "Draw from center / Alt",
        "default": "Off",
        "range": "Retained drawing-form checkbox",
        "effect": "The retained controller can store centered drawing; use Alt/Option directly in the W1 palette flow."
      }
    ],
    "interactions": [
      {
        "action": "Primary-button drag",
        "result": "Preview a ellipse bounding box; release creates a shape."
      },
      {
        "action": "Shift during drag",
        "result": "Constrain to a circle."
      },
      {
        "action": "Alt/Option during drag",
        "result": "Draw symmetrically around the initial point."
      }
    ],
    "steps": [
      {
        "title": "Prepare the eye",
        "layer": "Character group",
        "tool": "Draw Shape / Ellipse",
        "action": "Select the destination group and choose Ellipse.",
        "values": "Fill On; Stroke On; width 4 px.",
        "expected": "The tool is ready with visible paints.",
        "verify": "The context bar identifies the correct primitive.",
        "fix": "Choose a normal group or an exposed cell.",
        "screen": "shapes"
      },
      {
        "title": "Create the primitive",
        "layer": "Character group",
        "tool": "Draw Shape / Ellipse",
        "action": "Drag a ellipse; hold Shift for a circle.",
        "values": "Use Alt/Option if you know the intended center.",
        "expected": "An amber preview follows the gesture and commits on release.",
        "verify": "Q selects the new Path row.",
        "fix": "Escape and redraw if the bounds are wrong.",
        "screen": "shapes"
      },
      {
        "title": "Refine the design",
        "layer": "New Path",
        "tool": "Edit Points",
        "action": "Click Setup, press T and adjust one anchor or handle.",
        "values": "One selected control point at a time.",
        "expected": "The primitive can become a character-specific silhouette.",
        "verify": "Check the curve at normal zoom and Undo if needed.",
        "fix": "For a transform of the whole shape, use Move/Rotate/Scale instead.",
        "screen": "points"
      }
    ],
    "sections": [
      {
        "title": "Professional usage",
        "paragraphs": [
          "Start eye whites, pupils and heads from ellipses. Separate the pupil from the eye white so masks or independent layer animation can control eye movement.",
          "Primitive drawing uses the destination group’s coordinate system, so a transformed parent changes how the primitive appears on the stage."
        ]
      }
    ],
    "pitfalls": [
      {
        "problem": "A centered shape appears twice as large as expected",
        "solution": "The drag measures center-to-edge, so the total extent spans both sides."
      },
      {
        "problem": "S draws a rectangle when you expected Scale",
        "solution": "S is the current Rectangle shortcut. Choose Scale Layer from the Layer group."
      }
    ],
    "demo": "transforms",
    "limits": [],
    "related": [
      "tool-edit-points",
      "tool-select-shape",
      "fill-stroke-styles",
      "layer-types"
    ],
    "sourceFiles": [
      "apps/editor/src/ui/tools.rs",
      "apps/editor/src/ui/art_ui.rs",
      "apps/editor/src/drawing.rs",
      "crates/scene-core/src/drawing.rs"
    ],
    "id": "tool-ellipse",
    "toolId": "Ellipse",
    "icon": "Ellipse",
    "title": "Draw Shape / Ellipse",
    "summary": "Drag a clean ellipse, constrain it to a circle, or draw outward from its center.",
    "exampleProject": "cartoon-character"
  },
  {
    "kind": "tool",
    "chapter": "drawing",
    "difficulty": "Beginner",
    "minutes": 7,
    "location": "Tools → Draw → Raster Paint",
    "mode": "Setup source painting",
    "shortcuts": [
      "B with a paint layer selected",
      "Escape: cancel pending stroke",
      "[ / ]: decrease / increase the active size"
    ],
    "supports": [
      "Content::Raster paint layers"
    ],
    "requires": [
      "Select an editable raster paint layer.",
      "Show/unlock the layer and its parents; use Setup to edit source pixels.",
      "Finish or cancel the pending drawing first."
    ],
    "intro": [
      "Raster Paint edits a tiled pixel surface rather than vector points. A stroke preview commits on release as one undoable tile update; Escape cancels it. Grain and Canvas textures are deterministic procedural patterns.",
      "Pixel edits affect every frame that reuses this source. Animate the finished layer or create a separate paint layer for different artwork; the raster brush does not create frame-by-frame painted cels.",
      "Choose Raster Paint and use New paint layer above the canvas when no paint layer is selected. The app creates a layer and makes it the paint target. Use Paint layer options for layer management."
    ],
    "options": [
      {
        "name": "Paint layer",
        "default": "Selected raster layer",
        "range": "Raster paint layers",
        "effect": "Choose the pixel surface to edit; images need a separate paint layer."
      },
      {
        "name": "New paint layer",
        "default": "800 × 600 px draft size",
        "range": "Setup only",
        "effect": "Create a transparent editable paint surface. Use project size copies the canvas size within the 2048 px limit."
      },
      {
        "name": "Clear pixels",
        "default": "Available in Setup",
        "range": "Button",
        "effect": "Clear the whole selected paint layer as an undoable edit."
      },
      {
        "name": "Diameter / Size",
        "default": "32 px",
        "range": "1–512 px",
        "effect": "Brush diameter. The compact Size field permits 0.1 visually, but raster validation requires at least 1 px."
      },
      {
        "name": "Hardness",
        "default": "80%",
        "range": "0–100%",
        "effect": "Control the hard center versus soft falloff of each dab."
      },
      {
        "name": "Flow per dab",
        "default": "100%",
        "range": "0–100%",
        "effect": "Opacity contribution per dab. Overlapping dabs accumulate."
      },
      {
        "name": "Use tablet pressure",
        "default": "On",
        "range": "On / Off",
        "effect": "Pressure changes width. Mouse input uses full pressure."
      },
      {
        "name": "Min pressure width",
        "default": "20%",
        "range": "5–100%",
        "effect": "Minimum width fraction at low pressure."
      },
      {
        "name": "Dab spacing",
        "default": "20%",
        "range": "5–50%",
        "effect": "Distance between dabs as a fraction of diameter."
      },
      {
        "name": "Texture",
        "default": "Solid",
        "range": "Solid / Grain / Canvas",
        "effect": "Choose a deterministic procedural dab texture."
      },
      {
        "name": "Brush presets",
        "default": "Current brush",
        "range": "Hard round / Soft round / Grain / Canvas",
        "effect": "Hard round sets hardness 85%, flow 100%, Solid. Soft round sets 10%, 25%, Solid. Grain sets 85%, 20%, Grain. Canvas sets 85%, 25%, Canvas; other brush settings stay."
      },
      {
        "name": "New layer Width / Height",
        "default": "800 / 600 px",
        "range": "1–2048 px each",
        "effect": "Size for the next paint layer. Project raster capacity is 64 MiB. New layers start at their destination group origin."
      },
      {
        "name": "Edit mesh…",
        "default": "No mesh required",
        "range": "Button",
        "effect": "Open raster mesh controls; source painting and mesh posing are different operations."
      },
      {
        "name": "Paint color",
        "default": "RGBA 0.13, 0.35, 0.32, 1",
        "range": "RGBA",
        "effect": "Color blended into source pixels."
      },
      {
        "name": "Stroke blend",
        "default": "Normal",
        "range": "Normal / Multiply / Screen",
        "effect": "Blend new paint into this layer. This differs from a group’s scene compositing blend."
      }
    ],
    "interactions": [
      {
        "action": "Click once",
        "result": "Paint one dot."
      },
      {
        "action": "Drag",
        "result": "Preview a sequence of overlapping dabs in layer-local source space."
      },
      {
        "action": "Release",
        "result": "Commit the changed tiles as one stroke."
      },
      {
        "action": "Escape",
        "result": "Discard pending pixel changes; saves/exports contain only authored pixels."
      }
    ],
    "steps": [
      {
        "title": "Create or select the source",
        "layer": "Paint layer",
        "tool": "Raster Paint",
        "action": "In Setup choose Draw → New Paint Layer, then Raster Paint.",
        "values": "New layer default 800 × 600 px; use project size if needed.",
        "expected": "The selected layer is a transparent editable raster surface.",
        "verify": "Its size appears in Style / Properties.",
        "fix": "Imported Image nodes are different; create a Paint layer to use this tool.",
        "screen": "raster"
      },
      {
        "title": "Paint a soft accent",
        "layer": "Paint layer",
        "tool": "Raster Paint",
        "action": "Choose Soft round and drag a short colored accent.",
        "values": "Diameter 32 px; Soft round flow 25%; pressure optional.",
        "expected": "The preview changes pixels only on this layer.",
        "verify": "Release, Undo, and confirm the previous pixels return.",
        "fix": "If no change occurs, check the surface bounds, visibility, lock state and Setup mode.",
        "screen": "raster"
      },
      {
        "title": "Check source reuse",
        "layer": "Paint layer",
        "tool": "Select Shape",
        "action": "Switch to Animate and scrub several frames.",
        "values": "Do not paint another source change for this test.",
        "expected": "The edited source persists across frames.",
        "verify": "Layer transforms can still animate independently.",
        "fix": "Use mesh deformation for a bend, or a separate source layer for a new painted design.",
        "screen": "timeline"
      }
    ],
    "sections": [
      {
        "title": "Professional usage",
        "paragraphs": [
          "Paint a stable design in Setup before animating its transforms or mesh. Use smaller surfaces when possible because project raster capacity is bounded.",
          "The brush diameter is measured in source pixels; parent/layer scaling and workspace zoom affect its apparent screen size."
        ]
      }
    ],
    "pitfalls": [
      {
        "problem": "A raster tool is disabled on an imported image",
        "solution": "Image nodes are packaged artwork, not editable raster surfaces. Use a separate Paint layer or the image mesh controls."
      },
      {
        "problem": "Painting changes all frames",
        "solution": "This tool edits source pixels. It does not create a per-frame raster exposure."
      },
      {
        "problem": "A transparent layer appears unaffected by the eraser",
        "solution": "There is no alpha to remove; first choose a painted region."
      }
    ],
    "demo": "masking",
    "limits": [
      "Each paint surface is limited to 2048 px per side; total raster capacity is 64 MiB per project.",
      "No cross-layer sampled brush or automatic painted-cel animation is exposed."
    ],
    "related": [
      "tool-raster-fill",
      "layer-types",
      "setup-and-frame-zero"
    ],
    "sourceFiles": [
      "apps/editor/src/ui/raster_ui.rs",
      "apps/editor/src/ui/tools.rs",
      "crates/scene-core/src/raster.rs"
    ],
    "id": "tool-raster-paint",
    "toolId": "RasterPaint",
    "icon": "Brush",
    "title": "Raster Paint",
    "summary": "Paint source pixels with pressure width, soft edges, flow, textures and stroke blending.",
    "exampleProject": "paint-study"
  },
  {
    "kind": "tool",
    "chapter": "drawing",
    "difficulty": "Beginner",
    "minutes": 7,
    "location": "Tools → Draw → Raster Eraser",
    "mode": "Setup source painting",
    "shortcuts": [
      "E",
      "Escape: cancel pending stroke",
      "[ / ]: decrease / increase the active size"
    ],
    "supports": [
      "Content::Raster paint layers"
    ],
    "requires": [
      "Select an editable raster paint layer.",
      "Show/unlock the layer and its parents; use Setup to edit source pixels.",
      "Finish or cancel the pending drawing first."
    ],
    "intro": [
      "Raster Eraser reduces alpha on the selected paint layer. It uses diameter, hardness, flow, pressure, spacing and texture from the raster brush. It does not erase artwork on other layers.",
      "Pixel edits affect every frame that reuses this source. Animate the finished layer or create a separate paint layer for different artwork; the raster brush does not create frame-by-frame painted cels."
    ],
    "options": [
      {
        "name": "Paint layer",
        "default": "Selected raster layer",
        "range": "Raster paint layers",
        "effect": "Choose the pixel surface to edit; images need a separate paint layer."
      },
      {
        "name": "New paint layer",
        "default": "800 × 600 px draft size",
        "range": "Setup only",
        "effect": "Create a transparent editable paint surface. Use project size copies the canvas size within the 2048 px limit."
      },
      {
        "name": "Clear pixels",
        "default": "Available in Setup",
        "range": "Button",
        "effect": "Clear the whole selected paint layer as an undoable edit."
      },
      {
        "name": "Diameter / Size",
        "default": "32 px",
        "range": "1–512 px",
        "effect": "Brush diameter. The compact Size field permits 0.1 visually, but raster validation requires at least 1 px."
      },
      {
        "name": "Hardness",
        "default": "80%",
        "range": "0–100%",
        "effect": "Control the hard center versus soft falloff of each dab."
      },
      {
        "name": "Flow per dab",
        "default": "100%",
        "range": "0–100%",
        "effect": "Opacity contribution per dab. Overlapping dabs accumulate."
      },
      {
        "name": "Use tablet pressure",
        "default": "On",
        "range": "On / Off",
        "effect": "Pressure changes width. Mouse input uses full pressure."
      },
      {
        "name": "Min pressure width",
        "default": "20%",
        "range": "5–100%",
        "effect": "Minimum width fraction at low pressure."
      },
      {
        "name": "Dab spacing",
        "default": "20%",
        "range": "5–50%",
        "effect": "Distance between dabs as a fraction of diameter."
      },
      {
        "name": "Texture",
        "default": "Solid",
        "range": "Solid / Grain / Canvas",
        "effect": "Choose a deterministic procedural dab texture."
      },
      {
        "name": "Brush presets",
        "default": "Current brush",
        "range": "Hard round / Soft round / Grain / Canvas",
        "effect": "Hard round sets hardness 85%, flow 100%, Solid. Soft round sets 10%, 25%, Solid. Grain sets 85%, 20%, Grain. Canvas sets 85%, 25%, Canvas; other brush settings stay."
      },
      {
        "name": "New layer Width / Height",
        "default": "800 / 600 px",
        "range": "1–2048 px each",
        "effect": "Size for the next paint layer. Project raster capacity is 64 MiB. New layers start at their destination group origin."
      },
      {
        "name": "Edit mesh…",
        "default": "No mesh required",
        "range": "Button",
        "effect": "Open raster mesh controls; source painting and mesh posing are different operations."
      }
    ],
    "interactions": [
      {
        "action": "Click once",
        "result": "Erase a dab at the pointer."
      },
      {
        "action": "Drag",
        "result": "Preview a sequence of overlapping dabs in layer-local source space."
      },
      {
        "action": "Release",
        "result": "Commit the changed tiles as one stroke."
      },
      {
        "action": "Escape",
        "result": "Discard pending pixel changes; saves/exports contain only authored pixels."
      }
    ],
    "steps": [
      {
        "title": "Create or select the source",
        "layer": "Paint layer",
        "tool": "Raster Eraser",
        "action": "Select an existing painted raster layer and choose Raster Eraser.",
        "values": "New layer default 800 × 600 px; use project size if needed.",
        "expected": "The selected layer is a transparent editable raster surface.",
        "verify": "Its size appears in Style / Properties.",
        "fix": "Imported Image nodes are different; create a Paint layer to use this tool.",
        "screen": "raster"
      },
      {
        "title": "Remove a soft edge",
        "layer": "Paint layer",
        "tool": "Raster Eraser",
        "action": "Drag across a painted edge, then release.",
        "values": "Diameter 32 px; Soft round flow 25%; pressure optional.",
        "expected": "The preview changes pixels only on this layer.",
        "verify": "Release, Undo, and confirm the previous pixels return.",
        "fix": "If no change occurs, check the surface bounds, visibility, lock state and Setup mode.",
        "screen": "raster"
      },
      {
        "title": "Check source reuse",
        "layer": "Paint layer",
        "tool": "Select Shape",
        "action": "Switch to Animate and scrub several frames.",
        "values": "Do not paint another source change for this test.",
        "expected": "The edited source persists across frames.",
        "verify": "Layer transforms can still animate independently.",
        "fix": "Use mesh deformation for a bend, or a separate source layer for a new painted design.",
        "screen": "timeline"
      }
    ],
    "sections": [
      {
        "title": "Professional usage",
        "paragraphs": [
          "Lower flow and softness let you feather a painted edge in several passes. Undo whole gestures when a pass removes too much.",
          "The brush diameter is measured in source pixels; parent/layer scaling and workspace zoom affect its apparent screen size."
        ]
      }
    ],
    "pitfalls": [
      {
        "problem": "A raster tool is disabled on an imported image",
        "solution": "Image nodes are packaged artwork, not editable raster surfaces. Use a separate Paint layer or the image mesh controls."
      },
      {
        "problem": "Painting changes all frames",
        "solution": "This tool edits source pixels. It does not create a per-frame raster exposure."
      },
      {
        "problem": "A transparent layer appears unaffected by the eraser",
        "solution": "There is no alpha to remove; first choose a painted region."
      }
    ],
    "demo": "masking",
    "limits": [
      "Each paint surface is limited to 2048 px per side; total raster capacity is 64 MiB per project.",
      "No cross-layer sampled brush or automatic painted-cel animation is exposed."
    ],
    "related": [
      "tool-raster-fill",
      "layer-types",
      "setup-and-frame-zero"
    ],
    "sourceFiles": [
      "apps/editor/src/ui/raster_ui.rs",
      "apps/editor/src/ui/tools.rs",
      "crates/scene-core/src/raster.rs"
    ],
    "id": "tool-raster-erase",
    "toolId": "RasterErase",
    "icon": "Eraser",
    "title": "Raster Eraser",
    "summary": "Erase alpha on an editable paint layer using a pressure-aware dab brush.",
    "exampleProject": "paint-study"
  },
  {
    "kind": "tool",
    "chapter": "drawing",
    "difficulty": "Beginner",
    "minutes": 7,
    "location": "Tools → Fill → Vector Region Fill",
    "mode": "Setup only for source filling",
    "shortcuts": [
      "P",
      "Enter/Finish: commit preview",
      "Escape: cancel preview"
    ],
    "supports": [
      "Closed vector boundaries"
    ],
    "requires": [
      "Select a visible unlocked exposed Path boundary.",
      "For an independent region copy, the boundary must have no local or linked fill.",
      "Use an invertible transform and Setup mode."
    ],
    "intro": [
      "Select a closed vector boundary, click an interior region, review the amber preview and choose Finish. The filled copy is placed below its boundary and has independent polygonal geometry. Holes stay empty.",
      "Recolor whole shape uses a separate immediate operation: it changes the selected closed shape’s whole fill, rather than creating a region copy. Detach a linked style before local paint changes."
    ],
    "options": [
      {
        "name": "Fill color",
        "default": "RGBA 0.95, 0.48, 0.24, 1",
        "range": "RGBA",
        "effect": "Solid color for the region copy or recolor."
      },
      {
        "name": "Recolor whole shape",
        "default": "Off",
        "range": "On / Off",
        "effect": "When on, click inside a fully closed selected shape to change its entire fill immediately."
      },
      {
        "name": "Remove boundary fill",
        "default": "Available for a filled boundary in Setup",
        "range": "Button; blocked for linked styles",
        "effect": "Remove local fill so an independent region copy will be visible beneath the boundary."
      },
      {
        "name": "Flatten tolerance",
        "default": "0.25 px",
        "range": "0.05–2 px",
        "effect": "Polygon approximation tolerance for region copies. Smaller values follow the source curve more closely."
      },
      {
        "name": "Finish / Cancel",
        "default": "During a region preview",
        "range": "Buttons / Enter / Escape",
        "effect": "Commit or discard the independent filled copy. Recolor mode does not require the same preview commit."
      }
    ],
    "interactions": [
      {
        "action": "Click inside the selected unfilled closed boundary",
        "result": "Preview the connected region as independent filled geometry."
      },
      {
        "action": "Finish",
        "result": "Create the copy below the boundary as one undoable change."
      },
      {
        "action": "Click a hole or outside the boundary",
        "result": "No valid interior fill; read the status message."
      },
      {
        "action": "Enable Recolor whole shape and click inside",
        "result": "Change its complete solid fill without a separate region copy."
      }
    ],
    "steps": [
      {
        "title": "Prepare the boundary",
        "layer": "Closed head outline Path",
        "tool": "Vector Region Fill",
        "action": "Click Setup, select the outline and press P.",
        "values": "Recolor whole shape Off; remove any boundary fill.",
        "expected": "The tool is ready to create a region beneath the outline.",
        "verify": "The boundary has a stroke but no fill.",
        "fix": "Close all intended contour ends with Edit Points → Topology.",
        "screen": "shapes"
      },
      {
        "title": "Preview a region",
        "layer": "Same boundary Path",
        "tool": "Vector Region Fill",
        "action": "Choose a Fill color and click inside the head.",
        "values": "Flatten tolerance 0.25 px.",
        "expected": "A candidate region is visible.",
        "verify": "Its holes remain empty and boundary is still visible.",
        "fix": "If the boundary uses a filled style, detach/update that style first.",
        "screen": "shapes"
      },
      {
        "title": "Commit and test independence",
        "layer": "New fill Path",
        "tool": "Select Shape",
        "action": "Click Finish, then select the boundary and move a source point in Setup.",
        "values": "Undo this test after checking.",
        "expected": "The copy remains independent while the boundary changes.",
        "verify": "The new fill has its own row/geometry.",
        "fix": "Refill or edit the copy if a later boundary edit should change the region.",
        "screen": "points"
      }
    ],
    "sections": [
      {
        "title": "Professional usage",
        "paragraphs": [
          "Use region copies for line-art coloring where fill and outline need separate rigging or layering. Finish the source contour first; independent copies will not automatically follow later source topology."
        ]
      }
    ],
    "pitfalls": [
      {
        "problem": "The region tool reports a filled boundary",
        "solution": "Remove its fill or enable Recolor whole shape."
      },
      {
        "problem": "A visually closed outline cannot fill",
        "solution": "Near-coincident endpoints can still be open. Inspect contour closure, join/weld eligible endpoints, then retry."
      },
      {
        "problem": "Fill appears unchanged after moving the boundary",
        "solution": "Region copies are independent by design; edit or recreate them."
      }
    ],
    "demo": "masking",
    "limits": [],
    "related": [
      "tool-raster-fill",
      "tool-edit-points",
      "topology",
      "fill-stroke-styles"
    ],
    "sourceFiles": [
      "apps/editor/src/ui/fill_ui.rs",
      "crates/scene-core/src/topology.rs",
      "crates/scene-core/src/editing/art_edit.rs"
    ],
    "id": "tool-vector-fill",
    "toolId": "VectorFill",
    "icon": "Bucket",
    "title": "Vector Region Fill",
    "summary": "Create an independent filled copy of a closed region, or recolor a complete closed shape."
  },
  {
    "kind": "tool",
    "chapter": "drawing",
    "difficulty": "Beginner",
    "minutes": 7,
    "location": "Tools → Fill → Raster Bucket",
    "mode": "Setup source pixels",
    "shortcuts": [
      "No dedicated activation key",
      "Enter/Finish: apply when ready",
      "Escape: cancel"
    ],
    "supports": [
      "Editable raster paint layers"
    ],
    "requires": [
      "A visible unlocked selected raster paint layer.",
      "Setup mode; click inside the surface.",
      "No other pending drawing."
    ],
    "intro": [
      "Raster Bucket starts from a seed pixel and follows four connected neighbors within the chosen RGBA tolerance. It replaces the connected region with the selected RGBA color. It samples this paint layer, not a merged scene or a vector boundary.",
      "The fill runs incrementally. Wait for Ready, inspect the candidate and choose Finish. Pending pixels remain outside saves and exports until committed."
    ],
    "options": [
      {
        "name": "Paint layer",
        "default": "Selected raster layer",
        "range": "Existing paint surfaces",
        "effect": "Choose the surface to fill."
      },
      {
        "name": "Fill color",
        "default": "Raster brush color: RGBA 0.13, 0.35, 0.32, 1",
        "range": "RGBA",
        "effect": "Replacement color including alpha."
      },
      {
        "name": "Tolerance",
        "default": "16 / 255",
        "range": "0–255",
        "effect": "RGBA difference allowed relative to the seed pixel; lower values restrict the region."
      },
      {
        "name": "Progress",
        "default": "No candidate",
        "range": "Finding region / Ready",
        "effect": "Shows scanned and changed-pixel counts. Finish waits until flood discovery is done."
      },
      {
        "name": "Finish / Cancel",
        "default": "During candidate preview",
        "range": "Buttons / Enter / Escape",
        "effect": "Apply one undoable fill or discard it."
      }
    ],
    "interactions": [
      {
        "action": "Click a source pixel",
        "result": "Start discovering the connected candidate region."
      },
      {
        "action": "Wait for Ready",
        "result": "The complete preview is available for review."
      },
      {
        "action": "Finish",
        "result": "Commit the changed raster tiles."
      },
      {
        "action": "Escape",
        "result": "Discard the preview without changing source pixels."
      }
    ],
    "steps": [
      {
        "title": "Choose a source",
        "layer": "Paint layer with an enclosed region",
        "tool": "Raster Bucket",
        "action": "Enter Setup, select the Paint layer and activate Raster Bucket.",
        "values": "Tolerance 16; choose a replacement Fill color.",
        "expected": "The bucket targets this layer’s pixels.",
        "verify": "The Paint layer name is shown in Style.",
        "fix": "Use a Raster node, not an imported Image or vector Path.",
        "screen": "raster"
      },
      {
        "title": "Review the candidate",
        "layer": "Same Paint layer",
        "tool": "Raster Bucket",
        "action": "Click the enclosed pixel region and wait for Ready.",
        "values": "Inspect changed-pixel count and preview edges.",
        "expected": "Only the connected candidate is recolored.",
        "verify": "Check small gaps and antialiased edges before committing.",
        "fix": "Cancel, reduce tolerance or paint a closed source boundary if the fill leaks.",
        "screen": "raster"
      },
      {
        "title": "Commit",
        "layer": "Same Paint layer",
        "tool": "Raster Bucket",
        "action": "Click Finish.",
        "values": "One fill candidate.",
        "expected": "The source pixels change in one undo step.",
        "verify": "Undo and redo once; save/reopen the final version.",
        "fix": "If Finish is unavailable, wait for region discovery or cancel.",
        "screen": "raster"
      }
    ],
    "sections": [
      {
        "title": "Professional usage",
        "paragraphs": [
          "Use lower tolerance near subtle antialiasing and higher tolerance only after inspecting the preview. A transparent background is one connected area unless opaque pixels split it.",
          "The compact W1 context bar shares raster Size/color controls, but brush diameter, hardness, flow, pressure and stroke blend do not define bucket connectivity; the relevant controls are Fill color and Tolerance."
        ]
      }
    ],
    "pitfalls": [
      {
        "problem": "The fill crosses a vector line on another layer",
        "solution": "Only this raster surface is sampled. Paint a boundary into the same layer or use vector filling for a vector shape."
      },
      {
        "problem": "The whole transparent background fills",
        "solution": "Those pixels are connected; cancel if that is not intended."
      }
    ],
    "demo": "masking",
    "limits": [],
    "related": [
      "tool-raster-paint",
      "tool-raster-erase",
      "tool-vector-fill"
    ],
    "sourceFiles": [
      "apps/editor/src/ui/fill_ui.rs",
      "apps/editor/src/ui/raster_ui.rs",
      "crates/scene-core/src/raster.rs"
    ],
    "id": "tool-raster-fill",
    "toolId": "RasterFill",
    "icon": "Bucket",
    "title": "Raster Bucket",
    "summary": "Preview and replace four-connected pixels within an RGBA tolerance on one paint layer."
  },
  {
    "kind": "tool",
    "chapter": "layers",
    "difficulty": "Beginner",
    "minutes": 7,
    "location": "Tools → Layer → Move Layer",
    "mode": "Setup: rest matrix; Animate: supported transform keys",
    "shortcuts": [
      "M",
      "Shift constrains free movement to the stronger X/Y direction.",
      "Ctrl: temporary snapping",
      "Escape: cancel active gesture"
    ],
    "supports": [
      "Vector shapes",
      "Images",
      "Raster layers",
      "Editable text",
      "Groups"
    ],
    "requires": [
      "Select an unlocked layer/group.",
      "Use Setup for bone-bound artwork and groups containing it.",
      "In Animate, respect drivers and Auto-key; missing required keys are blocked with Auto-key Off."
    ],
    "intro": [
      "Move a complete layer or group with free or axis-constrained dragging.",
      "Drag within the selected bounds or drag its X/Y arrows. Shift constrains free movement to the stronger X/Y direction.",
      "Setup edits the rest matrix without changing geometry. Animate preserves the rest matrix and writes ordinary position/rotation/scale keys. A pivot compensation can require a position key as well as the chosen operation."
    ],
    "options": [
      {
        "name": "Move / Rotate / Scale",
        "default": "Current active tool",
        "range": "Three tools",
        "effect": "Choose an operation without leaving layer properties."
      },
      {
        "name": "Axes",
        "default": "Local",
        "range": "Local / World",
        "effect": "Choose the drag axes. Position fields show parent px in Local and world px in World."
      },
      {
        "name": "Pivot",
        "default": "Center",
        "range": "Center / Origin / Custom by dragging marker",
        "effect": "Reference for rotation and scale. The amber pivot is view state, creates no keys and resets when selection changes."
      },
      {
        "name": "Position X / Y",
        "default": "Current transform",
        "range": "Finite values in px",
        "effect": "Numeric position is in parent or world coordinates. Setup changes rest placement; Animate writes position keys."
      },
      {
        "name": "Rotation",
        "default": "Current transform",
        "range": "Degrees",
        "effect": "Setup displays parent-space rest rotation. Animate displays rotation offset from rest, retaining full turns."
      },
      {
        "name": "Scale X / Y",
        "default": "100% for an identity transform",
        "range": "0.1–100,000%",
        "effect": "Positive local scale; Animate values are multipliers relative to rest. Existing smaller imported values are preserved during inspection."
      },
      {
        "name": "Uniform scale / Shift",
        "default": "On",
        "range": "On / Off",
        "effect": "Link X/Y scaling; holding Shift also enforces proportions for a drag."
      },
      {
        "name": "Snap",
        "default": "Off",
        "range": "On / Off; Ctrl temporarily enables",
        "effect": "Snap drag movement by the grid, rotation by 15°, and scale factors by 10%. Numeric edits are not forced to the drag grid."
      },
      {
        "name": "Grid",
        "default": "10 px",
        "range": "0.1–1000 px",
        "effect": "Movement snap interval."
      },
      {
        "name": "Key transforms here",
        "default": "Available in Animate",
        "range": "Explicit button",
        "effect": "Insert LayerPosition, LayerRotation and LayerScale keys at the current frame; existing outgoing interpolation is preserved."
      }
    ],
    "interactions": [
      {
        "action": "Drag within the selected bounds or drag its X/Y arrows.",
        "result": "The layer changes placement; its source point coordinates stay intact."
      },
      {
        "action": "Drag the amber pivot marker",
        "result": "Place a custom UI pivot; this creates no authored key."
      },
      {
        "action": "Click another artwork away from a handle",
        "result": "Select it before a subsequent transform."
      },
      {
        "action": "Release / Escape",
        "result": "Release commits one transaction; Escape cancels the active change."
      }
    ],
    "steps": [
      {
        "title": "Prepare a precise selection",
        "layer": "An unbound prop Path",
        "tool": "Move Layer",
        "action": "Select the prop in Layers and choose Move Layer.",
        "values": "Open Window → Layer Settings for the transform fields.",
        "expected": "Bounds and operation handles appear.",
        "verify": "The active layer name matches the prop.",
        "fix": "Unlock its parent; choose Setup if a binding or driver blocks Animate editing.",
        "screen": "layers"
      },
      {
        "title": "Set axes and pivot",
        "layer": "Same prop",
        "tool": "Move Layer",
        "action": "Choose Local axes and Center pivot.",
        "values": "Snap Off; Grid 10 px; Uniform scale On.",
        "expected": "The gizmo matches the selected artwork’s axes.",
        "verify": "Inspect the amber pivot position.",
        "fix": "If a custom pivot was left from a prior gesture, click Center.",
        "screen": "shapes"
      },
      {
        "title": "Transform the rest design",
        "layer": "Same prop",
        "tool": "Move Layer",
        "action": "Click Setup, then perform the tool’s main drag.",
        "values": "Move about 80 px on X.",
        "expected": "The layer changes placement; its source point coordinates stay intact.",
        "verify": "Undo once and redo to verify one complete gesture.",
        "fix": "Use numeric fields if the drag is difficult at the current zoom.",
        "screen": "shapes"
      },
      {
        "title": "Key the movement",
        "layer": "Same unbound prop",
        "tool": "Move Layer",
        "action": "Switch to Animate, anchor the start with Key transforms here, seek a later frame and repeat the drag.",
        "values": "Auto-key On; choose a frame before Out.",
        "expected": "Only changed transform channels and required pivot compensation are keyed.",
        "verify": "Scrub to compare rest, starting frame and later pose.",
        "fix": "With Auto-key Off, insert every required current-frame channel key first.",
        "screen": "timeline"
      }
    ],
    "sections": [
      {
        "title": "Professional usage",
        "paragraphs": [
          "Use an Origin or custom pivot for a hinged prop; use Center for general placement. Local axes avoid unwanted animated shear when a parent already rotates or scales the artwork.",
          "A returned-to-start gesture cancels its transaction, including keys it created. Numeric field edits are grouped until field completion and keep entered precision."
        ]
      }
    ],
    "pitfalls": [
      {
        "problem": "A layer refuses to move in Animate",
        "solution": "Bone-bound artwork must be posed with bones. Active action/procedural transforms need their own controls."
      },
      {
        "problem": "World rotation or nonuniform scaling is rejected",
        "solution": "That operation may require animated shear. Choose Local axes or uniform scale."
      },
      {
        "problem": "Crossing the pivot does not mirror the layer",
        "solution": "Scale factors stay positive; the gizmo is not an animated mirroring tool."
      },
      {
        "problem": "Several selected layers do not transform together",
        "solution": "The gizmo acts on the active layer. Put the parts in a group to transform them as one."
      }
    ],
    "demo": "transforms",
    "limits": [
      "No multi-layer transform gizmo, alignment/distribution or authored pivot track.",
      "Animated shear and mirroring are not exposed by these tools.",
      "Imported rest reflection/shear is retained; supported Animate channels use positive scale multipliers."
    ],
    "related": [
      "layer-transforms",
      "tool-select-shape",
      "setup-and-frame-zero",
      "layer-management"
    ],
    "sourceFiles": [
      "apps/editor/src/ui/transform_ui.rs",
      "apps/editor/src/transform.rs",
      "apps/editor/src/ui/tools.rs"
    ],
    "id": "tool-move-layer",
    "toolId": "MoveLayer",
    "icon": "Move",
    "title": "Move Layer",
    "summary": "Move a complete layer or group with free or axis-constrained dragging.",
    "exampleProject": "transform-study"
  },
  {
    "kind": "tool",
    "chapter": "layers",
    "difficulty": "Beginner",
    "minutes": 7,
    "location": "Tools → Layer → Rotate Layer",
    "mode": "Setup: rest matrix; Animate: supported transform keys",
    "shortcuts": [
      "R",
      "Shift or Ctrl snaps the drag angle to 15° increments.",
      "Ctrl: temporary snapping",
      "Escape: cancel active gesture"
    ],
    "supports": [
      "Vector shapes",
      "Images",
      "Raster layers",
      "Editable text",
      "Groups"
    ],
    "requires": [
      "Select an unlocked layer/group.",
      "Use Setup for bone-bound artwork and groups containing it.",
      "In Animate, respect drivers and Auto-key; missing required keys are blocked with Auto-key Off."
    ],
    "intro": [
      "Rotate a complete layer or group around a chosen pivot.",
      "Drag the rotation handle or drag around the pivot within the bounds. Shift or Ctrl snaps the drag angle to 15° increments.",
      "Setup edits the rest matrix without changing geometry. Animate preserves the rest matrix and writes ordinary position/rotation/scale keys. A pivot compensation can require a position key as well as the chosen operation."
    ],
    "options": [
      {
        "name": "Move / Rotate / Scale",
        "default": "Current active tool",
        "range": "Three tools",
        "effect": "Choose an operation without leaving layer properties."
      },
      {
        "name": "Axes",
        "default": "Local",
        "range": "Local / World",
        "effect": "Choose the drag axes. Position fields show parent px in Local and world px in World."
      },
      {
        "name": "Pivot",
        "default": "Center",
        "range": "Center / Origin / Custom by dragging marker",
        "effect": "Reference for rotation and scale. The amber pivot is view state, creates no keys and resets when selection changes."
      },
      {
        "name": "Position X / Y",
        "default": "Current transform",
        "range": "Finite values in px",
        "effect": "Numeric position is in parent or world coordinates. Setup changes rest placement; Animate writes position keys."
      },
      {
        "name": "Rotation",
        "default": "Current transform",
        "range": "Degrees",
        "effect": "Setup displays parent-space rest rotation. Animate displays rotation offset from rest, retaining full turns."
      },
      {
        "name": "Scale X / Y",
        "default": "100% for an identity transform",
        "range": "0.1–100,000%",
        "effect": "Positive local scale; Animate values are multipliers relative to rest. Existing smaller imported values are preserved during inspection."
      },
      {
        "name": "Uniform scale / Shift",
        "default": "On",
        "range": "On / Off",
        "effect": "Link X/Y scaling; holding Shift also enforces proportions for a drag."
      },
      {
        "name": "Snap",
        "default": "Off",
        "range": "On / Off; Ctrl temporarily enables",
        "effect": "Snap drag movement by the grid, rotation by 15°, and scale factors by 10%. Numeric edits are not forced to the drag grid."
      },
      {
        "name": "Grid",
        "default": "10 px",
        "range": "0.1–1000 px",
        "effect": "Movement snap interval."
      },
      {
        "name": "Key transforms here",
        "default": "Available in Animate",
        "range": "Explicit button",
        "effect": "Insert LayerPosition, LayerRotation and LayerScale keys at the current frame; existing outgoing interpolation is preserved."
      }
    ],
    "interactions": [
      {
        "action": "Drag the rotation handle or drag around the pivot within the bounds.",
        "result": "The layer turns while the chosen pivot stays fixed."
      },
      {
        "action": "Drag the amber pivot marker",
        "result": "Place a custom UI pivot; this creates no authored key."
      },
      {
        "action": "Click another artwork away from a handle",
        "result": "Select it before a subsequent transform."
      },
      {
        "action": "Release / Escape",
        "result": "Release commits one transaction; Escape cancels the active change."
      }
    ],
    "steps": [
      {
        "title": "Prepare a precise selection",
        "layer": "An unbound prop Path",
        "tool": "Rotate Layer",
        "action": "Select the prop in Layers and choose Rotate Layer.",
        "values": "Open Window → Layer Settings for the transform fields.",
        "expected": "Bounds and operation handles appear.",
        "verify": "The active layer name matches the prop.",
        "fix": "Unlock its parent; choose Setup if a binding or driver blocks Animate editing.",
        "screen": "layers"
      },
      {
        "title": "Set axes and pivot",
        "layer": "Same prop",
        "tool": "Rotate Layer",
        "action": "Choose Local axes and Center pivot.",
        "values": "Snap Off; Grid 10 px; Uniform scale On.",
        "expected": "The gizmo matches the selected artwork’s axes.",
        "verify": "Inspect the amber pivot position.",
        "fix": "If a custom pivot was left from a prior gesture, click Center.",
        "screen": "shapes"
      },
      {
        "title": "Transform the rest design",
        "layer": "Same prop",
        "tool": "Rotate Layer",
        "action": "Click Setup, then perform the tool’s main drag.",
        "values": "Rotate about 30°.",
        "expected": "The layer turns while the chosen pivot stays fixed.",
        "verify": "Undo once and redo to verify one complete gesture.",
        "fix": "Use numeric fields if the drag is difficult at the current zoom.",
        "screen": "shapes"
      },
      {
        "title": "Key the movement",
        "layer": "Same unbound prop",
        "tool": "Rotate Layer",
        "action": "Switch to Animate, anchor the start with Key transforms here, seek a later frame and repeat the drag.",
        "values": "Auto-key On; choose a frame before Out.",
        "expected": "Only changed transform channels and required pivot compensation are keyed.",
        "verify": "Scrub to compare rest, starting frame and later pose.",
        "fix": "With Auto-key Off, insert every required current-frame channel key first.",
        "screen": "timeline"
      }
    ],
    "sections": [
      {
        "title": "Professional usage",
        "paragraphs": [
          "Use an Origin or custom pivot for a hinged prop; use Center for general placement. Local axes avoid unwanted animated shear when a parent already rotates or scales the artwork.",
          "A returned-to-start gesture cancels its transaction, including keys it created. Numeric field edits are grouped until field completion and keep entered precision."
        ]
      }
    ],
    "pitfalls": [
      {
        "problem": "A layer refuses to move in Animate",
        "solution": "Bone-bound artwork must be posed with bones. Active action/procedural transforms need their own controls."
      },
      {
        "problem": "World rotation or nonuniform scaling is rejected",
        "solution": "That operation may require animated shear. Choose Local axes or uniform scale."
      },
      {
        "problem": "Crossing the pivot does not mirror the layer",
        "solution": "Scale factors stay positive; the gizmo is not an animated mirroring tool."
      },
      {
        "problem": "Several selected layers do not transform together",
        "solution": "The gizmo acts on the active layer. Put the parts in a group to transform them as one."
      }
    ],
    "demo": "transforms",
    "limits": [
      "No multi-layer transform gizmo, alignment/distribution or authored pivot track.",
      "Animated shear and mirroring are not exposed by these tools.",
      "Imported rest reflection/shear is retained; supported Animate channels use positive scale multipliers."
    ],
    "related": [
      "layer-transforms",
      "tool-select-shape",
      "setup-and-frame-zero",
      "layer-management"
    ],
    "sourceFiles": [
      "apps/editor/src/ui/transform_ui.rs",
      "apps/editor/src/transform.rs",
      "apps/editor/src/ui/tools.rs"
    ],
    "id": "tool-rotate-layer",
    "toolId": "RotateLayer",
    "icon": "Rotate",
    "title": "Rotate Layer",
    "summary": "Rotate a complete layer or group around a chosen pivot.",
    "exampleProject": "transform-study"
  },
  {
    "kind": "tool",
    "chapter": "layers",
    "difficulty": "Beginner",
    "minutes": 7,
    "location": "Tools → Layer → Scale Layer",
    "mode": "Setup: rest matrix; Animate: supported transform keys",
    "shortcuts": [
      "X",
      "Uniform scale starts On; Shift also keeps proportions. Ctrl snaps factors to 10% increments.",
      "Ctrl: temporary snapping",
      "Escape: cancel active gesture"
    ],
    "supports": [
      "Vector shapes",
      "Images",
      "Raster layers",
      "Editable text",
      "Groups"
    ],
    "requires": [
      "Select an unlocked layer/group.",
      "Use Setup for bone-bound artwork and groups containing it.",
      "In Animate, respect drivers and Auto-key; missing required keys are blocked with Auto-key Off."
    ],
    "intro": [
      "Resize a complete layer or group with positive local or world scale factors.",
      "Drag a corner handle; dragging within bounds scales uniformly by pointer distance. Uniform scale starts On; Shift also keeps proportions. Ctrl snaps factors to 10% increments.",
      "Setup edits the rest matrix without changing geometry. Animate preserves the rest matrix and writes ordinary position/rotation/scale keys. A pivot compensation can require a position key as well as the chosen operation."
    ],
    "options": [
      {
        "name": "Move / Rotate / Scale",
        "default": "Current active tool",
        "range": "Three tools",
        "effect": "Choose an operation without leaving layer properties."
      },
      {
        "name": "Axes",
        "default": "Local",
        "range": "Local / World",
        "effect": "Choose the drag axes. Position fields show parent px in Local and world px in World."
      },
      {
        "name": "Pivot",
        "default": "Center",
        "range": "Center / Origin / Custom by dragging marker",
        "effect": "Reference for rotation and scale. The amber pivot is view state, creates no keys and resets when selection changes."
      },
      {
        "name": "Position X / Y",
        "default": "Current transform",
        "range": "Finite values in px",
        "effect": "Numeric position is in parent or world coordinates. Setup changes rest placement; Animate writes position keys."
      },
      {
        "name": "Rotation",
        "default": "Current transform",
        "range": "Degrees",
        "effect": "Setup displays parent-space rest rotation. Animate displays rotation offset from rest, retaining full turns."
      },
      {
        "name": "Scale X / Y",
        "default": "100% for an identity transform",
        "range": "0.1–100,000%",
        "effect": "Positive local scale; Animate values are multipliers relative to rest. Existing smaller imported values are preserved during inspection."
      },
      {
        "name": "Uniform scale / Shift",
        "default": "On",
        "range": "On / Off",
        "effect": "Link X/Y scaling; holding Shift also enforces proportions for a drag."
      },
      {
        "name": "Snap",
        "default": "Off",
        "range": "On / Off; Ctrl temporarily enables",
        "effect": "Snap drag movement by the grid, rotation by 15°, and scale factors by 10%. Numeric edits are not forced to the drag grid."
      },
      {
        "name": "Grid",
        "default": "10 px",
        "range": "0.1–1000 px",
        "effect": "Movement snap interval."
      },
      {
        "name": "Key transforms here",
        "default": "Available in Animate",
        "range": "Explicit button",
        "effect": "Insert LayerPosition, LayerRotation and LayerScale keys at the current frame; existing outgoing interpolation is preserved."
      }
    ],
    "interactions": [
      {
        "action": "Drag a corner handle; dragging within bounds scales uniformly by pointer distance.",
        "result": "The layer grows; source geometry is retained."
      },
      {
        "action": "Drag the amber pivot marker",
        "result": "Place a custom UI pivot; this creates no authored key."
      },
      {
        "action": "Click another artwork away from a handle",
        "result": "Select it before a subsequent transform."
      },
      {
        "action": "Release / Escape",
        "result": "Release commits one transaction; Escape cancels the active change."
      }
    ],
    "steps": [
      {
        "title": "Prepare a precise selection",
        "layer": "An unbound prop Path",
        "tool": "Scale Layer",
        "action": "Select the prop in Layers and choose Scale Layer.",
        "values": "Open Window → Layer Settings for the transform fields.",
        "expected": "Bounds and operation handles appear.",
        "verify": "The active layer name matches the prop.",
        "fix": "Unlock its parent; choose Setup if a binding or driver blocks Animate editing.",
        "screen": "layers"
      },
      {
        "title": "Set axes and pivot",
        "layer": "Same prop",
        "tool": "Scale Layer",
        "action": "Choose Local axes and Center pivot.",
        "values": "Snap Off; Grid 10 px; Uniform scale On.",
        "expected": "The gizmo matches the selected artwork’s axes.",
        "verify": "Inspect the amber pivot position.",
        "fix": "If a custom pivot was left from a prior gesture, click Center.",
        "screen": "shapes"
      },
      {
        "title": "Transform the rest design",
        "layer": "Same prop",
        "tool": "Scale Layer",
        "action": "Click Setup, then perform the tool’s main drag.",
        "values": "Scale to about 125%.",
        "expected": "The layer grows; source geometry is retained.",
        "verify": "Undo once and redo to verify one complete gesture.",
        "fix": "Use numeric fields if the drag is difficult at the current zoom.",
        "screen": "shapes"
      },
      {
        "title": "Key the movement",
        "layer": "Same unbound prop",
        "tool": "Scale Layer",
        "action": "Switch to Animate, anchor the start with Key transforms here, seek a later frame and repeat the drag.",
        "values": "Auto-key On; choose a frame before Out.",
        "expected": "Only changed transform channels and required pivot compensation are keyed.",
        "verify": "Scrub to compare rest, starting frame and later pose.",
        "fix": "With Auto-key Off, insert every required current-frame channel key first.",
        "screen": "timeline"
      }
    ],
    "sections": [
      {
        "title": "Professional usage",
        "paragraphs": [
          "Use an Origin or custom pivot for a hinged prop; use Center for general placement. Local axes avoid unwanted animated shear when a parent already rotates or scales the artwork.",
          "A returned-to-start gesture cancels its transaction, including keys it created. Numeric field edits are grouped until field completion and keep entered precision."
        ]
      }
    ],
    "pitfalls": [
      {
        "problem": "A layer refuses to move in Animate",
        "solution": "Bone-bound artwork must be posed with bones. Active action/procedural transforms need their own controls."
      },
      {
        "problem": "World rotation or nonuniform scaling is rejected",
        "solution": "That operation may require animated shear. Choose Local axes or uniform scale."
      },
      {
        "problem": "Crossing the pivot does not mirror the layer",
        "solution": "Scale factors stay positive; the gizmo is not an animated mirroring tool."
      },
      {
        "problem": "Several selected layers do not transform together",
        "solution": "The gizmo acts on the active layer. Put the parts in a group to transform them as one."
      }
    ],
    "demo": "transforms",
    "limits": [
      "No multi-layer transform gizmo, alignment/distribution or authored pivot track.",
      "Animated shear and mirroring are not exposed by these tools.",
      "Imported rest reflection/shear is retained; supported Animate channels use positive scale multipliers."
    ],
    "related": [
      "layer-transforms",
      "tool-select-shape",
      "setup-and-frame-zero",
      "layer-management"
    ],
    "sourceFiles": [
      "apps/editor/src/ui/transform_ui.rs",
      "apps/editor/src/transform.rs",
      "apps/editor/src/ui/tools.rs"
    ],
    "id": "tool-scale-layer",
    "toolId": "ScaleLayer",
    "icon": "Scale",
    "title": "Scale Layer",
    "summary": "Resize a complete layer or group with positive local or world scale factors.",
    "exampleProject": "transform-study"
  },
  {
    "kind": "tool",
    "chapter": "drawing",
    "difficulty": "Beginner",
    "minutes": 7,
    "location": "Tools → Layer → Insert Text; Style / Properties",
    "mode": "Setup for creation and content editing; Animate for whole-layer transforms",
    "shortcuts": [
      "Y",
      "Escape: cancel text draft",
      "Enter inside the text field: new line"
    ],
    "supports": [
      "Editable text metadata on vector Path nodes"
    ],
    "requires": [
      "Setup mode and a visible unlocked destination.",
      "Finish the active drawing draft first.",
      "For an existing text layer, show/unlock it and choose an exposed cell."
    ],
    "intro": [
      "Click the canvas to place a text preview, edit its content in Style, and choose Finish. Projects store text source, glyph outlines and font fingerprints; saved outlines render even when the original local font is unavailable.",
      "Whole text layers can move, rotate and animate. Convert to outlines before editing individual points or using weighted vector rigging; conversion removes text editability but Undo restores it.",
      "Press Y and click the canvas to place text. Properties opens and focuses the text field so you can type immediately. For existing text, select the layer and choose Edit text."
    ],
    "options": [
      {
        "name": "Text content",
        "default": "New text",
        "range": "Up to 4096 characters / 256 lines / 16,384 UTF-8 bytes",
        "effect": "Enter text; Enter in the editor adds a line. Unsupported control characters are rejected."
      },
      {
        "name": "Font family",
        "default": "Ubuntu",
        "range": "Bundled and locally available families",
        "effect": "Search the family list. Ubuntu Light and Hack are bundled; other fonts are taken from the local Mac."
      },
      {
        "name": "New text color",
        "default": "Drawing fill color: RGBA 0.95, 0.48, 0.24, 1",
        "range": "RGBA",
        "effect": "Choose before starting new text; it is captured in the draft."
      },
      {
        "name": "Size",
        "default": "48 px",
        "range": "1–1024 px",
        "effect": "Font size used for shaping."
      },
      {
        "name": "Weight",
        "default": "300",
        "range": "1–1000",
        "effect": "Use an installed face or the nearest available weight."
      },
      {
        "name": "Italic",
        "default": "Off",
        "range": "On / Off",
        "effect": "Use italic or a synthetic slant where needed."
      },
      {
        "name": "Align",
        "default": "Start",
        "range": "Start / Center / End",
        "effect": "Horizontal alignment for the shaped lines."
      },
      {
        "name": "Wrap to width",
        "default": "Off",
        "range": "On / Off",
        "effect": "Enable a wrap width, initially 360 px."
      },
      {
        "name": "Wrap width",
        "default": "360 px when enabled",
        "range": "1–8192 px",
        "effect": "Constrain line wrapping."
      },
      {
        "name": "Line height",
        "default": "1.25 em",
        "range": "0.5–4 em",
        "effect": "Vertical spacing between lines."
      },
      {
        "name": "Letter spacing",
        "default": "0 px",
        "range": "−20–100 px",
        "effect": "Additional spacing in the layout."
      },
      {
        "name": "Refresh installed fonts",
        "default": "Current font scan",
        "range": "Button",
        "effect": "Rescan available local font families."
      },
      {
        "name": "Allow available-font replacement",
        "default": "Off for a new draft",
        "range": "On / Off",
        "effect": "Explicitly allow reshaping an existing object with available replacement fonts. Selecting a new family also allows replacement."
      },
      {
        "name": "Finish / Cancel",
        "default": "Pending draft",
        "range": "Buttons",
        "effect": "Commit prepared outlines once or discard the preview. Finish is blocked during composition or a shaping error."
      },
      {
        "name": "Convert to outlines",
        "default": "Editable text selected in Setup",
        "range": "Button",
        "effect": "Convert to ordinary vector geometry before point editing/binding."
      }
    ],
    "interactions": [
      {
        "action": "Click on the stage",
        "result": "Place a temporary text preview at that position."
      },
      {
        "action": "Edit source or font/layout values",
        "result": "Reshape the candidate and show its glyph/layout diagnostics."
      },
      {
        "action": "Finish",
        "result": "Commit source metadata and portable glyph outlines."
      },
      {
        "action": "Escape during the draft",
        "result": "Cancel the text candidate; an active composition is handled by the text editor."
      }
    ],
    "steps": [
      {
        "title": "Place a caption",
        "layer": "Caption group",
        "tool": "Insert Text",
        "action": "Enter Setup, select the destination group and activate Insert Text, then click the stage.",
        "values": "Start near the lower part of the stage.",
        "expected": "A New text preview is visible.",
        "verify": "Style contains the text field and font controls.",
        "fix": "Finish/cancel another draft; show and unlock the destination.",
        "screen": "text"
      },
      {
        "title": "Set a readable layout",
        "layer": "Text preview",
        "tool": "Insert Text",
        "action": "Enter “Hello, Rig Lab” and adjust the family, size and alignment.",
        "values": "Ubuntu; 48 px; Weight 300; Start; no wrap.",
        "expected": "The preview updates and reports glyph/layout information.",
        "verify": "Check accents and non-Latin glyphs if included.",
        "fix": "Choose a monochrome outline font if glyphs are missing.",
        "screen": "text"
      },
      {
        "title": "Commit then animate",
        "layer": "Caption text layer",
        "tool": "Insert Text, then Move Layer",
        "action": "Click Finish, switch to Animate and transform the whole layer.",
        "values": "Use supported layer keys with Auto-key On.",
        "expected": "Text remains editable while its layer animates.",
        "verify": "Reopen the file and verify saved outlines render.",
        "fix": "Use Edit text in Setup for content changes; T requires conversion.",
        "screen": "timeline"
      }
    ],
    "sections": [
      {
        "title": "Professional usage",
        "paragraphs": [
          "Keep a text version until wording and typography are approved. Convert an independent copy to outlines only when you need per-point shape work or weighted deformation.",
          "Local font files are not embedded. When reopening on another machine, saved outlines preserve appearance until you explicitly reshape with a replacement font."
        ]
      }
    ],
    "pitfalls": [
      {
        "problem": "A font is missing but text still displays",
        "solution": "The saved outline cache renders. Choose replacements deliberately before reshaping."
      },
      {
        "problem": "T or weighted binding is blocked",
        "solution": "Convert to outlines first; whole-layer animation does not need conversion."
      },
      {
        "problem": "Enter does not finish text while typing",
        "solution": "It adds a line in the field. Use the Finish control."
      }
    ],
    "demo": "transforms",
    "limits": [
      "Glyph limit 8192; outline-command limit 65,536.",
      "No local font-file embedding. Color/bitmap-only glyphs may lack supported monochrome outlines."
    ],
    "related": [
      "tool-edit-points",
      "tool-move-layer",
      "layer-types",
      "binding"
    ],
    "sourceFiles": [
      "apps/editor/src/ui/text_ui.rs",
      "crates/scene-core/src/text.rs",
      "apps/editor/src/text_engine.rs"
    ],
    "id": "tool-text",
    "toolId": "Text",
    "icon": "Text",
    "title": "Insert Text",
    "summary": "Create and edit portable outlined text with font, alignment, wrap and spacing controls.",
    "exampleProject": "text-study"
  },
  {
    "kind": "tool",
    "chapter": "getting-started",
    "difficulty": "Beginner",
    "minutes": 7,
    "location": "Tools → Workspace → Pan Workspace",
    "mode": "Setup or Animate; view-only",
    "shortcuts": [
      "H",
      "Right-drag with any tool",
      "Space-drag: temporary pan",
      "Home: Fit Canvas"
    ],
    "supports": [
      "Any scene"
    ],
    "requires": [
      "Pointer over the canvas.",
      "Finish/cancel drawing if you need to activate a different palette tool."
    ],
    "intro": [
      "Drag to pan the workspace. This changes the on-screen stage placement and stops playback while you navigate; it creates no authored transform or key.",
      "The same navigation is available temporarily with right-drag and Space-drag. A Space tap without a drag plays/stops Animate; after a Space pan, releasing Space does not trigger playback."
    ],
    "options": [
      {
        "name": "Navigation controls",
        "default": "No tool-specific numeric fields",
        "range": "Canvas drag",
        "effect": "This tool has no brush or layer-editing options."
      },
      {
        "name": "Fit Canvas",
        "default": "Available via View menu or Home",
        "range": "Command",
        "effect": "Restore the workspace view baseline."
      }
    ],
    "interactions": [
      {
        "action": "Drag on the canvas",
        "result": "Translate the viewport."
      },
      {
        "action": "Home",
        "result": "Reset the view."
      },
      {
        "action": "Choose an editing tool again",
        "result": "Continue authoring with the new viewport."
      }
    ],
    "steps": [
      {
        "title": "Center the character",
        "layer": "Any artwork",
        "tool": "Pan Workspace",
        "action": "Choose Pan Workspace and drag the character into view.",
        "values": "No authored values.",
        "expected": "The stage view changes.",
        "verify": "Timeline keys and layer transform fields remain unchanged.",
        "fix": "Press Home if you lose the scene.",
        "screen": "workspace"
      },
      {
        "title": "Resume editing",
        "layer": "A vector Path",
        "tool": "Edit Points",
        "action": "Enter Setup, select the Path and press T.",
        "values": "Handles On.",
        "expected": "The adjusted view makes the point work easier.",
        "verify": "A control drag now edits geometry, while right-drag still navigates.",
        "fix": "Check the active tool name before dragging.",
        "screen": "points"
      }
    ],
    "sections": [
      {
        "title": "Usage tip",
        "paragraphs": [
          "Zoom to inspect joint silhouettes and handles, then return to normal viewing size to judge the character’s readability. View pan/zoom and camera pan serve different purposes."
        ]
      }
    ],
    "pitfalls": [
      {
        "problem": "Navigation changes the wrong thing",
        "solution": "Check whether Move Layer or Pan Camera is active; choose the Workspace tool explicitly."
      },
      {
        "problem": "A Space tap does not start playback",
        "solution": "Leave focused text fields, finish drawing and switch to Animate."
      }
    ],
    "demo": "camera",
    "limits": [
      "No registered workspace-rotation tool."
    ],
    "related": [
      "canvas-navigation",
      "tool-camera-pan",
      "tool-zoom-view"
    ],
    "sourceFiles": [
      "apps/editor/src/ui/desktop.rs",
      "apps/editor/src/ui/tools.rs",
      "apps/editor/src/ui/commands.rs"
    ],
    "id": "tool-pan-view",
    "toolId": "PanView",
    "icon": "Hand",
    "title": "Pan Workspace",
    "summary": "Move the viewport to inspect another part of the stage without editing artwork."
  },
  {
    "kind": "tool",
    "chapter": "getting-started",
    "difficulty": "Beginner",
    "minutes": 7,
    "location": "Tools → Workspace → Zoom Workspace",
    "mode": "Setup or Animate; view-only",
    "shortcuts": [
      "Z",
      "Shift+right-drag with any tool",
      "Space-drag: temporary pan",
      "Home: Fit Canvas"
    ],
    "supports": [
      "Any scene"
    ],
    "requires": [
      "Pointer over the canvas.",
      "Finish/cancel drawing if you need to activate a different palette tool."
    ],
    "intro": [
      "Drag right to zoom in or left to zoom out. The horizontal displacement controls an exponential scale factor clamped to 0.2–5×.",
      "The same navigation is available temporarily with right-drag and Space-drag. A Space tap without a drag plays/stops Animate; after a Space pan, releasing Space does not trigger playback."
    ],
    "options": [
      {
        "name": "Navigation controls",
        "default": "No tool-specific numeric fields",
        "range": "Canvas drag",
        "effect": "This tool has no brush or layer-editing options."
      },
      {
        "name": "Zoom clamp",
        "default": "Current workspace value",
        "range": "0.2–5×",
        "effect": "The tool multiplies zoom by exp(horizontal movement × 0.01)."
      },
      {
        "name": "Fit Canvas",
        "default": "Available via View menu or Home",
        "range": "Command",
        "effect": "Restore the workspace view baseline."
      }
    ],
    "interactions": [
      {
        "action": "Drag horizontally on the canvas",
        "result": "Change viewport magnification."
      },
      {
        "action": "Home",
        "result": "Reset the view."
      },
      {
        "action": "Choose an editing tool again",
        "result": "Continue authoring with the new viewport."
      }
    ],
    "steps": [
      {
        "title": "Enlarge a joint",
        "layer": "Any artwork",
        "tool": "Zoom Workspace",
        "action": "Choose Zoom Workspace and drag right.",
        "values": "No authored values.",
        "expected": "The stage view changes.",
        "verify": "Timeline keys and layer transform fields remain unchanged.",
        "fix": "Press Home if you lose the scene.",
        "screen": "workspace"
      },
      {
        "title": "Resume editing",
        "layer": "A vector Path",
        "tool": "Edit Points",
        "action": "Enter Setup, select the Path and press T.",
        "values": "Handles On.",
        "expected": "The adjusted view makes the point work easier.",
        "verify": "A control drag now edits geometry, while right-drag still navigates.",
        "fix": "Check the active tool name before dragging.",
        "screen": "points"
      }
    ],
    "sections": [
      {
        "title": "Usage tip",
        "paragraphs": [
          "Zoom to inspect joint silhouettes and handles, then return to normal viewing size to judge the character’s readability. View pan/zoom and camera pan serve different purposes."
        ]
      }
    ],
    "pitfalls": [
      {
        "problem": "Navigation changes the wrong thing",
        "solution": "Check whether Move Layer or Pan Camera is active; choose the Workspace tool explicitly."
      },
      {
        "problem": "A Space tap does not start playback",
        "solution": "Leave focused text fields, finish drawing and switch to Animate."
      }
    ],
    "demo": "camera",
    "limits": [
      "No registered workspace-rotation tool."
    ],
    "related": [
      "canvas-navigation",
      "tool-camera-pan",
      "tool-pan-view"
    ],
    "sourceFiles": [
      "apps/editor/src/ui/desktop.rs",
      "apps/editor/src/ui/tools.rs",
      "apps/editor/src/ui/commands.rs"
    ],
    "id": "tool-zoom-view",
    "toolId": "ZoomView",
    "icon": "Search",
    "title": "Zoom Workspace",
    "summary": "Magnify the viewport with a horizontal drag, leaving artwork and camera keys intact."
  },
  {
    "kind": "tool",
    "chapter": "scene",
    "difficulty": "Beginner",
    "minutes": 7,
    "location": "Tools → Camera → Pan Camera",
    "mode": "Animate / Camera view",
    "shortcuts": [
      "No dedicated activation key",
      "Space-drag/right-drag: workspace navigation",
      "Escape: cancel active gesture"
    ],
    "supports": [
      "A project with its scene camera enabled"
    ],
    "requires": [
      "Switch to Animate.",
      "Enable the project camera in Window → Camera / 3D.",
      "Use Auto-key or current-frame CameraPosition keys as required by keying policy.",
      "Finish/cancel pending drawings."
    ],
    "intro": [
      "Pan Camera activates Camera view and routes a drag to the camera’s animated X/Y position. It accounts for camera roll, zoom, focal length and distance when mapping stage movement to camera displacement.",
      "Use Pan Workspace for a viewing convenience. Pan Camera changes the rendered shot framing; its keys are ordinary CameraPosition channels and affect delivery."
    ],
    "options": [
      {
        "name": "Camera enabled",
        "default": "Off in a new scene",
        "range": "On / Off in Camera / 3D",
        "effect": "Required before this tool can activate."
      },
      {
        "name": "World / Camera",
        "default": "Pan Camera activates Camera",
        "range": "View selector",
        "effect": "Camera view frames the shot through the authored camera."
      },
      {
        "name": "Auto-key",
        "default": "On initially",
        "range": "On / Off",
        "effect": "Controls creation of new camera-position keys under the ordinary channel policy."
      },
      {
        "name": "Position X / Y",
        "default": "Current evaluated camera position",
        "range": "Scene-coordinate px",
        "effect": "Detailed numeric camera fields live in Camera / 3D."
      },
      {
        "name": "Drag canvas to pan camera",
        "default": "Enabled by Pan Camera activation",
        "range": "On / Off in camera controls",
        "effect": "Routes primary drag to CameraPosition. Other camera parameters remain in Camera / 3D."
      }
    ],
    "interactions": [
      {
        "action": "Primary drag in Camera view",
        "result": "Move camera position relative to its orientation and projection; commit on release."
      },
      {
        "action": "Space-drag / right-drag",
        "result": "Pan the workspace instead of authoring camera movement."
      },
      {
        "action": "Click without a pan gesture",
        "result": "Use scene hit testing for selection."
      }
    ],
    "steps": [
      {
        "title": "Enable the camera",
        "layer": "Scene; no particular layer required",
        "tool": "Select Shape",
        "action": "Open Window → Camera / 3D and enable the project camera.",
        "values": "Keep a simple starting frame.",
        "expected": "World/Camera view controls are available.",
        "verify": "Camera view shows the intended stage framing.",
        "fix": "Switch to Animate before activating Pan Camera.",
        "screen": "camera"
      },
      {
        "title": "Set the opening view",
        "layer": "Scene camera",
        "tool": "Pan Camera",
        "action": "Choose Pan Camera in the Camera tool group and establish a start key via camera controls.",
        "values": "Frame 0; Auto-key On.",
        "expected": "The starting camera position is keyed.",
        "verify": "Timeline CameraPosition has a start key.",
        "fix": "Use the detailed camera key control if no value changed.",
        "screen": "camera"
      },
      {
        "title": "Pan the shot",
        "layer": "Scene camera",
        "tool": "Pan Camera",
        "action": "Seek a later included frame and drag to reframe the subject.",
        "values": "For a 0..48 shot, use frame 47.",
        "expected": "A later camera-position key changes shot framing.",
        "verify": "Scrub from the first to last frame in Camera view.",
        "fix": "If missing keys block editing, enable Auto-key or insert a current-frame key.",
        "screen": "camera"
      }
    ],
    "sections": [
      {
        "title": "Professional usage",
        "paragraphs": [
          "Keep camera movements motivated by a subject or reveal. Use world view to arrange objects and Camera view to judge the final composition; inspect near/far clipping and depth in the scene reference if artwork disappears."
        ]
      }
    ],
    "pitfalls": [
      {
        "problem": "The tool is disabled in Setup",
        "solution": "Camera manipulation requires Animate and an enabled camera."
      },
      {
        "problem": "The view moves but export framing does not",
        "solution": "You likely used workspace navigation. Confirm CameraPosition keys exist."
      },
      {
        "problem": "The subject travels opposite the mouse expectation",
        "solution": "Camera displacement is opposite the projected drag and includes roll/projection; use numeric camera fields for exact placement."
      }
    ],
    "demo": "camera",
    "limits": [],
    "related": [
      "canvas-navigation",
      "tool-pan-view",
      "tool-zoom-view"
    ],
    "sourceFiles": [
      "apps/editor/src/ui/tools.rs",
      "apps/editor/src/ui/scene_ui.rs",
      "crates/scene-core/src/scene.rs"
    ],
    "id": "tool-camera-pan",
    "toolId": "CameraPan",
    "icon": "Camera",
    "title": "Pan Camera",
    "summary": "Drag the enabled project camera in Animate and write CameraPosition animation."
  },
  {
    "kind": "tool",
    "chapter": "rigging",
    "difficulty": "Beginner",
    "minutes": 7,
    "location": "Tools → Bone → Add Bone; Window → Skeleton",
    "mode": "Setup only",
    "shortcuts": [
      "No dedicated activation key",
      "Alt/Option-drag: create a root"
    ],
    "supports": [
      "Document skeleton",
      "Focused character bone sets"
    ],
    "requires": [
      "Setup mode.",
      "Finish/cancel the current drawing."
    ],
    "intro": [
      "A bone has a rest head, length and direction plus a separate animated rotation angle. Drag from head to tip. With a parent selected, the new head starts at that parent’s tip; Alt/Option starts a separate root.",
      "Bones belong to the document skeleton, not an ordinary Moho Bone Layer. A focused character bone set can own a new root. Artwork needs a binding or another implemented deformation control before it follows bones."
    ],
    "options": [
      {
        "name": "Selected bone",
        "default": "Current independent bone selection",
        "range": "Existing skeleton bones",
        "effect": "Choose a bone in the context bar, Skeleton window or canvas. Layer selection remains separate."
      },
      {
        "name": "Name",
        "default": "Bone N when created",
        "range": "Text",
        "effect": "Give each joint a descriptive name; naming does not change hierarchy."
      },
      {
        "name": "Parent",
        "default": "Selected parent at creation; first bone is root",
        "range": "Root or eligible bones",
        "effect": "In Setup, reparent without creating a cycle. Descendants and bones in a different character bone set are excluded."
      },
      {
        "name": "Head X / Y",
        "default": "Drawn head position",
        "range": "Parent-space px; document space for roots",
        "effect": "Move the rest head in Setup."
      },
      {
        "name": "Length",
        "default": "Drawn length",
        "range": "0.01–10,000 px",
        "effect": "Rest-bone length. Canvas creation ignores a head-to-tip distance of 2 px or less."
      },
      {
        "name": "Rest angle",
        "default": "Drawn direction",
        "range": "Degrees",
        "effect": "Orientation relative to the parent rest frame; this is separate from the animated pose angle."
      },
      {
        "name": "Snap head to parent tip",
        "default": "Available for a child",
        "range": "Button",
        "effect": "Attach the head at the parent’s rest tip while preserving world orientation. Required for the direct two-bone IK solver."
      },
      {
        "name": "Limit pose rotation",
        "default": "Off for a new bone",
        "range": "On / Off",
        "effect": "Enable pose-angle limits. Enabling starts with −90° to +90° relative to rest."
      },
      {
        "name": "Min / Max",
        "default": "−90° / +90° after enabling",
        "range": "Min −360°–0°; Max 0°–360°",
        "effect": "Clamp posing and Test Bones without changing the bone’s rest orientation."
      },
      {
        "name": "New root",
        "default": "First bone has no parent",
        "range": "Skeleton button or Alt-drag",
        "effect": "Start an independent branch."
      },
      {
        "name": "Delete branch",
        "default": "Selected bone",
        "range": "Setup button",
        "effect": "Delete the bone and descendants; dependent bindings/keys are cleaned. Undo restores them."
      }
    ],
    "interactions": [
      {
        "action": "Drag head to tip with no parent",
        "result": "Create a root when length exceeds 2 document px."
      },
      {
        "action": "Keep a bone selected and drag again",
        "result": "Create a child from its parent’s tip."
      },
      {
        "action": "Alt/Option-drag",
        "result": "Create an independent root."
      }
    ],
    "steps": [
      {
        "title": "Create an upper arm",
        "layer": "Arm artwork may remain selected",
        "tool": "Add Bone",
        "action": "Click Setup, activate Add Bone and drag from shoulder to elbow.",
        "values": "Example head (250,300), tip (390,300).",
        "expected": "One root appears.",
        "verify": "Skeleton lists Bone 1.",
        "fix": "Make a gesture longer than 2 px; use World view for direct bone controls.",
        "screen": "bones"
      },
      {
        "title": "Create a forearm",
        "layer": "Upper bone selected",
        "tool": "Add Bone",
        "action": "Keep the upper bone selected and drag toward the wrist.",
        "values": "Tip around (520,300); head at the parent tip.",
        "expected": "A connected child appears.",
        "verify": "Its Parent is the upper bone.",
        "fix": "Use Snap head to parent tip if you later offset it.",
        "screen": "bones"
      },
      {
        "title": "Name the controls",
        "layer": "Skeleton bones",
        "tool": "Pose Bones",
        "action": "Select each bone and rename it in Style / Properties.",
        "values": "Arm upper; Arm lower.",
        "expected": "A readable hierarchy.",
        "verify": "The lower bone lists Arm upper as parent.",
        "fix": "Bone and layer names belong to independent selections.",
        "screen": "bones"
      }
    ],
    "sections": [
      {
        "title": "Professional usage",
        "paragraphs": [
          "Build a readable rest pose with room to bend. Name the branches before auto-weighting so the allowed-bone checklist is understandable. Exclude unrelated controls from a limb’s allowed set."
        ]
      }
    ],
    "pitfalls": [
      {
        "problem": "The next bone starts at the previous tip",
        "solution": "A parent is selected. Alt/Option or New root starts another branch."
      },
      {
        "problem": "Bones move but artwork stays fixed",
        "solution": "Bind each vector shape rigidly or with point weights."
      },
      {
        "problem": "Dragging in Setup changes anatomy",
        "solution": "That is rest editing. Test Bones previews a bend; Animate authors poses."
      }
    ],
    "demo": "bones",
    "limits": [
      "No registered Pin Bone or Bone Strength tool.",
      "No ordinary Moho Bone Layer type."
    ],
    "related": [
      "skeletal-basics",
      "bone-hierarchy",
      "tool-pose-bones",
      "binding"
    ],
    "sourceFiles": [
      "apps/editor/src/ui/tools.rs",
      "apps/editor/src/ui/rig_ui.rs",
      "apps/editor/src/ui.rs",
      "crates/scene-core/src/skeleton.rs"
    ],
    "id": "tool-add-bone",
    "toolId": "AddBone",
    "icon": "Plus",
    "title": "Add Bone",
    "summary": "Draw rest bones from head to tip, creating roots and connected parent/child chains.",
    "exampleProject": "complete-arm"
  },
  {
    "kind": "tool",
    "chapter": "rigging",
    "difficulty": "Beginner",
    "minutes": 7,
    "location": "Tools → Bone → Pose Bones",
    "mode": "Setup edits rest geometry; Animate edits poses/targets",
    "shortcuts": [
      "No dedicated activation key",
      "Escape: cancel active gesture"
    ],
    "supports": [
      "Existing document or character bones",
      "Artwork with evaluated bindings"
    ],
    "requires": [
      "At least one bone.",
      "Finish/cancel drafts.",
      "Use Animate for timed pose angles."
    ],
    "intro": [
      "Pose Bones reveals the skeleton and selects World view. Click a shaft to select a bone. In Animate, drag a tip to rotate a bone with FK or solve a connected parent/child pair using Two-bone IK. Roots use FK.",
      "In Setup, dragging a tip changes rest length and angle; dragging a head changes rest origin. Test Bones offers a separate temporary deformation preview."
    ],
    "options": [
      {
        "name": "Selected bone",
        "default": "Current independent bone selection",
        "range": "Existing skeleton bones",
        "effect": "Choose a bone in the context bar, Skeleton window or canvas. Layer selection remains separate."
      },
      {
        "name": "Name",
        "default": "Bone N when created",
        "range": "Text",
        "effect": "Give each joint a descriptive name; naming does not change hierarchy."
      },
      {
        "name": "Parent",
        "default": "Selected parent at creation; first bone is root",
        "range": "Root or eligible bones",
        "effect": "In Setup, reparent without creating a cycle. Descendants and bones in a different character bone set are excluded."
      },
      {
        "name": "Head X / Y",
        "default": "Drawn head position",
        "range": "Parent-space px; document space for roots",
        "effect": "Move the rest head in Setup."
      },
      {
        "name": "Length",
        "default": "Drawn length",
        "range": "0.01–10,000 px",
        "effect": "Rest-bone length. Canvas creation ignores a head-to-tip distance of 2 px or less."
      },
      {
        "name": "Rest angle",
        "default": "Drawn direction",
        "range": "Degrees",
        "effect": "Orientation relative to the parent rest frame; this is separate from the animated pose angle."
      },
      {
        "name": "Snap head to parent tip",
        "default": "Available for a child",
        "range": "Button",
        "effect": "Attach the head at the parent’s rest tip while preserving world orientation. Required for the direct two-bone IK solver."
      },
      {
        "name": "Limit pose rotation",
        "default": "Off for a new bone",
        "range": "On / Off",
        "effect": "Enable pose-angle limits. Enabling starts with −90° to +90° relative to rest."
      },
      {
        "name": "Min / Max",
        "default": "−90° / +90° after enabling",
        "range": "Min −360°–0°; Max 0°–360°",
        "effect": "Clamp posing and Test Bones without changing the bone’s rest orientation."
      },
      {
        "name": "IK / Two-bone IK",
        "default": "On initially",
        "range": "FK tip / Two-bone IK",
        "effect": "Use two-bone IK for a child tip; root tips remain FK."
      },
      {
        "name": "FK angle",
        "default": "Current pose; zero at rest",
        "range": "Limits; otherwise −180°–180°",
        "effect": "Set the local rotation offset from rest."
      },
      {
        "name": "Reverse IK bend",
        "default": "Off",
        "range": "On / Off",
        "effect": "Choose the other direct-solver elbow/knee direction."
      },
      {
        "name": "Reset skeleton pose",
        "default": "Explicit button",
        "range": "Animate",
        "effect": "Write zero angles for every bone under keying policy; later drivers can still alter the solved pose."
      },
      {
        "name": "Enabled IK target",
        "default": "Existing target if present",
        "range": "Edit IK target button",
        "effect": "Persistent targets solve after angle keys; dragging a target’s tip can move its goal instead."
      }
    ],
    "interactions": [
      {
        "action": "Click bone shaft",
        "result": "Select it and expose properties."
      },
      {
        "action": "Animate: drag root tip or choose FK",
        "result": "Set a clamped local pose angle."
      },
      {
        "action": "Animate: drag connected child tip with IK On",
        "result": "Solve child and parent angles."
      },
      {
        "action": "Setup: drag tip / head",
        "result": "Edit rest angle+length / origin."
      }
    ],
    "steps": [
      {
        "title": "Select the joint",
        "layer": "Bound arm; lower bone",
        "tool": "Pose Bones",
        "action": "Switch to Animate, choose Pose Bones and select the lower bone.",
        "values": "Frame 0; Auto-key On.",
        "expected": "FK and IK choices appear.",
        "verify": "The canvas is World view.",
        "fix": "Create bones and bind artwork before expecting deformation.",
        "screen": "bones"
      },
      {
        "title": "Try FK",
        "layer": "Same lower bone",
        "tool": "Pose Bones",
        "action": "Choose FK tip and drag the lower tip around its head.",
        "values": "Try FK −30°.",
        "expected": "One local angle changes; descendants follow.",
        "verify": "Inspect BoneAngle keys and the joint silhouette.",
        "fix": "Check limits if rotation stops early.",
        "screen": "bones"
      },
      {
        "title": "Try two-bone IK",
        "layer": "Same lower tip",
        "tool": "Pose Bones",
        "action": "Enable Two-bone IK and move the wrist toward the shoulder.",
        "values": "Compare Reverse IK bend Off and On.",
        "expected": "Upper and lower angles solve together.",
        "verify": "The child head stays on the parent tip.",
        "fix": "If offset, use Setup → Snap head to parent tip.",
        "screen": "rig-test"
      },
      {
        "title": "Review the motion",
        "layer": "Bound arm",
        "tool": "Select Shape",
        "action": "Scrub the shot and save the project.",
        "values": "Keep the final key before Out.",
        "expected": "Authored motion survives reopening.",
        "verify": "Return to Setup to compare the rest design.",
        "fix": "Inspect a persistent IK target if it overrides angle changes.",
        "screen": "timeline"
      }
    ],
    "sections": [
      {
        "title": "Professional usage",
        "paragraphs": [
          "Use FK for clean arcs and overlap. Use two-bone IK to place a wrist or ankle, then inspect the elbow/knee. An unreachable target is clamped to reach; angle limits can further reduce endpoint accuracy."
        ]
      }
    ],
    "pitfalls": [
      {
        "problem": "Posing changes length",
        "solution": "You are in Setup. Switch to Animate."
      },
      {
        "problem": "Two-bone IK rejects the child",
        "solution": "Its head must be exactly at the parent tip."
      },
      {
        "problem": "Reset leaves a final pose",
        "solution": "Enabled targets, actions or other drivers can still contribute."
      },
      {
        "problem": "A new key is blocked",
        "solution": "Enable Auto-key or insert required current-frame keys."
      }
    ],
    "demo": "ik",
    "limits": [
      "Direct tip IK solves a parent/child pair, not an arbitrary chain.",
      "No direct bone scale drag; advanced stretch/squash has separate controls."
    ],
    "related": [
      "tool-add-bone",
      "tool-test-bones",
      "constraints-fk-ik",
      "binding"
    ],
    "sourceFiles": [
      "apps/editor/src/ui/tools.rs",
      "apps/editor/src/ui/rig_ui.rs",
      "apps/editor/src/ui.rs",
      "crates/scene-core/src/skeleton.rs",
      "apps/editor/src/ui/controls_ui.rs"
    ],
    "id": "tool-pose-bones",
    "toolId": "PoseBones",
    "icon": "Bone",
    "title": "Pose Bones",
    "summary": "Select bones and drag their tips with FK or the current two-bone IK solver.",
    "exampleProject": "complete-arm"
  },
  {
    "kind": "tool",
    "chapter": "rigging",
    "difficulty": "Beginner",
    "minutes": 7,
    "location": "Tools → Bone → Test Bones",
    "mode": "Setup temporary preview; unavailable in action drafts",
    "shortcuts": [
      "No dedicated activation key",
      "Escape: cancel test drag / clear preview"
    ],
    "supports": [
      "Rest artwork and current exposure",
      "Direct skeleton bindings"
    ],
    "requires": [
      "Setup and at least one bone.",
      "Leave action drafts first.",
      "Finish/cancel drawings."
    ],
    "intro": [
      "Test Bones is a temporary direct FK preview. Drag a tip or change Test angle. Switching tools clears the angles; no keys, undo records, saves, recovery data or export poses are created.",
      "The preview includes rest artwork, the current drawing exposure, bindings and bone angle limits. It excludes shot animation, actions, correctives, persistent IK, camera and procedural controls. Review the combined rig in Animate afterward."
    ],
    "options": [
      {
        "name": "Selected bone",
        "default": "Current bone",
        "range": "Skeleton bones",
        "effect": "Choose the preview control."
      },
      {
        "name": "Test angle",
        "default": "0° for an untested bone",
        "range": "Bone limits; otherwise −180°–180°",
        "effect": "Temporary local FK rotation."
      },
      {
        "name": "−30° / Rest / +30°",
        "default": "No forced angle",
        "range": "Buttons",
        "effect": "Set a clamped test angle quickly."
      },
      {
        "name": "Reset all test angles",
        "default": "Available",
        "range": "Button",
        "effect": "Clear the full temporary pose."
      },
      {
        "name": "Adjust binding",
        "default": "Available",
        "range": "Button",
        "effect": "Return to Setup binding/weight inspection."
      },
      {
        "name": "Continue to Animate",
        "default": "Available",
        "range": "Button",
        "effect": "Leave temporary testing for ordinary animation."
      }
    ],
    "interactions": [
      {
        "action": "Click a shaft",
        "result": "Select a bone."
      },
      {
        "action": "Drag its tip",
        "result": "Change temporary FK rotation within limits."
      },
      {
        "action": "Escape during drag",
        "result": "Cancel the drag; outside a drag, clear the test pose."
      },
      {
        "action": "Switch tools",
        "result": "Discard temporary angles."
      }
    ],
    "steps": [
      {
        "title": "Test the elbow",
        "layer": "Weighted arm Path",
        "tool": "Test Bones",
        "action": "In Setup choose Test Bones and select the lower arm.",
        "values": "Test angle +30°.",
        "expected": "The arm bends using direct binding.",
        "verify": "Temporary preview is labeled; no timeline keys appear.",
        "fix": "Bind the Path if artwork stays still.",
        "screen": "rig-test"
      },
      {
        "title": "Inspect both directions",
        "layer": "Same arm",
        "tool": "Test Bones",
        "action": "Compare −30°, Rest, +30° and a tip drag.",
        "values": "Keep realistic angle limits.",
        "expected": "Pinches or unwanted influence become visible.",
        "verify": "Judge the silhouette at normal zoom.",
        "fix": "Return to Point Weights to adjust the applied set or controls.",
        "screen": "rig-test"
      },
      {
        "title": "Leave the preview",
        "layer": "Same arm",
        "tool": "Select Shape",
        "action": "Choose another tool.",
        "values": "No authored test angles.",
        "expected": "The temporary bend disappears.",
        "verify": "Save/reopen to confirm no test keys were created.",
        "fix": "Use Pose Bones in Animate for saved motion.",
        "screen": "rig-test"
      }
    ],
    "sections": [
      {
        "title": "Professional usage",
        "paragraphs": [
          "Treat Test Bones as an isolated binding diagnostic. First make direct skinning sound; then review targets, corrective deltas, actions and procedural deformation together in Animate."
        ]
      }
    ],
    "pitfalls": [
      {
        "problem": "The test ignores a corrective or camera",
        "solution": "Those controls are excluded intentionally; inspect them in Animate."
      },
      {
        "problem": "The bend disappears on tool change",
        "solution": "The preview is temporary. Pose Bones authors timed movement."
      }
    ],
    "demo": "fk",
    "limits": [
      "Direct rest/FK binding preview only; no combined procedural or camera evaluation."
    ],
    "related": [
      "tool-pose-bones",
      "tool-weights",
      "binding",
      "point-binding"
    ],
    "sourceFiles": [
      "apps/editor/src/ui/rig_workflow_ui.rs",
      "apps/editor/src/rigging.rs",
      "apps/editor/src/ui/tools.rs"
    ],
    "id": "tool-test-bones",
    "toolId": "TestBones",
    "icon": "Play",
    "title": "Test Bones",
    "summary": "Inspect direct FK skinning using temporary angles that never become project data.",
    "exampleProject": "complete-arm"
  },
  {
    "kind": "tool",
    "chapter": "rigging",
    "difficulty": "Beginner",
    "minutes": 7,
    "location": "Tools → Bone → Point Weights",
    "mode": "Setup only for binding/weight changes",
    "shortcuts": [
      "No registered activation key; retained inspector label W is historical"
    ],
    "supports": [
      "Vector Path skeletal bindings"
    ],
    "requires": [
      "Setup mode and existing bones.",
      "An unlocked selected vector shape.",
      "Finish/cancel drafts."
    ],
    "intro": [
      "Point Weights exposes rigid or weighted binding for a selected vector shape. For weighted artwork, choose a displayed bone, click an anchor/handle and adjust its influence. The total remains normalized to 100%.",
      "The candidate allowed-bone checklist is separate from the applied binding. Changing checks does not change existing weights until Apply automatic weights and, when needed, Replace weights."
    ],
    "options": [
      {
        "name": "Selected bone / weight display",
        "default": "Current selected bone",
        "range": "Skeleton bones",
        "effect": "Select the rigid target or the bone whose point influence is shown."
      },
      {
        "name": "Bind rigid to selected bone",
        "default": "Unbound on new shapes",
        "range": "Button",
        "effect": "Attach this vector piece to one bone, replacing its previous binding and manual weights."
      },
      {
        "name": "Unbind",
        "default": "Available on bound artwork",
        "range": "Button",
        "effect": "Remove this shape’s binding; undo restores it."
      },
      {
        "name": "Bones for automatic weights",
        "default": "Existing allowed set; selected bone for a new unbound shape",
        "range": "Checked distinct bones",
        "effect": "Candidate choices do not alter the current binding until Apply."
      },
      {
        "name": "Selected only / Selected branch / All / Clear",
        "default": "Candidate set unchanged",
        "range": "Four buttons",
        "effect": "Set the candidate list explicitly. Use Selected branch for a limb; All includes the entire skeleton."
      },
      {
        "name": "Filter bones",
        "default": "Empty",
        "range": "Case-insensitive name search",
        "effect": "Narrow the displayed checklist without changing its checks."
      },
      {
        "name": "Apply automatic weights",
        "default": "Disabled with empty set",
        "range": "Button",
        "effect": "Calculate normalized per-control-point weights from rest-space bone distance using only checked bones."
      },
      {
        "name": "Replace weights / Keep current",
        "default": "No replacement pending",
        "range": "Inline review for an existing binding",
        "effect": "Confirm replacement or retain the current binding and manual weight corrections."
      },
      {
        "name": "Include adjacent handles",
        "default": "On",
        "range": "On / Off",
        "effect": "Apply a point weight correction to adjacent handles where applicable."
      },
      {
        "name": "Bone influence sliders",
        "default": "Existing normalized weights",
        "range": "0–100%",
        "effect": "Set the selected point’s influence for an allowed bone; remaining influences rescale so the total remains 100%."
      },
      {
        "name": "Assign 100% to selected bone",
        "default": "Available for an allowed selected bone",
        "range": "Button",
        "effect": "Rigidly assign the selected point (and optionally its adjacent handles) while keeping the shape’s weighted binding."
      }
    ],
    "interactions": [
      {
        "action": "Select a displayed bone",
        "result": "Color points by that bone’s 0–100% influence; selected point is amber."
      },
      {
        "action": "Click an anchor/handle",
        "result": "Show its normalized influence sliders."
      },
      {
        "action": "Adjust a slider",
        "result": "Rescale the other influences to retain total 100%."
      },
      {
        "action": "Assign 100% to selected bone",
        "result": "Apply pure influence to this point and optionally adjacent handles."
      }
    ],
    "steps": [
      {
        "title": "Restrict the limb",
        "layer": "Arm Path; upper bone",
        "tool": "Point Weights",
        "action": "Choose Selected branch in Setup.",
        "values": "Only the intended arm bones checked.",
        "expected": "Candidate list excludes unrelated controls.",
        "verify": "Inspect its count and names.",
        "fix": "Clear the list and check specific bones if the branch includes extras.",
        "screen": "binding"
      },
      {
        "title": "Apply weights",
        "layer": "Same arm Path",
        "tool": "Point Weights",
        "action": "Click Apply automatic weights, then Replace weights if a binding already exists.",
        "values": "One undoable replacement.",
        "expected": "The shape is Weighted.",
        "verify": "Both intended bones occur in the applied allowed set.",
        "fix": "Checkbox changes alone do not rebind artwork.",
        "screen": "weights"
      },
      {
        "title": "Correct the elbow",
        "layer": "Same Path; elbow anchor",
        "tool": "Point Weights",
        "action": "Click the anchor and adjust its lower-bone slider.",
        "values": "Try 50% upper / 50% lower; Include adjacent handles On.",
        "expected": "Total remains 100%.",
        "verify": "Test both bend directions with Test Bones.",
        "fix": "Reapply a new allowed set if the desired bone is unavailable.",
        "screen": "weights"
      }
    ],
    "sections": [
      {
        "title": "Professional usage",
        "paragraphs": [
          "An anchor can have sensible weights while a neighboring Bézier handle creates a kink. Inspect both and use Include adjacent handles consistently. Keep rigid cutout parts rigid; use weighted binding for flexible contours.",
          "Automatic weights use rest-space distance to the checked bone segments, retain at most four initial influences per point, and normalize them. There is no per-bone strength radius slider in this workflow."
        ]
      }
    ],
    "pitfalls": [
      {
        "problem": "Changing checks does not change the bend",
        "solution": "Apply automatic weights and confirm replacement."
      },
      {
        "problem": "100% assignment is disabled",
        "solution": "The selected bone must be in the applied allowed set."
      },
      {
        "problem": "Legacy artwork has no point sliders",
        "solution": "Apply automatic weights to convert legacy spatial binding."
      },
      {
        "problem": "An image cannot use this binding",
        "solution": "Use its separate raster mesh workflow."
      }
    ],
    "demo": "influence",
    "limits": [
      "Per-Path vector binding; no group-wide direct binding.",
      "No weight-paint brush or Bone Strength tool."
    ],
    "related": [
      "binding",
      "point-binding",
      "tool-test-bones",
      "skeletal-basics"
    ],
    "sourceFiles": [
      "apps/editor/src/ui/rig_ui.rs",
      "apps/editor/src/ui/rig_workflow_ui.rs",
      "apps/editor/src/rigging.rs",
      "crates/scene-core/src/skeleton.rs",
      "apps/editor/src/ui/tools.rs"
    ],
    "id": "tool-weights",
    "toolId": "Weights",
    "icon": "Weight",
    "title": "Point Weights",
    "summary": "Inspect normalized bone influence on anchors and handles, then correct one point at a time.",
    "exampleProject": "complete-arm"
  },
  {
    "kind": "tool",
    "chapter": "advanced-rigging",
    "difficulty": "Advanced",
    "minutes": 10,
    "location": "Tools → Bone → Corrective Sculpt; Actions → Correctives",
    "mode": "Animate for canvas sculpting",
    "shortcuts": [
      "No dedicated activation key",
      "Escape: cancel gesture"
    ],
    "supports": [
      "Vector Path controls",
      "Weighted/rigid skinning and unbound vectors"
    ],
    "requires": [
      "Select a corrective in Actions first.",
      "Creation needs a vector shape and selected driving bone.",
      "Pose toward the full angle in Animate.",
      "For canvas sculpting, disable post-deformation cages/pins and convert legacy spatial binding to weights."
    ],
    "intro": [
      "A corrective stores local control-point deltas driven by one bone’s pose angle. It is separate from source geometry, so an elbow or knee silhouette can improve as it bends.",
      "At a strong corrective influence, drag a posed anchor/handle to the desired outline. The controller maps the result back through skinning. Near-zero influence or collapsed transforms need numeric deltas or a better test pose."
    ],
    "options": [
      {
        "name": "Add corrective for shape + bone",
        "default": "No correction on new artwork",
        "range": "Actions button",
        "effect": "Create Joint correction for the current Path and bone."
      },
      {
        "name": "Name",
        "default": "Joint correction",
        "range": "Text",
        "effect": "Name the repair."
      },
      {
        "name": "Enabled",
        "default": "On",
        "range": "On / Off",
        "effect": "Include the correction in evaluation."
      },
      {
        "name": "Rest angle",
        "default": "0° at creation",
        "range": "−36,000°–36,000°",
        "effect": "Driver angle at rest."
      },
      {
        "name": "Full angle",
        "default": "Current pose if |angle| > 0.01 rad; otherwise −90°",
        "range": "−36,000°–36,000°",
        "effect": "Driver angle at full correction; choose a valid distinct range."
      },
      {
        "name": "Current influence",
        "default": "Evaluated from driving angle",
        "range": "Read-only percentage",
        "effect": "Pose near full before sculpting."
      },
      {
        "name": "Sculpt points in posed view",
        "default": "Available in Animate",
        "range": "Button",
        "effect": "Select the correction shape and activate sculpting."
      },
      {
        "name": "Point Delta X / Y",
        "default": "0 / 0 px when uncorrected",
        "range": "Local px",
        "effect": "Edit a selected point correction numerically."
      },
      {
        "name": "Include adjacent handles",
        "default": "Shared binding preference: On",
        "range": "On / Off in binding controls",
        "effect": "The sculpt operation uses the neighboring-handle preference."
      },
      {
        "name": "Clear point correction",
        "default": "Selected point",
        "range": "Button",
        "effect": "Remove its delta."
      },
      {
        "name": "Delete corrective",
        "default": "Selected correction",
        "range": "Button",
        "effect": "Remove the whole corrective."
      }
    ],
    "interactions": [
      {
        "action": "Select a corrective in Actions",
        "result": "Select its shape and driving bone."
      },
      {
        "action": "Drag a posed anchor/handle",
        "result": "Store a local corrective delta."
      },
      {
        "action": "Change driver angle",
        "result": "Blend correction by angle-based influence."
      }
    ],
    "steps": [
      {
        "title": "Expose the pinch",
        "layer": "Weighted arm and lower bone",
        "tool": "Pose Bones",
        "action": "In Animate pose the elbow near −90°.",
        "values": "Auto-key On.",
        "expected": "The bend shows its silhouette flaw.",
        "verify": "Direct binding already passes Test Bones.",
        "fix": "Fix hierarchy and weights before adding corrections.",
        "screen": "correctives"
      },
      {
        "title": "Create the control",
        "layer": "Same Path and bone",
        "tool": "Corrective Sculpt",
        "action": "In Actions → Correctives click Add corrective for shape + bone.",
        "values": "Rest 0°; Full −90°; Enabled On.",
        "expected": "Joint correction is selected.",
        "verify": "Current influence is near 100%.",
        "fix": "Both a Path and a bone must be selected.",
        "screen": "correctives"
      },
      {
        "title": "Sculpt a repair",
        "layer": "Corrective Path",
        "tool": "Corrective Sculpt",
        "action": "Choose Sculpt points in posed view and drag the elbow controls slightly.",
        "values": "Use small deltas.",
        "expected": "A separate correction improves the bend.",
        "verify": "Scrub toward rest; the correction fades.",
        "fix": "If cages/pins or legacy binding block canvas work, use numeric deltas or resolve that condition.",
        "screen": "correctives"
      },
      {
        "title": "Verify the source",
        "layer": "Same Path",
        "tool": "Pose Bones",
        "action": "Compare Setup rest design with the full Animate pose.",
        "values": "Toggle Enabled for a same-frame comparison.",
        "expected": "Source shape stays intact.",
        "verify": "Check several angles between rest and full.",
        "fix": "Clear an overshooting point correction or Undo.",
        "screen": "points"
      }
    ],
    "sections": [
      {
        "title": "Professional usage",
        "paragraphs": [
          "Use corrective deltas for small pose-dependent repairs after sound rest geometry and binding. Large corrections can hide a flawed rig and produce odd in-between silhouettes."
        ]
      }
    ],
    "pitfalls": [
      {
        "problem": "Sculpting reports low influence",
        "solution": "Pose toward Full angle; influence below 0.001 is rejected."
      },
      {
        "problem": "A cage/pin prevents sculpting",
        "solution": "Disable post-deformation temporarily or edit numeric local deltas."
      },
      {
        "problem": "A legacy binding prevents sculpting",
        "solution": "Convert it to point weights first."
      }
    ],
    "demo": "smart-bone",
    "limits": [
      "This is a bone-angle corrective, not free animated source-point editing."
    ],
    "related": [
      "tool-weights",
      "tool-pose-bones",
      "point-binding"
    ],
    "sourceFiles": [
      "apps/editor/src/ui/controls_ui.rs",
      "apps/editor/src/ui.rs",
      "crates/scene-core/src/advanced/mod.rs",
      "apps/editor/src/ui/tools.rs"
    ],
    "id": "tool-corrective",
    "toolId": "Corrective",
    "icon": "Curve",
    "title": "Corrective Sculpt",
    "summary": "Store bone-driven point deltas while judging a posed vector silhouette.",
    "exampleProject": "advanced-limb"
  },
  {
    "kind": "guide",
    "chapter": "getting-started",
    "difficulty": "Beginner",
    "minutes": 12,
    "location": "Draw tools, Layer tools, Timeline",
    "mode": "Setup and Animate",
    "shortcuts": [],
    "supports": [
      "Unbound vector artwork"
    ],
    "requires": [
      "A new blank project."
    ],
    "intro": [
      "This exercise uses one ellipse and LayerPosition keys. Learn explicit Setup/Animate changes and key creation before adding bones. A convincing bouncing ball will need additional poses and timing; this first exercise simply proves motion."
    ],
    "options": [],
    "interactions": [],
    "steps": [
      {
        "title": "Set the shot",
        "layer": "Document root",
        "tool": "Select Shape",
        "action": "Choose File → New, then Project Settings.",
        "values": "In 0; Out 48; FPS 24 / 1; canvas 960 × 720.",
        "expected": "A two-second empty stage.",
        "verify": "Out 48 includes frames 0–47.",
        "fix": "Check In < Out before Apply.",
        "screen": "project-settings"
      },
      {
        "title": "Draw the ball",
        "layer": "Document root or a normal group",
        "tool": "Draw Shape / Ellipse",
        "action": "Activate Ellipse, enable Fill and drag with Shift.",
        "values": "A roughly 100 px circle near the left side.",
        "expected": "A filled vector Path is created.",
        "verify": "Its row and selection bounds are visible.",
        "fix": "Show/unlock the destination and enable visible paint.",
        "screen": "shapes"
      },
      {
        "title": "Anchor the start",
        "layer": "Ball Path",
        "tool": "Move Layer",
        "action": "Switch to Animate, seek frame 0 and open Layer Settings → Key transforms here.",
        "values": "Auto-key On.",
        "expected": "Transform channels receive first keys.",
        "verify": "Inspect frame 0 in Channels.",
        "fix": "Use an unbound shape without a procedural transform driver.",
        "screen": "timeline"
      },
      {
        "title": "Create the final pose",
        "layer": "Ball Path",
        "tool": "Move Layer",
        "action": "Seek frame 47 and drag right with Shift.",
        "values": "Move around 500 px horizontally.",
        "expected": "A later LayerPosition key is authored.",
        "verify": "Scrub between the two endpoints.",
        "fix": "Enable Auto-key or insert the necessary current-frame key.",
        "screen": "timeline"
      },
      {
        "title": "Play and save",
        "layer": "Ball Path",
        "tool": "Select Shape",
        "action": "Tap Space, stop playback and choose Save As.",
        "values": "first-moving-ball.riglab.",
        "expected": "A saved editable moving shape.",
        "verify": "Reopen and scrub its endpoints.",
        "fix": "Finish drawing previews before playback.",
        "screen": "timeline"
      }
    ],
    "sections": [
      {
        "title": "Practice extension",
        "paragraphs": [
          "Add a middle position key at frame 24 below the endpoints, then use the interpolation and curve lessons to shape the arc and timing. Return to Setup to change the source design."
        ]
      }
    ],
    "pitfalls": [
      {
        "problem": "Dragging moves the rest shape only",
        "solution": "Switch to Animate before timed motion."
      },
      {
        "problem": "The last pose is missing",
        "solution": "Out is exclusive; key frame 47 for a 0..48 shot."
      }
    ],
    "demo": "timeline",
    "limits": [],
    "related": [
      "tool-ellipse",
      "tool-move-layer",
      "setup-and-frame-zero",
      "project-settings"
    ],
    "sourceFiles": [
      "apps/editor/src/ui/tabs_ui.rs",
      "apps/editor/src/ui/art_ui.rs",
      "apps/editor/src/ui/transform_ui.rs",
      "apps/editor/src/ui/animation_ui.rs"
    ],
    "id": "first-animation",
    "title": "Animate your first moving shape",
    "summary": "Draw an ellipse, establish its first keys and move it across a two-second shot.",
    "exampleProject": "bouncing-ball"
  },
  {
    "kind": "guide",
    "chapter": "drawing",
    "difficulty": "Beginner",
    "minutes": 9,
    "location": "Context bar; Style / Properties → Saved styles",
    "mode": "Setup and Animate",
    "shortcuts": [],
    "supports": [
      "Vector shapes and styles"
    ],
    "requires": [],
    "intro": [
      "Fill colors the interior of a vector shape; Stroke paints its outline. New ordinary drawing begins with Fill Off, Stroke On and a 4 px dark-teal outline. Pressure Ink instead produces a filled silhouette.",
      "Saved styles link a project paint definition to one or more shapes. Updating the style changes linked users. Detach selected shape, keep paints makes a local copy of the current paints before individual restyling."
    ],
    "options": [
      {
        "name": "Fill",
        "default": "Off",
        "range": "On / Off",
        "effect": "Create a fill on new artwork. Fill color initially uses RGBA 0.95, 0.48, 0.24, 1; a saved style can supply a different fill."
      },
      {
        "name": "Stroke",
        "default": "On",
        "range": "On / Off",
        "effect": "Create an outline. Initial stroke RGBA is 0.16, 0.35, 0.32, 1."
      },
      {
        "name": "Stroke width",
        "default": "4 px",
        "range": "0.1–200 px",
        "effect": "Width of the ordinary vector outline; enabled when Stroke is on."
      },
      {
        "name": "Fill and Stroke color",
        "default": "Orange fill; dark teal stroke",
        "range": "RGBA including alpha",
        "effect": "Set the next shape’s paints in Style / Properties. Settings are captured when the draft starts."
      },
      {
        "name": "Saved styles",
        "default": "None selected",
        "range": "Project styles",
        "effect": "Create, select, update, link or detach a reusable vector style in the Saved styles disclosure. A selected style takes precedence over local paints."
      },
      {
        "name": "Finish / Cancel",
        "default": "No draft",
        "range": "During a draft",
        "effect": "Finish commits one drawing; Cancel or Escape discards it. Finish or cancel before switching tools."
      },
      {
        "name": "Style name",
        "default": "New style",
        "range": "Text",
        "effect": "Name used when creating/updating a style."
      },
      {
        "name": "Create style from brush",
        "default": "No style initially",
        "range": "Button",
        "effect": "Store the current fill and outline paints as a reusable style."
      },
      {
        "name": "Update style from these paints",
        "default": "Selected style",
        "range": "Button",
        "effect": "Apply the displayed name/paints to all linked users."
      },
      {
        "name": "Link selected shape",
        "default": "Selected vector Path",
        "range": "Button",
        "effect": "Use the selected style on this shape."
      },
      {
        "name": "Delete unused style",
        "default": "Selected unused style",
        "range": "Button",
        "effect": "Remove a style only when no shape uses it."
      },
      {
        "name": "Detach selected shape, keep paints",
        "default": "Linked shape selected",
        "range": "Button",
        "effect": "Remove the style link while preserving visible paints."
      }
    ],
    "interactions": [],
    "steps": [
      {
        "title": "Set a clean drawing style",
        "layer": "Character group",
        "tool": "Rectangle",
        "action": "Set Fill On, choose a body color and enable Stroke.",
        "values": "Stroke width 4 px.",
        "expected": "New shapes use the intended paints.",
        "verify": "Draw one shape and inspect it with Q.",
        "fix": "Finish the active draft before changing captured paints.",
        "screen": "shapes"
      },
      {
        "title": "Share a style",
        "layer": "Body Path",
        "tool": "Select Shape",
        "action": "Open Saved styles, name it Body color and choose Create style from brush; Link selected shape.",
        "values": "Use the intended fill/outline controls.",
        "expected": "The body references the saved style.",
        "verify": "Style shows its linked shape count.",
        "fix": "Select an actual Path rather than a group.",
        "screen": "shapes"
      },
      {
        "title": "Make a local variation",
        "layer": "A linked Path",
        "tool": "Select Shape",
        "action": "Choose Detach selected shape, keep paints, then change its local fill.",
        "values": "Different color for one part.",
        "expected": "This part varies while other links remain shared.",
        "verify": "Update the original style and compare the detached part.",
        "fix": "Undo if you detached the wrong selection.",
        "screen": "shapes"
      }
    ],
    "sections": [
      {
        "title": "Gradients and imported outlines",
        "paragraphs": [
          "The renderer preserves supported imported gradient paints and imported outline details. The current ordinary color widgets author solid RGBA paints; there is no complete interactive gradient-stop editor exposed by these tools. Replacing a gradient with a solid color changes that paint.",
          "Ordinary created outlines use round-style cap/join values, miter limit 4, no dashes and zero dash offset. Imported outlines can retain other data; the compact style controls expose color and width rather than a full cap/join/dash editor."
        ]
      },
      {
        "title": "Animation relationship",
        "paragraphs": [
          "Style paints are resolved before animated fill values. A fill key can therefore override a style’s displayed color on an animated frame. Inspect the rest state and the active frame when diagnosing differences."
        ]
      }
    ],
    "pitfalls": [
      {
        "problem": "A local edit is blocked on a linked shape",
        "solution": "Edit its shared style or detach it first."
      },
      {
        "problem": "Changing 4 px stroke width does not change ink thickness",
        "solution": "Pressure Ink is filled geometry, not an ordinary outline."
      },
      {
        "problem": "Updating a style changes many parts",
        "solution": "That is the purpose of the style link; detach the exceptional piece first."
      }
    ],
    "demo": "masking",
    "limits": [],
    "related": [
      "tool-select-shape",
      "tool-vector-fill",
      "tool-ink",
      "vector-basics"
    ],
    "sourceFiles": [
      "apps/editor/src/ui/art_ui.rs",
      "apps/editor/src/ui/desktop.rs",
      "crates/scene-core/src/drawing.rs",
      "crates/scene-core/src/document.rs"
    ],
    "id": "fill-stroke-styles",
    "title": "Fill, stroke and reusable styles",
    "summary": "Choose local solid paints, control outline width and share deliberate style links."
  },
  {
    "kind": "guide",
    "chapter": "drawing",
    "difficulty": "Intermediate",
    "minutes": 12,
    "location": "Edit Points → Style / Properties → Topology",
    "mode": "Setup only",
    "shortcuts": [],
    "supports": [
      "Vector geometry and its linked users"
    ],
    "requires": [
      "An exposed, visible, unlocked vector shape.",
      "Review all linked shape/clipping users and point-animation dependencies."
    ],
    "intro": [
      "Topology describes which controls and segments connect. Insert Anchor subdivides an edge; Delete changes the surviving connection; Open/Close changes closure. Join and Weld use a selected anchor plus a Cmd/Ctrl-clicked second anchor in the same geometry.",
      "A topology change updates all users of shared geometry, including clipping references. Weighted bindings interpolate inserted control weights. Point tracks, action point tracks and correctives require explicit removal before changing their control inventory."
    ],
    "options": [
      {
        "name": "Contour",
        "default": "First available contour",
        "range": "Contours in the selected geometry",
        "effect": "Choose the contour to open or close."
      },
      {
        "name": "Split position",
        "default": "50%",
        "range": "0.1–99.9%",
        "effect": "Position on the inspected edge. Canvas insertion uses the closest parameter to the click."
      },
      {
        "name": "Insert anchor",
        "default": "No edge selected",
        "range": "Selected interior edge",
        "effect": "Split a line or cubic. Cubic subdivision preserves the existing curve."
      },
      {
        "name": "Delete point",
        "default": "No point selected",
        "range": "Selected anchor or handle",
        "effect": "Delete an anchor and join its surviving neighbors with a straight edge; deleting a handle straightens its segment."
      },
      {
        "name": "Open contour / Close contour",
        "default": "Matches selected contour",
        "range": "Open / Closed",
        "effect": "Change closure explicitly; this is not a pixel gap closer."
      },
      {
        "name": "Second anchor",
        "default": "None",
        "range": "Cmd/Ctrl-click another anchor",
        "effect": "Choose a same-shape pair for Join endpoints or Weld anchors."
      },
      {
        "name": "Weld tolerance",
        "default": "1 px",
        "range": "0.000001–100 px",
        "effect": "Weld shares the first anchor identity within this tolerance; coincident open ends are joined."
      },
      {
        "name": "Join endpoints",
        "default": "No pair selected",
        "range": "Two open endpoints",
        "effect": "Connect eligible open ends; inspect contour closure afterward."
      },
      {
        "name": "Repair tolerance",
        "default": "0.01 px",
        "range": "0.000001–20 px",
        "effect": "Threshold for Repair collapsed edges & seams."
      },
      {
        "name": "Remove point tracks/correctives and empty actions/clips",
        "default": "Off",
        "range": "Explicit cleanup checkbox when dependencies exist",
        "effect": "Topology changes with point-animation or corrective dependencies are blocked until this cleanup is chosen. Undo restores removed data."
      }
    ],
    "interactions": [],
    "steps": [
      {
        "title": "Inspect the contour",
        "layer": "Vector Path",
        "tool": "Edit Points",
        "action": "Click Setup, select the Path and press T. Expand Topology.",
        "values": "Choose the intended contour.",
        "expected": "The inspector identifies open/closed state and candidate edge.",
        "verify": "Click an edge to see its split marker.",
        "fix": "Select a Path rather than a group or editable text.",
        "screen": "points"
      },
      {
        "title": "Insert before rigging",
        "layer": "Same Path",
        "tool": "Insert Anchor",
        "action": "Click an edge interior or set Split position and click Insert anchor.",
        "values": "Split position 50%.",
        "expected": "A new anchor preserves the curve.",
        "verify": "Inspect the silhouette and controls.",
        "fix": "Read Shared geometry & animation if blocked.",
        "screen": "points"
      },
      {
        "title": "Connect open ends",
        "layer": "Same Path; two open endpoints",
        "tool": "Edit Points",
        "action": "Select the first endpoint, Cmd/Ctrl-click the second, then choose Join endpoints.",
        "values": "Use Weld only when positions/identities should merge.",
        "expected": "Eligible endpoints connect.",
        "verify": "Check the resulting contour closure and region fill.",
        "fix": "Both anchors must belong to the same shape geometry and be valid endpoints.",
        "screen": "points"
      },
      {
        "title": "Repair cautiously",
        "layer": "Same Path",
        "tool": "Edit Points",
        "action": "Inspect Repair tolerance, then choose Repair collapsed edges & seams.",
        "values": "Start at 0.01 px.",
        "expected": "Collapsed edges/seams within tolerance are repaired; no-op repair creates no change.",
        "verify": "Compare the silhouette; Undo once if needed.",
        "fix": "Increase tolerance only after inspecting actual geometry scale.",
        "screen": "points"
      }
    ],
    "sections": [
      {
        "title": "Animation dependency review",
        "paragraphs": [
          "The cleanup checkbox removes affected source-point tracks, action point tracks and correctives, then cleans empty actions/clips. It is a material, undoable change. Duplicate independently before topology work if another linked user must retain different point animation.",
          "Delete an anchor joins surviving neighbors with a straight edge. Delete a cubic handle straightens its segment. If you want a softer curve, move handles instead of deleting them."
        ]
      },
      {
        "title": "Snap is not weld",
        "paragraphs": [
          "Anchor snap places a dragged anchor at another anchor’s position without merging point identities. After alignment, select the intended pair and weld within a deliberate tolerance."
        ]
      }
    ],
    "pitfalls": [
      {
        "problem": "Two coincident points still behave independently",
        "solution": "Snap aligned positions; Weld merges eligible identities."
      },
      {
        "problem": "Deleting one point destroys curvature",
        "solution": "The surviving edge becomes straight by design. Undo and refine handles."
      },
      {
        "problem": "A linked copy changes too",
        "solution": "Shared geometry is edited once for all users."
      }
    ],
    "demo": "curves",
    "limits": [],
    "related": [
      "tool-edit-points",
      "tool-insert-anchor",
      "tool-vector-fill",
      "point-binding"
    ],
    "sourceFiles": [
      "apps/editor/src/ui/topology_ui.rs",
      "crates/scene-core/src/topology.rs",
      "crates/scene-core/src/editing/topology_edit.rs"
    ],
    "id": "topology",
    "title": "Split, close, join, weld and repair curves",
    "summary": "Change vector connectivity while preserving shared geometry and reviewing animation dependencies."
  },
  {
    "kind": "guide",
    "chapter": "layers",
    "difficulty": "Beginner",
    "minutes": 8,
    "location": "Layers; Draw menu; Library; Characters",
    "mode": "Setup and Animate",
    "shortcuts": [],
    "supports": [
      "Group",
      "Path",
      "Image",
      "Raster"
    ],
    "requires": [],
    "intro": [
      "The document has four base node content types: Group, Path, Image and Raster. Specialized workflows attach metadata or controls to those nodes. This distinction explains which tools are available for a selection.",
      "A Group holds children and opacity; a Path references editable vector geometry with fill/outline; an Image references packaged image artwork; a Raster owns an editable tiled pixel surface."
    ],
    "options": [],
    "interactions": [],
    "steps": [
      {
        "title": "Inspect a mixed scene",
        "layer": "Any layer tree",
        "tool": "Select Shape",
        "action": "Expand groups in Layers and select one vector, one image and one paint row.",
        "values": "Observe Style and disabled tool reasons.",
        "expected": "Each selection exposes appropriate controls.",
        "verify": "T is available only on an eligible vector in Setup; raster tools require a paint layer.",
        "fix": "Read the actual content type instead of relying only on a layer name.",
        "screen": "layers"
      },
      {
        "title": "Create a container",
        "layer": "Document root",
        "tool": "Select Shape",
        "action": "Choose Draw → New Group.",
        "values": "Rename Character.",
        "expected": "A group holds future parts.",
        "verify": "Its children can be expanded independently.",
        "fix": "Add artwork inside it by selecting it before drawing.",
        "screen": "layers"
      }
    ],
    "sections": [
      {
        "title": "Vector shapes and containers",
        "paragraphs": [
          "A Path is an individual vector shape. A normal group can contain many Path shapes. To edit controls or bind artwork, select a Path inside the group. Linked duplicate Paths can reference the same geometry."
        ]
      },
      {
        "title": "Image and paint",
        "paragraphs": [
          "Image and Raster nodes can both be transformed and mesh-deformed, but only Raster is directly editable with Raster Paint/Eraser/Bucket. Imported raster artwork is packaged by the import workflow; it is not automatically an editable paint surface."
        ]
      },
      {
        "title": "Specialized workflows",
        "paragraphs": [
          "Editable text is metadata plus portable outlined geometry on a Path. Convert to outlines before source-point editing or weighted rigging. A drawing layer is a Group with exposure metadata selecting its active cell. A switch is a Group with a selection control for its children; it is not a fifth base content variant.",
          "Bones live in a document skeleton. Character rigs/bone sets organize that skeleton and associated artwork. There is no ordinary Moho Bone Layer type. Cages, pins, raster meshes, effects and 3D geometry are separate controls/metadata associated with nodes rather than proof that every layer supports every tool."
        ]
      }
    ],
    "pitfalls": [
      {
        "problem": "A “bone layer” tutorial step cannot be found",
        "solution": "Use the document skeleton via Add Bone and Skeleton; bind individual vector parts."
      },
      {
        "problem": "A group selected for points has no controls",
        "solution": "Expand it and select a vector Path."
      },
      {
        "problem": "An image does not accept brush pixels",
        "solution": "Create a Raster paint layer."
      }
    ],
    "demo": "transforms",
    "limits": [],
    "related": [
      "layer-management",
      "vector-basics",
      "binding",
      "tool-raster-paint"
    ],
    "sourceFiles": [
      "crates/scene-core/src/document.rs",
      "crates/scene-core/src/drawing.rs",
      "crates/scene-core/src/advanced/mod.rs",
      "apps/editor/src/ui/layers_ui.rs",
      "apps/editor/src/ui/text_ui.rs"
    ],
    "id": "layer-types",
    "title": "Understand layer types",
    "summary": "Distinguish the four base content types from drawing, switch, text, rig and mesh metadata."
  },
  {
    "kind": "guide",
    "chapter": "layers",
    "difficulty": "Beginner",
    "minutes": 10,
    "location": "Layers and row context menu",
    "mode": "Setup and Animate",
    "shortcuts": [
      "Cmd/Ctrl-click: toggle selection",
      "Shift-click: visible-row range",
      "Cmd/Ctrl+A with Layers focused: select listed layers",
      "Delete/Backspace with Layers focused: delete selection"
    ],
    "supports": [
      "Artwork layers and groups"
    ],
    "requires": [],
    "intro": [
      "Layers provides structural multi-selection, drag/drop grouping/reordering and explicit eye/lock controls. Properties and transform gizmos still operate on the active selected layer. Group parts before transforming them together.",
      "Click a row body to select it. Cmd/Ctrl-click toggles rows; Shift-click selects the visible range. A search filters rows; collapse arrows control hierarchy disclosure. Eye and lock controls remain separate from the selection body."
    ],
    "options": [
      {
        "name": "New group (+)",
        "default": "No new group",
        "range": "Button",
        "effect": "Create a group in the selected container or the selected layer’s parent."
      },
      {
        "name": "Duplicate",
        "default": "Independent copy",
        "range": "Button/context menu",
        "effect": "Duplicate selected roots; their descendants follow."
      },
      {
        "name": "Create linked copies",
        "default": "Context-menu option",
        "range": "Selected layers",
        "effect": "Duplicate using shared geometry where supported; later source geometry edits affect linked users."
      },
      {
        "name": "Move up / Move down",
        "default": "Selection unchanged",
        "range": "Sibling reorder buttons",
        "effect": "Move selected sibling roots one step; requires a sibling selection."
      },
      {
        "name": "Filter layers",
        "default": "Empty",
        "range": "Case-insensitive name filter",
        "effect": "Filter the hierarchy without deleting content."
      },
      {
        "name": "Eye",
        "default": "Current-frame own visibility",
        "range": "On / Off",
        "effect": "In Animate the displayed own eye follows visibility channels; a visible child can still be hidden by a parent/control."
      },
      {
        "name": "Lock",
        "default": "Current own lock",
        "range": "On / Off",
        "effect": "Ancestor locks disable child editing; a child cannot unlock an inherited lock."
      }
    ],
    "interactions": [
      {
        "action": "Drag above/below a row",
        "result": "Reorder at that boundary."
      },
      {
        "action": "Drop in a group’s middle",
        "result": "Move the selection inside the group."
      },
      {
        "action": "Drop to document root",
        "result": "Move selected layers out of nested containers."
      },
      {
        "action": "Right-click a row",
        "result": "Open properties, root move, duplicate, linked-copy or delete actions."
      }
    ],
    "steps": [
      {
        "title": "Select a complete part",
        "layer": "Sibling arm shapes",
        "tool": "Select Shape",
        "action": "Click one row then Cmd/Ctrl-click the others.",
        "values": "Use Shift for a contiguous visible range.",
        "expected": "Several rows highlight with one active layer.",
        "verify": "The selection count matches intended pieces.",
        "fix": "Clear filters if a needed part is omitted.",
        "screen": "layers"
      },
      {
        "title": "Group the pieces",
        "layer": "Character group",
        "tool": "Select Shape",
        "action": "Create a group, then drag the selected part rows into its middle.",
        "values": "Name Arm front.",
        "expected": "The parts become children.",
        "verify": "Expand/collapse the new group and inspect placement.",
        "fix": "Avoid dropping above/below when you intend inside.",
        "screen": "layers"
      },
      {
        "title": "Control stacking",
        "layer": "Sibling parts",
        "tool": "Select Shape",
        "action": "Use Move up/down or drag to a sibling boundary.",
        "values": "Choose the desired foreground/background ordering.",
        "expected": "Overlaps reflect the new stack order.",
        "verify": "Inspect the arm at a crossing pose.",
        "fix": "Reorder in the correct parent rather than moving it into an unintended group.",
        "screen": "layers"
      },
      {
        "title": "Protect finished artwork",
        "layer": "Finished background group",
        "tool": "Select Shape",
        "action": "Click its lock; toggle its eye for a visibility check.",
        "values": "Restore visibility after checking.",
        "expected": "Descendants inherit the lock/hidden state.",
        "verify": "Try selecting a child and read the inherited-lock reason.",
        "fix": "Unlock the ancestor before editing the child.",
        "screen": "layers"
      }
    ],
    "sections": [
      {
        "title": "Structural safety",
        "paragraphs": [
          "A document root cannot be duplicated, deleted or moved. Groups cannot move into themselves or descendants. Cross-document drags, locked destinations and locked moved layers are rejected. Multi-layer operations plan the affected roots and commit atomically.",
          "Layer parent controls are also available in Layer Settings in Setup. Bone parenting is a separate skeleton relationship; grouping artwork does not create bone inheritance."
        ]
      }
    ],
    "pitfalls": [
      {
        "problem": "Delete removes more than one item",
        "solution": "Layers focus routes Delete to the structural selection. Check highlighted rows before deleting; Undo restores the operation."
      },
      {
        "problem": "A child eye is on but artwork is hidden",
        "solution": "A parent, exposure or switch can hide it."
      },
      {
        "problem": "One property changes while many rows are selected",
        "solution": "Properties edit the active row, not all selected rows."
      }
    ],
    "demo": "parenting",
    "limits": [],
    "related": [
      "layer-types",
      "layer-transforms",
      "masking-blending",
      "bone-hierarchy"
    ],
    "sourceFiles": [
      "apps/editor/src/ui/layers_ui.rs",
      "apps/editor/src/layer_ops.rs",
      "apps/editor/src/ui.rs"
    ],
    "id": "layer-management",
    "title": "Organize, parent and reorder layers",
    "summary": "Use the hierarchy for precise selection, grouping, visibility, locks and atomic structural edits."
  },
  {
    "kind": "guide",
    "chapter": "layers",
    "difficulty": "Beginner",
    "minutes": 9,
    "location": "Layer tools and Properties → Transform",
    "mode": "Setup and Animate",
    "shortcuts": [],
    "supports": [
      "Paths, groups, images, paint and text"
    ],
    "requires": [],
    "intro": [
      "Layer transforms change placement, rotation and size while retaining source geometry. Setup edits the rest matrix. Animate writes LayerPosition, LayerRotation and LayerScale values relative to the rest design.",
      "Pivots are temporary UI choices. Center, Origin or a dragged Custom pivot controls an operation; the resulting translation compensation is saved as ordinary transform data. Pivots reset when selection changes."
    ],
    "options": [
      {
        "name": "Move / Rotate / Scale",
        "default": "Current active tool",
        "range": "Three tools",
        "effect": "Choose an operation without leaving layer properties."
      },
      {
        "name": "Axes",
        "default": "Local",
        "range": "Local / World",
        "effect": "Choose the drag axes. Position fields show parent px in Local and world px in World."
      },
      {
        "name": "Pivot",
        "default": "Center",
        "range": "Center / Origin / Custom by dragging marker",
        "effect": "Reference for rotation and scale. The amber pivot is view state, creates no keys and resets when selection changes."
      },
      {
        "name": "Position X / Y",
        "default": "Current transform",
        "range": "Finite values in px",
        "effect": "Numeric position is in parent or world coordinates. Setup changes rest placement; Animate writes position keys."
      },
      {
        "name": "Rotation",
        "default": "Current transform",
        "range": "Degrees",
        "effect": "Setup displays parent-space rest rotation. Animate displays rotation offset from rest, retaining full turns."
      },
      {
        "name": "Scale X / Y",
        "default": "100% for an identity transform",
        "range": "0.1–100,000%",
        "effect": "Positive local scale; Animate values are multipliers relative to rest. Existing smaller imported values are preserved during inspection."
      },
      {
        "name": "Uniform scale / Shift",
        "default": "On",
        "range": "On / Off",
        "effect": "Link X/Y scaling; holding Shift also enforces proportions for a drag."
      },
      {
        "name": "Snap",
        "default": "Off",
        "range": "On / Off; Ctrl temporarily enables",
        "effect": "Snap drag movement by the grid, rotation by 15°, and scale factors by 10%. Numeric edits are not forced to the drag grid."
      },
      {
        "name": "Grid",
        "default": "10 px",
        "range": "0.1–1000 px",
        "effect": "Movement snap interval."
      },
      {
        "name": "Key transforms here",
        "default": "Available in Animate",
        "range": "Explicit button",
        "effect": "Insert LayerPosition, LayerRotation and LayerScale keys at the current frame; existing outgoing interpolation is preserved."
      }
    ],
    "interactions": [],
    "steps": [
      {
        "title": "Place a prop",
        "layer": "Unbound prop Path",
        "tool": "Move Layer",
        "action": "In Setup select the prop, choose Local axes and drag its X arrow.",
        "values": "Grid 10 px; Snap optional.",
        "expected": "The prop moves along its local axis.",
        "verify": "Its point coordinates remain the same with T.",
        "fix": "Unlock the ancestor; choose the actual layer.",
        "screen": "shapes"
      },
      {
        "title": "Hinge a part",
        "layer": "Same prop",
        "tool": "Rotate Layer",
        "action": "Choose Origin or drag the amber pivot to the hinge; turn the part.",
        "values": "Shift for 15° increments.",
        "expected": "The chosen pivot stays fixed.",
        "verify": "Inspect position compensation and Undo once.",
        "fix": "Custom pivot placement alone does not author a change.",
        "screen": "shapes"
      },
      {
        "title": "Animate separately",
        "layer": "Same unbound prop",
        "tool": "Scale Layer",
        "action": "Switch to Animate, establish starting transform keys, seek later and scale.",
        "values": "Uniform scale On; around 125%.",
        "expected": "A scale channel and any pivot compensation are keyed.",
        "verify": "Return to Setup to compare rest scale.",
        "fix": "Use Local/uniform scale if World would require shear.",
        "screen": "timeline"
      }
    ],
    "sections": [
      {
        "title": "What the numbers mean",
        "paragraphs": [
          "Local numeric position is parent-space px; World position is document-space px. Numeric rotation is parent-space rest orientation in Setup and an unwrapped offset from rest in Animate. Numeric scale uses local axes; 100% in Animate means the rest scale.",
          "Snap affects drag deltas: grid movement, 15° rotation and 10% factor steps. Ctrl temporarily enables it. Numeric values retain entered precision. Positive scale prevents an accidental flip when a handle crosses its pivot."
        ]
      },
      {
        "title": "Limits and driven layers",
        "paragraphs": [
          "Bone-bound artwork and groups containing it require Setup for layer transforms; pose controls animate the rig. Procedural/action-driven transforms use their own controls. Animated shear/mirroring and a multi-layer transform gizmo are not available."
        ]
      }
    ],
    "pitfalls": [
      {
        "problem": "A hinge motion creates position keys too",
        "solution": "Pivot compensation needs translation; it is part of preserving the hinge."
      },
      {
        "problem": "Auto-key Off blocks a rotation",
        "solution": "Every changed channel, including pivot position compensation, needs a key at this frame."
      },
      {
        "problem": "World editing fails under a transformed parent",
        "solution": "Use Local axes or uniform scale to avoid animated shear."
      }
    ],
    "demo": "transforms",
    "limits": [],
    "related": [
      "tool-move-layer",
      "tool-rotate-layer",
      "tool-scale-layer",
      "setup-and-frame-zero"
    ],
    "sourceFiles": [
      "apps/editor/src/ui/transform_ui.rs",
      "apps/editor/src/transform.rs"
    ],
    "id": "layer-transforms",
    "title": "Transform layers and place pivots",
    "summary": "Use Local/World axes, rest transforms and ordinary animation channels without changing vector geometry.",
    "exampleProject": "transform-study"
  },
  {
    "kind": "guide",
    "chapter": "layers",
    "difficulty": "Intermediate",
    "minutes": 10,
    "location": "Window → Layer Settings → Compositing; Window → Effects",
    "mode": "Setup and Animate",
    "shortcuts": [],
    "supports": [
      "Group effects and child mask sources"
    ],
    "requires": [],
    "intro": [
      "A group mask uses a direct child’s rendered alpha to reveal the other children. The source child is excluded from the visible content. Invert alpha mask reverses the reveal. This is useful for pupils inside eye whites or a texture inside a silhouette.",
      "The basic group compositor offers Normal, Multiply, Screen and Overlay. Effects adds its separate ordered filters and luminance-mask controls. Paint-brush Stroke blend is a different operation that combines new pixels on one raster surface."
    ],
    "options": [
      {
        "name": "Group blend",
        "default": "Normal",
        "range": "Normal / Multiply / Screen / Overlay",
        "effect": "Composite this group using the selected blend mode."
      },
      {
        "name": "Alpha mask source",
        "default": "No mask",
        "range": "Direct children of selected group",
        "effect": "Use a child’s rendered alpha, including supported gradients/animation."
      },
      {
        "name": "Invert alpha mask",
        "default": "Off",
        "range": "On / Off",
        "effect": "Reverse which alpha regions reveal content."
      },
      {
        "name": "Remove group effect",
        "default": "Available",
        "range": "Button",
        "effect": "Remove the basic blend/mask entry for the selected group."
      }
    ],
    "interactions": [],
    "steps": [
      {
        "title": "Prepare eye pieces",
        "layer": "Eye group with mask and pupil children",
        "tool": "Select Shape",
        "action": "Put an opaque eye-white silhouette and pupil inside the same normal group.",
        "values": "Both must be direct children for this simple example.",
        "expected": "The group has a clean mask candidate.",
        "verify": "Expand the group and inspect both rows.",
        "fix": "A drawing exposure layer cannot also be a masked group; use a separate wrapper.",
        "screen": "layers"
      },
      {
        "title": "Choose the source",
        "layer": "Eye group",
        "tool": "Select Shape",
        "action": "Open Layer Settings → Compositing, choose the eye silhouette as Alpha mask source.",
        "values": "Blend Normal; Invert Off.",
        "expected": "Pupil content is clipped by the silhouette alpha.",
        "verify": "Move the pupil partly beyond the silhouette and inspect the edge.",
        "fix": "Choose a direct child with nonzero alpha and show its ancestors.",
        "screen": "masking"
      },
      {
        "title": "Check inversion and blending",
        "layer": "Same group",
        "tool": "Select Shape",
        "action": "Toggle Invert, then restore it; compare Multiply and Normal if desired.",
        "values": "Leave the intended final blend selected.",
        "expected": "The reveal or group composite changes.",
        "verify": "Review the character over its real background.",
        "fix": "Restore Normal if an unintended backdrop interaction appears.",
        "screen": "masking"
      }
    ],
    "sections": [
      {
        "title": "Professional usage",
        "paragraphs": [
          "Use a dedicated wrapper group for a reusable mask. Keep the source silhouette simple and clearly named, and verify its alpha at the animated frames that matter. The mask is not a vector Boolean cut and does not alter source points.",
          "For luminance masks and filter order, use Effects and its dedicated reference. Basic compositing here only selects alpha/inversion and group blend."
        ]
      }
    ],
    "pitfalls": [
      {
        "problem": "The mask silhouette itself disappears",
        "solution": "It is used as the mask source and excluded from visible content; add another visible copy if the design needs it."
      },
      {
        "problem": "Everything vanishes",
        "solution": "Check mask alpha, inversion, source visibility and the chosen direct-child source."
      },
      {
        "problem": "A drawing group cannot be masked",
        "solution": "Use a normal parent wrapper around the exposure-controlled group."
      }
    ],
    "demo": "masking",
    "limits": [],
    "related": [
      "layer-types",
      "layer-management",
      "fill-stroke-styles",
      "luminance-masks",
      "layer-effects"
    ],
    "sourceFiles": [
      "apps/editor/src/ui/art_ui.rs",
      "crates/scene-core/src/drawing.rs",
      "apps/editor/src/ui/effects_ui.rs"
    ],
    "id": "masking-blending",
    "title": "Mask artwork and blend groups",
    "summary": "Use a direct child’s rendered alpha as a group mask and choose the implemented blend modes."
  },
  {
    "kind": "guide",
    "chapter": "rigging",
    "difficulty": "Beginner",
    "minutes": 10,
    "location": "Bone tools; Window → Skeleton",
    "mode": "Setup and Animate",
    "shortcuts": [],
    "supports": [
      "Document skeleton and vector bindings"
    ],
    "requires": [],
    "intro": [
      "A bone is an invisible animation control with a head, a tip and a direction. The editor draws it as an overlay so you can select and pose it; the overlay itself is not character artwork. Length and rest angle define its construction. A pose angle rotates it relative to that construction.",
      "A parent carries its children. Rotating an upper-arm parent moves the forearm’s joint and carries its direction; rotating the forearm child changes its angle within that moving parent frame. Artwork follows only after binding."
    ],
    "options": [],
    "interactions": [],
    "steps": [
      {
        "title": "Build the upper segment",
        "layer": "Arm artwork",
        "tool": "Add Bone",
        "action": "Enter Setup; drag from shoulder to elbow.",
        "values": "A clear root length around 140 px.",
        "expected": "A rest root appears.",
        "verify": "Skeleton lists the new bone.",
        "fix": "Use Alt/Option if another bone remains selected.",
        "screen": "bones"
      },
      {
        "title": "Build the lower segment",
        "layer": "Upper bone selected",
        "tool": "Add Bone",
        "action": "Draw toward the wrist with the parent selected.",
        "values": "Connected child head at parent tip.",
        "expected": "A two-bone chain appears.",
        "verify": "The Skeleton list indents the child under its parent.",
        "fix": "Inspect Parent and Snap head to parent tip if necessary.",
        "screen": "bones"
      },
      {
        "title": "Attach the artwork",
        "layer": "Arm Path",
        "tool": "Point Weights",
        "action": "Choose the intended upper/lower bones and Apply automatic weights.",
        "values": "Only the arm branch allowed.",
        "expected": "The Path has normalized skin weights.",
        "verify": "Both bones have sensible influence colors.",
        "fix": "Select the actual vector shape rather than its group.",
        "screen": "binding"
      },
      {
        "title": "Test the relationship",
        "layer": "Same Path",
        "tool": "Test Bones",
        "action": "Rotate the parent, then the child in the temporary test.",
        "values": "Try ±30°.",
        "expected": "The hierarchy carries the joint and the binding carries artwork.",
        "verify": "No animation keys appear.",
        "fix": "If a part stays still, inspect that individual Path’s binding.",
        "screen": "rig-test"
      }
    ],
    "sections": [
      {
        "title": "Three independent relationships",
        "paragraphs": [
          "Layer parenting organizes artwork containers and transform inheritance. Bone parenting organizes the skeleton. Binding maps artwork or control points to bones. A layer group alone creates neither a bone parent nor a skin binding."
        ]
      },
      {
        "title": "Cutout or flexible design",
        "paragraphs": [
          "Rigid binding makes a solid piece follow one bone. Weighted binding blends bone transforms per anchor/handle to bend a contour. Start with rigid pieces if you want simple hinged cutout animation; use a flexible contour when a continuous elbow/knee outline matters."
        ]
      },
      {
        "title": "What is not a bone",
        "paragraphs": [
          "Vector/raster deformation pins are separate deformation controls. They are not Moho Pin Bones. The current skeletal data has no per-bone strength-radius property; explicit allowed sets and point weights control influence."
        ]
      }
    ],
    "pitfalls": [
      {
        "problem": "Expecting bone overlays in a render",
        "solution": "They are editing overlays; the artwork is what renders."
      },
      {
        "problem": "A correctly posed skeleton does not move artwork",
        "solution": "Binding is a separate step."
      },
      {
        "problem": "Rest editing ruins existing motion",
        "solution": "Build and test the rest rig before detailed animation; save native checkpoints."
      }
    ],
    "demo": "bones",
    "limits": [],
    "related": [
      "tool-add-bone",
      "bone-hierarchy",
      "binding",
      "tool-test-bones"
    ],
    "sourceFiles": [
      "crates/scene-core/src/skeleton.rs",
      "apps/editor/src/ui/rig_ui.rs",
      "apps/editor/src/ui/rig_workflow_ui.rs",
      "apps/editor/src/rigging.rs"
    ],
    "id": "skeletal-basics",
    "title": "Bones from the beginning",
    "summary": "Understand rest bones, pose angles, hierarchy and the attachment that makes artwork follow them.",
    "exampleProject": "complete-arm"
  },
  {
    "kind": "guide",
    "chapter": "rigging",
    "difficulty": "Beginner",
    "minutes": 9,
    "location": "Window → Skeleton; bone Style / Properties",
    "mode": "Setup for rest parenting",
    "shortcuts": [],
    "supports": [
      "Skeleton bones within eligible character sets"
    ],
    "requires": [],
    "intro": [
      "A root uses document-space rest origin. A child’s origin is measured in its parent’s rest head frame. Connected children normally start at (parent length, 0), placing their head exactly at the parent tip.",
      "Select a bone in Skeleton or on the canvas. In Setup, Parent excludes the selected bone, its descendants and incompatible character-set bones so the UI cannot propose a cycle. Reparenting preserves rest placement; snapping to the new parent’s tip is a separate deliberate step."
    ],
    "options": [
      {
        "name": "Selected bone",
        "default": "Current independent bone selection",
        "range": "Existing skeleton bones",
        "effect": "Choose a bone in the context bar, Skeleton window or canvas. Layer selection remains separate."
      },
      {
        "name": "Name",
        "default": "Bone N when created",
        "range": "Text",
        "effect": "Give each joint a descriptive name; naming does not change hierarchy."
      },
      {
        "name": "Parent",
        "default": "Selected parent at creation; first bone is root",
        "range": "Root or eligible bones",
        "effect": "In Setup, reparent without creating a cycle. Descendants and bones in a different character bone set are excluded."
      },
      {
        "name": "Head X / Y",
        "default": "Drawn head position",
        "range": "Parent-space px; document space for roots",
        "effect": "Move the rest head in Setup."
      },
      {
        "name": "Length",
        "default": "Drawn length",
        "range": "0.01–10,000 px",
        "effect": "Rest-bone length. Canvas creation ignores a head-to-tip distance of 2 px or less."
      },
      {
        "name": "Rest angle",
        "default": "Drawn direction",
        "range": "Degrees",
        "effect": "Orientation relative to the parent rest frame; this is separate from the animated pose angle."
      },
      {
        "name": "Snap head to parent tip",
        "default": "Available for a child",
        "range": "Button",
        "effect": "Attach the head at the parent’s rest tip while preserving world orientation. Required for the direct two-bone IK solver."
      },
      {
        "name": "Limit pose rotation",
        "default": "Off for a new bone",
        "range": "On / Off",
        "effect": "Enable pose-angle limits. Enabling starts with −90° to +90° relative to rest."
      },
      {
        "name": "Min / Max",
        "default": "−90° / +90° after enabling",
        "range": "Min −360°–0°; Max 0°–360°",
        "effect": "Clamp posing and Test Bones without changing the bone’s rest orientation."
      }
    ],
    "interactions": [],
    "steps": [
      {
        "title": "Read the tree",
        "layer": "Skeleton",
        "tool": "Pose Bones",
        "action": "Open Skeleton and select an arm child.",
        "values": "Setup.",
        "expected": "Properties identify the selected parent.",
        "verify": "Trace the indented root-to-tip chain.",
        "fix": "Rename ambiguous Bone N controls before continuing.",
        "screen": "bones"
      },
      {
        "title": "Change parent deliberately",
        "layer": "Selected child bone",
        "tool": "Pose Bones",
        "action": "Choose a compatible Parent in the dropdown.",
        "values": "Use the intended upper segment.",
        "expected": "The rest placement is preserved while hierarchy changes.",
        "verify": "Check its head and angle values.",
        "fix": "An excluded target may be a descendant or another character set.",
        "screen": "bones"
      },
      {
        "title": "Make a connected joint",
        "layer": "Same child",
        "tool": "Pose Bones",
        "action": "Click Snap head to parent tip.",
        "values": "Head becomes parent-tip local position; world orientation preserved.",
        "expected": "The joint is attached for direct two-bone IK.",
        "verify": "Test the child tip in Animate with IK On.",
        "fix": "Use FK for intentionally offset bones.",
        "screen": "bones"
      },
      {
        "title": "Test the branch",
        "layer": "Bound limb",
        "tool": "Test Bones",
        "action": "Rotate the root and child independently.",
        "values": "±30° preview angles.",
        "expected": "Children inherit parent motion while retaining their local rotation.",
        "verify": "Unrelated roots remain independent.",
        "fix": "Undo the hierarchy edit if the wrong branch moves.",
        "screen": "rig-test"
      }
    ],
    "sections": [
      {
        "title": "Deleting a branch",
        "paragraphs": [
          "Delete branch removes the selected bone and descendants and cleans dependent bindings and keys. Undo restores the preceding rig. Review the branch before deletion; the child list matters as much as the selected shaft.",
          "Deleting an influencing bone can unbind rigid artwork or renormalize surviving weighted influences where possible. Inspect every affected shape afterward."
        ]
      }
    ],
    "pitfalls": [
      {
        "problem": "A new branch accidentally inherits the last bone",
        "solution": "Use New root or Alt/Option-drag."
      },
      {
        "problem": "Reparenting did not attach the joint",
        "solution": "Preserving placement and snapping are separate operations."
      },
      {
        "problem": "A part moves twice through its artwork hierarchy",
        "solution": "Keep layer transforms, bone hierarchy and bindings intentional; inspect the evaluated frame before adding drivers."
      }
    ],
    "demo": "parenting",
    "limits": [],
    "related": [
      "tool-add-bone",
      "tool-pose-bones",
      "skeletal-basics",
      "constraints-fk-ik"
    ],
    "sourceFiles": [
      "apps/editor/src/ui/rig_ui.rs",
      "crates/scene-core/src/skeleton.rs",
      "crates/scene-core/src/editing.rs"
    ],
    "id": "bone-hierarchy",
    "title": "Parent bones and connect joints",
    "summary": "Organize roots and branches, preserve rest placement and prepare a valid two-bone IK joint.",
    "exampleProject": "full-body-skeleton"
  },
  {
    "kind": "guide",
    "chapter": "rigging",
    "difficulty": "Beginner",
    "minutes": 12,
    "location": "Point Weights; Style / Properties binding inspector",
    "mode": "Setup only",
    "shortcuts": [],
    "supports": [
      "Vector Path skeletal bindings"
    ],
    "requires": [
      "A rest skeleton.",
      "An unlocked selected vector Path; convert editable text if weighted deformation is needed."
    ],
    "intro": [
      "Binding makes artwork respond to the skeleton. A rigid binding follows one bone as a solid cutout. A weighted binding blends bone transforms for each vector control point so a continuous shape can bend. A group is a container: select and bind each intended child Path.",
      "Choose a selected bone independently from the artwork selection. New unbound artwork starts its automatic candidate set with that selected bone rather than silently choosing the entire skeleton."
    ],
    "options": [
      {
        "name": "Selected bone / weight display",
        "default": "Current selected bone",
        "range": "Skeleton bones",
        "effect": "Select the rigid target or the bone whose point influence is shown."
      },
      {
        "name": "Bind rigid to selected bone",
        "default": "Unbound on new shapes",
        "range": "Button",
        "effect": "Attach this vector piece to one bone, replacing its previous binding and manual weights."
      },
      {
        "name": "Unbind",
        "default": "Available on bound artwork",
        "range": "Button",
        "effect": "Remove this shape’s binding; undo restores it."
      },
      {
        "name": "Bones for automatic weights",
        "default": "Existing allowed set; selected bone for a new unbound shape",
        "range": "Checked distinct bones",
        "effect": "Candidate choices do not alter the current binding until Apply."
      },
      {
        "name": "Selected only / Selected branch / All / Clear",
        "default": "Candidate set unchanged",
        "range": "Four buttons",
        "effect": "Set the candidate list explicitly. Use Selected branch for a limb; All includes the entire skeleton."
      },
      {
        "name": "Filter bones",
        "default": "Empty",
        "range": "Case-insensitive name search",
        "effect": "Narrow the displayed checklist without changing its checks."
      },
      {
        "name": "Apply automatic weights",
        "default": "Disabled with empty set",
        "range": "Button",
        "effect": "Calculate normalized per-control-point weights from rest-space bone distance using only checked bones."
      },
      {
        "name": "Replace weights / Keep current",
        "default": "No replacement pending",
        "range": "Inline review for an existing binding",
        "effect": "Confirm replacement or retain the current binding and manual weight corrections."
      },
      {
        "name": "Include adjacent handles",
        "default": "On",
        "range": "On / Off",
        "effect": "Apply a point weight correction to adjacent handles where applicable."
      },
      {
        "name": "Bone influence sliders",
        "default": "Existing normalized weights",
        "range": "0–100%",
        "effect": "Set the selected point’s influence for an allowed bone; remaining influences rescale so the total remains 100%."
      },
      {
        "name": "Assign 100% to selected bone",
        "default": "Available for an allowed selected bone",
        "range": "Button",
        "effect": "Rigidly assign the selected point (and optionally its adjacent handles) while keeping the shape’s weighted binding."
      }
    ],
    "interactions": [],
    "steps": [
      {
        "title": "Bind a rigid hand",
        "layer": "Hand Path and hand/forearm bone",
        "tool": "Point Weights",
        "action": "In Setup choose Bind rigid to selected bone.",
        "values": "Select the intended one bone.",
        "expected": "The hand follows that bone as a solid piece.",
        "verify": "Use Test Bones and inspect its joint overlap.",
        "fix": "If it stays still, confirm the bound Path and selected bone IDs/names.",
        "screen": "binding"
      },
      {
        "title": "Bind a flexible arm",
        "layer": "Arm silhouette Path",
        "tool": "Point Weights",
        "action": "Select the upper bone, choose Selected branch and inspect the checklist.",
        "values": "Allow only intended upper and lower arm bones.",
        "expected": "The candidate set is local to this shape.",
        "verify": "No face/leg controls are checked.",
        "fix": "Use Clear and explicit checks for a complicated branch.",
        "screen": "binding"
      },
      {
        "title": "Apply the candidate",
        "layer": "Same Path",
        "tool": "Point Weights",
        "action": "Click Apply automatic weights; if already bound, review Replace weights / Keep current.",
        "values": "Replace only when you intend to discard current manual weights.",
        "expected": "Normalized per-point weights are stored.",
        "verify": "Inspect both arm-bone influence ranges.",
        "fix": "Changing the checklist alone does not change the applied binding.",
        "screen": "weights"
      },
      {
        "title": "Test before detail",
        "layer": "Same Path",
        "tool": "Test Bones",
        "action": "Try positive and negative bends, then return to Point Weights.",
        "values": "About ±30° for a first check.",
        "expected": "Joint silhouette shows where to refine weights.",
        "verify": "Rigid parts stay solid; flexible parts bend without unrelated pulls.",
        "fix": "Correct allowed bones or individual control weights before adding correctives.",
        "screen": "rig-test"
      }
    ],
    "sections": [
      {
        "title": "How automatic weights begin",
        "paragraphs": [
          "The algorithm measures each control point’s rest-space distance to allowed bone segments, takes up to four initial influences and normalizes them. It has no bone-strength slider. The explicit allowed set prevents distant but unrelated controls from entering the result.",
          "Binding replacement is scoped to this one shape. Other shapes keep their bindings; Use Unbind only when this shape should stop following the skeleton."
        ]
      },
      {
        "title": "Images and paint",
        "paragraphs": [
          "Direct vector binding is not the raster deformation workflow. Image and paint nodes can use a raster mesh with its own vertex weights/pins. A perspective quad is another implemented deformation control; neither makes Point Weights a general image-binding tool."
        ]
      }
    ],
    "pitfalls": [
      {
        "problem": "Selecting a group does not bind all its pieces",
        "solution": "Expand and bind each vector Path or use a complete character rig workflow."
      },
      {
        "problem": "The arm pulls toward a face control",
        "solution": "Restrict the allowed set and reapply; then refine normalized point weights."
      },
      {
        "problem": "Reapplying loses a hand-tuned elbow",
        "solution": "Replace weights deliberately recalculates this shape. Undo restores the prior binding."
      }
    ],
    "demo": "binding",
    "limits": [],
    "related": [
      "tool-weights",
      "point-binding",
      "tool-test-bones",
      "skeletal-basics",
      "raster-mesh"
    ],
    "sourceFiles": [
      "apps/editor/src/ui/rig_ui.rs",
      "apps/editor/src/ui/rig_workflow_ui.rs",
      "apps/editor/src/rigging.rs",
      "crates/scene-core/src/skeleton.rs"
    ],
    "id": "binding",
    "title": "Attach artwork: rigid or weighted",
    "summary": "Choose the right binding per vector piece, limit its bone set and verify deformation before animation.",
    "exampleProject": "complete-arm"
  },
  {
    "kind": "guide",
    "chapter": "rigging",
    "difficulty": "Intermediate",
    "minutes": 11,
    "location": "Point Weights → Inspect and correct weights",
    "mode": "Setup only",
    "shortcuts": [],
    "supports": [
      "Weighted vector bindings"
    ],
    "requires": [
      "A vector Path with applied weighted binding.",
      "At least one allowed bone selected for display."
    ],
    "intro": [
      "Point binding here means assigning explicit normalized influences to individual vector anchors and Bézier handles. Assign 100% creates a pure point influence within the existing weighted binding; it does not turn the whole shape into a rigid layer binding.",
      "The selected bone controls the influence heat map. Coral means 0%; teal means 100%; the selected point is amber. The count/range includes anchors and handles, matching the actual editable inventory."
    ],
    "options": [
      {
        "name": "Include adjacent handles",
        "default": "On",
        "range": "On / Off",
        "effect": "Carry an anchor weight correction to adjacent handles."
      },
      {
        "name": "Allowed bone sliders",
        "default": "Current percentages",
        "range": "0–100%",
        "effect": "Set one influence while rescaling the others."
      },
      {
        "name": "Assign 100% to selected bone",
        "default": "Enabled for an applied allowed bone",
        "range": "Button",
        "effect": "Purely assign this point (and optionally handles)."
      },
      {
        "name": "Selected bone",
        "default": "Current displayed bone",
        "range": "Applied set for useful editing",
        "effect": "A bone outside the applied set cannot receive a point assignment."
      }
    ],
    "interactions": [],
    "steps": [
      {
        "title": "Choose a diagnostic bone",
        "layer": "Weighted arm Path",
        "tool": "Point Weights",
        "action": "In Setup choose the lower arm bone for display.",
        "values": "Keep applied allowed set unchanged.",
        "expected": "The points show lower-arm influence.",
        "verify": "The inspector reports influenced count and range.",
        "fix": "A candidate list change must be applied before it becomes editable binding.",
        "screen": "weights"
      },
      {
        "title": "Hold the upper end",
        "layer": "Shoulder-region anchor",
        "tool": "Point Weights",
        "action": "Click a shoulder anchor, select the upper bone and Assign 100%.",
        "values": "Include adjacent handles On.",
        "expected": "The shoulder endpoint follows the upper segment.",
        "verify": "Choose lower bone again and confirm this point is near 0%.",
        "fix": "If assignment is disabled, choose a bone in the applied allowed set.",
        "screen": "weights"
      },
      {
        "title": "Blend the elbow",
        "layer": "Elbow anchor/handles",
        "tool": "Point Weights",
        "action": "Set a blended influence at the joint.",
        "values": "Start around 50/50 and inspect neighboring handles.",
        "expected": "Both segments contribute smoothly.",
        "verify": "Test a bend in both directions.",
        "fix": "A 50/50 value is a starting exercise, not a universal correct weight.",
        "screen": "rig-test"
      },
      {
        "title": "Compare corrections",
        "layer": "Same arm",
        "tool": "Test Bones",
        "action": "Bend the same angles before and after one Undo/Redo if useful.",
        "values": "Use a repeatable ±30° test.",
        "expected": "You can identify the weight edit’s effect.",
        "verify": "Inspect the tangent, silhouette and any rigid accessory overlap.",
        "fix": "Return to weights or improve source point placement if no blend solves the shape.",
        "screen": "rig-test"
      }
    ],
    "sections": [
      {
        "title": "Why handles matter",
        "paragraphs": [
          "Handles steer the curve between anchors. Different handle weights can cause a kink even when both endpoint anchors look correctly positioned. Keep attached handles with their anchor for predictable rigid regions, then intentionally tune a transition if the design requires it."
        ]
      },
      {
        "title": "Topology after weights",
        "paragraphs": [
          "Inserted controls receive interpolated weights and the binding inventory is repaired. However point animation and correctives can block topology changes until their explicit cleanup is chosen. Finalize important bend topology early."
        ]
      }
    ],
    "pitfalls": [
      {
        "problem": "The displayed total does not behave like independent sliders",
        "solution": "Influences normalize together; increasing one reduces the others."
      },
      {
        "problem": "A rigidly bound shape has no point sliders",
        "solution": "Apply weighted binding first."
      },
      {
        "problem": "A Legacy spatial shape lacks editable influences",
        "solution": "Convert it by applying automatic weights."
      }
    ],
    "demo": "point-binding",
    "limits": [],
    "related": [
      "tool-weights",
      "binding",
      "tool-edit-points",
      "topology",
      "tool-corrective"
    ],
    "sourceFiles": [
      "apps/editor/src/ui/rig_ui.rs",
      "apps/editor/src/ui/rig_workflow_ui.rs",
      "crates/scene-core/src/skeleton.rs"
    ],
    "id": "point-binding",
    "title": "Correct point and handle influences",
    "summary": "Use normalized percentages and pure assignments to fix unwanted flexible deformation.",
    "exampleProject": "advanced-limb"
  },
  {
    "kind": "guide",
    "chapter": "rigging",
    "difficulty": "Intermediate",
    "minutes": 12,
    "location": "Bone properties; Actions → IK targets",
    "mode": "Setup and Animate",
    "shortcuts": [],
    "supports": [
      "Pose angles and connected skeleton chains"
    ],
    "requires": [],
    "intro": [
      "Forward kinematics (FK) sets local bone angles; parent movement carries descendants. Inverse kinematics (IK) solves angles to approach a tip target. Rig Lab’s direct Pose Bones tip solver uses one connected parent/child pair. Persistent IK targets are separate named controls in Actions.",
      "Pose limits are offsets from the bone’s rest orientation, not absolute document angles. Enabling Limit pose rotation starts with −90° to +90°. They clamp normal pose edits and temporary Test Bones."
    ],
    "options": [
      {
        "name": "Limit pose rotation",
        "default": "Off on new bones",
        "range": "On / Off",
        "effect": "Enable local pose bounds."
      },
      {
        "name": "Min / Max",
        "default": "−90° / +90° after enabling",
        "range": "Min −360°–0°; Max 0°–360°",
        "effect": "Allow the joint’s intended bend range."
      },
      {
        "name": "FK tip / Two-bone IK",
        "default": "Two-bone IK initially enabled",
        "range": "Two modes",
        "effect": "Choose direct tip behavior in Animate."
      },
      {
        "name": "Reverse IK bend",
        "default": "Off",
        "range": "On / Off",
        "effect": "Choose the direct two-bone elbow/knee direction."
      },
      {
        "name": "Persistent IK target",
        "default": "None on a new scene",
        "range": "Actions → IK targets",
        "effect": "A named chain goal evaluated after angle keys; detailed target settings belong to that control."
      }
    ],
    "interactions": [],
    "steps": [
      {
        "title": "Set a safe joint range",
        "layer": "Lower arm bone",
        "tool": "Pose Bones",
        "action": "In Setup select the lower bone and expand Angle limits.",
        "values": "Enable; try Min −120°, Max 0°.",
        "expected": "The forearm can bend one way around rest.",
        "verify": "Test Bones respects the chosen range.",
        "fix": "Use bounds matching the artwork’s rest orientation.",
        "screen": "bones"
      },
      {
        "title": "Inspect FK",
        "layer": "Same joint",
        "tool": "Pose Bones",
        "action": "Switch to Animate, choose FK tip and set a local angle.",
        "values": "Try −45°.",
        "expected": "The local bone rotates; its children inherit motion.",
        "verify": "Parent and child keys remain understandable.",
        "fix": "If an enabled target overrides it, inspect that target first.",
        "screen": "bones"
      },
      {
        "title": "Prepare direct IK",
        "layer": "Connected lower bone",
        "tool": "Pose Bones",
        "action": "In Setup use Snap head to parent tip; return to Animate and enable IK.",
        "values": "Rest child head must exactly match parent tip.",
        "expected": "The pair is eligible for direct solving.",
        "verify": "Drag the wrist to a reachable point.",
        "fix": "Use FK for an intentionally offset joint.",
        "screen": "bones"
      },
      {
        "title": "Check reach and bend",
        "layer": "Same tip",
        "tool": "Pose Bones",
        "action": "Drag toward and beyond the limb’s reachable range; compare Reverse IK bend.",
        "values": "Keep angle limits realistic.",
        "expected": "The solver approaches a valid constrained pose.",
        "verify": "Inspect actual endpoint error and silhouette.",
        "fix": "A target outside reach or blocked by limits cannot be matched exactly.",
        "screen": "rig-test"
      }
    ],
    "sections": [
      {
        "title": "Direct solver boundaries",
        "paragraphs": [
          "Without limits, the analytic connected two-bone solution is exact for reachable targets. Beyond reach it clamps distance. With angle limits, iterative correction reduces endpoint error without violating bounds. This is not an arbitrary-chain manipulation gesture."
        ]
      },
      {
        "title": "Persistent targets and resets",
        "paragraphs": [
          "Persistent targets can solve after angle keys, and tip dragging can move a target goal when one owns that tip. Reset skeleton pose writes zero angles, but targets and other enabled drivers can still produce a non-rest final pose. Inspect the enabled control stack before assuming a key failed."
        ]
      },
      {
        "title": "Unsupported assumptions",
        "paragraphs": [
          "There is no registered Bone Strength tool or Moho Pin Bone workflow. Flexible influence uses allowed sets and point weights. Dedicated vector/raster pins are deformation controls, not constraints on an ordinary pin-bone object."
        ]
      }
    ],
    "pitfalls": [
      {
        "problem": "IK reports an offset child",
        "solution": "Snap its rest head to the parent tip or use FK."
      },
      {
        "problem": "The wrist cannot reach the target",
        "solution": "Check limb length, angle limits and target distance."
      },
      {
        "problem": "The knee flips to an unwanted side",
        "solution": "Choose the alternate bend and inspect rest orientation."
      },
      {
        "problem": "A reset does not look neutral",
        "solution": "Disable or adjust later target/action/procedural drivers for the comparison."
      }
    ],
    "demo": "ik",
    "limits": [],
    "related": [
      "tool-pose-bones",
      "tool-add-bone",
      "bone-hierarchy",
      "tool-test-bones",
      "smart-bone-correctives"
    ],
    "sourceFiles": [
      "crates/scene-core/src/skeleton.rs",
      "apps/editor/src/ui/rig_ui.rs",
      "apps/editor/src/ui/controls_ui.rs",
      "apps/editor/src/ui.rs"
    ],
    "id": "constraints-fk-ik",
    "title": "Angle limits, FK and IK",
    "summary": "Use rotation bounds, direct tip solving and persistent target controls with clear expectations.",
    "exampleProject": "complete-leg"
  },
  {
    "kind": "reference",
    "chapter": "getting-started",
    "difficulty": "Beginner",
    "minutes": 5,
    "location": "Tool palette, context bar, Style / Properties, Window",
    "mode": "Setup and Animate",
    "shortcuts": [],
    "supports": [
      "All 24 registered tools"
    ],
    "requires": [],
    "intro": [
      "The context bar follows the active tool; Style / Properties follows both tool and selection. Hover a tool to read its current shortcut, gesture and disabled reason. Every tool has a dedicated academy page with defaults and activation requirements.",
      "Small controls are context-sensitive. A checkbox in a candidate list may stage a later operation rather than edit the document immediately; a draft can capture settings and disable them until Finish or Cancel."
    ],
    "options": [],
    "interactions": [],
    "steps": [
      {
        "title": "Diagnose a disabled tool",
        "layer": "A selected shape",
        "tool": "Edit Points",
        "action": "Hover Edit Points when Animate is active.",
        "values": "Read the disabled reason.",
        "expected": "The tooltip says topology editing requires Setup.",
        "verify": "Click Setup intentionally and retry T.",
        "fix": "If still disabled, select an eligible visible unlocked vector.",
        "screen": "workspace"
      },
      {
        "title": "Verify a staged operation",
        "layer": "Weighted Path",
        "tool": "Point Weights",
        "action": "Change a candidate allowed-bone check without clicking Apply.",
        "values": "Compare the binding summary before/after.",
        "expected": "Existing weights remain intact.",
        "verify": "Apply only after reviewing the candidate list.",
        "fix": "Keep current cancels a replacement proposal.",
        "screen": "binding"
      }
    ],
    "sections": [
      {
        "title": "Control locations",
        "paragraphs": [
          "The drawing bar above the canvas holds Fill and Stroke swatches and width for vector paths. Pressure Ink, Raster Paint and Raster Eraser show size and Pressure. Brush color appears for painting tools. Press [ or ] to change size while drawing is idle.",
          "Properties follows the active tool or selection. Path options, saved styles, brush presets and advanced brush behavior are grouped there. Select a shape to see its appearance or choose a transform tool to see position, rotation and scale. Transform options contains axes, pivot and snapping.",
          "Layer Settings contains visibility, locking, parenting and optional animation or compositing sections. The Actions panel groups reusable actions and placed clips in separate views."
        ]
      },
      {
        "title": "Defaults are starting values",
        "paragraphs": [
          "Values in tool pages describe an initial controller state or a newly created object. Settings can persist during your session, selected objects can have imported values, and a saved style can override new shape paints. Always inspect the visible current value before following a numbered exercise."
        ]
      },
      {
        "title": "The live keyboard boundary",
        "paragraphs": [
          "Select with V or Q. Press B for the brush, I for Pressure Ink, E for Raster Eraser, A for Pen Path, F for Freehand, S for Rectangle, O for Ellipse, T for Edit Points, and Y for Text. M, R and X move, rotate and scale a selected layer.",
          "Press F1 for Keyboard Shortcuts, or Command+/ for Find a Command. Typing fields and focused editors keep their own keys."
        ]
      }
    ],
    "pitfalls": [
      {
        "problem": "A tutorial default differs from your visible value",
        "solution": "Object/session values take precedence; enter the exercise value explicitly."
      },
      {
        "problem": "An option seems absent",
        "solution": "Choose the relevant tool and selection, then inspect its advanced disclosure or named window."
      }
    ],
    "demo": "points",
    "limits": [],
    "related": [
      "workspace",
      "tool-edit-points",
      "tool-weights",
      "fill-stroke-styles"
    ],
    "sourceFiles": [
      "apps/editor/src/ui/desktop.rs",
      "apps/editor/src/ui/tools.rs",
      "apps/editor/src/ui/commands.rs",
      "apps/editor/src/ui/panels.rs"
    ],
    "id": "tool-options",
    "title": "Read tool options and disabled reasons",
    "summary": "Find compact controls, detailed forms, defaults and the active authoring context."
  }
];
