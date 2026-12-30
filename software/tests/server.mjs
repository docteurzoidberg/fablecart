// Development server, local only. `node tests/server.mjs` serves the player.
import { createServer } from "node:http";
import { readFile } from "node:fs/promises";
import { extname, normalize, resolve as resolvePath } from "node:path";
import { fileURLToPath } from "node:url";

const ROOT = fileURLToPath(new URL("..", import.meta.url));
const ROUTES = {
  "/carts/": "build/carts/", "/carts/console_core.wasm": "build/console_core.wasm", "/tests/": "tests/inputs/", "/": "web/",
  // Cartridges of the other prototypes.
  "/p3/": "../prototypes/p3-typescript/build/", "/p6/": "../prototypes/p6-voxel/build/", "/p7/": "../prototypes/p7-sound/build/",
};
// EXTRA=DIR serves the cartridges of another prototype under /extra/.
if (process.env.EXTRA) ROUTES["/extra/"] = resolvePath(process.env.EXTRA);
const TYPES = { ".html": "text/html", ".js": "text/javascript", ".wasm": "application/wasm" };

export function serve(port, onResult = () => {}, routes = {}) {
  Object.assign(ROUTES, routes);
  const server = createServer(async (request, response) => {
    const path = normalize(decodeURIComponent(new URL(request.url, "http://localhost").pathname));
    if (request.method === "POST" && path === "/result") {
      const chunks = [];
      for await (const chunk of request) chunks.push(chunk);
      onResult(JSON.parse(Buffer.concat(chunks)));
      return response.end();
    }
    const prefix = Object.keys(ROUTES).sort((a, b) => b.length - a.length).find((p) => path.startsWith(p));
    const file = resolvePath(ROOT, ROUTES[prefix], path === "/" ? "index.html" : path.slice(prefix.length));
    try {
      const body = await readFile(file);
      response.writeHead(200, { "content-type": TYPES[extname(file)] ?? "text/plain", "cache-control": "no-store" });
      response.end(body);
    } catch {
      response.writeHead(404).end("not found");
    }
  });
  return new Promise((resolve) => server.listen(port, "127.0.0.1", () => resolve(server)));
}

if (process.argv[1] === fileURLToPath(import.meta.url)) {
  const port = Number(process.argv[2] ?? 8640);
  await serve(port, (result) => console.log(JSON.stringify(result)));
  console.log(`http://localhost:${port}/?cart=shooter`);
}
