# Game design

## The core rule

Direct observation arrests local time. An observed world accepts validated planning and construction commands, but its machines, deposits, inventories and local clock do not change from simulation. Switching attention alone never creates ticks or resources. Passive telemetry reports aggregate values without directly observing the map.

## First epoch

Two seeded 64×64 worlds are available from the beginning. Origin has ordinary smelting. Foundry receives a seeded condition that changes Furnace progress, Solar output, resource richness and portal latency. Its heat is narrative context in this iteration; there is no heat simulation yet.

The player builds extraction, power and material flow, leaves to activate it, discovers Electronics through industrial production, fabricates Circuits and discovers Interconnection. The first engineering goal requires 5 industrial Alloy in each world and 20 actual portal deliveries. It is not a game-over condition; the universe remains a sandbox afterward.

## Economy and logistics

Ferrite, Silicate, Carbon and Crystal have finite deterministic deposits. The first three support the first-epoch economy. Crystal can replace part of the Conductor demand in the alternative Circuit recipe.

Alloy, Conductors and Circuits form the manufacturing chain. The shared observer cargo holds 160 items. Manual loading and collection move at most 10 items per command. Manual extraction and crafting are recovery tools with real material costs. Automated portals use local power, a filter, a specific target identity, limited buffers, shipment reservations and a transit delay.

Every machine has separate input and output buffers. Outputs travel through an adjacent tile in the configured direction. Storage and Conveyors stage input into output; Furnace and Assembler outputs only contain recipe products. Portal arrivals enter the receiving output buffer to avoid automatic send-back loops.

The starter power grid is world-wide. Deterministic tile order gives earlier coordinates power first during shortages. Independent networks and configurable power priorities are deferred.

## Player feedback

The map communicates geometry and direction. The inspector shows current buffers and the reason the machine stopped during its last active tick. Aggregate power, production and transit remain visible for unobserved worlds. English is mandatory for UI, resource and machine names, recipes, tutorials, goals, warnings and diagnostics.

A dark geometric interface, distinct building silhouettes, resource abbreviations and text statuses keep information readable without relying only on color. No heavy textures, 3D, external AI APIs, FOMO or online dependency are used.

## Version 0.2: reasons to build differently

Seeded deposit placement changes transport geometry while retaining a guaranteed starter Ferrite patch. The second world's condition combines smelting progress, Solar output, richness and transit delay. These are independent tradeoffs: a faster Furnace is less useful when ore or logistics cannot keep up.

Solar arrays create a renewable alternative after Electronics. Splitters balance parallel consumers or separate a chosen material through explicit filters. Alternate Furnace and Assembler recipes turn Carbon and Crystal into industrial choices rather than decorative deposits.

The First Signal opens survey commissions. These request real manufactured goods in specified worlds, accept partial consignments from observed Storage or Portal buffers, and permanently consume the submitted stock. No artificial material reward is granted. Completing a survey opens another seeded set of requests, encouraging further capacity, routing and specialization. Deposits remain finite; a new seed offers another geography and condition combination.

The first epoch still needs human playtests. Automated reachability and conservation checks cannot prove that its pacing is enjoyable for a 20–40 minute session.
