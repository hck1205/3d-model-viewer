import initEngine, { DrapeViewer } from '../pkg/drape_web.js';
import { CanvasSizer, applyDisplaySize, pixelRatio } from './canvas-sizer.js';
import { PointerControls } from './input/pointer-controls.js';
import { RenderLoop } from './render-loop.js';
import { assertWebGpuAvailable } from './webgpu-support.js';

/**
 * Embeddable garment viewer.
 *
 * @example
 * const viewer = await GarmentViewer.create(document.querySelector('canvas'));
 * await viewer.loadUrl('/models/jacket.glb');
 * viewer.setColorway(0);
 */
export class GarmentViewer {
  #engine;
  #sizer;
  #controls;
  #loop;

  /** @param {HTMLCanvasElement} canvas */
  static async create(canvas, { onError = console.error } = {}) {
    assertWebGpuAvailable();
    await initEngine();
    applyDisplaySize(canvas);
    const engine = await DrapeViewer.create(canvas);
    return new GarmentViewer(canvas, engine, onError);
  }

  /** Use {@link GarmentViewer.create}. */
  constructor(canvas, engine, onError) {
    this.#engine = engine;
    this.#loop = new RenderLoop((timestamp) => this.#engine.render(timestamp), onError);
    this.#sizer = new CanvasSizer(canvas, (width, height) => {
      this.#engine.resize(width, height);
      this.#loop.invalidate();
    });
    this.#controls = new PointerControls(canvas, this.#interactive(), pixelRatio);
    this.#loop.invalidate();
  }

  /** Loads a binary glTF garment from a URL. */
  async loadUrl(url) {
    const response = await fetch(url);
    if (!response.ok) throw new Error(`failed to fetch ${url}: ${response.status} ${response.statusText}`);
    this.loadBytes(new Uint8Array(await response.arrayBuffer()));
  }

  /** Loads a binary glTF garment from a `File` (e.g. drag and drop). */
  async loadFile(file) {
    this.loadBytes(new Uint8Array(await file.arrayBuffer()));
  }

  /** @param {Uint8Array} bytes contents of a `.glb` file */
  loadBytes(bytes) {
    this.#engine.loadGlb(bytes);
    this.#loop.invalidate();
  }

  /** @returns {string[]} */
  get colorways() {
    return this.#engine.colorways();
  }

  /** @returns {number | undefined} */
  get activeColorway() {
    return this.#engine.activeColorway();
  }

  /** @param {number | undefined} index colorway index, or `undefined` for the defaults */
  setColorway(index) {
    this.#engine.setColorway(index);
    this.#loop.invalidate();
  }

  setTurntable(enabled) {
    this.#engine.setTurntable(enabled);
    this.#loop.invalidate();
  }

  setExposure(exposure) {
    this.#engine.setExposure(exposure);
    this.#loop.invalidate();
  }

  frameGarment() {
    this.#engine.frameGarment();
    this.#loop.invalidate();
  }

  /** Releases the GPU, listeners and the animation loop. */
  dispose() {
    this.#loop.stop();
    this.#controls.disconnect();
    this.#sizer.disconnect();
    this.#engine.free();
  }

  /** Camera gestures that also wake the render loop. */
  #interactive() {
    const wake = (action) => (...args) => {
      action(...args);
      this.#loop.invalidate();
    };
    return {
      orbit: wake((dx, dy) => this.#engine.orbit(dx, dy)),
      pan: wake((dx, dy) => this.#engine.pan(dx, dy)),
      zoom: wake((steps) => this.#engine.zoom(steps)),
    };
  }
}
