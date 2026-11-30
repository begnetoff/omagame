# Contributor instructions

- All game UI, content, errors, tutorials, CLI output, comments and documentation must be in English.
- Preserve the central invariant: simulation never mutates an observed world. Switching worlds creates no ticks or materials.
- Keep simulation in the library, with stable iteration order and integer resource accounting. Rendering and wall clock must not enter simulation rules.
- All player mutations go through validated commands. Check coordinates, technology, material costs and capacity before mutating.
- Preserve in-flight inventory and reservation rules across saves, loads and demolition. Never discard buffered items silently.
- Add meaningful tests for changes to critical economic or time rules; avoid implementation-mirroring UI tests.
- Run `./scripts/cargo fmt --check`, `./scripts/cargo clippy --all-targets -- -D warnings`, `./scripts/cargo test` and `./play.sh --verify-scenario` after simulation changes. Also run `./target/release/absence --verify-engineering` with the current release binary. `play.sh` rebuilds an absent or outdated binary; rebuild explicitly before profiling.
- Use `--render-check` and inspect exported frames after layout changes. Do not write user saves during render checks.
- Update ROADMAP and measured PERFORMANCE facts. Do not claim unimplemented systems or unmeasured hardware targets.
- Preserve v1-to-v2 save migration and stable saved recipe indices. Re-run replayability checks after world generation, routing or consignment changes.
- Preserve version 1/2-to-3 migration and stable saved recipe indices; Blueprint recipe references are stable IDs.
- Keep Blueprint capture configuration-only. Batch commands must remain atomic; no stock, fuel, Battery energy, transit or production progress can be copied.
- Lab state never enters a campaign save. Only the Blueprint library may return from a Lab session.
- Power topology and footprint caches rebuild only after relevant edits; keep runtime caches out of serialized saves. All ledgers/history must respect observation freeze.
- Keep history, imports, commands, events, undo and libraries bounded. Efficiency verification charges full completed manufacturing cycles; logistics verification counts actual distinct known senders.
- Full genetics, controllers, thermal/temporal engineering and workspace integration belong to later phases; do not add decorative placeholder mechanics.
- Never modify system/compositor config, install global dependencies, create background services, publish code or delete user data without explicit user authorization.
- No sudo is needed to build or play. Use the local toolchain wrapper in this workspace.
