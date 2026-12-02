# Implementation checklist

Use `[x]` only for implemented and checked work; research, implementation and acceptance are separate gates.

- [x] Confirm current stable Moho release and locate official manual/tutorial sources.
- [x] Inventory all 164 production Rust source/test modules (91,324 lines at baseline); record symbols, widgets, commands/channels and hashes.
- [ ] Complete per-tool behavior records for every Moho tool, including defaults, modifiers, activation and frame rules.
- [ ] Complete manual behavior review of every production module; automated inventory alone is not a complete semantic audit.
- [x] Map 61 existing feature groups and record major engine/interaction deviations; fine-grained per-tool audit remains open.
- [x] Define and implement the first persistent workspace slice, grouped tool palette and contextual options; native acceptance is recorded separately.
- [x] Centralize the shell’s menu commands, activation guards and implemented shortcuts.
- [ ] Migrate remaining legacy controller-specific commands into the shared registries.
- [x] Implement core panel docking, auxiliary windows, resizing, collapse, floating bounds and preference restoration.
- [ ] Refactor point selection/transforms, drawing and fills against verified behavior.
- [ ] Refactor direct bone selection/manipulation/binding and Smart Bone workflows.
- [ ] Reconcile setup/frame numbering without modifying existing animation timing.
- [ ] Reconcile channel, Sequencer and Motion Graph workflows.
- [ ] Verify complete drawing, rigging and animation tutorial journeys.
- [x] W1 regression: 382 workspace tests and 533 native checks; seven packaged captures reviewed. Final records are linked in [results](../research/workflow-results.md).
- [ ] Complete experienced-user, physical-input, accessibility and end-to-end Moho workflow acceptance.

No external blocker is currently recorded. Missing/partial equivalents and pending research remain work, not claims of completion.
