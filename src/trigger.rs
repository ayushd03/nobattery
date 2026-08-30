use crate::battery::BatterySnapshot;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TriggerConfig {
    pub threshold_percent: u8,
    pub hysteresis_percent: u8,
    pub ignore_when_charging: bool,
}

impl Default for TriggerConfig {
    fn default() -> Self {
        Self {
            threshold_percent: 20,
            hysteresis_percent: 3,
            ignore_when_charging: true,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TriggerEvent {
    None,
    CrossedBelow,
    Recovered,
}

#[derive(Debug, Clone)]
pub struct TriggerEngine {
    config: TriggerConfig,
    last: Option<BatterySnapshot>,
    latched: bool,
}

impl TriggerEngine {
    pub fn new(config: TriggerConfig) -> Self {
        Self {
            config,
            last: None,
            latched: false,
        }
    }

    pub fn set_config(&mut self, config: TriggerConfig) {
        self.config = config;
    }

    #[allow(dead_code)]
    pub fn is_latched(&self) -> bool {
        self.latched
    }

    pub fn evaluate(&mut self, snap: BatterySnapshot) -> TriggerEvent {
        if !snap.present {
            self.last = Some(snap);
            return self.unlatch();
        }

        if self.config.ignore_when_charging && (!snap.on_battery || snap.is_charging) {
            self.last = Some(snap);
            return self.unlatch();
        }

        let below = snap.percent <= self.config.threshold_percent;
        let recovered = snap.percent
            >= self
                .config
                .threshold_percent
                .saturating_add(self.config.hysteresis_percent);

        if below && !self.latched {
            self.latched = true;
            self.last = Some(snap);
            return TriggerEvent::CrossedBelow;
        }

        if recovered && self.latched {
            self.latched = false;
            self.last = Some(snap);
            return TriggerEvent::Recovered;
        }

        self.last = Some(snap);
        TriggerEvent::None
    }

    fn unlatch(&mut self) -> TriggerEvent {
        if self.latched {
            self.latched = false;
            TriggerEvent::Recovered
        } else {
            TriggerEvent::None
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn batt(percent: u8) -> BatterySnapshot {
        BatterySnapshot {
            percent,
            on_battery: true,
            is_charging: false,
            present: true,
        }
    }

    fn charging(percent: u8) -> BatterySnapshot {
        BatterySnapshot {
            percent,
            on_battery: false,
            is_charging: true,
            present: true,
        }
    }

    fn ac(percent: u8) -> BatterySnapshot {
        BatterySnapshot {
            percent,
            on_battery: false,
            is_charging: false,
            present: true,
        }
    }

    fn none() -> BatterySnapshot {
        BatterySnapshot {
            percent: 0,
            on_battery: false,
            is_charging: false,
            present: false,
        }
    }

    fn engine() -> TriggerEngine {
        TriggerEngine::new(TriggerConfig::default())
    }

    #[test]
    fn startup_already_below_fires_once() {
        let mut eng = engine();
        assert_eq!(eng.evaluate(batt(12)), TriggerEvent::CrossedBelow);
        assert!(eng.is_latched());
        assert_eq!(eng.evaluate(batt(12)), TriggerEvent::None);
        assert_eq!(eng.evaluate(batt(10)), TriggerEvent::None);
    }

    #[test]
    fn startup_above_threshold_is_silent() {
        let mut eng = engine();
        assert_eq!(eng.evaluate(batt(50)), TriggerEvent::None);
        assert!(!eng.is_latched());
    }

    #[test]
    fn equal_to_threshold_counts_as_below() {
        let mut eng = engine();
        assert_eq!(eng.evaluate(batt(20)), TriggerEvent::CrossedBelow);
    }

    #[test]
    fn zero_percent_fires() {
        let mut eng = engine();
        assert_eq!(eng.evaluate(batt(0)), TriggerEvent::CrossedBelow);
    }

    #[test]
    fn hysteresis_ignores_bounce_around_threshold() {
        let mut eng = engine();
        assert_eq!(eng.evaluate(batt(19)), TriggerEvent::CrossedBelow);
        assert_eq!(eng.evaluate(batt(21)), TriggerEvent::None);
        assert_eq!(eng.evaluate(batt(19)), TriggerEvent::None);
        assert_eq!(eng.evaluate(batt(23)), TriggerEvent::Recovered);
        assert_eq!(eng.evaluate(batt(19)), TriggerEvent::CrossedBelow);
    }

    #[test]
    fn ac_plugin_recovers_mid_alert() {
        let mut eng = engine();
        assert_eq!(eng.evaluate(batt(10)), TriggerEvent::CrossedBelow);
        assert_eq!(eng.evaluate(ac(10)), TriggerEvent::Recovered);
        assert!(!eng.is_latched());
    }

    #[test]
    fn charging_recovers_when_ignore_enabled() {
        let mut eng = engine();
        assert_eq!(eng.evaluate(batt(8)), TriggerEvent::CrossedBelow);
        assert_eq!(eng.evaluate(charging(8)), TriggerEvent::Recovered);
    }

    #[test]
    fn charging_still_alerts_when_ignore_disabled() {
        let mut eng = TriggerEngine::new(TriggerConfig {
            ignore_when_charging: false,
            ..TriggerConfig::default()
        });
        assert_eq!(eng.evaluate(charging(8)), TriggerEvent::CrossedBelow);
    }

    #[test]
    fn no_battery_never_alerts() {
        let mut eng = engine();
        assert_eq!(eng.evaluate(none()), TriggerEvent::None);
        assert_eq!(eng.evaluate(none()), TriggerEvent::None);
    }

    #[test]
    fn no_battery_unlatches() {
        let mut eng = engine();
        assert_eq!(eng.evaluate(batt(5)), TriggerEvent::CrossedBelow);
        assert_eq!(eng.evaluate(none()), TriggerEvent::Recovered);
    }

    #[test]
    fn lowering_threshold_can_recover() {
        let mut eng = engine();
        assert_eq!(eng.evaluate(batt(15)), TriggerEvent::CrossedBelow);
        eng.set_config(TriggerConfig {
            threshold_percent: 5,
            hysteresis_percent: 3,
            ignore_when_charging: true,
        });
        assert_eq!(eng.evaluate(batt(15)), TriggerEvent::Recovered);
    }

    #[test]
    fn raising_threshold_can_fire() {
        let mut eng = engine();
        assert_eq!(eng.evaluate(batt(25)), TriggerEvent::None);
        eng.set_config(TriggerConfig {
            threshold_percent: 30,
            hysteresis_percent: 3,
            ignore_when_charging: true,
        });
        assert_eq!(eng.evaluate(batt(25)), TriggerEvent::CrossedBelow);
    }
}
