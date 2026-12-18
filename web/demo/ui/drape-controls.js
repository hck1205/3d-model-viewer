import { GarmentViewer } from '../../sdk/index.js';

const FABRIC_LABELS = { silk: '실크', cotton: '면', denim: '데님' };

/** Display name of a fabric. */
export function fabricLabel(fabric) {
  return FABRIC_LABELS[fabric] ?? fabric;
}

/**
 * Toggle buttons for the drape fabrics; the replay button is enabled only
 * while a drape demo is shown. Call again whenever the garment changes.
 * @param {{ fabrics: HTMLElement, replay: HTMLButtonElement }} controls
 * @param {GarmentViewer} viewer
 * @param {(fabric: string) => void} onSelect
 */
export function renderDrapeControls({ fabrics, replay }, viewer, onSelect) {
  fabrics.replaceChildren(
    ...GarmentViewer.fabrics.map((fabric) =>
      fabricButton(fabricLabel(fabric), viewer.drapeFabric === fabric, () => onSelect(fabric)),
    ),
  );
  replay.disabled = viewer.drapeFabric === undefined;
}

/**
 * @param {HTMLButtonElement} button
 * @param {GarmentViewer} viewer
 */
export function bindReplayButton(button, viewer) {
  button.addEventListener('click', () => viewer.restartDrape());
}

function fabricButton(label, pressed, onSelect) {
  const button = document.createElement('button');
  button.className = 'colorway';
  button.textContent = label;
  button.setAttribute('aria-pressed', String(pressed));
  button.addEventListener('click', onSelect);
  return button;
}
