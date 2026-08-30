use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct BatterySnapshot {
    pub percent: u8,
    pub on_battery: bool,
    pub is_charging: bool,
    pub present: bool,
}

impl BatterySnapshot {
    pub fn status_line(&self, threshold: u8, paused: bool) -> String {
        if !self.present {
            return if paused {
                "Paused · no battery".into()
            } else {
                "No battery".into()
            };
        }
        if paused {
            return format!("Paused · {}%", self.percent);
        }
        let power = if self.is_charging || !self.on_battery {
            "charging"
        } else {
            "on battery"
        };
        format!("{}% {power} · alert at {threshold}%", self.percent)
    }

    pub fn caption(&self, threshold: u8, paused: bool, ignore_charging: bool) -> String {
        if paused {
            return "Alerts paused".into();
        }
        if !self.present {
            return "No battery".into();
        }
        if self.is_charging || !self.on_battery {
            return if ignore_charging {
                "Charging · alerts wait until you unplug".into()
            } else {
                format!("Charging · alerts at {threshold}%")
            };
        }
        if self.percent <= threshold {
            return format!("At the {threshold}% limit · plug in");
        }
        format!("Will alert at {threshold}%")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn snap(percent: u8, on_battery: bool, is_charging: bool) -> BatterySnapshot {
        BatterySnapshot {
            percent,
            on_battery,
            is_charging,
            present: true,
        }
    }

    #[test]
    fn status_line_names_the_limit() {
        let line = snap(72, true, false).status_line(20, false);
        assert_eq!(line, "72% on battery · alert at 20%");
    }

    #[test]
    fn caption_paused_and_charging() {
        assert_eq!(
            snap(40, true, false).caption(20, true, true),
            "Alerts paused"
        );
        assert_eq!(
            snap(40, false, true).caption(20, false, true),
            "Charging · alerts wait until you unplug"
        );
        assert_eq!(
            snap(18, true, false).caption(20, false, true),
            "At the 20% limit · plug in"
        );
    }
}
