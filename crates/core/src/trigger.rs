use serde::{Deserialize, Serialize};

use crate::snapshot::BatterySnapshot;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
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

impl TriggerEvent {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::None => "None",
            Self::CrossedBelow => "CrossedBelow",
            Self::Recovered => "Recovered",
        }
    }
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

    pub fn config(&self) -> TriggerConfig {
        self.config
    }

    pub fn last(&self) -> Option<BatterySnapshot> {
        self.last
    }

    pub fn is_latched(&self) -> bool {
        self.latched
    }

    pub fn set_latched(&mut self, latched: bool) {
        self.latched = latched;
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
    use crate::snapshot::BatterySnapshot;
    use serde::Deserialize;
    use std::fs;
    use std::path::PathBuf;

    #[derive(Deserialize)]
    struct Fixture {
        cases: Vec<Case>,
    }

    #[derive(Deserialize)]
    struct Case {
        name: String,
        config: TriggerConfig,
        steps: Vec<Step>,
    }

    #[derive(Deserialize)]
    #[serde(untagged)]
    enum Step {
        Eval {
            eval: BatterySnapshot,
            expect: String,
        },
        SetConfig {
            set_config: TriggerConfig,
        },
    }

    #[test]
    fn golden_trigger_cases() {
        let path =
            PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../testdata/trigger-cases.json");
        let raw = fs::read_to_string(&path).unwrap_or_else(|err| {
            panic!("could not read {}: {err}", path.display());
        });
        let fixture: Fixture = serde_json::from_str(&raw).expect("trigger-cases.json");
        assert!(!fixture.cases.is_empty());

        for case in fixture.cases {
            let mut engine = TriggerEngine::new(case.config);
            for (i, step) in case.steps.iter().enumerate() {
                match step {
                    Step::SetConfig { set_config } => engine.set_config(*set_config),
                    Step::Eval { eval, expect } => {
                        let event = engine.evaluate(*eval);
                        assert_eq!(event.as_str(), expect.as_str(), "{} step {i}", case.name);
                    }
                }
            }
        }
    }
}
