//! Keeps thumbnails in memory, as the grid is opened again and again.

use std::{
    collections::HashMap,
    fs,
    path::{Path, PathBuf},
    sync::{LazyLock, Mutex},
    time::SystemTime,
};

use crate::{convert, sniff::Format};

/// About a thousand thumbnails or more.
const MAX_BYTES: usize = 200 * 1024 * 1024;

/// Changes when the file is overwritten.
type Stamp = (Option<SystemTime>, u64);

#[derive(Default)]
struct Cache {
    thumbnails: HashMap<PathBuf, (Stamp, Vec<u8>)>,
    bytes: usize,
}

static CACHE: LazyLock<Mutex<Cache>> = LazyLock::new(Mutex::default);

/// Returns the thumbnail as PNG, or None if the image cannot be decoded.
pub fn get(path: &Path, format: Format) -> Option<Vec<u8>> {
    let metadata = fs::metadata(path).ok()?;
    let stamp = (metadata.modified().ok(), metadata.len());

    if let Some((known, png)) = CACHE.lock().unwrap().thumbnails.get(path)
        && *known == stamp
    {
        return Some(png.clone());
    }

    let png = convert::to_thumbnail(path, format).ok()?;

    let mut cache = CACHE.lock().unwrap();
    if cache.bytes + png.len() > MAX_BYTES {
        *cache = Cache::default();
    }
    cache.bytes += png.len();
    let old = cache
        .thumbnails
        .insert(path.to_path_buf(), (stamp, png.clone()));
    cache.bytes -= old.map_or(0, |(_, png)| png.len());

    Some(png)
}
