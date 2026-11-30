# Engineering Freedom implementation plan

## Audit baseline

Repository starts clean at `abfa6c1`, version 0.2.0. All 36 tests pass. The game has one Rust library and a native Macroquad binary, integer ticks, stable tile ordering, checked commands, two worlds, saved recipe definitions and version 1/2 envelopes. Existing economy, transit reservations and save backups are retained.

## Stable implementation stages

1. **Construction:** configuration-only blueprints; transforms; atomic batch placement/removal; grouped undo; validated import/export and a usable library.
2. **Logistics:** paired bounded Underground Conveyors, prioritized/filtered routing and a logistics overlay. Existing buffer admission remains the loader mechanism.
3. **Universe:** gradual Cryosphere/Fracture discovery, four-world-safe invariants and linked passive overview.
4. **Statistics:** bounded history, local/global clocks, resource/power/transport totals and actionable machine diagnostics.
5. **Power:** optional conversion from starter/legacy bus to cached pole networks; batteries, switches and deterministic priorities.
6. **Progression and lab:** independent research choices, varied measured commissions, isolated free construction/experiments and blueprint-only transfer.
7. **Integration:** English UI, construction catalog, selection tools, guide/events/settings, version 3 migration, scenario checks, profiling and screenshots.

Thermal and local temporal systems are experimental P2 work. They will not be represented as implemented if their conservation and observation rules cannot be completed safely. No placeholders count as features.

## Verification gates

After each stage: format, strict Clippy, relevant conservation/atomicity/determinism tests and a compiling native application. Final checks include all tests, release build, existing scenario, additional engineering scenarios, 4,096-Conveyor benchmark, isolated native RSS/CPU profile and real renderer screenshots. Human enjoyment and long-session pacing require human playtesting and will be reported as unverified.

## Publication

Work stays in `codex/engineering-freedom` with logical English commits. No push to main or release publication is part of this implementation step.

Construction checkpoint: configuration-only capture/transforms/import/export, five tutorial modules, library metadata/search/categories, selection/preview, atomic multi-placement/removal, grouped undo and compatible replacement are implemented. Native shortcuts: Shift-drag select, Ctrl+C capture, B library, Ctrl+V preview, R rotate, H/V reflect, Delete selected demolition, F2 catalog, Alt-click replace. 43 tests pass at this checkpoint; further interface integration and screenshots follow the later systems.

Systems checkpoint: 60 tests pass, including finite tunnels, reflected/priority routing, independent grid allocation, switch split/merge, bounded battery charge/discharge, four-world freeze, bounded statistics, laboratory isolation and true version 2 migration with preserved transit/backup bytes. A terrain collision caught by the lab test was corrected so only Fracture rifts block construction; legacy decorative terrain keeps its previous meaning.

Final checkpoint: 75 tests pass. Format, strict locked Clippy/tests, release build, original First Signal, ordinary-start A/B/C strategies, both benchmarks, headless launch and 31 native renderer exports pass. Representative panels were visually inspected. New-system median: 0.2705 ms/tick, 217 grids, zero idle topology rebuilds. Final small native RSS: 93,508 KiB; four-world campaign: 94,536 KiB; executable: 2,220,864 bytes. Performance/report documents disclose footprint increases, timing variance and deferred thermal/temporal systems. All changes stay local; no main push/release publication. Human playtesting, full UI geometric scaling and long-session profiling remain future work.
