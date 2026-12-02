# Property forms · UX6

> In **0.34.0**, the drawing bar holds color, size and pressure. Properties shows options for the active drawing tool or the selected layer. Layer Settings contains visibility, locking, parenting and disclosed animation or compositing controls. Actions lets you switch between reusable actions and placed clips. See the [current workspace manual](../../academy-website/dist/manual/workspace.html) and [shortcut reference](../../academy-website/dist/manual/shortcuts.html).

The 0.34 interface draws on selection-specific properties and secondary disclosure in Illustrator, tool and object scopes in Animate, and direct brush shortcuts in Krita. [Illustrator Properties](https://helpx.adobe.com/illustrator/desktop/get-started/learn-the-basics/properties-panel-overview.html) · [Animate authoring panels](https://helpx.adobe.com/animate/desktop/workspace-and-workflow/authoring-panels.html) · [Krita shortcut guide](https://docs.krita.org/en/user_manual/introduction_from_other_software/introduction_from_photoshop.html)

> Navigation in 0.31.0: earlier workspace/page names in this guide map to tools and named windows in the Window menu. See the [persistent workspace guide](persistent-workspace.md). Earlier captures show the interface at their recorded milestone.

Rig Lab **0.17.0** standardizes the remaining feature inspectors with shared labeled rows, explicit units, compact layouts, summaries and progressive disclosure. Project schema remains **12**.

## Reading an inspector

The order is selection/context → everyday properties → secondary settings → explicit actions. Fields pair a fixed-width label with a value that fits the remaining inspector width. Long labels have a full-name tooltip. X and Y use separate rows so both axes remain readable in compact windows.

| Display | Meaning |
| --- | --- |
| px | Document pixels in the coordinate space identified by the panel |
| px/s, px/s² | Velocity and acceleration in parent/emitter coordinates |
| scene u | Camera distance and plane depth in the same scene coordinate scale |
| ° | Angles displayed in degrees; the engine continues to store radians |
| f | Integer shot/source frames; labels distinguish the two |
| s | Seconds, used for audio trimming and video import duration |
| × | A multiplier, such as zoom, stretch, gain or repeats |
| (0–1) | A normalized ratio, not a percentage |
| /s, /s², rad/s² | Simulation rates and coefficients; angular gravity remains an angular acceleration |

Frame ranges use **Start** and **End (exclusive)**: `[0,24)` contains frames 0 through 23. Source trims identify source time/frames; timeline starts use shot frames. Numeric widgets preserve existing values when rendered, including values outside a widget's suggested edit range. Actual edits still go through existing document validation.

## Advanced settings

Secondary settings start collapsed, with a summary of their current values. Expand a section to edit them. Closing a section keeps its settings active. Disclosure state belongs to the interface and creates no authored edit or key.

| Panel | Primary properties | Secondary disclosure |
| --- | --- | --- |
| Scene → Camera | Camera enabled, pan, zoom, roll; selected plane depth | Projection distance/depth sorting; viewport controls; depth reference diagram |
| Controls → Actions | Clip enabled, range, repeats and weight | Replace/Additive blending and priority |
| Controls → IK | Target position, bend preference and maximum stretch | Solver iterations |
| Motion → Deform | Enabled/stretch/normal-width controls and canvas handles | Numeric curve knots and quad corners |
| Motion → Path | Progress and tangent/loop options | Offset and orientation angle |
| Motion → Spring | Stiffness and damping | Parent inertia and angular gravity |
| Motion → Physics | Initial velocity and gravity | Wind, drag, bounce and floor collision |
| Motion → Boil | Amplitude, hold interval and animated amount | Repeatable random seed |
| Motion → Particles | Origin, velocity, birth interval/rate, lifetime, radius and color | Spread, forces, cone angle, drag and random seed |
| Audio → Audio clips | Name, timeline start, gain and mute | Source trim in seconds |
| Audio → Lip sync | Explicit cue choices and duration | Automatic RMS cue sampling |
| Scene → Tracking | Import duration, timeline timing, seed/review coordinates and analysis/bake ranges | Decode size, source trim, search radii and target offset |
| Deliver → Output/Queue | Profile, image format, range, resolution and output actions | Color details and render backend |

Motion shows creation controls directly when no control exists. With existing controls, **Add control** becomes a disclosure, leaving the current control's properties easier to find. Advanced controls and their delete/bake actions retain the existing feature behavior.

## Editing and keying

Setup edits defaults and structure. Animate edits supported channels at the current frame. Auto-key continues to govern creation of missing keys. Explicit Key buttons explain when Animate is required; disabling them in Setup does not remove their action in Animate.

Shared rows return the original widget responses, retaining the callers' drag/focus transaction handling. Camera rows use the existing scene/default and ordinary channel-key commands. Existing lock checks, invalid-value rejection, undo, recovery and export remain authoritative. Changing panels or disclosure state is not a document command.

Angles convert back to radians only after a field changes, preserving precision during inspection and unrelated edits. Fields have per-document/selection UI scopes to keep editor state separate when switching targets or projects. Property labels are associated with their fields for accessibility; full VoiceOver/IME and physical-input acceptance remain open.

## Review

Use Help → **UI components & icons** for the live shared row/slider/disclosure examples. Open [Property Studio](../../output/ux6-properties.riglab) to inspect actual camera, motion, control, audio and reference properties. It contains original vector studies, a synthesized timing tone, a small checkerboard video reference and accepted sample data for local review.

Use a new owned path when running the native audit:

```sh
./target/release/rig-lab-editor --audit-forms --smoke-test /tmp/ux6-native.png --recovery-dir /tmp/ux6-recovery
./target/release/rig-lab-editor --project output/ux6-properties.riglab --scene --setup
./target/release/rig-lab-editor --project output/ux6-properties.riglab --scene --setup --advanced-properties
```

`--advanced-properties` starts these disclosures expanded for layout review; they remain interactive. The audit emits `ux6-native.tabs.forms.json` and a separate `ux6-native.forms.riglab` practice project. It refuses to overwrite an existing practice file. [Verification results and captures](../research/ux6-results.md) record the tested scope.
