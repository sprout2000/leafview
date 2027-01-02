import { getCurrentWebview } from "@tauri-apps/api/webview";
import { useCallback, useEffect, useEffectEvent, useState } from "react";

import {
  isImage,
  moveToTrash,
  readFolderOf,
  runAction,
  setCurrentImage,
  takePendingFile,
} from "./api";
import { Grid } from "./Grid";
import {
  getImageAfterRemoval,
  getNextImage,
  getPrevImage,
  sortImages,
} from "./imageUtils";
import { ToolBar } from "./ToolBar";
import { useTauriEvent } from "./useTauriEvent";
import { View } from "./View";

import "./App.scss";

const handleClickOpen = () => runAction("open");

export const App = () => {
  const [url, setUrl] = useState("");
  const [grid, setGrid] = useState(false);
  const [imgList, setImgList] = useState<string[]>([]);

  /**
   * Returns the sorted images in the folder of `filepath`.
   *
   * Goes back to the initial screen and resolves with undefined when the
   * folder has no images or cannot be read, or, with `mustInclude`, when
   * `filepath` is no longer in it.
   */
  const readImages = useCallback(
    async (filepath: string, mustInclude = false) => {
      const folder = await readFolderOf(filepath).catch(() => undefined);
      const images = folder?.images ?? [];

      if (images.length === 0 || (mustInclude && !images.includes(filepath))) {
        setUrl("");
        setGrid(false);
        setImgList([]);
        return undefined;
      }

      return sortImages(images);
    },
    [],
  );

  const handleNext = useCallback(async () => {
    if (!url) return;
    setGrid(false);

    const list = await readImages(url);
    if (list) setUrl(getNextImage(list, url));
  }, [url, readImages]);

  const handlePrev = useCallback(async () => {
    if (!url) return;
    setGrid(false);

    const list = await readImages(url);
    if (list) setUrl(getPrevImage(list, url));
  }, [url, readImages]);

  const handleRemove = useCallback(async () => {
    if (!url) return;

    const list = await readImages(url, true);
    if (!list) return;

    try {
      await moveToTrash(url);
    } catch (err) {
      console.error(err);
      return;
    }

    const newList = await readImages(url);
    if (!newList) return;

    setImgList(newList);
    setUrl(getImageAfterRemoval(newList, url));
  }, [url, readImages]);

  const handleToggleGrid = useCallback(async () => {
    if (!url) return;

    const list = await readImages(url, true);
    if (!list) return;

    setImgList(list);
    setGrid(!grid);
  }, [grid, url, readImages]);

  const handleClickThumb = async (
    e: React.MouseEvent<HTMLButtonElement, MouseEvent>,
    item: string,
  ) => {
    // not to emit onClickBlank()
    e.stopPropagation();

    const list = await readImages(item, true);
    if (!list) return;

    setUrl(item);
    setGrid(false);
  };

  const handleClickBlank = async () => {
    const list = await readImages(url, true);
    if (list) setGrid(false);
  };

  // A file was chosen in the dialog, or opened from the OS.
  const handleOpen = useCallback(async () => {
    const filepath = await takePendingFile();
    if (!filepath) return;

    setGrid(false);
    setUrl(filepath);
  }, []);

  // Files in the folder were added, removed or renamed outside the app.
  const handleDirChanged = async (changedDir: string) => {
    if (!url) return;

    const folder = await readFolderOf(url).catch(() => undefined);
    // Ignore events from the folder watched before moving to another one.
    if (folder && folder.dir !== changedDir) return;

    const list = await readImages(url);
    if (!list) return;

    // Keep the thumbnails in sync with the folder.
    setImgList(list);

    // The current image was removed: show the next one.
    if (!list.includes(url)) {
      setUrl(getImageAfterRemoval(list, url));
    }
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
    <div className={grid ? "container grid" : "container"}>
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
