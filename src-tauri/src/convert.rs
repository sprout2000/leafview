//! Converts images that the webview cannot show into PNG.

use std::{
    error::Error,
    fs::File,
    io::{BufReader, Cursor},
    path::Path,
};

use image::{
    DynamicImage, ImageDecoder, ImageEncoder, Limits, RgbaImage,
    codecs::{
        png::{CompressionType, FilterType, PngEncoder},
        tiff::TiffDecoder,
    },
};
use jxl_oxide::integration::JxlDecoder;

use crate::sniff::Format;

type Result<T> = std::result::Result<T, Box<dyn Error + Send + Sync>>;

/// Enough for very large scans, but not for a file made to exhaust memory.
const MAX_ALLOC: u64 = 4 * 1024 * 1024 * 1024;

/// Long side of thumbnails (128 CSS pixels on a 2x display).
const THUMB_SIZE: u32 = 256;

/// Formats that are converted on this OS. TIFF, ICNS and JPEG XL are
/// converted everywhere, so that they look the same on every OS.
pub fn needs_conversion(format: Format) -> bool {
    match format {
        Format::Tiff | Format::Icns | Format::Jxl => true,
        // WebKitGTK of some distributions is built without AVIF.
        Format::Avif => cfg!(target_os = "linux"),
        _ => false,
    }
}

pub fn to_png(path: &Path, format: Format, thumbnail: bool) -> Result<Vec<u8>> {
    let reader = BufReader::new(File::open(path)?);

    let (mut image, icc) = match format {
        Format::Tiff => decode(TiffDecoder::new(reader)?)?,
        Format::Jxl => decode(JxlDecoder::new(reader)?)?,
        #[cfg(target_os = "linux")]
        Format::Avif => decode(image::codecs::avif::AvifDecoder::new(reader)?)?,
        Format::Icns => (decode_icns(reader)?, None),
        _ => return Err("no conversion for this format".into()),
    };

    if thumbnail && image.width().max(image.height()) > THUMB_SIZE {
        image = image.thumbnail(THUMB_SIZE, THUMB_SIZE);
    }

    encode(image, icc)
}

fn decode(mut decoder: impl ImageDecoder) -> Result<(DynamicImage, Option<Vec<u8>>)> {
    let mut limits = Limits::no_limits();
    limits.max_alloc = Some(MAX_ALLOC);
    decoder.set_limits(limits)?;

    let icc = decoder.icc_profile()?;
    let orientation = decoder.orientation()?;
    let mut image = DynamicImage::from_decoder(decoder)?;
    image.apply_orientation(orientation);
    Ok((image, icc))
}

/// Returns the largest icon that can be decoded.
fn decode_icns(reader: BufReader<File>) -> Result<DynamicImage> {
    let family = icns::IconFamily::read(reader)?;
    let mut types = family.available_icons();
    types.sort_by_key(|t| std::cmp::Reverse(t.pixel_width()));

    types
        .into_iter()
        .filter_map(|t| family.get_icon_with_type(t).ok())
        .find_map(|icon| {
            let icon = icon.convert_to(icns::PixelFormat::RGBA);
            RgbaImage::from_raw(icon.width(), icon.height(), icon.data().to_vec())
        })
        .map(DynamicImage::from)
        .ok_or_else(|| "no icon could be decoded".into())
}

fn encode(image: DynamicImage, icc: Option<Vec<u8>>) -> Result<Vec<u8>> {
    // The webview takes seconds to decode large images with 16-bit samples,
    // which cannot be seen on the screen anyway.
    let image = if image.color().has_alpha() {
        DynamicImage::from(image.into_rgba8())
    } else if image.color().has_color() {
        DynamicImage::from(image.into_rgb8())
    } else {
        DynamicImage::from(image.into_luma8())
    };

    let mut png = Cursor::new(Vec::new());
    // The data stays on this machine, so compressing it only costs time.
    let mut encoder = PngEncoder::new_with_quality(
        &mut png,
        CompressionType::Uncompressed,
        FilterType::NoFilter,
    );
    if let Some(icc) = icc {
        // Without the profile, the image is shown as sRGB.
        let _ = encoder.set_icc_profile(icc);
    }
    encoder.write_image(
        image.as_bytes(),
        image.width(),
        image.height(),
        image.color().into(),
    )?;
    Ok(png.into_inner())
}
