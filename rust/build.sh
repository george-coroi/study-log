#!/bin/sh
# Builds Orbit (Rust) into ../wasm, which index.html loads through ../boot.js.
# Needs: rustup target add wasm32-unknown-unknown; cargo install wasm-bindgen-cli --version 0.2.130
# Optional: wasm-opt (binaryen) on PATH shrinks the output.
set -e
cd "$(dirname "$0")"
cargo build --release --target wasm32-unknown-unknown
wasm-bindgen --target web --no-typescript --out-dir ../wasm target/wasm32-unknown-unknown/release/orbit.wasm
if command -v wasm-opt >/dev/null 2>&1; then
  wasm-opt -Os --enable-bulk-memory --enable-nontrapping-float-to-int --enable-sign-ext --enable-mutable-globals -o ../wasm/orbit_bg.wasm ../wasm/orbit_bg.wasm
fi
# stamp the build into boot.js, so browsers fetch the new glue and wasm together
v=$(cat ../wasm/orbit.js ../wasm/orbit_bg.wasm | sha1sum | cut -c1-10)
sed -i "s/^var V = '[^']*';/var V = '$v';/" ../boot.js
../stamp.sh
ls -l ../wasm
echo "build $v"
