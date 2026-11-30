# Measured performance and validation

Latest: [themes and localization measurements](docs/EXPERIENCE.md#measured-cost) extend the [HiDPI measurements](docs/HIDPI.md#performance) and supersede the original low-DPI native samples below. The historical baseline is retained for comparison.

Measured on 2026-11-30, Intel Core i5-1335U (12 logical CPUs), Rust 1.100.1, Hyprland 0.56.2 / native Wayland, 1920×1200 physical / 1280×800 logical fullscreen. Values are local samples, not hardware guarantees. No dependencies, system settings or global packages were added for 0.3.0.

## Native memory, CPU and executable

| Measurement | 0.1 baseline | 0.2.0 | 0.3.0 |
| --- | --- | --- | --- |
| Small-universe RSS | 148,520–148,744 KiB | 92,676 KiB | 93,508 KiB |
| RSS in MiB | 145.0–145.3 | 90.5 | 91.3 |
| Sampled peak RSS | 148,744 KiB | 92,676 KiB | 93,508 KiB |
| Idle CPU, % of one logical core | 5.4% | 5.6% | 4.6% |
| Stripped release executable | 4,162,448 bytes | 1,712,800 bytes | 2,220,864 bytes |
| Bundled font | 2,571,596 bytes | 77,748 bytes | 77,748 bytes |

The 0.3 small-universe sample is approximately 0.9% larger in RSS than 0.2. Executable growth is approximately 30%; it remains about 2.12 MiB. These are regressions in footprint as functionality expands, not optimization wins. The short idle CPU samples do not establish a meaningful speed change. The project still uses the reduced native font and visible tile culling.

A separate four-world campaign demonstration (the actual distributed-production scenario, not the stress fixture) measured **94,536 KiB / 92.3 MiB RSS and peak**, **6.0% of one core idle CPU**. It includes unlocked maps, factories, completed discovery, transit history and passive overview. It does not represent a maximum-size or hours-long campaign. No sustained 60 FPS or all-driver compatibility claim has been measured.

`profile-native.py` waits three seconds, samples CPU for five seconds, reads `/proc` RSS/HWM, then terminates only its child. Save/settings XDG directories are temporary. Native windows were sampled separately from renderer exports; an earlier overlapping-window CPU sample was discarded as a controlled-comparison result. The idle renderer still sleeps 75 ms after two seconds without input while a separate accumulator maintains 10 TPS. Hybrid idle throttling is retained; fully event-driven rendering is not implemented.

## Original deterministic workload

4,096 Conveyors, two open worlds, 2,000 global ticks, same item-conservation assertion:

| Release | Three elapsed samples | Median | Mean tick from median |
| --- | --- | --- | --- |
| 0.2.0 recorded baseline | 0.104 / 0.108 / 0.108 s | 0.108 s | 0.054 ms |
| 0.3.0 first measured set | 0.110 / 0.109 / 0.111 s | 0.110 s | 0.055 ms |
| 0.3.0 repeat set | 0.113 / 0.109 / 0.109 s | 0.109 s | 0.0545 ms |

Conservation passed in every run. The first set is about 1.9% slower at the median; the repeat is about 0.9% slower. These short measurements have overlapping ranges and do not demonstrate an improvement. The tick remains far below the 100 ms budget on this machine.

Conveyors are excluded from energy-network membership. Runtime movement/demand lists remain reusable; history records stock every 100 local ticks rather than scanning every structure for every graph frame. Footprint is cached by layout revision. Locked/observed worlds do no simulation or history work.

## New-system workload

`--benchmark-engineering` creates an explicitly artificial Lab fixture: **1,519 structures, four active worlds, 217 independent grids**, live Sources/Sinks, Furnaces, Solar, Batteries, statistics and backpressure. Fracture cells intersecting rifts are skipped. After 100 warm-up ticks, it measures 2,000 ticks:

| Samples | Median | Mean tick | Topology rebuilds during measurement |
| --- | --- | --- | --- |
| 0.543 / 0.538 / 0.541 s | 0.541 s | 0.2705 ms | 0 |

This verifies the cache on a mixed workload. It has no equivalent 0.2 local-grid baseline, so comparing it directly to the conveyor benchmark would be misleading. Initial topology edits/rebuilds and native rendering are outside this timing. Rebuild uses a simple deterministic component search; optimize it only if real editing profiles justify the complexity.

## Reproduce

```bash
./scripts/cargo fmt --check
./scripts/cargo clippy --all-targets --locked -- -D warnings
./scripts/cargo test --locked
./scripts/cargo build --release --locked
./target/release/absence --verify-scenario
./target/release/absence --verify-engineering
./target/release/absence --benchmark
./target/release/absence --benchmark-engineering
./target/release/absence --headless 1000
./target/release/absence --render-check "$PWD/artifacts/ui-v3"
python3 scripts/profile-native.py
python3 scripts/profile-native.py target/release/absence --play-engineering
```

**75 automated tests pass**, versus 36 in 0.2: 20 original simulation/save tests, 16 original replayability tests and 39 construction/logistics/power/world/history/Lab/commission/migration checks. A 200-seed baseline property sweep remains; an additional 64-seed sweep checks all four maps, required deposits, clear starter terrain and extra Crystal. No property-testing dependency was added.

The original First Signal scenario remains unchanged: **93 Origin Alloy, 78 Foundry Alloy, five industrial Circuits, 82 deliveries**, with identical saved/uninterrupted continuation. A/B/C engineering strategies pass from starting cargo through ordinary commands. Scenario D is not implemented/run because thermal and local temporal systems are deferred. Details are in [the report](docs/ENGINEERING_FREEDOM_REPORT.md).

The actual renderer exports 31 frames. Representative title, original/new panels, Blueprint preview, four-world overview, statistics, guide, power grids, Lab and A/B comparison were visually inspected. Text sizing at 110% was checked on the settings screen; a complete resolution/text-size matrix and manual pointer/drag playtest remain undone. Published screenshots are real exports in [docs/images](docs/images).

GitHub's previous 0.2 `main` CI was green at the audit. The workflow now includes the new engineering strategies, and its equivalent checks pass locally. This branch has not been pushed, so a hosted 0.3 CI run has not occurred.

## Limits of the evidence

Human enjoyment, optimal strategy, session duration, independently designed factories, hours-long memory/save behavior, maximum-size grids and other GPU/display drivers remain unverified. Per-warehouse history and a complete factory optimizer are not implemented. Resource/energy history is bounded to 361 samples per world; library 128, Blueprint 256 structures, events 50 and undo 128 groups. A 16 MiB save size guard refuses an oversized write before altering an existing save/backup.

## Native HiDPI follow-up

The corrected Wayland client submits 1920×1200 buffers for a 1280×800 logical fullscreen surface at 150%. Previously the application rendered low-DPI buffers which the compositor enlarged. The new app has no additional full-screen intermediate pass during ordinary play.

Latest small-universe native RSS/peak: 93,972 KiB (91.8 MiB), idle CPU 6.2% of one core; four-world demo: 94,628 KiB (92.4 MiB), 6.2%. Executable: 2,297,120 bytes. Compared with the previous 0.3 samples, memory increases about 0.45 MiB, binary size about 3.4%; the higher idle CPU is disclosed while rendering 2.25× as many native pixels. Short samples do not establish sustained frame rate or statistical CPU differences.

Current 4,096-Conveyor samples: 0.112/0.107/0.104 seconds, median 0.107 seconds = 0.0535 ms/tick. Mixed local-grid sample: 0.521 seconds = 0.2605 ms/tick, with zero topology rebuilds. Rules and item-conservation scenarios remain unchanged.

77 tests, strict Clippy, formatting, release build and gameplay scenarios pass. An isolated compositor verified all eight windowed/fullscreen cases at 100/125/150/200% display scaling, exact odd-size rounding, live DPI changes, real mouse hitbox clicks and six independent UI zoom levels with unchanged framebuffer resolution. Thirty-one native-size renderer screens were exported and representative panels inspected. Detailed methodology, native screenshots, scope and reproduction commands are in [HIDPI.md](docs/HIDPI.md).
