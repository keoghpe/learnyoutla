//! Learner progress, stored in `~/.learnyoutla/progress.toml`.

use crate::tlc::home_dir;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::fs;
use std::path::PathBuf;

#[derive(Debug, Default, Serialize, Deserialize)]
pub struct Progress {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub current: Option<String>,
    #[serde(default)]
    pub completed: Vec<String>,
    /// How many hints have been revealed, per challenge id.
    #[serde(default)]
    pub hints: BTreeMap<String, usize>,
}

fn path() -> PathBuf {
    home_dir().join("progress.toml")
}

impl Progress {
    pub fn load() -> Progress {
        fs::read_to_string(path())
            .ok()
            .and_then(|s| toml::from_str(&s).ok())
            .unwrap_or_default()
    }

    pub fn save(&self) -> Result<(), String> {
        let text = toml::to_string(self).map_err(|e| format!("couldn't save progress: {}", e))?;
        crate::util::write_file(&path(), &text)
    }

    pub fn is_done(&self, id: &str) -> bool {
        self.completed.iter().any(|c| c == id)
    }

    pub fn mark_done(&mut self, id: &str) {
        if !self.is_done(id) {
            self.completed.push(id.to_string());
        }
    }
}
