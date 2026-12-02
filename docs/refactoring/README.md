# Moho workflow refactoring

This program replaces the page-driven interface with a persistent animation workspace while retaining the engine and project files. It does not claim complete Moho compatibility until each workflow has evidence and native validation.

- [Research sources](moho-sources.md)
- [Compatibility matrix](feature-mapping.md)
- [Workspace and interaction specification](workspace-specification.md)
- [Source inventory](../research/workflow-source-inventory.json)
- [Implementation checklist](checklist.md)
- [Eight-phase implementation plan](implementation-plan.md)
- [Verified tool behavior and deviations](tool-behaviors.md)
- [Persistent workspace guide](../ui/persistent-workspace.md)

## Invariants

Document schema 20/container 2, authored IDs, shot frame numbers, animation evaluation, rendering, imported originals, project recovery and history behavior remain stable in the workspace refactor. Layout changes are preferences, never document edits. Existing features remain reachable through named panels or commands. Unsupported equivalents stay explicitly partial or missing; a renamed button is not evidence of compatible behavior.
