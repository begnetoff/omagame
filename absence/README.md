# ABSENCE: The Unobserved

A native, offline factory sandbox for Linux. Observation stops a world's time. Build in stillness, then look away to let the machines work.

**Version 0.2.0** expands the first playable epoch with different world conditions, filtered Splitters, Solar arrays, alternative recipes and seeded commissions. All game text and documentation are in English.

## Play

```bash
./play.sh
```

The launcher builds a missing or outdated release binary. It uses the project-local Rust toolchain when present, otherwise the installed `cargo`. For a fresh checkout without Rust, run `scripts/bootstrap-rust` to download a project-local toolchain, or install Rust yourself. Building needs network access; playing does not.

Create a universe from a seed or use **New Seed**. Continue one of three save slots. **F1** opens the Field Guide. The game starts fullscreen; **F11** switches to a window. No desktop configuration or background service is installed. Closing the window stops the universe and saves the selected slot; offline time earns nothing.

## Your first connection

1. Place an **Extractor** on Ferrite, then a **Conveyor**, **Furnace** and **Storage** in a line following the output arrows. Inputs accept from any adjacent side. Machines reserve space in recipe proportions so one ingredient cannot crowd out the others.
2. Build a **Generator** and load Carbon using its inspector. The starter grid covers the whole world; one Generator supplies up to 20 power.
3. Observe the other world. The one you leave starts running at 10 TPS. Its aggregate power and production remain visible as passive telemetry.
4. Produce **5 Alloy** in Furnaces. Open Research and discover Electronics using 2 Alloy and 4 Conductors from cargo.
5. Build an **Assembler**, choose **Circuit fabrication**, and load Conductors and Silicate. Produce **4 Circuits**, then discover Interconnection.
6. Build a Portal and a powered Alloy line in each world. Link a sending Portal to the other world. Feed its input; put Storage after the receiver to prevent backpressure.
7. Produce at least **5 Alloy in each world** and make **20 actual Portal deliveries** to establish the First Signal.

Mistakes are recoverable: select a deposit and hand-extract, then open Cargo to handcraft Alloy or Conductors. Dismantling returns construction materials and both buffers when cargo has room. Burned fuel is not refunded.

## Different seeds, different engineering

Origin guarantees a starter Ferrite patch. Other deposits move between seeds, with guaranteed supplies of Ferrite, Silicate, Carbon and Crystal. The second world can have one of four conditions:

| Foundry condition | Furnace progress | Solar power per array | Ore richness | Portal transit |
| --- | --- | --- | --- | --- |
| Furnace belt | 2x | 3 | 120% | 10 ticks |
| Red giant | 3x | 2 | 75% | 20 ticks |
| Crystal shelf | 1x | 5 | 150% | 8 ticks |
| Quiet orbit | 2x | 6 | 85% | 15 ticks |

Origin's Solar output also varies between 3 and 5. Compare actual conditions on the **Commission Board (C)**. Smelting multipliers advance integer recipe progress; cycle durations round up to whole ticks. Portal delay belongs to the sending world; delivery still waits if the destination is observed.

Electronics opens several ways to expand:

- **Solar arrays** replace fuel demand with a larger material and space investment. Starlight is a local environmental energy source; arrays work only when their world ticks.
- **Splitters** alternate between forward and clockwise outputs, with a fallback when one is blocked. Set a filter to send the chosen material forward and all other materials clockwise; filtered outputs obey backpressure.
- **Carbothermal smelting** uses Carbon and higher power to stretch Ferrite supply.
- **Crystal imprinting** trades Crystal for lower Conductor demand in Circuit production.

After the First Signal, three seeded commissions request manufactured goods in particular worlds. Select Storage or a Portal in the requested world, press **C**, then consign its stock. Partial batches count; submitted goods are consumed, preventing repeated claims with the same stock. Complete all three to begin the next survey. Requests grow by 12 items per survey, capped at 500 per commission. There are no deadlines. The worlds' deposits remain finite.

## Controls

| Input | Action |
| --- | --- |
| 1–9 | Extractor, Conveyor, Furnace, Generator, Storage, Assembler, Portal, Solar array, Splitter |
| Left click | Select or build |
| Drag left mouse | Draw Conveyors in the selected direction |
| Right click | Cancel construction or demolition |
| R / Q | Rotate / copy selected building type and direction |
| X or Delete | Toggle demolition |
| Ctrl+Z | Undo newest empty construction before its world's next tick |
| F | Hand-extract from selected tile or tile under pointer |
| WASD or arrows / wheel | Pan / zoom |
| Tab | Cycle both worlds and passive telemetry |
| Space | Pause all simulation |
| T / E / C / F1 | Research / Cargo / Commissions / Field Guide |
| G / F11 | Grid / fullscreen |
| F5 / F9 | Save / load selected slot |
| Escape | Close overlay, cancel tool or open menu; quit from title |

Continuous and Step modes use the same simulation. The top bar offers 1x/4x/16x and exactly 100 ticks per step. Observation and global pause still apply. Modal menus hold global time without collecting catch-up ticks.

## Saves and compatibility

Three slots live in `$XDG_DATA_HOME/absence/saves`, defaulting to `~/.local/share/absence/saves`. Autosave runs once per minute of active play. Each slot uses a versioned checksum, atomic replacement and a backup of the previous valid save. A damaged main save falls back to its backup.

Version 1 saves migrate to version 2: existing maps, stock, factories and transit are preserved; old world speeds remain intact, and the new recipes and commissions become available. Saving writes version 2, which the older 0.1 application cannot read. A valid previous file remains as `.bak`.

Choose another slot to keep separate universes. New Universe saves the current game first; later autosaves use the selected slot.

## Verify and profile

```bash
./scripts/cargo fmt --check
./scripts/cargo clippy --all-targets --locked -- -D warnings
./scripts/cargo test --locked
./scripts/cargo build --release --locked
./play.sh --verify-scenario
./play.sh --benchmark
./play.sh --diagnostics
./play.sh --headless 1000
python scripts/profile-native.py
```

`--render-check DIRECTORY` exports fourteen screens from the actual native renderer without writing player saves. It needs a graphical session. The native profile script also isolates saves and opens the game for eight seconds. See [PERFORMANCE.md](PERFORMANCE.md) for measurements and their limits.

The renderer uses [Macroquad](https://docs.rs/macroquad/0.4.16/macroquad/) with Wayland and X11 fallback. Linux needs existing OpenGL/EGL and display libraries. There is no audio dependency, online service or external AI API.

Further phases remain in [ROADMAP.md](ROADMAP.md), including blueprints, heat, ecology, controllers and optional compositor integration. Human playtime and long-session balance still need playtesting. Code is MIT licensed; [Absence Mono](assets/FONT.md) retains its [SIL Open Font License](assets/OFL.txt).
