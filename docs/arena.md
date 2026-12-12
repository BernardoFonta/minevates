# Arena da guerra de clãs

Rascunho de 11/12/2026. Ver docs/guerra-de-clas.md para as regras da guerra.

## Conceito

Um coliseu romano tomado por uma fortaleza do Nether, com um andar de interior gaúcho no meio: campo, mato, sanga e açude.

- Por fora e na estrutura, coliseu: arcos, colunas, arquibancada em anel.
- Nas bases e nos detalhes, fortaleza do Nether: tijolo do Nether, basalto, negra-pedra, correntes, lanternas de alma e lava.
- No andar do meio, o interior do RS: grama, árvores, cercas de madeira, porteira, galpão, sanga e açude.

## Onde está

Construída em 11/12/2026 no céu, centro em x 300, z -300 (cantos 270,-330 e 330,-270), do y 199 ao 228. Gerador: `tools/arena.py`.

Regiões no plugin `regions`: `arena` (y 190 a 226: build negado, PvP liberado, entrada negada, sem explosão, fogo e mobs) e `arena-arquibancada` (y 227 a 240: build e PvP negados).

## Dimensões

- Área interna de cerca de 45 × 45 blocos, num anel externo de uns 55 × 55.
- Altura interna de cerca de 24 blocos, em 3 andares e com teto fechado.
- Serve para até uns 24 lutadores (4 clãs com 6), apertando um pouco com mais clãs.

## Andares

### 1. Fosso (térreo, Nether)

- Piso de negra-pedra e areia de almas em faixas: a areia deixa quem passa mais lento.
- Pilares grossos de tijolo do Nether para se esconder.
- Dois rios de lava estreitos cruzando o fosso, com pontes de basalto. Quem cai perde tudo: a lava queima os itens.
- Poucas entradas para o andar de cima: escadas de mão, correntes e uma rampa.

### 2. Campanha (meio, interior gaúcho)

- Piso de grama com caminhos de terra batida.
- Árvores de vários tamanhos, que dão cobertura e linhas de visão quebradas.
- Uma sanga (riacho) atravessando de ponta a ponta. A água desacelera e não mata.
- Um açude raso num canto, com taboas e vitórias-régias.
- Cercas de madeira e uma porteira, que fazem corredores e gargalos.
- Um galpão de madeira aberto dos lados, com fardos de feno. É ponto de emboscada.
- Buracos no piso dão vista para o fosso: dá para atirar de cima, e quem cai vai parar lá embaixo.

### 3. Muralha (topo, coliseu)

- Passarelas de pedra lisa e arenito em anel, com colunas de quartzo e arcos.
- Pontes ligando a muralha à plataforma central.
- Plataforma central elevada, sem cobertura: boa para arqueiro, mas exposta de todos os lados.
- Estandartes nas cores dos clãs.

### Nichos de início

- 8 nichos fechados no anel, um por clã, à mesma distância do centro e em andares alternados (4 no fosso, 4 na campanha), para que ninguém comece em vantagem fixa.
- Abertos pelos admins na hora, ou pelo plugin quando a fase 3 existir.

### Arquibancada

- Acima da muralha, atrás de vidro, sem acesso à luta. Serve para quem morreu e para quem está assistindo.
- Entrada pelo lado de fora, liberada para todos.

## Proteção (plugin `regions`, região `arena`)

- `build` negado: ninguém quebra nem coloca blocos.
- `pvp` liberado.
- `explosions` e `fire-spread` negados.
- `mob-spawning` negado.
- `entry` negado fora da guerra.
- No `graves`, os cantos da arena em `sem-tumulo`.

A confirmar no código: se `build` negado também bloqueia baldes e pérolas do End.

## Acesso

- `/warp arena` só para os escalados dos clãs inscritos, na hora da guerra. O plugin de clãs dá a permissão `basics:warp.arena` e tira depois (fase 3). Até lá, os admins levam os lutadores com teleporte.
- A arquibancada fica aberta a todos por uma entrada própria.

## Construção

1. Escolher o lugar: longe dos terrenos, a uns 300 a 500 blocos do spawn.
2. Estrutura pelo console (`/fill`): casca, andares, fosso, rios de lava, sanga, nichos e arquibancada.
3. Decoração: árvores, galpão, cercas, açude, estandartes, correntes e luzes.
4. Região `arena` com as proteções, e cantos no `sem-tumulo` do graves.
5. Teste com poucos jogadores antes da primeira sexta.

## Visita aberta (temporária, desde 12/12/2026)

A arena foi aberta para a galera validar. O que mudou no servidor:

- `rg flag arena entry allow` (antes: deny)
- `rg flag arena pvp deny` (antes: allow)
- warp `arena` em 312.5 209 -299.5, no caminho da Campanha, olhando para o centro

Quem morre lá dentro ainda gera túmulo, porque o `sem-tumulo` do graves não está no ar.

Para voltar ao normal, pelo console:

```
delwarp arena
rg flag arena entry deny
rg flag arena pvp allow
save-all
```

O warp `arquibancada` fica.
