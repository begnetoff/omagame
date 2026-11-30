# First-epoch balance

10 ticks = one simulated second. Observation and pause earn nothing. Values below are implemented, not targets.

| Structure | Build cost | Work | Power | Input/output capacity |
| --- | --- | --- | --- | --- |
| Extractor | 5 Alloy | 1 raw item / 10 local ticks | 2 | 24 / 24 |
| Conveyor | 1 Alloy | 1 transfer / 5 local ticks | 0 | 2 / 2 |
| Furnace | 8 Alloy | 2 Ferrite → 1 Alloy / 20 ticks | 4 | 24 / 24 |
| Generator | 8 Alloy | 1 Carbon → 2,000 energy, up to 20 power/tick | source | 24 / 24 |
| Storage | 5 Alloy | 1 transfer / 5 local ticks | 0 | 100 / 100 |
| Assembler | 10 Alloy + 4 Conductors | Recipe dependent | 5–6 | 24 / 24 |
| Portal | 15 Alloy + 5 Circuits | 1 send / 10 local ticks; transit ≥10 global ticks | 3 while feed is available and linked | 16 / 16 |

Storage and Conveyors share their stated capacity across both stages: 100 and 2 items total respectively. Other machines have separate input and output capacities. The inspector displays both stages.

Initial cargo: 40 Alloy, 20 Conductors, 10 Circuits and 20 Carbon. Cargo capacity is 160. A basic Extractor → Conveyor → Furnace → Storage chain plus Generator costs 27 Alloy. The initial cargo cannot buy two complete lines immediately; first production or recovery crafting funds expansion.

Recipes in `content/recipes.json`:

- Furnace: 2 Ferrite → 1 Alloy, 20 ticks, 4 power. Foundry uses its saved world-condition multiplier (1x–3x progress).
- Assembler: 1 Alloy + 1 Silicate → 2 Conductors, 20 ticks, 5 power.
- Assembler after Electronics: 2 Conductors + 1 Silicate → 1 Circuit, 30 ticks, 6 power.

Electronics requires 5 industrial Alloy and consumes 2 cargo Alloy + 4 cargo Conductors. Interconnection requires 4 industrial Circuits and has no additional research cost. Starting Circuits can fund two portals but cannot satisfy the discovery condition.

Recovery: hand-extract up to 3 finite raw items; craft 2 Ferrite + 1 Carbon → 1 Alloy or 1 Alloy + 1 Silicate → 2 Conductors. Each transfer is limited to 10 items. Dismantling returns full construction cost and item buffers atomically; already converted fuel energy is not an item refund. Undo only applies before that world's first subsequent tick and while the building is empty.

Power is allocated in stable tile order, with Solar generation offsetting fuel use first. No demand burns no fuel. A partly depleted Generator without spare Carbon exposes only its actual remaining power, preventing free final-tick energy.

`--verify-scenario` proves that the first objective is reachable using validated player commands from starting cargo. These values still need human playtesting; no 20–40 minute duration claim has been validated.

## Version 0.2 additions

| Addition | Cost / recipe | Throughput / power |
| --- | --- | --- |
| Solar array | 12 Alloy + 4 Conductors | 2–6 power per tick by world; requires Electronics |
| Splitter | 2 Alloy + 1 Conductor | 1 routed item every 5 ticks; 4 shared buffer slots; no power |
| Carbothermal smelting | 2 Ferrite + 1 Carbon → 2 Alloy | 16 ticks, 8 power; requires Electronics |
| Crystal imprinting | 1 Crystal + 1 Conductor → 2 Circuits | 40 ticks, 8 power; requires Electronics |

A Splitter alternates forward/clockwise when unfiltered and falls back if one output is blocked. A filter pins matching material forward and others clockwise, without fallback to an incorrect output.

Three commissions per survey request Alloy, Conductors and Circuits in seeded destination worlds. Initial amounts are 30–50 for the first request, 8–16 Circuits for the second, and 32–56 Conductors for the third. Each subsequent survey adds 12 to each request, capped at 500. Up to 1,001 survey sets are defined; finite ore, rather than an invented reward loop, limits any particular universe. Consignment permanently consumes stock and gives no construction materials. The next survey cannot start early.
