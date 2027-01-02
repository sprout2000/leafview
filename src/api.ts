import { convertFileSrc, invoke } from "@tauri-apps/api/core";

/** The names of `Action` in src-tauri/src/actions.rs. */
export type Action =
  | "open"
  | "next"
  | "prev"
  | "remove"
  | "toggle-grid"
  | "toggle-dark-mode"
  | "toggle-fullscreen"
  | "minimize"
  | "close"
  | "about";

/** See src-tauri/src/folder.rs. */
type Folder = { images: string[]; current: string };

export const runAction = (action: Action) =>
  invoke<void>("run_action", { action });

export const getMessages = () => invoke<Record<string, string>>("messages");

export const takePendingFile = () => invoke<string | null>("take_pending_file");

export const isImage = (path: string) => invoke<boolean>("is_image", { path });

export const isAnimated = (path: string) =>
  invoke<boolean>("is_animated", { path });

/** Resolves with null when the folder has no images or cannot be read. */
export const readFolder = (path: string) =>
  invoke<Folder | null>("read_folder", { path });

/** Resolves with null as readFolder does. */
export const getNeighbor = (path: string, direction: "next" | "prev") =>
  invoke<string | null>("neighbor", { path, direction });

/** Resolves with the image to show next, or null when there is none. */
export const moveToTrash = (path: string) =>
  invoke<string | null>("move_to_trash", { path });

export const setCurrentImage = (path: string) =>
  invoke<void>("set_current_image", { path });

/** The URL of an image, served by src-tauri/src/protocol.rs. */
export const imageUrl = (path: string) => convertFileSrc(path, "image");

/** The URL of a small, still version of the image. */
export const thumbnailUrl = (path: string) => `${imageUrl(path)}?thumb`;
