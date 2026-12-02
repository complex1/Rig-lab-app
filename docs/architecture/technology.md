# Animation editor technology choice

Use **Rust for the engine and initial desktop application**. Both Rust and C++ can support this workload; the recommendation favors a single language, explicit state ownership, and a cohesive native graphics stack for this project. It is an engineering judgment, not a measured claim that Rust renders faster.

The [first prototype results](../research/prototype-results.md) now confirm a native Rust application, shared Metal device integration, editable SVG conversion, and passing CPU/GPU reference fixtures. Keep Rust as the implementation language. Final renderer selection remains conditional on larger scenes, masking, and the outstanding desktop interaction checks.

## Rust and C++ comparison

| Concern | Rust direction | C++ alternative |
| --- | --- | --- |
| Scene and animation engine | Strong fit for explicit ownership and immutable evaluated snapshots | Strong fit with disciplined ownership and lifetime management |
| Custom editor interface | egui with a custom canvas, timeline, and graph editor | Qt Widgets with a custom canvas and timeline |
| Desktop integration | Requires early checks for text input, menus, tablet events, and accessibility | Qt supplies a substantial desktop framework |
| Vector rendering | Evaluate Vello CPU and GPU behind an adapter | Skia is a substantial alternative |
| SVG ingestion | usvg normalization plus our own editable model | resvg has a C API; an editable model is still needed |
| Maintenance | One language and Cargo workspace | CMake, platform toolchains, and explicit memory discipline |
| Main uncertainty | Renderer feature coverage and desktop interaction quality | Integration effort and dependency distribution choices |

Qt provides dock widgets, menus, toolbars, and layout persistence through its main-window framework. It remains a credible choice if the Rust UI prototype fails the desktop interaction requirements. [Qt main window documentation](https://doc.qt.io/qt-6/qmainwindow.html).

Qt has commercial and open source licensing options, and some modules have different terms. Private application source does not automatically require buying Qt; the exact selected modules and distribution arrangement matter. The Rust recommendation is not based on treating Qt as unavailable. [Qt licensing](https://doc.qt.io/qt-6/licensing.html).

## Proposed stack

| Area | Initial choice | Condition |
| --- | --- | --- |
| Language | Rust stable | Pin the toolchain after the prototype builds |
| Desktop shell | egui and eframe with wgpu | Pass macOS input and GPU embedding checks |
| Vector rendering | Vello CPU for a correctness prototype; evaluate Vello GPU for interactive use | Pass paths, strokes, clips, gradients, images, compositing, and export checks |
| SVG parsing | usvg, with source XML metadata retained separately | Prove group and source-element mapping |
| Static SVG comparison | resvg | A reference for import fidelity, not the animation engine |
| Project persistence | Versioned JSON manifest and packaged assets | Save migrations and recovery are part of M1 |
| Initial export | PNG sequence | Same scene evaluator and renderer as preview |
| macOS movie export | AVFoundation adapter in M6 | Verify output formats, audio muxing, and cancellation |
| Later scripting | Versioned commands exposed to a scripting runtime | Select the runtime during M8 |

egui is an immediate mode Rust UI library; eframe supports native desktop targets. It supplies widgets and integration, while our editor still needs custom timeline, graph, selection, and docking behavior. Its APIs are evolving, so compatible versions must be pinned together. [egui documentation](https://github.com/emilk/egui).

wgpu is a native graphics API with Metal, Vulkan, and D3D12 backends. On macOS the proposed backend is Metal. It is a GPU abstraction, not a vector renderer or a rigging library. [wgpu documentation](https://github.com/gfx-rs/wgpu).

Vello's current documentation distinguishes a more mature CPU renderer, a GPU renderer with CPU path preprocessing, and an experimental compute renderer under its research tree. Do not select the historical `vello` crate by name without checking which implementation and release it represents. [Vello renderer overview](https://github.com/linebender/vello/blob/main/README.md).

usvg resolves supported SVG constructs into a simpler representation; resvg renders static SVG and does not provide animation. Neither is the application's editable document. [usvg parser documentation](https://github.com/linebender/resvg/blob/main/crates/usvg/src/lib.rs), [resvg overview](https://github.com/linebender/resvg).

## Prototype decisions

M0 must produce a brief result record containing exact dependency versions, build commands, hardware and OS, screenshots of the original test assets, fidelity failures, timings, and the selected renderer.

1. **GPU integration:** render the canvas into an offscreen texture using the UI's device and queue, then composite the UI and overlays. Confirm compatible wgpu versions, texture format, alpha, resizing, HiDPI, and resource lifetimes.
2. **Fidelity:** exercise compound paths, joins and caps, group opacity, gradients, nested transforms, clipping, and images. Compare static imports against resvg with the same assets and fonts. Record any mask limitations separately.
3. **Deformation:** render an editable arm with weighted curves at rest, a right angle, and a deep bend. Evaluate geometry independently of a rasterized SVG texture.
4. **Desktop input:** exercise macOS text composition, Cmd shortcuts, focus, drag cancellation, context menus, trackpad navigation, tablet event availability, keyboard navigation, and accessibility hooks.
5. **Export:** render the same evaluated frame offscreen and through the editor. Check dimensions, transparency, color handling, and expected antialiasing differences.

If Vello fails required rendering features, evaluate **Skia**, including a Rust binding, before changing the engine language. If the editor shell cannot meet essential desktop behavior with reasonable integration work, evaluate **C++ and Qt** before building the full interface. Skia documents paths, text, images, compositing, and multiple backend types. [Skia user documentation](https://skia.org/docs/user/).

Avoid building a second rendering implementation merely to satisfy the plan. Choose a primary renderer after M0; retain static reference images and a backend boundary so later changes stay localized.

## Private source distribution

Keep application source private and distribute the compiled app for free. Do not add an open source application license without an explicit change to that requirement.

egui, wgpu, Vello, and resvg currently advertise MIT or Apache 2.0 options. Verify the exact pinned packages, selected license option, transitive dependencies, fonts, and assets before release, and include the required notices. A permissive top-level library does not determine every dependency's terms. [egui](https://github.com/emilk/egui), [wgpu](https://github.com/gfx-rs/wgpu), [Vello](https://github.com/linebender/vello), [resvg](https://github.com/linebender/resvg).

Use a narrow platform adapter for native media output; Apple's AVAssetWriter is the proposed macOS direction. Windows and Linux can add their own adapters later. Do not make a bundled codec package a requirement of the first PNG-exporting release. [Apple AVAssetWriter](https://developer.apple.com/documentation/avfoundation/avassetwriter).
