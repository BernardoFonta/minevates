Comment for https://github.com/Pumpkin-MC/Pumpkin/pull/3821

We hit the invisible bobber on a server running Pumpkin 0.2.2 (Minecraft 26.3): the spawn packet sent data 0, so the client never drew the line or bobber. Storing the owner's entity id in the spawn data, as this PR does in `new_with_rod`, fixed it for us. It would be nice to land that part separately if the rest of this PR still needs work, since it is a one line fix.
