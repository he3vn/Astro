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
files = list(pathlib.Path("web-dist").rglob("love.js"))
if not files:
    print("Warning: love.js not found under web-dist; skipping sync patch")
else:
    p = files[0]
    s = p.read_text(encoding="utf-8")
    old = 'window.addEventListener("beforeunload",function(event){FS.syncfs(false,function(err){if(err){Module["printErr"](err)}})})'
    new = old + ';window.__astroSyncFS=function(cb){FS.syncfs(false,function(err){if(err){Module["printErr"](err)}if(cb){cb()}})};setInterval(function(){FS.syncfs(false,function(err){if(err){Module["printErr"](err)}})},5000);window.addEventListener("pagehide",function(){FS.syncfs(false,function(){})});document.addEventListener("visibilitychange",function(){if(document.hidden){FS.syncfs(false,function(){})}});window.__astroFS=FS;'
    if old in s:
        p.write_text(s.replace(old, new), encoding="utf-8")
    else:
        print("Warning: sync patch pattern not found in", p)
PY
rm -rf "$BUILD"
echo "Sir love.js has been bundled in $OUT"