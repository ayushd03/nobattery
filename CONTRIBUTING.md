# Contributing

Thanks for looking at NoBattery. Small, focused changes are easiest to review.

## Setup

You need a recent stable Rust toolchain (`rustup`). MSRV is **1.82**.

```bash
git clone https://github.com/ayushd03/nobattery.git
cd nobattery
cargo test
cargo build --release -p nobattery
```

On Linux, install GTK 3 and D-Bus headers first:

```bash
# Debian / Ubuntu
sudo apt-get install libgtk-3-dev libdbus-1-dev pkg-config
```

Run the desktop app from the repo with `--fake-battery` so you can exercise alerts without draining a pack:

```bash
cargo run -p nobattery --release -- --fake-battery 12
```

Android (JDK 17 + Android SDK):

```bash
cd apps/android
./gradlew assembleDebug testDebugUnitTest
```

iOS (Xcode 16+):

```bash
xcodebuild -project apps/ios/NoBattery.xcodeproj -scheme NoBattery \
  -destination 'generic/platform=iOS Simulator' \
  CODE_SIGNING_ALLOWED=NO build
```

Change `PRODUCT_BUNDLE_IDENTIFIER` (`com.nobattery.app` / `.widgets`) if those IDs are already on your Apple account. Widget and Control Center settings share App Group `group.com.nobattery.app` — a paid team can provision it. A free personal team cannot; empty that capability or expect widgets to use their own defaults.

## Checks

Please run these before opening a pull request that touches Rust:

```bash
cargo fmt --all
cargo clippy --all-targets -- -D warnings
cargo test
```

If you change trigger or hysteresis behavior, run the Android unit test and iOS `TriggerEngineTests` as well. They load the same `testdata/trigger-cases.json`. After changing tones, regenerate WAVs:

```bash
cargo run -p nobattery-core --bin render-tones
```

CI runs desktop checks on macOS, Linux, and Windows, plus Android `assembleDebug` / unit tests and an iOS Simulator build+test.

## Scope

- Keep the happy path **event-driven**. Polling is only a fallback when native battery notifications fail (desktop).
- Do **not** poll battery percent on Android or iOS. No `WorkManager` periodic jobs, no Background App Refresh, no silent audio session to stay alive, no monitoring wake lock.
- Alerts stay **edge-triggered** (latch + hysteresis). Do not re-fire while charge sits below the threshold.
- Prefer native OS APIs over extra runtimes (no Electron, Tauri, WebView, Flutter, or React Native).
- Put shared policy in `crates/core` or `testdata/`; keep OS chrome (tray, tile, widget) platform-native.

## Pull requests

1. Fork and branch from `main`.
2. Keep the diff focused; mention the platform you tested on.
3. Add or update tests when you change trigger or tone behavior.
4. Follow the [code of conduct](CODE_OF_CONDUCT.md).
