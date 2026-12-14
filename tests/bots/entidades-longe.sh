#!/bin/bash
# Entidades longe (patch 0032): bichos e itens gerados na borda da visao ficavam na memoria para
# sempre, parados, longe de todo mundo. Agora sao salvos no disco e voltam quando alguem chega.
source "$(dirname "$0")/lib.sh"
servidor
# conta "<seletor>": quantas entidades o seletor acha (0 se nenhuma)
conta() { q "execute if entity $1" | grep -o 'Count: [0-9]*' | grep -o '[0-9]*' || echo 0; }
longe() { [ "$(conta '@e[x=0,y=64,z=0,distance=600..]')" -eq 0 ]; }
# espera ate 90 s nao sobrar nada longe
some() { for _ in $(seq 18); do longe && return; sleep 5; done; return 1; }
bot Ex "wait 400; quit"
sleep 8; c "gamemode creative Ex"
for p in "2000 150 1000" "-3000 150 2500" "4000 150 -4000"; do c "tp Ex $p"; sleep 12; done
LA=$(conta '@e[x=4000,y=64,z=-4000,distance=..300]')
echo "  ($LA entidades perto de 4000 -4000 com o bot la)"
c "tp Ex 0 150 0"; sleep 5
echo "  ($(conta '@e[x=0,y=64,z=0,distance=600..]') entidades longe logo depois de voltar)"
confere "nada fica na memoria longe de todos" some
c "tp Ex 4000 150 -4000"; sleep 15
VOLTA=$(conta '@e[x=4000,y=64,z=-4000,distance=..300]')
echo "  ($VOLTA entidades perto de 4000 -4000 na volta)"
confere "os bichos voltam do disco quando o jogador volta" test "$VOLTA" -ge $((LA * 3 / 4))
fim
