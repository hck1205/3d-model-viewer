/**
 * Calls `onFile` with every file chosen through the `<input type=file>`s.
 * @param {HTMLInputElement[]} inputs
 * @param {(file: File) => void} onFile
 */
export function bindFileInputs(inputs, onFile) {
  for (const input of inputs) {
    input.addEventListener('change', () => {
      const file = input.files?.[0];
      if (file) onFile(file);
    });
  }
}

/**
 * Accepts files dropped onto `zone`, highlighting it while dragging.
 * @param {HTMLElement} zone
 * @param {(file: File) => void} onFile
 */
export function bindDropZone(zone, onFile) {
  const setDragging = (dragging) => zone.classList.toggle('dragging', dragging);

  zone.addEventListener('dragover', (event) => {
    event.preventDefault();
    setDragging(true);
  });
  zone.addEventListener('dragleave', () => setDragging(false));
  zone.addEventListener('drop', (event) => {
    event.preventDefault();
    setDragging(false);
    const file = event.dataTransfer?.files?.[0];
    if (file) onFile(file);
  });
}
