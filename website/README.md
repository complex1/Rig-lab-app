# Rig Lab learning site

Static HTML landing page, illustrated tool reference and guided projects for **Rig Lab 0.13.0**. The site is a separate checkout from the private desktop application. Only this directory is synchronized to the Site source repository; the deployment contains `dist/` and `.openai/hosting.json`.

## Open and maintain

Open `dist/index.html` directly, or serve it from this directory:

```sh
python3 -m http.server 8765 --bind 127.0.0.1 --directory dist
```

Visit `http://127.0.0.1:8765/`. Node.js is needed only to rebuild and check the site; there are no package dependencies or runtime framework. Every guide remains readable without JavaScript. Search, screenshot zoom, workflow tabs, the walk preview and browser-local lesson progress use JavaScript.

```sh
node scripts/build.mjs
node scripts/check.mjs
node --check dist/assets/site.js
```

The build regenerates HTML and the search index. It preserves images, practice files, CSS and runtime JavaScript in `dist/assets/`.

## Content and assets

| Source | Purpose |
| --- | --- |
| `content/reference-draw-rig.mjs` | Workspace, drawing, layers, styles, binding and rig controls |
| `content/reference-animate-deliver.mjs` | Animation, procedural motion, media, scenes, output and storage |
| `content/tutorials.mjs` | Prerequisites, ordered steps, actions, checkpoints and troubleshooting |
| `content/screens.json` | Native screenshot sources, frames, app version and SHA-256 digests |
| `scripts/build.mjs` | Page templates, download catalog and search index |
| `dist/assets/site.css` | Responsive visual system and print styles |
| `dist/assets/site.js` | Search, filters, dialogs, progress and interactive previews |
| `dist/assets/projects/` | Original editable practice files, SVG artwork and grain PNG |
| `dist/assets/walk/` | 24 frames rendered by Rig Lab, plus sequence metadata |

The current build includes 54 reference guides, 388 property explanations, seven tutorials with 60 illustrated steps, 49 native screenshots and 14 catalogued downloads. Multiple related tools can share a capture of their common inspector; captions describe what the capture actually shows.

Reference entries explain where to find the tool, editing mode, steps, accepted property values, visible effects, troubleshooting and current limits. Tutorial steps link those tools into a complete workflow. Keep stable article/step IDs when editing, so links and saved lesson progress continue to work. Update the version and verification date after reviewing a new app release.

## Reproduce the native learning assets

From the parent application repository, with the current native editor packaged and existing milestone fixtures available:

```sh
./scripts/editor run --release --locked --example learning-fixtures -- "$PWD/website/dist/assets/projects"
python3 website/scripts/capture.py
node website/scripts/build.mjs
node website/scripts/check.mjs
```

The Rust example creates original Nova artwork and staged drawing, binding, walk, head-turn and texture projects. It verifies exact project save/load round trips. Its source stays in the private application checkout, outside the site repository and deployment.

The screenshot script starts its own app processes with separate temporary project and recovery paths. Existing captures are retained. To refresh a specific image after an interface change, remove that image from `dist/assets/screens/`, then run the capture script again. Do not relabel an old screenshot as a new app version without recapturing it.

The walk frames are produced by the native exporter. Choose a new, unused output directory, then copy its 24 PNG frames and `sequence.json` into `dist/assets/walk/`:

```sh
./scripts/editor run --release --locked -- --export website/dist/assets/projects/walk-cycle.riglab --out /tmp/rig-lab-walk-new --range 0 24 --size 960 720
```

## Verification and scope

`content/check-report.json` records all 65 pages and their 5,197 local links, fragments and resources, required content, image availability and the 24-frame preview. Browser review covered desktop/mobile layout, search, filtering, screenshot zoom, same-page navigation, saved/reset tutorial progress and workflow tabs. See the parent repository's `docs/research/learning-site-results.md` for the delivery record.

The current app has vector stroke styles and imported image textures, rather than a pressure-sensitive raster painting engine. Head turns use alternate drawings, switch keys and optional 2.5D scene controls; they do not imply true 3D modeling or yaw/pitch. The handbook describes these boundaries explicitly. Audio, video and tracking format constraints follow the current implementation. Practice projects are not an app installer.

The hosting manifest retains the registered Site identity. Publication uses the Sites source workflow to push the exact source and package only the configured static output. Preserve the existing owner-private audience unless the owner explicitly changes it. Never put source credentials, application source, user projects or local recovery data in the deployment.
