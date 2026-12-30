//! Undo and redo for the whole build: gear, gems, passives and settings together.

use serde_json::{json, Value};

const LIMIT: usize = 100;

struct Step {
    state: u64,
    xml: String,
    label: String,
}

#[derive(Default)]
pub struct History {
    past: Vec<Step>,
    future: Vec<Step>,
    /// Number of the state the build is in now
    state: u64,
    newest: u64,
}

impl History {
    pub fn clear(&mut self) {
        *self = Self::default();
    }

    pub fn record(&mut self, before: String, label: &str) {
        if self.past.len() == LIMIT {
            self.past.remove(0);
        }
        self.past.push(Step { state: self.state, xml: before, label: label.to_string() });
        self.future.clear();
        self.newest += 1;
        self.state = self.newest;
    }

    /// The build to return to, given the build as it is now
    pub fn step(&mut self, now: String, back: bool) -> Option<String> {
        let (from, to) = if back { (&mut self.past, &mut self.future) } else { (&mut self.future, &mut self.past) };
        let step = from.pop()?;
        to.push(Step { state: self.state, xml: now, label: step.label });
        self.state = step.state;
        Some(step.xml)
    }

    pub fn describe(&self) -> Value {
        json!({ "undo": self.past.last().map(|s| &s.label), "redo": self.future.last().map(|s| &s.label), "state": self.state })
    }
}

#[cfg(test)]
mod tests {
    use super::History;

    #[test]
    fn undo_and_redo_walk_the_same_steps() {
        let mut history = History::default();
        history.record("a".into(), "one");
        history.record("b".into(), "two");
        assert_eq!(history.step("c".into(), true).as_deref(), Some("b"));
        assert_eq!(history.step("b".into(), true).as_deref(), Some("a"));
        assert_eq!(history.step("a".into(), true), None);
        assert_eq!(history.step("a".into(), false).as_deref(), Some("b"));
        assert_eq!(history.describe()["redo"], "two");
        history.record("b".into(), "three");
        assert_eq!(history.step("d".into(), false), None);
    }

    #[test]
    fn only_the_same_build_has_the_same_number() {
        let mut history = History::default();
        let number = |history: &History| history.describe()["state"].as_u64().unwrap();
        history.record("a".into(), "one");
        let saved = number(&history);
        history.step("b".into(), true);
        assert_eq!(number(&history), 0);
        history.record("a".into(), "other");
        assert_ne!(number(&history), saved);
        history.step("c".into(), true);
        assert_eq!(number(&history), 0);
    }
}
