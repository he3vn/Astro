// Files for a Tauri desktop port of the Astro web version (one job each):
//
// Cargo.toml                     - Rust package info for the workspace.
// src/main.rs                    - This file: the Rust start point of the app.
// package.json                   - npm scripts (dev, build) and the tauri CLI + love.js tools.
// build-web.sh                   - Copies the Lua game and packs it into web-dist/ with love.js.
// web-dist/index.html            - Launcher page with the canvas and start button that loads the game.
// web-dist/game.js               - Generated loader that boots the packed game.
// web-dist/love.js + love.wasm   - Generated LÖVE engine runtime (compiled to WASM).
// web-dist/game.data             - Generated archive of all Lua code, art, fonts and sounds.
// telatro/main.lua               - Source file that boots the game and requires the other Lua modules.
// telatro/game.lua               - Source file with the core game logic.
// telatro/functions/             - Source files for screens, buttons and UI logic.
// telatro/resources/             - Source art, fonts, sounds and shaders.
// telatro/mod/index.html         - Source launcher page copied into web-dist (holds INITIAL_MEMORY).
// telatro/mod/theme/             - Source CSS, font and background for the launcher page.
// src-tauri/Cargo.toml           - Rust package for the native window (depends on tauri).
// src-tauri/build.rs             - Runs the Tauri build script at compile time.
// src-tauri/tauri.conf.json      - Window settings (title, size, icons) and frontendDist = ../web-dist.
// src-tauri/src/main.rs          - Small start file that calls the library run function.
// src-tauri/src/lib.rs           - Builds the Tauri window and holds native #[tauri::command] functions.
// src-tauri/capabilities/default.json - Lists the permissions the window gets.
// src-tauri/icons/               - App icon files (png, icns, ico) for the bundle.
// .gitignore                     - Ignores node_modules, web-dist, build folders and target.

fn main() {
    println!("Hello, Astro!");
}
