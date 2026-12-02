# UX6 property form results

Recorded **29 November 2026** on the current Apple Silicon Mac. Application **0.17.0**, document schema **12**, package container **2**. No runtime dependency was added.

## Delivered

The [property form contract](../ui/properties.md) adds shared rows for numbers, sliders, X/Y coordinates, frame ranges, summaries, disclosures and key actions. Labels associate with their fields; numeric widgets preserve existing values during inspection. Coordinate pairs become individual axis rows instead of overflowing a narrow inspector. Fields expose pixels, frames, seconds, multipliers, ratios and simulation units. Path/cone angles display degrees while retaining radian storage and converting back only after an actual edit.

Camera, character-control, motion, audio, tracking and delivery forms use these components. Secondary projection/view options, action mixing, solver iterations, deformation coordinates, simulation forces/seeds, source trims, tracking search/offsets, renderer options and color details now have disclosures with summaries. Existing motion controls take precedence over creation controls; Add control remains available as a disclosure. Setup key buttons explain their Animate prerequisite. Per-document/selection UI scopes avoid carrying field state between targets. Audio and control tab switches commit an existing transaction before changing context.

Compact layout review moved camera viewport controls and detailed guidance below its numeric properties, keeping zoom and pan easier to reach. Existing document commands, validation, channel keying, lock enforcement, storage and export remain authoritative. Disclosure and navigation do not become authored edits. Property Studio is an original vector/control study with a synthesized timing tone and a small generated checkerboard video reference.

## Verification

- **214 workspace tests pass**. New component tests cover compact-width geometry, distinct widget identities, preserving floating-point values and large integer identities outside suggested edit ranges, and not executing hidden fields in a collapsed section.
- Strict workspace Clippy with `--all-targets -- -D warnings` and formatting checks pass.
- **50 native form cases pass**. Sixteen panel families render in Setup/Animate at 290/400-point widths with secondary sections collapsed/expanded. Additional cases visit all seven motion-control kinds in the practice fixture. Together these cover **184 panel configurations / 368 rendered frames** with exact document and undo preservation. See the [form audit](../../output/ux6-input-audit.json).
- Native synthetic pointer cases exercise the real camera inspector: a numeric drag commits one default edit with exact undo/redo; Auto-key off rejects a missing key; Auto-key on writes an ordinary camera key while preserving defaults; clicking the projection disclosure reveals its fields without authoring an edit. Key-creation undo retains the core's monotonic ID allocator while restoring the original authored content.
- Existing **29 drawing**, **20 timeline**, **14 transform** and **13 rigging** cases pass again. All **16 workspace routes**, independent project histories, draft retention, dirty/pending close guards and checkpointing pass. See [drawing](../../output/ux6-drawing-audit.json), [timeline](../../output/ux6-timeline-audit.json), [transforms](../../output/ux6-transform-audit.json), [rigging](../../output/ux6-rigging-audit.json), [routes](../../output/ux6-workspace-audit.json) and [tabs](../../output/ux6-tabs-audit.json).
- Eight current-build native captures cover normal and expanded camera, particles, audio, tracking, output, compact camera and compact motion. Each capture uses owned temporary recovery/output paths and verifies the practice-source hash. See the [capture record](../../output/ux6-native-captures.json).
- The local Mac bundle is rebuilt and ad-hoc signed as **0.17.0**. User projects and running user windows are preserved.

These are targeted component/native checks and visual review. Full VoiceOver/IME traversal, physical tablet/trackpad behavior and production-scene performance remain separate acceptance work. The full calibrated M8C image/video output audit was not repeated for this editor change; ordinary workspace tests still cover existing preview/export behavior. This increment standardizes feature forms; asset thumbnails, import/waveform navigation and persistent delivery history remain queued. The learning website remains unchanged.

## Practice and views

Open [Property Studio](../../output/ux6-properties.riglab) with File → Open. Visit Scene → Camera, Animate → Motion/Audio, Rig → Controls and Deliver → Output. Expand a secondary section, compare its summary, and switch between Setup and Animate to inspect keying context. The video fixture is a small synthetic patch study, not a demonstration of real-world tracking accuracy.

| View | Native capture |
| --- | --- |
| Everyday camera properties | [Camera](../../output/ux6-camera.png) |
| Expanded projection/view settings | [Advanced camera](../../output/ux6-camera-advanced.png) |
| Emitter units and secondary forces | [Particles](../../output/ux6-particles.png) |
| Audio start, gain and source-trim summary | [Audio](../../output/ux6-audio.png) |
| Reference import/timing controls | [Tracking](../../output/ux6-tracking.png) |
| Profile/format rows and output details | [Output](../../output/ux6-output.png) |
| Camera at 1040×700 | [Compact camera](../../output/ux6-compact-camera.png) |
| Expanded path properties at 1040×700 | [Compact motion](../../output/ux6-compact-motion.png) |

## Reproduce

```sh
./scripts/editor test --workspace --locked
./scripts/editor clippy --workspace --all-targets --locked -- -D warnings
./scripts/editor fmt --all -- --check
./scripts/package-editor
./target/release/rig-lab-editor --audit-forms --audit-drawing --audit-timeline --audit-rigging --audit-transforms --audit-workspaces --audit-tabs --smoke-test /tmp/ux6-native.png --recovery-dir /tmp/ux6-recovery
./target/release/rig-lab-editor --project output/ux6-properties.riglab --scene --setup --advanced-properties
```

Use new owned audit paths. Reports use the established smoke prefix (`ux6-native.tabs.forms.json`); the audit creates a separate `ux6-native.forms.riglab` and refuses to overwrite an existing practice file.

The next UX priority is asset/audio context: thumbnails, import summaries, clearer source states and waveform/cue navigation. M8D scripting and broader parity work remain behind these usability improvements.
