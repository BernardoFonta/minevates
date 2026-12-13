#!/bin/bash
# Mesa de encantamento (patch 0025): shift+clique de uma pilha de livros poe so 1 livro na mesa,
# como no vanilla; antes a mesa recebia os 21 e encantava todos de uma vez.
source "$(dirname "$0")/lib.sh"
servidor
# janela da mesa: 0 item, 1 lapis, 2-28 inventario, 29-37 barra (livros no 29, lapis no 30)
bot Enc "wait 8; place 2 120 0; wait 2; click 29 0 1; wait 1; click 30 0 1; wait 1; button 0; wait 2; closewin; wait 12; quit"
c "tp Enc 0.5 120 0.5"; c "gamemode survival Enc"; sleep 2
c "fill -3 119 -3 3 119 3 minecraft:stone"; c "fill -3 120 -3 3 123 3 minecraft:air"
c "setblock 2 120 0 minecraft:enchanting_table"; c "clear Enc"
c "give Enc minecraft:book 21"; c "give Enc minecraft:lapis_lazuli 10"; c "experience add Enc 30 levels"
sleep 16
confere "a mesa abre" grep -q "^WINDOW " "$W/Enc.log"
confere "so 1 livro foi encantado" tem "clear Enc minecraft:enchanted_book 0" " 1 "
confere "os outros 20 livros continuam livros" tem "clear Enc minecraft:book 0" " 20 "
fim
