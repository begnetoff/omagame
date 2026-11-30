# Contributor instructions

- All game UI, content, errors, tutorials, CLI output, comments and documentation must be in English.
- Preserve the central invariant: simulation never mutates an observed world. Switching worlds creates no ticks or materials.
- Keep simulation in the library, with stable iteration order and integer resource accounting. Rendering and wall clock must not enter simulation rules.
- All player mutations go through validated commands. Check coordinates, technology, material costs and capacity before mutating.
- Preserve in-flight inventory and reservation rules across saves, loads and demolition. Never discard buffered items silently.
- Add meaningful tests for changes to critical economic or time rules; avoid implementation-mirroring UI tests.
- Run `./scripts/cargo fmt --check`, `./scripts/cargo clippy --all-targets -- -D warnings`, `./scripts/cargo test` and `./play.sh --verify-scenario` after simulation changes. `play.sh` rebuilds an absent or outdated binary; rebuild explicitly before profiling.
- Use `--render-check` and inspect exported frames after layout changes. Do not write user saves during render checks.
- Update ROADMAP and measured PERFORMANCE facts. Do not claim unimplemented systems or unmeasured hardware targets.
- Preserve v1-to-v2 save migration and stable saved recipe indices. Re-run replayability checks after world generation, routing or consignment changes.
- Keep this iteration small. Full genetics, controllers, temporal engineering and workspace integration belong to later phases.
- Never modify system/compositor config, install global dependencies, create background services, publish code or delete user data without explicit user authorization.
- No sudo is needed to build or play. Use the local toolchain wrapper in this workspace.
