use std::collections::HashMap;

use serde::{Deserialize, Serialize};

use crate::game::Preset;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct PlayerPrefs {
    pub best_times: HashMap<String, f32>,
    pub dark_mode: bool,
}

impl Default for PlayerPrefs {
    fn default() -> Self {
        Self {
            best_times: HashMap::new(),
            dark_mode: true,
        }
    }
}

impl PlayerPrefs {
    pub fn preset_key(preset: Preset) -> Option<&'static str> {
        match preset {
            Preset::Beginner => Some("beginner"),
            Preset::Intermediate => Some("intermediate"),
            Preset::Expert => Some("expert"),
            Preset::Custom => None,
        }
    }

    pub fn record_time(&mut self, preset: Preset, secs: f32) -> bool {
        let Some(key) = Self::preset_key(preset) else {
            return false;
        };
        match self.best_times.get(key) {
            Some(&prev) if secs >= prev => false,
            _ => {
                self.best_times.insert(key.to_string(), secs);
                true
            }
        }
    }

    pub fn best_for(&self, preset: Preset) -> Option<f32> {
        let key = Self::preset_key(preset)?;
        self.best_times.get(key).copied()
    }

    pub fn to_json(&self) -> String {
        serde_json::to_string(self).unwrap_or_default()
    }

    pub fn from_json(raw: &str) -> Self {
        serde_json::from_str(raw).unwrap_or_default()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn records_only_strictly_better_time_and_skips_custom() {
        let mut prefs = PlayerPrefs::default();
        assert!(prefs.record_time(Preset::Beginner, 42.5));
        assert!(!prefs.record_time(Preset::Beginner, 50.0));
        assert!(prefs.record_time(Preset::Beginner, 38.2));
        assert_eq!(prefs.best_for(Preset::Beginner), Some(38.2));
        assert!(!prefs.record_time(Preset::Custom, 10.0));
        assert_eq!(prefs.best_for(Preset::Custom), None);
    }

    #[test]
    fn roundtrips_json_and_recovers_on_corrupt_input() {
        let mut prefs = PlayerPrefs::default();
        prefs.dark_mode = false;
        prefs.record_time(Preset::Expert, 111.4);

        let json = prefs.to_json();
        let loaded = PlayerPrefs::from_json(&json);
        assert_eq!(loaded, prefs);
        assert_eq!(PlayerPrefs::from_json("{broken"), PlayerPrefs::default());
    }
}
