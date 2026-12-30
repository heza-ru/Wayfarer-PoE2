<p align="center">
  <img src="docs/logo.png" width="148" alt="Wayfarer occult sigil" />
</p>

<h1 align="center">Wayfarer | Path of Exile 2 Build Planner</h1>

<p align="center">
  Wayfarer is a free <strong>Path of Exile 2 (PoE2) build planner for Windows</strong>. Import a character or a Path of Building (PoB) code to check resistances, compare gear and plan your passive skill tree. Starting your first character? Pick a class and follow the guide from Home.
</p>

<p align="center">
  <img src="https://img.shields.io/github/v/release/heza-ru/Wayfarer-PoE2?style=flat-square&label=release&color=8a1e1e" alt="Latest release" />
  <img src="https://img.shields.io/badge/game-1.0.1-8a1e1e?style=flat-square" alt="Path of Exile 2 1.0.1" />
  <img src="https://img.shields.io/badge/Windows-10%2B-1f1a14?style=flat-square" alt="Windows" />
  <img src="https://img.shields.io/badge/license-MIT-2f6f4e?style=flat-square" alt="MIT license" />
</p>

<p align="center">
  <a href="https://github.com/heza-ru/Wayfarer-PoE2/releases/latest"><img src="https://img.shields.io/badge/Download%20for%20Windows%20x64-8a1e1e?style=for-the-badge" alt="Download for Windows x64" /></a>
  <a href="#quick-start"><img src="https://img.shields.io/badge/Quick%20start-1f1a14?style=for-the-badge" alt="Quick start" /></a>
  <a href="#screenshots"><img src="https://img.shields.io/badge/Screenshots-1f1a14?style=for-the-badge" alt="Screenshots" /></a>
  <a href="#poe2-mcp-server"><img src="https://img.shields.io/badge/MCP%20server-1f1a14?style=for-the-badge" alt="MCP server" /></a>
  <a href="#build-from-source"><img src="https://img.shields.io/badge/Build%20from%20source-1f1a14?style=for-the-badge" alt="Build from source" /></a>
</p>

<p align="center">
  <img src="docs/screenshots/character.png" width="920" alt="The Character screen with equipment slots and character stats" />
</p>

## Quick start

Download the installer ending in `x64-setup.exe` from [Releases](https://github.com/heza-ru/Wayfarer-PoE2/releases/latest) and run it on Windows 10 or later. The separate `.mcpb` file is an optional Claude Desktop connector.

Open **Home** and choose a starting point.

| What you have | Where to start |
| --- | --- |
| A character in the game | Select **Sign in**, finish signing in at pathofexile.com and choose your character. |
| A build from a guide | Paste the shared link or Path of Building code and select **Open**. |
| A class you want to try | Pick a class and select **Begin**. You can plan without signing in. |

Start with **Character**. Check for low resistances, empty gear slots and gems you can no longer use. Changes you make in the planner leave your in-game character untouched.

### How do I import a Path of Building build?

On **Home**, paste a PoE2 share code or a build link and select **Open**. For Maxroll, use the `maxroll.gg/poe2/pob/…` link from the planner. A written guide URL will not load.

Wayfarer also recognizes build links from `pobb.in`, `poe.ninja`, `poe2.ninja`, `pob.codes`, `poe2db.tw`, `pastebin.com` and `rentry.co`. If the link fails, paste the original PoB code directly. See [supported URL formats](crates/online/src/links.rs).

### How do I compare gear in PoE2?

A pair of boots might give you more movement speed but cost you cold resistance. Check the tradeoff before you swap.

1. Hover over the boots in Path of Exile 2 and press <kbd>Ctrl</kbd> + <kbd>C</kbd>.
2. In **Character**, select the boots slot and expand **Try another item**.
3. Paste the item text and select **Compare**. Review the stat changes and any requirements you fall short of.
4. Select **Equip** to try the boots in your plan.

### Passive skills, support gems, loot filters and prices

| Question | What to try |
| --- | --- |
| Which nodes are worth the trip? | In **Passives**, select **Find the best passives**. Compare the gain per point including the points spent getting there. |
| Could a different support help? | Check your links in **Skills**, then use **Upgrades** to compare support swaps, gear and unique jewels. |
| How do I hide unwanted drops? | Open **Loot** for NeverSink’s filter and the link to FilterBlade. |
| What is my currency worth? | Check **Market** for prices in the current league. |

Press <kbd>Ctrl</kbd> + <kbd>K</kbd> to search for a gem, item, passive or rule.

## Screenshots

| [Home](docs/screenshots/home.png) | [Passives](docs/screenshots/passives.png) |
| --- | --- |
| ![Start a build or load a character](docs/screenshots/home.png) | ![Explore the passive tree](docs/screenshots/passives.png) |
| **[Skills](docs/screenshots/skills.png)** | **[Loot](docs/screenshots/loot.png)** |
| ![Review skills and supports](docs/screenshots/skills.png) | ![Configure a loot filter](docs/screenshots/loot.png) |

## Game version and Path of Building compatibility

Wayfarer **1.0.1** targets **Path of Exile 2 1.0.1**. The footer shows the game version your copy follows and flags newer releases. After a game patch, calculations and recommendations may lag behind the live game.

The Windows installer includes the calculation engine. You can use Wayfarer without installing Path of Building separately. Wayfarer uses [Path of Building’s PoE2 engine](https://github.com/PathOfBuildingCommunity/PathOfBuilding-PoE2) for calculations. Some detailed calculation views are available only in the original planner.

## PoE2 MCP server

Wayfarer includes a local **Model Context Protocol (MCP) server** for Path of Exile 2. It lets an assistant inspect a saved build, look up game data and test changes with Path of Building calculations.

- **Claude Desktop** · Open **Ask an AI** and select **Add to Claude Desktop**.
- **Cursor, Claude Code or Codex** · Use the matching copy button under **Connect an AI app** and apply the configuration in your client.
- **Web chat** · Review **What is copied**, then select **Copy question and build**. This shares a snapshot with the chat when you paste it.

Here’s a question to try with a connected assistant.

> Check my Witch’s build for unmet gem requirements. Which passive would give me the most life within four points? Include travel costs and list missing quest rewards separately.

The connector tests changes in memory by default. It can read saved builds and, after sign-in, load account characters. Connect only clients you trust.

[Setup and example tool calls](docs/mcp.md) · [Agent documentation index](llms.txt) · [Coding agent guide](AGENTS.md)

## Build from source

The desktop app uses Svelte and Tauri. The Rust workspace runs Path of Building’s Lua calculations through LuaJIT.

For a Windows build, install Git, Node.js with npm, Python, and the [Tauri Windows prerequisites](https://v2.tauri.app/start/prerequisites/) including Rust and the C++ build tools.

Clone both repositories side by side. The art script reads `PathOfBuilding-PoE2/src/Export/spec.lua` from the sibling checkout.

```powershell
git clone https://github.com/heza-ru/Wayfarer-PoE2.git
git clone https://github.com/heza-ru/PathOfBuilding-PoE2.git
cd Wayfarer-PoE2
npm ci --prefix app
```

The installer also needs a local Path of Exile 2 installation and a wallpaper ZIP. The ZIP must contain the eight loading screens listed in [the art script](scripts/game_art.py) under `3840x2160/`, including `3840x2160_ACT1_LoadingScreen.png`. Replace both example paths below with your own.

```powershell
python -m pip install pillow pyooz
python .\scripts\game_art.py "D:\Games\Path of Exile 2" "D:\Art\wallpapers.zip"
.\scripts\package_connector.ps1
.\scripts\package_app.ps1
```

Build the connector first because the desktop installer bundles it. The installer lands in `release\bundle\nsis\` under the Cargo target directory.

## Credits and license

Wayfarer’s code is [MIT licensed](LICENSE). Path of Exile 2 art and game data belong to Grinding Gear Games and are excluded from that license.

See [CREDITS.md](CREDITS.md) for attribution and license details for Path of Building, Path of Building Redux, NeverSink’s filter and the Path of Exile 2 Wiki.

This product isn't affiliated with or endorsed by Grinding Gear Games in any way.
