//! The tools an assistant sees, and how each one maps to the engine.

use std::cell::Cell;

use anyhow::{bail, Context, Result};
use pob_engine::EngineHandle;
use poe2_account::Account;
use poe2_builds::BuildFolder;
use poe2_online::Online;
use serde_json::{json, Map, Value};

/// What a tool can change. Clients use this to decide when to ask the user.
#[derive(Clone, Copy, PartialEq)]
enum Access {
    Read,
    /// Changes the copy in memory only
    Try,
    /// Adds a file to the builds folder
    Save,
}

enum Action {
    /// An engine method that works without an open build
    Data(&'static str),
    /// An engine method for the open build. Both kinds take the arguments as they are.
    Engine(&'static str),
    /// Like `Engine`, but replies with the stats that changed
    Change(&'static str),
    NewBuild,
    ListBuilds,
    OpenBuild,
    ListCharacters,
    OpenCharacter,
    CompareBuild,
    SaveCopy,
    ExportText,
    /// Finds upgrades with an engine optimiser; the arguments are renamed for it
    Optimise(&'static str),
    TradeLink,
    Prices,
    Leagues,
    Castles,
    WikiSearch,
    WikiPage,
}

struct Tool {
    name: &'static str,
    description: &'static str,
    access: Access,
    schema: Value,
    action: Action,
}

pub struct Tools {
    engine: EngineHandle,
    builds: BuildFolder,
    online: Online,
    account: Account,
    tools: Vec<Tool>,
    /// The engine starts with an empty character, which must not be mistaken for the user's
    build_open: Cell<bool>,
}

/// Reported when they change after an edit
const KEY_STATS: &[&str] = &[
    "CombinedDPS", "FullDPS", "TotalEHP", "Life", "EnergyShield", "Mana", "SpiritUnreserved", "Armour", "Evasion", "BlockChance",
    "FireResist", "ColdResist", "LightningResist", "ChaosResist", "EffectiveMovementSpeedMod",
];

fn changes(before: &Value, after: &Value) -> Value {
    let changed: Map<String, Value> = KEY_STATS
        .iter()
        .filter(|stat| before[**stat] != after[**stat])
        .map(|stat| (stat.to_string(), json!({ "from": before[*stat], "to": after[*stat] })))
        .collect();
    json!({ "done": true, "changed": changed })
}

fn object(properties: Value, required: &[&str]) -> Value {
    json!({ "type": "object", "properties": properties, "required": required, "additionalProperties": false })
}

fn text(description: &str) -> Value {
    json!({ "type": "string", "description": description })
}

fn integer(description: &str) -> Value {
    json!({ "type": "integer", "description": description })
}

fn catalogue() -> Vec<Tool> {
    use Access::{Read, Save, Try};
    use Action::{Change, Data, Engine};
    let tool = |name, access, action, description, schema| Tool { name, description, access, schema, action };
    let none = || object(json!({}), &[]);
    let source = json!({
        "name": text("A name from list_builds"),
        "code": text("A Path of Building share code"),
        "link": text("A share link from maxroll.gg/poe2/pob, pobb.in, poe.ninja/poe2/pob, pob.codes, poe2db.tw, pastebin.com or rentry.co")
    });

    vec![
        // Game data
        tool(
            "search_game_data",
            Read,
            Data("ai_search_data"),
            "Look up Path of Exile 2 game data. Every word of the query must match the name or text. \
             Kinds: gem (skills and supports), base (item types), unique, modifier (what gear can roll, with tiers and where), rune (runes and soul cores), \
             monster (those usable as spectres or beasts), area, keyword (the game's own rules text), essence, emotion (what liquid emotions do to jewels), anoint (notables an amulet can have, with the emotions needed), affinity, charm_empowerment, currency (names only). For passives use search_passives.",
            object(
                json!({
                    "kind": { "type": "string", "enum": ["gem", "base", "unique", "modifier", "rune", "monster", "area", "keyword", "essence", "emotion", "anoint", "affinity", "charm_empowerment", "currency"] },
                    "query": text("Words to match, such as 'spirit amulet'. Empty lists everything."),
                    "limit": integer("Results to return, 1-50 (default 10)")
                }),
                &["kind", "query"],
            ),
        ),
        tool("game_data_kinds", Read, Data("ai_data_kinds"), "How many entries each kind of game data has, and the passive tree version.", none()),
        // Builds
        tool("list_builds", Read, Action::ListBuilds, "The user's saved Path of Building builds, most recent first.", none()),
        tool(
            "open_build",
            Try,
            Action::OpenBuild,
            "Open a build into memory, replacing the one that was open, and return its summary. Give a name, a code or a link. The saved file is never changed.",
            object(source.clone(), &[]),
        ),
        tool("list_characters", Read, Action::ListCharacters, "The user's characters in the game right now. Works after they have signed in from the companion app.", none()),
        tool(
            "open_character",
            Try,
            Action::OpenCharacter,
            "Load one of the user's characters into memory exactly as it is in the game, replacing the build that was open, and return its summary.",
            object(json!({ "name": text("A name from list_characters") }), &["name"]),
        ),
        tool(
            "new_build",
            Try,
            Action::NewBuild,
            "Start an empty character in memory, replacing the build that was open, and return its summary.",
            object(json!({ "class": text("Class name, such as Witch"), "ascendancy": text("Ascendancy name, optional") }), &["class"]),
        ),
        tool("list_classes", Read, Data("list_classes"), "Every class and its ascendancies.", none()),
        tool("build_summary", Read, Engine("build_summary"), "Short overview of the open build: class, level, main skill, defences, damage and points.", none()),
        tool(
            "check_build",
            Read,
            Engine("sanity_check"),
            "Find problems in the open build, such as uncapped resistances, unmet requirements or unused points, each with a severity and suggested fix. A good first step for 'how do I improve this'.",
            none(),
        ),
        tool("get_items", Read, Engine("ai_items"), "Equipped items with their modifiers, and the empty slots.", none()),
        tool("get_skills", Read, Engine("ai_skills"), "Skill groups with their gems, levels and supports. The group and index numbers are used by the gem tools.", none()),
        tool("get_passives", Read, Engine("ai_passives"), "Allocated keystones, notables, ascendancy passives, jewel sockets and small passive totals.", none()),
        tool(
            "get_config",
            Read,
            Engine("ai_config"),
            "Combat assumptions behind the numbers, such as enemy type and active buffs, with what each one means. Lists only options that affect this build, unless a query is given.",
            object(json!({ "query": text("Find options by name, including ones that do not affect the build") }), &[]),
        ),
        tool("get_loadouts", Read, Engine("ai_loadouts"), "The build's alternative passive trees, item sets, skill sets and config sets, and which are active.", none()),
        tool("get_notes", Read, Engine("get_notes"), "The notes saved in the build.", none()),
        tool(
            "get_stats",
            Read,
            Engine("get_stats"),
            "Calculated stats of the open build. Ask for the ones you need, such as Life, TotalEHP, CombinedDPS, FireResist; list_stat_keys has every name.",
            object(json!({ "fields": { "type": "array", "items": { "type": "string" }, "minItems": 1, "description": "Stat names" } }), &["fields"]),
        ),
        tool("list_stat_keys", Read, Engine("list_stat_keys"), "Every stat name get_stats accepts for the open build.", none()),
        tool(
            "explain_stat",
            Read,
            Engine("stat_breakdown"),
            "How Path of Building arrived at one of the main stats, such as Life or TotalDPS.",
            object(json!({ "stat": text("Stat name") }), &["stat"]),
        ),
        tool("compare_build", Read, Action::CompareBuild, "Differences between the open build and another one, given by name, code or link. The open build stays open.", object(source, &[])),
        tool("export_build_text", Read, Action::ExportText, "The whole open build as readable text, to paste into a chatbot that cannot use these tools.", none()),
        // Passives
        tool(
            "search_passives",
            Read,
            Data("search_tree"),
            "Search the passive tree by name or stat text. Returns node ids for the other passive tools.",
            object(
                json!({
                    "query": text("Text to find, such as 'Spark' or 'maximum Life'"),
                    "type": { "type": "string", "enum": ["Normal", "Notable", "Keystone", "Socket"] },
                    "limit": integer("Results to return")
                }),
                &["query"],
            ),
        ),
        tool("passive_info", Read, Engine("node_info"), "One passive's stats and its cost to reach from the current tree.", object(json!({ "id": integer("Node id") }), &["id"])),
        tool(
            "suggest_passives",
            Read,
            Engine("ai_suggest_passives"),
            "Score passives within reach by recalculating the build with each one, and return the best for a stat. Campaign quest rewards missing from the build are listed separately: they cost no points. Takes several seconds.",
            object(
                json!({
                    "stat": text("What to improve: CombinedDPS, TotalEHP, Life, EnergyShield, Armour, Evasion and so on"),
                    "max_points": integer("Furthest passive to consider, in points (default 5)"),
                    "limit": integer("Results to return (default 10)")
                }),
                &["stat"],
            ),
        ),
        tool(
            "plan_path",
            Read,
            Engine("ai_plan_path"),
            "Route from the current tree to a passive, preferring useful passives on the way.",
            object(
                json!({
                    "id": integer("Node id to reach"),
                    "objective": text("short (default), defence, damage, speed, attributes, or part of a stat's name"),
                    "max_extra": integer("Points allowed beyond the shortest route, 0-12")
                }),
                &["id"],
            ),
        ),
        // Finding upgrades
        tool(
            "suggest_gear",
            Read,
            Action::Optimise("optimise_gear"),
            "Design better rare items for the build: which base and modifiers to look for in each slot, and what they would change. Equips nothing. Takes several seconds.",
            object(
                json!({
                    "aim": { "type": "string", "enum": ["balanced", "defence", "damage"] },
                    "slots": { "type": "array", "items": { "type": "string" }, "description": "Slot names from get_items; default is every slot without a unique" }
                }),
                &[],
            ),
        ),
        tool(
            "suggest_supports",
            Read,
            Action::Optimise("optimise_skills"),
            "Find better support gems the character can use. Changes nothing. Takes several seconds.",
            object(
                json!({
                    "group": integer("Skill group from get_skills; default is all of them"),
                    "stat": { "type": "string", "enum": ["CombinedDPS", "FullDPS", "TotalDPS", "AverageDamage", "TotalDot", "TotalEHP"] }
                }),
                &[],
            ),
        ),
        tool(
            "suggest_unique_jewels",
            Read,
            Action::Optimise("suggest_unique_jewels"),
            "Rank unique jewels by what they would add to the build. Needs an allocated jewel socket. Takes up to 20 seconds.",
            object(json!({ "aim": { "type": "string", "enum": ["balanced", "defence", "damage"] }, "limit": integer("Results to return (default 5)") }), &[]),
        ),
        tool(
            "trade_link",
            Read,
            Action::TradeLink,
            "Link to an official trade search for items at least as good for this build as a given rare, such as one from suggest_gear. Searches nothing itself; the user opens the link.",
            object(
                json!({
                    "item_text": text("Item text"),
                    "slot": text("Slot name from get_items"),
                    "league": text("League name; default is the current league"),
                    "max_price": { "type": "number", "exclusiveMinimum": 0 },
                    "currency": { "type": "string", "enum": ["exalted", "divine", "chaos"], "description": "Currency of max_price" }
                }),
                &["item_text", "slot"],
            ),
        ),
        // Online
        tool(
            "currency_prices",
            Read,
            Action::Prices,
            "Prices in Exalted Orbs from the last hour of the in-game Currency Exchange, published by the game's developer.",
            object(json!({ "query": text("Part of a currency's name; empty lists the most valuable"), "league": text("League name; default is the current league"), "limit": integer("Results to return (default 20)") }), &[]),
        ),
        tool("list_leagues", Read, Action::Leagues, "Leagues running now, the current challenge league first.", none()),
        tool("endgame_castles", Read, Action::Castles, "Who holds each endgame castle in Conquerors of Wraeclast, and its strength.", object(json!({ "league": text("League name; default is the current league") }), &[])),
        tool("wiki_search", Read, Action::WikiSearch, "Search the community wiki for mechanics, quests, bosses and anything search_game_data lacks.", object(json!({ "query": text("Words to search for") }), &["query"])),
        tool("wiki_page", Read, Action::WikiPage, "Text of a wiki page. Players write it, so prefer the other tools for numbers.", object(json!({ "title": text("Exact title from wiki_search") }), &["title"])),
        // Trying changes
        tool(
            "set_config",
            Try,
            Change("set_config"),
            "Change a combat assumption in the copy in memory.",
            object(json!({ "var": text("Option var from get_config"), "value": { "type": ["boolean", "number", "string", "null"], "description": "New value, or null for the default" } }), &["var", "value"]),
        ),
        tool("set_main_skill", Try, Change("set_main_skill"), "Choose the skill group the damage numbers are for, in the copy in memory.", object(json!({ "index": integer("Group number from get_skills") }), &["index"])),
        tool("select_passive_tree", Try, Change("select_spec"), "Switch to another of the build's passive trees, in the copy in memory.", object(json!({ "index": integer("From get_loadouts") }), &["index"])),
        tool("select_item_set", Try, Change("select_item_set"), "Switch to another item set, in the copy in memory.", object(json!({ "id": integer("From get_loadouts") }), &["id"])),
        tool("select_skill_set", Try, Change("select_skill_set"), "Switch to another skill set, in the copy in memory.", object(json!({ "id": integer("From get_loadouts") }), &["id"])),
        tool(
            "preview_item",
            Read,
            Engine("preview_item"),
            "What an item would change if equipped. Changes nothing. Give the item's text as copied from the game or trade site.",
            object(json!({ "text": text("Item text"), "slot": text("Slot name from get_items; needed for rings and weapons") }), &["text"]),
        ),
        tool(
            "equip_item",
            Try,
            Change("equip_item_raw"),
            "Equip an item in the copy in memory.",
            object(json!({ "text": text("Item text"), "slot": text("Slot name from get_items") }), &["text", "slot"]),
        ),
        tool("allocate_passive", Try, Change("alloc_node"), "Allocate a passive and the shortest path to it, in the copy in memory.", object(json!({ "id": integer("Node id") }), &["id"])),
        tool("remove_passive", Try, Change("dealloc_node"), "Remove a passive and any that depend on it, in the copy in memory.", object(json!({ "id": integer("Node id") }), &["id"])),
        tool(
            "add_gem",
            Try,
            Change("add_gem"),
            "Add a gem to a skill group in the copy in memory.",
            object(json!({ "groupIndex": integer("Group number from get_skills"), "gemId": text("Gem id from search_game_data"), "level": integer("Gem level; default is the highest the character can use") }), &["groupIndex", "gemId"]),
        ),
        tool(
            "remove_gem",
            Try,
            Change("remove_gem"),
            "Remove a gem from a skill group in the copy in memory.",
            object(json!({ "groupIndex": integer("Group number"), "gemIndex": integer("Gem index in the group") }), &["groupIndex", "gemIndex"]),
        ),
        tool(
            "set_level",
            Try,
            Change("set_level"),
            "Set the character level in the copy in memory.",
            object(json!({ "level": { "type": "integer", "minimum": 1, "maximum": 100 } }), &["level"]),
        ),
        tool("checkpoint", Try, Engine("checkpoint"), "Remember the build as it is now, so that rollback can return to it.", object(json!({ "label": text("Name for it") }), &[])),
        tool("rollback", Try, Change("rollback"), "Return to a checkpoint, by default the latest.", object(json!({ "label": text("Checkpoint name") }), &[])),
        tool(
            "save_build_copy",
            Save,
            Action::SaveCopy,
            "Save the open build, with its changes, as a new file that Path of Building can open. Never replaces a file. Ask the user first.",
            object(json!({ "name": text("Name for the new build") }), &["name"]),
        ),
    ]
}

impl Tools {
    pub fn new(engine: EngineHandle, builds: BuildFolder, online: Online, account: Account, allow_save: bool) -> Self {
        let tools = catalogue().into_iter().filter(|t| allow_save || t.access != Access::Save).collect();
        Self { engine, builds, online, account, tools, build_open: Cell::new(false) }
    }

    pub fn has(&self, name: &str) -> bool {
        self.tools.iter().any(|t| t.name == name)
    }

    pub fn definitions(&self) -> Vec<Value> {
        self.tools
            .iter()
            .map(|t| {
                json!({
                    "name": t.name,
                    "description": t.description,
                    "inputSchema": t.schema,
                    "annotations": { "readOnlyHint": t.access == Access::Read, "destructiveHint": false, "openWorldHint": false },
                })
            })
            .collect()
    }

    fn engine(&self, method: &str, params: Value) -> Result<Value> {
        self.engine.wait_ready()?;
        match self.engine.call(method, params) {
            Ok(outcome) => Ok(outcome.result),
            // Lua's traceback is for the log, not for the assistant
            Err(e) => bail!("{}", e.to_string().split("\nstack traceback").next().unwrap_or_default().trim_start_matches("lua: runtime error: ")),
        }
    }

    pub fn call(&self, name: &str, arguments: &Value) -> Result<Value> {
        let tool = self.tools.iter().find(|t| t.name == name).context("unknown tool")?;
        let arguments = match arguments {
            Value::Null => json!({}),
            Value::Object(_) => arguments.clone(),
            _ => bail!("arguments must be an object"),
        };
        check_arguments(&tool.schema, &arguments)?;
        let needs_build = !matches!(
            tool.action,
            Action::Data(_)
                | Action::ListBuilds
                | Action::OpenBuild
                | Action::ListCharacters
                | Action::OpenCharacter
                | Action::NewBuild
                | Action::Prices
                | Action::Leagues
                | Action::Castles
                | Action::WikiSearch
                | Action::WikiPage
        );
        if needs_build && !self.build_open.get() {
            bail!("no build is open; use open_build or new_build first");
        }
        let wanted = |key: &str| arguments[key].as_str().map(str::to_string);
        let mut result = match tool.action {
            Action::Data(method) | Action::Engine(method) => self.engine(method, arguments)?,
            Action::Change(method) => {
                let before = self.engine("get_stats", json!({ "fields": KEY_STATS }))?["stats"].take();
                self.engine(method, arguments)?;
                let after = self.engine("get_stats", json!({ "fields": KEY_STATS }))?["stats"].take();
                changes(&before, &after)
            }
            Action::NewBuild => {
                self.engine("new_build", arguments)?;
                self.build_open.set(true);
                self.engine("build_summary", json!({}))?
            }
            Action::ListBuilds => self.builds.list()?,
            Action::OpenBuild => {
                match self.source(&arguments)? {
                    Source::Xml { name, xml } => self.engine("load_build_xml", json!({ "xml": xml, "name": name }))?,
                    Source::Code(code) => self.engine("load_build_code", json!({ "code": code }))?,
                };
                self.build_open.set(true);
                self.engine("build_summary", json!({}))?
            }
            Action::ListCharacters => self.account.characters()?,
            Action::OpenCharacter => {
                let name = wanted("name").unwrap_or_default();
                let character = self.account.character(&name)?;
                self.engine("import_character", json!({ "data": character.to_string(), "name": name }))?;
                self.build_open.set(true);
                self.engine("build_summary", json!({}))?
            }
            Action::CompareBuild => {
                let params = match self.source(&arguments)? {
                    Source::Xml { name, xml } => json!({ "xml": xml, "label": name }),
                    Source::Code(code) => json!({ "code": code }),
                };
                self.engine("compare_report", params)?
            }
            Action::SaveCopy => {
                let saved = self.engine("save_build_xml", json!({}))?;
                let xml = saved["xml"].as_str().context("the build could not be saved")?;
                let name = self.builds.save_new(arguments["name"].as_str().unwrap_or_default(), xml)?;
                json!({ "saved_as": name })
            }
            Action::Optimise(method) => {
                let mut result = self.engine(
                    method,
                    json!({
                        "preset": arguments["aim"],
                        "slots": arguments.get("slots").cloned().unwrap_or(json!([])),
                        "sockets": [],
                        "names": [],
                        "groups": arguments["group"].as_i64().map(|group| [group]),
                        "metric": arguments["stat"],
                        "preserveUtility": true,
                        "keepSustainable": true,
                        "respectAttributes": true,
                        "topK": 4,
                        "limit": arguments["limit"].as_i64().unwrap_or(5),
                    }),
                )?;
                for proposal in result["proposals"].as_array_mut().into_iter().flatten().filter_map(Value::as_object_mut) {
                    // Internal bookkeeping
                    for key in ["affixes", "output", "evaluations"] {
                        proposal.remove(key);
                    }
                }
                result
            }
            Action::TradeLink => {
                let league = match wanted("league") {
                    Some(league) => league,
                    None => self.online.leagues()?.into_iter().next().context("no leagues are running")?,
                };
                let mut params = arguments;
                params["league"] = json!(league);
                self.engine("weighted_trade_link", params)?
            }
            Action::Prices => {
                let limit = arguments["limit"].as_u64().unwrap_or(20).clamp(1, 100) as usize;
                self.prices(wanted("league").as_deref(), &wanted("query").unwrap_or_default(), limit)?
            }
            Action::Leagues => json!({ "leagues": self.online.leagues()? }),
            Action::Castles => self.online.castles(wanted("league").as_deref())?,
            Action::WikiSearch => self.online.wiki_search(&wanted("query").unwrap_or_default())?,
            Action::WikiPage => self.online.wiki_page(&wanted("title").unwrap_or_default())?,
            Action::ExportText => self.engine("ai_export", json!({}))?["text"].take(),
        };
        tidy(&mut result);
        Ok(result)
    }

    fn prices(&self, league: Option<&str>, query: &str, limit: usize) -> Result<Value> {
        let mut result = self.online.prices(league)?;
        let ids: Vec<Value> = result["prices"].as_array().into_iter().flatten().map(|p| p["id"].clone()).collect();
        let names = self.engine("ai_currency_names", json!({ "ids": ids }))?["names"].take();
        self.online.name_prices(&mut result, &names);
        let query = query.to_lowercase();
        let mut prices: Vec<Value> = result["prices"]
            .as_array()
            .into_iter()
            .flatten()
            .filter(|p| p["name"].as_str().is_some_and(|name| name.to_lowercase().contains(&query)))
            .map(|p| json!({ "name": p["name"], "price": p["price"], "traded": p["traded"] }))
            .collect();
        result["total"] = json!(prices.len());
        prices.truncate(limit);
        result["prices"] = json!(prices);
        Ok(result)
    }

    fn source(&self, arguments: &Value) -> Result<Source> {
        match (arguments["name"].as_str(), arguments["code"].as_str(), arguments["link"].as_str()) {
            (Some(name), None, None) => Ok(Source::Xml { name: name.to_string(), xml: self.builds.read(name)? }),
            (None, Some(code), None) => Ok(Source::Code(code.trim().to_string())),
            (None, None, Some(link)) => Ok(Source::Code(self.online.build_code(link)?)),
            _ => bail!("give one of name, code or link"),
        }
    }
}

enum Source {
    Xml { name: String, xml: String },
    Code(String),
}

/// Rejects missing and unknown arguments with a message the assistant can act on. The engine checks values.
fn check_arguments(schema: &Value, arguments: &Value) -> Result<()> {
    let known: &Map<String, Value> = schema["properties"].as_object().context("schema has no properties")?;
    for key in arguments.as_object().into_iter().flat_map(Map::keys) {
        if !known.contains_key(key) {
            bail!("unknown argument '{key}'; use: {}", known.keys().cloned().collect::<Vec<_>>().join(", "));
        }
    }
    for key in schema["required"].as_array().into_iter().flatten().filter_map(Value::as_str) {
        if arguments.get(key).is_none() {
            bail!("'{key}' is required");
        }
    }
    Ok(())
}

/// Drops nulls and rounds numbers, which otherwise take up to 17 digits each.
fn tidy(value: &mut Value) {
    match value {
        Value::Object(map) => {
            map.retain(|_, v| !v.is_null());
            map.values_mut().for_each(tidy);
        }
        Value::Array(items) => items.iter_mut().for_each(tidy),
        Value::Number(number) => {
            if let (None, None, Some(float)) = (number.as_i64(), number.as_u64(), number.as_f64()) {
                let rounded = (float * 1000.0).round() / 1000.0;
                *value = if rounded.fract() == 0.0 && rounded.abs() < 9e15 { json!(rounded as i64) } else { json!(rounded) };
            }
        }
        Value::Null | Value::Bool(_) | Value::String(_) => {}
    }
}
