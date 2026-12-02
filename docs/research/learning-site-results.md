# Rig Lab learning site delivery

Recorded **28 November 2026** for application **0.13.0**, document schema **12**, project container version **2**.

## Delivered

The [HTML landing page](../../website/dist/index.html) introduces Draw → Rig → Animate → Scene → Deliver with native application screenshots, interactive workspace tabs and a scrub/play walk preview. The [tool reference](../../website/dist/reference/index.html) contains **54 articles and 388 property explanations**, grouped by the same workspace hierarchy as the editor.

The [guided projects](../../website/dist/tutorials/index.html) contain **seven tutorials and 60 illustrated steps**: first animation, drawing Nova, bones and binding, an in-place walk cycle, brushes and textures, alternate-view head turns, and shot export. Each provides prerequisites, explicit actions, screenshots, result checks, troubleshooting and related tools. Lesson completion is stored locally in the browser.

The [practice-file catalog](../../website/dist/downloads/index.html) offers **14 downloads**: original artwork, a grain image, staged editable character projects, and existing advanced feature scenes. The site includes **49 actual native app captures**, with version, source project, frame and image digest recorded in the screenshot manifest. Related controls sometimes share the same inspector capture.

The site has global keyboard-accessible search, filtered tool indexes, screenshot zoom, a desktop table of contents, mobile navigation, copy links and print styling. Its 65 HTML pages are readable without JavaScript. It contains no desktop application source or binary installer.

## Validation

- The [static check report](../../website/content/check-report.json) passes for **65 pages, 5,197 links/fragments/resources, 49 screenshots and 24 walk frames**. It verifies required content, local assets, image alternative text, headings and viewport metadata, and checks for placeholder text and private local paths.
- Runtime JavaScript syntax checks pass. The screenshot capture script compiles as Python and was used to create the native captures.
- The new private `learning-fixtures` Rust example passes strict Clippy and workspace formatting. Generated project stages are saved, reopened and checked for exact equality. The screenshots and PNG preview are produced by the existing native editor; the app's runtime and engine implementation were not changed for this site.
- Browser review covers desktop and compact layouts, global search, reference category filtering, screenshot zoom, same-page section links, persisted/reset lesson progress and workspace tabs. Keyboard scrubbing and play/pause update the actual rendered walk frames. A Transform Studio practice file was downloaded through its tutorial link. A narrow mobile layout has no body-level horizontal overflow; property tables scroll within their own containers. The sampled pages had no browser console errors.
- The original Nova walk assets were visually reviewed and revised to cover cutout knee seams. These are editable learning examples, rather than a claim of production-quality automatic foot locking.

Browser review is a targeted workflow check, not exhaustive assistive-technology or every-browser certification. The earlier UX2 engine test suite was not rerun for static website content.

## Accuracy boundaries

The site explains the current implementation: vector stroke styles, PNG/PSD image assets and direct-child alpha masks; ordinary FK/IK keys and point weights; step-interpolated view switches; and 2.5D camera/multiplane composition. It does not claim pressure-sensitive raster painting or true 3D character rotation. WAV input, external FFmpeg, translation-only tracking and explicit review acceptance are documented where relevant.

The walk lesson temporarily extends exclusive Shot Out to 25 to author the closing key at frame 24, then exports `[0, 24)`. Point-edit instructions use the working **A / Points** route. Pose reset is taught through explicit FK values and **Key pose**, rather than relying on the existing reset button's keyed-pose behavior.

## Maintenance

Read the [site README](../../website/README.md) for build, check and asset capture commands. Reference and tutorial content lives in editable modules, rather than hand-maintained duplicate HTML pages. Regenerate the search index and run the local-link checker whenever content changes. The site is its own source checkout, and only its static output and hosting manifest are packaged for publication. The private application source stays outside it.
