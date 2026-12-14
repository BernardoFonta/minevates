#!/bin/bash
# XP do minerio de redstone (patch 0030): quebrar redstone com picareta da 1 a 5 de XP, como no
# vanilla; antes nao dava nada (o XP dele vem do codigo do jogo, nao dos dados extraidos).
source "$(dirname "$0")/lib.sh"
servidor
bot Min "wait 12; dig 1 120 0 2; wait 22; dig 1 120 0 2; wait 15; quit"
c "tp Min 0.5 120 0.5"; c "gamemode survival Min"; sleep 1
c "fill -4 119 -4 4 119 4 minecraft:stone"; c "fill -4 120 -4 4 123 4 minecraft:air"; c "clear Min"
c "give Min minecraft:diamond_pickaxe"; c "experience set Min 0 points"; c "experience set Min 0 levels"
c "setblock 1 120 0 minecraft:redstone_ore"
pontos() { local l p; l=$(q "experience query Min levels" | grep -oE "has [0-9]+" | grep -oE "[0-9]+"); p=$(q "experience query Min points" | grep -oE "has [0-9]+" | grep -oE "[0-9]+"); echo $(( ${l:-0} * 7 + ${p:-0} )); }   # ate o nivel 15 cada nivel custa 7 + 2n; aqui so passa do 1
ate() { for _ in $(seq 15); do local p; p=$(pontos); [ "${p:-0}" -ge "$1" ] && return; sleep 1; done; return 1; }
confere "redstone da XP" ate 1
sleep 4; R=$(pontos); echo "  XP depois da redstone: ${R:-0}"
c "setblock 1 120 0 minecraft:diamond_ore"
confere "controle: diamante da XP (3 a 7 a mais)" ate $(( ${R:-0} + 3 ))
fim
