mod flash;
pub mod sound;
mod tone;

use std::time::{Duration, Instant};

use winit::event_loop::ActiveEventLoop;
use winit::window::WindowId;

use crate::config::Config;

use self::flash::Overlays;

pub struct AlertController {
    overlays: Overlays,
    active: bool,
    flash_on: bool,
    started_at: Option<Instant>,
    next_phase: Option<Instant>,
    next_sound: Option<Instant>,
    config: AlertSettings,
}

#[derive(Clone)]
struct AlertSettings {
    flash: bool,
    sound: bool,
    sound_name: String,
    duration: Duration,
    phase: Duration,
    sound_repeat: Duration,
}

impl AlertSettings {
    fn from_config(config: &Config) -> Self {
        let hz = (config.flash_hz as f64).max(0.5);
        Self {
            flash: config.flash,
            sound: config.sound,
            sound_name: sound::resolve(&config.sound_name).id.to_string(),
            duration: Duration::from_secs(config.flash_duration_secs),
            phase: Duration::from_secs_f64(0.5 / hz),
            sound_repeat: Duration::from_secs(config.sound_repeat_secs),
        }
    }
}

impl AlertController {
    pub fn new(config: &Config) -> Self {
        Self {
            overlays: Overlays::new(),
            active: false,
            flash_on: false,
            started_at: None,
            next_phase: None,
            next_sound: None,
            config: AlertSettings::from_config(config),
        }
    }

    pub fn apply_config(&mut self, config: &Config) {
        self.config = AlertSettings::from_config(config);
    }

    pub fn is_active(&self) -> bool {
        self.active
    }

    pub fn owns(&self, id: WindowId) -> bool {
        self.overlays.owns(id)
    }

    pub fn start(&mut self, event_loop: &ActiveEventLoop) {
        self.stop();
        self.active = true;
        self.flash_on = true;
        let now = Instant::now();
        self.started_at = Some(now);
        self.next_phase = Some(now + self.config.phase);
        if self.config.sound {
            sound::start(&self.config.sound_name);
            let every = self.config.sound_repeat.max(Duration::from_secs(1));
            self.next_sound = Some(now + every);
        }
        if self.config.flash {
            self.overlays.create(event_loop);
        }
        eprintln!(
            "nobattery: alert started ({} overlay{})",
            self.overlays.len(),
            if self.overlays.len() == 1 { "" } else { "s" }
        );
    }

    pub fn stop(&mut self) {
        sound::stop();
        self.overlays.destroy();
        self.active = false;
        self.flash_on = false;
        self.started_at = None;
        self.next_phase = None;
        self.next_sound = None;
    }

    pub fn next_wake(&self) -> Option<Instant> {
        if !self.active {
            return None;
        }
        match (self.next_phase, self.next_sound) {
            (Some(a), Some(b)) => Some(a.min(b)),
            (Some(a), None) => Some(a),
            (None, Some(b)) => Some(b),
            (None, None) => None,
        }
    }

    pub fn tick(&mut self, _event_loop: &ActiveEventLoop) {
        if !self.active {
            return;
        }
        let now = Instant::now();
        if !self.config.duration.is_zero() {
            if let Some(started) = self.started_at {
                if now.saturating_duration_since(started) >= self.config.duration {
                    self.stop();
                    return;
                }
            }
        }
        if let Some(due) = self.next_phase {
            if now >= due {
                self.flash_on = !self.flash_on;
                self.overlays.set_visible(self.flash_on);
                self.next_phase = Some(now + self.config.phase);
            }
        }
        if let Some(due) = self.next_sound {
            if now >= due {
                sound::pulse();
                let every = self.config.sound_repeat.max(Duration::from_secs(1));
                self.next_sound = Some(now + every);
            }
        }
    }

    pub fn redraw(&mut self, id: WindowId) {
        self.overlays.paint(id);
    }
}
