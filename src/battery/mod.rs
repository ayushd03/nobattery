use std::sync::Arc;
use std::thread;
use std::time::Duration;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BatterySnapshot {
    pub percent: u8,
    pub on_battery: bool,
    pub is_charging: bool,
    pub present: bool,
}

impl BatterySnapshot {
    pub fn status_line(&self, threshold: u8, paused: bool) -> String {
        let pause = if paused { "Paused · " } else { "" };
        if !self.present {
            return format!("{pause}No battery");
        }
        if self.is_charging {
            format!("{pause}Charging {}% · threshold {threshold}%", self.percent)
        } else if !self.on_battery {
            format!("{pause}AC {}% · threshold {threshold}%", self.percent)
        } else {
            format!("{pause}Battery {}% · threshold {threshold}%", self.percent)
        }
    }
}

pub type SnapshotFn = Arc<dyn Fn(BatterySnapshot) + Send + Sync>;

pub struct Subscription {
    _keep: Option<Box<dyn std::any::Any + Send>>,
}

impl Subscription {
    pub(crate) fn keep<T: Send + 'static>(value: T) -> Self {
        Self {
            _keep: Some(Box::new(value)),
        }
    }

    fn empty() -> Self {
        Self { _keep: None }
    }
}

pub fn start(on_change: SnapshotFn, fake_percent: Option<u8>) -> Subscription {
    if let Some(percent) = fake_percent {
        on_change(BatterySnapshot {
            percent: percent.min(100),
            on_battery: true,
            is_charging: false,
            present: true,
        });
        return Subscription::empty();
    }

    match platform::subscribe(on_change.clone()) {
        Ok(sub) => sub,
        Err(err) => {
            eprintln!("nobattery: native battery events unavailable ({err}); polling every 60s");
            subscribe_poll(on_change, Duration::from_secs(60))
        }
    }
}

fn subscribe_poll(on_change: SnapshotFn, interval: Duration) -> Subscription {
    let handle = thread::spawn(move || loop {
        if let Some(snap) = platform::read_snapshot() {
            on_change(snap);
        }
        thread::sleep(interval);
    });
    Subscription::keep(handle)
}

#[cfg(target_os = "macos")]
#[path = "macos.rs"]
mod platform;

#[cfg(target_os = "windows")]
#[path = "windows.rs"]
mod platform;

#[cfg(target_os = "linux")]
#[path = "linux.rs"]
mod platform;

#[cfg(not(any(target_os = "macos", target_os = "windows", target_os = "linux")))]
mod platform {
    use super::{BatterySnapshot, SnapshotFn, Subscription};

    pub fn subscribe(_on_change: SnapshotFn) -> Result<Subscription, String> {
        Err("unsupported platform".into())
    }

    pub fn read_snapshot() -> Option<BatterySnapshot> {
        None
    }
}
