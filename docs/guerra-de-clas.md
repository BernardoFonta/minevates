# Guerra de clãs na arena (semanal)

Rascunho de 11/12/2026. É o evento semanal previsto em docs/eventos.md.

## Ideia

Toda sexta-feira os clãs se enfrentam numa arena. Durante a semana, cada clã se inscreve pagando uma taxa tirada do caixa do clã. A soma das taxas vira o prêmio, dividido entre os primeiros colocados. Ninguém perde base nem construção.

## Decidido

- Arena fixa, com PvP ligado só dentro dela.
- Inscrição durante a semana, paga com o caixa do clã.
- Cada clã luta com a própria armadura e os próprios equipamentos. Nada de kit igual: o equipamento faz parte da disputa.
- No máximo 6 membros de cada clã por guerra.
- O prêmio é o total das inscrições, dividido conforme o número de clãs inscritos.
- Inscrição começa em 200 pilas e sobe com o tempo. O valor fica configurável, para os admins ajustarem sem mexer no código.
- Quando há mais de 6 membros online, o líder escolhe quem luta.
- Não há mínimo de lutadores: um clã pode entrar com 2 contra 6, por conta e risco.
- O clã vencedor ganha prêmios extras além das pilas (quais, a definir).
- A arena será construída pela equipe.

## Proposta (a confirmar)

### Caixa do clã (mudança no plugin `clans`)

- `/clan caixa`: mostra o saldo.
- `/clan caixa depositar <valor>`: qualquer membro deposita.
- `/clan caixa sacar <valor>`: só o líder saca.
- O caixa também recebe os prêmios da guerra.

### Inscrição (módulo novo no `eventos`)

- `/guerra inscrever`: líder ou oficial inscreve o clã. A taxa sai do caixa.
- `/guerra inscritos`: mostra a lista de clãs inscritos.
- `/guerra sair`: desfaz a inscrição até 1 hora antes, com a taxa devolvida ao caixa.
- Avisos no Discord: inscrições abertas, lista de clãs inscritos e chamada no dia.

### Sexta à noite

1. Na hora marcada, até 6 membros online de cada clã inscrito são levados para a arena, cada clã para o seu ponto de início. Se houver mais de 6 online, o líder escolhe quem vai, por exemplo com `/guerra escalar <nick>` antes da hora, até 6 nomes. Sem escala feita, vão os 6 primeiros que estiverem online.
2. Contagem regressiva, depois luta. Morreu, sai da rodada e vai para a arquibancada.
3. Vence o último clã com alguém vivo.
4. Formato conforme o número de clãs:
   - 2 clãs: melhor de 3 rodadas.
   - 3 ou 4 clãs: todos contra todos ao mesmo tempo.
   - 5 ou mais: a decidir (chaves eliminatórias ou várias lutas).

### Itens na morte

Como cada um luta com o próprio equipamento, o túmulo fica desligado na arena e ninguém perde itens ao morrer: o inventário fica com o jogador. O custo da luta é o desgaste do equipamento. Isso evita que o clã vencedor saqueie o perdedor e torne a semana seguinte injusta.

### Prêmio

| Clãs inscritos | 1º | 2º | 3º | Fica com o servidor |
|---|---|---|---|---|
| 1 | cancelado, a taxa volta ao caixa | | | |
| 2 | 90% | – | – | 10% |
| 3 ou 4 | 60% | 30% | – | 10% |
| 5 ou mais | 50% | 25% | 15% | 10% |

Os 10% do servidor tiram dinheiro de circulação (docs/economia.md). O prêmio vai para o caixa do clã.

### Regras contra abuso

- Só entra quem já era do clã antes das inscrições fecharem, para impedir que um clã traga reforço de última hora.
- Quem sai do jogo durante a luta conta como morto.
- Na arena não funcionam teleporte, `/back`, `/home` nem `/spawn`. O combat tag já bloqueia teleportes depois de golpes.
- Só jogadores no modo sobrevivência.

## Em aberto

1. Horário da sexta (20h?) e até quando vão as inscrições.
2. Quais prêmios extras o vencedor ganha. Opções: tag de campeão da semana no nome até a próxima guerra, um item raro para cada lutador, um warp ou bandeira do clã no spawn.
3. Formato com 5 ou mais clãs.
4. Onde fica a arena. Ela precisa de pontos de início para até 6 clãs e de uma arquibancada para quem morre.

## Fases

1. Caixa do clã e inscrições com taxa, mais os avisos no Discord. Já movimenta a economia.
2. Construção da arena, com PvP só nela.
3. Luta automatizada: teleporte, contagem, eliminação, vencedor e prêmio.
