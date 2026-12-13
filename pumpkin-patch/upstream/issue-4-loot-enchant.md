Title: Loot tables ignore enchant_with_levels and enchant_randomly

Edition: Java. Server version: found on 0.2.2+26.3, code unchanged on master (26.4).

Bug description & expected behavior:

Chest loot never has enchanted items or enchanted books: End City diamond and iron gear, dungeon and mineshaft books, and so on. In vanilla these entries run the `enchant_with_levels` or `enchant_randomly` loot function.

The loot table parser (`pumpkin-util/src/loot_table/parser.rs`, `functions`) has no case for either function, so `filter_map` drops them and the generated tables (for example `CHESTS_END_CITY_TREASURE`) list those entries with `functions: &[]`.

Steps to reproduce:
1. Open a few End City chests.
2. Swords, armor and tools come out unenchanted.

What we did on our server, for reference: added `LootFunctionKind::EnchantWithLevels { levels }` and `EnchantRandomly`, parsed and generated them, and applied them in loot generation with `EnchantmentProvider::select_by_cost` over the `#minecraft:on_random_loot` tag. It is incomplete: `options` is always read as `#minecraft:on_random_loot`, books under `enchant_with_levels` stay plain books, and vanilla also adds the item's enchantability to the cost.
