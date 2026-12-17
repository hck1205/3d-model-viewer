// Minimal static file server for local development.
// WebAssembly must be served as application/wasm for streaming compilation.

import { createServer } from 'node:http';
import { readFile } from 'node:fs/promises';
import { fileURLToPath } from 'node:url';
import path from 'node:path';

const WEB_DIR = path.dirname(path.dirname(fileURLToPath(import.meta.url)));
// Loopback only: this server is for local development, never for the network.
const HOST = '127.0.0.1';
const PORT = Number(process.env.PORT ?? 8080);

const CONTENT_TYPES = {
  '.html': 'text/html; charset=utf-8',
  '.js': 'text/javascript; charset=utf-8',
  '.mjs': 'text/javascript; charset=utf-8',
  '.css': 'text/css; charset=utf-8',
  '.wasm': 'application/wasm',
  '.glb': 'model/gltf-binary',
  '.json': 'application/json',
};

/** The demo lives in demo/, so relative links in its page resolve correctly. */
const ENTRY_PATH = '/demo/';

function resolveRequestPath(pathname) {
  const relative = pathname.endsWith('/') ? `${pathname}index.html` : pathname;
  const absolute = path.resolve(WEB_DIR, `.${relative}`);
  // Refuse anything that escapes the web directory.
  return absolute.startsWith(WEB_DIR + path.sep) ? absolute : null;
}

const server = createServer(async (request, response) => {
  const url = new URL(request.url ?? '/', 'http://localhost');
  if (url.pathname === '/') {
    response.writeHead(302, { Location: `${ENTRY_PATH}${url.search}` }).end();
    return;
  }
  const filePath = resolveRequestPath(decodeURIComponent(url.pathname));
  if (!filePath) {
    response.writeHead(403).end();
    return;
  }
  try {
    const body = await readFile(filePath);
    const contentType = CONTENT_TYPES[path.extname(filePath)] ?? 'application/octet-stream';
    response.writeHead(200, { 'Content-Type': contentType, 'Cache-Control': 'no-cache' }).end(body);
  } catch {
    response.writeHead(404).end('not found');
  }
});

server.on('error', (error) => {
  if (error.code === 'EADDRINUSE') {
    console.error(`port ${PORT} is already in use; retry with PORT=<other port> npm run serve`);
    process.exit(1);
  }
  throw error;
});

server.listen(PORT, HOST, () => console.log(`Drape demo: http://${HOST}:${PORT}/`));
