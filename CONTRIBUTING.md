# Contributing

Thanks for looking at NoBattery. Small, focused changes are easiest to review.

## Setup

You need a recent stable Rust toolchain (`rustup`).

```bash
git clone https://github.com/ayushd03/nobattery.git
cd nobattery
cargo test
cargo build --release
```

On Linux, install GTK 3 and D-Bus headers first:

```bash
# Debian / Ubuntu
sudo apt-get install libgtk-3-dev libdbus-1-dev pkg-config
```

Run the app from the repo with `--fake-battery` so you can exercise alerts without draining a pack:

```bash
cargo run --release -- --fake-battery 12
```

## Checks

Please run these before opening a pull request:

```bash
cargo fmt --all
cargo clippy --all-targets -- -D warnings
cargo test
```

CI runs the same commands on macOS, Linux, and Windows.

## Scope

- Keep the happy path **event-driven**. Polling is only a fallback when native battery notifications fail.
- Alerts stay **edge-triggered** (latch + hysteresis). Do not re-fire while charge sits below the threshold.
- Prefer native OS APIs over extra runtimes (no Electron, Tauri, or WebView).

## Pull requests

1. Fork and branch from `main`.
2. Keep the diff focused; mention the platform you tested on.
3. Add or update tests when you change trigger or tone behavior.
