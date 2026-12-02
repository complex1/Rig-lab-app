export default [
  {
    id: 'workspace-fundamentals', number: 1, title: 'Workspace Fundamentals',
    summary: 'Learn the persistent desktop, document safety, canvas navigation and the difference between Setup and an animation frame.',
    lessons: ['welcome', 'install-launch', 'workspace', 'project-files', 'project-settings', 'setup-and-frame-zero', 'canvas-navigation', 'first-animation'],
    quiz: [
      {question: 'What does Setup edit?', options: ['The rest artwork and skeleton', 'Only the currently displayed animation key', 'Only exported images'], correct: 0, explanation: 'Setup defines rest artwork and skeleton data. Animate edits current-frame poses and keyed properties.'},
      {question: 'Which action restores a hidden panel?', options: ['Delete the active layer', 'Open it from the Window menu', 'Create a new project'], correct: 1, explanation: 'Panel visibility and layout are workspace state. The Window menu reopens a panel; Restore Default Layout restores the standard arrangement.'},
      {question: 'A shot with In 0 and Out 24 exports which frames?', options: ['0 through 24', '1 through 24', '0 through 23'], correct: 2, explanation: 'Out is exclusive. The range [0,24) contains 24 integer frames.'}
    ],
    challenge: {type: 'timing', title: 'Set a one-second shot', instructions: 'At 24 fps, choose the exclusive Out that produces exactly one second from In 0. This browser exercise does not change a native project.', controls: [{id: 'out', label: 'Exclusive Out', min: 1, max: 48, step: 1, value: 12, target: 24, tolerance: 0, unit: 'frames'}], success: 'The range [0,24) contains 24 frames: one second at 24 fps.'},
    practice: {title: 'Open, inspect and save a project', tutorial: 'simple-face', task: 'Open the face starter, identify its Head in Layers, switch tools without drawing accidentally, and save a separate working copy.', check: 'The reopened copy retains the existing Head and a clear project filename; no unintended animation keys were added.'}
  },
  {
    id: 'vector-drawing', number: 2, title: 'Vector Drawing',
    summary: 'Create finished vector shapes, use selected fills and outlines, and understand anchors, handles and reusable paints.',
    lessons: ['vector-basics', 'fill-stroke-styles', 'topology', 'simple-face'],
    quiz: [
      {question: 'Which current tool edits the selected path’s anchors and handles?', options: ['Edit Points (T)', 'Select Shape (Q)', 'Pan Camera'], correct: 0, explanation: 'Edit Points manipulates vector geometry in Setup. Select Shape chooses finished artwork; camera pan changes framing.'},
      {question: 'What should happen before leaving an unfinished pen draft?', options: ['Assume it was saved automatically', 'Finish it or cancel it deliberately', 'Add a pose key'], correct: 1, explanation: 'A pending drawing preview is separate from committed artwork. Finish or Cancel protects the intended drawing destination.'},
      {question: 'A linked vector style is useful when…', options: ['Every shape needs independent random paints', 'You need a new skeleton', 'Several shapes should share consistent paints'], correct: 2, explanation: 'Updating a shared style changes its linked shapes. Detach a shape when it needs an independent exception.'}
    ],
    challenge: {type: 'shape', title: 'Build a circle from equal dimensions', instructions: 'Set equal width and height for the target circle. The controls illustrate aspect ratio, not the native drawing engine.', controls: [{id: 'width', label: 'Width', min: 40, max: 180, step: 10, value: 160, target: 120, tolerance: 0, unit: 'px'}, {id: 'height', label: 'Height', min: 40, max: 180, step: 10, value: 80, target: 120, tolerance: 0, unit: 'px'}], success: 'Equal 120 px dimensions define the target circle’s square bounds.'},
    practice: {title: 'Finish an editable face', tutorial: 'simple-face', task: 'Continue the supplied Head by adding two separate eyes and a mouth. Use Edit Points on the mouth and name the paths.', check: 'The finished face contains individually selectable vector parts and saves as an editable .riglab project.'}
  },
  {
    id: 'character-construction', number: 3, title: 'Character Construction',
    summary: 'Organize complete character artwork, control overlap, and keep body parts ready for articulation.',
    lessons: ['layer-types', 'layer-management', 'masking-blending', 'layer-transforms', 'cartoon-character'],
    quiz: [
      {question: 'Why keep a forearm separate from the torso?', options: ['To make all artwork share one contour', 'So it can be selected, bound and moved independently', 'To prevent saving the character'], correct: 1, explanation: 'Separate moving parts give clear selection and binding targets. Groups organize them without merging their geometry.'},
      {question: 'What usually fixes a gap exposed by a bent cutout elbow?', options: ['Better source overlap at the joint', 'More unrelated animation keys', 'A louder audio clip'], correct: 0, explanation: 'A rig cannot invent missing artwork. Inspect and repair source coverage in Setup.'},
      {question: 'Which artwork belongs inside a mouth-only switch?', options: ['The whole background', 'The camera', 'Complete alternate mouth drawings as direct children'], correct: 2, explanation: 'The switch chooses one direct child. Eyes and shared head artwork can remain outside the mouth-only control.'}
    ],
    challenge: {type: 'layers', title: 'Choose a useful joint overlap', instructions: 'Give the example cutout joint a modest overlap. Too little reveals a gap; this exercise uses 20 px as its practice target.', controls: [{id: 'overlap', label: 'Joint overlap', min: 0, max: 40, step: 5, value: 0, target: 20, tolerance: 0, unit: 'px'}], success: 'The practice overlap gives the adjoining cutout pieces enough coverage to test a bend.'},
    practice: {title: 'Finish the Nova artwork', tutorial: 'cartoon-character', task: 'Continue the starter’s existing head and torso. Add named arm, leg and shoe parts; inspect overlap and painter order.', check: 'Every moving piece can be selected independently and all character artwork is organized under Nova.'}
  },
  {
    id: 'basic-bone-rigging', number: 4, title: 'Basic Bone Rigging',
    summary: 'Create named connected chains, choose intentional bindings and test deformation before authoring a shot.',
    lessons: ['skeletal-basics', 'bone-hierarchy', 'binding', 'point-binding', 'constraints-fk-ik', 'arm-rig', 'leg-rig', 'full-body-skeleton'],
    quiz: [
      {question: 'What must be true for the simple two-bone IK chain?', options: ['The child is connected to its parent’s tip', 'Every scene bone influences every shape', 'The artwork is flattened to a PNG'], correct: 0, explanation: 'The immediate two-bone solver requires the connected parent/child geometry. Hierarchy indentation alone does not prove that connection.'},
      {question: 'What is Test Bones for?', options: ['Creating final shot keys', 'Temporarily inspecting direct binding without authoring animation', 'Replacing the project skeleton with a picture'], correct: 1, explanation: 'Test Bones uses temporary angles that clear when leaving the tool and stay out of saves, recovery and exports.'},
      {question: 'For a separate cutout forearm, a sensible first binding is…', options: ['Every bone in the scene', 'No binding, regardless of the test', 'Rigid to its intended forearm bone'], correct: 2, explanation: 'A rigid cutout follows one intended bone. Continuous geometry crossing a joint can instead need blended weights.'}
    ],
    challenge: {type: 'bones', title: 'Set a modest test bend', instructions: 'Choose the 30° bend used for an initial isolated test. This browser control illustrates a relative pose angle.', controls: [{id: 'angle', label: 'Test bend', min: -60, max: 60, step: 5, value: 0, target: 30, tolerance: 0, unit: '°'}], success: 'A modest 30° test is enough to reveal many binding and overlap mistakes before extreme posing.'},
    practice: {title: 'Build and verify one connected arm', tutorial: 'arm-rig', task: 'Create Front upper arm and Front forearm, bind the sleeve/forearm/hand deliberately and inspect both bend directions with Test Bones.', check: 'The elbow is connected, the intended pieces follow, and leaving the temporary test creates no keys.'}
  },
  {
    id: 'advanced-character-rigging', number: 5, title: 'Advanced Character Rigging',
    summary: 'Add explicit facial controls, cages and independent character ownership, then package a reusable rig.',
    lessons: ['switches', 'smart-bone-correctives', 'vector-mesh-pins', 'character-library', 'alternate-skeletons', 'retargeting', 'mouth-switches', 'facial-expressions', 'head-turn', 'facial-correctives', 'limb-mesh', 'reusable-rig'],
    quiz: [
      {question: 'Where should you sculpt a bone-driven corrective?', options: ['Near its full driver angle where influence is meaningful', 'Only while its influence is zero', 'In an unrelated raster layer'], correct: 0, explanation: 'The controller stores local deltas weighted by the driver angle. Posed sculpting near Full makes its effect explicit and inspectable.'},
      {question: 'Does a valid cage endpoint prove every intermediate frame is valid?', options: ['Yes, without review', 'No; interpolation and other influences can create folds between keys', 'Only if the cage overlay is hidden'], correct: 1, explanation: 'Review the entire sampled deformation. Bone, pin and vertex motion can combine into an invalid intermediate pose.'},
      {question: 'Which operation is meant to make an independent complete actor?', options: ['A linked shape duplicate', 'Changing only the group name', 'Characters → Duplicate rig'], correct: 2, explanation: 'Complete rig duplication remaps the character’s artwork, bones, controls and reusable motion rather than sharing one accidental skeleton.'}
    ],
    challenge: {type: 'weights', title: 'Balance a two-bone influence', instructions: 'Set the practice vertex to an equal normalized blend of its two allowed bones. These controls are a learning illustration, not a rebind command.', controls: [{id: 'upper', label: 'Upper-arm influence', min: 0, max: 100, step: 5, value: 100, target: 50, tolerance: 0, unit: '%'}, {id: 'lower', label: 'Forearm influence', min: 0, max: 100, step: 5, value: 0, target: 50, tolerance: 0, unit: '%'}], success: 'The target blend is 50% + 50% = 100%; the appropriate actual weights still depend on the source geometry.'},
    practice: {title: 'Package and reuse a character', tutorial: 'reusable-rig', task: 'Register a self-contained Nova rig, apply a scoped action and export/import the complete rig into a compatible shot.', check: 'The imported actor has independent bones and its scoped motion does not drive another character.'}
  },
  {
    id: 'animation-fundamentals', number: 6, title: 'Animation Fundamentals',
    summary: 'Control spacing, interpolation, loops and reusable motion with deliberate frame ranges.',
    lessons: ['timeline', 'key-selection-retiming', 'curves', 'interpolation', 'actions', 'action-editor', 'action-clips', 'bouncing-ball', 'pendulum', 'blinking-eyes', 'waving-hand', 'walk-cycle', 'run-cycle'],
    quiz: [
      {question: 'For a 24-image loop, what is the role of a closing pose at 24?', options: ['It must be exported twice', 'It can close interpolation while final Out stays 24', 'It replaces frame zero automatically'], correct: 1, explanation: 'Author with a range that reaches 24, then trim the final export to [0,24). The endpoint can remain as an unexported key.'},
      {question: 'Why can Smooth on every short walk segment feel wrong?', options: ['It can create a pause at every endpoint', 'It removes the skeleton', 'It prevents saving'], correct: 0, explanation: 'Eased endpoints are not a universal timing solution. Compare spacing and outgoing interpolation according to the motion’s purpose.'},
      {question: 'What must happen before an action draft is retained in the shot?', options: ['Hide the panel', 'Only change the current frame', 'Apply action, or deliberately Cancel it'], correct: 2, explanation: 'The local action workspace is a transient draft. Apply commits the reusable motion; Cancel restores the authored shot.'}
    ],
    challenge: {type: 'loop', title: 'Separate a closing key from output', instructions: 'A closing key is stored at frame 24. Choose the final exclusive Out for one 24-frame loop, after using Out 25 while authoring if needed.', controls: [{id: 'out', label: 'Final exclusive Out', min: 20, max: 30, step: 1, value: 25, target: 24, tolerance: 0, unit: 'frames'}], success: 'Frames 0–23 are delivered; the retained closing key at 24 is not an extra rendered hold.'},
    practice: {title: 'Refine an in-place walk', tutorial: 'walk-cycle', task: 'Inspect contact/passing poses, correct support-foot drift frame by frame and verify the final [0,24) seam.', check: 'Frame 24 matches frame 0, the exported count is 24 and the foot contact is reviewed rather than assumed.'}
  },
  {
    id: 'character-acting', number: 7, title: 'Character Acting',
    summary: 'Coordinate intention, expression, dialogue and listening instead of merely adding motion.',
    lessons: ['facial-expressions', 'waving-hand', 'talking-character', 'acting', 'conversation'],
    quiz: [
      {question: 'The supplied synthetic timing tone demonstrates…', options: ['A finished spoken performance', 'A native audio/hand-authored cue timing workflow', 'Verified phonetic recognition of words'], correct: 1, explanation: 'The practice tone is not speech and its manual cues are not recognizer output. Replace it with your own permitted voice recording for real dialogue.'},
      {question: 'What is a useful first check for an acting beat?', options: ['Whether the intention reads from the main poses', 'How many keys were added', 'Whether every limb moves constantly'], correct: 0, explanation: 'A clear intention and silhouette matter before secondary motion and polish.'},
      {question: 'Why animate the listener in a conversation?', options: ['To make both actors compete at every word', 'To avoid saving audio', 'To show attention and motivate the exchange'], correct: 2, explanation: 'A restrained eyeline or reaction gives the speaking performance context without stealing focus.'}
    ],
    challenge: {type: 'mouth', title: 'Place the response after the thought', instructions: 'The practice beat notices something at frame 12. Place the main response at frame 18 to leave a readable six-frame thought interval.', controls: [{id: 'response', label: 'Response frame', min: 8, max: 30, step: 1, value: 12, target: 18, tolerance: 0, unit: 'frames'}], success: 'The thought has a short readable interval before the larger gesture. Actual performance timing remains an artistic decision.'},
    practice: {title: 'Create a clear acting beat', tutorial: 'acting', task: 'Block anticipation, thought change, gesture and settle, then judge the full shot at normal playback speed.', check: 'The intention reads without tool overlays, and secondary motion supports rather than distracts from it.'}
  },
  {
    id: 'complete-scene-production', number: 8, title: 'Complete Scene Production',
    summary: 'Combine independent characters, camera/depth staging and a checked final delivery.',
    lessons: ['camera', 'multiplane', 'conversation', 'camera-scene'],
    quiz: [
      {question: 'When Animate exports a camera-enabled shot from World edit view…', options: ['The authored project camera still controls output', 'The editing view permanently replaces the camera', 'All camera keys are deleted'], correct: 0, explanation: 'World is an editing space. Animate delivery uses the authored camera even when you are editing in World.'},
      {question: 'What can whole-plane X/Y rotation do?', options: ['Generate unseen facial drawings', 'Tilt the existing artwork plane in 3D', 'Create nested 3D bone skinning automatically'], correct: 1, explanation: 'Plane tilt changes the view of existing artwork. A drawn profile, reconstructed anatomy and full 3D skeletal modeling are different capabilities.'},
      {question: 'Which delivery check is essential after rendering?', options: ['Only checking that a button was clicked', 'Deleting the editable master', 'Opening the actual output and checking range, composition and sound'], correct: 2, explanation: 'A completed job is not an artistic approval. Review the delivered file and retain the editable master.'}
    ],
    challenge: {type: 'camera', title: 'Choose a depth order', instructions: 'Use the practice targets to put the backdrop farther away and the foreground nearer than the zero-depth character plane. Positive depth is farther away.', controls: [{id: 'back', label: 'Backdrop depth', min: -200, max: 600, step: 50, value: 0, target: 400, tolerance: 0, unit: 'scene units'}, {id: 'front', label: 'Foreground depth', min: -200, max: 600, step: 50, value: 0, target: -100, tolerance: 0, unit: 'scene units'}], success: 'Backdrop +400, character 0 and foreground −100 establish the intended depth order; review camera near/far bounds in the native scene.'},
    practice: {title: 'Deliver a camera scene', tutorial: 'camera-scene', task: 'Review root planes, pan/depth and optional tilt, then save and inspect an actual rendered output with the authored camera.', check: 'The output matches the intended composition, contains the correct frame count and sound when required, and excludes editor guides.'}
  }
];
