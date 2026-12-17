#!/usr/bin/env bash
# Build The Valley for the web: game/web/ is the deployable folder.
set -euo pipefail
cd "$(dirname "$0")"
cargo build --release --target wasm32-unknown-unknown
cp target/wasm32-unknown-unknown/release/symb-game.wasm web/symb-game.wasm
ls -la web/symb-game.wasm
