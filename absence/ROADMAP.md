# Roadmap

## Phase 0 — Complete for this iteration

- [x] Inspect empty workspace, installed Linux libraries and Hyprland version.
- [x] Project-local Rust toolchain; no global or compositor configuration changes.
- [x] Native Rust renderer and independently runnable simulation library.
- [x] Format, strict Clippy and automated rule tests.
- [x] Architecture, design, balance, performance and contributor documentation.

## Phase 1 — Playable first-epoch iteration

- [x] Two deterministic 64×64 worlds with different smelting behavior.
- [x] Observation freeze, passive telemetry, Continuous/Step modes, pause and speed.
- [x] Finite mining, construction, demolition, bounded inventory and safe construction undo.
- [x] Fuel-based power, Conveyors, Storage, Furnaces and Assemblers.
- [x] Recipe selection and machine diagnostics.
- [x] Filtered linked portals, finite transit, backpressure and frozen-destination handling.
- [x] Engineering discovery and a complete two-factory goal.
- [x] English menus, Field Guide, contextual help, seed selection and three save slots.
- [x] Atomic/checksummed saves, valid backup preservation and load fallback.
- [x] Headless end-to-end scenario and deterministic save/load continuation.
- [ ] Human playtest with two distinct layouts; tune the intended 20–40 minute session.
- [ ] Full control remapping and accessibility settings.
- [ ] Broader hardware and long-session reliability testing.

This is a stable first playable iteration, not the complete multi-epoch game described in the original brief.

## Version 0.2 — Delivered

- [x] Seed-dependent resource geography and four world-condition combinations.
- [x] Solar arrays with world-dependent output and no idle fuel burn.
- [x] Buffered Splitters, fair routing, filters and backpressure.
- [x] Carbon-based smelting and Crystal-based Circuit alternatives.
- [x] Seeded commissions, partial stock consumption and successive surveys.
- [x] Version 1 save migration preserving factories and existing map state.
- [x] Smaller font asset, lower native memory, reusable simulation buffers and tile culling.
- [x] Public repository, CI, source-aware launcher and documented profiling.
- [ ] Human feedback on recipe tradeoffs and commission pacing.

## Phase 2 — Industrial expansion

Independent power networks and priorities; underground belts; multiple factory layouts; blueprint capture and placement without stock copying; charts, event history, replay; heat diffusion, radiators; active-entity/chunk optimization after profiling.

## Phase 3 — Artificial life

Bounded organisms, recycling, ecology and compact inherited traits. No external AI service.

## Phase 4 — Automation

Signals, sensors, logic and sandboxed controllers with instruction/memory limits and no operating-system access.

## Phase 5 — Temporal engineering

Local time devices, finite observation shields, anomalies and entropy.

## Phase 6 — World creation

Additional world types, spatial engineering and long-term goals.

## Phase 7 — Polish and integration

Campaign narrative, sound, accessibility, full content-pack support, packaging and opt-in Omarchy/Hyprland workspaces. Inspect the installed IPC/version before implementing; request explicit permission before modifying user configuration. Never inject code into the compositor.
