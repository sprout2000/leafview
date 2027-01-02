//! Recognizes images by their content, not by their extension.

use std::{
    fs::File,
    io::{self, Read, Seek, SeekFrom},
    path::Path,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Format {
    Avif,
    Bmp,
    Gif,
    Heic,
    Icns,
    Ico,
    Jpeg,
    Jxl,
    Png,
    Svg,
    Tiff,
    Webp,
}

impl Format {
    pub fn mime(self) -> &'static str {
        match self {
            Self::Avif => "image/avif",
            Self::Bmp => "image/bmp",
            Self::Gif => "image/gif",
            Self::Heic => "image/heic",
            Self::Icns => "image/icns",
            Self::Ico => "image/x-icon",
            Self::Jpeg => "image/jpeg",
            Self::Jxl => "image/jxl",
            Self::Png => "image/png",
            Self::Svg => "image/svg+xml",
            Self::Tiff => "image/tiff",
            Self::Webp => "image/webp",
        }
    }
}

const HEAD_LEN: u64 = 4 * 1024;
/// A root element can come after long comments or a DTD.
const SVG_HEAD_LEN: u64 = 256 * 1024;

/// Camera RAW files that start with the TIFF signature. They cannot be told
/// from TIFF images by the signature, and are not supported.
const TIFF_BASED_RAW: &[&str] = &[
    "3fr", "arw", "cr2", "dcr", "dng", "erf", "fff", "iiq", "k25", "kdc", "mef", "mos", "nef",
    "nrw", "pef", "sr2", "srf", "srw",
];

/// Returns the format of the image file, or None if LeafView cannot show it.
pub fn sniff_file(path: &Path) -> io::Result<Option<Format>> {
    let mut file = File::open(path)?;
    let mut head = Vec::new();
    file.by_ref().take(HEAD_LEN).read_to_end(&mut head)?;

    let mut format = sniff(&head);
    if format.is_none() && head.len() as u64 == HEAD_LEN && looks_like_markup(&head) {
        file.by_ref()
            .take(SVG_HEAD_LEN - HEAD_LEN)
            .read_to_end(&mut head)?;
        format = sniff(&head);
    }

    Ok(format.filter(|format| match format {
        Format::Tiff => !has_extension(path, TIFF_BASED_RAW),
        // Only WKWebView can decode HEIC.
        Format::Heic => cfg!(target_os = "macos"),
        _ => true,
    }))
}

fn has_extension(path: &Path, extensions: &[&str]) -> bool {
    path.extension()
        .and_then(|ext| ext.to_str())
        .is_some_and(|ext| extensions.iter().any(|e| e.eq_ignore_ascii_case(ext)))
}

pub fn sniff(head: &[u8]) -> Option<Format> {
    let at = |offset: usize, signature: &[u8]| {
        head.get(offset..)
            .is_some_and(|rest| rest.starts_with(signature))
    };

    if at(0, b"\x89PNG\r\n\x1a\n") {
        Some(Format::Png)
    } else if at(0, b"\xff\xd8\xff") {
        Some(Format::Jpeg)
    } else if at(0, b"GIF87a") || at(0, b"GIF89a") {
        Some(Format::Gif)
    } else if at(0, b"RIFF") && at(8, b"WEBP") {
        Some(Format::Webp)
    } else if at(0, b"II*\0") || at(0, b"MM\0*") || at(0, b"II+\0") || at(0, b"MM\0+") {
        Some(Format::Tiff)
    } else if at(0, b"\0\0\0\x0cJXL \r\n\x87\n") || at(0, b"\xff\x0a") {
        Some(Format::Jxl)
    } else if at(0, b"icns") {
        Some(Format::Icns)
    } else if is_bmp(head) {
        Some(Format::Bmp)
    } else if is_ico(head) {
        Some(Format::Ico)
    } else if at(4, b"ftyp") {
        sniff_heif(head)
    } else if is_svg(head) {
        Some(Format::Svg)
    } else {
        None
    }
}

/// "BM" alone is too short to be a reliable signature, so the size of the
/// info header is checked as well.
fn is_bmp(head: &[u8]) -> bool {
    head.starts_with(b"BM")
        && head.get(14..18).is_some_and(|size| {
            let size = u32::from_le_bytes(size.try_into().unwrap());
            matches!(size, 12 | 16 | 40 | 52 | 56 | 64 | 108 | 124)
        })
}

/// Checks the first entry too, as the signature consists mostly of zeros.
fn is_ico(head: &[u8]) -> bool {
    head.starts_with(&[0, 0, 1, 0])
        && head.len() >= 22
        && head[4..6] != [0, 0]
        && head[9] == 0
        && head[14..18] != [0, 0, 0, 0]
}

fn sniff_heif(head: &[u8]) -> Option<Format> {
    let size = u32::from_be_bytes(head.get(0..4)?.try_into().ok()?) as usize;
    let end = size.min(head.len());
    let major = head.get(8..12)?;
    let compatible = head.get(16..end).unwrap_or_default();
    let has = |brands: &[&[u8]]| {
        brands.contains(&major)
            || compatible
                .as_chunks::<4>()
                .0
                .iter()
                .any(|b| brands.contains(&b.as_slice()))
    };

    if has(&[b"avif", b"avis"]) {
        Some(Format::Avif)
    } else if has(&[b"heic", b"heix", b"heim", b"heis", b"hevc", b"hevx"]) {
        Some(Format::Heic)
    } else {
        None
    }
}

fn skip_bom(head: &[u8]) -> &[u8] {
    head.strip_prefix(b"\xef\xbb\xbf").unwrap_or(head)
}

fn looks_like_markup(head: &[u8]) -> bool {
    skip_bom(head).trim_ascii_start().starts_with(b"<")
}

/// Returns true if the root element of the document is <svg>.
fn is_svg(head: &[u8]) -> bool {
    let mut rest = skip_bom(head).trim_ascii_start();

    loop {
        let end = if rest.starts_with(b"<?") {
            find(rest, b"?>")
        } else if rest.starts_with(b"<!--") {
            find(rest, b"-->")
        } else if rest.starts_with(b"<!") {
            // A DOCTYPE may have an internal subset: <!DOCTYPE svg [ ... ]>
            let close = find(rest, b">");
            match rest.iter().position(|&b| b == b'[') {
                Some(open) if close.is_some_and(|close| open < close) => find(&rest[open..], b"]")
                    .and_then(|subset| {
                        let from = open + subset;
                        find(&rest[from..], b">").map(|close| from + close)
                    }),
                _ => close,
            }
        } else {
            break;
        };

        match end {
            Some(end) => rest = rest[end..].trim_ascii_start(),
            None => return false,
        }
    }

    let Some(tag) = rest.strip_prefix(b"<") else {
        return false;
    };
    let name = tag
        .split(|b| b.is_ascii_whitespace() || matches!(b, b'>' | b'/'))
        .next()
        .unwrap_or_default();

    name == b"svg" || name.ends_with(b":svg")
}

/// Returns the position just after the first `needle`.
fn find(haystack: &[u8], needle: &[u8]) -> Option<usize> {
    haystack
        .windows(needle.len())
        .position(|window| window == needle)
        .map(|position| position + needle.len())
}

/// Returns true if the image moves. A canvas would show only its first frame.
pub fn is_animated(path: &Path, format: Format) -> io::Result<bool> {
    match format {
        Format::Gif => is_animated_gif(&std::fs::read(path)?).map_or(Ok(false), Ok),
        Format::Png => is_animated_png(&mut File::open(path)?),
        Format::Webp => {
            let mut head = Vec::new();
            File::open(path)?.take(21).read_to_end(&mut head)?;
            // The animation flag of the extended file format header.
            Ok(head.get(12..16) == Some(b"VP8X") && head.get(20).is_some_and(|f| f & 0x02 != 0))
        }
        // AVIF is converted to a still image on Linux.
        Format::Avif if !cfg!(target_os = "linux") => {
            let mut head = Vec::new();
            File::open(path)?.take(12).read_to_end(&mut head)?;
            Ok(head.get(8..12) == Some(b"avis"))
        }
        Format::Svg => {
            let svg = std::fs::read(path)?;
            Ok(["<animate", "<set ", "@keyframes"]
                .iter()
                .any(|s| find(&svg, s.as_bytes()).is_some()))
        }
        _ => Ok(false),
    }
}

/// Walks the chunks up to the image data, looking for "acTL".
fn is_animated_png(file: &mut File) -> io::Result<bool> {
    file.seek(SeekFrom::Start(8))?;
    let mut header = [0; 8];

    while file.read_exact(&mut header).is_ok() {
        match &header[4..] {
            b"acTL" => return Ok(true),
            b"IDAT" | b"IEND" => break,
            _ => {}
        }
        let len = u32::from_be_bytes(header[..4].try_into().unwrap());
        file.seek(SeekFrom::Current(i64::from(len) + 4))?;
    }

    Ok(false)
}

/// Returns Some(true) if the GIF has two or more frames, None if it is broken.
fn is_animated_gif(gif: &[u8]) -> Option<bool> {
    let table_len = |flags: u8| {
        if flags & 0x80 == 0 {
            0
        } else {
            3 << ((flags & 0x07) + 1)
        }
    };
    let skip_sub_blocks = |mut pos: usize| {
        loop {
            match *gif.get(pos)? {
                0 => return Some(pos + 1),
                len => pos += usize::from(len) + 1,
            }
        }
    };

    let mut frames = 0;
    let mut pos = 13 + table_len(*gif.get(10)?);

    loop {
        match *gif.get(pos)? {
            0x21 => pos = skip_sub_blocks(pos + 2)?,
            0x2c => {
                frames += 1;
                if frames > 1 {
                    return Some(true);
                }
                let data = pos + 10 + table_len(*gif.get(pos + 9)?);
                pos = skip_sub_blocks(data + 1)?;
            }
            _ => return Some(false),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn recognizes_signatures() {
        assert_eq!(sniff(b"\x89PNG\r\n\x1a\n...."), Some(Format::Png));
        assert_eq!(sniff(b"\xff\xd8\xff\xe0"), Some(Format::Jpeg));
        assert_eq!(sniff(b"GIF89a"), Some(Format::Gif));
        assert_eq!(sniff(b"RIFF\0\0\0\0WEBPVP8 "), Some(Format::Webp));
        assert_eq!(sniff(b"RIFF\0\0\0\0WAVEfmt "), None);
        assert_eq!(sniff(b"II*\0"), Some(Format::Tiff));
        assert_eq!(sniff(b"\xff\x0a\0"), Some(Format::Jxl));
        assert_eq!(sniff(b"icns\0\0\0\x08"), Some(Format::Icns));
        assert_eq!(sniff(b"BMW is not a bitmap image"), None);
        assert_eq!(sniff(b""), None);
    }

    #[test]
    fn recognizes_heif_brands() {
        let avif = b"\0\0\0\x1cftypmif1\0\0\0\0mif1avifmiaf";
        assert_eq!(sniff(avif), Some(Format::Avif));
        let heic = b"\0\0\0\x18ftypheic\0\0\0\0mif1heic";
        assert_eq!(sniff(heic), Some(Format::Heic));
        let mp4 = b"\0\0\0\x18ftypisom\0\0\0\0isommp42";
        assert_eq!(sniff(mp4), None);
    }

    #[test]
    fn recognizes_svg_by_root_element() {
        for svg in [
            "<svg xmlns='http://www.w3.org/2000/svg'/>",
            "\u{feff}<?xml version='1.0'?>\n<!-- <html> -->\n<svg>",
            "<!DOCTYPE svg [ <!ENTITY a 'b'> <!ENTITY c 'd'> ]>\n<svg:svg>",
            "<!DOCTYPE svg PUBLIC '-//W3C//DTD SVG 1.1//EN' 'x.dtd'><svg\n>",
        ] {
            assert_eq!(sniff(svg.as_bytes()), Some(Format::Svg), "{svg}");
        }
        for other in ["<html><svg></svg></html>", "<svgx>", "<!-- <svg>", "svg"] {
            assert_eq!(sniff(other.as_bytes()), None, "{other}");
        }
    }

    #[test]
    fn counts_gif_frames() {
        let header = b"GIF89a\x01\0\x01\0\0\0\0";
        let frame = b"\x2c\0\0\0\0\x01\0\x01\0\0\x02\x02\x44\x01\0";
        let still = [&header[..], frame, b"\x3b"].concat();
        let moving = [&header[..], frame, frame, b"\x3b"].concat();
        assert_eq!(is_animated_gif(&still), Some(false));
        assert_eq!(is_animated_gif(&moving), Some(true));
        assert_eq!(is_animated_gif(&still[..20]), None);
    }
}
