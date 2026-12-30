//! The game's own folder, where it looks for filters. Only files this app made are ever replaced.

use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use anyhow::{bail, Context, Result};
use serde_json::{json, Value};

use crate::recipe::Recipe;

/// Filters followed or synced on the website; the game downloads them here
const SYNCED: &str = "OnlineFilters";

pub struct FilterFolder {
    root: PathBuf,
}

fn read(path: &Path) -> Result<String> {
    let bytes = fs::read(path)?;
    Ok(String::from_utf8_lossy(&bytes).trim_start_matches('\u{feff}').to_string())
}

/// Written beside it and then swapped in, so a crash cannot leave half a filter
fn swap_in(path: &Path, text: &str) -> Result<()> {
    let partial = path.with_extension("filter.partial");
    fs::write(&partial, text)?;
    fs::rename(&partial, path)?;
    Ok(())
}

impl FilterFolder {
    pub fn new(root: PathBuf) -> Self {
        Self { root }
    }

    pub fn path(&self) -> &Path {
        &self.root
    }

    /// Every filter as (id, file). The id is the name, with the folder in front for synced ones.
    fn files(&self) -> Vec<(String, PathBuf)> {
        let inside = |dir: PathBuf| fs::read_dir(dir).into_iter().flatten().flatten().filter(|e| e.file_type().is_ok_and(|t| t.is_file())).map(|e| (e.file_name().to_string_lossy().into_owned(), e.path()));
        let own = inside(self.root.clone()).filter(|(name, _)| name.to_lowercase().ends_with(".filter"));
        let synced = inside(self.root.join(SYNCED)).map(|(name, path)| (format!("{SYNCED}/{name}"), path));
        own.chain(synced).collect()
    }

    /// The filter chosen in the game's options
    fn in_use(&self) -> Option<String> {
        let settings = read(&self.root.join("poe2_production_Config.ini")).ok()?;
        settings.lines().find_map(|line| line.trim().strip_prefix("item_filter=")).map(|value| value.trim().to_string()).filter(|value| !value.is_empty())
    }

    pub fn list(&self) -> Result<Value> {
        let in_use = self.in_use();
        let mut filters = Vec::new();
        for (id, path) in self.files() {
            let Ok(text) = read(&path) else { continue };
            let recipe = Recipe::read(&text);
            let file = id.rsplit('/').next().unwrap_or(&id);
            let stem = file.strip_suffix(".filter").unwrap_or(file);
            let header = |key: &str| text.lines().take(60).find_map(|line| line.strip_prefix(key)).map(|value| value.trim().to_string());
            filters.push(json!({
                "id": id,
                "name": header("#name:").unwrap_or_else(|| stem.to_string()),
                "synced": id.starts_with(SYNCED),
                "ours": recipe.is_some(),
                "version": recipe.map(|r| r.version).or_else(|| header("# VERSION:")).or_else(|| header("#filterVersion:")),
                "neversink": text.contains("NeverSink"),
                "in_use": in_use.as_deref().is_some_and(|used| used == file || used == stem),
            }));
        }
        Ok(json!({ "folder": self.root, "found": self.root.is_dir(), "filters": filters }))
    }

    /// Reads a filter by the id `list` gave it.
    pub fn read(&self, id: &str) -> Result<String> {
        let (_, path) = self.files().into_iter().find(|(found, _)| found == id).with_context(|| format!("the filter '{id}' is no longer in the game's folder"))?;
        read(&path)
    }

    /// Saves a filter for the game. An older version made by this app is kept in `backups`; any other file is left alone.
    pub fn save(&self, name: &str, text: &str, backups: &Path) -> Result<PathBuf> {
        let name = name.trim();
        let allowed = |c: char| c.is_alphanumeric() || " -_()'+.,".contains(c);
        if name.is_empty() || name.len() > 60 || name.starts_with('.') || name.ends_with('.') || !name.chars().all(allowed) {
            bail!("use a plain name of up to 60 letters, digits, spaces and -_()'+., characters");
        }
        if !self.root.is_dir() {
            bail!("the game's folder was not found at {}. Start the game once so it makes the folder", self.root.display());
        }
        let path = self.root.join(format!("{name}.filter"));
        if path.exists() {
            if Recipe::read(&read(&path)?).is_none() {
                bail!("there is already a filter called '{name}' that this app did not make; choose another name");
            }
            fs::create_dir_all(backups)?;
            let stamp = SystemTime::now().duration_since(UNIX_EPOCH)?.as_millis();
            fs::copy(&path, backups.join(format!("{name} {stamp}.filter"))).context("could not back up the old version, so nothing was saved")?;
        }
        swap_in(&path, text)?;
        Ok(path)
    }

    /// Adds a sound a filter needs, unless there is a file with that name already.
    pub fn add_sound(&self, name: &str, sound: impl FnOnce() -> Result<Vec<u8>>) -> Result<()> {
        let path = self.root.join(name);
        if path.exists() {
            return Ok(());
        }
        let sound = sound()?;
        fs::File::create_new(&path)?.write_all(&sound)?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn folder(test: &str) -> (PathBuf, FilterFolder) {
        let base = std::env::temp_dir().join(format!("poe2-filters-{test}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&base);
        fs::create_dir_all(base.join("game/OnlineFilters")).unwrap();
        fs::write(base.join("game/Theirs.filter"), "Show\n").unwrap();
        fs::write(base.join("game/OnlineFilters/0Rv"), "#Online Item Filter\n#name:Synced one\nShow\n").unwrap();
        fs::write(base.join("game/poe2_production_Config.ini"), "[UI]\nitem_filter=0Rv\n").unwrap();
        fs::write(base.join("secret.filter"), "secret").unwrap();
        (base.clone(), FilterFolder::new(base.join("game")))
    }

    #[test]
    fn lists_and_reads_only_filters() {
        let (base, filters) = folder("list");
        let list = filters.list().unwrap();
        let synced = list["filters"].as_array().unwrap().iter().find(|f| f["synced"] == true).unwrap();
        assert_eq!((synced["name"].as_str(), synced["in_use"].as_bool()), (Some("Synced one"), Some(true)));
        assert!(filters.read("OnlineFilters/0Rv").is_ok() && filters.read("Theirs.filter").is_ok());
        assert!(filters.read("../secret.filter").is_err() && filters.read("poe2_production_Config.ini").is_err());
        fs::remove_dir_all(base).unwrap();
    }

    #[test]
    fn only_replaces_its_own_files() {
        let (base, filters) = folder("save");
        let backups = base.join("backups");
        let ours = |version: &str| format!("# Made\n# exile-companion: {{\"name\":\"Mine\",\"base\":{{\"kind\":\"file\",\"id\":\"x\"}},\"version\":\"{version}\"}}\n");
        assert!(filters.save("Theirs", &ours("1"), &backups).is_err());
        assert_eq!(fs::read_to_string(base.join("game/Theirs.filter")).unwrap(), "Show\n");
        filters.save("Mine", &ours("1"), &backups).unwrap();
        filters.save("Mine", &ours("2"), &backups).unwrap();
        assert!(filters.read("Mine.filter").unwrap().contains("\"2\""));
        assert_eq!(fs::read_dir(&backups).unwrap().count(), 1);
        for name in ["../out", "a/b", "C:evil", "", ".x"] {
            assert!(filters.save(name, "x", &backups).is_err(), "{name}");
        }
        filters.add_sound("1.mp3", || Ok(vec![1])).unwrap();
        filters.add_sound("1.mp3", || panic!("it is already there")).unwrap();
        fs::remove_dir_all(base).unwrap();
    }
}
