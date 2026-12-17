const NO_COLORWAYS_MESSAGE = '컬러웨이가 없는 모델입니다';
const DEFAULT_LABEL = '기본';

/**
 * Toggle buttons for the garment's colorways, plus one for its default materials.
 * @param {HTMLElement} container
 * @param {import('../../sdk/index.js').GarmentViewer} viewer
 */
export function renderColorwayPicker(container, viewer) {
  const names = viewer.colorways;
  if (names.length === 0) {
    container.replaceChildren(hint(NO_COLORWAYS_MESSAGE));
    return;
  }

  const options = [{ label: DEFAULT_LABEL, index: undefined }, ...names.map((label, index) => ({ label, index }))];
  container.replaceChildren(
    ...options.map((option) =>
      colorwayButton(option.label, viewer.activeColorway === option.index, () => {
        viewer.setColorway(option.index);
        renderColorwayPicker(container, viewer);
      }),
    ),
  );
}

function colorwayButton(label, pressed, onSelect) {
  const button = document.createElement('button');
  button.className = 'colorway';
  button.textContent = label;
  button.setAttribute('aria-pressed', String(pressed));
  button.addEventListener('click', onSelect);
  return button;
}

function hint(text) {
  const paragraph = document.createElement('p');
  paragraph.className = 'hint';
  paragraph.textContent = text;
  return paragraph;
}
