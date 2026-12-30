# Wayfarer

A Path of Exile 2 build planner and guide for a first character and for a finished one.

Wayfarer follows **Path of Exile 2 1.0.1**. The app version uses that same number, so a release named 1.0.1 is the planner for game version 1.0.1. When the game patches, the next Wayfarer release takes the new game version.

This product isn't affiliated with or endorsed by Grinding Gear Games in any way.

![Wayfarer logo](docs/logo.png)

## Download

1. Open the [latest release](https://github.com/heza-ru/wayfarer-poe2/releases/latest).
2. Download the Windows installer.
3. Start Wayfarer. Home is the first screen.

Nothing on that screen changes the game. You can sign in and load a character, start an empty plan for a class, or paste a shared build.

If GitHub has a newer release, Wayfarer says so. If this copy is already the latest release, it still says which game version it follows. You can keep using it. If the game has patched since that release, some details may be behind the live game.

## First time

Home keeps a short path, from the first click to the later screens:

1. Bring something in. Sign in, start a class, or paste a shared build.
2. Fix the character. Resistances, empty gear, and gems that no longer fit are listed in plain words.
3. Skills and passives. Passives can suggest the next points. Undo takes a change back.
4. Loot and prices. A filter hides junk. The market shows what things sell for.
5. Look it up. Search, Ctrl K, finds a gem, item, or rule. Ask an AI can read the open build.

Hide those steps once the screens are familiar. Show the steps brings them back.

A new character starts from one of the ten classes in the game: Witch, Ranger, Duelist, Shadow, Warrior, Sorceress, Huntress, Mercenary, Monk, and Druid. Marauder and Templar are not in the game yet. An ascendancy can wait until after a trial.

There is no single best build in the app. Open a shared build, then read Character before you follow it.

## Screenshots

Home, for a first visit or a return:

![Home](docs/screenshots/home.png)

A character that is already open, with the first problem named:

![Continue](docs/screenshots/continue.png)

The character sheet:

![Character](docs/screenshots/character.png)

The passive tree:

![Passives](docs/screenshots/passives.png)

Skills:

![Skills](docs/screenshots/skills.png)

NeverSink's loot filter:

![Loot filter](docs/screenshots/loot.png)

## What changed from Path of Building

Path of Building is still the calculator. Wayfarer is a different window around that calculator, meant to be easier to start.

- Home is a guide, not only a list of builds. It names the current league, the class you might start, and the next screen to open.
- The window uses the game's own interface art, with the disclaimer Grinding Gear Games asks third-party tools to show.
- Several characters can be kept, and opening one replaces the copy in the app so old skills, items, and settings do not stay behind.
- Character says what to fix first, in plain words.
- Passives can suggest the next points. Undo and redo cover the change.
- Search, Ctrl K, finds a gem, item, passive, or rule from any screen.
- Loot starts from NeverSink's filter, with credit, and links to FilterBlade and NeverSink's GitHub.
- Market reads trade prices for the current league.
- Ask an AI can copy the open build, and a connector can give the same game data to an AI app.
- The footer shows the game version this copy follows, and whether GitHub has a newer release.

Wayfarer does not replace Path of Building for every calculation screen Path of Building already has. The original planner remains at [PathOfBuildingCommunity/PathOfBuilding-PoE2](https://github.com/PathOfBuildingCommunity/PathOfBuilding-PoE2).

## Credits

- [Path of Building for Path of Exile 2](https://github.com/PathOfBuildingCommunity/PathOfBuilding-PoE2), Path of Building Community, copyright (c) 2016 David Gowor. MIT.
- Path of Building Redux, copyright (c) 2026 Judd. MIT.
- [NeverSink's Path of Exile 2 filter](https://github.com/NeverSinkDev/NeverSink-Filter-for-PoE2), copyright (c) 2026 NeverSink. MIT.
- Class notes from the [Path of Exile 2 Wiki](https://www.poe2wiki.net/wiki/Character_class), CC BY-NC-SA 3.0.
- Path of Exile 2 and its art belong to Grinding Gear Games.

The longer list is in [CREDITS.md](CREDITS.md).

A fork of Path of Building, kept so the upstream project is easy to find from this account: [heza-ru/PathOfBuilding-PoE2](https://github.com/heza-ru/PathOfBuilding-PoE2).

## Build from source

Wayfarer is a Rust workspace and a Svelte window. Calculations stay in Path of Building's Lua, run by LuaJIT.

You need the sibling checkout `PathOfBuilding-PoE2`, the art folder produced for the app, and the connector build. Then, from this folder:

```powershell
$env:CARGO_HOME = "$PWD\..\.cargo-home"
scripts\package_connector.ps1
scripts\package_app.ps1
```

The installer is written under the Cargo target folder, in `release\bundle\nsis`.

## License

Wayfarer's own code is MIT. See [LICENSE](LICENSE). Game art and data are not covered by that license.
