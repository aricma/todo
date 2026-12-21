# aricma-todo Actions

One project, four parts: `lib/` (the markdown todo rules), `cli/` (the
`aricma-todo-cli` binary a pipeline installs), `tui/` (the `lazytodo` screen) and
`testkit/` (what the suites share). Every action here is a plain command; `mask` is only
shorthand for it.

## setup

> Install the tools the actions need into tmp/bin.

Installs dprint, the Markdown formatter, into `tmp/bin` with its official install script.

```sh
export DPRINT_INSTALL="$MASKFILE_DIR/tmp"
curl -fsSL https://dprint.dev/install.sh | sh -s -- 0.67.1 || exit 1
"$MASKFILE_DIR/tmp/bin/dprint" --version || exit 1
```

## format

> Check rustfmt across the workspace and the Markdown files with dprint.

**OPTIONS**

- fix
  - flags: -f --fix
  - desc: Rewrite files instead of only checking them

```sh
export PATH="$MASKFILE_DIR/tmp/bin:$PATH"
export DPRINT_CACHE_DIR="${DPRINT_CACHE_DIR:-$MASKFILE_DIR/tmp/cache/dprint}"
if [ ! -x "$MASKFILE_DIR/tmp/bin/dprint" ] && [ ! -x "$MASKFILE_DIR/tmp/bin/dprint.exe" ]; then
    echo "dprint is not installed: run mask setup first" >&2
    exit 1
fi
config="$MASKFILE_DIR/configs/dprint/config.json"
if [ "${fix:-}" = "true" ]; then
    cargo fmt || exit 1
    dprint fmt -c "$config"
else
    cargo fmt --check || exit 1
    dprint check -c "$config"
fi
```

## changelog

> Check every `CHANGELOG.md` follows the one format: prose paragraphs, version headings newest first, a `###` or deeper heading for each version's changes, and no bullet points. `changelog latest FILE` prints the newest released version and `changelog check-latest VERSION FILE` checks the format and that the version is the newest during release preparation.

```sh
cargo run --quiet --locked -p changelog -- "$MASKFILE_DIR" || exit 1
```

## lint

> Clippy over the workspace, denying warnings.

```sh
cargo clippy --workspace --all-targets -- -D warnings
```

## test

> The crates' own tests and the use cases.

```sh
cargo test --workspace --all-targets
```

### perf

> How long the screen takes, on a tree the size of a kernel.

Clones `torvalds/linux` into `tmp/` (depth 1, skipped when it is already there) and
runs the ignored measurements: the first frame against its one-millisecond budget, the
whole tree, and the scan on its own.

```sh
LINUX="$MASKFILE_DIR/tmp/linux"
if [ ! -d "$LINUX" ]; then
    git clone --depth=1 --single-branch --quiet https://github.com/torvalds/linux "$LINUX" || exit 1
fi
cargo test --release -p lazytodo-lib -- --ignored --nocapture --test-threads=1
```

### wasm

> The screen as a browser builds it: nothing native, and the wasm target.

```sh
cargo check -p lazytodo-lib --no-default-features --target wasm32-unknown-unknown
```

### browser

> What the screen must do in a browser, against the page built from this tree.

Builds the page, installs the browser the crate drives (the first time), and runs the suite.
`browser-tests` is outside the workspace, so `mask test` never asks for a browser.

```sh
node tui-web/www/build.mjs || exit 1
version=$(cargo run -q --manifest-path browser-tests/Cargo.toml --example the-playwright-version) || exit 1
npx --yes "playwright@$version" install --with-deps chromium || exit 1
cargo test --manifest-path browser-tests/Cargo.toml || exit 1
```

## build

> Build `aricma-todo-cli` and `lazytodo` into tmp/bin. `mask build lazytodo` or
> `mask build aricma-todo-cli` builds only that one.

```sh
cargo build --release --locked
mkdir -p "$MASKFILE_DIR/tmp/bin"
cp "$MASKFILE_DIR/target/release/aricma-todo-cli" "$MASKFILE_DIR/tmp/bin/"
cp "$MASKFILE_DIR/target/release/lazytodo" "$MASKFILE_DIR/tmp/bin/"
```

### lazytodo

> Build only the screen, `lazytodo`, into tmp/bin.

```sh
cargo build --release --locked -p lazytodo
mkdir -p "$MASKFILE_DIR/tmp/bin"
cp "$MASKFILE_DIR/target/release/lazytodo" "$MASKFILE_DIR/tmp/bin/"
```

### aricma-todo-cli

> Build only the pipeline's binary, `aricma-todo-cli`, into tmp/bin.

```sh
cargo build --release --locked -p aricma-todo-cli
mkdir -p "$MASKFILE_DIR/tmp/bin"
cp "$MASKFILE_DIR/target/release/aricma-todo-cli" "$MASKFILE_DIR/tmp/bin/"
```

## use

> Ask the built screen what a person asks first. After `mask build`.

```sh
"$MASKFILE_DIR/tmp/bin/lazytodo" --version
"$MASKFILE_DIR/tmp/bin/lazytodo" --help >/dev/null
```

## preview

> Build one part of the project and open it the way a person meets it.

### tui [file]

> Build the release target, then open the screen in this terminal.

```sh
$MASK build lazytodo || exit 1
# an interactive screen only makes sense with a terminal attached
exec "$MASKFILE_DIR/tmp/bin/lazytodo" ${file:+"$file"}
```

## screenshot

> Render the screen on this repository and write the README's screenshot.

Opens `lazytodo` on the repository in a 200 × 50 test terminal, paints the cells into a PNG
with the `JetBrains Mono` faces under `tools/screenshot/assets/fonts`, and replaces
`docs/assets/screenshot.png`. Run it when the screen looks different enough to show again.

```sh
cargo run --release -p lazytodo-screenshot || exit 1
```

## ci

> The local mirror of the CI gate: format, lint, changelog, test, build and use.

**OPTIONS**

- fix
  - flags: -f --fix
  - desc: Auto-fix formatting and lint instead of only checking them

```sh
set --
[ "${fix:-}" = "true" ] && set -- "$@" -f
$MASK format "$@" && $MASK lint && $MASK changelog && $MASK test && $MASK test perf && $MASK build && $MASK use
```
