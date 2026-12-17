import { test, beforeEach } from 'node:test';
import assert from 'node:assert/strict';
import { PointerControls } from '../../sdk/input/pointer-controls.js';

globalThis.WheelEvent = { DOM_DELTA_PIXEL: 0, DOM_DELTA_LINE: 1, DOM_DELTA_PAGE: 2 };

/** Just enough of a canvas for the controls: events plus pointer capture. */
class FakeCanvas extends EventTarget {
  style = {};
  captured = new Set();
  setPointerCapture(id) {
    this.captured.add(id);
  }
  releasePointerCapture(id) {
    this.captured.delete(id);
  }
  hasPointerCapture(id) {
    return this.captured.has(id);
  }
}

function dispatch(target, type, properties = {}) {
  const event = new Event(type, { cancelable: true });
  Object.assign(event, { pointerId: 1, button: 0, shiftKey: false, clientX: 0, clientY: 0, ...properties });
  target.dispatchEvent(event);
  return event;
}

let canvas;
let calls;
let controls;
beforeEach(() => {
  canvas = new FakeCanvas();
  calls = [];
  const record = (name) => (...args) => calls.push([name, ...args]);
  controls = new PointerControls(canvas, { orbit: record('orbit'), pan: record('pan'), zoom: record('zoom') }, () => 2);
});

function drag({ button = 0, shiftKey = false, from = [10, 10], to = [13, 6] }) {
  dispatch(canvas, 'pointerdown', { button, shiftKey, clientX: from[0], clientY: from[1] });
  dispatch(canvas, 'pointermove', { clientX: to[0], clientY: to[1] });
  dispatch(canvas, 'pointerup', {});
}

test('primary drag orbits by the delta in device pixels', () => {
  drag({});
  assert.deepEqual(calls, [['orbit', 6, -8]]);
});

test('secondary and middle drags pan', () => {
  drag({ button: 2 });
  drag({ button: 1 });
  assert.deepEqual(calls.map(([name]) => name), ['pan', 'pan']);
});

test('shift with primary drag pans', () => {
  drag({ shiftKey: true });
  assert.equal(calls[0][0], 'pan');
});

test('moving without a pressed button does nothing', () => {
  dispatch(canvas, 'pointermove', { clientX: 50, clientY: 50 });
  assert.deepEqual(calls, []);
});

test('the pointer is captured during a drag and released afterwards', () => {
  dispatch(canvas, 'pointerdown', {});
  assert.ok(canvas.hasPointerCapture(1));
  dispatch(canvas, 'pointerup', {});
  assert.ok(!canvas.hasPointerCapture(1));
});

test('wheel up zooms in by one step per 100 pixels', () => {
  const event = dispatch(canvas, 'wheel', { deltaY: -250, deltaMode: WheelEvent.DOM_DELTA_PIXEL });
  assert.deepEqual(calls, [['zoom', 2.5]]);
  assert.ok(event.defaultPrevented, 'the page must not scroll');
});

test('line-based wheel deltas count one step per line', () => {
  dispatch(canvas, 'wheel', { deltaY: 3, deltaMode: WheelEvent.DOM_DELTA_LINE });
  assert.deepEqual(calls, [['zoom', -3]]);
});

test('the context menu is suppressed so right-drag can pan', () => {
  assert.ok(dispatch(canvas, 'contextmenu').defaultPrevented);
});

test('disconnect removes every listener', () => {
  controls.disconnect();
  drag({});
  dispatch(canvas, 'wheel', { deltaY: 1, deltaMode: WheelEvent.DOM_DELTA_PIXEL });
  assert.deepEqual(calls, []);
});
