use anyhow::{Context, Result, ensure};
use scene_core::{ColorOutput, ImageFormat, OutputProfile};
use std::{borrow::Cow, io::Cursor, path::Path};
use vello_cpu::Pixmap;

// Encoded sRGB is the existing renderer's working space. Alpha is never gamma encoded.
pub fn linear(v: f64) -> f64 {
    if v <= 0.04045 {
        v / 12.92
    } else {
        ((v + 0.055) / 1.055).powf(2.4)
    }
}
pub fn encoded(v: f64) -> f64 {
    if v <= 0.0031308 {
        v * 12.92
    } else {
        1.055 * v.powf(1. / 2.4) - 0.055
    }
}
pub fn output_rgb(rgb: [f64; 3], profile: OutputProfile, linear_output: bool) -> [f64; 3] {
    let mut v = rgb.map(linear);
    if profile == OutputProfile::DisplayP3 {
        // D65 linear sRGB -> linear Display P3 (CSS Color 4 colorimetry).
        v = [
            0.8224619687 * v[0] + 0.1775380313 * v[1],
            0.0331941989 * v[0] + 0.9668058011 * v[1],
            0.0170826307 * v[0] + 0.0723974407 * v[1] + 0.9105199286 * v[2],
        ];
    }
    if !linear_output {
        v = v.map(encoded);
    }
    v.map(|x| x.clamp(0., 1.))
}
fn straight(p: &[u8]) -> ([f64; 3], f64) {
    let a = p[3] as f64 / 255.;
    let rgb = if p[3] == 0 {
        [0.; 3]
    } else {
        [p[0], p[1], p[2]].map(|v| (v as f64 / p[3] as f64).min(1.))
    };
    (rgb, a)
}
pub fn encode(p: Pixmap, settings: ColorOutput) -> Result<Vec<u8>> {
    if settings == ColorOutput::default() {
        return Ok(p.into_png()?);
    }
    if settings.format == ImageFormat::Exr32 {
        return exr(&p, settings.profile);
    }
    let mut info = png::Info::with_size(p.width() as u32, p.height() as u32);
    info.color_type = png::ColorType::Rgba;
    info.bit_depth = if settings.format == ImageFormat::Png16 {
        png::BitDepth::Sixteen
    } else {
        png::BitDepth::Eight
    };
    match settings.profile {
        OutputProfile::Srgb => info.srgb = Some(png::SrgbRenderingIntent::RelativeColorimetric),
        OutputProfile::DisplayP3 => {
            let mut profile = moxcms::ColorProfile::new_display_p3();
            // RGB PNGs use identity matrix/full range CICP, rather than video YCbCr.
            profile.cicp = None;
            let mut bytes = profile
                .encode()
                .context("Could not encode Display P3 profile")?;
            // ICC profiles, including their final payload, must be 4-byte aligned.
            // ColorSync rejects the writer's unpadded final text tag otherwise.
            bytes.resize(bytes.len().next_multiple_of(4), 0);
            let size = bytes.len() as u32;
            bytes[..4].copy_from_slice(&size.to_be_bytes());
            // moxcms writes wall time into this standard ICC header field. This
            // built-in profile has a fixed creation date so output is reproducible.
            let date: Vec<u8> = [2026_u16, 11, 28, 0, 0, 0]
                .iter()
                .flat_map(|v| v.to_be_bytes())
                .collect();
            bytes[24..36].copy_from_slice(&date);
            info.icc_profile = Some(Cow::Owned(bytes));
        }
        OutputProfile::UntaggedSrgb => {}
    }
    let sixteen = settings.format == ImageFormat::Png16;
    let mut samples = Vec::with_capacity(p.data_as_u8_slice().len() * if sixteen { 2 } else { 1 });
    for pixel in p.data_as_u8_slice().chunks_exact(4) {
        let (rgb, a) = straight(pixel);
        for v in output_rgb(rgb, settings.profile, false)
            .into_iter()
            .chain([a])
        {
            if sixteen {
                samples.extend_from_slice(&((v * 65535.).round() as u16).to_be_bytes());
            } else {
                samples.push((v * 255.).round() as u8);
            }
        }
    }
    let mut bytes = Vec::new();
    {
        let mut writer = png::Encoder::with_info(&mut bytes, info)?.write_header()?;
        writer.write_image_data(&samples)?;
        writer.finish()?;
    }
    Ok(bytes)
}
pub fn save(path: &Path, p: Pixmap, settings: ColorOutput) -> Result<()> {
    // Finish encoding before touching an existing destination.
    let bytes = encode(p, settings)?;
    ensure!(
        path.extension()
            .is_some_and(|v| v.eq_ignore_ascii_case(settings.format.extension())),
        "Choose a .{} filename for this output format",
        settings.format.extension()
    );
    let parent = path
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or(Path::new("."));
    let temp = parent.join(format!(".rig-lab-image-{}.tmp", uuid::Uuid::new_v4()));
    struct Cleanup(std::path::PathBuf);
    impl Drop for Cleanup {
        fn drop(&mut self) {
            let _ = std::fs::remove_file(&self.0);
        }
    }
    use std::io::Write;
    let mut file = std::fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&temp)?;
    let _cleanup = Cleanup(temp.clone());
    file.write_all(&bytes)?;
    file.sync_all()?;
    drop(file);
    std::fs::rename(&temp, path).with_context(|| format!("Could not replace {}", path.display()))
}
fn attribute(out: &mut Vec<u8>, name: &str, kind: &str, data: &[u8]) {
    out.extend_from_slice(name.as_bytes());
    out.push(0);
    out.extend_from_slice(kind.as_bytes());
    out.push(0);
    out.extend_from_slice(&(data.len() as u32).to_le_bytes());
    out.extend_from_slice(data);
}
fn floats(v: &[f32]) -> Vec<u8> {
    v.iter().flat_map(|x| x.to_le_bytes()).collect()
}
fn exr(p: &Pixmap, profile: OutputProfile) -> Result<Vec<u8>> {
    // Single-part, uncompressed scanlines with alphabetically ordered FLOAT channels.
    let (w, h) = (p.width() as u32, p.height() as u32);
    ensure!(
        w > 0 && h > 0 && w <= 4096 && h <= 4096,
        "EXR dimensions exceed limits"
    );
    let mut out = Vec::with_capacity(w as usize * h as usize * 16 + h as usize * 16 + 1024);
    out.extend_from_slice(&20000630_u32.to_le_bytes());
    out.extend_from_slice(&2_u32.to_le_bytes());
    let mut channels = Vec::new();
    for name in [b'A', b'B', b'G', b'R'] {
        channels.extend([name, 0]);
        channels.extend(2_i32.to_le_bytes());
        channels.extend([0, 0, 0, 0]);
        channels.extend(1_i32.to_le_bytes());
        channels.extend(1_i32.to_le_bytes());
    }
    channels.push(0);
    attribute(&mut out, "channels", "chlist", &channels);
    attribute(&mut out, "compression", "compression", &[0]);
    let window: Vec<u8> = [0_i32, 0, w as i32 - 1, h as i32 - 1]
        .iter()
        .flat_map(|v| v.to_le_bytes())
        .collect();
    attribute(&mut out, "dataWindow", "box2i", &window);
    attribute(&mut out, "displayWindow", "box2i", &window);
    attribute(&mut out, "lineOrder", "lineOrder", &[0]);
    attribute(&mut out, "pixelAspectRatio", "float", &1_f32.to_le_bytes());
    attribute(&mut out, "screenWindowCenter", "v2f", &floats(&[0., 0.]));
    attribute(&mut out, "screenWindowWidth", "float", &1_f32.to_le_bytes());
    let primaries = if profile == OutputProfile::DisplayP3 {
        [0.68, 0.32, 0.265, 0.69, 0.15, 0.06, 0.3127, 0.3290]
    } else {
        [0.64, 0.33, 0.30, 0.60, 0.15, 0.06, 0.3127, 0.3290]
    };
    attribute(
        &mut out,
        "chromaticities",
        "chromaticities",
        &floats(&primaries),
    );
    attribute(
        &mut out,
        "comments",
        "string",
        b"Rig Lab: linear, premultiplied RGBA; source renderer is 8-bit sRGB SDR",
    );
    out.push(0);
    let first = out.len() as u64 + h as u64 * 8;
    for y in 0..h {
        out.extend_from_slice(&(first + y as u64 * (8 + w as u64 * 16)).to_le_bytes());
    }
    for y in 0..h {
        out.extend_from_slice(&(y as i32).to_le_bytes());
        out.extend_from_slice(&(w * 16).to_le_bytes());
        let row = &p.data_as_u8_slice()[y as usize * w as usize * 4..][..w as usize * 4];
        let values: Vec<_> = row
            .chunks_exact(4)
            .map(|px| {
                let (rgb, a) = straight(px);
                let rgb = output_rgb(rgb, profile, true);
                [
                    a as f32,
                    (rgb[2] * a) as f32,
                    (rgb[1] * a) as f32,
                    (rgb[0] * a) as f32,
                ]
            })
            .collect();
        for channel in 0..4 {
            for v in &values {
                out.extend_from_slice(&v[channel].to_le_bytes());
            }
        }
    }
    Ok(out)
}

/// Normalize standalone PNG artwork to the existing 8-bit sRGB asset inventory.
/// ICC errors are surfaced rather than silently assigning sRGB to tagged pixels.
pub fn normalize_png(bytes: &[u8]) -> Result<(Vec<u8>, String)> {
    scene_core::png_size(bytes)?;
    ensure!(bytes.len() <= 32 * 1024 * 1024, "PNG source exceeds 32 MB");
    let mut color_chunks = [false; 4];
    let mut cursor = 8_usize;
    while cursor < bytes.len() {
        ensure!(bytes.len() - cursor >= 12, "Truncated PNG chunk");
        let n = u32::from_be_bytes(bytes[cursor..cursor + 4].try_into()?) as usize;
        ensure!(
            n <= bytes.len() - cursor - 12,
            "Truncated PNG chunk payload"
        );
        let kind = &bytes[cursor + 4..cursor + 8];
        for (index, name) in [b"iCCP", b"cICP", b"gAMA", b"cHRM"].iter().enumerate() {
            if kind == *name {
                color_chunks[index] = true;
            }
        }
        cursor += n + 12;
        if kind == b"IEND" {
            break;
        }
    }
    let mut decoder = png::Decoder::new(Cursor::new(bytes));
    decoder.set_transformations(png::Transformations::EXPAND);
    decoder.set_limits(png::Limits {
        bytes: 192 * 1024 * 1024,
    });
    let mut reader = decoder.read_info().context("Could not read PNG")?;
    let info = reader.info();
    ensure!(
        info.animation_control.is_none(),
        "Animated PNG is unsupported; import a video reference or a still PNG"
    );
    ensure!(
        !color_chunks[1] || info.coding_independent_code_points.is_some(),
        "PNG CICP metadata could not be read"
    );
    ensure!(
        !color_chunks[0] || color_chunks[1] || info.icc_profile.is_some(),
        "PNG embedded ICC profile could not be read"
    );
    ensure!(
        !color_chunks[2] || info.gama_chunk.is_some(),
        "PNG gamma metadata could not be read"
    );
    ensure!(
        !color_chunks[3] || info.chrm_chunk.is_some(),
        "PNG primaries metadata could not be read"
    );
    let source = if let Some(c) = info.coding_independent_code_points {
        ensure!(
            c.matrix_coefficients == 0 && c.is_video_full_range_image && c.transfer_function == 13,
            "PNG CICP requires full-range SDR sRGB transfer; convert this image to sRGB first"
        );
        Some(match c.color_primaries {
            1 => moxcms::ColorProfile::new_srgb(),
            12 => moxcms::ColorProfile::new_display_p3(),
            _ => anyhow::bail!("Unsupported PNG CICP primaries; convert this image to sRGB first"),
        })
    } else if let Some(icc) = &info.icc_profile {
        ensure!(icc.len() <= 4 * 1024 * 1024, "PNG ICC profile exceeds 4 MB");
        Some(
            moxcms::ColorProfile::new_from_slice_with_options(
                icc,
                moxcms::ParsingOptions {
                    max_profile_size: 4 * 1024 * 1024,
                    max_allowed_clut_size: 4 * 1024 * 1024,
                    max_allowed_trc_size: 40_000,
                },
            )
            .context("Invalid or unsupported PNG ICC profile")?,
        )
    } else if info.srgb.is_some() {
        None
    } else {
        // Avoid pretending that non-sRGB gAMA/cHRM metadata is an ICC profile.
        if let Some(g) = info.gama_chunk {
            ensure!(
                (g.into_value() - 0.45455).abs() < 0.0001,
                "PNG gamma is not sRGB; attach an ICC profile or convert to sRGB first"
            );
        }
        if let Some(c) = info.chrm_chunk {
            ensure!(
                c == png::SourceChromaticities::new(
                    (0.3127, 0.3290),
                    (0.64, 0.33),
                    (0.30, 0.60),
                    (0.15, 0.06)
                ),
                "PNG primaries are not sRGB; attach an ICC profile or convert to sRGB first"
            );
        }
        None
    };
    let size = reader
        .output_buffer_size()
        .context("PNG pixel allocation exceeds limits")?;
    ensure!(
        size <= 128 * 1024 * 1024,
        "PNG pixel allocation exceeds 128 MB"
    );
    let mut data = vec![0; size];
    let output = reader.next_frame(&mut data)?;
    reader.finish()?;
    let gray = matches!(
        output.color_type,
        png::ColorType::Grayscale | png::ColorType::GrayscaleAlpha
    );
    if let Some(s) = &source {
        ensure!(
            s.color_space
                == if gray {
                    moxcms::DataColorSpace::Gray
                } else {
                    moxcms::DataColorSpace::Rgb
                },
            "PNG ICC color space disagrees with its pixel channels"
        );
    }
    let layout = if gray {
        moxcms::Layout::Gray
    } else {
        moxcms::Layout::Rgb
    };
    let transform = source
        .as_ref()
        .map(|s| {
            s.create_transform_f32(
                layout,
                &moxcms::ColorProfile::new_srgb(),
                moxcms::Layout::Rgb,
                moxcms::TransformOptions {
                    rendering_intent: moxcms::RenderingIntent::RelativeColorimetric,
                    ..Default::default()
                },
            )
        })
        .transpose()
        .context("PNG ICC conversion is unsupported")?;
    let n = output.color_type.samples();
    let wide = output.bit_depth == png::BitDepth::Sixteen;
    let sample = |i: usize| -> f32 {
        if wide {
            u16::from_be_bytes([data[i * 2], data[i * 2 + 1]]) as f32 / 65535.
        } else {
            data[i] as f32 / 255.
        }
    };
    let w = output.width as usize;
    let h = output.height as usize;
    let mut canonical = Vec::with_capacity(w * h * 4);
    for y in 0..h {
        let mut src = Vec::with_capacity(w * if gray { 1 } else { 3 });
        let mut alpha = Vec::with_capacity(w);
        for x in 0..w {
            let i = (y * w + x) * n;
            if gray {
                src.push(sample(i));
            } else {
                src.extend([sample(i), sample(i + 1), sample(i + 2)]);
            }
            alpha.push(
                if matches!(
                    output.color_type,
                    png::ColorType::Rgba | png::ColorType::GrayscaleAlpha
                ) {
                    sample(i + n - 1)
                } else {
                    1.
                },
            );
        }
        let mut dst = vec![0_f32; w * 3];
        if let Some(t) = &transform {
            t.transform(&src, &mut dst)?;
        } else if gray {
            for (g, p) in src.iter().zip(dst.chunks_exact_mut(3)) {
                p.fill(*g);
            }
        } else {
            dst.copy_from_slice(&src);
        }
        for (rgb, a) in dst.chunks_exact(3).zip(alpha) {
            let a = (a.clamp(0., 1.) * 255.).round() as u8;
            for v in rgb {
                canonical.push(if a == 0 {
                    0
                } else {
                    (v.clamp(0., 1.) * 255.).round() as u8
                });
            }
            canonical.push(a);
        }
    }
    let mut out = Vec::new();
    {
        let mut enc = png::Encoder::new(&mut out, output.width, output.height);
        enc.set_color(png::ColorType::Rgba);
        enc.set_depth(png::BitDepth::Eight);
        enc.set_source_srgb(png::SrgbRenderingIntent::RelativeColorimetric);
        let mut writer = enc.write_header()?;
        writer.write_image_data(&canonical)?;
        writer.finish()?;
    }
    Ok((
        out,
        if source.is_some() {
            "PNG profile converted to 8-bit sRGB; out-of-gamut values clipped and alpha retained."
        } else {
            "PNG imported as 8-bit sRGB; untagged input is assumed sRGB."
        }
        .into(),
    ))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn failed_image_replace_preserves_destination_and_cleans_its_temporary_file() {
        let dir = std::env::temp_dir().join(format!("rig-lab-color-save-{}", uuid::Uuid::new_v4()));
        std::fs::create_dir(&dir).unwrap();
        let path = dir.join("existing.png");
        std::fs::write(&path, b"keep").unwrap();
        assert!(
            save(
                &path,
                patch(),
                ColorOutput {
                    profile: OutputProfile::Srgb,
                    format: ImageFormat::Exr32
                }
            )
            .is_err()
        );
        assert_eq!(std::fs::read(&path).unwrap(), b"keep");
        let folder = dir.join("folder.png");
        std::fs::create_dir(&folder).unwrap();
        std::fs::write(folder.join("keep"), b"keep").unwrap();
        assert!(save(&folder, patch(), ColorOutput::default()).is_err());
        assert_eq!(std::fs::read(folder.join("keep")).unwrap(), b"keep");
        assert_eq!(std::fs::read_dir(&dir).unwrap().count(), 2);
        save(&path, patch(), ColorOutput::default()).unwrap();
        assert!(normalize_png(&std::fs::read(&path).unwrap()).is_ok());
        std::fs::remove_dir_all(dir).unwrap();
    }
    #[test]
    fn cicp_takes_precedence_and_unreadable_icc_is_not_silently_discarded() {
        let mut bytes = Vec::new();
        {
            let mut e = png::Encoder::new(&mut bytes, 1, 1);
            e.set_color(png::ColorType::Rgba);
            let mut w = e.write_header().unwrap();
            w.write_chunk(png::chunk::ChunkType(*b"iCCP"), b"bad\0\0invalid-zlib")
                .unwrap();
            w.write_image_data(&[255, 0, 0, 255]).unwrap();
        }
        assert!(
            normalize_png(&bytes)
                .unwrap_err()
                .to_string()
                .contains("ICC")
        );
        let mut bytes = Vec::new();
        {
            let mut e = png::Encoder::new(&mut bytes, 1, 1);
            e.set_color(png::ColorType::Rgba);
            e.set_source_srgb(png::SrgbRenderingIntent::RelativeColorimetric);
            let mut w = e.write_header().unwrap();
            w.write_chunk(png::chunk::ChunkType(*b"cICP"), &[12, 13, 0, 1])
                .unwrap();
            w.write_image_data(&[255, 0, 0, 255]).unwrap();
        }
        let (canonical, diagnostic) = normalize_png(&bytes).unwrap();
        assert!(diagnostic.contains("converted"));
        assert_eq!(png_samples(&canonical).1, vec![255, 0, 0, 255]);
    }
    fn patch() -> Pixmap {
        let mut p = Pixmap::new(4, 1);
        p.data_as_u8_slice_mut()
            .copy_from_slice(&[255, 0, 0, 255, 128, 0, 0, 128, 32, 64, 96, 128, 0, 0, 0, 0]);
        p
    }
    fn png_samples(bytes: &[u8]) -> (png::OutputInfo, Vec<u8>, png::Info<'static>) {
        let mut r = png::Decoder::new(Cursor::new(bytes)).read_info().unwrap();
        let info = r.info().clone();
        let mut data = vec![0; r.output_buffer_size().unwrap()];
        let out = r.next_frame(&mut data).unwrap();
        (out, data, info)
    }
    #[test]
    fn primary_conversion_and_transfer_breakpoints_match_reference_values() {
        for v in [0., 0.0031308, 0.04, 0.18, 0.5, 1.] {
            assert!((linear(encoded(v)) - v).abs() < 1e-7);
        }
        let red = output_rgb([1., 0., 0.], OutputProfile::DisplayP3, false);
        for (a, b) in red.into_iter().zip([0.91748756, 0.2002868, 0.13856059]) {
            assert!((a - b).abs() < 1e-6);
        }
        let neutral = output_rgb([0.4; 3], OutputProfile::DisplayP3, false);
        assert!(neutral.iter().all(|v| (v - 0.4).abs() < 1e-8));
    }
    #[test]
    fn legacy_output_remains_byte_identical_and_tagged_output_retains_alpha() {
        assert_eq!(
            encode(patch(), ColorOutput::default()).unwrap(),
            patch().into_png().unwrap()
        );
        let (info, pixels, header) = png_samples(
            &encode(
                patch(),
                ColorOutput {
                    profile: OutputProfile::Srgb,
                    format: ImageFormat::Png8,
                },
            )
            .unwrap(),
        );
        assert_eq!(info.bit_depth, png::BitDepth::Eight);
        assert!(header.srgb.is_some());
        assert_eq!(&pixels[..8], &[255, 0, 0, 255, 255, 0, 0, 128]);
        assert_eq!(&pixels[12..16], &[0; 4]);
    }
    #[test]
    fn png16_has_real_sixteen_bit_conversion_and_embedded_profile_roundtrips() {
        let bytes = encode(
            patch(),
            ColorOutput {
                profile: OutputProfile::DisplayP3,
                format: ImageFormat::Png16,
            },
        )
        .unwrap();
        let (out, data, info) = png_samples(&bytes);
        assert_eq!(out.bit_depth, png::BitDepth::Sixteen);
        assert!(info.icc_profile.is_some() && info.srgb.is_none());
        assert_eq!(info.icc_profile.as_ref().unwrap().len() % 4, 0);
        let profile =
            moxcms::ColorProfile::new_from_slice(info.icc_profile.as_ref().unwrap()).unwrap();
        assert_eq!(
            profile.creation_date_time,
            moxcms::ColorDateTime {
                year: 2026,
                month: 11,
                day_of_the_month: 28,
                hours: 0,
                minutes: 0,
                seconds: 0
            }
        );
        assert_eq!(
            bytes,
            encode(
                patch(),
                ColorOutput {
                    profile: OutputProfile::DisplayP3,
                    format: ImageFormat::Png16
                }
            )
            .unwrap()
        );
        // Color conversion is performed before 16-bit quantization, rather than replicating 8-bit codes.
        assert!(data.chunks_exact(2).take(3).any(|p| p[0] != p[1]));
        let (canonical, _) = normalize_png(&bytes).unwrap();
        let (_, pixels, _) = png_samples(&canonical);
        assert_eq!(pixels[3], 255);
        assert_eq!(pixels[7], 128);
        assert_eq!(pixels[15], 0);
        assert!(
            pixels[..3]
                .iter()
                .zip([255_u8, 0, 0])
                .all(|(a, b)| a.abs_diff(b) <= 1)
        );
        for (a, b) in pixels[8..11].iter().zip([64_u8, 128, 191]) {
            assert!(a.abs_diff(b) <= 1);
        }
    }
    #[test]
    fn rgb_icc_conversion_clips_out_of_working_gamut_and_preserves_alpha() {
        let mut profile = moxcms::ColorProfile::new_display_p3();
        profile.cicp = None;
        let mut info = png::Info::with_size(1, 1);
        info.color_type = png::ColorType::Rgba;
        info.bit_depth = png::BitDepth::Eight;
        info.icc_profile = Some(Cow::Owned(profile.encode().unwrap()));
        let mut bytes = Vec::new();
        {
            let mut w = png::Encoder::with_info(&mut bytes, info)
                .unwrap()
                .write_header()
                .unwrap();
            w.write_image_data(&[255, 0, 0, 100]).unwrap();
        }
        let (canonical, diagnostic) = normalize_png(&bytes).unwrap();
        let (_, pixels, header) = png_samples(&canonical);
        assert_eq!(pixels, &[255, 0, 0, 100]);
        assert!(header.srgb.is_some());
        assert!(diagnostic.contains("clipped"));
    }
    #[test]
    fn unsupported_gamma_truncation_and_wrong_icc_fail_without_assigning_srgb() {
        let mut bytes = Vec::new();
        {
            let mut e = png::Encoder::new(&mut bytes, 1, 1);
            e.set_color(png::ColorType::Rgba);
            e.set_source_gamma(png::ScaledFloat::new(1.));
            e.write_header()
                .unwrap()
                .write_image_data(&[64, 64, 64, 255])
                .unwrap();
        }
        assert!(
            normalize_png(&bytes)
                .unwrap_err()
                .to_string()
                .contains("gamma")
        );
        assert!(normalize_png(&bytes[..24]).is_err());
        let mut info = png::Info::with_size(1, 1);
        info.color_type = png::ColorType::Rgba;
        info.icc_profile = Some(Cow::Owned(
            moxcms::ColorProfile::new_gray_with_gamma(2.2)
                .encode()
                .unwrap(),
        ));
        let mut bytes = Vec::new();
        {
            let mut w = png::Encoder::with_info(&mut bytes, info)
                .unwrap()
                .write_header()
                .unwrap();
            w.write_image_data(&[1, 2, 3, 4]).unwrap();
        }
        assert!(normalize_png(&bytes).is_err());
    }
    #[test]
    fn grayscale_palette_and_transparency_expand_to_canonical_rgba() {
        for (color, pixel) in [
            (png::ColorType::Grayscale, vec![128]),
            (png::ColorType::GrayscaleAlpha, vec![64, 128]),
        ] {
            let mut bytes = Vec::new();
            {
                let mut e = png::Encoder::new(&mut bytes, 1, 1);
                e.set_color(color);
                e.write_header().unwrap().write_image_data(&pixel).unwrap();
            }
            let (canonical, _) = normalize_png(&bytes).unwrap();
            let (_, pixels, _) = png_samples(&canonical);
            assert_eq!(&pixels[..3], &[pixel[0]; 3]);
            assert_eq!(pixels[3], if pixel.len() == 2 { 128 } else { 255 });
        }
        let mut bytes = Vec::new();
        {
            let mut e = png::Encoder::new(&mut bytes, 1, 1);
            e.set_color(png::ColorType::Indexed);
            e.set_palette(vec![200, 100, 50]);
            e.set_trns(vec![128]);
            e.write_header().unwrap().write_image_data(&[0]).unwrap();
        }
        let (canonical, _) = normalize_png(&bytes).unwrap();
        assert_eq!(png_samples(&canonical).1, vec![200, 100, 50, 128]);
    }
}
