import { memo, useLayoutEffect, useRef } from "react";

import { thumbnailUrl } from "./api";

import "./Grid.scss";

const getFileName = (filepath: string) => filepath.split(/[\\/]/).pop();

type Props = {
  url: string;
  imgList: string[];
  onClickBlank: () => void;
  onClickThumb: (
    e: React.MouseEvent<HTMLButtonElement, MouseEvent>,
    item: string,
  ) => void;
};

export const Grid = memo((props: Props) => {
  const currentRef = useRef<HTMLDivElement>(null);

  useLayoutEffect(() => {
    // Not smooth: a click during the animation would hit another image.
    currentRef.current?.scrollIntoView({ block: "center" });
  }, []);

  return (
    // biome-ignore lint/a11y/noStaticElementInteractions: clicking the background is only a mouse shortcut for closing the grid; keyboard users can use the shortcut (H / Ctrl+G).
    <div
      className="grid-content"
      role="presentation"
      onClick={props.onClickBlank}
    >
      <div className="thumb-container">
        {props.imgList.map((item) => (
          <div
            className="wrapper"
            key={item}
            ref={item === props.url ? currentRef : null}
          >
            <button
              type="button"
              className="thumb-button"
              onClick={(e) => props.onClickThumb(e, item)}
            >
              <img
                src={thumbnailUrl(item)}
                loading="lazy"
                alt={getFileName(item)}
                className={item === props.url ? "thumb current" : "thumb"}
                onDragStart={(e) => e.preventDefault()}
              />
            </button>
          </div>
        ))}
      </div>
    </div>
  );
});

Grid.displayName = "Grid";
