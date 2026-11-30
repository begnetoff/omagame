# ABSENCE: The Unobserved

[![Rust checks](https://github.com/begnetoff/omagame/actions/workflows/ci.yml/badge.svg)](https://github.com/begnetoff/omagame/actions/workflows/ci.yml)

A native, offline factory sandbox for Linux. **Observation stops local time.** Build in one frozen world while another runs, then connect their industries through powered Portals.

Version **0.2.0** adds seeded geography and world conditions, renewable power, filtered Splitters, alternate recipes and industrial commissions. All game text and documentation are in English.

![The Commission Board and factory interface](absence/docs/images/commissions.png)

## Build and play

With a recent stable Rust toolchain:

```sh
git clone https://github.com/begnetoff/omagame.git
cd omagame/absence
./play.sh
```

Without Rust, run `./scripts/bootstrap-rust` first to download a project-local toolchain. Nothing is installed globally and no compositor settings are changed. Playing works offline.

**F1** opens the Field Guide. **C** opens commissions and world conditions. **F11** toggles fullscreen.

## What changes between runs

Resource geometry, world richness, smelting speed, starlight power, Portal delay and requests vary with the seed. Different recipes and power sources let you respond in different ways. Completing the initial connection opens further surveys that consume real manufactured stock. No deadlines or background/offline production are used.

Read the [play guide](absence/README.md), [design](absence/GAME_DESIGN.md), [roadmap](absence/ROADMAP.md), [changelog](absence/CHANGELOG.md) and [measured performance](absence/PERFORMANCE.md). This is an early playable game; pacing and long-session balance still need human playtesting.

## Verify

```sh
cd absence
./scripts/cargo fmt --check
./scripts/cargo clippy --all-targets --locked -- -D warnings
./scripts/cargo test --locked
./scripts/cargo build --release --locked
./target/release/absence --verify-scenario
```

Code is [MIT licensed](absence/LICENSE). [Absence Mono](absence/assets/FONT.md) retains the [SIL Open Font License](absence/assets/OFL.txt).
