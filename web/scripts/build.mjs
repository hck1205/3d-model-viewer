// Compiles drape-web to WebAssembly and generates its JavaScript bindings.
//
//   node scripts/build.mjs          optimised release build
//   node scripts/build.mjs --dev    fast, debuggable build
//
// Set WASM_BINDGEN to the CLI's path if it is not on PATH.

import { spawnSync } from 'node:child_process';
import { fileURLToPath } from 'node:url';
import path from 'node:path';

const WEB_DIR = path.dirname(path.dirname(fileURLToPath(import.meta.url)));
const REPO_DIR = path.dirname(WEB_DIR);
const TARGET = 'wasm32-unknown-unknown';

const profile = process.argv.includes('--dev') ? 'debug' : 'release';

function run(command, args) {
  console.log(`> ${command} ${args.join(' ')}`);
  const result = spawnSync(command, args, { cwd: REPO_DIR, stdio: 'inherit' });
  if (result.error) {
    throw new Error(`could not start ${command}: ${result.error.message}`);
  }
  if (result.status !== 0) {
    process.exit(result.status ?? 1);
  }
}

function compileWasm() {
  const args = ['build', '-p', 'drape-web', '--target', TARGET];
  if (profile === 'release') args.push('--release');
  run('cargo', args);
}

function generateBindings() {
  const wasmFile = path.join(REPO_DIR, 'target', TARGET, profile, 'drape_web.wasm');
  const outDir = path.join(WEB_DIR, 'pkg');
  const args = ['--target', 'web', '--no-typescript', '--out-dir', outDir, wasmFile];
  if (profile === 'debug') args.push('--debug', '--keep-debug');
  run(process.env.WASM_BINDGEN ?? 'wasm-bindgen', args);
}

compileWasm();
generateBindings();
console.log(`built web/pkg (${profile})`);
