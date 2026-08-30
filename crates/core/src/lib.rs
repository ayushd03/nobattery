pub mod config;
pub mod snapshot;
pub mod sound;
pub mod tone;
pub mod trigger;

pub use config::{duration_label, Config, DURATION_PRESETS, THRESHOLDS};
pub use snapshot::BatterySnapshot;
pub use sound::{default_sound_id, resolve, SoundOption, SOUNDS};
pub use trigger::{TriggerConfig, TriggerEngine, TriggerEvent};
