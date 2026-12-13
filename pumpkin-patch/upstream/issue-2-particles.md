Title: Eyeblossom and creaking particles are sent without their options and disconnect clients

Edition: Java. Server version: found on 0.2.2+26.3, code unchanged on master (26.4).

Bug description & expected behavior:

Clients near a pale garden get disconnected with `Internal Exception: io.netty.handler.codec.DecoderException: Failed to decode packet 'clientbound/minecraft:level_particles'`. On our server players were kicked again and again at dusk, when eyeblossoms open.

`Player::spawn_particle` always sends `level_particles` with empty data. Two callers use it with particles that need options:

- `eyeblossom.rs` sends `Particle::Trail`. Vanilla `EyeblossomBlock.Type.spawnTransformParticle` sends a `TrailParticleOption(target, particleColor, (int)(20.0 * lifetime))`, with `lifetime = 0.5 + random.nextDouble()` and the target at the block centre plus a random velocity scaled by the lifetime.
- `creaking.rs` (`tear_down`) sends `Particle::BlockCrumble`. Vanilla sends a `BlockParticleOption(BLOCK_CRUMBLE, ...)` with pale oak wood, and with an awake creaking heart for the heart particles.

Expected: these particles are sent with their options, like `World::spawn_block_particle` already does for `minecraft:block`.

Steps to reproduce:
1. Stand near eyeblossoms in a pale garden at dusk or dawn, or kill a creaking linked to a heart.
2. The client disconnects with the error above.

What we did on our server, for reference: `Player::spawn_particle` skips every particle type that carries options (block, block_marker, block_crumble, falling_dust, dust, dust_color_transition, dust_pillar, entity_effect, effect, instant_effect, flash, tinted_leaves, item, vibration, trail, sculk_charge, shriek, dragon_breath). It stops the disconnects but drops the particles; the real fix is sending the options.
