<div align="center">

# NoBattery

**A low-battery alarm you can't miss.**<br>
When your battery drops below your limit, NoBattery flashes the screen and sounds a looping siren.<br>
macOS · Windows · Linux · Android · iPhone

[![CI](https://github.com/ayushd03/nobattery/actions/workflows/ci.yml/badge.svg)](https://github.com/ayushd03/nobattery/actions/workflows/ci.yml)
[![Android](https://github.com/ayushd03/nobattery/actions/workflows/android.yml/badge.svg)](https://github.com/ayushd03/nobattery/actions/workflows/android.yml)
[![iOS](https://github.com/ayushd03/nobattery/actions/workflows/ios.yml/badge.svg)](https://github.com/ayushd03/nobattery/actions/workflows/ios.yml)
[![Release](https://img.shields.io/github/v/release/ayushd03/nobattery?include_prereleases)](https://github.com/ayushd03/nobattery/releases)
[![License: MIT](https://img.shields.io/badge/license-MIT-blue.svg)](LICENSE)
[![Stars](https://img.shields.io/github/stars/ayushd03/nobattery?style=flat)](https://github.com/ayushd03/nobattery/stargazers)

</div>

The stock low-battery banner is easy to miss with headphones on, Focus turned on, or your eyes on another screen. Then the laptop dies mid-call. NoBattery makes the warning impossible to ignore, and costs nothing while it waits: it sleeps until the OS reports a power change.

## Install

**macOS and Linux**

```sh
curl -fsSL https://raw.githubusercontent.com/ayushd03/nobattery/main/install.sh | sh
```

This puts a single binary (under 2 MB) in `~/.local/bin` and starts it in the menu bar or tray. Turn on **Start at login** from its menu. Running the script again updates in place.

**Windows:** download `nobattery-windows-x86_64.exe` from [Releases](https://github.com/ayushd03/nobattery/releases/latest) and run it. The binary is not code-signed yet, so SmartScreen may ask first: choose **More info → Run anyway**.

**Android:** install `nobattery-android.apk` from [Releases](https://github.com/ayushd03/nobattery/releases/latest), then add the NoBattery tile from the notification shade.

**iPhone:** build it with Xcode; see [Build from source](#build-from-source).

Then pick **Test alert** from the menu to see and hear what you'll get.

## Why NoBattery

| | |
| --- | --- |
| **Loud on purpose** | A full-screen flash and a looping alarm (siren, klaxon, two-tone and five more) instead of a banner that Focus can hide. |
| **Free while it waits** | No polling loop. It listens to the OS's own power events: IOKit, `WM_POWERBROADCAST`, UPower, `ACTION_BATTERY_CHANGED`, `UIDevice`. |
| **Fires once** | Crossing 20% alerts once and latches. A pack that bounces between 19% and 21% does not nag you. |
| **Private** | No network access, no account, no analytics. Settings stay on the device. |
| **Small and native** | One small binary on desktop and a native app on each phone. No Electron, no WebView, no bundled runtime. |

## How it works

```mermaid
flowchart LR
  OS[OS power event] --> Engine[Trigger engine]
  Engine -->|Crossed below the limit| Alert[Flash + looping alarm]
  Engine -->|Recovered or charging| Stop[Stop the alert]
  Engine -->|Still below, already alerted| Quiet[Stay quiet]
```

1. When charge **crosses** your limit, or the app starts already at or below it, NoBattery alerts once and **latches**.
2. Further drops while latched stay quiet.
3. The latch clears when charge climbs back to the limit plus the hysteresis (20% + 3% = 23% by default), when you plug in with **Ignore when charging** on, or when the battery disappears.
4. Pausing stops the alert. Resuming checks again, so a pack that is still low alerts again.

The rules live in `crates/core` and are ported to Kotlin and Swift. All three run the same cases from [`testdata/trigger-cases.json`](testdata/trigger-cases.json), so every platform behaves the same.

## Platforms

| Path | What | Battery source |
| --- | --- | --- |
| `apps/desktop` | Rust menu bar / tray app | macOS IOKit, Windows `GUID_BATTERY_PERCENTAGE_REMAINING`, Linux UPower over D-Bus |
| `apps/android` | Kotlin app and Quick Settings tile | `ACTION_BATTERY_CHANGED`, with no wake lock while monitoring |
| `apps/ios` | SwiftUI app, widgets and Shortcuts | `UIDevice` events in the foreground; a Shortcuts automation in the background |
| `crates/core` | Shared trigger engine, config schema and alarm-tone synthesizer | — |

**Desktop menu:** live status, alert limit (5–30%), sound on/off and alarm picker, flash on/off, alert duration, pause, test, dismiss, start at login, open config.

**iPhone limits:** iOS does not let an app watch the battery while it is suspended, and NoBattery does not use tricks such as silent audio to stay awake. In the background it relies on a Shortcuts Personal Automation: *When battery level falls below N%, run **Start NoBattery Alert***, with **Ask Before Running** turned off. The app walks you through this on first launch.

## Configure

The desktop app writes its config on first launch:

| OS | Path |
| --- | --- |
| macOS | `~/Library/Application Support/NoBattery/config.toml` |
| Windows | `%APPDATA%\NoBattery\config.toml` |
| Linux | `$XDG_CONFIG_HOME/nobattery/config.toml` |

```toml
threshold_percent = 20      # alert at or below this
hysteresis_percent = 3      # re-arm once charge is back above threshold + this
ignore_when_charging = true
flash = true
flash_duration_secs = 30    # 0 = until dismissed
flash_hz = 2
sound = true
sound_name = "siren"        # siren, two-tone, klaxon, whoop, pulse, horn, beacon, sweep
sound_repeat_secs = 1
```

If the file has invalid TOML, NoBattery starts with defaults and leaves your file alone. Android and iPhone expose the same settings in their settings screens; `flash_hz` and `sound_repeat_secs` are desktop-only.

## Build from source

### Desktop

You need [Rust](https://rustup.rs/) 1.87 or newer.

```sh
git clone https://github.com/ayushd03/nobattery.git
cd nobattery
cargo build --release -p nobattery
./target/release/nobattery
```

On Windows the binary is `target\release\nobattery.exe`.

Linux needs the GTK 3 headers to build, and an AppIndicator library to show the tray icon:

```sh
# Debian / Ubuntu
sudo apt-get install libgtk-3-dev libayatana-appindicator3-1
# Fedora
sudo dnf install gtk3-devel libayatana-appindicator-gtk3
# Arch
sudo pacman -S gtk3 libayatana-appindicator
```

GNOME also needs the AppIndicator extension to show tray icons.

To try the alert without draining your battery:

```sh
cargo run -p nobattery -- --fake-battery 12
```

### Android

You need JDK 17 and the Android SDK (API 35). Open `apps/android` in Android Studio, or run:

```sh
cd apps/android
./gradlew assembleDebug
```

Some manufacturers stop background services aggressively. **Allow background alerts** in the app's settings opens the system battery-optimization screen so you can exempt NoBattery.

### iPhone

Open `apps/ios/NoBattery.xcodeproj` in Xcode 16 or newer, choose your team, and run it on your phone.

Widgets and the Control Center pause share settings through the App Group `group.com.nobattery.app`. A paid Apple Developer team can provision it; with a free personal team the widgets fall back to their own defaults. If `com.nobattery.app` is taken on your account, change the bundle IDs.

## FAQ

**Does it drain the battery?**
No more than a sleeping event listener. The desktop app polls every 60 seconds only if native power events are unavailable. Android holds no wake lock while monitoring. On iPhone, Shortcuts does the watching.

**Does it get through Focus / Do Not Disturb?**
On desktop, yes: the alert is a full-screen window, not a notification. Android uses a full-screen intent on an alarm channel, which some manufacturers still restrict. iPhone alerts while the app is open or when the Shortcuts automation opens it.

**Is this a battery health tool like coconutBattery or AccuBattery?**
No. Those show health and statistics. NoBattery does one thing: it alarms at the limit you choose.

**Does it phone home?**
No. The Android app does not even request the `INTERNET` permission, and there are no analytics SDKs anywhere.

**Can I use my own alarm sound?**
Not yet. Eight synthesized alarms ship in [`assets/alarms`](assets/alarms); the synthesizer is in [`crates/core/src/tone.rs`](crates/core/src/tone.rs).

## Contributing

Bug reports, platform fixes and new alarm sounds are welcome. See [CONTRIBUTING.md](CONTRIBUTING.md) for setup and checks, and [SECURITY.md](SECURITY.md) to report a vulnerability privately.

If NoBattery saved your laptop from dying mid-meeting, a ⭐ helps other people find it.

## License

[MIT](LICENSE) © 2026 Ayush Dangwal
