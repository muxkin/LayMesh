# Local Typst package

Run `laymesh typst install` with the Typst CLI on PATH. The native CLI embeds the
package files. Users only need a document and their figure inputs. See the
[example](../examples/typst/main.typ) and [CLI guide](../docs/topics/cli.en.md).

The small WebAssembly plugin reads the XMP record and detects accidental changes
using CRC32. It has no filesystem access. The native builder verifies SHA-256
digests and renders the figures. Neither check authenticates untrusted content.

To rebuild the plugin from the repository root with the pinned Rust toolchain,
disable the workspace's SIMD flags for compatibility with the Typst interpreter.

```sh
rustup target add wasm32-unknown-unknown
RUSTFLAGS='' cargo build --locked --manifest-path typst/verifier/Cargo.toml \
  --target-dir target/typst-verifier --target wasm32-unknown-unknown --release
cp target/typst-verifier/wasm32-unknown-unknown/release/check_input.wasm typst/check.wasm
cargo build --locked --release -p laymesh-cli
python scripts/test-typst.py --binary target/release/laymesh
```

The smoke test requires Typst and Poppler. Pass `--tinymist /path/to/tinymist`
to exercise Tinymist as well.

After staging the VS Code extension, pass the editor executable using
`--code /usr/share/code/code` to test automatic updates and command handling in
an isolated extension host. On headless Linux, run the test under `xvfb-run -a`.
