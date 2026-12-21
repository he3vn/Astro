<div align="center">

<img src="assets/astroloader.jpeg" width="160">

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
> **AI disclosure:** No generative AI or assisted code was used in the development of this app aprt from polishing and the terminal ui/Fixing bugs/Renaming help and varialbes


<div align="center">
<a href="assets/astroloader.jpeg"><img src="docs/media/trailer.gif" width="100%"></a>

<img src="docs/media/title.jpg" width="32%" alt="Title screen"> <img src="docs/media/pvp-blind.jpg" width="32%" alt="A PvP blind online"> <img src="docs/media/battle-royale.jpg" width="32%" alt="Battle Royale">
<img src="docs/media/forge.jpg" width="32%" alt="Drawing a joker in the Forge"> <img src="docs/media/workshop.jpg" width="32%" alt="The mod Workshop"> <img src="docs/media/casino.jpg" width="32%" alt="The Casino">
</div>

## Install

### macOS & Linux (One-line installer)
Run this in your terminal (no Rust required) — it installs `astro` and starts the game:
```sh
curl -fsSL https://raw.githubusercontent.com/he3vn/Astro/main/install.sh | sh
```
After installing, just type `astro` in your terminal anytime to play.

### Windows
Download `astro-windows-x86_64.exe` from the [Latest Release](https://github.com/he3vn/Astro/releases/latest) and run it (or type `astro` in your terminal if added to PATH).

## Roadmap

### Phase 1: Core Engine (Rust + Macroquad)
- [X] Set up Macroquad project structure, windowing, and asset loader
- [X] Implement card, deck, hand, and poker hand evaluation logic
- [X] Build the blind progression loop (Small / Big / Boss Blinds, Antes, scoring)
- [X] Add Shop, economy (money, interest), Tarots, Planets, and core Jokers
- [X] Make it teraminal based then build Ui
- [ ] Build UI layout (cards, buttons, menus, HUD, Tally Joker readouts)

### Phase 2: Online Multiplayer
- [ ] Design client-server protocol (WebSockets / TCP in Rust)
- [ ] Build matchmaking & lobby server (1v1 and parties up to 8)
- [ ] Sync game state, PvP blinds, and reconnect handling
- [ ] Add casual, ranked, and Battle Royale modes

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
clear =clear all the cards
play=plays ur cards u js do p and the indices or like position of each card for example p 1 2 3 plays the second first 3 cards
discard=discard ur cards u selected by their indices again
sort=sorts it by rank
buy= you can buy a joker ima add tarot later and use <slot>
sell= you can sell a joker with <slot>
rerol=rerolls the shop
next=advances to next blind
quit=exists the game

## Install

Get the file for your device from the [latest release](https://github.com/he3vn/Astro/releases/latest):

| Device | File | You need |
|---|---|---|
| Windows | `AstroLauncher-2.1-windows-x64.zip` | Balatro on Steam |
| macOS | `AstroLauncher-2.1-macos.zip` | Balatro on Steam |
| Linux | `AstroLauncher-2.1-linux-x86_64.tar.gz` | Balatro on Steam |

<div align="center">
<img src="docs/screenshots/launcher.png" width="75%" alt="The launcher on PC">
</div>

<details open>
<summary><b>Windows</b></summary>

Unzip it anywhere and open `Astro.exe`. Windows will probably warn you about an unknown publisher — click **More info**, then **Run anyway**.

</details>

<details>
<summary><b>macOS</b></summary>

Unzip and put `Astro` in Applications. The app isn't signed by Apple, so the first time you have to right-click it, **Open**, then **Open** again. If macOS says it's damaged, run this in Terminal:

```bash
xattr -cr "/Applications/Astro.app"
