import { GarmentViewer } from '../../sdk/index.js';

const GARMENT_LABELS = { poncho: '판초', top: '민소매 상의' };
const FABRIC_LABELS = { silk: '실크', cotton: '면', denim: '데님' };

/** The demo shown when only one of garment and fabric is chosen. */
export const DEFAULT_DRAPE = { garment: 'top', fabric: 'cotton' };

/** Display name of a drape demo, e.g. "실크 민소매 상의". */
export function drapeLabel({ garment, fabric }) {
  return `${FABRIC_LABELS[fabric] ?? fabric} ${GARMENT_LABELS[garment] ?? garment}`;
}

/**
 * Toggle buttons for the drape garments and fabrics; the replay button is
 * enabled only while a drape demo is shown. Call again whenever the garment
 * changes. Choosing one keeps the other as shown (or the default).
 * @param {{ garments: HTMLElement, fabrics: HTMLElement, replay: HTMLButtonElement }} controls
 * @param {GarmentViewer} viewer
 * @param {(demo: { garment: string, fabric: string }) => void} onSelect
 */
export function renderDrapeControls({ garments, fabrics, replay }, viewer, onSelect) {
  const current = {
    garment: viewer.drapeGarment ?? DEFAULT_DRAPE.garment,
    fabric: viewer.drapeFabric ?? DEFAULT_DRAPE.fabric,
  };
  renderChoices(garments, GarmentViewer.drapeGarments, GARMENT_LABELS, viewer.drapeGarment, (garment) =>
    onSelect({ ...current, garment }),
  );
  renderChoices(fabrics, GarmentViewer.fabrics, FABRIC_LABELS, viewer.drapeFabric, (fabric) =>
    onSelect({ ...current, fabric }),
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

/** One toggle button per name in `container`; the `selected` one is pressed. */
function renderChoices(container, names, labels, selected, onSelect) {
  container.replaceChildren(
    ...names.map((name) => toggleButton(labels[name] ?? name, name === selected, () => onSelect(name))),
  );
}

function toggleButton(label, pressed, onSelect) {
  const button = document.createElement('button');
  button.className = 'colorway';
  button.textContent = label;
  button.setAttribute('aria-pressed', String(pressed));
  button.addEventListener('click', onSelect);
  return button;
}
