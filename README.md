<p align="center">
  <img src="docs/logo.png" width="112" alt="Wayfarer" />
</p>

<h1 align="center">Wayfarer</h1>

<p align="center">
  <strong>A Path of Exile 2 build planner for a first character and a finished one.</strong><br />
  Home tells you the next screen. Path of Building still does the calculations.
</p>

<p align="center">
  <img src="https://img.shields.io/github/v/release/heza-ru/Wayfarer-PoE2?style=flat-square&label=release&color=8a6a32" alt="Latest release" />
  <img src="https://img.shields.io/badge/game-1.0.1-8a6a32?style=flat-square" alt="Path of Exile 2 1.0.1" />
  <img src="https://img.shields.io/badge/Windows-10%2B-1f1a14?style=flat-square" alt="Windows" />
  <img src="https://img.shields.io/badge/license-MIT-2f6f4e?style=flat-square" alt="MIT license" />
</p>

<p align="center">
  <a href="https://github.com/heza-ru/Wayfarer-PoE2/releases/latest"><img src="https://img.shields.io/badge/Download-1.0.1-8a6a32?style=for-the-badge" alt="Download" /></a>
  <a href="https://github.com/PathOfBuildingCommunity/PathOfBuilding-PoE2"><img src="https://img.shields.io/badge/Path%20of%20Building-source-1f1a14?style=for-the-badge" alt="Path of Building" /></a>
  <a href="CREDITS.md"><img src="https://img.shields.io/badge/Credits-1f1a14?style=for-the-badge" alt="Credits" /></a>
</p>

<p align="center">
  <sub>This product isn't affiliated with or endorsed by Grinding Gear Games in any way.</sub>
</p>

<p align="center">
  <img src="docs/screenshots/home.png" width="920" alt="Wayfarer Home, with the first steps, a class to start, and the current league" />
</p>

Wayfarer follows **Path of Exile 2 1.0.1**. The app version uses that same number. When the game patches, the next release takes the new game version. The footer shows the version this copy follows, and whether GitHub has a newer release. The latest release can still be used after a patch. Some details may then be behind the live game.

## Install

1. Open the [latest release](https://github.com/heza-ru/Wayfarer-PoE2/releases/latest).
2. Download the Windows installer.
3. Start Wayfarer. Home is the first screen.

Nothing on that screen changes the game. Sign in and load a character, start an empty plan for a class, or paste a shared build.

## What changed from Path of Building

Path of Building remains the calculator. Wayfarer is a different window around it.

| | Path of Building | Wayfarer |
|---|---|---|
| First screen | A list of builds | A short guide, the current league, and a class to start |
| After a load | The full planner | Character names the first problem in plain words |
| Passives | Allocate and compare | Suggests the next points. Undo takes a change back |
| Finding a thing | Separate search boxes | Ctrl K finds a gem, item, passive, or rule |
| Loot | Not the focus of the planner | NeverSink's filter, with a link to FilterBlade |
| Prices | Trade search for an item | Market reads the current league |
| An AI app | Not built in | Ask an AI can read the open build. A connector can share the same game data |

The original planner stays at [PathOfBuildingCommunity/PathOfBuilding-PoE2](https://github.com/PathOfBuildingCommunity/PathOfBuilding-PoE2). Use it for the calculation screens that still live only there.

## First visit

1. Bring something in. Sign in, start a class, or paste a shared build.
2. Fix the character. Resistances, empty gear, and gems that no longer fit are listed first.
3. Skills and passives. See the links, then take the next points.
4. Loot and prices. A filter hides junk. The market shows what things sell for.
5. Look it up. Search, or Ask an AI, can read the open build.

Hide those steps once the screens are familiar. A new character starts from one of the ten classes in the game. Marauder and Templar are not in the game yet. There is no single best build in the app. Open a shared build, then read Character before you follow it.

## Build from source

Wayfarer is a Rust workspace and a Svelte window. Calculations stay in Path of Building's Lua, run by LuaJIT.

The public tree is the app. A full installer also needs a checkout of Path of Building for Path of Exile 2, the interface art copied from the game, and the connector build. From this folder:

```powershell
scripts\package_connector.ps1
scripts\package_app.ps1
```

The installer is written under the Cargo target folder, in `release\bundle\nsis`.

## Credits

- [Path of Building for Path of Exile 2](https://github.com/PathOfBuildingCommunity/PathOfBuilding-PoE2), Path of Building Community, copyright (c) 2016 David Gowor. MIT.
- Path of Building Redux, copyright (c) 2026 Judd. MIT.
- [NeverSink's Path of Exile 2 filter](https://github.com/NeverSinkDev/NeverSink-Filter-for-PoE2), copyright (c) 2026 NeverSink. MIT.
- Class notes from the [Path of Exile 2 Wiki](https://www.poe2wiki.net/wiki/Character_class), CC BY-NC-SA 3.0.
- Path of Exile 2 and its art belong to Grinding Gear Games.

The longer list is in [CREDITS.md](CREDITS.md). A fork of Path of Building is kept at [heza-ru/PathOfBuilding-PoE2](https://github.com/heza-ru/PathOfBuilding-PoE2).

## License

Wayfarer's own code is MIT. See [LICENSE](LICENSE). Game art and data are outside that license.
