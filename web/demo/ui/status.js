/** Transient status line over the viewport, for progress and errors. */
export class StatusLine {
  #element;

  /** @param {HTMLElement} element */
  constructor(element) {
    this.#element = element;
  }

  show(message) {
    this.#element.textContent = message;
    this.#element.classList.remove('error');
  }

  showError(error) {
    console.error(error);
    this.#element.textContent = error instanceof Error ? error.message : String(error);
    this.#element.classList.add('error');
  }

  clear() {
    this.show('');
  }
}
