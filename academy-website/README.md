# Rig Lab — Studio, Manual and Animation Academy

A new standalone HTML website. The earlier `website/` checkout is restored and remains unchanged. This site runs locally, including directly from `dist/index.html`; it has no remote fonts, APIs, runtime packages or framework.

Current manual target is **Rig Lab 0.34.0**. The shortcut reference and drawing, Properties and Actions guides describe the updated workflows. The workspace guide explains tabbed docking, stable resizing, explicit Fit Canvas and named layouts. Native screenshot metadata supplies the actual dock rectangles used by instructional overlays.

Open `dist/index.html` in a browser. For local development:

```sh
python3 -m http.server 8767 --bind 127.0.0.1 --directory academy-website/dist
```

The native macOS app bundles the website in `Contents/Resources/Academy`. Help → Learning Academy opens that local copy.

## Maintain the site

From the application workspace:

```sh
./scripts/build-academy
```

The build exports the real Rust tool/menu/default registry, validates every downloadable native project, inventories source fingerprints, renders static HTML and offline search data, then checks links, coverage and asset evidence. It does not write to the old website, register a hosted Site, synchronize source or deploy.

After changing native interface behavior or sample fixtures, regenerate evidence:

```sh
./scripts/build-academy --capture
```

This regenerates all sample stages, native screenshots and native rendered previews. Each smoke process uses a separate temporary project and recovery directory. Existing captures are reused only when binary, source-project hash, flags and image hash match. Screenshots are never relabeled as a new version without recapture.

Build the browser interaction report with the local preview server running:

```sh
node academy-website/scripts/browser-check.mjs
```

That QA helper uses the existing local Playwright installation and Google Chrome. Its paths can be overridden with `PLAYWRIGHT_MODULE`, `ACADEMY_BROWSER` and `ACADEMY_URL`. These are development tools only; the delivered website does not depend on them.

## Content and evidence

- `content/core.mjs`: workspace, drawing, all24 tools, layers, binding and bone fundamentals.
- `content/advanced.mjs`: animation, character systems, advanced artwork, media, effects, camera, tracking and delivery.
- `content/tutorials.mjs`:21 guided projects with explicit actions, values, verification and recovery steps.
- `content/paths.mjs`: eight learning levels, quizzes and interactive challenges.
- `content/registry.json`: native tool/menu/default export.
- `content/source-inventory.json`: source fingerprints and lexical control/channel/schema inventory.
- `content/screens.json`: provenance and hashes for current native UI captures.
- `content/previews.json`: actual production-rendered frame players.
- `dist/documentation-manifest.json`: tool/page/option/control/source/screenshot/project mappings and coverage boundaries.
- `content/check-report.json`: static validation results.

Authored option rows explain actual behavior and defaults. `source-review.json` is the review baseline: changed production source or a new control occurrence causes validation to fail until the affected manual pages and review baseline are updated. Regenerating the lexical inventory alone does not accept a new control. The lexical control inventory is a maintenance aid; a workflow-context match is counted separately from an exact authored option match. It is not a proof that every possible dynamic UI state has been semantically reviewed. Add precise explanations to the relevant option table when introducing a new control.

Browser examples are clearly labeled teaching simulations. Project players use real Rig Lab output. The63 guided stage files validate, round trip through project I/O and evaluate at representative frames. Additional studio studies preserve their original native package schemas and migrate on load.

Nova/Mira artwork and animation, grain texture and the synthetic timing tone are original learning assets. User-supplied images are labeled reference material. They are neither native UI screenshots nor automatically converted editable characters. The tone is not speech or phonetic recognition output.

Progress, quizzes and checklist state use browser localStorage. Storage is local to the browser/file origin and can be unavailable in restrictive browser configurations; the interface reports that case.
