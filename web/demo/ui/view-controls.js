/**
 * Wires the turntable toggle, exposure slider and framing button.
 * @param {{ turntable: HTMLInputElement, exposure: HTMLInputElement, frame: HTMLButtonElement }} controls
 * @param {import('../../sdk/index.js').GarmentViewer} viewer
 */
export function bindViewControls({ turntable, exposure, frame }, viewer) {
  turntable.addEventListener('change', () => viewer.setTurntable(turntable.checked));
  exposure.addEventListener('input', () => viewer.setExposure(Number(exposure.value)));
  frame.addEventListener('click', () => viewer.frameGarment());
}
