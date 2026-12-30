//! Loot filters. The bases are NeverSink's work (MIT, see NEVERSINK-LICENSE.txt); the user's own rules go in front of them.

mod folder;
mod recipe;
mod rules;

pub use folder::FilterFolder;
pub use recipe::{compose, looks, preview, Base, Recipe};
pub use rules::{Drop, Filter, Names};

pub const NEVERSINK_LICENSE: &str = include_str!("../NEVERSINK-LICENSE.txt");
