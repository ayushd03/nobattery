use std::error::Error;

use tray_icon::menu::{CheckMenuItem, Menu, MenuItem, PredefinedMenuItem, Submenu};
use tray_icon::{TrayIcon, TrayIconBuilder};

use crate::alert::sound::{self, SOUNDS};
use crate::autostart;
use crate::config::Config;
use crate::icon;
use nobattery_core::{BatterySnapshot, DURATION_PRESETS, THRESHOLDS};

pub struct Tray {
    icon: TrayIcon,
    status: MenuItem,
    thresholds: Vec<CheckMenuItem>,
    sound: CheckMenuItem,
    sound_choices: Vec<CheckMenuItem>,
    flash: CheckMenuItem,
    ignore_charging: CheckMenuItem,
    durations: Vec<CheckMenuItem>,
    pause: CheckMenuItem,
    dismiss: MenuItem,
    autostart: CheckMenuItem,
}

impl Tray {
    pub fn new(config: &Config, paused: bool) -> Result<Self, Box<dyn Error>> {
        let menu = Menu::new();
        let status = MenuItem::with_id("status", "Starting…", false, None);
        menu.append(&status)?;
        menu.append(&PredefinedMenuItem::separator())?;

        let threshold_menu = Submenu::new("Alert at", true);
        let mut thresholds = Vec::new();
        for pct in THRESHOLDS {
            let item = CheckMenuItem::with_id(
                format!("t{pct}"),
                format!("{pct}%"),
                true,
                config.threshold_percent == pct,
                None,
            );
            threshold_menu.append(&item)?;
            thresholds.push(item);
        }
        menu.append(&threshold_menu)?;

        let selected = sound::resolve(&config.sound_name).id;
        let sound = CheckMenuItem::with_id("sound", "Sound", true, config.sound, None);
        let alarm_menu = Submenu::new("Alarm sound", true);
        let mut sound_choices = Vec::new();
        for opt in SOUNDS {
            let item = CheckMenuItem::with_id(
                format!("snd:{}", opt.id),
                opt.label,
                true,
                opt.id == selected,
                None,
            );
            alarm_menu.append(&item)?;
            sound_choices.push(item);
        }
        menu.append(&sound)?;
        menu.append(&alarm_menu)?;

        let flash = CheckMenuItem::with_id("flash", "Flash screen", true, config.flash, None);
        menu.append(&flash)?;

        let duration_menu = Submenu::new("Stop after", true);
        let mut durations = Vec::new();
        for (secs, label) in DURATION_PRESETS {
            let item = CheckMenuItem::with_id(
                format!("dur:{secs}"),
                *label,
                true,
                config.flash_duration_secs == *secs,
                None,
            );
            duration_menu.append(&item)?;
            durations.push(item);
        }
        menu.append(&duration_menu)?;

        let ignore_charging = CheckMenuItem::with_id(
            "ignore_charging",
            "Ignore when charging",
            true,
            config.ignore_when_charging,
            None,
        );
        menu.append(&ignore_charging)?;

        let pause = CheckMenuItem::with_id("pause", "Pause alerts", true, paused, None);
        menu.append(&pause)?;
        menu.append(&PredefinedMenuItem::separator())?;

        menu.append(&MenuItem::with_id("test", "Test alert", true, None))?;
        let dismiss = MenuItem::with_id("dismiss", "Dismiss", false, None);
        menu.append(&dismiss)?;
        menu.append(&PredefinedMenuItem::separator())?;

        let autostart_item = CheckMenuItem::with_id(
            "autostart",
            "Start at login",
            true,
            autostart::is_enabled(),
            None,
        );
        menu.append(&autostart_item)?;
        menu.append(&MenuItem::with_id("open_config", "Open config", true, None))?;
        menu.append(&PredefinedMenuItem::separator())?;
        menu.append(&MenuItem::with_id("quit", "Quit", true, None))?;

        let mut builder = TrayIconBuilder::new()
            .with_menu(Box::new(menu))
            .with_tooltip("NoBattery")
            .with_icon(icon::tray_icon());

        #[cfg(target_os = "macos")]
        {
            builder = builder.with_icon_as_template(true);
        }

        let tray = builder.build()?;
        Ok(Self {
            icon: tray,
            status,
            thresholds,
            sound,
            sound_choices,
            flash,
            ignore_charging,
            durations,
            pause,
            dismiss,
            autostart: autostart_item,
        })
    }

    pub fn set_live(
        &self,
        snap: Option<BatterySnapshot>,
        config: &Config,
        paused: bool,
        alerting: bool,
    ) {
        let text = match snap {
            Some(snap) => snap.status_line(config.threshold_percent, paused),
            None => format!(
                "{}alert at {}%",
                if paused { "Paused · " } else { "" },
                config.threshold_percent
            ),
        };
        self.status.set_text(&text);
        let _ = self.icon.set_tooltip(Some(&text));
        self.dismiss.set_enabled(alerting);

        let (percent, present) = snap.map(|s| (s.percent, s.present)).unwrap_or((0, false));
        let icon = icon::for_level(percent, present, paused);
        #[cfg(target_os = "macos")]
        {
            let _ = self.icon.set_icon_with_as_template(Some(icon), true);
            let title = if present {
                format!("{percent}%")
            } else {
                String::new()
            };
            self.icon.set_title(Some(title));
        }
        #[cfg(not(target_os = "macos"))]
        {
            let _ = self.icon.set_icon(Some(icon));
        }
    }

    pub fn sync(&self, config: &Config, paused: bool) {
        self.sound.set_checked(config.sound);
        self.flash.set_checked(config.flash);
        self.ignore_charging
            .set_checked(config.ignore_when_charging);
        self.pause.set_checked(paused);
        self.autostart.set_checked(autostart::is_enabled());
        for (item, pct) in self.thresholds.iter().zip(THRESHOLDS) {
            item.set_checked(pct == config.threshold_percent);
        }
        let selected = sound::resolve(&config.sound_name).id;
        for (item, opt) in self.sound_choices.iter().zip(SOUNDS) {
            item.set_checked(opt.id == selected);
        }
        for (item, (secs, _)) in self.durations.iter().zip(DURATION_PRESETS.iter()) {
            item.set_checked(*secs == config.flash_duration_secs);
        }
    }

    pub fn reopen_menu(&self) {
        #[cfg(target_os = "macos")]
        {
            use objc2::MainThreadMarker;
            use objc2_app_kit::NSMenuItem;
            use objc2_foundation::NSPoint;

            let Some(item) = self.icon.ns_status_item() else {
                return;
            };
            let Some(mtm) = MainThreadMarker::new() else {
                return;
            };
            let Some(button) = item.button(mtm) else {
                return;
            };
            if let Some(menu) = item.menu(mtm) {
                for entry in menu.itemArray().iter() {
                    let entry: &NSMenuItem = &entry;
                    if entry.title().to_string() != "Alarm sound" {
                        continue;
                    }
                    if let Some(sub) = entry.submenu() {
                        let loc = NSPoint::new(0.0, button.bounds().size.height);
                        let _ = sub.popUpMenuPositioningItem_atLocation_inView(
                            None,
                            loc,
                            Some(&button),
                        );
                        return;
                    }
                }
            }
            unsafe {
                button.performClick(None);
            }
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MenuCommand {
    Threshold(u8),
    Sound,
    ChooseSound(String),
    Flash,
    IgnoreCharging,
    Duration(u64),
    Pause,
    Test,
    Dismiss,
    Autostart,
    OpenConfig,
    Quit,
}

impl MenuCommand {
    pub fn from_id(id: &str) -> Option<Self> {
        match id {
            "sound" => Some(Self::Sound),
            "flash" => Some(Self::Flash),
            "ignore_charging" => Some(Self::IgnoreCharging),
            "pause" => Some(Self::Pause),
            "test" => Some(Self::Test),
            "dismiss" => Some(Self::Dismiss),
            "autostart" => Some(Self::Autostart),
            "open_config" => Some(Self::OpenConfig),
            "quit" => Some(Self::Quit),
            "status" => None,
            other => {
                if let Some(name) = other.strip_prefix("snd:") {
                    let opt = sound::resolve(name);
                    if opt.id.eq_ignore_ascii_case(name) {
                        return Some(Self::ChooseSound(opt.id.to_string()));
                    }
                    return None;
                }
                if let Some(raw) = other.strip_prefix("dur:") {
                    return raw.parse().ok().map(Self::Duration);
                }
                other
                    .strip_prefix('t')
                    .and_then(|s| s.parse::<u8>().ok())
                    .filter(|pct| THRESHOLDS.contains(pct))
                    .map(Self::Threshold)
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::MenuCommand;

    #[test]
    fn parses_new_menu_ids() {
        assert_eq!(MenuCommand::from_id("flash"), Some(MenuCommand::Flash));
        assert_eq!(
            MenuCommand::from_id("ignore_charging"),
            Some(MenuCommand::IgnoreCharging)
        );
        assert_eq!(
            MenuCommand::from_id("dur:0"),
            Some(MenuCommand::Duration(0))
        );
        assert_eq!(
            MenuCommand::from_id("dur:120"),
            Some(MenuCommand::Duration(120))
        );
        assert_eq!(MenuCommand::from_id("status"), None);
        assert_eq!(
            MenuCommand::from_id("snd:siren"),
            Some(MenuCommand::ChooseSound("siren".into()))
        );
        assert_eq!(
            MenuCommand::from_id("t20"),
            Some(MenuCommand::Threshold(20))
        );
    }
}
