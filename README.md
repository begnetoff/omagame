# ABSENCE: The Unobserved

[![Rust checks](https://github.com/begnetoff/omagame/actions/workflows/ci.yml/badge.svg)](https://github.com/begnetoff/omagame/actions/workflows/ci.yml)

A native, offline factory sandbox for Linux. **Observation stops local time.** Build in one frozen world while another runs, then connect their industries through powered Portals.

Version **0.3.0 — Engineering Freedom** adds reusable Blueprints, mass construction, underground logistics, four gradually discovered worlds, production analytics, independent power grids, Batteries and an isolated Engineering Lab. All game text and documentation are in English.

![Four-world passive telemetry](absence/docs/images/universe.png)

## Build and play

With a recent stable Rust toolchain:

```sh
git clone https://github.com/begnetoff/omagame.git
cd omagame/absence
./play.sh
```

Without Rust, run `./scripts/bootstrap-rust` first to download a project-local toolchain. Nothing is installed globally and no compositor settings are changed. Playing works offline.

**F1** opens the Field Guide. **F2** opens the construction catalog, **B** Blueprints, **P** statistics and **F6** the Lab. **F11** toggles fullscreen. Native Wayland fractional HiDPI and independent 75–200% UI zoom are supported; see [display verification](absence/docs/HIDPI.md).

## What changes between runs

Resource geometry, world richness, smelting speed, starlight power, Portal delay and requests vary with the seed. Different recipes and power sources let you respond in different ways. Completing the initial connection opens supply surveys and measured engineering trials. Independent research branches and world-specific recipes support different production strategies. No deadlines or background/offline production are used.

Read the [play guide](absence/README.md), [design](absence/GAME_DESIGN.md), [roadmap](absence/ROADMAP.md), [changelog](absence/CHANGELOG.md) and [measured performance](absence/PERFORMANCE.md). See the [0.3 engineering report](absence/docs/ENGINEERING_FREEDOM_REPORT.md) for implemented scope and deferred heat/temporal systems. This is an early playable game; pacing and long-session balance still need human playtesting.

## Verify

```sh
cd absence
./scripts/cargo fmt --check
./scripts/cargo clippy --all-targets --locked -- -D warnings
./scripts/cargo test --locked
./scripts/cargo build --release --locked
./target/release/absence --verify-scenario
./target/release/absence --verify-engineering
```

Code is [MIT licensed](absence/LICENSE). [Absence Mono](absence/assets/FONT.md) retains the [SIL Open Font License](absence/assets/OFL.txt).
