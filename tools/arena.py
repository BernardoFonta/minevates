# Arena da guerra de clans (docs/arena.md). Gera arena-cmds.json com os comandos de console.
# Antes de rodar no servidor: forceload add 270 -330 330 -270 (e remove no fim).
# Gera os comandos da arena (docs/arena.md). Centro (CX, CZ); d = deslocamento do centro.
import json, random
random.seed(7)
CX, CZ = 300, -300
cmds = []
def X(d): return CX + d
def Z(d): return CZ + d
def fill(x1, y1, z1, x2, y2, z2, b, mode=""):
    vol = (abs(x2-x1)+1)*(abs(y2-y1)+1)*(abs(z2-z1)+1)
    assert vol <= 32768, (x1,y1,z1,x2,y2,z2,vol)
    cmds.append(f"fill {X(x1)} {y1} {Z(z1)} {X(x2)} {y2} {Z(z2)} {b}{(' '+mode) if mode else ''}")
def setb(x, y, z, b):
    cmds.append(f"setblock {X(x)} {y} {Z(z)} {b}")

O, I = 30, 22   # facade at +-30, interior +-22, inner wall at +-23
# ---- base and shell
fill(-O, 199, -O, O, 199, O, "minecraft:blackstone")
# outer facade: 4 walls, bands
for y1, y2, b in [(199, 204, "minecraft:nether_bricks"), (205, 222, "minecraft:smooth_sandstone"), (223, 226, "minecraft:cut_sandstone")]:
    fill(-O, y1, -O, O, y2, -O, b); fill(-O, y1, O, O, y2, O, b)
    fill(-O, y1, -O, -O, y2, O, b); fill(O, y1, -O, O, y2, O, b)
# facade columns of quartz every 6
for d in range(-O, O+1, 6):
    for (x, z) in [(d, -O), (d, O), (-O, d), (O, d)]:
        fill(x, 205, z, x, 222, z, "minecraft:quartz_pillar")
# inner wall faces by level
for y1, y2, b in [(200, 206, "minecraft:nether_bricks"), (207, 217, "minecraft:mossy_stone_bricks"), (218, 226, "minecraft:smooth_sandstone")]:
    fill(-23, y1, -23, 23, y2, -23, b); fill(-23, y1, 23, 23, y2, 23, b)
    fill(-23, y1, -23, -23, y2, 23, b); fill(23, y1, -23, 23, y2, 23, b)
# ---- roof: sandstone band, glass center; spectators on top
fill(-O, 227, -O, O, 227, O, "minecraft:smooth_sandstone")
fill(-17, 227, -17, 17, 227, 17, "minecraft:glass")
fill(-18, 227, -18, 18, 227, -18, "minecraft:quartz_bricks"); fill(-18, 227, 18, 18, 227, 18, "minecraft:quartz_bricks")
fill(-18, 227, -18, -18, 227, 18, "minecraft:quartz_bricks"); fill(18, 227, -18, 18, 227, 18, "minecraft:quartz_bricks")
# railing at the roof edge and around the glass
for y in [228]:
    fill(-O, y, -O, O, y, -O, "minecraft:nether_brick_fence"); fill(-O, y, O, O, y, O, "minecraft:nether_brick_fence")
    fill(-O, y, -O, -O, y, O, "minecraft:nether_brick_fence"); fill(O, y, -O, O, y, O, "minecraft:nether_brick_fence")
# seats (stairs facing the glass) on the roof band
fill(-26, 228, -27, 26, 228, -27, "minecraft:sandstone_stairs[facing=north]")
fill(-26, 228, 27, 26, 228, 27, "minecraft:sandstone_stairs[facing=south]")
fill(-27, 228, -26, -27, 228, 26, "minecraft:sandstone_stairs[facing=west]")
fill(27, 228, -26, 27, 228, 26, "minecraft:sandstone_stairs[facing=east]")
for (x, z) in [(-24, -24), (24, -24), (-24, 24), (24, 24), (0, -24), (0, 24), (-24, 0), (24, 0)]:
    setb(x, 228, z, "minecraft:lantern")

# ---- level 1: fosso (Nether)
fill(-I, 200, -I, I, 200, I, "minecraft:blackstone")
for d in (-8, -7, 7, 8):  # soul sand stripes along z
    fill(d, 200, -I, d, 200, I, "minecraft:soul_sand")
fill(-I, 201, -I, I, 206, I, "minecraft:air")
# lava rivers along x (2 wide) at dz 5..6 and -6..-5
fill(-I, 200, 5, I, 200, 6, "minecraft:lava")
fill(-I, 200, -6, I, 200, -5, "minecraft:lava")
for dx in (-15, 0, 15):  # basalt bridges
    for dz1 in (5, -6):
        fill(dx-1, 200, dz1, dx+1, 200, dz1+1, "minecraft:polished_basalt")
# pillars 3x3 at (+-11, +-11) and center
for (px, pz) in [(-11, -11), (11, -11), (-11, 11), (11, 11)]:
    fill(px-1, 201, pz-1, px+1, 206, pz+1, "minecraft:nether_bricks")
    fill(px-1, 201, pz-1, px+1, 201, pz+1, "minecraft:polished_blackstone")
fill(-1, 200, -1, 1, 206, 1, "minecraft:nether_bricks")
# soul lanterns on the pillars, glowing ceiling
for (px, pz) in [(-11, -11), (11, -11), (-11, 11), (11, 11)]:
    for (ox, oz) in [(0, -2), (0, 2), (-2, 0), (2, 0)]:
        setb(px+ox, 204, pz+oz, "minecraft:soul_lantern")
# ceiling of the fosso / base of the campanha
fill(-I, 207, -I, I, 207, I, "minecraft:nether_bricks")
for x in range(-18, 19, 6):
    for z in range(-18, 19, 6):
        if abs(x) > 1 or abs(z) > 1:
            setb(x, 207, z, "minecraft:shroomlight")
# fosso start rooms (N E S W), bars toward the arena
def room(side, y0, inner_block):
    # side: (axis, sign). Room 5 wide, 5 deep, 4 tall, behind the inner wall.
    ax, s = side
    if ax == "x":
        fill(s*24, y0-1, -3, s*29, y0+4, 3, inner_block)
        fill(s*24, y0, -2, s*28, y0+3, 2, "minecraft:air")
        fill(s*23, y0, -2, s*23, y0+3, 2, "minecraft:iron_bars")
        setb(s*28, y0, -2, "minecraft:soul_lantern"); setb(s*28, y0, 2, "minecraft:soul_lantern")
    else:
        fill(-3, y0-1, s*24, 3, y0+4, s*29, inner_block)
        fill(-2, y0, s*24, 2, y0+3, s*28, "minecraft:air")
        fill(-2, y0, s*23, 2, y0+3, s*23, "minecraft:iron_bars")
        setb(-2, y0, s*28, "minecraft:soul_lantern"); setb(2, y0, s*28, "minecraft:soul_lantern")
for side in [("x", -1), ("x", 1), ("z", -1), ("z", 1)]:
    room(side, 201, "minecraft:nether_bricks")
# ladders from the fosso up through the floor, on the outer face of each pillar
for (px, pz) in [(-11, -11), (11, -11), (-11, 11), (11, 11)]:
    lx = px + (2 if px > 0 else -2)
    facing = "east" if px > 0 else "west"
    fill(lx, 207, pz, lx, 208, pz, "minecraft:air")
    fill(lx, 201, pz, lx, 208, pz, f"minecraft:ladder[facing={facing}]")

# ---- level 2: campanha (RS)
fill(-I, 208, -I, I, 208, I, "minecraft:grass_block")
fill(-I, 209, -I, I, 217, I, "minecraft:air")
# center column up to the platform
fill(-1, 207, -1, 1, 217, 1, "minecraft:quartz_pillar")
# sanga along z, with two plank bridges
fill(-3, 208, -I, -2, 208, I, "minecraft:water")
for bz in (-10, 10):
    fill(-4, 209, bz-1, -1, 209, bz+1, "minecraft:spruce_slab")
# acude in a corner
fill(13, 208, 13, 20, 208, 20, "minecraft:water")
fill(12, 208, 12, 21, 208, 12, "minecraft:mud"); fill(12, 208, 21, 21, 208, 21, "minecraft:mud")
fill(12, 208, 12, 12, 208, 21, "minecraft:mud"); fill(21, 208, 12, 21, 208, 21, "minecraft:mud")
for (x, z) in [(14, 15), (17, 14), (19, 18), (15, 19), (18, 16)]:
    setb(x, 209, z, "minecraft:lily_pad")
# trap holes over the lava (hidden in tall grass)
fill(7, 207, 5, 8, 208, 6, "minecraft:air")
fill(-8, 207, -6, -7, 208, -5, "minecraft:air")
# dirt paths
fill(-I, 208, 0, -5, 208, 1, "minecraft:dirt_path"); fill(2, 208, 0, I, 208, 1, "minecraft:dirt_path")
fill(0, 208, -I, 1, 208, -5, "minecraft:dirt_path"); fill(0, 208, 2, 1, 208, I, "minecraft:dirt_path")
# galpao (spruce), open on two sides, hay inside
gx1, gz1, gx2, gz2 = -18, 12, -12, 18
for (x, z) in [(gx1, gz1), (gx2, gz1), (gx1, gz2), (gx2, gz2)]:
    fill(x, 209, z, x, 213, z, "minecraft:stripped_spruce_log")
fill(gx1, 209, gz2, gx2, 212, gz2, "minecraft:spruce_planks")
fill(gx1, 209, gz1, gx1, 212, gz2, "minecraft:spruce_planks")
fill(gx1, 214, gz1, gx2, 214, gz2, "minecraft:spruce_slab")
fill(-17, 209, 16, -15, 209, 17, "minecraft:hay_block"); setb(-16, 210, 17, "minecraft:hay_block"); setb(-13, 209, 13, "minecraft:hay_block")
setb(-14, 213, 15, "minecraft:lantern[hanging=true]")
# fences with a porteira (gates)
fill(-21, 209, -9, -8, 209, -9, "minecraft:oak_fence"); setb(-15, 209, -9, "minecraft:oak_fence_gate[facing=south]")
fill(9, 209, -21, 9, 209, -8, "minecraft:oak_fence"); setb(9, 209, -15, "minecraft:oak_fence_gate[facing=east]")
fill(9, 209, 3, 9, 209, 10, "minecraft:oak_fence")
for (x, z) in [(-21, -9), (-8, -9), (9, -21), (9, -8), (9, 3), (9, 10)]:
    setb(x, 210, z, "minecraft:lantern")
# trees (features); avoid sanga, acude, galpao, column, holes, paths
trees = [(-17, -17, "oak"), (-12, -15, "birch"), (-6, -18, "oak"), (5, -16, "oak"), (14, -14, "birch"), (18, -6, "oak"),
         (-18, -3, "birch"), (-10, 5, "oak"), (5, 8, "birch"), (15, 5, "oak"), (6, 17, "oak"), (-6, 15, "birch"), (-19, 6, "oak"), (17, -18, "oak")]
for (x, z, t) in trees:
    cmds.append(f"place feature minecraft:{t} {X(x)} 209 {Z(z)}")
# tall grass and flowers scattered
free = []
for x in range(-21, 22):
    for z in range(-21, 22):
        bad = (-4 <= x <= -1) or (12 <= x <= 21 and 12 <= z <= 21) or (gx1-1 <= x <= gx2+1 and gz1-1 <= z <= gz2+1) or (abs(x) <= 2 and abs(z) <= 2) or (0 <= x <= 1) or (0 <= z <= 1) or abs(x) >= 18 or abs(z) >= 18 and False
        if not bad:
            free.append((x, z))
for (x, z) in random.sample(free, 45):
    setb(x, 209, z, random.choice(["minecraft:short_grass", "minecraft:short_grass", "minecraft:dandelion", "minecraft:cornflower", "minecraft:poppy"]))
# tall grass right on top of the trap holes' edges
for (x, z) in [(6, 5), (9, 6), (7, 4), (8, 7), (-9, -6), (-6, -5), (-8, -7), (-7, -4)]:
    setb(x, 209, z, "minecraft:short_grass")
# campanha start rooms (above the fosso ones), wooden bars feel: spruce fence
for side in [("x", -1), ("x", 1), ("z", -1), ("z", 1)]:
    room(side, 209, "minecraft:mossy_stone_bricks")

# ---- level 3: muralha (coliseu)
for (a, b) in [((-22, -22), (22, -18)), ((-22, 18), (22, 22)), ((-22, -17), (-18, 17)), ((18, -17), (22, 17))]:
    fill(a[0], 218, a[1], b[0], 218, b[1], "minecraft:smooth_stone")
# railing on the ring's inner edge, gaps for bridges and ladders
fill(-17, 219, -17, 17, 219, -17, "minecraft:nether_brick_fence"); fill(-17, 219, 17, 17, 219, 17, "minecraft:nether_brick_fence")
fill(-17, 219, -17, -17, 219, 17, "minecraft:nether_brick_fence"); fill(17, 219, -17, 17, 219, 17, "minecraft:nether_brick_fence")
for (x1, z1, x2, z2) in [(-1, -17, 1, -17), (-1, 17, 1, 17), (-17, -1, -17, 1), (17, -1, 17, 1)]:
    fill(x1, 219, z1, x2, 219, z2, "minecraft:air")
# central platform and bridges
fill(-3, 218, -3, 3, 218, 3, "minecraft:chiseled_quartz_block")
fill(-1, 218, -17, 1, 218, -4, "minecraft:nether_bricks"); fill(-1, 218, 4, 1, 218, 17, "minecraft:nether_bricks")
fill(-17, 218, -1, -4, 218, 1, "minecraft:nether_bricks"); fill(4, 218, -1, 17, 218, 1, "minecraft:nether_bricks")
# columns on the ring corners and along the walls
for d in range(-22, 23, 11):
    for (x, z) in [(d, -22), (d, 22), (-22, d), (22, d)]:
        fill(x, 219, z, x, 226, z, "minecraft:quartz_pillar")
# chains with soul lanterns hanging from the roof over the campanha
for (x, z) in [(-9, -9), (9, -9), (-9, 9), (9, 9), (0, -9), (0, 9), (-9, 0), (9, 0)]:
    fill(x, 223, z, x, 226, z, "minecraft:iron_chain")
    setb(x, 222, z, "minecraft:soul_lantern[hanging=true]")
# banners on the inner walls (clan colors)
for (x, z, f, c) in [(-5, -22, "south", "red"), (5, -22, "south", "blue"), (-5, 22, "north", "yellow"), (5, 22, "north", "green"),
                     (-22, -5, "east", "purple"), (-22, 5, "east", "orange"), (22, -5, "west", "cyan"), (22, 5, "west", "white")]:
    setb(x, 222, z, f"minecraft:{c}_wall_banner[facing={f}]")

# ladders campanha -> ring (on the inner wall)
for (x, z, f) in [(-22, 8, "east"), (22, -8, "west"), (-8, -22, "south"), (8, 22, "north")]:
    fill(x, 209, z, x, 218, z, f"minecraft:ladder[facing={f}]")
# ladder on the column from the campanha to the platform
fill(0, 209, 2, 0, 218, 2, "minecraft:ladder[facing=south]")
json.dump(cmds, open("arena-cmds.json", "w"))
print(len(cmds), "comandos")

# ---- escadas de verdade entre os andares (pedido: "escadas em cada andar")
def stairs(lanes, steps, y0, block):
    # lanes: the 2 fixed coordinates of the lane; steps: list of (x, z) going up; y0: first step's y
    for i, (x, z) in enumerate(steps):
        y = y0 + i
        f = {(0, -1): "north", (0, 1): "south", (-1, 0): "west", (1, 0): "east"}[
            (steps[1][0] - steps[0][0], steps[1][1] - steps[0][1])]
        fill(x, y + 1, z, x, y + 3, z, "minecraft:air")
        setb(x, y, z, f"minecraft:{block}[facing={f}]")
extra_start = len(cmds)
# fosso (pe em y201) -> campanha (pe em y209): 8 degraus, y201..208
for lane in (-22, -21):
    stairs(None, [(lane, 20 - i) for i in range(8)], 201, "polished_blackstone_brick_stairs")
    stairs(None, [(-lane, -20 + i) for i in range(8)], 201, "polished_blackstone_brick_stairs")
# campanha (y209) -> muralha (piso 218, pe em 219): 10 degraus, y209..218
for lane in (-22, -21):
    stairs(None, [(1 + i, lane) for i in range(10)], 209, "stone_brick_stairs")
    stairs(None, [(-1 - i, -lane) for i in range(10)], 209, "stone_brick_stairs")
json.dump(cmds[extra_start:], open("arena-escadas.json", "w"))

# ---- sem mob: o Pumpkin nao manda o spawn natural para plugins, entao nada de escuro
luz_start = len(cmds)
# fecha o vao entre a fachada (30) e a parede interna (23)
fill(-29, 200, -29, 29, 226, -24, "minecraft:smooth_sandstone"); fill(-29, 200, 24, 29, 226, 29, "minecraft:smooth_sandstone")
fill(-29, 200, -23, -24, 226, 23, "minecraft:smooth_sandstone"); fill(24, 200, -23, 29, 226, 23, "minecraft:smooth_sandstone")
for side in [("x", -1), ("x", 1), ("z", -1), ("z", 1)]:
    room(side, 201, "minecraft:nether_bricks")
    room(side, 209, "minecraft:mossy_stone_bricks")
# luz no teto (entre o vidro) e no vao de cima
for x in range(-16, 17, 5):
    for z in range(-16, 17, 5):
        setb(x, 227, z, "minecraft:shroomlight")
# lanternas na campanha, num grid que evita agua, caminho e galpao
for x in range(-20, 21, 6):
    for z in range(-20, 21, 6):
        if (-4 <= x <= 1) or (0 <= z <= 1) or (12 <= x <= 21 and 12 <= z <= 21) or (-19 <= x <= -11 and 11 <= z <= 19):
            continue
        setb(x, 209, z, "minecraft:lantern")
# muralha
for d in range(-20, 21, 5):
    for (x, z) in [(d, -20), (d, 20), (-20, d), (20, d)]:
        setb(x, 219, z, "minecraft:lantern")
cmds.append("kill @e[type=!player,type=!item,x=270,y=190,z=-330,dx=60,dy=50,dz=60]")
json.dump(cmds[luz_start:], open("arena-luz.json", "w"))

# ---- mais perigo em cada andar
perigo_start = len(cmds)
L = "minecraft:lava"; BAS = "minecraft:polished_basalt"
# fosso: anel de lava em volta da coluna central, travessias de 1 bloco
for x in range(-3, 4):
    for z in range(-3, 4):
        if max(abs(x), abs(z)) >= 2 and x != 0 and z != 0:
            setb(x, 200, z, L)
# fosso: lago de lava no canto nordeste com pedras de pulo
fill(14, 200, -20, 20, 200, -14, L)
for (x, z) in [(15, -14), (16, -16), (18, -17), (20, -16), (19, -19), (17, -20), (15, -19)]:
    setb(x, 200, z, BAS)
# fosso: ponte do meio fica com 1 bloco
for dz1 in (5, -6):
    fill(-1, 200, dz1, -1, 200, dz1 + 1, L); fill(1, 200, dz1, 1, 200, dz1 + 1, L)
# fosso: magma
for (x, z) in [(-16, -1), (15, 0), (-1, -16), (0, 15), (-18, 14), (6, -19)]:
    fill(x, 200, z, x + 1, 200, z + 1, "minecraft:magma_block")
# campanha: amora (machuca e prende) e geada (neve fofa)
for (x, z) in [(-15, -4), (-14, -4), (-15, -3), (12, -3), (13, -3), (12, -4), (6, 12), (7, 12), (6, 13), (-10, -12), (-11, -12), (-10, -11)]:
    setb(x, 209, z, "minecraft:sweet_berry_bush[age=3]")
for (x, z) in [(-12, 3), (-11, 3), (10, -6), (15, 9), (-6, 8), (-6, 9), (4, -11)]:
    fill(x, 209, z, x, 209, z, "minecraft:air"); setb(x, 208, z, "minecraft:powder_snow")
# muralha: buraco de 1 bloco em cada ponte
for (x1, z1, x2, z2) in [(-1, -10, 1, -10), (-1, 10, 1, 10), (-10, -1, -10, 1), (10, -1, 10, 1)]:
    fill(x1, 218, z1, x2, 218, z2, "minecraft:air")
# muralha: borda de magma na plataforma (as entradas das pontes ficam livres)
for x in range(-3, 4):
    for z in range(-3, 4):
        if max(abs(x), abs(z)) == 3 and abs(x) > 1 and abs(z) > 1 or (max(abs(x), abs(z)) == 3 and min(abs(x), abs(z)) >= 2):
            setb(x, 218, z, "minecraft:magma_block")
for (x, z) in [(-21, -21), (21, -21), (-21, 21), (21, 21), (-21, 0), (21, 0)]:
    setb(x, 219, z, "minecraft:cobweb")
json.dump(cmds[perigo_start:], open("arena-perigo.json", "w"))

# ---- parkour na muralha e mais obstaculos no fosso
pk_start = len(cmds)
PK = "minecraft:chiseled_quartz_block"
# 4 diagonais dos cantos ate a plataforma (as lanternas penduradas em (+-9,+-9) ficam a 222)
for sx in (-1, 1):
    for sz in (-1, 1):
        fill(sx * 17, 219, sz * 17, sx * 16, 219, sz * 16, "minecraft:air")  # abre a cerca no canto
        for (d, y) in [(15, 219), (13, 220), (11, 220), (9, 219), (7, 220), (5, 219)]:
            setb(sx * d, y, sz * d, PK)
# espiral da plataforma ate o mirante perto do teto
for (x, y, z) in [(2, 219, 0), (0, 220, 2), (-2, 221, 0), (0, 222, -2)]:
    setb(x, y, z, "minecraft:polished_blackstone_bricks")
fill(-1, 223, -1, 1, 223, 1, "minecraft:quartz_bricks")
setb(0, 224, 0, "minecraft:lantern")
# fosso: colunas de basalto (cobertura)
for (x, z) in [(-17, -8), (-5, -14), (5, -10), (16, -8), (-15, 9), (-4, 12), (6, 14), (17, 8), (-19, -17), (-6, -19)]:
    fill(x, 201, z, x, 203, z, "minecraft:basalt")
# fosso: muretas
fill(-15, 201, -15, -13, 202, -15, "minecraft:nether_bricks"); fill(12, 201, 15, 14, 202, 15, "minecraft:nether_bricks")
fill(-10, 201, 13, -10, 202, 15, "minecraft:nether_bricks"); fill(10, 201, -16, 10, 202, -14, "minecraft:nether_bricks")
# fosso: cercas fazendo corredores
fill(-20, 201, -10, -16, 202, -10, "minecraft:nether_brick_fence"); fill(16, 201, 10, 20, 202, 10, "minecraft:nether_brick_fence")
# fosso: focos de fogo eterno
for (x, z) in [(-18, -3), (18, 3), (-3, 18), (3, -18)]:
    setb(x, 200, z, "minecraft:netherrack"); setb(x, 201, z, "minecraft:fire")
# fosso: estalactites e teias
for (x, z) in [(-14, -4), (-8, -17), (4, -14), (14, -3), (-12, 3), (-6, 17), (8, 9), (16, 15)]:
    setb(x, 206, z, "minecraft:pointed_dripstone[vertical_direction=down,thickness=tip]")
for (x, z) in [(-9, -13), (9, 13), (13, -8), (-13, 8)]:
    setb(x, 201, z, "minecraft:cobweb")
json.dump(cmds[pk_start:], open("arena-pk.json", "w"))
