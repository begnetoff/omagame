# Game design

## The core rule

Direct observation arrests local time. An observed world accepts validated planning and construction commands, but its machines, deposits, inventories and local clock do not change from simulation. Switching attention alone never creates ticks or resources. Passive telemetry reports aggregate values without directly observing the map.

## First epoch

Two seeded 64×64 worlds are available from the beginning. Origin has ordinary smelting. Foundry completes Furnace progress twice as quickly, creating a meaningful difference in its resource demand. Its heat is narrative context in this iteration; there is no heat simulation yet.

The player builds extraction, power and material flow, leaves to activate it, discovers Electronics through industrial production, fabricates Circuits and discovers Interconnection. The first engineering goal requires 5 industrial Alloy in each world and 20 actual portal deliveries. It is not a game-over condition; the universe remains a sandbox afterward.

## Economy and logistics

Ferrite, Silicate, Carbon and Crystal have finite deterministic deposits. The first three support the first-epoch economy. Crystal is present for later exploration and has no first-epoch recipe.

Alloy, Conductors and Circuits form the manufacturing chain. The shared observer cargo holds 160 items. Manual loading and collection move at most 10 items per command. Manual extraction and crafting are recovery tools with real material costs. Automated portals use local power, a filter, a specific target identity, limited buffers, shipment reservations and a transit delay.

Every machine has separate input and output buffers. Outputs travel through an adjacent tile in the configured direction. Storage and Conveyors stage input into output; Furnace and Assembler outputs only contain recipe products. Portal arrivals enter the receiving output buffer to avoid automatic send-back loops.

The starter power grid is world-wide. Deterministic tile order gives earlier coordinates power first during shortages. Independent networks and configurable power priorities are deferred.

## Player feedback

The map communicates geometry and direction. The inspector shows current buffers and the reason the machine stopped during its last active tick. Aggregate power, production and transit remain visible for unobserved worlds. English is mandatory for UI, resource and machine names, recipes, tutorials, goals, warnings and diagnostics.

A dark geometric interface, distinct building silhouettes, resource abbreviations and text statuses keep information readable without relying only on color. No heavy textures, 3D, external AI APIs, FOMO or online dependency are used.
