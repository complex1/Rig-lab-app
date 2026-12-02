# Moho feature research

Use Moho Pro as the long term capability reference and deliver the implementation in stages. The project is free to use with private source, starting on macOS. Release assignments below are our proposed scope, not statements about Moho editions.

## Reference version

Research date: **27 November 2026**. The vendor lists **Moho 14.5.1**, as of **16 November 2026**, on its download information page. The major recent feature release is **14.5 Showtime**, announced on **12 October 2026**. [Download information](https://moho.lostmarble.com/pages/buy), [Showtime announcement](https://moho.lostmarble.com/blogs/news/moho-14-5-showtime-design-rig-and-animate-characters-live-all-the-power-of-moho-now-live).

The baseline includes the Moho 14 feature families and the additions described for 14.5. A patch installer version does not imply that every feature page describes every patch behavior.

## Verified capability families

Moho combines bone rigging, vector editing, deformation, keyframe animation, compositing, and export. Its public feature descriptions include FK and IK, targets, pin bones, constraints, squash and stretch, Smart Bones, layered SVG import, gradients, masks, distortion meshes, Curvers, drawing tools, frame by frame animation, and GPU preview. [Moho features](https://moho.lostmarble.com/pages/features).

The Pro description also covers alternate bone sets, dynamics, particles, wind, animation curves and cycles, 3D scene placement and camera, PSD integration, lip sync, and Lua scripting. [Moho Pro](https://moho.lostmarble.com/products/moho-pro-14).

Debut is a paid edition rather than a free feature baseline. Its product page specifies two Smart Bones per project, ten imported PSD layers, and one distortion mesh per project. Our free application will not adopt those edition limits. [Moho Debut](https://moho.lostmarble.com/products/moho-debut-14).

Showtime adds live webcam, gamepad, and microphone control; recording live performance into the timeline; a virtual webcam; drawing and fill improvements; magnetic onion skins and Shift & Trace; tracking improvements; export updates; and layer workflow improvements. [Showtime announcement](https://moho.lostmarble.com/blogs/news/moho-14-5-showtime-design-rig-and-animate-characters-live-all-the-power-of-moho-now-live).

## Feature inventory and proposed delivery

Source labels in the table link to the capability descriptions above. Each last column describes our proposed implementation outcome. M0–M9 refer to the [roadmap](../plan/roadmap.md).

| ID | Capability | Reference | Planned stage | Our completion check |
| --- | --- | --- | --- | --- |
| F01 | Layered SVG import | [Features](https://moho.lostmarble.com/pages/features) | M0–M1 | Keep editable paths, names, hierarchy, and draw order |
| F02 | Gradients and masks | [Features](https://moho.lostmarble.com/pages/features) | M1 basic clips and gradients; M5 masks | Import report identifies every unsupported construct |
| F03 | Vector drawing and point editing | [Features](https://moho.lostmarble.com/pages/features) | M1 basic edits; M5 drawing | Edit curves with stable point identities |
| F04 | Freehand, brush, eraser, fill | [Features](https://moho.lostmarble.com/pages/features) | M5 | Produce editable artwork using tablet or mouse |
| F05 | Bone hierarchy and FK | [Features](https://moho.lostmarble.com/pages/features) | M2 | Parent, reparent, and pose an original character |
| F06 | IK and targets | [Features](https://moho.lostmarble.com/pages/features) | M2 basic; M4 advanced | Drag a limb target without flipping unpredictably |
| F07 | Pin bones | [Debut](https://moho.lostmarble.com/products/moho-debut-14) | M4 | A point controller influences nearby artwork |
| F08 | Bone constraints and stretch | [Features](https://moho.lostmarble.com/pages/features) | M2 limits; M4 stretch | Explicit constraint order and tested edge cases |
| F09 | Smart Bones | [Features](https://moho.lostmarble.com/pages/features) | M4 | An angle drives a corrective shape and facial control |
| F10 | Alternate bone sets | [Pro](https://moho.lostmarble.com/products/moho-pro-14) | M7 | Switch limb artwork and its controls coherently |
| F11 | Mesh deformation | [Features](https://moho.lostmarble.com/pages/features) | M4 | Deform image and vector artwork through a cage |
| F12 | Quad perspective deformation | [Pro](https://moho.lostmarble.com/products/moho-pro-14) | M7 | Warp a textured quad with specified perspective behavior |
| F13 | Curvers | [Features](https://moho.lostmarble.com/pages/features) | M7 | Animate a curved tail with controlled compression |
| F14 | Layered PSD and live reload | [Pro](https://moho.lostmarble.com/products/moho-pro-14) | M6 | Preserve layer placement and report reload conflicts |
| F15 | Keyframe timeline | [Debut](https://moho.lostmarble.com/products/moho-debut-14) | M3 | Create, select, move, duplicate, and remove keys |
| F16 | Graph editor and interpolation | [Pro](https://moho.lostmarble.com/products/moho-pro-14) | M3 basic; M4 curves | Control timing numerically and with curve handles |
| F17 | Cycles and additive animation | [Pro](https://moho.lostmarble.com/products/moho-pro-14) | M4–M7 | Define repeat boundaries and action blending explicitly |
| F18 | Frame by frame animation | [Features](https://moho.lostmarble.com/pages/features) | M5 | Manage drawing exposures alongside rig animation |
| F19 | Magnetic onion skins and Shift & Trace | [Showtime](https://moho.lostmarble.com/blogs/news/moho-14-5-showtime-design-rig-and-animate-characters-live-all-the-power-of-moho-now-live) | M5 basic; M8 advanced | Trace neighboring drawings with independent placement |
| F20 | Shared styles and natural brushes | [Pro](https://moho.lostmarble.com/products/moho-pro-14) | M5 | Change a style across multiple drawings |
| F21 | Line boil | [Features](https://moho.lostmarble.com/pages/features) | M7 | Seeded stroke variation survives random frame access |
| F22 | Liquid Shapes | [Features](https://moho.lostmarble.com/pages/features) | M7 | Animate shape combinations without corrupting source paths |
| F23 | Dynamics and delayed constraints | [Pro](https://moho.lostmarble.com/products/moho-pro-14) | M7 | Reproduce follow through after seek and export |
| F24 | Physics, particles, wind | [Pro](https://moho.lostmarble.com/products/moho-pro-14) | M7 | Bake deterministic motion to editable animation |
| F25 | Audio import and recording | [Debut](https://moho.lostmarble.com/products/moho-debut-14) | M6 | Synchronize waveform, playback, and frame positions |
| F26 | Lip sync and mouth switching | [Pro](https://moho.lostmarble.com/products/moho-pro-14) | M4 manual; M6 automatic | Edit mouth exposures generated from audio |
| F27 | Path following | [Debut](https://moho.lostmarble.com/products/moho-debut-14) | M7 | Animate placement and orientation along a curve |
| F28 | Video and motion tracking | [Debut](https://moho.lostmarble.com/products/moho-debut-14) | M8 | Convert reviewed tracks into editable transforms |
| F29 | 3D layers and camera | [Pro](https://moho.lostmarble.com/products/moho-pro-14) | M8 | Render a multiplane shot consistently |
| F30 | Effects and blend preview | [Features](https://moho.lostmarble.com/pages/features) | M5–M8 | Preview and export use the same compositing rules |
| F31 | Game engine export | [Features](https://moho.lostmarble.com/pages/features) | M8 | Verify a published export subset in a target engine |
| F32 | Lua scripting | [Pro](https://moho.lostmarble.com/products/moho-pro-14) | M8 | Run tools through a versioned application API |
| F33 | Multiple documents and shortcuts | [Debut](https://moho.lostmarble.com/products/moho-debut-14) | M1 shortcuts; M6 tabs | Preserve independent document histories and save state |
| F34 | Content library | [Debut](https://moho.lostmarble.com/products/moho-debut-14) | M6 | Install original sample rigs with attribution metadata |
| F35 | Movie and still export | [Debut](https://moho.lostmarble.com/products/moho-debut-14) | M3 PNG; M6 video | Export the chosen range with correct timing and alpha |
| F36 | Batch export and color profiles | [Showtime](https://moho.lostmarble.com/blogs/news/moho-14-5-showtime-design-rig-and-animate-characters-live-all-the-power-of-moho-now-live) | M6 basic batch; M8 profiles | Retain job status and consistent color interpretation |
| F37 | Live face, gamepad, microphone control | [Showtime](https://moho.lostmarble.com/blogs/news/moho-14-5-showtime-design-rig-and-animate-characters-live-all-the-power-of-moho-now-live) | M8 | Map inputs to controls and record animation |
| F38 | Virtual webcam and streaming | [Showtime](https://moho.lostmarble.com/blogs/news/moho-14-5-showtime-design-rig-and-animate-characters-live-all-the-power-of-moho-now-live) | M8 | Verify output in a supported receiving application |
| F39 | Drawing and layer workflow refinements | [Showtime](https://moho.lostmarble.com/blogs/news/moho-14-5-showtime-design-rig-and-animate-characters-live-all-the-power-of-moho-now-live) | M5–M8 | Audit fill behavior, selection, and layer filtering |

Binding weights, undo, autosave, project migration, picking, and import diagnostics are engineering requirements across these features. They need their own acceptance criteria even where the vendor's overview does not explain their implementation.

## First usable release

The first release covers a deliberate subset: SVG paths and groups, solid fills and basic gradients, simple clipping, transforms, layer operations, bone creation, FK, basic IK, rigid and weighted binding, keyframes, playback, project save and reopen, undo and redo, and PNG sequence export.

Use one original layered character to validate a complete short shot. Include a two-bone arm, a leg, curved outlines, overlapping shapes, a gradient, and a clipped region. Joint quality must be inspectable at several poses; a rigid cutout demonstration alone does not validate smooth binding.

## Detailed behavior audit

The [official support page](https://lostmarble.com/support/) links the [Moho 14 manual](https://manual.lostmarble.com/) and [tutorials](https://tutorial.lostmarble.com/). Their interactive wiki contents and the vendor-linked comparison table did not expose readable text through this research interface. Consequently this inventory is a public feature-family audit, not a complete command-by-command or edition-by-edition specification.

For each feature before implementation, record a reference workflow with these fields:

| Field | Required observation |
| --- | --- |
| Reference | Exact application version and edition |
| Setup | Original sample project and starting state |
| Inputs | Tool, selection, pointer gesture, keyboard modifiers |
| Context | Setup versus animation mode, frame, active action |
| Result | Property changes, keys, visible geometry, panel feedback |
| Edge cases | Undo, reparenting, missing assets, limits, multiple selection |
| Fidelity target | Exact behavior to reproduce and any intentional difference |
| Evidence | Notes and permitted reference captures |

Prioritize binding modes, setup frame behavior, IK limits, Smart Bone composition, masking, point topology changes, and interpolation. These observations determine compatibility expectations that product marketing cannot settle.

## Additional parity work

The detailed audit must expand layer types and references, switch semantics, animated ordering, shape topology, interpolation variants, render effects, camera depth, import and export formats, scripting coverage, and keyboard behavior into individual backlog items. The final parity milestone cannot pass from this feature-family table alone.

Original implementation and original visual assets are the project basis. Keep functional parity, visual similarity, and existing project-file compatibility as separate acceptance tracks so progress in one does not imply completion of the others.
