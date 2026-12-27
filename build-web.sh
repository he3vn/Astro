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
"$PYTHON" - <<'PY'
import os, pathlib
# Split the large game.data file into Cloudflare-Pages-friendly chunks
# (Pages limits each file to 25 MiB). Patch game.js to fetch and join them.
out = pathlib.Path("web-dist")
gd = out / "game.data"
if gd.exists():
    js = out / "game.js"
    s = js.read_text(encoding="utf-8")
    marker = "    function fetchRemotePackage(packageName, packageSize, callback, errback) {"
    if marker in s:
        start = s.index(marker)
        end = s.index("    function handleError(error) {", start)
        new = '''    function fetchRemotePackage(packageName, packageSize, callback, errback) {
      var chunks = [];
      var idx = 0;
      var triedOriginal = false;
      function finish() {
        var total = 0;
        for (var c = 0; c < chunks.length; c++) total += chunks[c].byteLength;
        var buf = new ArrayBuffer(total);
        var view = new Uint8Array(buf);
        var off = 0;
        for (var c = 0; c < chunks.length; c++) { view.set(new Uint8Array(chunks[c]), off); off += chunks[c].byteLength; }
        callback(buf);
      }
      function fetchOne(url, onDone) {
        var xhr = new XMLHttpRequest();
        xhr.open('GET', url, true);
        xhr.responseType = 'arraybuffer';
        xhr.onload = function() {
          if (xhr.status == 200 || xhr.status == 304 || xhr.status == 206 || (xhr.status == 0 && xhr.response)) {
            onDone(true, xhr.response);
          } else if (xhr.status == 404) {
            onDone(false, null);
          } else {
            throw new Error(xhr.statusText + " : " + xhr.responseURL);
          }
        };
        xhr.onerror = function() { throw new Error("NetworkError for: " + url); };
        xhr.send(null);
      }
      function nextChunk() {
        var suf = String(idx);
        while (suf.length < 3) suf = '0' + suf;
        fetchOne(packageName + '.' + suf, function(ok, data) {
          var isChunk = ok && data && data.byteLength > 0 && new Uint8Array(data)[0] !== 60;
          if (isChunk) {
            chunks.push(data);
            idx++;
            nextChunk();
          } else {
            if (idx === 0 && !triedOriginal) {
              triedOriginal = true;
              fetchOne(packageName, function(ok2, data2) {
                var isOrig = ok2 && data2 && data2.byteLength > 0 && new Uint8Array(data2)[0] !== 60;
                if (isOrig) { chunks.push(data2); finish(); }
                else { errback(new Error("not found: " + packageName)); }
              });
            } else {
              if (chunks.length === 0) { errback(new Error("no chunks for: " + packageName)); }
              else { finish(); }
            }
          }
        });
      }
      nextChunk();
    };
'''
        js.write_text(s[:start] + new + "\n" + s[end:], encoding="utf-8")
    # split game.data into 20MiB chunks
    import subprocess
    subprocess.run(["split", "-d", "-a", "3", "-b", "20m", str(gd), str(out / "game.data.")], check=True)
    gd.unlink()
    print("Split game.data into Cloudflare-sized chunks")
PY
rm -rf "$BUILD"
echo "Sir love.js has been bundled in $OUT"