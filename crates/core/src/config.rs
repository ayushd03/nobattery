use serde::{Deserialize, Serialize};

use crate::sound;
use crate::trigger::TriggerConfig;

pub const THRESHOLDS: [u8; 6] = [5, 10, 15, 20, 25, 30];

/// How long an alert runs before it stops itself. `0` means until dismissed
/// or the pack recovers.
pub const DURATION_PRESETS: &[(u64, &str)] = &[
    (0, "Until dismissed"),
    (30, "30 seconds"),
    (120, "2 minutes"),
    (300, "5 minutes"),
];

pub fn duration_label(secs: u64) -> String {
    DURATION_PRESETS
        .iter()
        .find(|(s, _)| *s == secs)
        .map(|(_, label)| (*label).to_string())
        .unwrap_or_else(|| format!("{secs} seconds"))
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    #[serde(default = "default_threshold")]
    pub threshold_percent: u8,
    #[serde(default = "default_hysteresis")]
    pub hysteresis_percent: u8,
    #[serde(default = "default_true")]
    pub ignore_when_charging: bool,
    #[serde(default = "default_true")]
    pub flash: bool,
    #[serde(default = "default_flash_duration")]
    pub flash_duration_secs: u64,
    #[serde(default = "default_flash_hz")]
    pub flash_hz: u8,
    #[serde(default = "default_true")]
    pub sound: bool,
    #[serde(default = "default_sound_name")]
    pub sound_name: String,
    #[serde(default = "default_sound_repeat")]
    pub sound_repeat_secs: u64,
}

fn default_threshold() -> u8 {
    20
}
fn default_hysteresis() -> u8 {
    3
}
fn default_true() -> bool {
    true
}
fn default_flash_duration() -> u64 {
    30
}
fn default_flash_hz() -> u8 {
    2
}
fn default_sound_repeat() -> u64 {
    1
}
fn default_sound_name() -> String {
    sound::default_sound_id().into()
}

impl Default for Config {
    fn default() -> Self {
        Self {
            threshold_percent: default_threshold(),
            hysteresis_percent: default_hysteresis(),
            ignore_when_charging: true,
            flash: true,
            flash_duration_secs: default_flash_duration(),
            flash_hz: default_flash_hz(),
            sound: true,
            sound_name: default_sound_name(),
            sound_repeat_secs: default_sound_repeat(),
        }
    }
}

impl Config {
    pub fn trigger(&self) -> TriggerConfig {
        TriggerConfig {
            threshold_percent: self.threshold_percent,
            hysteresis_percent: self.hysteresis_percent,
            ignore_when_charging: self.ignore_when_charging,
        }
    }

    pub fn sanitize(&mut self) {
        if self.threshold_percent == 0 {
            self.threshold_percent = 1;
        }
        if self.threshold_percent > 100 {
            self.threshold_percent = 100;
        }
        if self.hysteresis_percent > 50 {
            self.hysteresis_percent = 50;
        }
        if self.flash_hz == 0 {
            self.flash_hz = 1;
        }
        if self.flash_hz > 10 {
            self.flash_hz = 10;
        }
        if self.sound_repeat_secs > 30 {
            self.sound_repeat_secs = 30;
        }
        self.sound_name = sound::resolve(&self.sound_name).id.to_string();
    }
}
