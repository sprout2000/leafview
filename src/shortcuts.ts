import { type Action, runAction } from "./api";

const isMac = navigator.userAgent.includes("Macintosh");

/**
 * Returns the action for a key press.
 *
 * Windows and Linux have no menu, so every shortcut is handled here. On macOS
 * the ones in the menu usually do not reach the page; when they do, calling
 * preventDefault() keeps them from running twice.
 */
const findAction = (e: KeyboardEvent): Action | undefined => {
  const mod = isMac ? e.metaKey : e.ctrlKey;
  const key = e.key.length === 1 ? e.key.toLowerCase() : e.key;

  if (e.altKey || e.shiftKey) return undefined;

  if (mod) {
    switch (key) {
      case "o":
        return "open";
      case "t":
        return "toggle-dark-mode";
      case "i":
        return "about";
      case "m":
        return "minimize";
      case "w":
        return "close";
      case "ArrowRight":
        return "next";
      case "ArrowLeft":
        return "prev";
    }
  }

  // These use Ctrl on macOS, too.
  if (e.ctrlKey && !e.metaKey) {
    switch (key) {
      case "n":
        return "next";
      case "p":
        return "prev";
      case "g":
        return "toggle-grid";
    }
  }

  if (e.ctrlKey || e.metaKey) return undefined;

  switch (key) {
    case "j":
      return "next";
    case "k":
      return "prev";
    case "h":
      return "toggle-grid";
    case "Delete":
      return "remove";
    case "F11":
      return isMac ? undefined : "toggle-fullscreen";
  }
};

/** Keys with which the webview would reload the page. */
const isReload = (e: KeyboardEvent) =>
  e.key === "F5" || ((e.ctrlKey || e.metaKey) && e.key.toLowerCase() === "r");

export const setupShortcuts = () => {
  window.addEventListener("keydown", (e) => {
    const action = findAction(e);

    if (!action) {
      if (isReload(e)) e.preventDefault();
      return;
    }

    e.preventDefault();

    // Holding a key down browses images, but must not do anything else.
    if (e.repeat && action !== "next" && action !== "prev") return;
    runAction(action);
  });

  // LeafView has no context menu, including the one of the webview.
  window.addEventListener("contextmenu", (e) => e.preventDefault());
};
