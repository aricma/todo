// Build the page: the wasm, and the HTML that carries it.
//
// The module is inlined as base64 so the page runs from `file://`: a browser test can open it
// without a server, and so can a person.
//
//   node tui-web/www/build.mjs

import { execFileSync } from "node:child_process";
import { readFile, writeFile } from "node:fs/promises";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";

const here = dirname(fileURLToPath(import.meta.url));
const root = join(here, "..", "..");

execFileSync("cargo", ["build", "--release", "-p", "tui-web", "--target", "wasm32-unknown-unknown"], {
  cwd: root,
  stdio: "inherit",
});

const wasm = join(root, "target", "wasm32-unknown-unknown", "release", "tui_web.wasm");
const template = await readFile(join(here, "index.template.html"), "utf8");
const base64 = (await readFile(wasm)).toString("base64");
const page = template.replace("__WASM_BASE64__", base64);
await writeFile(join(here, "index.html"), page);
console.log(`page: tui-web/www/index.html (${(page.length / 1024 / 1024).toFixed(2)} MB, wasm inlined)`);
