import { test } from 'node:test';
import assert from 'node:assert/strict';
import { WebGpuUnavailableError, assertWebGpuAvailable } from '../sdk/webgpu-support.js';

function withNavigator(navigator, body) {
  const original = Object.getOwnPropertyDescriptor(globalThis, 'navigator');
  Object.defineProperty(globalThis, 'navigator', { value: navigator, configurable: true });
  try {
    body();
  } finally {
    if (original) Object.defineProperty(globalThis, 'navigator', original);
  }
}

test('passes when the browser exposes navigator.gpu', () => {
  withNavigator({ gpu: {} }, () => assert.doesNotThrow(assertWebGpuAvailable));
});

test('throws a user-facing error without WebGPU', () => {
  withNavigator({}, () => assert.throws(assertWebGpuAvailable, WebGpuUnavailableError));
});

test('the error names itself for logging', () => {
  assert.equal(new WebGpuUnavailableError().name, 'WebGpuUnavailableError');
});
