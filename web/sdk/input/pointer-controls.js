/** Wheel distance, in pixels, that counts as one zoom step. */
const PIXELS_PER_ZOOM_STEP = 100;

const MouseButton = Object.freeze({ PRIMARY: 0, MIDDLE: 1, SECONDARY: 2 });

/**
 * Maps pointer input on the canvas to camera gestures.
 *
 * Primary drag orbits; secondary/middle drag or Shift+primary drag pans;
 * the wheel zooms. Deltas are reported in device pixels, matching the
 * canvas drawing buffer.
 */
export class PointerControls {
  #canvas;
  #gestures;
  #getPixelRatio;
  #activeGesture = null;
  #lastPosition = null;
  #abort = new AbortController();

  /**
   * @param {HTMLCanvasElement} canvas
   * @param {{ orbit(dx: number, dy: number): void, pan(dx: number, dy: number): void, zoom(steps: number): void }} gestures
   * @param {() => number} getPixelRatio
   */
  constructor(canvas, gestures, getPixelRatio) {
    this.#canvas = canvas;
    this.#gestures = gestures;
    this.#getPixelRatio = getPixelRatio;
    this.#listen();
  }

  disconnect() {
    this.#abort.abort();
  }

  #listen() {
    const options = { signal: this.#abort.signal };
    this.#canvas.style.touchAction = 'none';
    this.#canvas.addEventListener('pointerdown', (event) => this.#onPointerDown(event), options);
    this.#canvas.addEventListener('pointermove', (event) => this.#onPointerMove(event), options);
    this.#canvas.addEventListener('pointerup', (event) => this.#onPointerUp(event), options);
    this.#canvas.addEventListener('pointercancel', (event) => this.#onPointerUp(event), options);
    this.#canvas.addEventListener('wheel', (event) => this.#onWheel(event), { ...options, passive: false });
    this.#canvas.addEventListener('contextmenu', (event) => event.preventDefault(), options);
  }

  #onPointerDown(event) {
    this.#activeGesture = gestureFor(event);
    if (!this.#activeGesture) return;
    this.#lastPosition = { x: event.clientX, y: event.clientY };
    this.#canvas.setPointerCapture(event.pointerId);
  }

  #onPointerMove(event) {
    if (!this.#activeGesture || !this.#lastPosition) return;
    const ratio = this.#getPixelRatio();
    const dx = (event.clientX - this.#lastPosition.x) * ratio;
    const dy = (event.clientY - this.#lastPosition.y) * ratio;
    this.#lastPosition = { x: event.clientX, y: event.clientY };
    this.#gestures[this.#activeGesture](dx, dy);
  }

  #onPointerUp(event) {
    this.#activeGesture = null;
    this.#lastPosition = null;
    if (this.#canvas.hasPointerCapture(event.pointerId)) {
      this.#canvas.releasePointerCapture(event.pointerId);
    }
  }

  #onWheel(event) {
    event.preventDefault();
    const pixels = event.deltaMode === WheelEvent.DOM_DELTA_PIXEL ? event.deltaY : event.deltaY * PIXELS_PER_ZOOM_STEP;
    // Scrolling up (negative delta) zooms in.
    this.#gestures.zoom(-pixels / PIXELS_PER_ZOOM_STEP);
  }
}

/** @returns {'orbit' | 'pan' | null} */
function gestureFor(event) {
  if (event.button === MouseButton.PRIMARY) return event.shiftKey ? 'pan' : 'orbit';
  if (event.button === MouseButton.MIDDLE || event.button === MouseButton.SECONDARY) return 'pan';
  return null;
}
