# NoBattery

[![CI](https://github.com/ayushd03/nobattery/actions/workflows/ci.yml/badge.svg)](https://github.com/ayushd03/nobattery/actions/workflows/ci.yml)
[![License: MIT](https://img.shields.io/badge/license-MIT-blue.svg)](LICENSE)

A lightweight desktop tray utility that **flashes the screen** (a grey translucent overlay) and plays a **looping alarm** when battery charge drops below a limit you set.

It is **event-driven**: it subscribes to native OS power notifications and sleeps until something changes. It does not poll the battery on the happy path.

| OS | Battery source |
| --- | --- |
| macOS | IOKit `IOPSNotificationCreateRunLoopSource` |
| Windows | `GUID_BATTERY_PERCENTAGE_REMAINING` + `WM_POWERBROADCAST` |
| Linux | UPower D-Bus `PropertiesChanged` on `DisplayDevice` |

Alerts are **edge-triggered**. Crossing 20% flashes once and latches; sitting at 18% does not keep re-firing. Plugging in, charging, or climbing back above the threshold plus hysteresis re-arms.

## Requirements

- A recent [stable Rust](https://rustup.rs/) toolchain
- macOS, Windows, or Linux (tray + native power events)

Linux also needs GTK 3 and D-Bus development packages:

```bash
# Debian / Ubuntu
sudo apt-get install libgtk-3-dev libdbus-1-dev pkg-config
```

## Install

```bash
cargo build --release
./target/release/nobattery
```

On Windows the binary is `target\release\nobattery.exe`. A menu bar / system tray icon appears. Use **Test alert** to confirm the overlay.

## Config

Written on first launch:

- macOS: `~/Library/Application Support/NoBattery/config.toml`
- Windows: `%APPDATA%\NoBattery\config.toml`
- Linux: `$XDG_CONFIG_HOME/nobattery/config.toml`

```toml
threshold_percent = 20
hysteresis_percent = 3
ignore_when_charging = true
flash = true
flash_duration_secs = 30
flash_hz = 2
sound = true
sound_name = "siren"
sound_repeat_secs = 1
```

`flash_duration_secs = 0` keeps flashing until you dismiss. Alarms are synthesized (siren, two-tone, klaxon, and others) — pick one from **Alarm sound**. Clicking a sound previews it and keeps the menu open so you can try the next one. `sound_repeat_secs` is how often extra hits are stacked on top (minimum 1s).

## CLI

```bash
nobattery --help
nobattery --fake-battery 12   # pretend the pack is at 12% (debug)
```

`--fake-battery` skips OS power events and injects one snapshot so you can exercise the trigger without draining a real battery.

## Tray

- Live status (percent / charging / no battery)
- Threshold presets: 5, 10, 15, 20, 25, 30
- Sound on/off, alarm sound picker, pause (session-only), test, dismiss
- Start at login
- Open config

## Contributing

See [CONTRIBUTING.md](CONTRIBUTING.md). Bug reports and pull requests are welcome.

## License

[MIT](LICENSE) © 2026 Ayush Dangwal
