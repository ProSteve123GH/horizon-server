//! Narrow read hooks that replace client-shaped `Game` fields for the dedicated server.
//!
//! These traits are deliberately small: they expose only what the dedicated loop actually reads
//! from `res`, `pack`, `ui`, `settings`, `adv` and entity-count state. No renderer, window, audio or
//! input type appears here. The full-size implementations stay with `Game`; the headless `Server`
//! will provide server-only implementations.

use std::collections::HashMap;

/// Game rules and difficulty as seen by the dedicated command/status paths.
pub trait Rules {
    fn rule(&self, name: &str) -> Option<String>;
    fn difficulty(&self) -> i32;
}

/// Registry/data-pack access: the only part of `res`/`pack` the server loop needs.
pub trait Registry {
    fn contains_item(&self, id: &str) -> bool;
    fn enabled_data_pack(&self, id: &str) -> bool;
}

/// View and simulation distance, the only settings the server loop reads.
pub trait Distances {
    fn view_distance(&self) -> u32;
    fn simulation_distance(&self) -> u32;
}

/// The entity-count view used by status and perf reports (no render entity types).
pub trait EntityCounts {
    fn count(&self, family: &str) -> usize;
    fn total(&self) -> usize {
        [
            "mobs",
            "dropped",
            "orbs",
            "carts",
            "boats",
            "falling",
            "paintings",
            "item_frames",
            "armor_stands",
            "cushions",
            "tridents",
            "rockets",
            "tnts",
        ]
        .iter()
        .map(|family| self.count(family))
        .sum()
    }
}

/// The advancement tree access used by `/advancement` transfer handling.
pub trait Advancements {
    fn has_advancement(&self, id: &str) -> bool;
}

/// A minimal in-memory implementation, useful for tests and for early headless builds.
#[derive(Default)]
pub struct SimpleHooks {
    rules: HashMap<String, String>,
    difficulty: i32,
    items: Vec<String>,
    packs: Vec<String>,
    view: u32,
    simulation: u32,
    entities: HashMap<String, usize>,
    advancements: Vec<String>,
}

impl SimpleHooks {
    pub fn new() -> Self {
        Self {
            view: 10,
            simulation: 10,
            ..Self::default()
        }
    }

    pub fn with_rule(mut self, name: &str, value: &str) -> Self {
        self.rules.insert(name.to_owned(), value.to_owned());
        self
    }

    pub fn with_difficulty(mut self, difficulty: i32) -> Self {
        self.difficulty = difficulty;
        self
    }

    pub fn with_item(mut self, id: &str) -> Self {
        self.items.push(id.to_owned());
        self
    }

    pub fn with_pack(mut self, id: &str) -> Self {
        self.packs.push(id.to_owned());
        self
    }

    pub fn with_distances(mut self, view: u32, simulation: u32) -> Self {
        self.view = view;
        self.simulation = simulation;
        self
    }

    pub fn with_entity_count(mut self, family: &str, count: usize) -> Self {
        self.entities.insert(family.to_owned(), count);
        self
    }

    pub fn with_advancement(mut self, id: &str) -> Self {
        self.advancements.push(id.to_owned());
        self
    }
}

impl Rules for SimpleHooks {
    fn rule(&self, name: &str) -> Option<String> {
        self.rules.get(name).cloned()
    }

    fn difficulty(&self) -> i32 {
        self.difficulty
    }
}

impl Registry for SimpleHooks {
    fn contains_item(&self, id: &str) -> bool {
        self.items.iter().any(|item| item == id)
    }

    fn enabled_data_pack(&self, id: &str) -> bool {
        self.packs.iter().any(|pack| pack == id)
    }
}

impl Distances for SimpleHooks {
    fn view_distance(&self) -> u32 {
        self.view
    }

    fn simulation_distance(&self) -> u32 {
        self.simulation
    }
}

impl EntityCounts for SimpleHooks {
    fn count(&self, family: &str) -> usize {
        self.entities.get(family).copied().unwrap_or(0)
    }
}

impl Advancements for SimpleHooks {
    fn has_advancement(&self, id: &str) -> bool {
        self.advancements.iter().any(|entry| entry == id)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hooks_expose_only_the_values_the_server_reads() {
        let hooks = SimpleHooks::new()
            .with_rule("pvp", "true")
            .with_difficulty(2)
            .with_item("minecraft:stone")
            .with_pack("minecraft:vanilla")
            .with_distances(8, 6)
            .with_entity_count("mobs", 4)
            .with_entity_count("carts", 2)
            .with_advancement("minecraft:story/mine_stone");
        assert_eq!(hooks.rule("pvp").as_deref(), Some("true"));
        assert_eq!(hooks.rule("unknown"), None);
        assert_eq!(hooks.difficulty(), 2);
        assert!(hooks.contains_item("minecraft:stone"));
        assert!(!hooks.contains_item("minecraft:dirt"));
        assert!(hooks.enabled_data_pack("minecraft:vanilla"));
        assert_eq!((hooks.view_distance(), hooks.simulation_distance()), (8, 6));
        assert_eq!(hooks.total(), 6);
        assert!(hooks.has_advancement("minecraft:story/mine_stone"));
    }
}
