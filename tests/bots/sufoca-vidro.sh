#!/bin/bash
# Sufocamento (patch 0028): mob com vidro, folha ou grade de cobre na altura da cabeca nao sufoca,
# como no vanilla; antes os aldeoes em cercados de vidro tomavam dano. Pedra continua sufocando.
source "$(dirname "$0")/lib.sh"
servidor
bot Olho "wait 80; quit"   # mantem o chunk carregado
c "tp Olho 0.5 120 -5.5"; c "gamemode spectator Olho"
c "fill -4 119 -4 4 119 4 minecraft:stone"; c "fill -4 120 -4 4 123 4 minecraft:air"
# aldeao com 1 de vida e sem IA em 0 120 0: a cabeca fica no bloco y=121
sufoca() {
  q "kill @e[type=minecraft:villager]" > /dev/null   # tira os aldeoes da vila do mundo novo
  c "setblock 0 121 0 $1"
  c "summon minecraft:villager 0.5 120 0.5 {NoAI:1b,Health:1f}"
  sleep 5
  q "kill @e[type=minecraft:villager]" | tail -1
}
vivo() { [ "$1" = "Killed Villager" ]; }
confere "vidro na cabeca nao mata" vivo "$(sufoca minecraft:glass)"
confere "folha na cabeca nao mata" vivo "$(sufoca minecraft:oak_leaves)"
confere "grade de cobre na cabeca nao mata" vivo "$(sufoca minecraft:copper_grate)"
confere "controle: pedra na cabeca mata" nao vivo "$(sufoca minecraft:stone)"
fim
