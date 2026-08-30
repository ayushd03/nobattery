## Summary

<!-- What changed and why. Name the platform if this is OS-specific. -->

## Test plan

- [ ] `cargo fmt --all -- --check`
- [ ] `cargo clippy --all-targets -- -D warnings`
- [ ] `cargo test`
- [ ] Trigger / hysteresis change: Android unit tests and iOS `TriggerEngineTests` as well
- [ ] Manual: Test alert on the platform I touched
