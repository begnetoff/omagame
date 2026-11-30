# ABSENCE 0.3.0 — Engineering Freedom report

Follow-up: [native Wayland HiDPI and full-interface zoom](HIDPI.md) supersedes this report's text-only scaling limitation and its earlier low-DPI native memory sample. Historical measurements below remain unchanged.

Implementation and local verification: 2026-11-30. Baseline: clean `main` at `abfa6c1`, version 0.2.0. Work branch: `codex/engineering-freedom`. This is a local implementation, not a published release. No main push, release, user-save modification, system configuration change, global installation or external message was performed.

## 1. Implemented mechanics

P0 systems are available through the English native UI: configuration-only Blueprints/library/validated import-export/transforms; atomic mass construction/demolition/grouped undo; improved finite routing; production statistics; four-world gradual discovery; old-save migration; ordinary-start progression.

P1 adds independent power networks, Batteries, Switches, deterministic consumer priorities, six goal types, isolated Engineering Lab and actionable diagnostics. Search, categories, persistent favorites, events, notification preferences, text sizing and guide pages expose these systems. Configurable existing buffers implement loading/unloading roles instead of adding redundant Loader/Unloader buildings.

## 2. Gameplay changes

The player can design a module once and adapt its configuration/geometry to another world, deliberately wire networks, isolate shortages, prioritize consumers and measure a factory before extending it. Portal links are intentionally relinked after Blueprint placement. New worlds create material/power/location tradeoffs; optional trials measure sustained behavior rather than requiring only bulk stock.

Observation remains fundamental: the directly viewed world cannot tick or receive shipments; passive telemetry does not observe it. Menus, quitting and offline time award nothing. There are no deadlines, daily tasks or material reward loops.

These changes provide more engineering choices. Their effect on enjoyment/replayability is a design hypothesis, not a measured player outcome.

## 3. Architecture

New library modules separate Blueprint schema, atomic construction, logistics, power topology/dispatch, statistics, technology and Lab experiments. UI panels are split by system. Simulation remains single-threaded, integer, deterministically ordered and independent of rendering/wall clock. No new package dependency was introduced.

Power topology and footprint cache by relevant edits; working vectors are reused. Histories, command sizes, imports, events, undo and libraries have explicit limits. Runtime caches are skipped in saves. [ARCHITECTURE.md](../ARCHITECTURE.md) documents tick order and boundaries.

## 4. Technologies, buildings and worlds

Logistics unlocks aligned underground endpoints and priority routing after ten industrial Conductors. Power unlocks poles, batteries, switches and priorities after four industrial Circuits. Precision opens Cryosphere after twelve industrial Circuits; Fracture Research opens Fracture after forty deliveries. The latter two are independent, both after Interconnection.

Seven building kinds were added: Tunnel entry, Tunnel exit, Power Pole, Battery, Power Switch and Lab-only Test Source/Sink. Cryosphere provides extra Crystal and specialized efficient Circuits, with weak Solar and slower Furnaces. Fracture adds rich ore, rifts, faster Portal cadence/transit and an energy-intensive Circuit alternative. Two new world-specific recipes append without moving saved recipe indices.

## 5. Balance changes

Starting cargo, recovery crafting, core building costs and First Signal are preserved. Blueprint placement charges normal construction costs. Limits/intervals and routing create tradeoffs without hidden transport capacity. Batteries have finite 1,000 capacity and ten energy/tick charge-or-discharge, using real surplus or explicitly enabled finite fuel charging.

Cryogenic fabrication yields three Circuits from Crystal + two Conductors at five power/40 ticks. Resonant assembly yields two from two Crystal + Silicate at ten power/30 ticks. The 700-energy/ten-Alloy trial can be met by existing carbothermal smelting (64 energy/Alloy at 1x, with Carbon). Exact implemented costs/conditions are in [BALANCE.md](../BALANCE.md). Human pacing/balance remains untested.

## 6. Automated tests

**75 tests pass**, compared with **36** in 0.2.0. Format checking, strict Clippy (`--all-targets --locked -- -D warnings`), locked tests and release compilation pass. Tests cover whole-batch rollback/refunds/undo, configuration without state copying, malicious Blueprint imports, transforms, tunnels/backpressure/reflection, grid isolation/priorities/cache, finite charging/fuel/save resume, four-world freeze, bounded history, real source attribution, measured goals/restarts, Lab isolation and true v2 migration.

The 200-seed original sweep remains, plus 64 seeds across all four maps. The oversized-save test confirms a rejected write preserves the prior slot. Existing v1 migration, reserved transit, buffer admission, conservation and deterministic continuation checks remain green. GitHub's previous main CI was green at audit; new CI strategy checks have been added but are not hosted-run until this branch is pushed.

## 7. Game scenarios

All campaign strategy scenarios start with `Game::new(7421)` and use validated observation, extraction, handcrafting, construction, loading, recipes, research and Portal commands. There is no cargo/technology injection in these strategy paths. The artificial stress benchmark and isolated Lab are separate fixtures.

| Scenario | Measured result | Scope |
| --- | --- | --- |
| Original First Signal | Origin 93 Alloy, Foundry 78 Alloy, 5 Circuits, 82 deliveries | Existing economy and identical save continuation retained |
| A: Industrial Specialist | Foundry 127 cumulative Alloy, 16 imported Ferrite | Origin smelting/extraction disabled for specialization; funded imports, Blueprint placement/undo, output-direction repair and save continuation pass |
| B: Distributed Industry | 9 Cryosphere Circuits, all 9 returned to Origin | All four branches reached from starting cargo; two-way resource/product transport and specialized recipe pass |
| C: Renewable Industry | Battery 400 → 0 with Solar disabled; no Carbon consumed | Separate unpowered consumer stays isolated; real stored energy runs production; save continuation passes |
| D: Temporal Factory | Not implemented or run | Heat/cooling/local time regulators deferred |

A/B/C use a common ordinary-start discovery setup, then distinct infrastructure. Hand extraction/Alloy-Conductor crafting preserve an early recovery path. A deliberately wrong output is repaired without destroying buffered stock. These scenarios prove selected reachable paths and rule behavior, not absence of every possible player-created dead end. Scenario A has no active cooling support because that system is deferred. A human playtest has not been performed.

## 8. Profiling

Same local i5-1335U/Hyprland/Wayland setup as 0.2. Native profile settles three seconds and samples five seconds with temporary XDG directories. Runtime lists/caches avoid per-tick topology rebuilding; UI retains hybrid idle throttling. [PERFORMANCE.md](../PERFORMANCE.md) gives commands, sample sets, methodology and limits.

## 9. RAM

Small-universe native RSS/peak: **93,508 KiB = 91.3 MiB**, versus **92,676 KiB = 90.5 MiB** in 0.2 (approximately +0.9%). Four-world distributed campaign demonstration: **94,536 KiB = 92.3 MiB**. These are short local samples. Maximum-size factories and hours-long sessions are unmeasured.

## 10. Executable size

Stripped optimized native executable: **2,220,864 bytes** (about 2.12 MiB), versus **1,712,800 bytes** (1.63 MiB) in 0.2: approximately **+30%**. Font remains 77,748 bytes; dependencies remain unchanged. The increase is reported as a footprint regression while adding functionality, not a size optimization.

## 11. Simulation and CPU

Original 4,096-Conveyor/2,000-tick workload: first 0.3 median **0.110 s / 0.055 ms per tick**, versus **0.108 s / 0.054 ms** in 0.2. Repeat median **0.109 s / 0.0545 ms**. Conservation passes. Results overlap; no simulation speedup is established.

Mixed four-world artificial Lab: **1,519 structures, 217 grids**, median **0.541 s / 0.2705 ms per tick**, with **zero topology rebuilds** during 2,000 measured ticks after warm-up. This has no equivalent 0.2 baseline. Both headless workloads are below the 100 ms tick budget on this CPU; they do not prove native late-game frame rate.

Small-universe idle CPU: **4.6% of one logical core**, versus 5.6% in 0.2. Four-world overview: **6.0%**. Short samples provide no meaningful improvement claim. An earlier simultaneous-window sample was excluded; native measurements were repeated separately.

## 12. Save compatibility

Format 3 reads versions 1/2/3. Existing maps, stocks, factory identities, research, recipe indices, local clocks, partial commissions and reserved in-flight inventory survive migration. Old factories retain starter buses. New worlds append locked; new recipes append by ID; undo records convert; runtime caches rebuild on an active tick. Unknown old shipment sources remain unknown rather than inventing provenance.

Measured checkpoints, library, energy, local conditions and bounded history survive save/resume. Previous valid bytes stay in `.bak`; Lab saves are refused. Oversized files are rejected before altering the current slot/backup. Older binaries cannot read format 3. Historical rates begin only from recorded history.

## 13. Known limitations

- No human assessment of fun, pacing, maximal replayability, independently designed factories or optimal strategy.
- Full UI geometric scaling and remapping are not provided; current accessibility option scales text 90–110% with wrapped/fitted labels. The entire size/resolution matrix and manual pointer/drag flow need further testing.
- Diagnostics choose the first eligible constraint deterministically; they are not a global optimizer. History has aggregate stock/flow charts, not individual warehouse histories or a factory graph analysis.
- Existing-factory selection R rotates outputs; rigid layout rotation uses captured/transformed Blueprints. Underground transport is instantaneous between finite endpoint buffers at dispatch time, without hidden travel entities.
- Spatial grids are opt-in per world; the legacy starter bus remains usable. Power panels show the last active tick, so edits become measured after looking away.
- Lab A/B compares explicitly kept runs; it does not automatically reset identical initial conditions. Test Source outputs are visibly counted as external production. Only Blueprint designs transfer back.
- English strings are organized in native modules/typed content, not a complete localization-key framework. User-entered metadata is not translated.
- Finite ore and bounded survey counts remain. No large hours-long native memory/frame-rate or other-driver guarantee has been measured.

## 14. Unimplemented tasks

Thermal diffusion, thermal devices/overlay, active cooling, Temporal Regulators, local temporal boundaries/entropy, thermal/temporal commissions and Scenario D are deferred P2 work. Additional atmosphere is limited to discovery events, world motifs and fixed conditions. There are no decorative controls implying these systems exist. Fully event-driven rendering, full accessibility, individual warehouse history, audio, controllers, ecology and desktop integration are later work.

## 15. Recommendations

First run human sessions with at least two independently designed layouts and different seeds. Record where players fail to understand observation, bottlenecks, module placement and world tradeoffs. Tune costs/commissions from that evidence; avoid adding grind to prolong a run. Then profile large mixed saves for hours, test topology edits and native input/layout across hardware, and improve guided Lab comparisons/full accessibility. Prototype a single conserved thermal system in the Lab before connecting it to campaign recipes; local time engineering should follow only after energy/heat boundaries are proven.

## Visual evidence and publication state

Thirty-one actual renderer frames were exported without player saves/settings. Representative panels were inspected and overlaps corrected. Repository screenshots include [universe](images/universe.png), [Blueprints](images/blueprints.png), [statistics](images/statistics.png), [power](images/power.png), [Lab comparison](images/lab.png), [preview](images/blueprint-preview.png) and [commissions](images/commissions.png). The settings screen was also checked at 110% text size. These are game renders, not conceptual artwork.

Logical English commits are local to `codex/engineering-freedom`. No main push or release publication was performed, as required by the task. The updated CI workflow is ready for a future authorized push.
