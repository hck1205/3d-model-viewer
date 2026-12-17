import { GarmentViewer } from '../sdk/index.js';
import { renderColorwayPicker } from './ui/colorway-picker.js';
import { bindDropZone, bindFileInputs } from './ui/file-sources.js';
import { StatusLine } from './ui/status.js';
import { bindViewControls } from './ui/view-controls.js';

const byId = (id) => document.getElementById(id);

const elements = {
  stage: byId('stage'),
  canvas: byId('viewport'),
  emptyState: byId('empty-state'),
  colorways: byId('colorways'),
  fileInputs: [byId('file-input'), byId('file-input-panel')],
  viewControls: { turntable: byId('turntable'), exposure: byId('exposure'), frame: byId('frame') },
};
const status = new StatusLine(byId('status'));

/** Loads a garment through `load`, then refreshes the UI that depends on it. */
async function showGarment(viewer, description, load) {
  status.show(`${description} 불러오는 중…`);
  try {
    await load();
    elements.emptyState.hidden = true;
    renderColorwayPicker(elements.colorways, viewer);
    status.clear();
  } catch (error) {
    status.showError(error);
  }
}

async function main() {
  const viewer = await GarmentViewer.create(elements.canvas, { onError: (error) => status.showError(error) });
  const openFile = (file) => showGarment(viewer, file.name, () => viewer.loadFile(file));

  renderColorwayPicker(elements.colorways, viewer);
  bindFileInputs(elements.fileInputs, openFile);
  bindDropZone(elements.stage, openFile);
  bindViewControls(elements.viewControls, viewer);

  const modelUrl = new URLSearchParams(location.search).get('model');
  if (modelUrl) {
    await showGarment(viewer, modelUrl, () => viewer.loadUrl(modelUrl));
  }
}

main().catch((error) => status.showError(error));
