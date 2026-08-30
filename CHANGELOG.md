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

### Changed

- Desktop app moved from repo-root `src/` to `apps/desktop`
- Invalid desktop `config.toml` no longer gets overwritten with defaults

### Fixed

- Android 14+ foreground-service updates now pass a service type
- Android no longer leaves the trigger latched when charging stops the monitor
- App updates no longer clear a paused session on Android
- Pause then resume while still below the threshold fires again on every platform
- Linux alarm stop kills the `paplay` process instead of waiting out the clip
