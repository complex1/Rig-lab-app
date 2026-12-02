# Character workflow · C1

> Navigation in 0.31.0: earlier workspace/page names in this guide map to tools and named windows in the Window menu. See the [persistent workspace guide](persistent-workspace.md). Earlier captures show the interface at their recorded milestone.

Rig Lab 0.26.0 adds **Rig → Characters**, an isolated action workspace and an **Actions** timeline mode. Open [Character Studio](../../output/c1-character-studio.riglab) to try two independent characters, two bone sets per character and a repeating wave. The shot is 72 frames at 24 fps; the alternate set changes at frame 36.

## Create a reusable character

1. In Setup, organize the character's artwork beneath one group. Keep its bones separate from other characters and bind the shapes or raster mesh to them.
2. Select that group in Layers, choose **Rig → Characters**, expand **Create a character from artwork**, enter a name and choose **Create from selected group**.
3. The application adds a character container around the artwork. Its initial **Main** bone set owns the complete root bone trees used by that artwork, including unbound descendants and control bones.
4. Move, rotate or scale the character container with ordinary layer transforms. The artwork, skin matrices, bones, pins and IK handles follow the same placement.

A bone cannot drive artwork in another character or bone set. Registration rejects shared external bindings instead of detaching them. Resolve shared skeletons before registering. Registration, copy, rename, import and deletion use Undo/Redo. The character container's direct children are its bone-set branches; put other layers inside a branch.

**Duplicate rig** makes independent artwork, geometry, bones, controllers, actions and placed clips. The initial duplicate is offset horizontally. Move its container afterward. The Layers panel's Duplicate and Delete commands also understand complete character containers. Ordinary shape duplication inside a set can still use its existing bones.

![Character library and independent bone sets](../../output/c1-library.png)

## Alternate independent skeletons

Choose **Copy set** beside a set. The new branch has fresh bone and control identities, its own rest skeleton, bindings and action tracks. Select it in Setup, then use Skeleton, Binding and drawing tools to change its design. Adding a child bone extends that set's ownership automatically. Removing the last bone tree requires removing the set or character instead.

Click a set in **Setup** to change the default. Click it in **Animate** to write a Step switch key at the playhead; Auto-key rules still apply. The chosen branch supplies the visible artwork and bone handles. Switch keys do not blend two skeletons. Hidden sets retain their animation and can become visible later.

**Remove** deletes a set and its owned skeleton, controls and action dependencies. At least one set must remain. Undo restores the whole definition. To move bound vector artwork between sets, unbind it, move it, then bind it to the target set.

The older Deform → pose/binding variants retain shared bones. Use Characters for independent skeletons.

## Rig files and import

**Export rig…** writes a standalone `.riglab` document containing the selected character. It carries artwork, independent bones, controls, actions, placed clips, relevant shot keys, styles, cached editable text, tiled paint, images, texture meshes and owned media/reference dependencies. The file opens as an ordinary project and can be imported repeatedly.

Static ancestor placement is retained. Unrelated shot artwork, camera/depth settings and unrelated audio are omitted. External masks, follower paths, mixed character/external actions or animated/compositing ancestors must be made local before export. Errors describe the blocked dependency. Packages and destination shots must use the same frame rate; import does not silently stretch timing.

**Import rig file…** inserts the rig into the current project using fresh identities for artwork, geometry points, bones, controls, tracks, keys and media. The current project identity and existing characters stay intact. The import summary identifies the source. Review the resulting character in Setup and move its container to place it. Exporting or opening a rig never modifies the original source file.

## Edit reusable actions

1. Choose **Animate → Actions**. Choose a character/set and **New empty action**, or use **Edit** on an existing captured action.
2. The timeline changes to **ACTION** with local frames `0…duration−1`. Shot tracks and placed clips are removed from this transient workspace. A scoped action selects its own bone set for preview.
3. Pose bones on the canvas or with sliders, insert pose/property keys, then use **Keyframes** or **Curves**. Auto-key starts enabled for the draft and remains visible. Auto-key OFF still requires an existing key. Undo/Redo affects the draft.
4. Set the duration in the action inspector. Keys must remain inside its range. The shot's frame rate and canvas settings stay unchanged.
5. **Apply action** updates the reusable action in one shot-history entry. Every placed clip now uses the updated tracks and duration. **Cancel draft** restores the original shot and consumes no authored identities.

Scoped actions accept animation channels from their bone set. Rest artwork, bindings and skeleton structure are edited after Apply/Cancel. Legacy captured actions can also be edited; they keep their original scope. Capture-from-shot remains available and leaves source shot keys intact.

Drafts stay with their project tabs; switching away suspends the workspace and switching back restores it. Saving, rig-file export or closing requires Apply/Cancel. Recovery checkpoints store the authored shot, not the transient draft. Apply before saving to retain draft work across a restart. Apply/Cancel controls are also available above the timeline when another inspector is open.

![Local action workspace with Apply and Cancel](../../output/c1-draft.png)

## Arrange action clips

Choose **Actions** in the timeline. Each action has a row and its placed clips appear as time bars. **Place here** in the inspector adds a clip at the current frame.

- Click a clip to select it. Drag its body to move the entire range. Drag either edge to trim. Release commits once; Escape cancels. Seeking or changing workspace cancels an unfinished drag.
- The inspector exposes Start, End (exclusive), Repeats and Enabled. Advanced mixing contains weight, Replace/Additive and priority.
- Moving or trimming retains the action source and repeat count. The local action is fitted to the new range; trimming changes playback speed rather than a source-in trim.
- Overlapping clips retain the existing deterministic weight/blend/priority rules. Additive actions use the stored local-frame-zero reference. The action workspace's Curves mode edits reusable motion; the shot's Curves mode edits shot channels, including clip weight keys.

![Action clip rows with character and bone-set labels](../../output/c1-actions.png)

## Review bone-motion retargeting

Open **Rig → Characters → Retarget**. Select a source action and a different target set. **Match unique bone names** suggests case/punctuation-insensitive matches; use each mapping menu to resolve missing or ambiguous names. Every animated source bone needs one unique target bone, and mapped parent/child relationships must agree.

The review reports the mapped bones, excluded non-bone tracks and keys outside target angle limits. Confirm **Bone motion only** if the source has other channel types. Confirm **Clamp keys to target angle limits** if needed. Choose **Preview retarget**, scrub its local-frame slider and inspect the thumbnail. **Apply as new action** commits once, preserving the source action. Use **Edit mapping** to revise the inputs. Editing the project after preview requires another preview.

Retargeting copies local rotation offsets and preserves interpolation and rotation-path settings. The target's rest skeleton and proportions supply the shape. This initial workflow does not transfer point/mesh/IK/layer channels, solve foot contact, infer humanoid roles or compensate joint orientations automatically. Check the target pose visually and adjust its local action keys after applying.

![Reviewed retarget preview](../../output/c1-retarget.png)

[Architecture](../architecture/character-workflow.md) · [Verification](../research/c1-results.md)
