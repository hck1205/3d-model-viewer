import { GarmentViewer } from '../../sdk/index.js';

const GARMENT_LABELS = { poncho: '판초', top: '민소매 상의' };
const FABRIC_LABELS = { silk: '실크', cotton: '면', denim: '데님' };
const SOLVER_LABELS = { gpu: 'GPU 시뮬레이션', cpu: 'CPU 시뮬레이션' };

/** The demo shown when only one of garment and fabric is chosen. */
export const DEFAULT_DRAPE = { garment: 'top', fabric: 'cotton' };

/** Display name of a drape demo, e.g. "실크 민소매 상의". */
export function drapeLabel({ garment, fabric }) {
  return `${FABRIC_LABELS[fabric] ?? fabric} ${GARMENT_LABELS[garment] ?? garment}`;
}

/**
 * Toggle buttons for the drape garments, fabrics and cloth solvers; the
 * replay button is enabled only while a drape demo is shown. Call again
 * whenever the garment changes. Choosing a garment or fabric keeps the other
 * as shown (or the default); choosing a solver restarts the drape on it.
 * @param {{ garments: HTMLElement, fabrics: HTMLElement, solvers: HTMLElement, replay: HTMLButtonElement }} controls
 * @param {GarmentViewer} viewer
 * @param {(demo: { garment: string, fabric: string }) => void} onSelect
 */
export function renderDrapeControls({ garments, fabrics, solvers, replay }, viewer, onSelect) {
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
  renderChoices(solvers, GarmentViewer.clothSolvers, SOLVER_LABELS, viewer.clothSolver, (solver) => {
    viewer.setClothSolver(solver);
    renderDrapeControls({ garments, fabrics, solvers, replay }, viewer, onSelect);
  });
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
