#!/bin/bash
# Stonecutter (patch 0023, PR #4525 do Pumpkin): o jogo recebe as receitas, a pedra vira outra
# coisa (clicar no resultado pega 1) e o que sobrou na entrada volta para o inventario ao fechar a tela.
source "$(dirname "$0")/lib.sh"
servidor
MCBOT_META=1 bot Zed "wait 3; counts; wait 5; place 2 120 0; wait 2; click 29; wait 1; click 0; wait 1; button 0; wait 2; click 1; wait 2; closewin; wait 15; quit"
c "tp Zed 0.5 120 0.5"; c "gamemode survival Zed"; sleep 2
c "fill -3 119 -3 3 119 3 minecraft:stone"; c "fill -3 120 -3 3 123 3 minecraft:air"
c "setblock 2 120 0 minecraft:stonecutter"; c "give Zed minecraft:stone 4"
sleep 12
confere "o jogo recebe a lista de receitas ao entrar" grep -q "COUNTS.*update_recipes=[1-9]" "$W/Zed.log"
confere "o stonecutter abre" grep -q "^WINDOW " "$W/Zed.log"
confere "escolher a receita mostra o resultado" grep -qE "^SLOT [1-9][0-9]* [0-9]+ 1 count=[1-9]" "$W/Zed.log"
confere "o resultado foi para o inventario" tem "data get entity Zed Inventory" "count: 1, id: \"minecraft:[a-z_]*stone_brick"
confere "as 3 pedras que sobraram voltaram ao fechar" tem "clear Zed minecraft:stone 0" " 3 "
fim
