//! The images of a folder in natural order, and the way through them.

use std::{cmp::Ordering, io, path::Path, sync::LazyLock};

use icu_collator::{
    CollatorBorrowed, CollatorPreferences, options::CollatorOptions,
    preferences::CollationNumericOrdering,
};
use icu_locale_core::Locale;
use serde::Serialize;

use crate::files;

/// Compares text as the language of the OS does, and digits as numbers.
static COLLATOR: LazyLock<CollatorBorrowed<'static>> = LazyLock::new(|| {
    let locale = sys_locale::get_locale()
        .and_then(|locale| Locale::try_from_str(&locale).ok())
        .unwrap_or(Locale::UNKNOWN);
    let preferences = |locale: Locale| {
        let mut preferences = CollatorPreferences::from(locale);
        preferences.numeric_ordering = Some(CollationNumericOrdering::True);
        preferences
    };

    CollatorBorrowed::try_new(preferences(locale), CollatorOptions::default())
        .or_else(|_| {
            CollatorBorrowed::try_new(preferences(Locale::UNKNOWN), CollatorOptions::default())
        })
        .expect("the collation data is compiled in")
});

fn compare(a: &str, b: &str) -> Ordering {
    // Names that differ only in ways the collator ignores still need an order.
    COLLATOR.compare(a, b).then_with(|| a.cmp(b))
}

/// Returns the position of `image` or, as an error, where it would be.
///
/// macOS may give the name of a file in another Unicode normalization form
/// than the folder does. The collator sees no difference between the two.
fn find(images: &[String], image: &str) -> Result<usize, usize> {
    images
        .binary_search_by(|item| compare(item, image))
        .or_else(|index| {
            [index.checked_sub(1), Some(index)]
                .into_iter()
                .flatten()
                .find(|&i| {
                    images
                        .get(i)
                        .is_some_and(|item| COLLATOR.compare(item, image).is_eq())
                })
                .ok_or(index)
        })
}

#[derive(Debug, PartialEq, Serialize)]
pub struct Folder {
    /// Sorted, and never empty.
    images: Vec<String>,
    /// The image that was asked for or, if it is gone, the one after it.
    current: String,
}

impl Folder {
    /// Reads the folder of `image`. Returns None if there are no images.
    pub fn of(image: &Path) -> io::Result<Option<Self>> {
        let Some(dir) = image.parent() else {
            return Ok(None);
        };
        let images = files::read_image_dir(dir)?;
        Ok(Self::new(images, &image.to_string_lossy()))
    }

    fn new(mut images: Vec<String>, image: &str) -> Option<Self> {
        images.sort_by(|a, b| compare(a, b));
        let (Ok(index) | Err(index)) = find(&images, image);
        let current = images.get(index).or(images.first())?.clone();
        Some(Self { images, current })
    }

    /// Returns the image after `image`, which may be gone. Wraps around.
    pub fn next(&self, image: &str) -> &str {
        let index = match find(&self.images, image) {
            Ok(index) => index + 1,
            Err(index) => index,
        };
        self.images.get(index).unwrap_or(&self.images[0])
    }

    /// Returns the image before `image`, which may be gone. Wraps around.
    pub fn prev(&self, image: &str) -> &str {
        let (Ok(index) | Err(index)) = find(&self.images, image);
        let last = self.images.len() - 1;
        &self.images[index.checked_sub(1).unwrap_or(last)]
    }

    pub fn into_current(self) -> String {
        self.current
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn folder(image: &str) -> Folder {
        let images = ["/a/img10.png", "/a/IMG2.png", "/a/img1.png"];
        Folder::new(images.map(String::from).to_vec(), image).unwrap()
    }

    #[test]
    fn sorts_in_natural_order() {
        let folder = folder("/a/img1.png");
        assert_eq!(
            folder.images,
            ["/a/img1.png", "/a/IMG2.png", "/a/img10.png"]
        );
    }

    #[test]
    fn moves_and_wraps_around() {
        let folder = folder("/a/img1.png");
        assert_eq!(folder.next("/a/img1.png"), "/a/IMG2.png");
        assert_eq!(folder.next("/a/img10.png"), "/a/img1.png");
        assert_eq!(folder.prev("/a/img10.png"), "/a/IMG2.png");
        assert_eq!(folder.prev("/a/img1.png"), "/a/img10.png");
    }

    #[test]
    fn continues_from_a_removed_image() {
        assert_eq!(folder("/a/IMG2.png").current, "/a/IMG2.png");
        assert_eq!(folder("/a/img5.png").current, "/a/img10.png");
        assert_eq!(folder("/a/img11.png").current, "/a/img1.png");
        assert_eq!(folder("/a/img5.png").next("/a/img5.png"), "/a/img10.png");
        assert_eq!(folder("/a/img5.png").prev("/a/img5.png"), "/a/IMG2.png");
        assert_eq!(Folder::new(Vec::new(), "/a/img1.png"), None);
    }

    #[test]
    fn finds_names_in_another_normalization_form() {
        let (composed, decomposed) = ("/a/\u{304c}.png", "/a/\u{304b}\u{3099}.png");
        for (stored, given) in [(composed, decomposed), (decomposed, composed)] {
            let images = ["/a/1.png", stored, "/a/\u{3093}.png"];
            let folder = Folder::new(images.map(String::from).to_vec(), given).unwrap();
            assert_eq!(folder.current, stored);
            assert_eq!(folder.next(given), "/a/\u{3093}.png");
            assert_eq!(folder.prev(given), "/a/1.png");
        }
    }
}
