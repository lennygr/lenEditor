#!/usr/bin/env bash
# Builds the web app into dist/web. Needs: rustup target add wasm32-unknown-unknown,
# and wasm-bindgen-cli with exactly the version of the wasm-bindgen crate in Cargo.lock.
set -euo pipefail
cd "$(dirname "$0")/../.."
PROFILE="${PROFILE:-release-web}"
cargo build -p leneditor-web --target wasm32-unknown-unknown --profile "$PROFILE"
OUT=dist/web
rm -rf "$OUT" && mkdir -p "$OUT"
wasm-bindgen --target web --no-typescript --out-dir "$OUT" "target/wasm32-unknown-unknown/$PROFILE/leneditor_web.wasm"
# wasm-opt (binaryen >= 123) can shrink further; old versions break the wasm, so it is not run here yet.
cp apps/web/index.html apps/web/manifest.webmanifest "$OUT/"
echo "wasm: $(du -h "$OUT/leneditor_web_bg.wasm" | cut -f1), gzip: $(gzip -9c "$OUT/leneditor_web_bg.wasm" | wc -c) bytes"
