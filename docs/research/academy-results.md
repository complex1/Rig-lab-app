# Rig Lab 0.32 — separate learning website

Delivered December 2, 2026. The earlier `website/` checkout is restored and clean; the new implementation lives in `academy-website/`. This work does not publish or modify a hosted website.

Open [the new landing page](../../academy-website/dist/index.html), [User Manual](../../academy-website/dist/manual/index.html), [Animation Academy](../../academy-website/dist/academy/index.html), [native project library](../../academy-website/dist/projects/index.html), or [offline ZIP](../../output/Rig-Lab-Learn-0.32.0.zip). The packaged **Rig Lab Editor 0.32.0 / build 33** opens its bundled copy from **Help → Learning Academy**. Its project schema remains 20, container 2.

## What is included

- 156 standalone HTML pages, including 100 manual/reference pages and a page for every one of the 24 current palette tools.
- 642 authored option explanations, covering defaults, ranges, effects, requirements and contextual behavior. Shared settings are repeated where a self-contained tool page needs them.
- 117 current native app captures, with original-capture hashes, binary/project/flag provenance and instructional HTML/SVG numbered markers, arrows and selection outlines. The untouched native captures are retained in `output/academy-captures/`.
- 21 guided projects, six illustrated steps each, and 63 editable starter/checkpoint/finished native files. Exact saved rest-bone coordinates and animation key values are extracted into comparison tables.
- Ten additional native studies covering the workspace, characters, raster deformation, frame-by-frame animation, text, effects, media, tracking, 3D and procedural motion.
- 21 actual production-rendered preview players. Identical frames are deduplicated without substituting browser-rendered artwork.
- 19 functional browser teaching simulations and eight learning levels with 24 quiz questions, eight interactive challenges and native practice tasks.
- Offline full-text search, collapsible navigation, per-page contents, previous/next flow, image enlargement, responsive layouts, light/dark themes and browser-local progress.
- The three user-supplied character-part, walk-pose and facial-control references, identified separately from native UI captures and original practice artwork.

Nova/Mira artwork, vector character source, rigs, animation data, grain and synthetic timing guide are original learning assets. The synthetic guide demonstrates manual cue timing; it is not speech or a phonetic recognition result. Real voice replacement and optional local phonetic review are taught separately.

## Source-backed boundaries and maintenance

The application exports its actual tool, menu, shortcut, panel and default registries. The desktop and manual now share menu definitions. Source fingerprints, typed channel definitions, property-schema fields and UI occurrences support maintenance. The documentation manifest records all 29 typed animation-channel families and four interpolation families.

The lexical inventory contains 766 control occurrences. Of these, 282 match an authored option row directly and 484 link to their broader reviewed workflow. These are deliberately reported as different coverage classes. They are not a proof that every dynamic UI state has been inspected independently. The manual includes detailed workflow and option explanations; future control changes still require source review.

The source-review baseline rejects changed production source and new control occurrences until the affected documentation is reviewed. Validation also rejects missing tools, unmapped controls, unknown command behavior, stale screenshots/defaults/native validation, broken local links and selected unsupported positive feature claims. Semantic review remains necessary; a keyword check cannot establish complete behavior parity.

Current limitations are explicit: Setup differs from animation frame 0; vector cages, texture meshes, correctives and actions have their implemented scopes; X/Y planes and solid OBJ geometry are bounded SC1 features. Native Moho projects/scripts, full Moho Smart Bone runtime/dial equivalence, general scripting and live webcam/gamepad/virtual-camera pose workflows are not presented as working features.

Rebuild with `./scripts/build-academy`; refresh staged projects and native visual evidence with `./scripts/build-academy --capture`. See [maintenance instructions](../../academy-website/README.md). The runtime is plain HTML/CSS/classic JavaScript and works under `file://` without fetch, network APIs, remote fonts or runtime dependencies.

## Verification

- **384 Rust tests passed**, including native registry export and bundled-academy path precedence.
- Workspace **Clippy with warnings denied** and formatting checks passed.
- **533 native UI regression checks passed** in an isolated recovery workspace.
- All **73 native downloads** loaded through `project_io`, passed `Document::validate`, and evaluated **284 saved-key/shot-endpoint frames**. Validation left their bytes unchanged.
- **131 browser checks passed**, covering 19 demos, eight quizzes/challenges, search, themes, progress, screenshot overlays, downloads, native players, filtering and responsive layouts. No runtime errors occurred.
- Local-file search and lazy demos passed with the browser network disabled and no HTTP requests.
- **72,532 static checks passed** across 156 HTML pages and 32,405 local resources/links, including source review, screenshot provenance, sample integrity and unsupported-feature boundaries.
- All **691 bundled website files** match `academy-website/dist` byte-for-byte. The offline ZIP was read back and compared with the same files. The macOS bundle passed code-signature verification.
- The original ten milestone/practice project hashes remain unchanged. The original website checkout remains clean.

Machine-readable results: [delivery record](../../output/academy-delivery.json), [static validation](../../academy-website/content/check-report.json), [browser report](../../output/academy-browser/browser-report.json), [native project validation](../../academy-website/content/native-validation.json), [native UI checks](../../output/academy-native-audit.json).

The delivery archive is 49,259,016 bytes; SHA-256 `a75a58022332badebd979adbc598d03130609b51649d55c198270b9c58b4f794`. Before-change backup and original project hashes are recorded in [academy-before.json](../../output/academy-before.json).
