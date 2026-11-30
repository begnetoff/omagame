# Architecture

One small Rust package keeps the first iteration comprehensible. The library contains simulation, declarative recipe loading and save handling. The binary contains the native UI and headless CLI. This split lets the rules execute without opening a display.

- `src/sim.rs`: integer inventories, layered world data, stable building IDs, command validation, deterministic ticks, discovery and shipment reservations.
- `src/worldgen.rs`: seeded world conditions, separated resource patches and guaranteed starter deposits.
- `src/campaign.rs`: deterministic requests, partial consignment progress and survey progression.
- `src/content.rs`: bundled JSON recipes and structural validation.
- `src/save.rs`: XDG paths, versioned/checksummed envelopes, validation, atomic writes, backup recovery.
- `src/ui.rs`: Macroquad geometry, input, interface state, fixed-timestep scheduling and render checks.
- `src/cli.rs`: headless operation, end-to-end scenario, environment diagnostics and benchmark.

## Deterministic tick order

1. Return immediately if globally paused.
2. Increment global time; identify unobserved worlds.
3. Deliver ready shipments only into active receiving worlds with reserved buffer room.
4. For each active world in index order, increment local time.
5. Stage passive buffers, then resolve directional transfers every 5 local ticks in tile order. Each source moves at most one item per interval.
6. Determine feasible machine work and power demand from input/output capacity.
7. Allocate integer power in tile order; advance paid extraction and manufacturing work.
8. Charge Generator fuel reserves for actual allocated power. Solar power is used first. No uncovered demand means no fuel use.
9. Every 10 active local ticks, reserve and send portal shipments in stable world/tile order.

Maps use separate terrain, deposit and structure layers. Buildings live in ordered maps; no simulation rule depends on HashMap order, rendering, wall clock or floating-point arithmetic. The renderer reads model state and issues commands for edits.

## Portal safety

A shipment contains its target world's index, tile and stable building ID. Sending reserves the target's output capacity, including existing in-flight items. Observed worlds receive no mutation. Demolition refuses a target with reserved shipments, preventing orphaned cargo. Both input/output buffers and all reservations are saved.

## Persistence and content

The save includes recipe definitions, so a save does not silently change economics when the bundled content changes. Recipe references are indices into this saved definition list. The format is version 2. Version 1 migrates without changing existing maps or factory stock; legacy world speeds remain intact. Missing new recipe definitions are appended while keeping old recipe indices. Unknown future versions are rejected clearly.

The JSON loader permits adding valid recipes, but resources and building kinds are typed enums in this iteration. Full content packs and mod dependency management are deferred. No arbitrary scripts or native mod code execute.

## Platform boundary

The application chooses native Wayland with X11 fallback. It never reads ordinary application windows as game entities, alters Hyprland configuration, starts at login or installs a daemon. Workspace integration is a later opt-in adapter. Existing Hyprland 0.56.2 and system graphics libraries were inspected without changes.

## Allocation and rendering costs

World work lists and the universe portal list reuse Vec allocations. Active-world flags use a fixed array; arrivals retain their existing storage. Demands retain tile order without rebuilding a BTreeMap each tick. Runtime buffers are excluded from saves and reconstructed naturally. Power sources are counted during the machine-status pass. The renderer iterates visible tile ranges rather than scanning the entire map.

The bundled English/Latin font subset removes thousands of unused icon glyphs. Font rasterization remains native. Original OFL notices are preserved and the derivative font has its own name.

## Input admission and mixed buffers

Production inputs reserve whole recipe batches across the 24-item input buffer, in ingredient proportions. Manual loading and automatic transport share the same admission rule. Stored output selects a material the next structure can actually accept, so a blocked surplus ingredient does not hide another required ingredient. Previously saved surplus stock is preserved and can be collected normally.
