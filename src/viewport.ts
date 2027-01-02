/** The size of an image or of the area where it is shown, in CSS pixels. */
export type Size = { width: number; height: number };

/** Where the image is drawn: its top left corner and the zoom ratio. */
export type Viewport = { x: number; y: number; scale: number };

const MAX_ZOOM = 64;

/**
 * Returns the zoom ratio that fits the image into the area. Images smaller
 * than the area are not enlarged.
 */
const getFitScale = (image: Size, area: Size) =>
  Math.min(1, area.width / image.width, area.height / image.height);

/** Centers a side shorter than the area, and leaves no gap beside others. */
const clampSide = (position: number, side: number, area: number) =>
  side <= area
    ? (area - side) / 2
    : Math.min(0, Math.max(area - side, position));

const clamp = (view: Viewport, image: Size, area: Size): Viewport => ({
  x: clampSide(view.x, image.width * view.scale, area.width),
  y: clampSide(view.y, image.height * view.scale, area.height),
  scale: view.scale,
});

/** The whole image, in the center. */
export const fit = (image: Size, area: Size): Viewport =>
  clamp({ x: 0, y: 0, scale: getFitScale(image, area) }, image, area);

export const pan = (
  view: Viewport,
  dx: number,
  dy: number,
  image: Size,
  area: Size,
) => clamp({ ...view, x: view.x + dx, y: view.y + dy }, image, area);

/** Zooms by `factor`, keeping the point (px, py) of the area in place. */
export const zoomAt = (
  view: Viewport,
  factor: number,
  px: number,
  py: number,
  image: Size,
  area: Size,
): Viewport => {
  const min = getFitScale(image, area);
  const scale = Math.min(min * MAX_ZOOM, Math.max(min, view.scale * factor));
  const ratio = scale / view.scale;

  return clamp(
    {
      x: px - (px - view.x) * ratio,
      y: py - (py - view.y) * ratio,
      scale,
    },
    image,
    area,
  );
};
