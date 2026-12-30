//! Loot filters: NeverSink's downloads, the game's folder and the user's own rules.

use std::fs;
use std::path::PathBuf;
use std::sync::Mutex;

use anyhow::{bail, Context, Result};
use poe2_filters::{compose, looks, preview, Base, Filter, FilterFolder, Recipe, NEVERSINK_LICENSE};
use poe2_online::Online;
use serde_json::{json, Value};

const SOUND_STYLE: &str = "CUSTOMSOUNDS";

pub struct Loot {
    folder: FilterFolder,
    /// Downloaded filters, so they also work offline
    downloads: PathBuf,
    backups: PathBuf,
    release: Mutex<Option<Value>>,
    /// The names and the preview ask for the same file at the same moment
    downloading: Mutex<()>,
}

fn recipe(args: &Value) -> Result<Recipe> {
    serde_json::from_value(args["recipe"].clone()).context("the filter's settings could not be read")
}

impl Loot {
    pub fn new(folder: PathBuf, data: &std::path::Path) -> Self {
        Self { folder: FilterFolder::new(folder), downloads: data.join("neversink"), backups: data.join("backups"), release: Mutex::default(), downloading: Mutex::default() }
    }

    pub fn list(&self) -> Result<Value> {
        let mut list = self.folder.list()?;
        list["looks"] = looks();
        list["styles"] = json!(Base::styles());
        list["license"] = json!(NEVERSINK_LICENSE);
        Ok(list)
    }

    /// NeverSink's newest version: asked once each time the app runs, or the last one known when offline.
    pub fn release(&self, online: &Online) -> Result<Value> {
        let mut known = self.release.lock().unwrap();
        if let Some(release) = &*known {
            return Ok(release.clone());
        }
        let saved = self.downloads.join("release.json");
        let release = match online.neversink_release() {
            Ok(release) => {
                fs::create_dir_all(&self.downloads)?;
                fs::write(&saved, release.to_string())?;
                release
            }
            Err(e) => {
                let mut old: Value = fs::read(&saved).ok().and_then(|text| serde_json::from_slice(&text).ok()).ok_or(e)?;
                old["offline"] = json!(true);
                // Not remembered, so the next try asks again
                return Ok(old);
            }
        };
        Ok(known.insert(release).clone())
    }

    fn version(&self, online: &Online) -> Result<String> {
        Ok(self.release(online)?["version"].as_str().context("NeverSink's version is unknown")?.to_string())
    }

    fn base(&self, base: &Base, online: &Online) -> Result<String> {
        match base {
            Base::File { id } => self.folder.read(id),
            Base::NeverSink { level, style } => {
                let path = Base::path(*level, style)?;
                let version = self.version(online)?;
                let file = self.downloads.join(format!("{version} {level} {style}.filter"));
                let _one_at_a_time = self.downloading.lock().unwrap();
                if let Ok(text) = fs::read_to_string(&file) {
                    return Ok(text);
                }
                let text = String::from_utf8(online.neversink_file(&version, &path)?)?;
                if Filter::parse(&text).len() < 50 {
                    bail!("GitHub did not send a whole filter; try again later");
                }
                fs::create_dir_all(&self.downloads)?;
                let partial = file.with_extension("partial");
                fs::write(&partial, &text)?;
                fs::rename(&partial, &file)?;
                Ok(text)
            }
        }
    }

    /// The names a base knows, for the search
    pub fn names(&self, args: &Value, online: &Online) -> Result<Value> {
        let names = Filter::parse(&self.base(&serde_json::from_value(args["base"].clone())?, online)?).names();
        let items: Vec<Value> = names.items.iter().map(|(name, class)| json!({ "name": name, "class": class })).chain(names.parts.iter().map(|part| json!({ "name": part, "class": null }))).collect();
        let classes: Vec<&String> = names.classes.iter().chain(&names.class_parts).collect();
        Ok(json!({ "items": items, "classes": classes }))
    }

    pub fn preview(&self, args: &Value, online: &Online) -> Result<Value> {
        let recipe = recipe(args)?;
        preview(&recipe, &self.base(&recipe.base, online)?, args["area"].as_i64().unwrap_or(80))
    }

    pub fn open(&self, id: &str) -> Result<Value> {
        let recipe = Recipe::read(&self.folder.read(id)?).context("this filter was not made here; use it as the base of a new one")?;
        Ok(json!(recipe))
    }

    pub fn save(&self, args: &Value, online: &Online) -> Result<Value> {
        let mut recipe = recipe(args)?;
        recipe.name = recipe.name.trim().to_string();
        let base = self.base(&recipe.base, online)?;
        recipe.version.clear();
        if let Base::NeverSink { style, .. } = &recipe.base {
            recipe.version = self.version(online)?;
            if style == SOUND_STYLE {
                for sound in ["1maybevaluable", "2currency", "3uniques", "4maps", "5highmaps", "6veryvaluable", "7chancing", "12leveling", "placeholder"] {
                    let name = format!("{sound}.mp3");
                    self.folder.add_sound(&name, || online.neversink_file(&recipe.version, &format!("(STYLE) {SOUND_STYLE}/{name}")))?;
                }
            }
        }
        let (text, left_out) = compose(&recipe, &base)?;
        let path = self.folder.save(&recipe.name, &text, &self.backups)?;
        Ok(json!({ "path": path, "left_out": left_out, "recipe": recipe }))
    }

    pub fn show_folder(&self) -> Result<()> {
        if !self.folder.path().is_dir() {
            bail!("the game's folder was not found at {}", self.folder.path().display());
        }
        Ok(open::that_detached(self.folder.path())?)
    }
}
