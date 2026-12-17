/** Thrown when the browser cannot provide WebGPU. */
export class WebGpuUnavailableError extends Error {
  constructor() {
    super('This browser does not support WebGPU. Please use a recent version of Chrome, Edge, Safari or Firefox.');
    this.name = 'WebGpuUnavailableError';
  }
}

/** Fails fast, with a user-facing message, before any engine work starts. */
export function assertWebGpuAvailable() {
  if (!('gpu' in navigator)) {
    throw new WebGpuUnavailableError();
  }
}
