Title: fix(entity): stop shulkers from despawning

## Dеscription ·

> This description was drafted by an AI agent (Claude Code, Claude Opus 5.5).

`ShulkerEntity` does not override `Mob::remove_when_far_away`, so `MobEntity::check_despawn` treats shulkers like any other hostile mob: they are removed at once when no player is within the despawn distance, and randomly after idling. In vanilla `Shulker` extends `AbstractGolem`, whose `removeWhenFarAway` returns `false`, so shulkers never despawn. Iron, snow and copper golems already override it the same way in Pumpkin; this adds the same override to the shulker.

#4636 includes this override inside a larger shulker parity PR. This one only carries the despawn fix, so End Cities keep their shulkers while that one is reviewed.

Impact: an End City loses all of its shulkers as soon as its chunks load while the nearest player in the End is more than 128 blocks away, which is the usual case when flying towards one. We found this on a server running Pumpkin 0.2.2 (Minecraft 26.3), where every End City players had visited was empty. The code is unchanged on current master (26.4).

## Tеsting ·

- Checked against decompiled 26.4 `Shulker` and `AbstractGolem`.
- `cargo fmt --check` and `cargo clippy` on `pumpkin-core` with no new warnings.
- Bot test on a fresh world (headless test client, not a real client): a bot waited 150 blocks from the End City at 1312, 432 for 20 seconds, then teleported into it. Shulkers counted with `execute as @e[type=shulker]`: on master 6 while the bot was away and 5 after it arrived; with this change 34 and 32.
- Play test on a 26.4 client:
  1. `/execute in minecraft:the_end run locate structure minecraft:end_city`, then teleport about 300 blocks away from it in the End.
  2. Wait a few seconds, then fly to the city.
  3. Expect shulkers on the city walls. On master they are gone.

Capture: <attach screenshot or recording here>
