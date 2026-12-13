#!/bin/bash
# Roda todos os testes com bots, um depois do outro, e diz quais falharam.
#   PUMPKIN_BIN=<binario do Pumpkin para o Mac> tests/bots/todos.sh [teste...]
cd "$(dirname "$0")" || exit 2
: "${PUMPKIN_BIN:?defina PUMPKIN_BIN com o binario do Pumpkin para o Mac}"
TESTES=("$@"); [ ${#TESTES[@]} -gt 0 ] || TESTES=($(ls *.sh | grep -v '^lib.sh$\|^todos.sh$' | sed 's/\.sh$//'))
RUINS=()
for t in "${TESTES[@]}"; do
  echo "== $t"; ./"$t".sh || RUINS+=("$t")
done
echo; [ ${#RUINS[@]} -eq 0 ] && echo "Todos os ${#TESTES[@]} testes passaram." || { echo "Falharam: ${RUINS[*]}"; exit 1; }
