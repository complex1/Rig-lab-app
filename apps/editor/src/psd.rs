//! Bounded PSD v1 adapter; original source bytes stay packaged with the imported tree.
use anyhow::{Context, Result, ensure};
use scene_core::*;
struct Reader<'a> {
    b: &'a [u8],
    p: usize,
}
impl<'a> Reader<'a> {
    fn take(&mut self, n: usize) -> Result<&'a [u8]> {
        ensure!(
            n <= self.b.len().saturating_sub(self.p),
            "Truncated PSD data"
        );
        let b = &self.b[self.p..self.p + n];
        self.p += n;
        Ok(b)
    }
    fn u16(&mut self) -> Result<u16> {
        Ok(u16::from_be_bytes(self.take(2)?.try_into()?))
    }
    fn u32(&mut self) -> Result<u32> {
        Ok(u32::from_be_bytes(self.take(4)?.try_into()?))
    }
    fn i32(&mut self) -> Result<i32> {
        Ok(self.u32()? as i32)
    }
    fn section(&mut self) -> Result<Self> {
        let n = self.u32()? as usize;
        Ok(Self {
            b: self.take(n)?,
            p: 0,
        })
    }
}
#[derive(Clone)]
struct Mask {
    top: i32,
    left: i32,
    w: usize,
    h: usize,
    background: u8,
    flags: u8,
}
struct Layer {
    name: String,
    top: i32,
    left: i32,
    w: usize,
    h: usize,
    channels: Vec<(i16, usize)>,
    opacity: f32,
    visible: bool,
    blend: LayerBlend,
    pass: bool,
    folder: u32,
    mask: Option<Mask>,
    rgba: Vec<u8>,
}
fn channel(bytes: &[u8], w: usize, h: usize) -> Result<Vec<u8>> {
    let mut r = Reader { b: bytes, p: 0 };
    let compression = r.u16()?;
    let count = w.checked_mul(h).context("PSD size overflow")?;
    let mut out = Vec::with_capacity(count + 1);
    match compression {
        0 => out.extend(r.take(count)?),
        1 => {
            let sizes = (0..h)
                .map(|_| r.u16().map(|n| n as usize))
                .collect::<Result<Vec<_>>>()?;
            for n in sizes {
                let mut row = Reader {
                    b: r.take(n)?,
                    p: 0,
                };
                let before = out.len();
                while row.p < row.b.len() {
                    let code = row.take(1)?[0] as i8;
                    if code >= 0 {
                        let n = code as usize + 1;
                        ensure!(out.len() - before + n <= w, "PSD PackBits row overflow");
                        out.extend(row.take(n)?);
                    } else if code != -128 {
                        let n = (1 - code as i16) as usize;
                        ensure!(out.len() - before + n <= w, "PSD PackBits row overflow");
                        let b = row.take(1)?[0];
                        out.extend(std::iter::repeat_n(b, n));
                    }
                }
                ensure!(out.len() - before == w, "PSD PackBits row is incomplete");
            }
        }
        2 | 3 => {
            let mut decoder = flate2::Decompress::new(true);
            let status =
                decoder.decompress_vec(&bytes[2..], &mut out, flate2::FlushDecompress::Finish)?;
            ensure!(
                status == flate2::Status::StreamEnd
                    && decoder.total_in() == (bytes.len() - 2) as u64
                    && out.len() == count,
                "PSD ZIP channel is truncated, oversized or has trailing data"
            );
            r.p = bytes.len();
            if compression == 3 && w > 0 {
                for row in out.chunks_exact_mut(w) {
                    for i in 1..row.len() {
                        row[i] = row[i].wrapping_add(row[i - 1]);
                    }
                }
            }
        }
        _ => anyhow::bail!("Unsupported PSD channel compression"),
    }
    ensure!(
        out.len() == count && r.p == bytes.len(),
        "PSD channel length mismatch"
    );
    Ok(out)
}
fn blend(b: &[u8]) -> Result<(LayerBlend, bool)> {
    Ok(match b {
        b"norm" => (LayerBlend::Normal, false),
        b"pass" => (LayerBlend::Normal, true),
        b"mul " => (LayerBlend::Multiply, false),
        b"scrn" => (LayerBlend::Screen, false),
        b"over" => (LayerBlend::Overlay, false),
        _ => anyhow::bail!(
            "PSD blend '{}' needs conversion to Normal/Multiply/Screen/Overlay",
            String::from_utf8_lossy(b)
        ),
    })
}
fn rectangle(r: &mut Reader<'_>) -> Result<(i32, i32, usize, usize)> {
    let top = r.i32()?;
    let left = r.i32()?;
    let bottom = r.i32()?;
    let right = r.i32()?;
    ensure!(
        bottom >= top
            && right >= left
            && (bottom as i64 - top as i64) <= 4096
            && (right as i64 - left as i64) <= 4096
            && top.unsigned_abs() <= 1_000_000
            && left.unsigned_abs() <= 1_000_000,
        "PSD layer/mask bounds exceed limits"
    );
    Ok((
        top,
        left,
        (right as i64 - left as i64) as usize,
        (bottom as i64 - top as i64) as usize,
    ))
}
fn resources(mut r: Reader<'_>) -> Result<Option<Vec<u8>>> {
    let mut icc = None;
    while r.p < r.b.len() {
        ensure!(r.take(4)? == b"8BIM", "Invalid PSD image resource");
        let id = r.u16()?;
        let n = r.take(1)?[0] as usize;
        r.take(n)?;
        if (n + 1) % 2 == 1 {
            r.take(1)?;
        }
        let data = r.section()?;
        if data.b.len() % 2 == 1 {
            r.take(1)?;
        }
        if id == 1039 {
            ensure!(
                icc.is_none() && data.b.len() <= 4 * 1024 * 1024,
                "Invalid PSD ICC profile"
            );
            icc = Some(data.b.to_vec());
        }
    }
    Ok(icc)
}
pub fn parse(bytes: &[u8], name: &str) -> Result<Document> {
    ensure!(bytes.len() <= 128 * 1024 * 1024, "PSD exceeds 128 MB");
    let mut r = Reader { b: bytes, p: 0 };
    ensure!(
        r.take(4)? == b"8BPS" && r.u16()? == 1,
        "Import PSD version 1, not PSB"
    );
    ensure!(r.take(6)? == [0; 6], "Invalid PSD header");
    let n = r.u16()?;
    let height = r.u32()?;
    let width = r.u32()?;
    ensure!(
        (3..=4).contains(&n)
            && width > 0
            && height > 0
            && width <= 4096
            && height <= 4096
            && r.u16()? == 8
            && r.u16()? == 3,
        "PSD needs 8-bit RGB, up to 4096 pixels per side"
    );
    ensure!(
        r.section()?.b.is_empty(),
        "RGB PSD color-mode data is unsupported"
    );
    let icc = resources(r.section()?)?;
    let mut mask_section = r.section()?;
    let mut layers = mask_section.section()?;
    let count = (layers.u16()? as i16).unsigned_abs() as usize;
    ensure!(
        count > 0 && count <= 256,
        "PSD needs 1–256 raster/group records"
    );
    let mut records = Vec::new();
    let mut decoded = 0usize;
    for _ in 0..count {
        let (top, left, w, h) = rectangle(&mut layers)?;
        decoded = decoded
            .checked_add(w * h * 4)
            .context("PSD size overflow")?;
        let n = layers.u16()? as usize;
        ensure!(n <= 5, "PSD supports RGB, transparency and one pixel mask");
        let channels = (0..n)
            .map(|_| Ok((layers.u16()? as i16, layers.u32()? as usize)))
            .collect::<Result<Vec<_>>>()?;
        ensure!(layers.take(4)? == b"8BIM", "Invalid PSD blend signature");
        let (mut blend, mut pass) = blend(layers.take(4)?)?;
        let opacity = layers.take(1)?[0] as f32 / 255.;
        ensure!(
            layers.take(1)?[0] == 0,
            "PSD clipping layers need conversion; pixel masks and groups are supported"
        );
        let flags = layers.take(1)?[0];
        layers.take(1)?;
        let mut extra = layers.section()?;
        let mut mask = extra.section()?;
        let mask = if mask.b.is_empty() {
            None
        } else {
            ensure!(
                matches!(mask.b.len(), 18 | 20),
                "PSD mask density, feather or real/vector masks need conversion"
            );
            let (mt, ml, mw, mh) = rectangle(&mut mask)?;
            let background = mask.take(1)?[0];
            let flags = mask.take(1)?[0];
            ensure!(
                flags & !7 == 0 && (background == 0 || background == 255),
                "PSD mask options need conversion"
            );
            decoded = decoded
                .checked_add(mw * mh)
                .context("PSD mask size overflow")?;
            Some(Mask {
                top: mt,
                left: ml,
                w: mw,
                h: mh,
                background,
                flags,
            })
        };
        ensure!(
            decoded <= 128 * 1024 * 1024,
            "Decoded PSD layers exceed 128 MB"
        );
        let ranges = extra.section()?;
        ensure!(
            ranges.b.len() % 4 == 0 && ranges.b.chunks(4).all(|x| x == [0, 0, 255, 255]),
            "PSD custom blend ranges need conversion"
        );
        let size = extra.take(1)?[0] as usize;
        let mut label = String::from_utf8_lossy(extra.take(size)?).to_string();
        extra.take((4 - (size + 1) % 4) % 4)?;
        let mut folder = 0;
        while extra.p + 12 <= extra.b.len() {
            ensure!(extra.take(4)? == b"8BIM", "Unsupported PSD additional data");
            let key = extra.take(4)?;
            let mut value = extra.section()?;
            if value.b.len() % 2 == 1 {
                extra.take(1)?;
            }
            match key {
                b"luni" => {
                    let n = value.u32()? as usize;
                    ensure!(n <= 1024, "PSD name too long");
                    let utf16 = (0..n).map(|_| value.u16()).collect::<Result<Vec<_>>>()?;
                    label = String::from_utf16(&utf16).context("Invalid PSD Unicode name")?;
                }
                b"lsct" | b"lsdk" => {
                    folder = value.u32()?;
                    ensure!(folder <= 3, "Unknown PSD group type");
                    if value.b.len() >= 12 {
                        ensure!(value.take(4)? == b"8BIM", "Invalid group blend signature");
                        (blend, pass) = self::blend(value.take(4)?)?;
                    }
                }
                b"lyid" | b"lspf" | b"shmd" | b"fxrp" | b"lnsr" | b"lscl" => {}
                _ => anyhow::bail!(
                    "PSD feature '{}' needs rasterization or conversion before import",
                    String::from_utf8_lossy(key)
                ),
            }
        }
        ensure!(
            extra.b[extra.p..].iter().all(|b| *b == 0),
            "Unexpected PSD layer data"
        );
        let ids: std::collections::BTreeSet<_> = channels.iter().map(|(id, _)| *id).collect();
        ensure!(
            ids.len() == n && ids.iter().all(|i| (-2..=2).contains(i)),
            "PSD channel IDs are unsupported"
        );
        if folder == 0 && w * h > 0 {
            ensure!(
                [0, 1, 2].iter().all(|id| ids.contains(id)),
                "Raster PSD layers need RGB channels"
            );
        }
        ensure!(
            !ids.contains(&-2) || mask.is_some(),
            "PSD mask channel lacks bounds"
        );
        ensure!(
            folder == 0 || mask.is_none(),
            "PSD folder masks need conversion; raster pixel masks are supported"
        );
        ensure!(
            !pass || (folder > 0 && opacity == 1.),
            "Pass-through PSD folders require full opacity; convert this folder to Normal"
        );
        records.push(Layer {
            name: label,
            top,
            left,
            w,
            h,
            channels,
            opacity,
            visible: flags & 2 == 0,
            blend,
            pass,
            folder,
            mask,
            rgba: Vec::new(),
        });
    }
    for record in &mut records {
        let mut rgba = vec![255; record.w * record.h * 4];
        let mut matte = None;
        for (id, size) in &record.channels {
            let (w, h) = if *id == -2 {
                let m = record.mask.as_ref().unwrap();
                (m.w, m.h)
            } else {
                (record.w, record.h)
            };
            let data = channel(layers.take(*size)?, w, h)?;
            if *id == -2 {
                matte = Some(data);
            } else {
                let ch = if *id == -1 { 3 } else { *id as usize };
                for (i, v) in data.into_iter().enumerate() {
                    rgba[i * 4 + ch] = v;
                }
            }
        }
        if let Some(m) = &record.mask
            && m.flags & 2 == 0
        {
            let matte = matte.context("PSD mask samples are missing")?;
            let (left, top) = if m.flags & 1 != 0 {
                (
                    m.left as i64 + record.left as i64,
                    m.top as i64 + record.top as i64,
                )
            } else {
                (m.left as i64, m.top as i64)
            };
            for y in 0..record.h {
                for x in 0..record.w {
                    let (mx, my) = (
                        x as i64 + record.left as i64 - left,
                        y as i64 + record.top as i64 - top,
                    );
                    let mut value =
                        if mx >= 0 && my >= 0 && (mx as usize) < m.w && (my as usize) < m.h {
                            matte[my as usize * m.w + mx as usize]
                        } else {
                            m.background
                        };
                    if m.flags & 4 != 0 {
                        value = 255 - value;
                    }
                    let p = &mut rgba[(y * record.w + x) * 4 + 3];
                    *p = ((*p as u16 * value as u16 + 127) / 255) as u8;
                }
            }
        }
        record.rgba = rgba;
    }
    ensure!(
        layers.b[layers.p..].iter().all(|b| *b == 0),
        "Unexpected PSD channel tail"
    );
    if mask_section.p < mask_section.b.len() {
        ensure!(
            mask_section.section()?.b.is_empty(),
            "PSD global layer masks need conversion"
        );
        ensure!(
            mask_section.b[mask_section.p..].iter().all(|v| *v == 0),
            "PSD global extra features need conversion"
        );
    }
    let mut doc = Document::new(name, width as u16, height as u16)?;
    fn build(
        d: &mut Document,
        records: &mut std::vec::IntoIter<Layer>,
        inside: bool,
        depth: usize,
        icc: &Option<Vec<u8>>,
    ) -> Result<Vec<Node>> {
        ensure!(depth <= 32, "PSD folders exceed 32 levels");
        let mut nodes = Vec::new();
        while let Some(record) = records.next() {
            if record.folder == 3 {
                ensure!(inside, "Unmatched PSD folder divider");
                nodes.reverse();
                return Ok(nodes);
            }
            let id = d.ids.allocate()?;
            let children = if record.folder == 1 || record.folder == 2 {
                build(d, records, true, depth + 1, icc)?
            } else if record.w * record.h == 0 {
                Vec::new()
            } else {
                let mut png = Vec::new();
                let mut info = png::Info::with_size(record.w as u32, record.h as u32);
                info.color_type = png::ColorType::Rgba;
                info.bit_depth = png::BitDepth::Eight;
                if let Some(icc) = icc {
                    info.icc_profile = Some(std::borrow::Cow::Owned(icc.clone()));
                }
                {
                    png::Encoder::with_info(&mut png, info)?
                        .write_header()?
                        .write_image_data(&record.rgba)?;
                }
                let (png, _) = crate::color_io::normalize_png(&png)?;
                let asset = d.add_png(&record.name, png)?;
                let image = d.ids.allocate()?;
                vec![Node {
                    id: image,
                    source_id: String::new(),
                    name: "Layer pixels · mask baked".into(),
                    visible: true,
                    locked: false,
                    transform: [1., 0., 0., 1., record.left as f64, record.top as f64],
                    content: Content::Image {
                        asset,
                        width: record.w as u16,
                        height: record.h as u16,
                    },
                }]
            };
            if record.blend != LayerBlend::Normal || (record.folder > 0 && !record.pass) {
                d.artwork.effects.insert(
                    id,
                    GroupEffect {
                        blend: record.blend,
                        mask: None,
                    },
                );
            }
            nodes.push(Node {
                id,
                source_id: String::new(),
                name: record.name,
                visible: record.visible,
                locked: false,
                transform: IDENTITY,
                content: Content::Group {
                    opacity: record.opacity,
                    clip: None,
                    children,
                },
            });
        }
        ensure!(!inside, "PSD folder is not closed");
        nodes.reverse();
        Ok(nodes)
    }
    *doc.root.children_mut()? = build(&mut doc, &mut records.into_iter(), false, 0, &icc)?;
    let original = asset_hash(bytes);
    doc.media.originals.insert(
        original.clone(),
        Asset {
            name: if name.to_ascii_lowercase().ends_with(".psd") {
                name.into()
            } else {
                format!("{name}.psd")
            },
            bytes: bytes.to_vec(),
        },
    );
    doc.media.sources.insert(
        doc.root.id,
        MediaOrigin {
            original,
            format: "PSD".into(),
            adapter: "PSD v1 · layered raster conversion".into(),
        },
    );
    doc.diagnostics.push("PSD preserves folders, painter order, names, visibility, opacity and supported blends. Pixel masks are baked into each layer's alpha. Raw, RLE, ZIP and 8-bit ZIP prediction are decoded. Original PSD is embedded. Pass-through folders require full opacity. Clipping layers, folder/vector masks, live text/effects/adjustments, PSB, CMYK and 16/32-bit sources need conversion.".into());
    doc.diagnostics.push(
        if icc.is_some() {
            "Embedded RGB ICC profile converted to sRGB."
        } else {
            "Untagged PSD pixels assigned sRGB."
        }
        .into(),
    );
    doc.validate()?;
    Ok(doc)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn raw_and_packbits_psd_layers_have_identical_pixels_order_names_and_offsets() {
        let a = parse(
            include_bytes!("../../../fixtures/media/layered-prop-raw.psd"),
            "PSD",
        )
        .unwrap();
        let b = parse(
            include_bytes!("../../../fixtures/media/layered-prop-rle.psd"),
            "PSD",
        )
        .unwrap();
        assert_eq!(a.root, b.root);
        assert_eq!(a.assets, b.assets);
        let children = a.root.children().unwrap();
        assert_eq!(children[0].name, "Teal card");
        assert_eq!(children[1].name, "Orange badge");
        let Content::Group { children, .. } = &children[0].content else {
            panic!()
        };
        assert_eq!(children[0].transform[4..], [60., 100.]);
    }
    #[test]
    fn truncated_headers_channels_and_unsupported_depth_fail_cleanly() {
        let raw = include_bytes!("../../../fixtures/media/layered-prop-raw.psd");
        for n in [0, 20, 50, 200, 500] {
            assert!(parse(&raw[..n], "Bad").is_err());
        }
        let mut b = raw.to_vec();
        b[23] = 16;
        assert!(parse(&b, "Depth").is_err());
        let mut b = raw.to_vec();
        b[5] = 2;
        assert!(parse(&b, "PSB").is_err());
    }
}

#[cfg(test)]
mod md1_tests {
    use super::*;
    fn fixture() -> Document {
        parse(
            include_bytes!("../../../fixtures/media/grouped-mask-zip.psd"),
            "Grouped",
        )
        .unwrap()
    }
    fn image_alpha(d: &Document) -> Vec<u8> {
        let mut asset = None;
        d.root.visit(0, &mut |n, _| {
            if n.name == "Amber badge"
                && let Content::Group { children, .. } = &n.content
                && let Content::Image { asset: a, .. } = &children[0].content
            {
                asset = Some(a.clone());
            }
        });
        let b = &d.assets[&asset.unwrap()].bytes;
        let mut reader = png::Decoder::new(std::io::Cursor::new(b))
            .read_info()
            .unwrap();
        let mut out = vec![0; reader.output_buffer_size().unwrap()];
        let frame = reader.next_frame(&mut out).unwrap();
        out[..frame.buffer_size()]
            .chunks_exact(4)
            .map(|p| p[3])
            .collect()
    }
    #[test]
    fn grouped_psd_keeps_nested_order_opacity_and_exact_original_source() {
        let d = fixture();
        let group = &d.root.children().unwrap()[0];
        assert_eq!(group.name, "Studio / props");
        let children = group.children().unwrap();
        assert_eq!(
            children.iter().map(|n| n.name.as_str()).collect::<Vec<_>>(),
            ["Teal card", "Ink details", "Amber badge"]
        );
        assert_eq!(children[1].children().unwrap()[0].name, "Ink line");
        assert!(d.artwork.effects.contains_key(&group.id));
        assert!(!d.artwork.effects.contains_key(&children[1].id));
        let origin = &d.media.sources[&d.root.id];
        assert_eq!(
            d.media.originals[&origin.original].bytes,
            include_bytes!("../../../fixtures/media/grouped-mask-zip.psd")
        );
    }
    #[test]
    fn offset_pixel_masks_bake_alpha_and_respect_inverse_and_disabled_flags() {
        let normal = image_alpha(&fixture());
        assert_eq!(normal[0], 255);
        assert_eq!(normal[40], 128);
        let inverse = image_alpha(
            &parse(
                include_bytes!("../../../fixtures/media/grouped-mask-inverse.psd"),
                "Inverse",
            )
            .unwrap(),
        );
        assert_eq!(inverse[0], 0);
        assert_eq!(inverse[40], 127);
        let disabled = image_alpha(
            &parse(
                include_bytes!("../../../fixtures/media/grouped-mask-disabled.psd"),
                "Disabled",
            )
            .unwrap(),
        );
        assert!(disabled.iter().all(|a| *a == 255));
    }
    #[test]
    fn zip_prediction_decodes_rows_and_rejects_bombs_truncation_and_trailing_data() {
        use std::io::Write;
        let source = [1, 2, 4, 8, 9, 10, 12, 16];
        for compression in [2, 3] {
            let encoded = if compression == 3 {
                vec![1, 1, 2, 4, 9, 1, 2, 4]
            } else {
                source.to_vec()
            };
            let mut zip =
                flate2::write::ZlibEncoder::new(Vec::new(), flate2::Compression::default());
            zip.write_all(&encoded).unwrap();
            let mut payload = (compression as u16).to_be_bytes().to_vec();
            payload.extend(zip.finish().unwrap());
            assert_eq!(channel(&payload, 4, 2).unwrap(), source);
            assert!(channel(&payload, 1, 1).is_err());
            assert!(channel(&payload[..payload.len() - 2], 4, 2).is_err());
            payload.push(0);
            assert!(channel(&payload, 4, 2).is_err());
        }
    }
    #[test]
    fn unsupported_pass_opacity_and_unbalanced_folder_records_fail_explicitly() {
        let source = include_bytes!("../../../fixtures/media/grouped-mask-zip.psd");
        let mut bad = source.to_vec();
        let i = bad.windows(8).position(|w| w == b"8BIMpass").unwrap();
        bad[i + 8] = 128;
        assert!(
            parse(&bad, "Bad pass")
                .unwrap_err()
                .to_string()
                .contains("Pass-through")
        );
        let mut bad = source.to_vec();
        let i = bad
            .windows(16)
            .rposition(|w| w == b"8BIMlsct\0\0\0\x0c\0\0\0\x03")
            .unwrap();
        bad[i + 15] = 0;
        assert!(parse(&bad, "Unbalanced").is_err());
    }
}
