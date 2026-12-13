#!/bin/bash
# Vantagens na /shop (basics + scripts + perms): clique mostra o preco, shift+clique compra.
# Home extra (4a 300 ... 7a 1500) e cor do nick (1000). Nao ha comando de jogador para isso.
source "$(dirname "$0")/lib.sh"
servidor basics perms scripts
# categorias em ordem alfabetica: blocks, food, ores, utils, vantagens (slot 4); cama no 0, etiqueta (tag) no 1, corante azul no 2
bot Alice "wait 4; cmd sethome a; wait 1; cmd sethome b; wait 1; cmd sethome c; wait 1; cmd sethome d; wait 2; cmd vantagem Alice home confirmar; wait 2; cmd shop; wait 2; click 4; wait 2; click 1; wait 2; click 0; wait 2; click 0 0 1; wait 2; click 0 0 1; wait 2; click 0 0 1; wait 2; click 0 0 1; wait 2; click 2 0 1; wait 2; click 0 0 1; wait 2; closewin; wait 2; cmd sethome d; wait 1; cmd sethome e; wait 1; cmd sethome f; wait 1; cmd sethome g; wait 6; slot 0; wait 1; cmd shop; wait 2; click 4; wait 2; click 1; wait 2; click 1 0 1; wait 2; closewin; wait 10; quit"
c "tp Alice 0.5 120 0.5"; c "eco set Alice 4400"   # 300+600+1000+1500 de homes e 1000 da cor: sobra 0
sleep 32; c "eco set Alice 2000"; c 'give Alice minecraft:name_tag[minecraft:custom_name="mvt"] 1'   # como sai da bigorna
sleep 25
A=$W/Alice.log
confere "comeca com 3 homes: a 4a e recusada" grep -q "no maximo 3 casas" "$A"
confere "jogador nao consegue usar /vantagem" nao grep -q "Agora voce pode ter 4 homes" <(sed -n '1,/^WINDOW/p' "$A")
confere "clique mostra o preco da 4a (300)" grep -q "A 4a home custa .*300" "$A"
confere "shift+clique comprou a 4a ate a 7a" grep -q "Agora voce pode ter 7 homes" "$A"
confere "a 7a home funciona" grep -q "Casa g marcada" "$A"
confere "cor azul comprada" grep -q "Seu nick agora e" "$A"
confere "sem dinheiro para a 8a: recusa sem cobrar" grep -q "Voce precisa de 2000 pilas e tem 0" "$A"
confere "nao entrega item (cama, corante)" nao tem "data get entity Alice Inventory" "bed\|dye"
confere "tag sem etiqueta na mao: explica a bigorna" grep -q "Renomeie uma etiqueta na bigorna" "$A"
confere "tag: clique mostra o preco com a tag em maiusculas" grep -q "A tag \[MVT\] custa 2000" "$A"
confere "tag comprada" grep -q "Sua tag agora e \[MVT\]" "$A"
confere "a etiqueta foi gasta" nao tem "data get entity Alice Inventory" "name_tag"
confere "o prefixo tem tag e cor azul" grep -q 'prefix.50.&7\[&9MVT&7\] &9' "$W"/plugins/data/perms/users/*.json
fim
