# Measured performance and validation

Measured on 2026-11-30 on an Intel Core i5-1335U (12 logical CPUs), Rust 1.100.1, Hyprland 0.56.2 / Wayland, 1920×1200 physical / 1280×800 logical fullscreen. These are local samples, not hardware guarantees.

## Native memory and executable size

| Measurement | First playable 0.1 | Updated 0.2 |
| --- | --- | --- |
| Fullscreen small-universe RSS | 148,520–148,744 KiB | 92,676 KiB |
| RSS in MiB | 145.0–145.3 | 90.5 |
| Sampled peak RSS | 148,744 KiB | 92,676 KiB |
| Idle CPU, percent of one core | 5.4% | 5.6% |
| Stripped executable | 4,162,448 bytes | 1,712,800 bytes |
| Bundled font | 2,571,596 bytes | 77,748 bytes |

RSS fell approximately **38%**, and executable size fell approximately **59%**. The largest demonstrated memory improvement came from removing thousands of unused font glyphs. Private anonymous memory in an isolated font-only comparison fell from 78,444 to 25,044 KiB. The derivative font is named Absence Mono and preserves original copyright/OFL notices.

This small-universe sample now meets the desired <100 MiB RSS and <20 MiB executable goals. It does not guarantee those limits for all drivers, long sessions or large factories. The CPU samples do **not** demonstrate a reduction in idle CPU. Sustained 60 FPS across typical laptops is still unverified.

Both versions were sampled after startup; the current profiling script settles for 3 seconds and measures idle CPU over 5 more seconds. Its process uses a temporary XDG save directory. Idle rendering sleeps 75 ms per frame after two seconds without input; simulation retains its separate 10 TPS accumulator.

## Deterministic simulation workload

4,096 Conveyor structures, two worlds, 2,000 global ticks, identical item-conservation assertion:

| Release | Three elapsed samples | Median | Mean tick from median |
| --- | --- | --- | --- |
| Baseline simulation | 0.107 / 0.094 / 0.098 seconds | 0.098 s | 0.049 ms |
| Updated simulation | 0.104 / 0.108 / 0.108 seconds | 0.108 s | 0.054 ms |

The ranges overlap. This short workload does **not** establish a simulation speedup; the median is slightly higher after adding routing/profile and input-admission checks. A tick remains well below the 100 ms budget for 10 TPS on this machine. Item conservation passed in every run.

The update reuses movement/demand/portal work lists, removes the per-tick active-world allocation, retains arrival storage, counts power sources during the status pass and skips fuel scans when Solar covers demand. These reduce allocation churn but do not warrant an unmeasured speed claim. Tile iteration now culls the map range before drawing.

## Verification

```bash
./scripts/cargo fmt --check
./scripts/cargo clippy --all-targets --locked -- -D warnings
./scripts/cargo test --locked
./scripts/cargo build --release --locked
./target/release/absence --verify-scenario
./target/release/absence --benchmark
./target/release/absence --headless 1000
./target/release/absence --render-check "$PWD/artifacts/ui-v2"
python scripts/profile-native.py
```

**36 tests pass**: the original 20 rule/save tests plus 16 replayability/migration checks. These cover observation freeze, switching without resource generation, backpressure, finite power, conservation, bounded transfers, portal reservations/transit, safe undo/demolition, backup recovery, deterministic execution, fair and filtered Splitters, proportional ingredient admission, mixed-buffer throughput under oversupply, Solar fuel substitution, alternate recipes, real consignment consumption, partial batches, survey progression and version 1 migration.

A 200-seed check verifies deterministic maps, all required starting resources, separated patches, varied geography, all four conditions and varied commissions. A deterministic exhaustive placement fallback protects required resource availability beyond random attempts.

The first-epoch scenario uses validated player commands from ordinary starting cargo. Origin has a horizontal chain and Foundry a vertical one. The current seed 7421 result after a save/load roundtrip and another 200 ticks:

- Origin Alloy: 93.
- Foundry Alloy: 78.
- Circuits fabricated: 5.
- Portal deliveries: 82.
- First Signal: passed.
- Saved and uninterrupted continuations: byte-identical serialized state.

The native renderer exported 14 screens, including new commissions, Solar and Splitter inspectors. Representative screens were visually checked for layout and text. Its Solar/Splitter fixture builds with recovered production stock and player commands, rather than injecting free structures. Rendering and native profiling are isolated from player save slots. GitHub CI runs format, lint, tests, release compilation and the engineering scenario.

## Remaining work

Human enjoyment, session duration, independently designed layouts, commission pacing, sustained frame rate, long-session memory and other graphics drivers remain unverified. The benchmark stresses Conveyors, not every future system. Profile real late-game factories before adding parallelism or more architectural complexity.
