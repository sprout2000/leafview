use std::{
    collections::HashMap,
    fs::{self, Metadata},
    io,
    path::{Path, PathBuf},
    sync::{LazyLock, Mutex},
    time::SystemTime,
};

use crate::sniff::{self, Format};

/// Files that should be ignored.
/// macOS: all dotfiles / other platforms: AppleDouble files ("._*").
fn is_dotfile(path: &Path) -> bool {
    let prefix = if cfg!(target_os = "macos") { "." } else { "._" };
    path.file_name()
        .is_some_and(|name| name.to_string_lossy().starts_with(prefix))
}

struct Known {
    modified: Option<SystemTime>,
    len: u64,
    format: Option<Format>,
}

/// The formats of the files in the current folder. The folder is listed
/// whenever the image changes, and this saves opening every file each time.
static KNOWN: LazyLock<Mutex<HashMap<PathBuf, Known>>> = LazyLock::new(Mutex::default);

fn format_with_metadata(path: &Path, metadata: &Metadata) -> Option<Format> {
    if !metadata.is_file() || is_dotfile(path) {
        return None;
    }

    let modified = metadata.modified().ok();
    let len = metadata.len();

    if let Some(known) = KNOWN.lock().unwrap().get(path)
        && known.modified == modified
        && known.len == len
    {
        return known.format;
    }

    // Do not remember errors: the file may be readable next time.
    let format = sniff::sniff_file(path).ok()?;
    let known = Known {
        modified,
        len,
        format,
    };
    KNOWN.lock().unwrap().insert(path.to_path_buf(), known);
    format
}

/// Returns the format of an image LeafView can show, otherwise None.
pub fn format_of(path: &Path) -> Option<Format> {
    format_with_metadata(path, &fs::metadata(path).ok()?)
}

/// Returns the absolute paths of the images in `dir`, in no particular order.
pub fn read_image_dir(dir: &Path) -> io::Result<Vec<String>> {
    KNOWN
        .lock()
        .unwrap()
        .retain(|path, _| path.parent() == Some(dir));

    Ok(fs::read_dir(dir)?
        .flatten()
        .map(|entry| entry.path())
        // Follows symbolic links, unlike DirEntry::metadata().
        .filter(|path| format_of(path).is_some())
        .filter_map(|path| path.into_os_string().into_string().ok())
        .collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lists_images_by_content() {
        let dir = std::env::temp_dir().join(format!("leafview-files-{}", std::process::id()));
        fs::create_dir_all(dir.join("folder.png")).unwrap();
        fs::write(dir.join("image.txt"), b"GIF89a").unwrap();
        fs::write(dir.join("text.png"), b"hello").unwrap();
        fs::write(dir.join("._image.gif"), b"GIF89a").unwrap();
        fs::write(dir.join("photo.NEF"), b"MM\0*").unwrap();

        let list = || read_image_dir(&dir).unwrap();
        let image = dir.join("image.txt").to_str().unwrap().to_string();
        assert_eq!(list(), [image]);

        // A file that becomes an image is noticed.
        fs::write(dir.join("text.png"), b"GIF89a, not text").unwrap();
        assert_eq!(list().len(), 2);

        fs::remove_dir_all(&dir).unwrap();
        assert!(read_image_dir(&dir).is_err());
    }
}
