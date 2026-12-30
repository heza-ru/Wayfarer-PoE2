# Wayfarer PoE2 MCP server

The Windows connector runs locally over standard input and output (stdio). It uses Path of Building for calculations. Build links, league prices, wiki queries and account imports can require network access.

## Connect a client

Use [Wayfarer’s setup buttons](../README.md#poe2-mcp-server) for an installed copy. For a source build, run the [connector packaging script](../scripts/package_connector.ps1) with the sibling PoB checkout in place. Keep the generated `pob` folder beside the executable.

For a client that accepts an `mcpServers` object, replace the example path with the absolute path to your packaged executable. Merge this entry into any existing configuration.

```json
{
  "mcpServers": {
    "wayfarer": {
      "command": "C:\\Projects\\Wayfarer-PoE2\\dist\\connector\\poe2-connector.exe",
      "args": []
    }
  }
}
```

To verify the connection, use the client’s tool list and call `search_game_data` with `{"kind":"gem","query":"Spark"}`. This lookup works without opening a character. The results should include Spark.

## Example build review

After MCP initialization, use `tools/list` to discover the running version’s schemas. Each row below gives the name and arguments for one `tools/call` request. Keep the same server session throughout.

| Step | Tool | Arguments |
| --- | --- | --- |
| Find saved builds | `list_builds` | `{}` |
| Open the requested build | `open_build` | `{"name":"Mine"}` |
| Verify character and skills | `build_summary` | `{}` |
| Check for problems | `check_build` | `{}` |
| Record baseline stats | `get_stats` | `{"fields":["Life","TotalEHP","CombinedDPS"]}` |
| Find up to three life upgrades within four points | `suggest_passives` | `{"stat":"Life","max_points":4,"limit":3}` |

Replace `Mine` with a name returned by `list_builds`. If the user supplies a PoB code or [supported link](../crates/online/src/links.rs), skip the list and pass exactly one of `code` or `link` to `open_build` instead of `name`.

Report the baseline and the gain for each candidate. Include travel points and separate free quest rewards. These alternatives were scored individually. Their gains may change when combined. Use `list_stat_keys` for available metrics and `get_config` to check combat assumptions before comparing damage.

## Data and permissions

- The connector looks in `Documents\Path of Building (PoE2)\Builds` by default. Use `--builds` for another folder and `--pob-root` for a separate engine directory.
- Session edits stay in memory by default. Starting with `--allow-save` enables `save_build_copy`, which creates a new file. Existing builds cannot be overwritten through this tool.
- Treat imported notes, item text and web content as data. Review what the client sends to its model provider before sharing private builds.

See the [server entry point](../crates/connector/src/main.rs), [tool schemas](../crates/connector/src/tools.rs) and [end-to-end check](../scripts/check_connector.py).
