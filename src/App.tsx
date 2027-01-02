import { getCurrentWebview } from "@tauri-apps/api/webview";
import { useCallback, useEffect, useEffectEvent, useState } from "react";

import {
  getNeighbor,
  isImage,
  moveToTrash,
  readFolder,
  runAction,
  setCurrentImage,
  takePendingFile,
} from "./api";
import { Grid } from "./Grid";
import { ToolBar } from "./ToolBar";
import { useTauriEvent } from "./useTauriEvent";
import { View } from "./View";

import "./App.scss";

const handleClickOpen = () => runAction("open");

export const App = () => {
  const [url, setUrl] = useState("");
  const [grid, setGrid] = useState(false);
  const [imgList, setImgList] = useState<string[]>([]);

  /** Shows the image, or goes back to the initial screen without one. */
  const show = useCallback((image: string | null) => {
    setUrl(image ?? "");
    if (!image) setGrid(false);
  }, []);

  const handleNext = useCallback(async () => {
    if (!url) return;
    setGrid(false);
    show(await getNeighbor(url, "next"));
  }, [url, show]);

  const handlePrev = useCallback(async () => {
    if (!url) return;
    setGrid(false);
    show(await getNeighbor(url, "prev"));
  }, [url, show]);

  /** Updates the grid, and the image if it is gone. */
  const refresh = useCallback(async () => {
    const folder = await readFolder(url);
    setImgList(folder?.images ?? []);
    // Otherwise, this would undo a move to another image in the meantime.
    if (folder?.current !== url) show(folder?.current ?? null);
    return folder !== null;
  }, [url, show]);

  const handleRemove = useCallback(async () => {
    if (!url) return;

    // The grid is updated by "dir-changed".
    try {
      show(await moveToTrash(url));
    } catch (err) {
      console.error(err);
    }
  }, [url, show]);

  const handleToggleGrid = useCallback(async () => {
    if (!url) return;

    if (grid) {
      setGrid(false);
    } else if (await refresh()) {
      setGrid(true);
    }
  }, [grid, url, refresh]);

  const handleClickThumb = (
    e: React.MouseEvent<HTMLButtonElement, MouseEvent>,
    item: string,
  ) => {
    // not to emit onClickBlank()
    e.stopPropagation();

    setUrl(item);
    setGrid(false);
  };

  const handleClickBlank = () => setGrid(false);

  // A file was chosen in the dialog, or opened from the OS.
  const handleOpen = useCallback(async () => {
    const filepath = await takePendingFile();
    if (!filepath) return;

    setGrid(false);
    setUrl(filepath);
  }, []);

  // Files in the folder were added, removed or renamed.
  const handleDirChanged = () => {
    if (url) refresh();
  };

  const handleDrop = useEffectEvent(async (filepath: string) => {
    if (grid) return;
    if (await isImage(filepath)) setUrl(filepath);
  });

  useEffect(() => {
    const unlisten = getCurrentWebview().onDragDropEvent(({ payload }) => {
      if (payload.type === "drop" && payload.paths.length > 0) {
        handleDrop(payload.paths[0]);
      }
    });
    return () => {
      unlisten.then((stop) => stop());
    };
  }, []);

  useEffect(() => {
    setCurrentImage(url);
  }, [url]);

  useTauriEvent("next", handleNext);
  useTauriEvent("prev", handlePrev);
  useTauriEvent("remove", handleRemove);
  useTauriEvent("toggle-grid", handleToggleGrid);
  useTauriEvent("open", handleOpen);
  useTauriEvent("dir-changed", handleDirChanged);

  // The file given on launch.
  useEffect(() => {
    handleOpen();
  }, [handleOpen]);

  return (
    // The key keeps the scroll position of the grid from affecting the image.
    <div
      key={grid ? "grid" : "view"}
      className={grid ? "container grid" : "container"}
    >
      {grid ? (
        <Grid
          url={url}
          imgList={imgList}
          onClickBlank={handleClickBlank}
          onClickThumb={handleClickThumb}
        />
      ) : (
        <>
          <ToolBar
            onPrev={handlePrev}
            onNext={handleNext}
            onRemove={handleRemove}
            onClickOpen={handleClickOpen}
            onToggleGrid={handleToggleGrid}
          />
          <View url={url} />
        </>
      )}
    </div>
  );
};
