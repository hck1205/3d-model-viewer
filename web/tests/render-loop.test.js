import { test, beforeEach } from 'node:test';
import assert from 'node:assert/strict';
import { RenderLoop } from '../sdk/render-loop.js';

/** Manual requestAnimationFrame: frames run only when the test flushes them. */
let queuedFrames;
beforeEach(() => {
  queuedFrames = new Map();
  let nextHandle = 1;
  globalThis.requestAnimationFrame = (callback) => {
    const handle = nextHandle++;
    queuedFrames.set(handle, callback);
    return handle;
  };
  globalThis.cancelAnimationFrame = (handle) => queuedFrames.delete(handle);
});

function flushFrame(timestamp = 0) {
  const frames = [...queuedFrames.values()];
  queuedFrames.clear();
  frames.forEach((callback) => callback(timestamp));
  return frames.length;
}

test('invalidate schedules exactly one frame however often it is called', () => {
  const loop = new RenderLoop(() => false, assert.fail);
  loop.invalidate();
  loop.invalidate();
  assert.equal(queuedFrames.size, 1);
});

test('keeps rendering while the frame reports more work', () => {
  const remaining = [true, true, false];
  let rendered = 0;
  const loop = new RenderLoop(() => {
    rendered++;
    return remaining.shift();
  }, assert.fail);

  loop.invalidate();
  while (flushFrame()) {}
  assert.equal(rendered, 3);
});

test('goes idle once the frame reports no more work', () => {
  const loop = new RenderLoop(() => false, assert.fail);
  loop.invalidate();
  flushFrame();
  assert.equal(queuedFrames.size, 0);
});

test('passes the animation timestamp to the frame', () => {
  let received;
  const loop = new RenderLoop((timestamp) => {
    received = timestamp;
    return false;
  }, assert.fail);
  loop.invalidate();
  flushFrame(1234.5);
  assert.equal(received, 1234.5);
});

test('a throwing frame stops the loop and reports the error', () => {
  const failure = new Error('device lost');
  let reported;
  const loop = new RenderLoop(() => {
    throw failure;
  }, (error) => (reported = error));

  loop.invalidate();
  flushFrame();
  loop.invalidate();
  assert.equal(reported, failure);
  assert.equal(queuedFrames.size, 0, 'a stopped loop ignores invalidate');
});

test('stop cancels a pending frame', () => {
  let rendered = false;
  const loop = new RenderLoop(() => (rendered = true), assert.fail);
  loop.invalidate();
  loop.stop();
  flushFrame();
  assert.equal(rendered, false);
});
