# ABSENCE: The Unobserved

A native, offline factory sandbox for Linux. **Observation stops local time.** Build in one frozen world while another runs; connect their industries through powered portals.

All game text and documentation are in English.

The Rust project lives in [`absence/`](absence/). Read its [play guide](absence/README.md), [design](absence/GAME_DESIGN.md), [roadmap](absence/ROADMAP.md) and [measured performance](absence/PERFORMANCE.md).

## Build and play

With a recent stable Rust toolchain:

```sh
cd absence
cargo build --release --locked
./target/release/absence
```

Or run `absence/scripts/bootstrap-rust` to install a project-local toolchain, then `absence/play.sh`. Nothing is installed globally and no compositor settings are changed.

## Verify

```sh
cd absence
cargo fmt --check
cargo clippy --all-targets --locked -- -D warnings
cargo test --locked
cargo run --release --locked -- --verify-scenario
```

The code is [MIT licensed](absence/LICENSE). The bundled font uses the [SIL Open Font License](absence/assets/OFL.txt).
