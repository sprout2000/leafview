import natsort from "natsort";

const compare = natsort({ insensitive: true });

/** Returns the images in natural order. */
export const sortImages = (images: string[]) => [...images].sort(compare);

/**
 * Returns the image that follows `current` in `list`.
 * Wraps around to the first image at the end of the list,
 * and falls back to the first image when `current` is not in the list.
 */
export const getNextImage = (list: string[], current: string) => {
  const index = list.indexOf(current);

  if (index === list.length - 1 || index === -1) return list[0];

  return list[index + 1];
};

/**
 * Returns the image that precedes `current` in `list`.
 * Wraps around to the last image at the start of the list,
 * and falls back to the first image when `current` is not in the list.
 */
export const getPrevImage = (list: string[], current: string) => {
  const index = list.indexOf(current);

  if (index === 0) return list[list.length - 1];
  if (index === -1) return list[0];

  return list[index - 1];
};

/**
 * Returns the image to show after `removed` was deleted, either with
 * "Move to Trash" or outside the app.
 * `list` is sorted (see sortImages) and no longer contains `removed`, so
 * the next image is the first one that sorts after it. Wraps around to the
 * first image.
 */
export const getImageAfterRemoval = (list: string[], removed: string) =>
  list.find((item) => compare(item, removed) > 0) ?? list[0];
