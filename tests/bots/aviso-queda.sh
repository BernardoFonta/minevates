#!/bin/bash
# Aviso de servidor ligado (eventos): ao ligar, avisa; se o servidor anterior nao desligou
# direito (Kill, travou), o aviso diz isso e quanto tempo ficou fora.
source "$(dirname "$0")/lib.sh"
servidor eventos
sleep 2
confere "ligou: avisa" grep -q "Servidor ligou" server.log
confere "ligou normal: sem alerta de queda" nao grep -q "Nao desligou direito" server.log
sleep 61   # o eventos grava o "ainda estou vivo" a cada 60 s
kill -9 "$SP"; sleep 2
"$PUMPKIN_BIN" < console.in > server2.log 2>&1 &
SP=$!
for _ in $(seq 120); do grep -q "Server is now running" server2.log && break; sleep 1; done
sleep 2
confere "depois de um Kill: avisa que nao desligou direito" grep -q "Nao desligou direito" server2.log
confere "depois de um Kill: diz desde quando ficou fora" grep -q "Fora do ar desde" server2.log
fim
