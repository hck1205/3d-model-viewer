import { GarmentViewer } from '../sdk/index.js';
import { renderColorwayPicker } from './ui/colorway-picker.js';
import { bindReplayButton, fabricLabel, renderDrapeControls } from './ui/drape-controls.js';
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
  drapeControls: { fabrics: byId('fabrics'), replay: byId('replay-drape') },
};
const status = new StatusLine(byId('status'));

/** Shows what `load` puts in the viewer, then refreshes the UI that depends on it. */
async function showGarment(viewer, description, load) {
  status.show(`${description} 불러오는 중…`);
  try {
    await load();
    elements.emptyState.hidden = true;
    refreshGarmentUi(viewer);
    status.clear();
  } catch (error) {
    status.showError(error);
  }
}

/** Re-renders every control whose state depends on the shown garment. */
function refreshGarmentUi(viewer) {
  renderColorwayPicker(elements.colorways, viewer);
  renderDrapeControls(elements.drapeControls, viewer, (fabric) => showDrape(viewer, fabric));
}

function showDrape(viewer, fabric) {
  return showGarment(viewer, `${fabricLabel(fabric)} 드레이핑`, async () => viewer.loadDrapeDemo(fabric));
}

async function main() {
  const viewer = await GarmentViewer.create(elements.canvas, { onError: (error) => status.showError(error) });
  const openFile = (file) => showGarment(viewer, file.name, () => viewer.loadFile(file));

  refreshGarmentUi(viewer);
  bindFileInputs(elements.fileInputs, openFile);
  bindDropZone(elements.stage, openFile);
  bindViewControls(elements.viewControls, viewer);
  bindReplayButton(elements.drapeControls.replay, viewer);

  const query = new URLSearchParams(location.search);
  const modelUrl = query.get('model');
  const drapeFabric = query.get('drape');
  if (modelUrl) {
    await showGarment(viewer, modelUrl, () => viewer.loadUrl(modelUrl));
  } else if (drapeFabric) {
    await showDrape(viewer, drapeFabric);
  }
}

main().catch((error) => status.showError(error));
