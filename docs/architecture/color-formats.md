# Color and image output (M8C)

M8C adds output profiles, 16-bit PNG, linear OpenEXR, and ICC conversion for standalone PNG imports. Application 0.11.0 uses document schema 11 in the unchanged version-2 project package. This is an output and interchange workflow around the existing renderer. M8 continues with versioned scripting and live systems.

## Working space and preview

Artwork, fill-color keys, gradients, raster assets, compositing, and the native canvas retain the established **8-bit encoded sRGB SDR** interpretation. Color interpolation and blending remain in the renderer's existing encoded space. Selecting Display P3 converts the completed image; it does not reinterpret paints, create wider-gamut artwork, or change the canvas appearance.

A color-managed viewer should interpret a tagged output with the same appearance as the sRGB canvas. Calibrated display matching, monitor profiles, soft proofing, wide-gamut authoring, HDR values, OCIO/ACES, and linear-light rendering are separate future work. Writing 16-bit or float samples does not recover detail already quantized by the renderer.

## Project defaults and overrides

Choose **Deliver → Output** in the workspace navigation. Choose the image format and output profile. Each selection is an ordinary undoable project edit and participates in saves, recovery, and independent project tabs. Frame image uses these defaults in Setup or Animate. Sequence export starts with the defaults and allows its own overrides. Media → Render queue captures image settings and the document in each queued snapshot; subsequent changes do not alter that job.

| Profile | PNG | OpenEXR |
| --- | --- | --- |
| sRGB · untagged legacy | Existing untagged sRGB pixels; PNG8 remains byte-compatible | Linear sRGB with chromaticities |
| sRGB · tagged | sRGB chunk, relative-colorimetric intent | Linear sRGB with chromaticities |
| Display P3 · tagged | Converted encoded P3 samples with an embedded RGB ICC profile | Converted linear P3 with chromaticities |

The default remains untagged PNG8 to preserve existing project output. Choose tagged sRGB for an explicitly identified standard-gamut PNG. Display P3 uses the same transfer curve as sRGB with D65 P3 primaries. Its generated built-in ICC profile uses a fixed creation date so repeated exports remain byte-stable. Conversion decodes sRGB, changes linear primaries, then applies the destination transfer for PNG. The matrices/transfer follow the [W3C color specification](https://www.w3.org/TR/css-color-4/).

PNG8 and PNG16 use **straight RGBA**, with unassociated encoded RGB. PNG16 quantizes the converted values to 16 bits, stored big-endian. Fully transparent pixels have zero RGB. The PNG8 legacy path retains the preceding encoder exactly. [PNG color/alpha rules](https://www.w3.org/TR/png-3/).

OpenEXR uses **linear, premultiplied RGBA**, float32 channels, one part, uncompressed increasing scanlines, full-frame data/display windows, unit pixel aspect, and explicit D65 chromaticities. The encoder unpremultiplies the renderer's encoded RGB, linearizes and converts it, then premultiplies in linear space. Alpha remains a linear coverage value. Files include a comment identifying the source renderer's precision. These conventions follow the [OpenEXR technical introduction](https://openexr.com/en/latest/TechnicalIntroduction.html) and [file layout](https://openexr.com/en/latest/OpenEXRFileLayout.html). EXR import, compression, half-float, layers/AOVs, deep pixels, and HDR rendering are outside this part.

## PNG input

Open or import standalone PNG through the existing artwork controls. Input is read without modification, decoded at its native 8/16-bit depth, converted to the renderer's 8-bit sRGB asset format, and packaged with a diagnostic. Palette, grayscale, grayscale-alpha, RGB, RGBA, and transparency expansion are supported. The stored resource is the normalized PNG; the original PNG and ICC payload are not retained as an editable alternate source.

Supported RGB or grayscale ICC profiles are converted using the already locked `moxcms` 0.8.1 library with relative-colorimetric intent. Out-of-sRGB values clip; alpha is preserved separately. CICP takes precedence over ICC and supports full-range identity-matrix sRGB-transfer signals with sRGB or Display P3 primaries. Unsupported/HDR CICP reports a diagnostic. In the absence of those tags, an sRGB chunk identifies sRGB; untagged pixels are assumed sRGB. Gamma/chromaticity-only metadata must match the accepted sRGB metadata values, otherwise the importer asks for an ICC-tagged or converted file. Unreadable ICC/CICP metadata fails rather than silently assigning sRGB.

Limits remain 32 MB compressed PNG and 4096 pixels per side, with at most 128 MB decoded frame bytes. Decoder allocations are bounded to 192 MB; embedded ICC profiles and CLUTs are bounded to 4 MB, with TRCs limited to 40,000 entries. Animated PNG is rejected. Conversion reduces precision to the current asset/renderer format. Original files remain unchanged.

This normalization applies to **standalone PNG imports**. Existing packaged assets and PNGs embedded inside imported SVG retain their preceding interpretation; PSD and video conversion keep their existing assumed-sRGB adapter behavior. Arbitrary profile conversion across every imported container is not delivered here.

## Export, batches, and video

Image sequences use the selected extension, half-open range, shot rate, dimensions, transparent/white background policy, and CPU/GPU backend. `sequence.json` records the profile/format, working space, pixel encoding, and filename pattern. Destination folders must be new; failed or cancelled work removes only that job's partial files. Current-frame image output encodes first and atomically replaces its destination through an owned sibling temporary file, cleaning failures. Filenames must match the selected `.png` or `.exr` extension.

MP4 keeps a fixed opaque sRGB image pipeline, converted to limited-range YUV with a BT.709 matrix and tagged with BT.709 primaries/matrix plus the **sRGB transfer**. It does not adopt PNG/EXR format or P3 settings. The queue explains this policy; explicit image-only CLI flags with `--video` fail. Audio mixing and rational duration retain the existing contracts. Color-managed playback and physical AV synchronization across players/displays still need acceptance work.

```sh
./scripts/editor run --release --locked -- --project output/m8c-color.riglab --color --frame 46
./target/release/rig-lab-editor --export output/m8c-color.riglab --out /tmp/new-p3-pngs --format png16 --profile display-p3
./target/release/rig-lab-editor --export output/m8c-color.riglab --out /tmp/new-linear-exrs --format exr32 --profile srgb --range 44 47 --size 320 240
```

`--format` accepts `png8`, `png16`, `exr32`. `--profile` accepts `legacy`, `srgb`, `display-p3`. Omitted flags use the project defaults. Existing batch JSON `kind: "Png"` denotes an image sequence and remains compatible; optional `color` overrides both fields for that job:

```json
{"jobs":[{"project":"m8c-color.riglab","kind":"Png","range":[44,47],"size":[320,240],"color":{"profile":"DisplayP3","format":"Exr32"}}]}
```

## Storage and evidence

`Document.color_output` stores typed profile/format enums without transient buffers or ICC handles. Schemas 1–10 migrate with legacy PNG8 settings. Existing authored geometry, rigging, media, camera/depth, tracking reviews, and keys remain intact. A frozen schema-10 frame verifies byte-identical legacy output. Future schemas and unknown profile/format names fail without changing files. Asset blobs and container version remain unchanged.

The [M8C results](../research/m8c-results.md) record the tests, independent EXR decoding, tagged PNG round trips, native captures, and exact limitations. Vendor research identifies PNG/EXR profiles as a relevant reference workflow, without assuming Moho's implementation or behavior. [Official feature announcement](https://moho.lostmarble.com/blogs/news/moho-14-5-showtime-design-rig-and-animate-characters-live-all-the-power-of-moho-now-live).

Next is **M8D versioned scripting**. M8 remains in progress.
