use std::collections::HashSet;
use std::fs;
use std::path::Path;

use serde::{Deserialize, Serialize};

use crate::game::types::EndingKind;

const LEDGER_PATH: &str = "endings_ledger.json";

/// Persistent local record of unlocked endings and match statistics.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct EndingsLedger {
    pub unlocked: HashSet<EndingKind>,
    pub games_played: u32,
    pub wins: u32,
}

impl EndingsLedger {
    /// Loads the ledger from `endings_ledger.json`, returning an empty ledger if absent.
    pub fn load() -> Self {
        Self::load_from(Path::new(LEDGER_PATH))
    }

    /// Loads from a specific file path (used by tests as well as default storage).
    pub fn load_from(path: &Path) -> Self {
        match fs::read_to_string(path) {
            Ok(contents) => serde_json::from_str(&contents).unwrap_or_default(),
            Err(_) => Self::default(),
        }
    }

    /// Records a completed match and returns `true` if `ending` was newly unlocked.
    pub fn record_ending(&mut self, ending: EndingKind) -> bool {
        self.games_played = self.games_played.saturating_add(1);
        if ending.is_victory() {
            self.wins = self.wins.saturating_add(1);
        }
        let is_new = self.unlocked.insert(ending);
        let _ = self.save();
        is_new
    }

    /// Saves the ledger to `endings_ledger.json`, silently ignoring filesystem errors.
    pub fn save(&self) -> std::io::Result<()> {
        self.save_to(Path::new(LEDGER_PATH))
    }

    /// Saves to a specific file path.
    pub fn save_to(&self, path: &Path) -> std::io::Result<()> {
        let json = serde_json::to_string_pretty(self)?;
        fs::write(path, json)
    }

    /// Number of unlocked endings out of 7.
    pub fn unlocked_count(&self) -> usize {
        self.unlocked.len()
    }
}
