// Loads the wind images, one per forecast hour.

import { fetchWindMetadata, windImageUrl } from "./api";

/** Speeds in m/s for colour levels 0 and 255, the same for every hour. */
export const FRAME_RANGE: [number, number] = [-40, 40];

const frames = new Map<number, Promise<ImageData>>();

/** Each hour is loaded only once. */
export function loadFrame(run: string, hour: number): Promise<ImageData> {
  let frame = frames.get(hour);
  if (!frame) {
    frame = downloadFrame(run, hour);
    // Forget a failed download, so it can be tried again.
    frame.catch(() => frames.delete(hour));
    frames.set(hour, frame);
  }
  return frame;
}

async function downloadFrame(run: string, hour: number): Promise<ImageData> {
  const [metadata, response] = await Promise.all([
    fetchWindMetadata(run, hour),
    fetch(windImageUrl(run, hour)),
  ]);
  if (!response.ok) {
    throw new Error(`wind image for hour ${hour} answered ${response.status}`);
  }
  // The pixels are data, not a picture, so the browser must not adjust the colours.
  const bitmap = await createImageBitmap(await response.blob(), {
    colorSpaceConversion: "none",
    premultiplyAlpha: "none",
  });
  const frame = readPixels(bitmap);
  changeRange(frame.data, metadata.min, metadata.max);
  return frame;
}

function readPixels(bitmap: ImageBitmap): ImageData {
  const canvas = document.createElement("canvas");
  canvas.width = bitmap.width;
  canvas.height = bitmap.height;
  const context = canvas.getContext("2d", { willReadFrequently: true });
  if (!context) {
    throw new Error("this browser cannot read images");
  }
  context.drawImage(bitmap, 0, 0);
  return context.getImageData(0, 0, bitmap.width, bitmap.height);
}

/** Every image has its own min and max. This moves the pixels to the common range. */
export function changeRange(pixels: Uint8ClampedArray, min: number, max: number): void {
  const [newMin, newMax] = FRAME_RANGE;
  for (let i = 0; i < pixels.length; i += 4) {
    // Red is U and green is V. Values outside 0 to 255 stop at the limit by themselves.
    for (const channel of [i, i + 1]) {
      const wind = min + (pixels[channel] / 255) * (max - min);
      pixels[channel] = ((wind - newMin) / (newMax - newMin)) * 255;
    }
  }
}
