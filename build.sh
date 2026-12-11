#!/usr/bin/env bash
# Builds the site into an output folder: ./build.sh [release|fast] [out-dir]
set -euo pipefail
cd "$(dirname "$0")"
profile="${1:-release}"
out="${2:-docs}"
cargo build --target wasm32-unknown-unknown --profile "$profile"
rm -rf "$out/pkg" "$out/assets"
mkdir -p "$out"
wasm-bindgen --target web --no-typescript ${KEEP_DEBUG:+--keep-debug} --out-dir "$out/pkg" \
  "target/wasm32-unknown-unknown/$profile/portfolio.wasm"
if [ "$profile" = release ] && command -v wasm-opt >/dev/null; then
  wasm-opt -O3 --enable-bulk-memory --enable-nontrapping-float-to-int --enable-sign-ext --enable-mutable-globals \
    "$out/pkg/portfolio_bg.wasm" -o "$out/pkg/portfolio_bg.wasm"
fi
cp -r assets "$out/assets"
(cd assets && find . -type f ! -path './fonts/licenses/*' | sed 's|^\./||' | sort \
  | awk 'BEGIN{printf "["} {printf "%s\"%s\"", (NR>1?",":""), $0} END{print "]"}') > "$out/assets.json"
rm -rf "$out/sfx" "$out/music"
cp -r web/* "$out/"
touch "$out/.nojekyll"
