// What the page must do, run without a page.
//
// This loads the same `.wasm` the page loads and drives it through the same exported functions
// the page calls. What it cannot prove is the DOM; what it does prove is that the screen, the
// keys, the host and a write all work in the wasm build — which is the part a browser only has
// to draw (RFC-075).
//
//   node tui-web/tests/the-wasm-screen.mjs [path to tui_web.wasm]

import { readFile } from "node:fs/promises";

const path = process.argv[2] ?? "target/wasm32-unknown-unknown/release/tui_web.wasm";
const bytes = await readFile(path);
const { instance } = await WebAssembly.instantiate(bytes, {});
const wasm = instance.exports;

let failures = 0;
function check(what, ok, detail = "") {
  if (!ok) failures += 1;
  console.log(`${ok ? "ok  " : "FAIL"} ${what}${detail ? ` — ${detail}` : ""}`);
}

/// The grid, read the way the page reads it: one character per cell, one line per row.
function screen() {
  const cols = wasm.cols();
  const rows = wasm.rows();
  const lines = [];
  for (let y = 0; y < rows; y += 1) {
    let line = "";
    for (let x = 0; x < cols; x += 1) line += String.fromCodePoint(wasm.glyph(x, y) || 32);
    lines.push(line.replace(/\s+$/, ""));
  }
  return lines;
}
const text = () => screen().join("\n");

function wanted(index, text) {
  const length = wasm.file_len(index, text);
  let out = "";
  for (let at = 0; at < length; at += 1) out += String.fromCodePoint(wasm.file_char(index, text, at));
  return out;
}
const pathOf = (index) => wanted(index, 0);
function bodyOf(name) {
  for (let index = 0; index < wasm.file_count(); index += 1) {
    if (pathOf(index).endsWith(name)) return wanted(index, 1);
  }
  return "";
}

const NAMED = { enter: 1, tab: 2, backtab: 3, esc: 4, up: 5, down: 6, left: 7, right: 8, home: 9, end: 10, backspace: 11, delete: 12 };
const named = (name, modifiers = 0) => wasm.key_named(NAMED[name], modifiers);
const typed = (string, modifiers = 0) => {
  for (const character of string) wasm.key_char(character.codePointAt(0), modifiers);
};

// ---------------------------------------------------------------- 1. the screen arrives
wasm.init();
check("the session opens", wasm.cols() === 80 && wasm.rows() === 24, `${wasm.cols()}x${wasm.rows()}`);
let drawn = text();
check("the header says what and where", drawn.includes("lazytodo") && drawn.includes("/repo"));
check("the folder is listed", drawn.includes("TODOs.md") && drawn.includes("web/TODOs.md"));
check("the open file is drawn", drawn.includes("cache the page"));
check("the panels are titled", drawn.includes("[1] files") && drawn.includes("[0] web/TODOs.md"));
check("the index and the bar are drawn", drawn.includes("[2] index") && drawn.includes("[ overview"));

// ---------------------------------------------------------------- 2. a key checks a todo
named("right"); // into the view, on the first todo
wasm.key_char("x".codePointAt(0), 0);
drawn = text();
check("the checked todo wears a tick", drawn.includes("✔") && drawn.includes("cache the page"));
check("the file says what the screen says", bodyOf("web/TODOs.md") === "- [x] (B) cache the page #infra\n", JSON.stringify(bodyOf("web/TODOs.md")));
check("and the other file was not touched", bodyOf("TODOs.md").endsWith("- [ ] (A) pay rent #home @sam\n- [x] ship it\n"), JSON.stringify(bodyOf("TODOs.md")));

// ---------------------------------------------------------------- 3. a todo is typed and saved
wasm.key_char("n".codePointAt(0), 0);
drawn = text();
check("the new-todo field opens", drawn.includes("esc cancel") && drawn.includes("buy stamps") === false);
typed("buy stamps #home");
named("enter");
drawn = text();
check("the new todo is drawn", drawn.includes("buy stamps"));
check("and the file holds it", bodyOf("web/TODOs.md").includes("buy stamps"), JSON.stringify(bodyOf("web/TODOs.md")));

// ---------------------------------------------------------------- 4. what the host answers
// a collection, a search and the delete-file question all read the files they name, and in a
// browser the host is the only reader: `std::fs` there answers "operation not supported on this
// platform", which is what these three used to do
wasm.key_named(NAMED.left, 0); // back to the files panel, where `]` steps its tabs
// one tab on: tags. The fixture holds two todo files and nothing else — no code file and no
// other markdown — so its tabs are overview, todos, tags and assignments
wasm.key_char("]".codePointAt(0), 0);
drawn = text();
check(
  "a tag collection opens and lists the todos that carry it",
  drawn.includes("[0] #home todos") && drawn.includes("buy stamps #home"),
);
wasm.key_char("]".codePointAt(0), 0); // one tab on: assignments
drawn = text();
check(
  "a person collection opens and lists the todos that name them",
  drawn.includes("[0] @sam todos") && drawn.includes("pay rent #home @sam"),
);
wasm.key_char("f".codePointAt(0), 0);
typed("cache");
drawn = text();
check(
  "a search finds a word that is in a file",
  drawn.includes("search \u00b7 1 match") && drawn.includes("cache the page"),
);
named("esc");
// back to the todos tab, where `d` is asked about the file under the cursor: two steps from
// assignments over the tags tab
for (let step = 0; step < 2; step += 1) wasm.key_char("[".codePointAt(0), 0);
wasm.key_char("d".codePointAt(0), 0);
drawn = text();
check(
  "the delete-file question counts what the file holds",
  drawn.includes("2 lines, 2 todos, 1 done, 2 tags, B1"),
);

console.log(failures === 0 ? "\nthe wasm screen: all good" : `\n${failures} check(s) failed`);
process.exit(failures === 0 ? 0 : 1);
