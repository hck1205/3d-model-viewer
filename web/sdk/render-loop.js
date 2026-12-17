/**
 * On-demand animation loop.
 *
 * Frames are requested only while something changes. `renderFrame` returns
 * whether it needs another frame; any external change (input, resize, new
 * model) calls `invalidate()` to wake the loop. An idle viewer costs nothing.
 */
export class RenderLoop {
  #renderFrame;
  #onError;
  #pendingFrame = 0;
  #stopped = false;

  /**
   * @param {(timestampMs: number) => boolean} renderFrame
   * @param {(error: unknown) => void} onError
   */
  constructor(renderFrame, onError) {
    this.#renderFrame = renderFrame;
    this.#onError = onError;
  }

  invalidate() {
    if (this.#pendingFrame || this.#stopped) return;
    this.#pendingFrame = requestAnimationFrame((timestamp) => this.#tick(timestamp));
  }

  stop() {
    this.#stopped = true;
    cancelAnimationFrame(this.#pendingFrame);
    this.#pendingFrame = 0;
  }

  #tick(timestamp) {
    this.#pendingFrame = 0;
    try {
      if (this.#renderFrame(timestamp)) this.invalidate();
    } catch (error) {
      this.stop();
      this.#onError(error);
    }
  }
}
