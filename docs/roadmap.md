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

## Agora

1. **Tirar a promoção da esmeralda** às 14:48 de 13/12 (agendado nesta sessão).
2. **Criar a chave da API do painel**: no note, em `~/.config/minevates/painel.env` (backup semanal); no Mac, no Keychain (deploy).
3. **Criar o webhook do canal da administração** no Discord e pôr em `discord-webhook-admin` no `plugins/data/eventos/config.toml` do painel.
4. **Reiniciar** para entrar o `basics` com `/admin` e o `eventos` com o aviso (estão como `.novo` no painel). No mesmo reinício, tirar `admin = "vanish"` dos atalhos do `basics/config.toml` do painel.

## Próximo (2 a 3 semanas)

1. **Migrar para a 26.4.** O Pumpkin 0.3.0+26.4 já saiu, e o servidor só aceita cliente 26.3. Quem atualizar o Minecraft não entra.
   - Os 13 plugins já estão portados e testados localmente (branch `migracao-26.4`, guia `plugins/MIGRACAO-0.2.md`). As mudanças de hoje (`/admin`, aviso de queda) também precisam ir para lá.
   - Falta: portar os nossos patches que a 26.4 ainda não tem, liberar `allowed_permissions` no `pumpkin.toml` do painel, testar uma cópia do mundo real na 26.4 e apontar o `Cargo.toml` para a tag oficial.
2. **Testar o meteorito novo** do `eventos` (commit a07fd43); ele já vai junto no `eventos.wasm.novo`.

## Bugs conhecidos, ainda abertos

Ordem pela importância para quem joga.

| Bug | Onde está | Situação |
|---|---|---|
| Dragão some e volta com a vida cheia a cada 1–3 min | Pumpkin, `dragon_fight.rs` | Causa achada; sem patch, por decisão sua |
| Poção de dano e lobos ignoram o `/pvp` desligado | plugin `clans` (só flecha e tridente são ligados a quem atirou) | Adiado, por decisão sua |
| `stop` às vezes trava em "Starting save." e precisa de Kill | Pumpkin | O Kill não perde mais os portais (patch 0012), mas a trava continua |
| Mapas do tesouro dos baús não fazem nada | Pumpkin (16 itens `*_map` sem tratamento) | Ofereci PR, sem resposta |
| Livro de receitas preenche pela metade, sem receita fantasma | Pumpkin, `place_recipe.rs` | Aberto |
| Cristal do End quebra sem som | Pumpkin | Aberto |
| Portais extras grudados no portal do Nether em 33,52,52 | Mundo | Causa não achada; portais novos já não duplicam |
| Lag de 30 s quando um jogador novo entrou pela primeira vez (RafaEdu, 11/12) | Desconhecido | Não repetiu; ficar de olho |
| Terrenos encostados na região do spawn | plugin `claims` (ignora regiões) | Só acompanhando, por decisão sua |
| Aldeões do vitinzada_ não colhem | Os 6 estão sem profissão (sem composteira ao alcance). O terreno não atrapalha (testado) | Orientar o jogador |

## Melhorias que ainda não existem

Do mais simples ao mais trabalhoso.

1. **Mercado entre jogadores** (plugin `market` da coleção). É o principal escoadouro de pilas que falta, já desenhado em `docs/economia.md`.
2. **Clans pagos e custo de warp**, também em `docs/economia.md`. São só configuração.
3. **Discord automático para clans**: vincular conta do jogo ao Discord e dar ou tirar o cargo e o canal do clan sozinho (`docs/discord.md`, seção "Depois").
4. **Taxa de inscrição na arena semanal**, com o prêmio vindo das inscrições (`docs/eventos.md`).
5. **Painel de status**: jogadores online, TPS e último evento num canal do Discord ou numa página.
