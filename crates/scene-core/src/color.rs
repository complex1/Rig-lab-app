use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum OutputProfile {
    #[default]
    UntaggedSrgb,
    Srgb,
    DisplayP3,
}
impl OutputProfile {
    pub fn label(self) -> &'static str {
        match self {
            Self::UntaggedSrgb => "sRGB · untagged legacy",
            Self::Srgb => "sRGB · tagged",
            Self::DisplayP3 => "Display P3 · tagged",
        }
    }
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum ImageFormat {
    #[default]
    Png8,
    Png16,
    Exr32,
}
impl ImageFormat {
    pub fn extension(self) -> &'static str {
        if self == Self::Exr32 { "exr" } else { "png" }
    }
    pub fn label(self) -> &'static str {
        match self {
            Self::Png8 => "PNG · 8-bit RGBA",
            Self::Png16 => "PNG · 16-bit RGBA",
            Self::Exr32 => "OpenEXR · linear float32 RGBA",
        }
    }
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ColorOutput {
    pub profile: OutputProfile,
    pub format: ImageFormat,
}
