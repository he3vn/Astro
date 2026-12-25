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
PYTHON="$(command -v python3 || command -v python)"
MEMORY="$MEMORY" "$PYTHON" -c '
import os,pathlib
p=pathlib.Path("web-dist/index.html")
p.write_text(p.read_text().replace("INITIAL_MEMORY: 1149289489", "INITIAL_MEMORY: " + os.environ["MEMORY"]))'
"$PYTHON" - <<'PY'
import pathlib
p = pathlib.Path("web-dist/love.js")
s = p.read_text()
old = 'window.addEventListener("beforeunload",function(event){FS.syncfs(false,function(err){if(err){Module["printErr"](err)}})})'
new = old + ';window.__astroSyncFS=function(cb){FS.syncfs(false,function(err){if(err){Module["printErr"](err)}if(cb){cb()}})};setInterval(function(){FS.syncfs(false,function(err){if(err){Module["printErr"](err)}})},5000);window.addEventListener("pagehide",function(){FS.syncfs(false,function(){})});document.addEventListener("visibilitychange",function(){if(document.hidden){FS.syncfs(false,function(){})}});'
if old not in s:
    raise SystemExit("sync patch failed: pattern not found in web-dist/love.js")
p.write_text(s.replace(old, new))
PY
rm -rf "$BUILD"
echo "Sir love.js has been bundled in $OUT"