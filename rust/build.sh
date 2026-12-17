#!/bin/sh
# Builds the Rust version of Orbit into ../wasm (served by orbit-rs.html).
# Needs: rustup target add wasm32-unknown-unknown; cargo install wasm-bindgen-cli --version 0.2.130
# Optional: wasm-opt (binaryen) on PATH shrinks the output.
set -e
cd "$(dirname "$0")"
cargo build --release --target wasm32-unknown-unknown
wasm-bindgen --target web --no-typescript --out-dir ../wasm target/wasm32-unknown-unknown/release/orbit.wasm
if command -v wasm-opt >/dev/null 2>&1; then
  wasm-opt -Os --enable-bulk-memory --enable-nontrapping-float-to-int --enable-sign-ext --enable-mutable-globals -o ../wasm/orbit_bg.wasm ../wasm/orbit_bg.wasm
fi
ls -l ../wasm
