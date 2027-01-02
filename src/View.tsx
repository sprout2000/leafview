import L from "leaflet";
import { memo, useEffect, useRef } from "react";

import { imageUrl } from "./api";

import "leaflet/dist/leaflet.css";
import "./View.scss";

/** The size of SVG images that do not specify theirs. */
const DEFAULT_SIZE = { width: 300, height: 150 };

/** Not a standard event; only WebKit on macOS has it. */
type GestureEvent = UIEvent & {
  scale: number;
  clientX: number;
  clientY: number;
};

/**
 * Returns the zoom ratio that fits an image (iw x ih) into
 * the viewport (w x h). Images smaller than the viewport are not enlarged.
 */
const getZoom = (iw: number, w: number, ih: number, h: number) =>
  Math.min(1, w / iw, h / ih);

const createMap = (node: HTMLElement, img: HTMLImageElement) => {
  const { width, height } =
    img.naturalWidth && img.naturalHeight
      ? { width: img.naturalWidth, height: img.naturalHeight }
      : DEFAULT_SIZE;
  const zoom = getZoom(width, node.clientWidth, height, node.clientHeight);
  const bounds = L.latLngBounds([height * zoom, 0], [0, width * zoom]);

  const map = L.map(node, {
    maxBounds: bounds,
    crs: L.CRS.Simple,
    zoomDelta: 0.3,
    zoomSnap: 0.3,
    wheelPxPerZoomLevel: 360,
    doubleClickZoom: false,
    zoomControl: false,
    attributionControl: false,
    // The map is created again when the size changes (see show()).
    trackResize: false,
  }).setView(bounds.getCenter(), 0);

  map.on("dblclick", () => map.setView(bounds.getCenter(), 0));
  map.on("keydown", (e) => {
    if (e.originalEvent.key === "0") map.setZoom(0);
  });

  // Leaflet also takes an <img>, which saves loading the image again.
  L.imageOverlay(img as unknown as string, bounds).addTo(map);

  // Leaflet handles the keys only after it has seen the focus.
  node.blur();
  node.focus();

  return map;
};

/**
 * Turns a pinch on a trackpad into wheel events, which Leaflet handles.
 * Chromium sends the same events by itself, but WebKit on macOS does not.
 */
const handlePinch = (node: HTMLElement, signal: AbortSignal) => {
  let lastScale = 1;

  const onGesture = (e: Event) => {
    e.preventDefault();
    const { type, scale, clientX, clientY } = e as GestureEvent;

    if (type === "gesturechange") {
      node.dispatchEvent(
        new WheelEvent("wheel", {
          bubbles: true,
          cancelable: true,
          ctrlKey: true,
          clientX,
          clientY,
          // The same amount as in Chromium.
          deltaY: -100 * Math.log(scale / lastScale),
        }),
      );
    }
    lastScale = type === "gesturechange" ? scale : 1;
  };

  for (const type of ["gesturestart", "gesturechange", "gestureend"]) {
    node.addEventListener(type, onGesture, { signal });
  }
};

/** Shows `img` in `node`. Returns a function to remove it. */
const show = (node: HTMLElement, img: HTMLImageElement) => {
  let map: L.Map | undefined;

  const remove = () => {
    map?.off();
    map?.remove();
    map = undefined;
  };

  // Also called once right after observe().
  const resizeObserver = new ResizeObserver(() => {
    remove();
    map = createMap(node, img);
  });
  resizeObserver.observe(node);

  const controller = new AbortController();
  handlePinch(node, controller.signal);

  return () => {
    controller.abort();
    resizeObserver.disconnect();
    remove();
  };
};

type Props = {
  url: string;
};

export const View = memo(({ url }: Props) => {
  const nodeRef = useRef<HTMLDivElement>(null);
  const removeRef = useRef<(() => void) | undefined>(undefined);

  useEffect(() => {
    const node = nodeRef.current;
    if (!node) return;

    let canceled = false;

    const replace = (img?: HTMLImageElement) => {
      if (canceled) return;
      removeRef.current?.();
      removeRef.current = img && show(node, img);
    };

    const load = async () => {
      if (!url) {
        replace();
        return;
      }

      const img = new Image();
      img.src = imageUrl(url);

      // Until the image is ready, the previous one stays.
      try {
        await img.decode();
        replace(img);
      } catch (err) {
        console.error(err);
        // The file is broken. Do not leave the previous image under its name.
        replace();
      }
    };
    load();

    return () => {
      canceled = true;
    };
  }, [url]);

  useEffect(
    () => () => {
      removeRef.current?.();
      removeRef.current = undefined;
    },
    [],
  );

  return <div className={url ? "view" : "view init"} ref={nodeRef} />;
});

View.displayName = "View";
