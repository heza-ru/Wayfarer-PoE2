//! The user's builds folder. Only `.xml` files inside it can be reached.

use std::fs;
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use anyhow::{bail, Context, Result};
use serde_json::{json, Value};

const MAX_DEPTH: usize = 8;

pub struct BuildFolder {
    root: PathBuf,
}

fn is_build(path: &Path) -> bool {
    path.extension().is_some_and(|e| e.eq_ignore_ascii_case("xml"))
}

/// The class and level, which are at the start of the file.
fn summary(path: &Path) -> Option<(String, u64)> {
    let mut head = Vec::new();
    fs::File::open(path).ok()?.take(4096).read_to_end(&mut head).ok()?;
    let head = String::from_utf8_lossy(&head);
    let tag = head.split_once("<Build ")?.1.split_once('>')?.0;
    let value = |name: &str| Some(format!(" {tag}").split_once(&format!(" {name}=\""))?.1.split_once('"')?.0.to_string());
    let class = value("ascendClassName").filter(|c| c != "None" && !c.is_empty()).or_else(|| value("className"))?;
    Some((class, value("level")?.parse().ok()?))
}

impl BuildFolder {
    pub fn new(root: PathBuf) -> Self {
        Self { root }
    }

    /// Every build, most recently changed first.
    pub fn list(&self) -> Result<Value> {
        if !self.root.is_dir() {
            return Ok(json!({ "builds": [], "note": "The builds folder does not exist yet. Ask the user for a Path of Building code." }));
        }
        let mut found = Vec::new();
        self.collect(&self.root, 0, &mut found)?;
        found.sort_by_key(|(modified, _)| std::cmp::Reverse(*modified));
        let builds: Vec<Value> = found
            .into_iter()
            .map(|(modified, name)| {
                let mut build = json!({ "name": name, "modified_unix": modified });
                if let Some((class, level)) = summary(&self.root.join(format!("{name}.xml"))) {
                    build["class"] = json!(class);
                    build["level"] = json!(level);
                }
                build
            })
            .collect();
        Ok(json!({ "builds": builds }))
    }

    fn collect(&self, dir: &Path, depth: usize, found: &mut Vec<(u64, String)>) -> Result<()> {
        for entry in fs::read_dir(dir)? {
            let entry = entry?;
            let path = entry.path();
            // file_type does not follow links, so a link cannot lead outside the folder
            let kind = entry.file_type()?;
            if kind.is_dir() && depth < MAX_DEPTH {
                self.collect(&path, depth + 1, found)?;
            } else if kind.is_file() && is_build(&path) {
                let modified = entry.metadata()?.modified()?.duration_since(UNIX_EPOCH).map_or(0, |d| d.as_secs());
                let name = path.strip_prefix(&self.root)?.with_extension("").to_string_lossy().replace('\\', "/");
                found.push((modified, name));
            }
        }
        Ok(())
    }

    /// The file of a build that `list` named.
    fn existing(&self, name: &str) -> Result<PathBuf> {
        let root = self.root.canonicalize().context("the builds folder does not exist")?;
        let path = root.join(format!("{name}.xml")).canonicalize().with_context(|| format!("no build named '{name}'; see list_builds"))?;
        if !path.starts_with(&root) || !is_build(&path) {
            bail!("'{name}' is outside the builds folder");
        }
        Ok(path)
    }

    /// Reads a build by the name `list` gave it.
    pub fn read(&self, name: &str) -> Result<String> {
        Ok(fs::read_to_string(self.existing(name)?)?)
    }

    /// Saves over a build, keeping the old version in `backups`.
    pub fn replace(&self, name: &str, xml: &str, backups: &Path) -> Result<()> {
        let path = self.existing(name)?;
        fs::create_dir_all(backups)?;
        let stamp = SystemTime::now().duration_since(UNIX_EPOCH)?.as_millis();
        fs::copy(&path, backups.join(format!("{} {stamp}.xml", name.replace('/', " - ")))).context("could not back up the old version, so nothing was saved")?;
        // Written beside it and then swapped in, so a crash cannot leave half a build
        let partial = path.with_extension("xml.partial");
        fs::write(&partial, xml)?;
        fs::rename(&partial, &path)?;
        Ok(())
    }

    /// Writes a new build and returns its name. Fails if the name is taken.
    pub fn save_new(&self, name: &str, xml: &str) -> Result<String> {
        let name = name.trim();
        let allowed = |c: char| c.is_alphanumeric() || " -_()'+.,".contains(c);
        if name.is_empty() || name.len() > 100 || name.starts_with('.') || name.ends_with('.') || !name.chars().all(allowed) {
            bail!("use a plain name of up to 100 letters, digits, spaces and -_()'+., characters");
        }
        fs::create_dir_all(&self.root)?;
        let path = self.root.join(format!("{name}.xml"));
        let mut file = match fs::File::create_new(&path) {
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => bail!("there is already a build called '{name}'; choose another name"),
            file => file.with_context(|| format!("could not create '{name}'"))?,
        };
        file.write_all(xml.as_bytes())?;
        Ok(name.to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn folder(test: &str) -> (PathBuf, BuildFolder) {
        let base = std::env::temp_dir().join(format!("poe2-connector-{test}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&base);
        fs::create_dir_all(base.join("Builds/League")).unwrap();
        fs::write(base.join("secret.xml"), "secret").unwrap();
        fs::write(base.join("Builds/League/Spark.xml"), "spark").unwrap();
        fs::write(base.join("Builds/notes.txt"), "notes").unwrap();
        (base.clone(), BuildFolder::new(base.join("Builds")))
    }

    #[test]
    fn reads_only_builds_inside_the_folder() {
        let (base, builds) = folder("read");
        assert_eq!(builds.list().unwrap()["builds"][0]["name"], "League/Spark");
        assert_eq!(builds.read("League/Spark").unwrap(), "spark");
        assert!(builds.read("../secret").is_err());
        assert!(builds.read(&base.join("secret").to_string_lossy()).is_err());
        assert!(builds.read("notes.txt").is_err());
        fs::remove_dir_all(base).unwrap();
    }

    #[test]
    fn lists_class_and_level() {
        let (base, builds) = folder("summary");
        let write = |xml: &str| fs::write(base.join("Builds/League/Spark.xml"), xml).unwrap();
        write(r#"<PathOfBuilding2><Build ascendClassName="None" className="Witch" level="17"><X/></Build></PathOfBuilding2>"#);
        let first = builds.list().unwrap()["builds"][0].clone();
        assert_eq!((first["class"].as_str(), first["level"].as_u64()), (Some("Witch"), Some(17)));
        write(r#"<PathOfBuilding2><Build level="90" className="Witch" ascendClassName="Lich"/></PathOfBuilding2>"#);
        assert_eq!(builds.list().unwrap()["builds"][0]["class"], "Lich");
        fs::remove_dir_all(base).unwrap();
    }

    #[test]
    fn replacing_keeps_the_old_version() {
        let (base, builds) = folder("replace");
        let backups = base.join("backups");
        builds.replace("League/Spark", "new", &backups).unwrap();
        assert_eq!(builds.read("League/Spark").unwrap(), "new");
        let saved = fs::read_dir(&backups).unwrap().next().unwrap().unwrap().path();
        assert_eq!(fs::read_to_string(saved).unwrap(), "spark");
        assert!(builds.replace("Missing", "x", &backups).is_err());
        assert!(builds.replace("../secret", "x", &backups).is_err());
        fs::remove_dir_all(base).unwrap();
    }

    #[test]
    fn saving_never_overwrites_or_leaves_the_folder() {
        let (base, builds) = folder("save");
        assert_eq!(builds.save_new("Spark (AI)", "one").unwrap(), "Spark (AI)");
        assert!(builds.save_new("Spark (AI)", "two").is_err());
        assert_eq!(builds.read("Spark (AI)").unwrap(), "one");
        for name in ["../out", "a/b", "a\\b", "C:evil", "", ".hidden"] {
            assert!(builds.save_new(name, "x").is_err(), "{name}");
        }
        fs::remove_dir_all(base).unwrap();
    }
}
