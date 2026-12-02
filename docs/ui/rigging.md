# UX3 guided rigging

> Navigation in 0.31.0: earlier workspace/page names in this guide map to tools and named windows in the Window menu. See the [persistent workspace guide](persistent-workspace.md). Earlier captures show the interface at their recorded milestone.

Rig uses **Skeleton → Binding → Test pose** as a connected workflow. Controls and Deform retain the advanced tools. Navigation is UI state; authored bones, bindings and animation continue to use the existing commands, undo history and schema-12 project format.

## Build the skeleton

Choose Rig → Skeleton. Draw a root from head to tip, keep it selected, then draw a child from its tip. Alt starts a separate root. Name bones in the inspector and inspect their rest lengths, parent relationships and angle limits. **Next: Bind artwork** opens the focused Binding inspector and the Layers hierarchy without creating keys.

## Bind one shape

Select a vector shape in Layers. The Binding inspector shows its name, current binding, selected bone and next action before advanced controls. Groups explain how to select their child artwork; images explain the vector-only skeletal-binding boundary. Locked ancestors disable edits and hidden artwork receives a visibility reminder.

**Bind rigid to selected bone** attaches a cutout part to one bone. It replaces an existing binding as one undoable edit. **Automatic weights** uses only the checked bones. Selected only, Selected branch, All, Clear and name filtering make that set explicit. New unbound artwork starts with the selected bone, rather than silently including every skeleton bone.

Changing a candidate allowed set does not change existing weights. Replacing an existing binding requires the inline **Replace weights** action; **Keep current** cancels that proposal. Applying weights is one undo entry. Draft bone choices are scoped to the selected shape and refreshed after binding changes or undo.

For a weighted shape, choose the bone whose influence you want to inspect. The inspector reports the influenced point count and weight range. Canvas points show 0–100% influence with a labeled coral-to-teal legend; the selected point is amber. Bones outside the shape's current binding are muted. Shape selection and bone selection remain independent.

Use **Inspect point weights / W**, click an anchor or handle, and adjust its percentage sliders. Weights normalize through the existing command. Include adjacent handles retains the established neighboring-handle behavior. Assigning 100% is enabled only for a bone in the applied allowed set. Binding and point-weight edits require Setup.

## Test without authoring animation

**Next: Test the bend** opens Test pose. Drag a bone tip, choose an angle, or use the −30° / Rest / +30° controls. Angle limits apply. Reset all test angles clears the preview. Escape cancels an active test drag; outside a drag it clears the test pose.

The preview uses rest artwork, the selected frame's drawing exposure, direct skeletal binding and temporary FK angles. It excludes shot keys, actions, correctives, IK targets, camera and procedural controls so the direct binding can be inspected on its own. Both the canvas and inspector identify it as temporary. These angles never enter project data, undo history, saves, recovery or exports. Exports continue to use the authored document and its ordinary editing-mode policy.

**Adjust binding** returns to Setup weight inspection. **Continue to Animate** opens ordinary animation controls. Leaving Test pose or switching projects discards the temporary angles. Authored edits are blocked while the test page is active; choosing an editing tool navigates to its normal workflow. Undo leaves the test view before applying document history.

## Keyed pose reset

In Animate, **Reset skeleton pose** now sends an explicit zero-angle value for every bone instead of an empty pose. It respects Auto-key and existing keys at the current frame. Missing keys with Auto-key off reject the entire reset. Undo restores the preceding values. IK targets, actions and other drivers can still alter the final solved pose; the status message states that boundary.

## Acceptance workflow

1. Open the original character artwork, choose Rig, and create a root and child.
2. Bind a rigid piece, undo/redo, then bind a flexible shape using only its limb branch.
3. Inspect weight colors and point percentages. Verify that unrelated bones cannot receive a point assignment without rebinding.
4. Preview bends in both directions, cancel a drag, return to Binding and correct a joint.
5. Save and reopen while a test bend is visible; verify that no temporary angle or key was saved.
6. Continue to Animate, key a pose, reset it, and undo. With Auto-key off at a frame without keys, verify an atomic rejection.
7. Review compact layouts, locked/hidden selections, empty skeletons, groups/images, project switching and ordinary export behavior.

Native audit flags support reproducible checks and captures:

```sh
./scripts/editor run --release --locked -- --project /tmp/rig-practice.riglab --rig-step binding --select-layer arm-front-lower
./scripts/editor run --release --locked -- --project /tmp/rig-practice.riglab --rig-step test --test-angle 30
./scripts/editor run --release --locked -- --audit-rigging --smoke-test /tmp/rig-audit.png --recovery-dir /tmp/rig-audit-recovery
```

Use owned temporary project/recovery paths for audits. Synthetic pointer tests and native captures do not establish physical tablet, trackpad or VoiceOver acceptance.
