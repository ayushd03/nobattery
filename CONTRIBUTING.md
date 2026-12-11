# Contributing

Thanks for looking at NoBattery. Small, focused changes are easiest to review.

## Setup

You need a stable Rust toolchain (`rustup`), version 1.87 or newer. CI checks that version.

```bash
git clone https://github.com/ayushd03/nobattery.git
cd nobattery
cargo test
cargo build --release -p nobattery
```

On Linux, install the GTK 3 headers first (the tray icon also needs an AppIndicator library at runtime):

```bash
# Debian / Ubuntu
sudo apt-get install libgtk-3-dev libayatana-appindicator3-1
```

Run the desktop app from the repo with `--fake-battery` so you can exercise alerts without draining a pack:

```bash
cargo run -p nobattery -- --fake-battery 12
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

CI runs the desktop checks on macOS, Linux, and Windows on every change, plus an MSRV check. The Android and iOS workflows run only when their app, `testdata/`, or `assets/alarms/` change.

## Releasing

1. Update `CHANGELOG.md` and the version in `Cargo.toml`, `apps/android/app/build.gradle.kts`, and the iOS project.
2. Tag and push: `git tag v0.1.0 && git push origin v0.1.0`.
3. The Release workflow builds the desktop binaries (a universal macOS binary, Linux x86_64, Windows x86_64), adds `SHA256SUMS`, and opens a **draft** release. Check it, then publish.

The APK is attached only when these repository secrets exist, because Android will not install an unsigned APK:

| Secret | Value |
| --- | --- |
| `ANDROID_KEYSTORE_BASE64` | `base64 < release.jks` |
| `ANDROID_KEYSTORE_PASSWORD` | Keystore password |
| `ANDROID_KEY_ALIAS` | Key alias |
| `ANDROID_KEY_PASSWORD` | Key password |

Create the keystore once with `keytool -genkeypair -v -keystore release.jks -keyalg RSA -keysize 4096 -validity 10000 -alias nobattery` and keep it safe: every future update must be signed with the same key.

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
