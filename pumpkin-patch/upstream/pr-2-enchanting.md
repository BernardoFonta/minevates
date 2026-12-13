Title: fix(inventory): roll extra enchanting table enchantments against the full cost

## Dеscription ·

> This description was drafted by an AI agent (Claude Code, Claude Opus 5.5).

After the first enchantment, `EnchantingTableScreenHandler::get_enchantment_list` keeps adding more while `next_bounded_i32(50) <= (current_level + 1) / 2`. Vanilla `EnchantmentHelper.selectEnchantment` compares against the full cost, `random.nextInt(50) <= enchantmentCost`, and halves the cost after each extra pick, which Pumpkin already does. Comparing against half the cost made every extra enchantment roughly half as likely.

Players on a server running Pumpkin 0.2.2 (Minecraft 26.3) reported that the table almost always gave a single enchantment. The same line is on current master (26.4).

## Tеsting ·

- Checked against decompiled 26.4 `EnchantmentHelper.selectEnchantment`.
- The first pick, the roll before the compatibility filter, the filter and the halving after each extra pick already match vanilla; only the compared value changes.
- Sampled `get_enchantment_list` for a diamond sword at level 30 with 20000 seeds: 35% of rolls gave more than one enchantment on master, 68% with this change.
- Bot test (headless test client, not a real client): a bot enchanted 12 diamond swords on the level 30 slot with 15 bookshelves. 9 of 12 had two or more enchantments on master and 11 of 12 with this change; too few to tell apart alone, so the sample above is the real evidence.
- `cargo fmt --check`, `cargo test -p pumpkin-inventory` and `cargo clippy` with no new warnings.
- Play test on a 26.4 client:
  1. Put an enchanting table with 15 bookshelves around it, get 30 levels and lapis.
  2. Enchant about ten diamond swords on the bottom slot.
  3. Expect most of them to have two or more enchantments. On master most have one.

Capture: <attach screenshot or recording here>
