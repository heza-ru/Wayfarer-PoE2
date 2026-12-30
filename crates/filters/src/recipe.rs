//! What the user chose, and the filter made from it.

use std::collections::BTreeSet;
use std::fmt::Write;

use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

use crate::rules::{Drop, Filter, Names};
use crate::NEVERSINK_LICENSE;

/// The line that holds the user's choices. It also marks a file as made by this app.
const MARK: &str = "# exile-companion: ";
const MINE: &str = "yours ";

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "lowercase")]
pub enum Base {
    NeverSink { level: usize, style: String },
    /// A filter that is already in the game's folder
    File { id: String },
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct OwnRule {
    pub hide: bool,
    /// Item names and classes; either may fit
    #[serde(default)]
    pub items: Vec<String>,
    #[serde(default)]
    pub classes: Vec<String>,
    /// Any rarity when empty
    #[serde(default)]
    pub rarity: Vec<Rarity>,
    #[serde(default)]
    pub min_level: u32,
    #[serde(default)]
    pub min_stack: u32,
    #[serde(default)]
    pub look: String,
    /// One of the game's 16 alert sounds, or 0
    #[serde(default)]
    pub sound: u8,
    #[serde(default)]
    pub beam: bool,
    #[serde(default)]
    pub icon: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub enum Rarity {
    Normal,
    Magic,
    Rare,
    Unique,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Recipe {
    pub name: String,
    pub base: Base,
    #[serde(default)]
    pub rules: Vec<OwnRule>,
    /// Smaller piles of gold are hidden
    #[serde(default)]
    pub min_gold: u32,
    /// Percent of the base's own volume
    #[serde(default = "full")]
    pub volume: u32,
    /// The version of NeverSink's filter it was saved with
    #[serde(default)]
    pub version: String,
}

fn full() -> u32 {
    100
}

struct Look {
    id: &'static str,
    name: &'static str,
    size: u8,
    text: [u8; 3],
    border: [u8; 3],
    background: [u8; 4],
    color: &'static str,
    shape: &'static str,
    sound: u8,
}

const LOOKS: [Look; 6] = [
    Look { id: "jackpot", name: "Jackpot", size: 45, text: [204, 0, 0], border: [204, 0, 0], background: [255, 255, 255, 255], color: "Red", shape: "Star", sound: 6 },
    Look { id: "treasure", name: "Treasure", size: 45, text: [255, 255, 255], border: [255, 255, 255], background: [201, 74, 20, 255], color: "Orange", shape: "Circle", sound: 1 },
    Look { id: "useful", name: "Useful", size: 41, text: [20, 14, 0], border: [20, 14, 0], background: [222, 183, 96, 255], color: "Yellow", shape: "Diamond", sound: 2 },
    Look { id: "gear", name: "Gear", size: 41, text: [255, 255, 119], border: [255, 255, 119], background: [52, 46, 8, 255], color: "Yellow", shape: "Square", sound: 3 },
    Look { id: "arcane", name: "Arcane", size: 41, text: [140, 240, 255], border: [140, 240, 255], background: [10, 44, 66, 255], color: "Cyan", shape: "Hexagon", sound: 2 },
    Look { id: "plain", name: "Plain", size: 34, text: [215, 210, 200], border: [90, 86, 78], background: [0, 0, 0, 200], color: "White", shape: "Triangle", sound: 0 },
];

/// The looks a rule can have
pub fn looks() -> Value {
    json!(LOOKS.iter().map(|l| json!({ "id": l.id, "name": l.name, "size": l.size, "text": l.text, "border": l.border, "background": l.background, "sound": l.sound })).collect::<Vec<_>>())
}

impl Recipe {
    /// The choices inside a filter this app made
    pub fn read(filter: &str) -> Option<Self> {
        let line = filter.lines().take(12).find_map(|line| line.strip_prefix(MARK))?;
        serde_json::from_str(line).ok()
    }
}

fn joined<T: ToString>(numbers: &[T]) -> String {
    numbers.iter().map(T::to_string).collect::<Vec<_>>().join(" ")
}

impl OwnRule {
    /// Item names and classes cannot share a block, because the game wants every line of a block to fit.
    fn write(&self, out: &mut String, number: usize, names: &Names, left_out: &mut BTreeSet<String>) {
        let mut groups = [("BaseType ==", vec![]), ("BaseType", vec![]), ("Class ==", vec![]), ("Class", vec![])];
        for item in &self.items {
            match (names.items.contains_key(item), names.parts.contains(item)) {
                (true, _) => groups[0].1.push(item),
                (_, true) => groups[1].1.push(item),
                _ => drop(left_out.insert(item.clone())),
            }
        }
        for class in &self.classes {
            match (names.classes.contains(class), names.class_parts.contains(class)) {
                (true, _) => groups[2].1.push(class),
                (_, true) => groups[3].1.push(class),
                _ => drop(left_out.insert(class.clone())),
            }
        }
        for (condition, values) in groups.iter().filter(|(_, values)| !values.is_empty()) {
            let values: String = values.iter().map(|v| format!(" \"{v}\"")).collect();
            let _ = writeln!(out, "{} # {MINE}{number}\n\t{condition}{values}", if self.hide { "Hide" } else { "Show" });
            if !self.rarity.is_empty() {
                let _ = writeln!(out, "\tRarity {}", self.rarity.iter().map(|r| format!("{r:?}")).collect::<Vec<_>>().join(" "));
            }
            if self.min_level > 0 {
                let _ = writeln!(out, "\tItemLevel >= {}", self.min_level);
            }
            if self.min_stack > 1 {
                let _ = writeln!(out, "\tStackSize >= {}", self.min_stack);
            }
            if self.hide {
                out.push_str("\tDisableDropSound True\n\n");
                continue;
            }
            let look = LOOKS.iter().find(|l| l.id == self.look).unwrap_or(&LOOKS[2]);
            let _ = writeln!(out, "\tSetFontSize {}\n\tSetTextColor {} 255\n\tSetBorderColor {} 255\n\tSetBackgroundColor {}", look.size, joined(&look.text), joined(&look.border), joined(&look.background));
            if (1..=16).contains(&self.sound) {
                let _ = writeln!(out, "\tPlayAlertSound {} 300", self.sound);
            }
            if self.beam {
                let _ = writeln!(out, "\tPlayEffect {}", look.color);
            }
            if self.icon {
                let _ = writeln!(out, "\tMinimapIcon 1 {} {}", look.color, look.shape);
            }
            out.push('\n');
        }
    }
}

/// Changes the volume of an alert line; other lines stay as they are.
fn quieter(line: &str, percent: u32) -> Option<String> {
    let start = line.trim_start();
    if !start.starts_with("PlayAlertSound") && !start.starts_with("CustomAlertSound") {
        return None;
    }
    let (before, volume) = line.trim_end().rsplit_once(' ')?;
    // Without a volume, the last word is the sound itself
    let has_volume = before.trim_start().contains(' ');
    let volume: u32 = volume.parse().ok().filter(|_| has_volume)?;
    Some(format!("{before} {}", volume * percent / 100))
}

/// Writes the whole filter. Also returns the names the base does not know, which are left out.
pub fn compose(recipe: &Recipe, base: &str) -> Result<(String, Vec<String>)> {
    let names = Filter::parse(base).names();
    let mut left_out = BTreeSet::new();
    let mut own = String::new();
    for (i, rule) in recipe.rules.iter().enumerate() {
        rule.write(&mut own, i, &names, &mut left_out);
    }
    if recipe.min_gold > 1 && names.items.contains_key("Gold") {
        let _ = writeln!(own, "Hide # {MINE}gold\n\tBaseType == \"Gold\"\n\tStackSize < {}\n\tDisableDropSound True\n", recipe.min_gold);
    }
    let mut out = format!("# Made with Wayfarer. Change it there, or your changes are lost the next time it is saved.\n{MARK}{}\n", serde_json::to_string(recipe)?);
    if base.contains("NeverSink") {
        out.push_str("#\n# Everything below \"THE BASE FILTER\" is the work of NeverSink: https://www.filterblade.xyz/?game=Poe2\n#\n");
        for line in NEVERSINK_LICENSE.lines() {
            let _ = writeln!(out, "# {line}");
        }
    }
    let _ = write!(out, "\n# YOUR RULES\n\n{own}\n# THE BASE FILTER\n\n");
    // What the website wrote about its own copy no longer holds for this one
    let synced = ["#Online Item Filter", "#name:", "#realm:", "#filterVersion:", "#lastUpdate:", "#creator:", "#type:", "#description:"];
    for line in base.lines().skip_while(|line| synced.iter().any(|s| line.starts_with(s))) {
        match quieter(line, recipe.volume.min(100)).filter(|_| recipe.volume < 100) {
            Some(changed) => out.push_str(&changed),
            None => out.push_str(line),
        }
        out.push_str("\r\n");
    }
    Ok((out.replace("\r\n", "\n").replace('\n', "\r\n"), left_out.into_iter().collect()))
}

/// Shows how items would look on the ground in an area of the given level.
pub fn preview(recipe: &Recipe, base: &str, area: i64) -> Result<Value> {
    let (text, left_out) = compose(recipe, base)?;
    let filter = Filter::parse(&text);
    let names = filter.names();
    let drop = |label: &str, base: &str, class: &str, rarity: &str, numbers: &[(&'static str, i64)]| {
        let mut all = vec![("AreaLevel", area), ("ItemLevel", area), ("StackSize", 1), ("Width", 2), ("Height", 2)];
        all.extend_from_slice(numbers);
        (label.to_string(), Drop { base: base.into(), class: class.into(), rarity: rarity.into(), numbers: all.into_iter().collect() })
    };
    let mut drops = Vec::new();
    for rule in &recipe.rules {
        let rarity = rule.rarity.first().map_or("Normal".to_string(), |r| format!("{r:?}"));
        let numbers = [("ItemLevel", area.max(rule.min_level.into())), ("StackSize", rule.min_stack.max(1).into())];
        let mut add = |name: &str, class: &str| {
            let label = if rule.min_stack > 1 { format!("{}x {name}", rule.min_stack) } else { name.to_string() };
            drops.push(drop(&label, name, class, &rarity, &numbers));
        };
        for item in rule.items.iter().filter(|item| !left_out.contains(item)).take(8) {
            add(item, names.items.get(item).and_then(Option::as_deref).unwrap_or_default());
        }
        for class in rule.classes.iter().take(12) {
            if let Some((name, _)) = names.items.iter().find(|(_, of)| of.as_ref() == Some(class)) {
                add(name, class);
            }
        }
    }
    let currency = "Stackable Currency";
    let tier = [("UnidentifiedItemTier", if area >= 75 { 5 } else { 1 })];
    let waystone = ((area - 64).clamp(1, 15), if area >= 65 { "Rare" } else { "Normal" });
    drops.extend([
        drop("Mirror of Kalandra", "Mirror of Kalandra", currency, "Normal", &[]),
        drop("Divine Orb", "Divine Orb", currency, "Normal", &[]),
        drop("Omen of Whittling", "Omen of Whittling", "Omen", "Normal", &[]),
        drop("Exalted Orb", "Exalted Orb", currency, "Normal", &[]),
        drop("Chaos Orb", "Chaos Orb", currency, "Normal", &[]),
        drop("Regal Orb", "Regal Orb", currency, "Normal", &[]),
        drop("Orb of Augmentation", "Orb of Augmentation", currency, "Normal", &[]),
        drop("Scroll of Wisdom", "Scroll of Wisdom", currency, "Normal", &[]),
        drop("5,000x Gold", "Gold", currency, "Normal", &[("StackSize", 5000)]),
        drop("900x Gold", "Gold", currency, "Normal", &[("StackSize", 900)]),
        drop("80x Gold", "Gold", currency, "Normal", &[("StackSize", 80)]),
        drop(&format!("Waystone (Tier {})", waystone.0), &format!("Waystone (Tier {})", waystone.0), "Waystones", waystone.1, &[("WaystoneTier", waystone.0)]),
        drop("Breach Tablet", "Breach Tablet", "Tablet", "Magic", &[]),
        drop("Greater Iron Rune", "Greater Iron Rune", "Augment", "Normal", &[]),
        drop("Iron Rune", "Iron Rune", "Augment", "Normal", &[]),
        drop("Heavy Belt", "Heavy Belt", "Belts", "Unique", &[("Height", 1)]),
        drop("Sapphire Ring", "Sapphire Ring", "Rings", "Rare", &[tier[0], ("Width", 1), ("Height", 1)]),
        drop("Bone Wand", "Bone Wand", "Wands", "Rare", &[tier[0], ("Width", 1), ("Height", 3)]),
        drop("Iron Cuirass", "Iron Cuirass", "Body Armours", "Rare", &[tier[0], ("Height", 3)]),
        drop("Sapphire", "Sapphire", "Jewels", "Rare", &[("Width", 1), ("Height", 1)]),
        drop("Iron Ring", "Iron Ring", "Rings", "Magic", &[("Width", 1), ("Height", 1)]),
        drop("Iron Crown", "Iron Crown", "Helmets", "Normal", &[]),
        drop("Ultimate Life Flask", "Ultimate Life Flask", "Life Flasks", "Magic", &[("Width", 1)]),
    ]);
    let mut seen = BTreeSet::new();
    let drops: Vec<Value> = drops
        .into_iter()
        .filter(|(label, drop)| seen.insert((label.clone(), drop.rarity.clone())))
        .map(|(label, drop)| {
            let mut look = filter.look(&drop);
            look["name"] = json!(label);
            look["rarity"] = json!(drop.rarity);
            look["mine"] = json!(look["rule"].as_str().is_some_and(|rule| rule.starts_with(MINE)));
            look
        })
        .collect();
    Ok(json!({ "drops": drops, "left_out": left_out }))
}

impl Base {
    /// Where NeverSink keeps a version of the filter
    pub fn path(level: usize, style: &str) -> Result<String> {
        let level = LEVELS.get(level).context("no such strictness")?;
        let style = STYLES.iter().find(|s| **s == style).context("no such style")?;
        Ok(match *style {
            "DEFAULT" => format!("NeverSink's filter 2 - {level}.filter"),
            style => format!("(STYLE) {style}/NeverSink's filter 2 - {level} ({}) .filter", style.to_lowercase()),
        })
    }

    pub fn styles() -> &'static [&'static str] {
        &STYLES
    }
}

const LEVELS: [&str; 7] = ["0-SOFT", "1-REGULAR", "2-SEMI-STRICT", "3-STRICT", "4-VERY-STRICT", "5-UBER-STRICT", "6-UBER-PLUS-STRICT"];
const STYLES: [&str; 10] = ["DEFAULT", "AURA", "COBALT", "CUSTOMSOUNDS", "DARKMODE", "MYTHIC", "NEBULA", "SUNPRISM", "VAAL", "ZEN"];

#[cfg(test)]
mod tests {
    use super::*;

    const BASE: &str = "#Online Item Filter\r\n#name:NeverSink-x\r\n# NeverSink's filter\r\nShow # $type->currency\r\n\tClass == \"Stackable Currency\"\r\n\tBaseType == \"Divine Orb\" \"Exalted Orb\" \"Gold\"\r\n\tPlayAlertSound 6 300\r\n\tCustomAlertSound \"3uniques.mp3\" 200\r\nHide # gems\r\n\tBaseType \"Uncut Skill Gem\"\r\nHide\r\n\tClass == \"Rings\"\r\n";

    fn recipe(rules: Value) -> Recipe {
        serde_json::from_value(json!({ "name": "Mine", "base": { "kind": "neversink", "level": 2, "style": "DEFAULT" }, "rules": rules })).unwrap()
    }

    fn drop_of<'a>(preview: &'a Value, name: &str) -> &'a Value {
        preview["drops"].as_array().unwrap().iter().find(|d| d["name"] == name).unwrap()
    }

    #[test]
    fn own_rules_come_first_and_can_be_read_back() {
        let recipe = recipe(json!([{ "hide": true, "items": ["Exalted Orb"] }, { "hide": false, "items": ["Uncut Skill Gem"], "classes": ["Rings"], "rarity": ["Rare"], "look": "gear", "sound": 3, "beam": true, "icon": true }]));
        let (text, left_out) = compose(&recipe, BASE).unwrap();
        assert!(left_out.is_empty());
        assert_eq!(Recipe::read(&text).unwrap(), recipe);
        assert!(text.contains("Copyright (c) 2026 NeverSink") && !text.contains("#name:"));
        assert!(text.contains("\tBaseType \"Uncut Skill Gem\"\r\n\tRarity Rare\r\n") && text.contains("\tClass == \"Rings\"\r\n\tRarity Rare\r\n"));
        let preview = preview(&recipe, BASE, 80).unwrap();
        assert_eq!((drop_of(&preview, "Exalted Orb")["shown"].as_bool(), drop_of(&preview, "Exalted Orb")["mine"].as_bool()), (Some(false), Some(true)));
        assert_eq!(drop_of(&preview, "Divine Orb")["mine"], false);
        assert_eq!(drop_of(&preview, "Sapphire Ring")["beam"], "Yellow");
        assert_eq!(drop_of(&preview, "Iron Ring")["shown"], false);
    }

    #[test]
    fn a_rule_without_known_names_is_dropped_not_widened() {
        let (text, left_out) = compose(&recipe(json!([{ "hide": true, "items": ["Bad\"\nHide"] }, { "hide": true }])), BASE).unwrap();
        assert_eq!(left_out, ["Bad\"\nHide"]);
        assert_eq!(Filter::parse(&text).len(), Filter::parse(BASE).len());
    }

    #[test]
    fn gold_and_volume() {
        let mut recipe = recipe(json!([]));
        (recipe.min_gold, recipe.volume) = (500, 50);
        let (text, _) = compose(&recipe, BASE).unwrap();
        assert!(text.contains("PlayAlertSound 6 150") && text.contains("\"3uniques.mp3\" 100"));
        let preview = preview(&recipe, BASE, 80).unwrap();
        assert_eq!((drop_of(&preview, "80x Gold")["shown"].as_bool(), drop_of(&preview, "900x Gold")["shown"].as_bool()), (Some(false), Some(true)));
    }

    #[test]
    fn neversink_paths() {
        assert_eq!(Base::path(2, "DEFAULT").unwrap(), "NeverSink's filter 2 - 2-SEMI-STRICT.filter");
        assert_eq!(Base::path(0, "VAAL").unwrap(), "(STYLE) VAAL/NeverSink's filter 2 - 0-SOFT (vaal) .filter");
        assert!(Base::path(7, "DEFAULT").is_err() && Base::path(0, "../x").is_err());
    }
}
