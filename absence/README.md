# ABSENCE: The Unobserved

A native, offline factory sandbox for Linux. Observation stops a world's time. Build in stillness; look away to let the machines work.

**0.3.0 — Engineering Freedom** adds reusable Blueprints, mass construction, underground logistics, four gradually discovered worlds, production analytics, independent power grids and an isolated Engineering Lab. English is the default interface language; Russian is available in Settings. Three visual themes include native pixel machinery, an ivory notebook and the original dark vectors. A separate eight-step tutorial teaches the first factory without changing a campaign. Thermal simulation and local temporal regulators are deferred.

![Four-world passive telemetry](docs/images/universe.png)

## Play

```bash
./play.sh
```

The launcher rebuilds a missing/outdated release. It uses project-local Rust when present, otherwise system Cargo. Without Rust, `./scripts/bootstrap-rust` downloads a project-local toolchain. Building requires network access on a fresh checkout; playing does not. No global installation, compositor changes or background service is needed.

Choose **Learn to Play** on the title screen for guided practice, create a seeded universe or continue one of three slots. **Settings** is available on the title screen and in the Escape menu; language, theme and UI scale persist on this computer. **F1** opens the skippable Field Guide. **F11** toggles fullscreen; `./play.sh --windowed` starts a resizable window. Wayland fractional HiDPI renders directly at physical resolution; see [HiDPI verification](docs/HIDPI.md). Menus hold the universe; quitting stops it without offline production. Settings offer 75–200% interface zoom, independently of the native framebuffer, plus discovery/commission notifications. Ctrl +/- changes zoom and Ctrl+0 restores fit. At enlarged zoom, edge scrollbars or middle-drag pan the full interface. Favorites persist in the building catalog.

## Establish the First Signal

1. Build an Extractor on Ferrite, pointing to a Conveyor, Furnace and Storage. The white dot marks output direction; inputs accept from adjacent tiles.
2. Build a Generator and load Carbon in its inspector. Each Carbon stores 2,000 energy; a Generator supplies up to 20 power on the starter bus.
3. Observe the other world or release observation with **U**. The world you leave runs at 10 TPS. Its aggregate telemetry stays visible.
4. Produce five Alloy in Furnaces, then research Electronics with 2 Alloy + 4 Conductors from cargo.
5. Configure an Assembler for Circuits. Load Conductors and Silicate; produce four Circuits to discover Interconnection.
6. Build/link Portals in both worlds. Feed the sender and put Storage after the receiver. Delivery waits while the destination is observed.
7. Produce five Alloy in each starting world and make twenty actual deliveries. First Signal opens optional engineering verification and surveys; play continues afterward.

Mistakes are recoverable: hand-extract finite raw materials and handcraft Alloy/Conductors in Cargo. Dismantling returns structure materials and both item buffers when cargo fits. Converted fuel and Battery energy are not material refunds.

## Build systems of your own

**Blueprints.** Shift-drag a region and press Ctrl+C. Open **B** to name, describe, categorize, search, duplicate, delete, import or export modules. Choose Place, then rotate with R or reflect with H/V. A click builds the entire affordable, valid module atomically. Blueprints contain configuration only; stock, energy, production progress and Portal destinations cannot be copied. Five tutorial modules are included. Imports are bounded, typed JSON. Select a region and use Delete for atomic demolition; R rotates its outputs. Q copies one structure's settings; Alt-click replaces compatible Conveyor/Splitter/Storage. Ctrl+Z undoes a new empty group before simulation/loading.

**Logistics.** Research Logistics after Electronics and ten industrial Conductors. Align Tunnel entry/exit within six tiles to cross surface routes. Endpoints have eight shared slots each. Configure balanced/filtered/priority Splitters, buffer limits and dispatch intervals; **L** shows actual routes and fill. Existing configurable buffers provide loading/unloading control without extra redundant building types.

**Power.** Power Engineering needs Electronics and four industrial Circuits. Poles link within six Manhattan tiles and cover structures within three. **N** enables local grids per observed world; the starter bus remains available. Switches split/merge components. Batteries store up to 1,000 real energy, charge/discharge at most ten per tick, and use spare Solar by default. Configure consumer priorities and optional fuel charging; **K** shows coverage and links. The panel reports the last active tick.

**Analysis and goals.** **P** shows industrial production, consumption, imports, exports, stock, rates and up to one hour of sampled history. World rates use active local time; universe rates use global time. Current stock includes observer cargo at universe scope; transit is separate. Handcrafting and construction are outside industrial flow ledgers. Select a machine for deficits, occupancy, power, progress and utilization; **J** jumps to a constraint. **C** offers stock-consuming supply requests plus sustained output, manufacturing-energy, reliability, compactness and multi-source logistics trials. Goals have no real-time deadlines or material rewards. **F4** retains the last fifty discovery/verification events.

**Lab.** **F6** holds the campaign and opens an isolated experiment. All branches, free construction and test Sources/Sinks are available. Run 10/100/1,000 ticks, or until blocked with a 10,000-tick ceiling; stop at any time. Compare measured A/B output, consumption, energy, cost and footprint. Only Blueprint library changes return to the campaign. Test stock, time, research and energy never return; Lab cannot be saved as a campaign.

## Visual themes, languages and practice

**Signal Foundry** draws original twelve-cell industrial sprites, mineral clusters and world-tinted terrain directly into the native framebuffer. **Paper Universe** uses ivory paper, ink contours and survey hatching. **Classic Signal** retains the dark vector style. Theme previews are live; changing theme never changes recipes, world generation or simulation. Text stays physically rasterized in every theme.

English and Russian cover the interface, descriptions, guide, tutorial, research and ordinary game messages. Cyrillic is bundled in the small OFL font. Catalog search accepts the displayed building names as well as English names. Editable names and save identifiers retain their original data.

Practice runs in a separate ordinary-rule universe: extraction, a Conveyor/Furnace/Storage chain, fuel, observation freeze, collection and Electronics. Each lesson checks the real result before enabling Next. Restart discards practice; leaving restores the prior campaign, camera and tools. Practice has no campaign autosave or material/Blueprint transfer. See [experience validation](docs/EXPERIENCE.md).

```bash
./play.sh --tutorial --language ru
./play.sh --theme paper --language en
```

## Four worlds, independent branches

| World | Conditions and purpose | Discovery |
| --- | --- | --- |
| Origin | Ordinary smelting, 3–5 Solar, guaranteed starter Ferrite | Start |
| Foundry | One of four seeded smelting/starlight/richness/transit tradeoffs | Start |
| Cryosphere | Half-speed Furnaces, 2 Solar, 150% richness, extra Crystal; specialized efficient Circuits | Interconnection + 12 industrial Circuits |
| Fracture | Impassable rifts, 3 Solar, 200% richness, extra Crystal, faster Portals; high-power alternative Circuits | Interconnection + 40 actual deliveries |

Precision and Fracture research can be pursued independently. Compare profiles in the sidebar/Research before specializing. Ore is finite. Normal smelting, Carbon-assisted smelting and three Circuit alternatives provide different material/power/location tradeoffs. Exact values are in [BALANCE.md](BALANCE.md).

## Controls

| Input | Action |
| --- | --- |
| 1–9 / F2 | Original hotbar / full catalog with search, categories and favorites |
| Left click / drag | Select, place or extend construction in atomic line segments |
| Shift-drag / Ctrl+C | Select rectangle / capture configuration |
| B / Ctrl+V | Library / preview most recent library module |
| R / H / V | Rotate tool/selected outputs/preview; reflect preview horizontally/vertically |
| Q / Alt-click | Copy type/settings / replace compatible logistics |
| Delete / X / Ctrl+Z | Dismantle selection or toggle demolition / demolition toggle / safe grouped undo |
| U / Tab / Ctrl+1–4 | Passive overview / cycle open worlds and overview / observe a world |
| WASD or arrows / wheel | Pan / map zoom |
| P / N / L / K / J | Statistics / power panel / flow layer / wiring layer / jump to constraint |
| T / E / C / F1 / F4 / F6 | Research / Cargo / commissions / guide / events / Lab |
| F / G / Space | Hand-extract / tile grid / global pause |
| F5 / F9 / F11 / Escape | Save / load / fullscreen / close, cancel or menu |

Continuous and Step modes share the same deterministic rules. The top bar offers 1x/4x/16x and exactly 100 global ticks per step. Observation and pause still apply; modal menus collect no catch-up ticks.

## Save compatibility

Slots are under `$XDG_DATA_HOME/absence/saves`, default `~/.local/share/absence/saves`. Autosave runs once per minute of active campaign play. Files use a checksum, atomic replacement and a previous-valid-file `.bak`; damaged main files fall back to backup.

Format 3 reads versions 1, 2 and 3. Migration preserves existing maps, factories, stock, recipe indices, transit, research and local time. It appends locked worlds/new recipes and initializes new metadata conservatively. Existing factories keep their world-wide starter bus until explicitly converted. Version 3 saves cannot be read by older binaries; the valid previous bytes remain in `.bak`. Historical production is not invented as recent samples. Choose another slot to retain independent campaigns.

## Verify and profile

```bash
./scripts/cargo fmt --check
./scripts/cargo clippy --all-targets --locked -- -D warnings
./scripts/cargo test --locked
./scripts/cargo build --release --locked
./target/release/absence --verify-scenario
./target/release/absence --verify-engineering
./target/release/absence --benchmark
./target/release/absence --benchmark-engineering
./target/release/absence --render-check "$PWD/artifacts/ui-v3"
python3 scripts/profile-native.py
python3 scripts/profile-native.py target/release/absence --play-engineering
```

Renderer checks export 31 actual game screens without writing player saves/settings. Profiling opens a native window for eight seconds with isolated XDG directories. `--play-engineering` opens the verified temporary four-world demonstration; it does not autosave or write a campaign slot. Create/load a campaign to return to ordinary persistence. `--diagnostics` reports paths/backend, `--headless N` runs without a window.

The renderer uses Macroquad/Miniquad with native Wayland and X11 fallback. Existing OpenGL/EGL/display libraries are required; there is no audio dependency, online service or external AI API. See [PERFORMANCE.md](PERFORMANCE.md), [the engineering report](docs/ENGINEERING_FREEDOM_REPORT.md), [architecture](ARCHITECTURE.md), [design](GAME_DESIGN.md), [roadmap](ROADMAP.md) and [changelog](CHANGELOG.md). Human enjoyment, responsive layout reflow, thermal/temporal systems and long-session hardware behavior remain unverified or deferred as described there.

Code is MIT licensed. [Absence Mono](assets/FONT.md) retains the [SIL Open Font License](assets/OFL.txt).
