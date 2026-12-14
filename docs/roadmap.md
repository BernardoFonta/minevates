# Roadmap do Minevates

Verificação feita em 13/12/2026, com o servidor na build 0001–0022 (Pumpkin 0.2.2+26.3) e os 13 plugins atuais.

## Como o servidor está

- Tudo no ar desde o reinício das 07:23 de 13/12: 13 plugins carregados sem erro, o que está no painel bate com `plugins-patch/` e com os hashes de `server/plugins/PLUGINS.txt`.
- Disco: 1,8 GB de 40 GB. Memória: 0,4 GB de 8 GB.
- Logs de 10 a 13/12 (36 arquivos): os únicos erros são as duas quedas por "entity not found" (12/12 13:17 e 21:32), corrigidas pelo patch 0013 que entrou hoje. O lag ("Can't keep up") ficou quase todo no dia 11 (139 de 145 avisos, 18 acima de 5 s), dia da construção da arena; nos dias 12 e 13 quase não aparece.
- Backups: diário às 4h, limite de 5, os 5 ocupados e nenhum travado. O próximo backup apaga o mais antigo ("Inicial - config e plugins"), depois "Antes da construcao do spawn". Todos ficam no mesmo host.

## Feito em 13/12

- Shulkers recolocados nas 9 End Cities visitadas (conferido no jogo).
- Painel limpo: `pumpkin.bak-12-12`, os `.bak` de plugins de 10 e 11/12 e os `.oficial-0.10.1.bak`. Ficaram `crash-reports/` e `plugins/cache/`, por decisão sua.
- LEIA do painel atualizado; `/clantutorial`, `/terrenos` e o tutorial do `/motd` falam do `/trust clan`.
- Backup de 13/12 travado (não sai na rotação).
- PRs abertas no Pumpkin oficial (shulkers e mesa de encantamento).
- `tools/painel.py`: deploy pela API (sobe como `.novo`, confere o sha256, guarda o anterior como `.bak-<data>`, reinicia só sem jogadores) e `voltar` para desfazer.
- Backup semanal no note (Debian, sempre ligado): timer do systemd `minevates-backup.timer`, todo domingo 06:17, guarda os 4 mais novos em `~/Minevates-backups` do note. Unidades em `tools/note/`.
- `/admin` (basics): continua no survival, invisível (tab e mundo), sem dano e sem fome; `/admin` de novo desliga. Testado com bots.
- Aviso no Discord da administração quando o servidor liga (eventos): diz quanto tempo ficou fora e se o desligamento anterior não aconteceu direito (Kill, travou). Testado com `kill -9`.

## Feito em 13 e 14/12

- Loja: 70 itens de construção e decoração, e o servidor passou a comprar minérios e drops de mob com limite diário (`docs/loja-debate.md`, `docs/loja-venda.md`).
- Relâmpagos automáticos ligados.
- Pumpkin 0001–0032 no ar desde 14/12: cama desocupa, neve dropa, vidro e folhas não sufocam, defumador e alto-forno rápidos, XP da redstone, limite de spawn e entidades fora da vista vão para o disco.
- `/ranking` (horas, kills, mortes, blocos) no basics e limite de cruzamento de animais no claims.
- Repositório aberto para contribuições: `CONTRIBUTING.md`, modelos de issue e PR, CI, `main` protegida.

## O que falta

Tudo o que falta (bugs, melhorias, ideias e decisões pendentes) está nas
[issues](https://github.com/mateusrovedaa/minevates/issues). Ideia nova também
vira issue.
