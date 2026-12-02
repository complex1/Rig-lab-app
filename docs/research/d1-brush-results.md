# D1 vector brush results

Recorded **30 November 2026** on the current Apple Silicon Mac. Application **0.20.0**, bundle build **21**, document schema **12**, package container **2**.

## Delivered

The first drawing milestone adds an original round vector-ink brush with pressure-controlled width, minimum width, a response curve, independent start/end tapers, smoothing, RGBA color and three starter presets. Mouse input uses full pressure; explicit tapers also work with a mouse. The input-status summary appears above the presets so the fallback is visible before drawing. Secondary controls use the existing advanced disclosure and inspector scrolling.

Draw a stroke or click a dot; release creates one undoable filled vector shape. Escape and touch cancellation leave the document unchanged. A pending stroke captures settings, paint, destination and transform; failed finishing retains the draft. Drafts follow project tabs in memory. The amber live silhouette previews width without becoming saved or exported artwork. The **1,024-sample bound** is reported during drawing and after committing.

Committed ink is expanded geometry with consistently wound contours and round caps/joins. It participates in existing point editing, bone evaluation, animation, save/reopen and export. Overlapping contours inside one stroke do not repeatedly apply its fill opacity. This representation does **not** retain an editable centerline/pressure profile or provide parametric width handles. Raster painting, textured brushes, text and topology tools remain later drawing milestones in the [complete feature expansion program](../plan/feature-expansion.md).

A per-window macOS AppKit local monitor forwards recent normalized tablet pressure to the tool and returns native events unchanged. It distinguishes pen events from ordinary mouse/trackpad force, expires stale samples and removes its monitor when dropped. Installation succeeds on the current Mac. **Physical tablet/driver pressure and latency have not been tested or accepted.** Synthetic touch-pressure events exercise the editor input path; they do not establish hardware acceptance. See the [workflow and platform details](../ui/brushes.md).

## Verification

- **228 workspace tests pass**, including pressure/taper geometry, dots/stationary samples, input bounds, stale pressure and opacity at overlapping joins.
- **19 brush checks pass** through native initialization and the actual drawing-input handler: pressure width, atomic undo/exact redo, stable geometry identities, schema-12 package round-trip, bone evaluation, CPU/GPU rendering, uniform fallback, mouse taper, dots, captured settings, Escape/touch cancellation, locked-target rejection, retained failed drafts, the sample limit, read-only compact controls, per-tab drafts and preserved source files. See the [brush input audit](../../output/d1-input-audit.json).
- **Three CPU-exported frames match their committed CPU preview byte for byte.** The small GPU comparison records mean absolute byte error **0.0167824074** on the 0–255 channel scale, below the declared test bound of 2. This checks the existing rendering pipeline with ink; the full calibrated M8C color/output audit was not repeated.
- Existing native regressions pass: **24 layer**, **21 delivery**, **17 media**, **50 form**, **29 drawing**, **20 timeline**, **14 transform** and **13 rigging** cases. Together with the brush checks, this is **207 cases**. Forms cover **184 configurations / 368 rendered frames**. All **16 workspace routes** and tab/history/draft guards pass. Delivery exercises actual CPU output and FFmpeg video. Reports: [layers](../../output/d1-layers-audit.json), [delivery](../../output/d1-delivery-audit.json), [media](../../output/d1-assets-audit.json), [forms](../../output/d1-forms-audit.json), [drawing](../../output/d1-drawing-audit.json), [timeline](../../output/d1-timeline-audit.json), [transforms](../../output/d1-transform-audit.json), [rigging](../../output/d1-rigging-audit.json), [routes](../../output/d1-workspace-audit.json) and [tabs](../../output/d1-tabs-audit.json).
- Formatting and strict workspace Clippy pass. The local app bundle is rebuilt, ad-hoc signed and verified as **0.20.0 / 21**, with a build identity matching the release executable.
- Four native captures from the packaged editor cover normal controls, expanded disclosure, a synthetic pending-width preview and a **1040×700** compact window. Inspection confirms the normal, pending and compact layouts; lower settings remain inside the scrolling inspector. Each capture preserves the practice-source hash. See the [capture record](../../output/d1-native-captures.json) and [check summary](../../output/d1-checks.json).

The adapter promotes four already locked transitive platform crates to direct macOS dependencies; it adds no new package versions. The [D1 notice record](../../third_party/d1-notices.json) retains exact upstream source commits, license policies/texts and hashes, and the bundle includes these notices. This is scoped dependency bookkeeping, not a completed distribution audit.

These results establish the bounded initial software workflow. Physical tablet/accessibility acceptance, long-stroke performance and editable width profiles remain open. The remaining nine feature areas are planned, not implemented by this release. Existing user windows and projects are preserved.

## Practice and native views

Open [Brush Studio](../../output/d1-brushes.riglab), choose **Draw → Drawing → Draw → Vector brush**, and draw beside the pressure ribbon, tapered sweep, translucent marker and three pressure dots. Existing marks are committed geometry. Scroll the inspector and expand **Response & taper** to change the next stroke's profile.

![Brush controls and committed ink](../../output/d1-brushes.png)

![Amber pending stroke with captured settings](../../output/d1-brushes-draft.png)

[Expanded disclosure](../../output/d1-brushes-advanced.png) · [Compact window](../../output/d1-brushes-compact.png)

```sh
./scripts/editor test --workspace --locked
./scripts/editor clippy --workspace --all-targets --locked -- -D warnings
./scripts/editor fmt --all -- --check
./scripts/package-editor
./target/release/rig-lab-editor --audit-brush --audit-layers --audit-delivery --audit-assets --audit-forms --audit-drawing --audit-timeline --audit-rigging --audit-transforms --audit-workspaces --audit-tabs --smoke-test /tmp/d1-native.png --recovery-dir /tmp/d1-recovery
```

Use new owned output and recovery paths. Native reports use the smoke prefix (`d1-native.tabs.brush.json`); the audit refuses to overwrite an existing practice fixture. The combined delivery audit requires installed FFmpeg. `--brush-draft` prepares a read-only synthetic preview only when used with `--smoke-test`; it does not save a stroke.
