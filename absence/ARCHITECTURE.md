# Architecture

ABSENCE remains one native Rust package. The library owns deterministic simulation and persistence; the Macroquad binary owns input, presentation and fixed-timestep scheduling. No dependencies were added for 0.3.0.

| Module | Responsibility |
| --- | --- |
| `sim` | Typed resources/buildings, validated commands, integer ticks, ordered transfers, identity-based Portal reservations |
| `worldgen` | Four seeded maps, saved environmental profiles, guaranteed deposits and Fracture rifts |
| `blueprint` | Configuration-only capture, strict JSON schema, transforms, bounded library and tutorial modules |
| `construction` | Atomic draft/commit batches, safe refunds, compatible replacement, configuration and grouped undo |
| `logistics` | Finite Underground Conveyor pairing, filters, mirrored and priority Splitter destinations |
| `power` | Cached pole components/coverage, deterministic priority dispatch, finite fuel and battery accounting |
| `statistics` | Cumulative resource/energy ledgers, bounded history and local/global-clock reports |
| `technology` / `campaign` | Independent discovery branches, consignment and measured engineering verification |
| `lab` | Isolated free construction and bounded experiments; campaign saves refuse Lab state |
| `content` / `save` | Validated declarative recipes; versioned checksum, migration, atomic write and backup recovery |
| `ui/*` | Library/catalog/configuration, universe, metrics, commissions, laboratory, guide and preferences panels |
| `cli/engineering` | Reproducible campaign strategies, temporary native demonstration and local-grid stress workload |

## Tick and observation boundary

Pause returns before any tick. Global time advances once; only unlocked, unobserved worlds are active. Ready shipments enter active destinations with reserved capacity. An active world then records its initial history baseline, increments local time, refreshes dirty layout metrics, stages bounded buffers, resolves snapshot transfers, determines feasible demands and dispatches power. Paid extraction and recipe work follows. Portals send every ten local ticks (five in Fracture). Actual commissions are verified, then every hundred active local ticks a history sample is recorded.

Buildings use `BTreeMap` tile order. All economic quantities and time are integers. Rendering, floating point and wall clock never determine simulation outcomes. Commands may edit the observed world; `tick` may not. Passive overview/statistics never switch observation. Modal panels hold the global scheduler, discard accumulated time and identify held/frozen states.

## Atomic construction and conservation

Batch placement validates a cloned draft through the same Build/Configure commands as individual placement. The game commits the draft only after every entry succeeds. This costs a bounded copy per editing action (256 entries maximum), never per simulation tick. Demolition and selected-output rotation use the same all-or-none approach. Undo records at most 128 groups and refuses once a placed building has simulated or received stock/fuel/energy. Replacement supports Conveyor/Splitter/Storage and preserves stock if the destination buffer can hold it.

Blueprints contain relative positions, kind, direction, stable recipe ID, filter, routing, priority, enable state, input limit, dispatch interval and reflection. They contain no items, fuel, energy, production progress, statistics or live Portal target. Reflections transform both geometry and Splitter secondary direction. The library holds at most 128 entries; imports are limited to 256 KiB, 256 unique in-bounds entries and known typed enum values. Actual placement also validates technology, world compatibility, terrain, costs and ingredient capacity.

Recipe changes refund incompatible/excess inputs before committing; insufficient cargo room rejects the whole change. Manufacturing input admission reserves recipe-proportional batch quotas. Stored mixed output chooses a resource its destination can accept. Physical shared buffers include both stages for Storage, Conveyors, Splitters and tunnel endpoints.

## Power and runtime caches

Every existing world retains its starter bus. Power Engineering exposes an explicit per-world conversion to spatial grids, which can also be reverted. Enabled Poles and Switches connect within Manhattan distance six; sources/consumers attach to the nearest enabled pole within three (distance, then tile breaks ties). Switch disable splits components. Consumers receive High, Normal, Low priority, with tile order for ties.

Topology rebuilds only after relevant construction/removal, switch/pole enable changes or grid-mode changes. Runtime component membership, coverage, edges, reusable work lists and footprint caches are excluded from saves. Loading reconstructs them on the next active tick. Rendering reports the last active tick instead of mutating a frozen world's cache.

Solar supplies work first, then finite Generator reserves, then Batteries. Surplus Solar charges at most 10 energy per Battery per tick, capacity 1,000. Optional fuel charging draws actual Generator energy. A discharging Battery cannot charge in the same tick. Sources, charging and consumer work have distinct accounting; discharge is not newly generated energy. Blueprint capture and undo cannot duplicate stored energy.

## Statistics and commissions

Resource production, recipe/fuel/consignment consumption and Portal imports/exports are counted at the event that changes stock. Shipments record their source when known; pre-v3 transit has unknown source and is never retroactively attributed. Manufacturing cycle energy is retained until completion, then credited to its outputs, preventing a partial-cycle reset from evading efficiency budgets.

Each open world retains at most 361 ten-second samples (one hour). World rates use active local ticks; universe rates use global ticks. Totals remain cumulative after old samples expire. Migrated historical production is not presented as recent flow when no history exists. Stock is a current snapshot; universe stock includes cargo, while transit remains separate.

Automatic trials record serialized checkpoints and verify real future production, energy, footprint, uninterrupted windows or distinct import senders. Observation never advances them. Supply requests consume submitted stock once. Completed goals emit one event, grant no materials and have no real-time deadline.

## Saves and laboratory isolation

Envelope version 3 reads versions 1–3. Migration preserves the first two maps, factories, stable recipe indices, inventory, local time and in-flight stock. Missing recipes append by stable ID; the two new worlds append locked; legacy undo triples convert to bounded groups. New fields have conservative defaults. Unknown future versions, malformed indices and invalid bounds are rejected before simulation. Successful save keeps the previous valid bytes as `.bak`.

The App holds the campaign separately while Lab runs. Only the Blueprint library returns. Test Sources/Sinks are Lab-only and excluded from capture, footprint and construction cost. Lab cannot be saved as a campaign. Bounded experiments release observation, run at most 100 ticks per UI frame, allow interruption, then observe the resulting snapshot. A/B results are explicit copies of measured runs, not automatic predictions.

Preferences are app-local JSON under `$XDG_CONFIG_HOME/absence/settings.json`. They contain whole-interface zoom, notifications, catalog favorites, language and visual theme; they do not alter campaign economics. No system/compositor configuration, background service, external AI API or WebView is used.

## Physical framebuffer and UI coordinates

Wayland negotiates a per-surface fractional scale; logical toplevel dimensions and rounded EGL buffer pixels are separate. The vendored Miniquad 0.4.11 patch binds fractional-scale/viewporter and emits DPI-only resizes, with entered-output integer fallback. Production draws directly into the native framebuffer. Renderer exports allocate their targets at that current framebuffer size, never at the 1440×900 design canvas size.

`presentation::Viewport` maps the aspect-preserving design canvas to physical pixels, including independent 75–200% UI zoom and bounded panning. Mouse input converts from Macroquad logical coordinates through DPI and the exact inverse viewport. Text measurement/drawing share a camera-aware raster size and compensation, giving one atlas texel per physical pixel. Axis-aligned strokes and rectangle edges snap to framebuffer pixels. Circle/ellipse tessellation follows physical radius. No sharpening shader, compositor override or fixed-resolution upscaling is used.

At enlarged zoom, native edge scrollbars keep all controls reachable; this is canvas scrolling, not automatic panel reflow. Ctrl+0 restores fit. The old `text_scale` preference migrates through a serde alias into `ui_scale`; simulation saves do not change. See `docs/HIDPI.md` for exact mode/DPI/input checks and resource measurements.

## Localized presentation and tutorial isolation

`localization` is presentation-only. English content/messages remain stable in simulation and saves. A bundled catalog resolves exact entries and whole-message templates after Rust formatting, preserving named/positional parameter values. UI wrapping and button measurement happen after localization. Cache entries are bounded at 2,048. Catalog tests check uniqueness, parameter retention, every dynamic template and all core machine/recipe/tutorial content. Editable text fields draw raw data. Cyrillic is subset into Absence Mono under the retained OFL license.

`ui/theme` supplies a palette and procedural terrain, ore and machine art. Signal Foundry uses twelve-cell sprite masks and contiguous horizontal material runs; rectangles are snapped to the existing physical viewport. Other themes use the native vector renderer. No sprite framebuffer, full-screen filter, extra graphics dependency or simulation effect is introduced.

`tutorial::Tutorial` swaps the campaign into a held value and starts an ordinary `Game::new(7421)`. It validates lesson evidence from actual factories, fuel, production, collection and research. App retains the prior design/camera/tool state separately. Practice blocks campaign saves, Lab entry and autosave; leaving discards its game and restores the held campaign. Restart also clears private lesson evidence. The normal quit path restores the campaign before any ordinary save. No practice stock, time, technology or Blueprint library returns. Tests replay the complete lesson path with validated commands and compare serialized held/restored campaigns. Native diagnostics additionally expose bounded visible button geometry and state digests only when `--display-check` is requested, allowing actual pointer/keyboard verification without a second UI implementation.
