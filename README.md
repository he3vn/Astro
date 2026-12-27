<div align="center">

<img src="old/macroquad-rust/assets/astroloader.jpeg" width="160">

# Astro

**[Balatro](https://www.playbalatro.com/), but in rust: play 1v1 or in parties of up to 8 in Rust**

[![Latest release](https://img.shields.io/github/v/release/he3vn/Astro?include_prereleases&label=version&color=fe5f55)](https://github.com/he3vn/Astro/releases/latest)
[![Downloads](https://img.shields.io/github/downloads/he3vn/Astro/total?color=009dff)](https://github.com/he3vn/Astro/releases)
![Windows](https://img.shields.io/badge/Windows-supported-0078d4?logo=windows&logoColor=white)
![macOS](https://img.shields.io/badge/macOS-supported-555555?logo=apple&logoColor=white)
![Linux](https://img.shields.io/badge/Linux-supported-f0b400?logo=linux&logoColor=black)
![Languages](https://img.shields.io/badge/languages-EN%20%7C%20FR%20%7C%20ES-8a63d2)

[**Download**](https://github.com/he3vn/Astro/releases/latest) &nbsp;·&nbsp; [Install guide](#install) &nbsp;·&nbsp; [Changelog](CHANGELOG.md) &nbsp;·&nbsp; [Report a bug](https://github.com/he3vn/Astro/issues) &nbsp;·&nbsp; [Discord](https://discord.gg/uu4pu8NySP) &nbsp;·&nbsp;

</div>


> [!IMPORTANT]
> Pls buy Balatro to support the devs,this is just a fan-made port

> [!NOTE]
> **AI disclosure:** AI was used for polishing, the terminal UI, bug fixes, web support (WASM + xterm.js), and setting up GitHub Pages/Releases.

<div align="center">
<a href="old/macroquad-rust/assets/astroloader.jpeg"><img src="old/macroquad-rust/assets/astroloader.jpeg" width="100%"></a>

| | | |
| :---: | :---: | :---: |
| <img src="old/macroquad-rust/assets/images/SCR-20261221-blku.png" width="100%" alt="Screenshot 1"> | <img src="old/macroquad-rust/assets/images/SCR-20261221-bnyo.png" width="100%" alt="Screenshot 2"> | <img src="old/macroquad-rust/assets/images/SCR-20261221-bopi.png" width="100%" alt="Screenshot 3"> |
</div>

## Install

### macOS & Linux (One-line installer)

Week 9 (old Rust version):
```sh
curl -fsSL https://raw.githubusercontent.com/he3vn/Astro/main/install.sh | sh
```

Week 10 (new Tauri version):
```sh
curl -fsSL https://raw.githubusercontent.com/he3vn/Astro/main/install-week10.sh | sh
```
After installing, just type `astro` in your terminal anytime to play.

### Windows
- Week 9 (old Rust version): download `astro-windows-x86_64.exe` from the [Latest Release](https://github.com/he3vn/Astro/releases/latest) and run it.
- Week 10 (new Tauri version): download the week10 setup exe from the [Latest Release](https://github.com/he3vn/Astro/releases/latest) and run it.

Or run this in PowerShell (week 9):
```powershell
irm https://github.com/he3vn/Astro/releases/latest/download/astro-windows-x86_64.exe -OutFile astro.exe; .\astro.exe
```

### Play in your browser
- Week 9 (old Rust version): https://he3vn.github.io/Astro/
- Week 10 (new version): https://bitastro.pages.dev/
Both run in your browser. No install needed.

## Roadmap

### Phase 1: Core Engine (Rust + Macroquad)
- [X] Set up Macroquad project structure, windowing, and asset loader
- [X] Implement card, deck, hand, and poker hand evaluation logic
- [X] Build the blind progression loop (Small / Big / Boss Blinds, Antes, scoring)
- [X] Add Shop, economy (money, interest), Tarots, Planets, and core Jokers
- [X] Make it teraminal based then build Ui
- [X] Build UI layout (cards, buttons, menus, HUD, Tally Joker readouts)

### Phase 2: Online Multiplayer
- [X] Design client-server protocol (WebSockets / TCP in Rust)
- [X] Build matchmaking & lobby server (1v1 and parties up to 8)
- [X] Sync game state, PvP blinds, and reconnect handling
- [X] Add casual, ranked, and Battle Royale modes

### Phase 3: Extra Content & Tools
- [ ] Add 4 new stakes after Gold Stake
- [ ] Custom runs, daily runs, random runs, and speedrun mode
- [ ] The Forge (in-game editor for jokers, decks, and tarots)
- [ ] Workshop / mod integration
- [ ] The Casino (quests, cosmetics, minigames)
- [ ] Progression system (XP, levels, quests, 200+ achievements)

### Phase 4: Polish & Release
- [ ] Add controller, keyboard, and trackpad input support
- [ ] Add English, French, and Spanish translations
- [ ] Add game speed toggle and uncapped/high FPS option
- [ ] Set up GitHub Actions builds for Windows, macOS, and Linux
- [ ] Write installer/launcher, auto-updater, and crash reporting

## How to play
Instructions are in the game but if you need
clear =clear all the cards,
play=plays ur cards u js do p and the indices or like position of each card for example p 1 2 3 plays the second first 3 cards,
discard=discard ur cards u selected by their indices again
sort=sorts it by rank,
buy= you can buy a joker ima add tarot later and use <slot>,
sell= you can sell a joker with <slot>,
rerol=rerolls the shop,
next=advances to next blind,
quit=exists the game



## Credits

- Balatro by LocalThunk (concept and game).
- The web UI part (telatro) is based on telatro by infiniti20. Credit to them.
- Rust port and web demo by he3vn.

Thanks for original creator of Balatro for concept and making