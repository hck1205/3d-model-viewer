/** Beyond 2x the rendering cost grows faster than the visible gain. */
const MAX_PIXEL_RATIO = 2;

export function pixelRatio() {
  return Math.min(window.devicePixelRatio || 1, MAX_PIXEL_RATIO);
}

/**
 * Sizes the canvas' drawing buffer to its displayed size in device pixels.
 * @returns {{ width: number, height: number }}
 */
export function applyDisplaySize(canvas) {
  const width = Math.max(1, Math.round(canvas.clientWidth * pixelRatio()));
  const height = Math.max(1, Math.round(canvas.clientHeight * pixelRatio()));
  canvas.width = width;
  canvas.height = height;
  return { width, height };
}

/** Re-applies the display size whenever the canvas' layout size changes. */
export class CanvasSizer {
  #observer;

  /**
   * @param {HTMLCanvasElement} canvas
   * @param {(width: number, height: number) => void} onResize called with device pixels
   */
  constructor(canvas, onResize) {
    this.#observer = new ResizeObserver(() => {
      const { width, height } = applyDisplaySize(canvas);
      onResize(width, height);
    });
    this.#observer.observe(canvas);
  }

  disconnect() {
    this.#observer.disconnect();
  }
}
