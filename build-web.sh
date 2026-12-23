#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"
SRC="telatro"
BUILD=".build-src"
OUT="web-dist"
rm -rf "$BUILD" "$OUT"
mkdir -p "$BUILD"
cp -R "$SRC"/engine "$SRC"/functions "$SRC"/localization "$SRC"/resources "$BUILD"/
cp -R "$SRC"/*.lua "$SRC"/version.jkr "$BUILD"/
rm -rf "$BUILD"/resources/textures_preresize
MEMORY="${MEMORY:-402653184}" #Crazy when i learnt about this thought i could make my sh use 0 memory
npx love.js "$BUILD" "$OUT" -t Astro -m "$MEMORY" -c -v
cp -R "$SRC"/mod/. "$OUT"/
MEMORY="$MEMORY" python3 -c '
import os,pathlib
p=pathlib.Path("web-dist/index.html")
p.write_text(p.read_text().replace("INITIAL_MEMORY: 1149289489", "INITIAL_MEMORY: " + os.environ["MEMORY"]))'
rm -rf "$BUILD"
echo "Sir love.js has been bundled in $OUT"