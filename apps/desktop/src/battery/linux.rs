//! UPower D-Bus property changes on a dedicated thread.

use std::time::Duration;

use futures_lite::StreamExt;
use zbus::fdo::PropertiesProxy;
use zbus::names::InterfaceName;
use zbus::Connection;

use super::{BatterySnapshot, SnapshotFn, Subscription};

const DEVICE_PATH: &str = "/org/freedesktop/UPower/devices/DisplayDevice";
const UPOWER_DEST: &str = "org.freedesktop.UPower";
const DEVICE_IFACE: &str = "org.freedesktop.UPower.Device";

const STATE_CHARGING: u32 = 1;
const STATE_FULL: u32 = 4;
const STATE_PENDING_CHARGE: u32 = 5;
const TYPE_BATTERY: u32 = 2;
const TYPE_UPS: u32 = 3;

pub fn subscribe(on_change: SnapshotFn) -> Result<Subscription, String> {
    if let Some(snap) = read_snapshot() {
        on_change(snap);
    }

    let sink = on_change.clone();
    let handle = std::thread::Builder::new()
        .name("nobattery-upower".into())
        .spawn(move || {
            if let Err(err) = pollster::block_on(watch_upower(sink.clone())) {
                eprintln!("nobattery: UPower watch ended ({err}); polling sysfs every 60s");
                loop {
                    if let Some(snap) = read_sysfs() {
                        sink(snap);
                    }
                    std::thread::sleep(Duration::from_secs(60));
                }
            }
        })
        .map_err(|err| err.to_string())?;

    Ok(Subscription::keep(handle))
}

pub fn read_snapshot() -> Option<BatterySnapshot> {
    pollster::block_on(read_upower()).ok().or_else(read_sysfs)
}

async fn watch_upower(on_change: SnapshotFn) -> zbus::Result<()> {
    let conn = Connection::system().await?;
    let props = PropertiesProxy::builder(&conn)
        .destination(UPOWER_DEST)?
        .path(DEVICE_PATH)?
        .build()
        .await?;

    if let Ok(snap) = snapshot_from_proxy(&props).await {
        on_change(snap);
    }

    let mut changes = props.receive_properties_changed().await?;
    while changes.next().await.is_some() {
        if let Ok(snap) = snapshot_from_proxy(&props).await {
            on_change(snap);
        }
    }
    Ok(())
}

async fn read_upower() -> zbus::Result<BatterySnapshot> {
    let conn = Connection::system().await?;
    let props = PropertiesProxy::builder(&conn)
        .destination(UPOWER_DEST)?
        .path(DEVICE_PATH)?
        .build()
        .await?;
    snapshot_from_proxy(&props).await
}

async fn snapshot_from_proxy(props: &PropertiesProxy<'_>) -> zbus::Result<BatterySnapshot> {
    let iface = InterfaceName::from_static_str_unchecked(DEVICE_IFACE);
    let percentage: f64 = props.get(iface.clone(), "Percentage").await?.try_into()?;
    let state: u32 = props.get(iface.clone(), "State").await?.try_into()?;
    let is_present: bool = props.get(iface.clone(), "IsPresent").await?.try_into()?;
    let kind: u32 = props.get(iface, "Type").await?.try_into()?;

    let present = is_present && (kind == TYPE_BATTERY || kind == TYPE_UPS);
    let is_charging =
        state == STATE_CHARGING || state == STATE_PENDING_CHARGE || state == STATE_FULL;
    let on_battery = present && !is_charging;

    Ok(BatterySnapshot {
        percent: percentage.round().clamp(0.0, 100.0) as u8,
        on_battery,
        is_charging,
        present,
    })
}

fn read_sysfs() -> Option<BatterySnapshot> {
    let base = std::path::Path::new("/sys/class/power_supply");
    let dir = std::fs::read_dir(base).ok()?;
    let mut present = false;
    let mut percent = 0u8;
    let mut is_charging = false;
    let mut on_battery = true;

    for entry in dir.flatten() {
        let name = entry.file_name();
        let name = name.to_string_lossy();
        if !name.starts_with("BAT") {
            if name.starts_with("AC") || name == "ACAD" || name.starts_with("ADP") {
                if let Ok(online) = std::fs::read_to_string(entry.path().join("online")) {
                    if online.trim() == "1" {
                        on_battery = false;
                    }
                }
            }
            continue;
        }
        present = true;
        if let Ok(cap) = std::fs::read_to_string(entry.path().join("capacity")) {
            percent = cap.trim().parse::<u8>().unwrap_or(0).min(100);
        }
        if let Ok(status) = std::fs::read_to_string(entry.path().join("status")) {
            let s = status.trim();
            is_charging = s.eq_ignore_ascii_case("charging") || s.eq_ignore_ascii_case("full");
        }
    }

    Some(BatterySnapshot {
        percent,
        on_battery: present && on_battery && !is_charging,
        is_charging,
        present,
    })
}
