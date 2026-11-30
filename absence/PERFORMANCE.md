# Measured performance and validation

Measured on 2026-11-30 in this workspace with a release build, Rust 1.100.1 and a 13th Gen Intel Core i5-1335U (12 logical CPUs), native Hyprland 0.56.2 / Wayland. These are local observations, not cross-hardware guarantees.

| Measurement | Result |
| --- | --- |
| Stripped release executable | 4,162,448 bytes (3.97 MiB) |
| Headless benchmark | 4,096 Conveyor structures across two 64×64 worlds |
| Benchmark duration | 2,000 global ticks in 0.100 seconds |
| Mean benchmark tick | 0.050 ms |
| Benchmark item conservation | Passed |
| Native fullscreen idle CPU | 5.4% of one core over a 5-second sample after 3 seconds settling |
| Native fullscreen RSS / high-water mark | 148,744 KiB (145.3 MiB) |
| Native display | 1920×1200 physical, 1280×800 logical window, fractional compositor scaling |

The desired <20 MiB executable target is met here. The desired <100 MiB RAM target is **not met** by this native graphics baseline. Further renderer/driver memory profiling is required. No measured claim of sustained 60 FPS across typical laptops is made. Idle rendering sleeps 75 ms per frame after two seconds without input; active rendering follows display pacing. Simulation still uses its separate 10 TPS accumulator.

## Repeatable verification

```bash
./scripts/cargo fmt --check
./scripts/cargo clippy --all-targets -- -D warnings
./scripts/cargo test
./scripts/cargo build --release
./target/release/absence --verify-scenario
./target/release/absence --benchmark
./target/release/absence --headless 1000
./target/release/absence --render-check "$PWD/artifacts/ui"
```

All 20 simulation/save/content tests pass. Seed-loop property checks cover conveyor item conservation and deterministic execution over multiple seeds. Critical checks cover observed-world immutability, no switch-generated resources, real input/output consumption, backpressure, power starvation, partly depleted fuel, bounded cargo transfers, portal reservations, frozen receiving worlds, transit persistence, valid backup preservation, pause and safe undo/demolition.

The end-to-end engineering scenario starts with ordinary cargo and only uses validated player commands for construction, mining, crafting, loading, research and linking. Origin uses a horizontal line; Foundry uses a rotated vertical line. Its result after persistence verification:

- Origin Alloy: 93.
- Foundry Alloy: 79.
- Circuits fabricated: 5.
- Portal deliveries: 82.
- First-epoch engineering goal: passed.
- Save/load continuation: byte-identical serialized state after another 200 ticks.

The actual native renderer exported ten screens: title, factory, Generator inspector, research, guide, cargo, menu, telemetry, Portal inspector and Assembler inspector. Each was visually inspected. A separately captured native Wayland fullscreen window confirmed correct orientation and readable layout. The initial camera orientation issue found during this check was corrected before delivery. Render checks use project artifacts and do not save to player slots. The empty autosave from an earlier native-window probe was moved into project artifacts.

## Remaining validation

Human playtime, two independently designed factory layouts, long sessions, older integrated graphics and other Linux compositors remain unmeasured. The large-factory benchmark stresses conveyor transport, not every future production/ecology system. Profile before introducing chunks, parallelism, active-entity scheduling or cached rendering.
