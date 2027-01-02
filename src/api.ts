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

type Folder = { dir: string; images: string[] };

export const runAction = (action: Action) =>
  invoke<void>("run_action", { action });

export const getMessages = () => invoke<Record<string, string>>("messages");

export const takePendingFile = () => invoke<string | null>("take_pending_file");

export const isImage = (path: string) => invoke<boolean>("is_image", { path });

export const isAnimated = (path: string) =>
  invoke<boolean>("is_animated", { path });

/** Rejects when the folder cannot be read. The images are not sorted. */
export const readFolderOf = (path: string) =>
  invoke<Folder>("read_folder_of", { path });

export const moveToTrash = (path: string) =>
  invoke<void>("move_to_trash", { path });

export const setCurrentImage = (path: string) =>
  invoke<void>("set_current_image", { path });

/** The URL of an image, served by src-tauri/src/protocol.rs. */
export const imageUrl = (path: string) => convertFileSrc(path, "image");

/** May be smaller than the image, when it has to be converted. */
export const thumbnailUrl = (path: string) => `${imageUrl(path)}?thumb`;
