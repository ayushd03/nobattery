# Changelog

All notable changes to this project are documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

### Added

- Android Kotlin app with a Quick Settings tile and an event-driven monitor service
- iPhone SwiftUI app, widgets, Control Center pause, and Shortcuts automation
- Shared `crates/core` trigger engine, config schema, and alarm-tone renderer
- Golden hysteresis cases in `testdata/trigger-cases.json` run on Rust, Kotlin, and Swift
- Synthesized alarm WAVs (siren, two-tone, klaxon, whoop, pulse, horn, beacon, sweep)
- One-line installer (`install.sh`) for macOS and Linux
- Release builds: universal macOS binary, `SHA256SUMS`, and a signed APK when signing secrets are configured

### Changed

- Desktop app moved from repo-root `src/` to `apps/desktop`
- Invalid desktop `config.toml` no longer gets overwritten with defaults
- Desktop release binary is about 60% smaller (2.2 MB to 0.9 MB on Apple silicon) from LTO and size optimization
- Linux no longer needs `libxdo` or `libdbus` development packages
- Minimum Rust version is 1.87, now checked in CI
- CI runs the Android and iOS jobs only when their code changes

### Fixed

- Desktop app now compiles on Linux (zbus 5 API) and Windows (`windows` 0.61 imports)
- Android build no longer fails on overlapping generated resource folders
- Windows release build no longer opens a console window next to the tray icon
- Linux alarm audio is written to a per-user folder instead of a fixed name in shared `/tmp`
- Android 14+ foreground-service updates now pass a service type
- Android no longer leaves the trigger latched when charging stops the monitor
- App updates no longer clear a paused session on Android
- Pause then resume while still below the threshold fires again on every platform
- Linux alarm stop kills the `paplay` process instead of waiting out the clip
