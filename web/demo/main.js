import { GarmentViewer } from '../sdk/index.js';

const elements = {
  stage: document.getElementById('stage'),
  canvas: document.getElementById('viewport'),
  emptyState: document.getElementById('empty-state'),
  status: document.getElementById('status'),
  colorways: document.getElementById('colorways'),
  turntable: document.getElementById('turntable'),
  exposure: document.getElementById('exposure'),
  frame: document.getElementById('frame'),
  fileInputs: [document.getElementById('file-input'), document.getElementById('file-input-panel')],
};

function showStatus(message, { isError = false } = {}) {
  elements.status.textContent = message;
  elements.status.classList.toggle('error', isError);
}

function showError(error) {
  console.error(error);
  showStatus(error instanceof Error ? error.message : String(error), { isError: true });
}

function renderColorwayButtons(viewer) {
  const names = viewer.colorways;
  elements.colorways.replaceChildren();
  if (names.length === 0) {
    elements.colorways.innerHTML = '<p class="hint">컬러웨이가 없는 모델입니다</p>';
    return;
  }

  const options = [{ label: '기본', index: undefined }, ...names.map((label, index) => ({ label, index }))];
  for (const option of options) {
    const button = document.createElement('button');
    button.className = 'colorway';
    button.textContent = option.label;
    button.setAttribute('aria-pressed', String(viewer.activeColorway === option.index));
    button.addEventListener('click', () => {
      viewer.setColorway(option.index);
      renderColorwayButtons(viewer);
    });
    elements.colorways.append(button);
  }
}

async function openFile(viewer, file) {
  if (!file) return;
  showStatus(`${file.name} 불러오는 중…`);
  try {
    await viewer.loadFile(file);
    elements.emptyState.hidden = true;
    renderColorwayButtons(viewer);
    showStatus('');
  } catch (error) {
    showError(error);
  }
}

function bindFileInputs(viewer) {
  for (const input of elements.fileInputs) {
    input.addEventListener('change', () => openFile(viewer, input.files?.[0]));
  }
}

function bindDragAndDrop(viewer) {
  const { stage } = elements;
  stage.addEventListener('dragover', (event) => {
    event.preventDefault();
    stage.classList.add('dragging');
  });
  stage.addEventListener('dragleave', () => stage.classList.remove('dragging'));
  stage.addEventListener('drop', (event) => {
    event.preventDefault();
    stage.classList.remove('dragging');
    openFile(viewer, event.dataTransfer?.files?.[0]);
  });
}

function bindViewControls(viewer) {
  elements.turntable.addEventListener('change', () => viewer.setTurntable(elements.turntable.checked));
  elements.exposure.addEventListener('input', () => viewer.setExposure(Number(elements.exposure.value)));
  elements.frame.addEventListener('click', () => viewer.frameGarment());
}

async function main() {
  try {
    const viewer = await GarmentViewer.create(elements.canvas, { onError: showError });
    bindFileInputs(viewer);
    bindDragAndDrop(viewer);
    bindViewControls(viewer);

    const modelUrl = new URLSearchParams(location.search).get('model');
    if (modelUrl) {
      await viewer.loadUrl(modelUrl);
      elements.emptyState.hidden = true;
      renderColorwayButtons(viewer);
    }
  } catch (error) {
    showError(error);
  }
}

main();
