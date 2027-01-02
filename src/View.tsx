import L from "leaflet";
import { memo, useEffect, useRef } from "react";

import { imageUrl } from "./api";

import "leaflet/dist/leaflet.css";
import "./View.scss";

/** The size of SVG images that do not specify theirs. */
const DEFAULT_SIZE = { width: 300, height: 150 };

/** Zoom level 0 is the whole image, and each level doubles the size. */
const ZOOM_STEP = 0.3;
const MAX_ZOOM = 6;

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
    maxZoom: MAX_ZOOM,
    crs: L.CRS.Simple,
    zoomDelta: ZOOM_STEP,
    zoomSnap: ZOOM_STEP,
    wheelPxPerZoomLevel: 360,
    doubleClickZoom: false,
    zoomControl: false,
    attributionControl: false,
    // The map is created again when the size changes (see show()).
    trackResize: false,
  }).setView(bounds.getCenter(), 0);

  const reset = () => map.setView(bounds.getCenter(), 0);
  map.on("dblclick", reset);
  map.on("keydown", (e) => {
    if (e.originalEvent.key === "0") reset();
  });

  // Leaflet also takes an <img>, which saves loading the image again.
  L.imageOverlay(img as unknown as string, bounds).addTo(map);

  // Leaflet handles the keys only after it has seen the focus.
  node.blur();
  node.focus();

  return map;
};

/** Zooms with a pinch on a trackpad, which Leaflet does not support there. */
const handlePinch = (
  node: HTMLElement,
  getMap: () => L.Map | undefined,
  signal: AbortSignal,
) => {
  let startZoom = 0;

  node.addEventListener(
    "gesturestart",
    (e) => {
      e.preventDefault();
      const map = getMap();
      if (!map) return;
      startZoom = map.getZoom();
      // Follow the fingers instead of moving in steps.
      map.options.zoomSnap = 0;
    },
    { signal },
  );
  node.addEventListener(
    "gesturechange",
    (e) => {
      e.preventDefault();
      const { scale, clientX, clientY } = e as GestureEvent;
      const level = Math.max(0, startZoom + Math.log2(scale));
      // The view fills the window, so the coordinates are the same.
      getMap()?.setZoomAround(
        L.point(clientX, clientY),
        Math.min(MAX_ZOOM, level),
        { animate: false },
      );
    },
    { signal },
  );
  node.addEventListener(
    "gestureend",
    (e) => {
      e.preventDefault();
      const map = getMap();
      if (map) map.options.zoomSnap = ZOOM_STEP;
    },
    { signal },
  );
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
  handlePinch(node, () => map, controller.signal);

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
