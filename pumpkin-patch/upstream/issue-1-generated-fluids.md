Title: Generated water and lava next to air never start flowing

Edition: Java. Server version: found on 0.2.2+26.3, code unchanged on master (26.4).

Bug description & expected behavior:

Water and lava placed by the noise step of world generation next to air (walls of large noise caves, cliffs) stay still and hang in the air until a neighbouring block changes. In vanilla they start flowing as soon as the chunk is promoted to a full chunk.

In vanilla, the noise step marks these positions: `NoiseChunk` sets a fluid update for a column index when `Aquifer.shouldScheduleFluidUpdate()` is true, `ChunkTerrainBuilder` calls `chunk.markPosForPostProcessing` for it, and `LevelChunk.postProcessGeneration` ticks the fluid state of every marked position once the chunk is full. Pumpkin's carvers already schedule a fluid tick when the aquifer asks for it (`place_carved_block` in `carver/mod.rs`), but the noise step never reads `should_schedule_fluid_update`, so fluids placed there are never ticked.

Steps to reproduce:
1. Generate a new world and find a large noise cave with water or lava on its walls.
2. Water and lava hang still with air below them.
3. Place and break a block next to one: it starts flowing at once.

What we did on our server, for reference: on chunk load, schedule a fluid tick for every fluid block that has air beside or below it, inside the chunk. It fixes the visible problem but is a scan, not the vanilla post-processing list, and it ignores neighbours in the next chunk.
