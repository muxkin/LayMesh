#!/usr/bin/env bash
# Run from any directory. Keep diagnostic files outside the source tree.
set -euo pipefail
cd "$(dirname "$0")/.."
if [[ -d .venv/bin ]]; then export PATH="$PWD/.venv/bin:$PATH"; fi
export PYTHONUTF8=1
results="${LAYMESH_RESULTS:-$PWD/target/browser-results}"
mkdir -p "$results"
case "${1:-quick}" in
  quick)
    node scripts/test-presentation-clock.mjs
    node scripts/test-presentation-wheel.mjs
    node scripts/test-presentation-session.mjs
    node scripts/test-presentation-frame-delivery.mjs
    node scripts/test-presenter-mirror.mjs
    node --experimental-vm-modules scripts/test-page-previews.mjs
    node scripts/test-presentation-native-scheduling.cjs
    node scripts/test-preview-player.mjs
    node scripts/test-display-update.mjs
    node scripts/test-presentation-scheduling.mjs
    node scripts/test-presentation-workers.mjs
    node scripts/test-presentation-resources.mjs
    ;;
  build)
    python scripts/build-web-export.py
    node scripts/test-wasm-allocation.mjs
    cargo build --locked --release -p laymesh-cli
    cargo build --locked --release -p laymesh-core --example animation_reference
    python scripts/build-docs.py --prebuilt-wasm target/web-export/laymesh-wasm
    python scripts/build-docs.py --check
    python scripts/check-doc-urls.py
    ;;
  docs)
    python scripts/build-api-reference.py --check
    python scripts/build-gallery-docs.py --check
    python scripts/build-docs-index.py --check
    python scripts/sync-doc-examples.py --check
    python scripts/sync-skill-api.py --check
    python scripts/build-style-animation-docs.py --check
    python scripts/build-library-docs.py --check
    node scripts/build-dashboard-data.mjs --check
    python scripts/check-docs.py
    ;;
  native)
    cargo test --locked --manifest-path desktop/Cargo.toml
    python -I -S -B .agents/skills/laymesh/evals/check_lookup.py --binary target/release/laymesh
    python -u scripts/test-contracts.py --cli target/release/laymesh
    python scripts/check-docs.py --validate-examples --binary target/release/laymesh
    python scripts/test-pptx-export.py
    dotnet run --project scripts/openxml-validator -- examples/output/pptx-trial/equations.pptx
    node scripts/test-editor-pptx.cjs
    node scripts/test-editor-web-export.cjs
    python scripts/test-preview-semantic-session.py --output "$results/native-semantic-session.json"
    ;;
  media)
    python scripts/test-media-export.py --binary target/release/laymesh --output target/media-acceptance/export
    python scripts/test-media-pptx.py --binary target/release/laymesh --output target/media-acceptance/pptx
    LAYMESH_TEST_BINARY=target/release/laymesh node scripts/test-media-incremental.cjs
    dotnet run --project scripts/openxml-validator -- target/media-acceptance/pptx/deck.pptx target/media-acceptance/pptx/gradient.pptx
    ;;
  notebook)
    python scripts/test-python-jupyter.py --output "$results/jupyter"
    ;;
  browser|gallery|export|workspace|slides|academic)
    export PLAYWRIGHT_MODULE="${PLAYWRIGHT_MODULE:-$PWD/target/browser-tests/node_modules/playwright}"
    if [[ -d target/browser-tests/browsers ]]; then
      export PLAYWRIGHT_BROWSERS_PATH="${PLAYWRIGHT_BROWSERS_PATH:-$PWD/target/browser-tests/browsers}"
    fi
    CHROMIUM_PATH="${CHROMIUM_PATH:-$(node -p 'require(process.env.PLAYWRIGHT_MODULE).chromium.executablePath()')}"
    export CHROMIUM_PATH
    host="$(tailscale ip -4 | head -1)"
    port="${LAYMESH_TEST_PORT:-8769}"
    [[ -n "$host" && -f site/dist/presentation-test.html ]] || { echo "Check Tailscale and run $0 build first" >&2; exit 1; }
    export LAYMESH_TEST_HOST="$host"
    base="http://$host:$port"
    python scripts/serve-preview.py --bind "$host" --port "$port" >"$results/server.log" 2>&1 &
    pid=$!
    trap 'kill "$pid" 2>/dev/null || true; wait "$pid" 2>/dev/null || true' EXIT
    for i in {1..100}; do
      kill -0 "$pid" 2>/dev/null || { cat "$results/server.log" >&2; exit 1; }
      curl -sf --noproxy '*' "$base/" -o /dev/null && break
      sleep 0.1
    done
    curl -fsS --noproxy '*' "$base/" -o /dev/null
    if [[ $1 == browser || $1 == gallery ]]; then
        LAYMESH_TEST_BINARY=target/release/laymesh node scripts/test-object-effects.cjs "$base/" "$results/object-effects"
        node scripts/test-animation-cache-quality.cjs "$base/" "$results/animation-cache-quality"
        node scripts/test-docs-site.cjs "$base"/
        node scripts/test-docs-manual.cjs "$base/" "$results/docs-manual"
        node scripts/test-library-catalog.cjs "$base/" "$results/library-catalog"
        node scripts/test-effects-catalog.cjs "$base/" "$results/effects-catalog"
        node scripts/test-gradient-gallery.cjs "$base/gradient-gallery.html"
    fi
    if [[ $1 == browser || $1 == export ]]; then
        node scripts/test-web-export.cjs "$results/web-export"
        node scripts/test-presentation-warnings.cjs "$results/presentation-warnings"
        node scripts/test-web-static-export.cjs "$results/static-export"
        python scripts/check-web-static-export.py "$results/static-export"
        node scripts/test-web-pdf-resources.mjs
        python scripts/check-web-export-budget.py
        node scripts/test-presenter.cjs "$results/presenter"
        node scripts/test-presenter-startup.cjs "$results/presenter/notes.zip.html" "$results/presenter/startup.json"
        node scripts/test-page-thumbnails.cjs "$results/presenter"
        node scripts/test-presentation-pages.cjs "$results/presenter/notes.zip.html" "$results/presenter/pages"
        node scripts/test-web-vector-export.cjs "$results/vector-export"
        python scripts/check-web-vector-export.py "$results/vector-export"
    fi
    if [[ $1 == browser || $1 == workspace ]]; then
        node scripts/test-workspace-files.mjs
        node scripts/test-web-preview-compiler.mjs
        node scripts/test-web-preview-state.mjs
        node scripts/test-web-progressive-compile.mjs
        node scripts/test-web-compiler-pool.mjs
        node scripts/test-web-compile-slices.mjs
        node scripts/test-presentation-incremental.cjs
        node scripts/test-retained-presentation-store.mjs
        node scripts/test-web-incremental-preview.cjs "$results/incremental-preview"
        node scripts/test-workspace-interactions.cjs "$results/workspace-interactions"
        node scripts/test-page-transitions.cjs "$results/page-transitions"
        node scripts/test-laydoc-transitions.cjs "$results/laydoc" "$base"/
        node scripts/test-web-workspace.cjs "$results/web-workspace"
        node scripts/test-web-fonts-viewport.cjs "$results/web-fonts-viewport"
    fi
    if [[ $1 == browser || $1 == slides ]]; then
        node scripts/test-animation-browser.cjs "$results/css"
        node scripts/test-css-browser.cjs "$base/" "$results/styles"
        node scripts/test-css-library-presentation.cjs "$base/" "$results/style-presentation"
        node scripts/test-presentation-controls.cjs "$base/" "$results/controls"
        node scripts/test-presentation-ui.cjs "$base/" "$results/presentation-ui"
        node scripts/test-preview-presentation.cjs "$base/" "$results/preview"
        node scripts/test-presentation-clipping.cjs "$base/" "$results/clipping.json"
        node scripts/test-presentation-streaming.cjs "$base/" "$results/streaming"
    fi
    if [[ $1 == browser || $1 == academic ]]; then
        node scripts/test-academic-presentation.cjs "$base/presentation-test.html?deck=academic" "$results/academic"
    fi
    ;;
  *) echo "Usage: $0 {quick|build|docs|native|media|notebook|browser|gallery|export|workspace|slides|academic}" >&2; exit 2 ;;
esac
