## Summary
Briefly describe the changes and motivation.

## Affected Modules
- [ ] `kotojp-core`
- [ ] `kotojp-ui`
- [ ] `apppc-rs`
- [ ] `appandroid-kt`
- [ ] `shared-design` / `scripts` / `docs`

## Verification Checklist
- [ ] `cargo fmt --check` passes
- [ ] `cargo clippy --all-targets -- -D warnings` passes
- [ ] `cargo test` passes
- [ ] Android `./gradlew testDebugUnitTest` passes (if Android touched)
- [ ] No keystores, credentials, personal databases, or copyrighted assets committed
