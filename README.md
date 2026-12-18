<div align="center">

<img src="assets/astroloader.jpeg" width="160">

# Astro

**[Balatro](https://www.playbalatro.com/), but online: play 1v1 or in parties of up to 8 in Rust**

[![Latest release](https://img.shields.io/github/v/release/he3vn/Astro?include_prereleases&label=version&color=fe5f55)](https://github.com/he3vn/Astro/releases/latest)
[![Downloads](https://img.shields.io/github/downloads/he3vn/Astro/total?color=009dff)](https://github.com/he3vn/Astro/releases)
![Windows](https://img.shields.io/badge/Windows-supported-0078d4?logo=windows&logoColor=white)
![macOS](https://img.shields.io/badge/macOS-supported-555555?logo=apple&logoColor=white)
![Linux](https://img.shields.io/badge/Linux-supported-f0b400?logo=linux&logoColor=black)
![Android](https://img.shields.io/badge/Android-supported-3ddc84?logo=android&logoColor=white)
![iOS](https://img.shields.io/badge/iPhone%20%7C%20iPad-sideload-000000?logo=apple&logoColor=white)
![Languages](https://img.shields.io/badge/languages-EN%20%7C%20FR%20%7C%20ES-8a63d2)

[**Download**](https://github.com/he3vn/Astro/releases/latest) &nbsp;·&nbsp; [Install guide](#install) &nbsp;·&nbsp; [Changelog](CHANGELOG.md) &nbsp;·&nbsp; [Report a bug](https://github.com/he3vn/Astro/issues) &nbsp;·&nbsp; [Discord](https://discord.gg/uu4pu8NySP) &nbsp;·&nbsp; [Ko-fi](https://ko-fi.com/jupiteriansoull)

</div>


> [!IMPORTANT]
> Pls buy Balatro to support the devs — this is just a fan-made port!

> [!NOTE]
> **AI disclosure:** No generative AI or assisted code was used in the development of this app.

<div align="center">
<a href="assets/astroloader.jpeg"><img src="docs/media/trailer.gif" width="100%"></a>

<img src="docs/media/title.jpg" width="32%" alt="Title screen"> <img src="docs/media/pvp-blind.jpg" width="32%" alt="A PvP blind online"> <img src="docs/media/battle-royale.jpg" width="32%" alt="Battle Royale">
<img src="docs/media/forge.jpg" width="32%" alt="Drawing a joker in the Forge"> <img src="docs/media/workshop.jpg" width="32%" alt="The mod Workshop"> <img src="docs/media/casino.jpg" width="32%" alt="The Casino">
</div>

## Features (To be added)

- Online multiplayer: 1v1 and parties up to 8, casual or ranked, with friends or random players, cross-platform between PC and mobile.
- 4 new stakes after Gold Stake (for the masochists out there /s)
- Custom runs with lots of customizable settings/rules, plus daily runs, random runs, and a dedicated speedrun mode!
- The Forge: make your own mods directly via the game's own editor, make new content (jokers, decks, tarots, and more), and share them via the Workshop.
- Integrated mods support: Workshop with almost all existing mods made by the awesome community, so now mods are for EVERYONE!!
- The Casino: quests, cosmetics, minigames, and more!
- New progression system: XP, levels, quests, and 200+ achievements
- Lots of QoL changes, including Tally Joker (a line under each Joker with its numbers), game speed change, higher FPS cap, portrait mode for mobile, multiple input types support (controller, touch controls, keyboard, trackpad...), and way more features for you to discover!!
- English, French, and Spanish translations
- As well as much more, but the rest is for you to discover! Have fun!

See the [changelog](CHANGELOG.md) for a more detailed breakdown of all the changes and features made by Astro.

## Install

Get the file for your device from the [latest release](https://github.com/he3vn/Astro/releases/latest):

| Device | File | You need |
|---|---|---|
| Windows | `AstroLauncher-2.1-windows-x64.zip` | Balatro on Steam |
| macOS | `AstroLauncher-2.1-macos.zip` | Balatro on Steam |
| Linux | `AstroLauncher-2.1-linux-x86_64.tar.gz` | Balatro on Steam |
| Android | `AstroLauncher-2.1-android.apk` | Balatro from Google Play |
| iPhone / iPad | No release file yet: the IPA comes from the Build iOS IPA workflow ([guide](tools/release/ios/README.md)) | Balatro on Steam, plus AltStore or SideStore |

<div align="center">
<img src="docs/screenshots/launcher.png" width="49%" alt="The launcher on PC">
<img src="docs/screenshots/phone-launcher.png" width="49%" alt="The launcher on Android">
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