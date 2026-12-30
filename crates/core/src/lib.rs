//! Everything the companion app does, without a window. The interface sends a command name and arguments.

mod history;
mod loot;

use std::collections::HashMap;
use std::path::{Component, Path, PathBuf};
use std::sync::Mutex;

use anyhow::{bail, Context, Result};
use pob_engine::{EngineConfig, EngineHandle};
use poe2_account::Account;
use poe2_builds::BuildFolder;
use poe2_online::Online;
use serde_json::{json, Value};

use history::History;
use loot::Loot;

pub struct Folders {
    /// Path of Building's Lua files
    pub pob: PathBuf,
    /// Tree art and other pictures
    pub art: PathBuf,
    pub builds: PathBuf,
    /// Where the game keeps its settings and loot filters
    pub game: PathBuf,
    /// Settings, caches and backups
    pub data: PathBuf,
}

pub struct Core {
    engine: EngineHandle,
    builds: BuildFolder,
    online: Online,
    account: Account,
    loot: Loot,
    history: Mutex<History>,
    folders: Folders,
}

/// Engine methods that reach files or replace the open build behind the app's back
const BLOCKED: &[&str] = &["load_build_file", "save_build_file", "set_build_file", "import_game_build", "import_game_builds", "code_game"];

fn text<'a>(args: &'a Value, key: &str) -> Result<&'a str> {
    args[key].as_str().with_context(|| format!("'{key}' is required"))
}

impl Core {
    pub fn new(folders: Folders) -> Result<Self> {
        let engine = EngineHandle::spawn(EngineConfig {
            pob_root: folders.pob.clone(),
            user_dir: folders.data.join("engine"),
            cache_dir: Some(folders.data.join("cache")),
            data_dir: None,
        });
        Ok(Self {
            engine,
            builds: BuildFolder::new(folders.builds.clone()),
            online: Online::new()?,
            account: Account::new()?,
            loot: Loot::new(folders.game.clone(), &folders.data),
            history: Mutex::default(),
            folders,
        })
    }

    fn engine(&self, method: &str, params: Value) -> Result<Value> {
        self.engine.wait_ready()?;
        match self.engine.call(method, params) {
            Ok(outcome) => Ok(outcome.result),
            Err(e) => {
                log::warn!("{method}: {e}");
                bail!("{}", e.to_string().split("\nstack traceback").next().unwrap_or_default().trim_start_matches("lua: runtime error: "))
            }
        }
    }

    pub fn call(&self, command: &str, args: Value) -> Result<Value> {
        match command {
            "engine" => {
                let method = text(&args, "method")?;
                if BLOCKED.contains(&method) {
                    bail!("'{method}' is not available here");
                }
                self.engine(method, args["params"].clone())
            }
            "edit" => self.edit(&args),
            "undo" | "redo" => self.step(command == "undo"),
            "history" => Ok(self.history.lock().unwrap().describe()),
            "icons" => Ok(json!(self.icons())),
            "builds" => self.builds.list(),
            "open" => {
                let name = text(&args, "name")?;
                let xml = self.builds.read(name)?;
                let build = self.engine("load_build_xml", json!({ "xml": xml, "name": name }))?;
                self.history.lock().unwrap().clear();
                Ok(build)
            }
            // A link or a build code
            "open_shared" => {
                let shared = text(&args, "shared")?.trim();
                let code = if shared.contains('.') { self.online.build_code(shared)? } else { shared.to_string() };
                let build = self.engine("load_build_code", json!({ "code": code }))?;
                self.history.lock().unwrap().clear();
                Ok(build)
            }
            "new" => {
                let build = self.engine("new_build", args)?;
                self.history.lock().unwrap().clear();
                Ok(build)
            }
            "save" => {
                let xml = &self.snapshot()?;
                let name = text(&args, "name")?;
                if args["replace"].as_bool() == Some(true) {
                    self.builds.replace(name, xml, &self.folders.data.join("backups"))?;
                    Ok(json!({ "name": name }))
                } else {
                    Ok(json!({ "name": self.builds.save_new(name, xml)? }))
                }
            }
            "leagues" => Ok(json!({ "leagues": self.online.leagues()? })),
            "release" => self.release(),
            "prices" => {
                let mut result = self.online.prices(args["league"].as_str())?;
                let ids: Vec<Value> = result["prices"].as_array().into_iter().flatten().map(|p| p["id"].clone()).collect();
                let names = self.engine("ai_currency_names", json!({ "ids": ids }))?["names"].take();
                self.online.name_prices(&mut result, &names);
                Ok(result)
            }
            "castles" => self.online.castles(args["league"].as_str()),
            "wiki" => self.online.wiki_search(text(&args, "query")?),
            "account" => Ok(json!({ "signed_in": self.account.signed_in() })),
            "sign_in" => {
                self.account.sign_in()?;
                Ok(json!({ "signed_in": true }))
            }
            "sign_out" => {
                self.account.sign_out();
                Ok(json!({ "signed_in": false }))
            }
            "filters" => self.loot.list(),
            "filter_release" => self.loot.release(&self.online),
            "filter_names" => self.loot.names(&args, &self.online),
            "filter_preview" => self.loot.preview(&args, &self.online),
            "filter_open" => self.loot.open(text(&args, "id")?),
            "filter_save" => self.loot.save(&args, &self.online),
            "filter_folder" => {
                self.loot.show_folder()?;
                Ok(Value::Null)
            }
            "characters" => self.account.characters(),
            "import" => self.import(&args),
            // The connector is installed next to Path of Building's files
            "connector" => {
                let program = self.connector_file("poe2-connector.exe")?;
                let config = json!({ "mcpServers": { "poe2-connector": { "command": program } } });
                Ok(json!({ "program": program, "config": serde_json::to_string_pretty(&config)? }))
            }
            "install_claude" => {
                open::that_detached(self.connector_file("poe2-connector.mcpb")?)?;
                Ok(Value::Null)
            }
            "browse" => {
                let url = text(&args, "url")?;
                const SITES: &[&str] = &[
                    "https://pathofexile2.com/",
                    "https://www.pathofexile.com/",
                    "https://www.poe2wiki.net/",
                    "https://www.filterblade.xyz/",
                    "https://github.com/NeverSinkDev/",
                    "https://github.com/heza-ru/wayfarer-poe2",
                    "https://www.patreon.com/Neversink",
                ];
                if !SITES.iter().any(|site| url.starts_with(site)) {
                    bail!("that address is not one the app opens");
                }
                open::that_detached(url)?;
                Ok(Value::Null)
            }
            _ => bail!("unknown command '{command}'"),
        }
    }

    /// What this copy follows, and whether GitHub has a newer release.
    fn release(&self) -> Result<Value> {
        const GAME: &str = "1.0.1";
        let app = env!("CARGO_PKG_VERSION");
        let releases = "https://github.com/heza-ru/wayfarer-poe2/releases";
        match self.online.wayfarer_release() {
            Ok(Some(latest)) => {
                let version = latest["version"].as_str().unwrap_or(app);
                let behind = newer(version, app);
                let note = if behind {
                    format!("Wayfarer {version} is on GitHub. This copy is {app}, for Path of Exile 2 {GAME}.")
                } else {
                    format!("Latest GitHub release. Follows Path of Exile 2 {GAME}. If the game has patched, this copy may be behind.")
                };
                Ok(json!({ "app": app, "game": GAME, "latest": version, "url": latest["url"], "state": if behind { "behind" } else { "current" }, "note": note }))
            }
            Ok(None) => Ok(json!({ "app": app, "game": GAME, "latest": null, "url": releases, "state": "unpublished", "note": format!("Follows Path of Exile 2 {GAME}. GitHub has no newer release. If the game has patched, this copy may be behind.") })),
            Err(_) => Ok(json!({ "app": app, "game": GAME, "latest": null, "url": releases, "state": "unknown", "note": format!("GitHub could not be reached. This copy follows Path of Exile 2 {GAME} and can still be used.") })),
        }
    }

    fn connector_file(&self, name: &str) -> Result<PathBuf> {
        let file = self.folders.pob.parent().unwrap_or(Path::new("")).join(name);
        if !file.is_file() {
            bail!("{name} is missing from the app's folder; install the app again");
        }
        Ok(file)
    }

    fn snapshot(&self) -> Result<String> {
        let saved = self.engine("save_build_xml", json!({}))?;
        Ok(saved["xml"].as_str().context("the build could not be read")?.to_string())
    }

    /// Changes the build in a way that can be undone, whichever part of it changes.
    fn edit(&self, args: &Value) -> Result<Value> {
        let method = text(args, "method")?;
        if BLOCKED.contains(&method) {
            bail!("'{method}' is not available here");
        }
        let before = self.snapshot()?;
        self.engine(method, args["params"].clone())?;
        let mut history = self.history.lock().unwrap();
        history.record(before, args["label"].as_str().unwrap_or("Change"));
        Ok(history.describe())
    }

    fn step(&self, back: bool) -> Result<Value> {
        let now = self.snapshot()?;
        let mut history = self.history.lock().unwrap();
        let Some(xml) = history.step(now, back) else { return Ok(history.describe()) };
        self.engine("load_build_xml", json!({ "xml": xml }))?;
        Ok(history.describe())
    }

    /// Official pictures of the user's items by item id, remembered from imports
    fn icons(&self) -> HashMap<String, String> {
        std::fs::read(self.folders.data.join("icons.json")).ok().and_then(|text| serde_json::from_slice(&text).ok()).unwrap_or_default()
    }

    fn remember_icons(&self, character: &Value) {
        let mut icons = self.icons();
        let items = ["equipment", "jewels"].into_iter().flat_map(|part| character[part].as_array().into_iter().flatten());
        for item in items {
            if let (Some(id), Some(icon)) = (item["id"].as_str(), item["icon"].as_str().filter(|url| url.starts_with("https://web.poecdn.com/"))) {
                icons.insert(id.to_string(), icon.to_string());
            }
        }
        if let Err(e) = std::fs::create_dir_all(&self.folders.data).and_then(|()| std::fs::write(self.folders.data.join("icons.json"), json!(icons).to_string())) {
            log::warn!("item pictures were not remembered: {e}");
        }
    }

    /// Makes a build from a character. It starts empty, so nothing from an earlier import can stay behind.
    fn import(&self, args: &Value) -> Result<Value> {
        let name = text(args, "character")?;
        // Downloaded first, so a failed download leaves the open build alone
        let character = self.account.character(name)?;
        let keep = args["keep_settings"].as_bool() == Some(true);
        let kept = if keep { Some((self.engine("get_config", json!({}))?["config"].take(), self.engine("get_notes", json!({}))?["text"].take())) } else { None };
        let mut build = self.engine("import_character", json!({ "data": character.to_string(), "name": name }))?;
        if let Some((config, notes)) = kept {
            for (var, value) in config.as_object().into_iter().flatten() {
                self.engine("set_config", json!({ "var": var, "value": value }))?;
            }
            self.engine("set_notes", json!({ "text": notes }))?;
            build = self.engine("get_build", json!({}))?;
        }
        self.remember_icons(&character);
        self.history.lock().unwrap().clear();
        Ok(build)
    }

    /// A picture by its path, from Path of Building's assets or the converted tree art.
    pub fn asset(&self, path: &str) -> Option<(Vec<u8>, &'static str)> {
        let relative = Path::new(path);
        if !relative.components().all(|c| matches!(c, Component::Normal(_))) {
            return None;
        }
        let kind = match relative.extension()?.to_str()? {
            "png" => "image/png",
            "webp" => "image/webp",
            "jpg" => "image/jpeg",
            "json" => "application/json",
            _ => return None,
        };
        let found = [&self.folders.art, &self.folders.pob].into_iter().find_map(|root| std::fs::read(root.join(relative)).ok())?;
        Some((found, kind))
    }
}

/// True when `latest` is a higher dotted version than `current`.
fn newer(latest: &str, current: &str) -> bool {
    let parts = |version: &str| version.trim_start_matches('v').split(|c: char| !c.is_ascii_digit()).filter(|part| !part.is_empty()).filter_map(|part| part.parse::<u32>().ok()).collect::<Vec<_>>();
    parts(latest) > parts(current)
}
