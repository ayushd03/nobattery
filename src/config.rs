use serde::{Deserialize, Serialize};
use std::fs;
use std::io::{self, Write};
use std::path::PathBuf;

use crate::trigger::TriggerConfig;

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
    "siren".into()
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
    pub fn load() -> Self {
        let path = config_path();
        match fs::read_to_string(&path) {
            Ok(raw) => match toml::from_str::<Config>(&raw) {
                Ok(mut cfg) => {
                    cfg.sanitize();
                    cfg
                }
                Err(err) => {
                    eprintln!("nobattery: invalid config ({err}); using defaults");
                    let cfg = Config::default();
                    let _ = cfg.save();
                    cfg
                }
            },
            Err(err) if err.kind() == io::ErrorKind::NotFound => {
                let cfg = Config::default();
                if let Err(write_err) = cfg.save() {
                    eprintln!("nobattery: could not write config: {write_err}");
                }
                cfg
            }
            Err(err) => {
                eprintln!("nobattery: could not read config ({err}); using defaults");
                Config::default()
            }
        }
    }

    pub fn save(&self) -> io::Result<()> {
        let path = config_path();
        if let Some(dir) = path.parent() {
            fs::create_dir_all(dir)?;
        }
        let body = toml::to_string_pretty(self).unwrap_or_else(|_| String::new());
        let mut file = fs::File::create(&path)?;
        file.write_all(body.as_bytes())?;
        Ok(())
    }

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
        self.sound_name = crate::alert::sound::resolve(&self.sound_name)
            .id
            .to_string();
    }
}

pub fn config_path() -> PathBuf {
    #[cfg(target_os = "macos")]
    {
        dirs::home_dir()
            .unwrap_or_else(|| PathBuf::from("."))
            .join("Library/Application Support/NoBattery/config.toml")
    }
    #[cfg(target_os = "windows")]
    {
        dirs::config_dir()
            .unwrap_or_else(|| PathBuf::from("."))
            .join("NoBattery/config.toml")
    }
    #[cfg(target_os = "linux")]
    {
        dirs::config_dir()
            .unwrap_or_else(|| PathBuf::from("."))
            .join("nobattery/config.toml")
    }
    #[cfg(not(any(target_os = "macos", target_os = "windows", target_os = "linux")))]
    {
        PathBuf::from("nobattery.toml")
    }
}

pub fn open_path(path: &std::path::Path) {
    #[cfg(target_os = "macos")]
    {
        let _ = std::process::Command::new("open").arg(path).spawn();
    }
    #[cfg(target_os = "windows")]
    {
        let _ = std::process::Command::new("cmd")
            .args(["/C", "start", "", &path.to_string_lossy()])
            .spawn();
    }
    #[cfg(target_os = "linux")]
    {
        let _ = std::process::Command::new("xdg-open").arg(path).spawn();
    }
}
