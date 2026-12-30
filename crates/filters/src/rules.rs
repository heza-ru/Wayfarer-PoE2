//! The game's filter language: https://www.pathofexile.com/item-filter/about

use std::collections::{BTreeMap, BTreeSet, HashMap};

use serde_json::{json, Value};

const RARITIES: [&str; 4] = ["Normal", "Magic", "Rare", "Unique"];

struct Condition {
    key: String,
    operator: String,
    values: Vec<String>,
}

struct Rule {
    show: bool,
    comment: String,
    conditions: Vec<Condition>,
    actions: Vec<(String, Vec<String>)>,
    goes_on: bool,
}

pub struct Filter {
    rules: Vec<Rule>,
}

/// An item on the ground. Anything not given counts as zero or false.
#[derive(Clone, Default)]
pub struct Drop {
    pub base: String,
    pub class: String,
    pub rarity: String,
    /// ItemLevel, AreaLevel, StackSize and so on
    pub numbers: HashMap<&'static str, i64>,
}

/// The item names and classes a filter mentions. The game may refuse a filter with a name it does not know, so rules only use these.
#[derive(Default)]
pub struct Names {
    /// Full item names, with the class when the filter tells it
    pub items: BTreeMap<String, Option<String>>,
    /// Parts of item names
    pub parts: BTreeSet<String>,
    pub classes: BTreeSet<String>,
    pub class_parts: BTreeSet<String>,
}

/// Splits a line into words, keeping quoted ones whole, and the comment after `#`.
fn words(line: &str) -> (Vec<String>, &str) {
    let mut found = Vec::new();
    let mut rest = line.trim();
    while !rest.is_empty() {
        if let Some(comment) = rest.strip_prefix('#') {
            return (found, comment.trim());
        }
        let (word, after) = match rest.strip_prefix('"') {
            Some(quoted) => quoted.split_once('"').unwrap_or((quoted, "")),
            None => rest.split_at(rest.find(|c: char| c.is_whitespace() || c == '#' || c == '"').unwrap_or(rest.len())),
        };
        found.push(word.to_string());
        rest = after.trim_start();
    }
    (found, "")
}

fn is_action(key: &str) -> bool {
    key.starts_with("Set") || key.starts_with("Play") || key.starts_with("CustomAlertSound") || matches!(key, "MinimapIcon" | "DisableDropSound" | "EnableDropSound")
}

fn compare(operator: &str, value: i64, wanted: i64) -> bool {
    match operator {
        ">=" => value >= wanted,
        "<=" => value <= wanted,
        ">" => value > wanted,
        "<" => value < wanted,
        "!" | "!=" => value != wanted,
        _ => value == wanted,
    }
}

impl Condition {
    fn names(&self, value: &str) -> bool {
        self.values.iter().any(|v| if self.operator == "==" { v == value } else { value.contains(v.as_str()) })
    }

    fn holds(&self, drop: &Drop) -> bool {
        match self.key.as_str() {
            "BaseType" => self.names(&drop.base),
            "Class" => self.names(&drop.class),
            "Rarity" => {
                let rank = |name: &str| RARITIES.iter().position(|r| *r == name).map_or(-1, |i| i as i64);
                self.values.iter().any(|v| compare(&self.operator, rank(&drop.rarity), rank(v)))
            }
            key => match self.values.first().map(String::as_str) {
                // Corrupted, mirrored and so on; the sample items are none of these
                Some("True") => false,
                Some("False") => true,
                Some(number) if self.values.len() == 1 => number.parse().is_ok_and(|wanted| compare(&self.operator, drop.numbers.get(key).copied().unwrap_or(0), wanted)),
                _ => false,
            },
        }
    }
}

impl Filter {
    pub fn parse(text: &str) -> Self {
        let mut rules: Vec<Rule> = Vec::new();
        for line in text.lines() {
            let (mut words, comment) = words(line);
            if words.is_empty() {
                continue;
            }
            let key = words.remove(0);
            if key == "Show" || key == "Hide" {
                rules.push(Rule { show: key == "Show", comment: comment.to_string(), conditions: Vec::new(), actions: Vec::new(), goes_on: false });
                continue;
            }
            let Some(rule) = rules.last_mut() else { continue };
            if key == "Continue" {
                rule.goes_on = true;
            } else if is_action(&key) {
                rule.actions.push((key, words));
            } else {
                let has_operator = words.first().is_some_and(|w| !w.is_empty() && w.chars().all(|c| "=<>!".contains(c)) || w.strip_prefix(['>', '<', '=']).is_some_and(|n| n.trim_start_matches('=').parse::<i64>().is_ok()));
                let mut operator = String::new();
                if has_operator {
                    let first = words.remove(0);
                    let number = first.trim_start_matches(['=', '<', '>', '!']);
                    operator = first[..first.len() - number.len()].to_string();
                    if !number.is_empty() {
                        words.insert(0, number.to_string());
                    }
                }
                rule.conditions.push(Condition { key, operator, values: words });
            }
        }
        Self { rules }
    }

    pub fn len(&self) -> usize {
        self.rules.len()
    }

    pub fn is_empty(&self) -> bool {
        self.rules.is_empty()
    }

    /// How the game would show an item: the first rule that fits decides.
    pub fn look(&self, drop: &Drop) -> Value {
        let mut look = json!({ "shown": true, "size": 32, "rule": "" });
        for rule in self.rules.iter().filter(|rule| rule.conditions.iter().all(|c| c.holds(drop))) {
            look["shown"] = json!(rule.show);
            look["rule"] = json!(rule.comment);
            for (action, values) in &rule.actions {
                let numbers = || json!(values.iter().filter_map(|v| v.parse::<i64>().ok()).collect::<Vec<_>>());
                match action.as_str() {
                    "SetFontSize" => look["size"] = numbers()[0].clone(),
                    "SetTextColor" => look["text"] = numbers(),
                    "SetBorderColor" => look["border"] = numbers(),
                    "SetBackgroundColor" => look["background"] = numbers(),
                    "PlayAlertSound" | "PlayAlertSoundPositional" | "CustomAlertSound" | "CustomAlertSoundOptional" => look["sound"] = json!(values.first().filter(|v| *v != "None")),
                    "PlayEffect" => look["beam"] = json!(values.first().filter(|v| *v != "None")),
                    "MinimapIcon" => look["icon"] = if values.len() == 3 { json!({ "size": values[0], "color": values[1], "shape": values[2] }) } else { Value::Null },
                    _ => {}
                }
            }
            if !rule.goes_on {
                break;
            }
        }
        look
    }

    pub fn names(&self) -> Names {
        let mut names = Names::default();
        for rule in &self.rules {
            let class = rule.conditions.iter().find(|c| c.key == "Class");
            for condition in &rule.conditions {
                let values = condition.values.iter().cloned();
                match (condition.key.as_str(), condition.operator == "==") {
                    ("Class", true) => names.classes.extend(values),
                    ("Class", false) => names.class_parts.extend(values),
                    ("BaseType", false) => names.parts.extend(values),
                    ("BaseType", true) => {
                        // Currency shares its rules with incubators
                        let class = class.and_then(|c| c.values.iter().find(|v| c.values.len() == 1 || *v == "Stackable Currency"));
                        for name in values {
                            let known = names.items.entry(name).or_default();
                            if known.is_none() {
                                *known = class.cloned();
                            }
                        }
                    }
                    _ => {}
                }
            }
        }
        names.parts.retain(|part| !names.items.contains_key(part));
        names.class_parts.retain(|part| !names.classes.contains(part));
        names
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn drop(base: &str, class: &str, rarity: &str, numbers: &[(&'static str, i64)]) -> Drop {
        Drop { base: base.into(), class: class.into(), rarity: rarity.into(), numbers: numbers.iter().copied().collect() }
    }

    #[test]
    fn the_first_fitting_rule_decides() {
        let filter = Filter::parse("Show # big\n\tBaseType == \"Gold\"\n\tStackSize >= 100\n\tSetFontSize 40\n\n#Show\n#\tBaseType == \"Gold\"\nHide # small\n\tBaseType == \"Gold\"\n");
        assert_eq!(filter.len(), 2);
        let big = filter.look(&drop("Gold", "", "Normal", &[("StackSize", 100)]));
        assert_eq!((big["shown"].as_bool(), big["size"].as_i64(), big["rule"].as_str()), (Some(true), Some(40), Some("big")));
        assert_eq!(filter.look(&drop("Gold", "", "Normal", &[("StackSize", 99)]))["shown"], false);
        assert_eq!(filter.look(&drop("Gold Ring", "Rings", "Normal", &[]))["rule"], "");
    }

    #[test]
    fn continue_keeps_looking() {
        let filter = Filter::parse("Show\n\tRarity >= Rare\n\tSetFontSize 45\n\tContinue\nShow # ring\n\tClass \"Ring\"\n\tSetTextColor 1 2 3\n");
        let look = filter.look(&drop("Iron Ring", "Rings", "Unique", &[]));
        assert_eq!((look["size"].as_i64(), &look["text"], look["rule"].as_str()), (Some(45), &json!([1, 2, 3]), Some("ring")));
        assert_eq!(filter.look(&drop("Iron Ring", "Rings", "Magic", &[]))["size"], 32);
    }

    #[test]
    fn operators_can_touch_their_number() {
        let filter = Filter::parse("Hide\n\tItemLevel <=10\n");
        assert_eq!(filter.look(&drop("X", "", "Normal", &[("ItemLevel", 10)]))["shown"], false);
        assert_eq!(filter.look(&drop("X", "", "Normal", &[("ItemLevel", 11)]))["shown"], true);
    }

    #[test]
    fn names_know_their_class() {
        let names = Filter::parse("Show\n\tClass == \"Incubators\" \"Stackable Currency\"\n\tBaseType == \"Divine Orb\"\nShow\n\tBaseType \"Uncut\"\nHide\n\tClass == \"Rings\" \"Belts\"\n\tBaseType == \"Iron Ring\"\n").names();
        assert_eq!(names.items["Divine Orb"].as_deref(), Some("Stackable Currency"));
        assert_eq!(names.items["Iron Ring"], None);
        assert!(names.parts.contains("Uncut") && names.classes.contains("Belts"));
    }
}
