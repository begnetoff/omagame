# Implemented balance: 0.3.0

Ten local ticks are one active second. Observation, pause and menus produce nothing. Initial cargo remains 40 Alloy, 20 Conductors, 10 Circuits and 20 Carbon (capacity 160). A basic Extractor–Conveyor–Furnace–Storage line with Generator costs 27 Alloy. Manual extraction/crafting funds recovery and early expansion with finite inputs.

| Structure | Construction | Rule / capacity |
| --- | --- | --- |
| Extractor | 5 Alloy | Raw item / 10 ticks, 2 power; 24 input/24 output |
| Conveyor | 1 Alloy | Item / 5 ticks; 2 shared slots |
| Furnace | 8 Alloy | Recipe progress multiplied by local smelting; 24 per stage |
| Generator | 8 Alloy | Carbon → 2,000 energy, up to 20/tick; only actual draw burns reserves |
| Storage | 5 Alloy | Item / 5 ticks; 100 shared slots |
| Assembler | 10 Alloy + 4 Conductors | Recipe dependent; 24 per stage |
| Portal | 15 Alloy + 5 Circuits | 3 demand while linked/feed present; 16 per stage; send / 10 local ticks (5 in Fracture) |
| Solar | 12 Alloy + 4 Conductors | 2–6 local power per tick; Electronics |
| Splitter | 2 Alloy + 1 Conductor | Item / 5 ticks, 4 shared slots; balance/filter/priority |
| Tunnel entry / exit | Each 3 Alloy + 1 Conductor | Aligned exit within 6 tiles, item / 5 ticks, 8 shared slots each; Logistics |
| Power Pole | 1 Alloy + 1 Conductor | Manhattan link 6, coverage 3; Power Engineering |
| Power Switch | 2 Alloy + 2 Conductors | Enabled pole bridge, same distances |
| Battery | 12 Alloy + 4 Conductors + 2 Circuits | 1,000 energy, charge OR discharge ≤10/tick; Solar-only charging default |
| Test Source / Sink | Lab only, free | One external selected item / ≥10 ticks; consume one item / ≥5 ticks |

Buffer limits are configurable 1–100, bounded by physical capacity. Manufacturing must admit a full recipe batch; ingredient quotas reserve proportional room. Dispatch intervals are 5–100 local ticks in steps of five; Source minimum is ten. Loading/collection moves at most ten items per command. Disabled structures do not work, send or accept new items. Compatible replacement preserves buffers only when they fit.

## Recipes

| Stable ID | Machine | Inputs → output | Duration / power | Gate |
| --- | --- | --- | --- | --- |
| `alloy` | Furnace | 2 Ferrite → 1 Alloy | 20 / 4 | Start |
| `conductors` | Assembler | 1 Alloy + 1 Silicate → 2 Conductors | 20 / 5 | Start |
| `circuits` | Assembler | 2 Conductors + 1 Silicate → 1 Circuit | 30 / 6 | Electronics |
| `carbothermal` | Furnace | 2 Ferrite + 1 Carbon → 2 Alloy | 16 / 8 | Electronics |
| `crystal_circuits` | Assembler | 1 Crystal + 1 Conductor → 2 Circuits | 40 / 8 | Electronics |
| `cryocircuits` | Assembler | 1 Crystal + 2 Conductors → 3 Circuits | 40 / 5 | Precision, Cryosphere |
| `resonant_circuits` | Assembler | 2 Crystal + 1 Silicate → 2 Circuits | 30 / 10 | Fracture Research, Fracture |

At 1x smelting, ordinary Alloy costs 80 manufacturing energy/item. Carbothermal costs 64/item, plus Carbon and higher instantaneous demand; it can satisfy the 700-energy/10-Alloy trial. Foundry's 1–3x progress rounds cycle duration upward. Cryosphere advances Furnace progress on alternate local ticks (half ordinary speed while still paying active demand). Assemblers do not receive the smelting multiplier.

## Worlds and discovery

Origin: smelting 1x, Solar 3–5, richness 100%, transit 10. Foundry conditions remain: Furnace belt (2x/3 Solar/120%/10 ticks), Red giant (3x/2/75%/20), Crystal shelf (1x/5/150%/8), Quiet orbit (2x/6/85%/15).

Cryosphere: Solar 2, richness 150%, transit 12, half-speed Furnaces, one additional Crystal patch. Fracture: Solar 3, richness 200%, transit 5, five-tick sending cadence, extra Crystal and impassable rifts outside the starter area. All four maps guarantee Ferrite, Silicate, Carbon, Crystal and an accessible starter Ferrite deposit.

Electronics requires five industrial Alloy and consumes 2 cargo Alloy + 4 Conductors. Interconnection requires four industrial Circuits. Logistics requires Electronics + ten industrial Conductors. Power requires Electronics + four industrial Circuits. Precision requires Interconnection + twelve industrial Circuits. Fracture requires Interconnection + forty actual deliveries. Branch discovery does not consume stock; preloaded starting goods do not satisfy production requirements.

## Goals and recovery

First Signal remains five industrial Alloy in each starting world and twenty actual deliveries. Initial surveys retain three seeded supply requests (30–50 Alloy/Conductors; 8–16 Circuits; 32–56 Conductors). Supply quantities grow by twelve per survey, capped at 500. Later surveys replace two requests with measured goals. Worlds have finite ore; survey count does not create resources.

Five optional engineering trials use sustained Conductors (≥24/min over three 100-tick windows), ten Alloy within 700 manufacturing energy, three reliable windows with production and no power/output/transport failure, twelve Conductors within a 36-tile all-structure bounding footprint, and Alloy imports from two distinct worlds in each of three windows. Targets use active local ticks, keep serialized checkpoints, reset failed attempts and award one mark without material rewards. There are no deadlines.

Dismantling refunds structure costs and both item buffers atomically if cargo fits. Consumed fuel and dismantled battery energy are not refunded as items. Undo refuses once any member has simulated or received stock/fuel/energy. Portal targets with reserved arrivals cannot be removed. Handcraft recovery costs remain 2 Ferrite + 1 Carbon → Alloy and Alloy + Silicate → 2 Conductors.

Balance/replayability remain hypotheses until human testing. Automated scenarios prove a viable route through all four branches, Foundry imports, Cryosphere Circuits and renewable independent power; they do not establish optimality, enjoyment or session length.
