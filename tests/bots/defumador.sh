#!/bin/bash
# Defumador e alto-forno (patch 0029): cozinham na metade do tempo da fornalha, como no vanilla;
# antes as receitas do 26.3 davam 200 ticks pros tres e o defumador nao era mais rapido.
source "$(dirname "$0")/lib.sh"
servidor
bot Olho "wait 60; quit"   # mantem o chunk carregado
c "tp Olho 0.5 120 0.5"; c "gamemode spectator Olho"
c "fill -4 119 -4 4 119 4 minecraft:stone"; c "fill -4 120 -4 4 123 4 minecraft:air"
c "setblock 2 120 0 minecraft:furnace"; c "setblock 2 120 2 minecraft:smoker"; c "setblock 2 120 -2 minecraft:blast_furnace"
for z in 0 2 -2; do c "item replace block 2 120 $z container.1 with minecraft:coal 4"; done
c "item replace block 2 120 0 container.0 with minecraft:beef 16"
c "item replace block 2 120 2 container.0 with minecraft:beef 16"
c "item replace block 2 120 -2 container.0 with minecraft:raw_iron 16"
sleep 21   # ~420 ticks: fornalha 2, defumador e alto-forno 4
saida() { q "data get block 2 120 $1 Items" | grep -oE 'count: [0-9]+, id: "minecraft:(cooked_beef|iron_ingot)"' | grep -oE '[0-9]+'; }
F=$(saida 0); S=$(saida 2); B=$(saida -2)
echo "  em ~21 s: fornalha ${F:-0}, defumador ${S:-0}, alto-forno ${B:-0}"
confere "a fornalha cozinhou" test "${F:-0}" -ge 1
confere "o defumador cozinhou mais que o dobro menos 1 da fornalha" test "${S:-0}" -ge $(( ${F:-0} * 2 - 1 ))
confere "o alto-forno tambem" test "${B:-0}" -ge $(( ${F:-0} * 2 - 1 ))
confere "e de fato mais rapido" test "${S:-0}" -gt "${F:-0}"
fim
