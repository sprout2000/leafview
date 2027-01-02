import { memo, useEffect, useRef } from "react";

import { imageUrl, isAnimated } from "./api";
import { fit, pan, type Size, type Viewport, zoomAt } from "./viewport";

import "./View.scss";

/** Zoom of one press of "+" or "-". */
const KEY_ZOOM = 2 ** 0.3;
/** Wheel movement that doubles the size. */
const WHEEL_PX_PER_DOUBLE = 360;
/** The same for a pinch on a trackpad, which sends small values. */
const PINCH_PX_PER_DOUBLE = 70;
/** WheelEvent.deltaMode: pixels, lines, pages. */
const WHEEL_UNIT = [1, 40, 800];
const PAN_STEP = 80;

/** The size of SVG images that do not specify theirs. */
const DEFAULT_SIZE: Size = { width: 300, height: 150 };

/** Not a standard event; only WebKit on macOS has it. */
type GestureEvent = UIEvent & {
  scale: number;
  clientX: number;
  clientY: number;
};

/**
 * Shows `img` in `node`, and lets the user pan and zoom it.
 *
 * The image is drawn on a canvas. As a canvas cannot play animations, `img`
 * itself is moved with CSS instead when `animated` is true.
 * Returns a function to clean up.
 */
const show = (node: HTMLElement, img: HTMLImageElement, animated: boolean) => {
  const image: Size =
    img.naturalWidth && img.naturalHeight
      ? { width: img.naturalWidth, height: img.naturalHeight }
      : DEFAULT_SIZE;
  const canvas = document.createElement("canvas");
  const context = canvas.getContext("2d");

  let area: Size = { width: node.clientWidth, height: node.clientHeight };
  let view: Viewport = fit(image, area);
  let frame = 0;

  const draw = () => {
    frame = 0;
    const width = image.width * view.scale;
    const height = image.height * view.scale;

    if (animated) {
      img.style.width = `${width}px`;
      img.style.height = `${height}px`;
      img.style.transform = `translate(${view.x}px, ${view.y}px)`;
      return;
    }

    if (!context) return;

    // Setting the size also clears the canvas.
    const ratio = window.devicePixelRatio;
    canvas.width = Math.round(area.width * ratio);
    canvas.height = Math.round(area.height * ratio);
    context.imageSmoothingQuality = "high";
    context.drawImage(
      img,
      Math.round(view.x * ratio),
      Math.round(view.y * ratio),
      Math.round(width * ratio),
      Math.round(height * ratio),
    );
  };

  const update = (next: Viewport) => {
    view = next;
    if (!frame) frame = requestAnimationFrame(draw);
  };

  const reset = () => update(fit(image, area));
  const zoom = (factor: number, px = area.width / 2, py = area.height / 2) =>
    update(zoomAt(view, factor, px, py, image, area));

  const controller = new AbortController();
  const { signal } = controller;

  node.addEventListener(
    "wheel",
    (e) => {
      e.preventDefault();
      const delta = e.deltaY * WHEEL_UNIT[e.deltaMode];
      const unit = e.ctrlKey ? PINCH_PX_PER_DOUBLE : WHEEL_PX_PER_DOUBLE;
      // At most double or half, as a notch with Ctrl is not a pinch.
      const level = Math.min(1, Math.max(-1, -delta / unit));
      zoom(2 ** level, e.clientX, e.clientY);
    },
    { signal, passive: false },
  );

  let gestureScale = 1;
  node.addEventListener(
    "gesturestart",
    (e) => {
      e.preventDefault();
      gestureScale = 1;
    },
    { signal },
  );
  node.addEventListener(
    "gesturechange",
    (e) => {
      e.preventDefault();
      const { scale, clientX, clientY } = e as GestureEvent;
      zoom(scale / gestureScale, clientX, clientY);
      gestureScale = scale;
    },
    { signal },
  );

  let last = { x: 0, y: 0 };
  node.addEventListener(
    "pointerdown",
    (e) => {
      if (e.button !== 0) return;
      node.setPointerCapture(e.pointerId);
      last = { x: e.clientX, y: e.clientY };
    },
    { signal },
  );
  node.addEventListener(
    "pointermove",
    (e) => {
      if (!node.hasPointerCapture(e.pointerId)) return;
      update(pan(view, e.clientX - last.x, e.clientY - last.y, image, area));
      last = { x: e.clientX, y: e.clientY };
    },
    { signal },
  );

  node.addEventListener("dblclick", reset, { signal });

  const move = (dx: number, dy: number) =>
    update(pan(view, dx * PAN_STEP, dy * PAN_STEP, image, area));

  const keys: Record<string, () => void> = {
    "+": () => zoom(KEY_ZOOM),
    "=": () => zoom(KEY_ZOOM),
    "-": () => zoom(1 / KEY_ZOOM),
    "0": reset,
    ArrowLeft: () => move(1, 0),
    ArrowRight: () => move(-1, 0),
    ArrowUp: () => move(0, 1),
    ArrowDown: () => move(0, -1),
  };
  window.addEventListener(
    "keydown",
    (e) => {
      if (e.ctrlKey || e.metaKey || e.altKey || !keys[e.key]) return;
      e.preventDefault();
      keys[e.key]();
    },
    { signal },
  );

  const resizeObserver = new ResizeObserver(() => {
    area = { width: node.clientWidth, height: node.clientHeight };
    view = fit(image, area);
    // Draw at once: waiting for the next frame would stretch the canvas.
    draw();
  });
  resizeObserver.observe(node);

  node.replaceChildren(animated ? img : canvas);
  draw();

  return () => {
    controller.abort();
    resizeObserver.disconnect();
    cancelAnimationFrame(frame);
  };
};

type Props = {
  url: string;
};

export const View = memo(({ url }: Props) => {
  const nodeRef = useRef<HTMLDivElement>(null);

  useEffect(() => {
    const node = nodeRef.current;
    if (!node || !url) {
      node?.replaceChildren();
      return;
    }

    let canceled = false;
    let cleanup: (() => void) | undefined;

    const load = async () => {
      const img = new Image();
      img.draggable = false;
      img.alt = "";
      img.src = imageUrl(url);

      // Until the image is ready, the previous one stays.
      try {
        const [animated] = await Promise.all([isAnimated(url), img.decode()]);
        if (!canceled) cleanup = show(node, img, animated);
      } catch (err) {
        console.error(err);
        // The file is broken. Do not leave the previous image under its name.
        if (!canceled) node.replaceChildren();
      }
    };
    load();

    return () => {
      canceled = true;
      cleanup?.();
    };
  }, [url]);

  return <div className={url ? "view" : "view init"} ref={nodeRef} />;
});

View.displayName = "View";
