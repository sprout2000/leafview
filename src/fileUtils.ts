import fs from "node:fs";
import path from "node:path";
import natsort from "natsort";

/**
 * Prefix of files that should be ignored.
 * macOS: all dotfiles / other platforms: AppleDouble files ("._*").
 */
export const getDotfilesPrefix = (
  platform: NodeJS.Platform = process.platform,
) => (platform === "darwin" ? "." : "._");

export const isDotfile = (
  filepath: string,
  platform: NodeJS.Platform = process.platform,
) => path.basename(filepath).startsWith(getDotfilesPrefix(platform));

/**
 * Extensions of the image formats LeafView shows. All of them are decoded by
 * Chromium itself, so they work the same on every OS.
 * (AVIF since Chromium 85, JPEG XL since Chromium 155)
 */
export const IMAGE_EXTENSIONS = [
  "apng",
  "avif",
  "bmp",
  "gif",
  "ico",
  "jpe",
  "jpeg",
  "jpg",
  "jxl",
  "png",
  "svg",
  "webp",
];

/** Returns true if the file has the extension of a supported image format. */
export const checkmime = (filepath: string) =>
  IMAGE_EXTENSIONS.includes(path.extname(filepath).slice(1).toLowerCase());

/**
 * Returns the sorted absolute paths of the image files in `dir`,
 * excluding directories and dotfiles.
 */
export const readImageDir = async (
  dir: string,
  platform: NodeJS.Platform = process.platform,
) => {
  const dirents = await fs.promises.readdir(dir, { withFileTypes: true });

  return dirents
    .filter((dirent) => dirent.isFile())
    .filter(({ name }) => !isDotfile(name, platform))
    .map(({ name }) => path.resolve(dir, name))
    .filter((item) => checkmime(item))
    .sort(natsort({ insensitive: true }));
};

/**
 * Returns `dir` if it is an existing directory, otherwise `fallback`.
 * Used for the folder remembered from the last session, which may have been
 * moved or deleted since then.
 */
export const resolveExistingDir = (
  dir: string | undefined,
  fallback: string,
) => {
  if (!dir) return fallback;

  try {
    return fs.statSync(dir).isDirectory() ? dir : fallback;
  } catch {
    return fallback;
  }
};
