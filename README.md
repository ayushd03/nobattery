# NoBattery

[![CI](https://github.com/ayushd03/nobattery/actions/workflows/ci.yml/badge.svg)](https://github.com/ayushd03/nobattery/actions/workflows/ci.yml)
[![License: MIT](https://img.shields.io/badge/license-MIT-blue.svg)](LICENSE)
[![Rust](https://img.shields.io/badge/rust-1.82%2B-orange.svg)](https://www.rust-lang.org/)

**Event-driven low battery alarm** for macOS, Windows, Linux, Android, and iPhone.

When charge drops below the limit you set, NoBattery flashes the screen and plays a looping siren. It does **not** poll the battery on the happy path. It sleeps until the OS reports a power change. Alerts are **edge-triggered**: crossing 20% fires once and latches; sitting at 18% does not keep re-firing.

> Native apps only. No Electron, no Tauri, no background polling loop, no analytics, no network.

## Why another battery alarm?

Stock low-battery banners are easy to miss with headphones on, a dim display, or Focus / Do Not Disturb. Most third-party “battery monitor” apps poll every few seconds, keep a process warm, and still whisper.

NoBattery is the opposite:

- **Loud on purpose** — full-screen flash plus a looping synthesized alarm (siren, klaxon, two-tone, and more)
- **Event-driven** — IOKit / `WM_POWERBROADCAST` / UPower / `ACTION_BATTERY_CHANGED` / `UIDevice` notifications
- **Edge-triggered** — hysteresis so a bouncing 19% ↔ 21% pack does not spam you
- **Local** — settings stay on the device; there is no account and no telemetry

## Platforms

| Path | What | Battery source |
| --- | --- | --- |
| `apps/desktop` | Rust tray / menu-bar app | macOS IOKit, Windows `GUID_BATTERY_PERCENTAGE_REMAINING`, Linux UPower D-Bus |
| `apps/android` | Kotlin app + Quick Settings tile | `ACTION_BATTERY_CHANGED` (no wake lock while monitoring) |
| `apps/ios` | SwiftUI app + widgets + Shortcuts | Foreground `UIDevice` events; background via a Shortcuts Personal Automation |
| `crates/core` | Shared trigger, config schema, alarm-tone renderer | — |
| `testdata/trigger-cases.json` | Golden hysteresis cases every platform must pass | — |

```mermaid
flowchart LR
  OS[OS power event] --> Engine[Trigger engine]
  Engine -->|CrossedBelow| Alert[Flash + looping alarm]
  Engine -->|Recovered or charging| Stop[Stop alert]
  Engine -->|Still below, already latched| Quiet[Stay quiet]
```

## Install

This is **0.1.0** — build from source. GitHub Releases with desktop binaries are the next step.

### Desktop (macOS, Windows, Linux)

You need a recent [stable Rust](https://rustup.rs/) (MSRV **1.82**).

```bash
git clone https://github.com/ayushd03/nobattery.git
cd nobattery
cargo build --release -p nobattery
./target/release/nobattery
```

On Windows the binary is `target\release\nobattery.exe`. A menu bar / system tray icon appears. Use **Test alert** to confirm the overlay.

Linux also needs GTK 3 and D-Bus development packages:

```bash
# Debian / Ubuntu
sudo apt-get install libgtk-3-dev libdbus-1-dev pkg-config
```

Fedora: `gtk3-devel dbus-devel pkgconf-pkg-config`. Arch: `gtk3 dbus pkgconf`.

Run without draining a real pack:

```bash
cargo run -p nobattery --release -- --fake-battery 12
```

### Android

JDK 17 and an Android SDK (compile/target 35). Open `apps/android` in Android Studio, or:

```bash
cd apps/android
./gradlew assembleDebug
```

Install the APK, then **add the NoBattery tile** from the notification shade. Some OEMs kill idle foreground services — **Allow background alerts** in settings opens the system battery-optimization screen so you can exempt the app.

Play Store listing (when published) needs a `specialUse` foreground-service declaration. Sideload and F-Droid builds do not.

### iPhone

Open `apps/ios/NoBattery.xcodeproj` in Xcode 16+, pick your team, run on a device or Simulator.

iOS will not let a third-party app subscribe to battery changes while suspended. NoBattery does **not** run a background daemon and does **not** use a silent audio session to stay alive.

- **Foreground:** `UIDevice` battery notifications (same edge-triggered engine as desktop)
- **Background:** a Shortcuts Personal Automation — *When battery level falls below N%, run **Start NoBattery Alert***. Turn off **Ask Before Running**. First launch walks through that setup.
- **Widgets / Control Center:** share settings through App Group `group.com.nobattery.app`. A paid Apple Developer team can provision that group. A free personal team cannot; widgets then use their own defaults. Change the bundle IDs if `com.nobattery.app` is already taken on your account.

## Config

Desktop writes this on first launch:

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

`flash_duration_secs = 0` keeps flashing until you dismiss. Alarms are synthesized in `crates/core` (siren, two-tone, klaxon, whoop, pulse, horn, beacon, sweep). Clicking a sound in the tray previews it and keeps the menu open. `sound_repeat_secs` is how often extra hits are stacked (minimum 1s). Invalid TOML is left on disk; NoBattery starts with defaults and does not overwrite a broken file.

Android and iPhone expose threshold, hysteresis, ignore-when-charging, sound, alarm, flash, duration, and pause in the settings UI. `flash_hz` and `sound_repeat_secs` keep the shared defaults unless you change them in desktop `config.toml`.

Rebuild alarm WAVs after changing tones:

```bash
cargo run -p nobattery-core --bin render-tones
```

Mobile apps copy those WAVs at build time. Desktop synthesizes them on the fly.

## Desktop tray

- Live status (percent / charging / no battery)
- Threshold presets: 5, 10, 15, 20, 25, 30
- Sound on/off, alarm sound picker, pause (session-only), test, dismiss
- Start at login
- Open config

## How triggering works

Shared policy in `crates/core`, ported to Kotlin and Swift. All three run `testdata/trigger-cases.json`.

1. Charge **crosses** `threshold_percent` (or starts already at or below it) → one `CrossedBelow` alert, then **latch**.
2. Further drops while latched stay quiet.
3. Charge climbs to `threshold + hysteresis` (default 23%), or you plug in with **Ignore when charging**, or the battery disappears → `Recovered`, latch clears.
4. Pause stops the overlay/sound. Resume re-checks the current snapshot so a pack that is still low will alert again.

## FAQ

**Does NoBattery drain the battery?**
No more than a sleeping event listener. Desktop falls back to a 60s poll only if native power notifications fail. Android holds no monitoring wake lock. iPhone cannot watch the pack in the background; Shortcuts is the OS’s own watcher.

**Will it work with Focus / Do Not Disturb?**
The desktop overlay is a full-screen window, not a notification. Android uses a full-screen intent plus an alarm-channel notification; some OEMs still restrict that. iPhone alerts when the app is in the foreground or when the Shortcuts automation launches it.

**Is this a replacement for CoconutBattery / Battery Monitor / AccuBattery?**
Those are health/stats tools. NoBattery is only a **low battery alarm** — flash and sound at a threshold you choose.

**Does it phone home?**
No. No `INTERNET` permission on Android. No analytics SDKs. Config stays in a local TOML file or platform prefs.

**Can I change the alarm sound?**
Yes. Eight synthesized alarms ship in `assets/alarms`. Pick one in the tray, Android settings, or iPhone settings.

## Development

See [CONTRIBUTING.md](CONTRIBUTING.md). Bug reports and pull requests are welcome.

```bash
cargo fmt --all
cargo clippy --all-targets -- -D warnings
cargo test
```

## License

[MIT](LICENSE) © 2026 Ayush Dangwal
