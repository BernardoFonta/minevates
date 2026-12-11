# Minevates

Servidor de Minecraft for fun do DATI (dati.dev.br), com apoio da End Hosting.
Roda Pumpkin 0.2.2 (Minecraft Java 26.3) no painel da End Hosting, não neste
repositório: aqui fica só a configuração, para versionar e reconstruir.

- `server/`: cópia da configuração do servidor, nos mesmos caminhos do painel.
  `server/plugins/PLUGINS.txt` lista os plugins instalados e seus sha256.
- `plugins-patch/`: os dois plugins modificados (`basics` e `clans`), o patch e
  o aviso `LEIA-ANTES-DE-ATUALIZAR.md`.
- `logo/`: logo e ícone, gerados por `logo/gen.py`.

## O que não está aqui

Mundo, logs, contas de login (`accounts.json`, com hashes de senha), dados de
jogadores, terrenos, clans, túmulos, registro de blocos, `data/` do Pumpkin
(chave de identidade, ops, cache de usuários) e o binário `pumpkin`. Isso é
estado do jogo ou segredo; a cópia fica nos backups diários do painel.

## Atualizar esta cópia

A configuração vale a do painel. Depois de mudar algo lá, traga de novo os
arquivos de `server/` e faça commit.
