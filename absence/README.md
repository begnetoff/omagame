# ABSENCE: The Unobserved

A native, offline factory sandbox for Linux. Observation stops a world's time. Build while a space is frozen, then look away to let its machines work.

**Version 0.1.0 is the first playable iteration**, covering the first epoch. All player-facing content, errors, controls and project documentation are in English.

## Play

```bash
cd absence
./play.sh
```

A release binary is already built in this workspace. `play.sh` opens the seed menu; create a universe or continue one of three local save slots. Open the in-game **Field Guide (F1)** for the complete first-epoch walkthrough.

Nothing is installed globally. No desktop configuration, launcher bindings, services or remote repositories are created. Closing the window stops the universe and saves the selected slot. The game never simulates time spent offline.

## First factory

1. Place an **Extractor** on Ferrite. Its default output faces east.
2. Place a **Conveyor**, **Furnace**, and **Storage** in a line east of it. Machine inputs accept items from any adjacent side; the white output dot shows the sending side.
3. Build a **Generator** anywhere in the same world. Select it and load Carbon from observer cargo. The starter grid covers the whole world.
4. Switch to **Foundry**. Origin now runs; the directly observed Foundry is frozen. Watch Origin's passive telemetry in the left panel.
5. Make at least **5 Alloy** in Furnaces. Open Research and discover Electronics using 2 Alloy and 4 Conductors from cargo.
6. Build an Assembler. Select **Circuit fabrication** before loading Conductors and Silicate. Produce **4 Circuits**, then discover Interconnection.
7. Build a Portal and a powered Alloy line in each world. Link the sending Portal to the receiving one in its inspector. Feed the sender from Storage; place Storage after the receiving Portal to prevent backpressure.
8. Produce at least 5 Alloy in each world and deliver **20 items** through Portals. The sandbox continues after this goal.

Foundry smelts twice as fast as Origin. It needs a correspondingly higher raw-material supply to use that advantage. A Generator provides at most 20 power, so inspect grid load when adding machines.

Mistakes are recoverable: select a deposit to hand-extract, then open Cargo to handcraft Alloy or Conductors. Dismantling returns building materials and both item buffers when cargo has room. Already burned fuel is not refunded.

## Controls

| Input | Action |
| --- | --- |
| 1–7 | Select Extractor, Conveyor, Furnace, Generator, Storage, Assembler, Portal |
| Left click | Select a tile or place the active structure |
| Drag left mouse | Draw Conveyors; rotation determines their direction |
| Right click | Cancel construction or demolition tool |
| R | Rotate active tool or selected structure |
| Q | Copy selected building type and direction |
| X / Delete | Toggle demolition tool |
| Ctrl+Z | Undo the newest empty, unsimulated construction |
| F | Hand-extract from selected tile, or tile under pointer |
| WASD / arrows | Pan |
| Mouse wheel | Zoom |
| Tab | Cycle Origin, Foundry, passive telemetry |
| Space | Global pause |
| T / E / F1 | Research / Cargo / Field Guide |
| G | Toggle map grid |
| F5 / F9 | Save / load selected slot |
| Escape | Close overlay, cancel tool, or open menu |
| F11 | Toggle fullscreen |

Use the top bar to switch Continuous/Step modes, choose 1x/4x/16x speed, or advance exactly 100 ticks in Step mode. The observed world stays frozen in both modes. Global pause also blocks stepping. Opening a modal menu explicitly holds global time without accumulating catch-up ticks.

## Saves

Three slots are stored in `$XDG_DATA_HOME/absence/saves`, defaulting to `~/.local/share/absence/saves`. Autosave runs once per minute of active play. Each slot uses a versioned envelope, checksum, atomic replacement and a `.bak` copy of the previous valid save. A damaged main save falls back to the backup. Invalid main data never replaces a valid backup.

Use a different slot before starting a separate universe. New Universe saves the current game first; later autosaves write the selected slot. No cloud services are used.

## Build and verify

This checkout contains a project-local Rust toolchain in `.tools/`; it does not alter shell startup files. Use the wrapper:

```bash
./scripts/cargo build --release
./scripts/cargo test
./scripts/cargo fmt --check
./scripts/cargo clippy --all-targets -- -D warnings
./play.sh --verify-scenario
./play.sh --benchmark
./play.sh --diagnostics
./play.sh --headless 1000
```

For a fresh checkout, install a Rust toolchain yourself and use ordinary `cargo` commands, or run `scripts/bootstrap-rust` to download Rust into this project only. Building needs network access to crates.io; the resulting binary runs offline. Linux needs the existing OpenGL/EGL and Wayland or X11 libraries. There is no audio dependency.

The renderer uses [Macroquad](https://docs.rs/macroquad/0.4.16/macroquad/) and Miniquad's [Wayland/X11 backends](https://docs.rs/miniquad/0.4.11/miniquad/conf/enum.LinuxBackend.html). The installed system has Hyprland 0.56.2; no compositor integration is required for gameplay. Project-local Rust follows the [Rustup installation options](https://rust-lang.github.io/rustup/installation/index.html).

`--render-check DIRECTORY` exercises the actual native renderer and exports ten UI screens without writing user saves. It requires a graphical session. It is a rendering smoke check, not a substitute for human playtesting.

## Scope

Implemented: deterministic 64×64 maps, two mechanically distinct spaces, observation, two time modes, harvesting, finite deposits, construction, constrained undo, demolition, fuel-based power, conveyors and backpressure, furnaces, assemblers with data-defined recipes, storage, filtered linked portals with bounded transit, discovery, a first-epoch engineering goal, diagnostics, manual recovery, menus, three save slots and backups.

Later phases remain in [ROADMAP.md](ROADMAP.md): ecosystem simulation, heat diffusion, large worlds, independent power networks, blueprints, controllers, remappable controls, sound, replay, full accessibility settings and optional Omarchy/Hyprland workspace integration. The first-epoch goal works; its intended 20–40 minute human playtime has not yet been validated.

Code is MIT licensed. The bundled JetBrains Mono Nerd Font has its own [SIL Open Font License](assets/OFL.txt).
