# Working on Wayfarer

Wayfarer is a Windows PoE2 planner. Start with the [README](README.md) for installation and [MCP guide](docs/mcp.md) for assistant integrations.

## Where to make changes

| Task | Start here |
| --- | --- |
| Navigation, screens and shared Svelte components | [App.svelte](app/src/App.svelte), [views](app/src/views), [lib](app/src/lib) |
| Desktop commands and bundled resources | [Tauri entry point](app/src-tauri/src/main.rs), [bundle configuration](app/src-tauri/tauri.conf.json) |
| Build actions, undo and saved files | [core](crates/core/src), [builds](crates/builds/src) |
| Path of Building calculations | [Rust engine bridge](crates/pob-engine/src), sibling PathOfBuilding-PoE2 checkout |
| Sign-in, shared links and league data | [account](crates/account/src), [online](crates/online/src) |
| Loot filters | [filters](crates/filters/src) |
| MCP transport and tools | [main.rs](crates/connector/src/main.rs), [tools.rs](crates/connector/src/tools.rs) |

Use engine results for character stats. Keep MCP protocol output on stdout and logs on stderr. Preserve the connector’s default in-memory editing behavior. Use sample builds for testing and keep personal account data out of fixtures.

## Checks from the repository root

- UI changes: run `npm ci --prefix app` once, then `npm run check --prefix app` and `npm run build --prefix app`.
- Rust changes: use `cargo test -p poe2-online` for the link parser or select the affected package from its Cargo.toml. Use `cargo test --workspace` with the desktop build prerequisites installed.
- Connector changes: after packaging, run the following in PowerShell with a sample PoE2 XML build. The check uses a temporary builds directory and calls online services.

```powershell
python .\scripts\check_connector.py .\dist\connector\poe2-connector.exe .\dist\connector\pob "C:\Fixtures\sample.xml"
```

For packaging, follow [Build from source](README.md#build-from-source). The packaging scripts recreate their output directories. Keep generated assets and personal files out of commits.

When changing tool arguments, update [the examples](docs/mcp.md) and [connector check](scripts/check_connector.py) together. For game updates, compare the version in [Cargo.toml](Cargo.toml), [package.json](app/package.json) and [Tauri configuration](app/src-tauri/tauri.conf.json) with the README and [llms.txt](llms.txt). Report the checks you ran and any missing dependencies.
