#!/bin/bash
# Agua parada em cima de outra agua parada (coluna de elevador, com ou sem bolhas) escorre para
# os lados, como no jogo oficial. Antes do patch 0024 ela so tentava descer e ficava parada.
source "$(dirname "$0")/lib.sh"
servidor
bot Zed "wait 60; quit"
c "tp Zed 6.5 127 6.5"; sleep 2
c "fill -20 119 -12 20 130 12 minecraft:air"
c "fill -20 119 -12 20 125 12 minecraft:stone"   # chao grande: sem buraco perto, a agua vai para todos os lados
# coluna de agua (x=-4) e coluna de bolhas (x=4), cada uma com 6 de altura e agua por cima
c "fill -4 120 0 -4 125 0 minecraft:water"
c "fill 4 120 0 4 125 0 minecraft:bubble_column[drag=false]"; c "setblock 4 119 0 minecraft:soul_sand"
sleep 2
c "setblock -4 126 0 minecraft:water"; c "setblock 4 126 0 minecraft:water"
sleep 6
confere "agua sobre coluna de agua escorre para o lado" tem "execute if block -3 126 0 minecraft:water" "Test passed"
confere "  e vai longe (3 blocos)" tem "execute if block -1 126 0 minecraft:water" "Test passed"
confere "agua sobre coluna de bolhas escorre para o lado" tem "execute if block 5 126 0 minecraft:water" "Test passed"
confere "  e vai longe (3 blocos)" tem "execute if block 7 126 0 minecraft:water" "Test passed"
confere "a fonte de cima continua" tem "execute if block -4 126 0 minecraft:water[level=0]" "Test passed"
fim
