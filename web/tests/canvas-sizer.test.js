import { test } from 'node:test';
import assert from 'node:assert/strict';
import { applyDisplaySize, pixelRatio } from '../sdk/canvas-sizer.js';

function withPixelRatio(ratio, body) {
  globalThis.window = { devicePixelRatio: ratio };
  try {
    body();
  } finally {
    delete globalThis.window;
  }
}

test('drawing buffer matches the CSS size times the pixel ratio', () => {
  withPixelRatio(1.5, () => {
    const canvas = { clientWidth: 400, clientHeight: 300, width: 0, height: 0 };
    assert.deepEqual(applyDisplaySize(canvas), { width: 600, height: 450 });
    assert.equal(canvas.width, 600);
    assert.equal(canvas.height, 450);
  });
});

test('pixel ratio is capped at 2', () => {
  withPixelRatio(3, () => assert.equal(pixelRatio(), 2));
});

test('missing pixel ratio is treated as 1', () => {
  withPixelRatio(undefined, () => assert.equal(pixelRatio(), 1));
});

test('a collapsed canvas still gets a 1x1 drawing buffer', () => {
  withPixelRatio(1, () => {
    const canvas = { clientWidth: 0, clientHeight: 0, width: 0, height: 0 };
    assert.deepEqual(applyDisplaySize(canvas), { width: 1, height: 1 });
  });
});
