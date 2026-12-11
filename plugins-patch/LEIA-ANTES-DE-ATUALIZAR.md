# Minevates: plugins modificados (leia antes de atualizar)

Três plugins do servidor NÃO são os oficiais: `basics`, `clans` e `graves`. Os três são
a versão 0.10.1 da coleção https://github.com/artmasster/pumpkin-plugins com
alterações nossas, todas marcadas no código com `MINEVATES PATCH`. Um terceiro,
`oldpvp`, é nosso por inteiro. O código de todos está na pasta `plugins/` do
repositório do Minevates: o commit `758fd35` é a coleção oficial sem mudanças, e
os commits seguintes são as nossas alterações.

## O que muda

- `clans`: o líder escolhe a cor da tag com `/clan color <cor>` (ou `/clan cor`).
  Sem cor, o comando lista as opções. A cor fica gravada em `clans.json`,
  campo `color` de cada clan. Preto e cinza-escuro ficaram de fora porque
  não dá para ler no chat.
- `basics`: mostra a tag do clan no chat público, na cor escolhida (verde-água
  se o clan não escolheu). O `chat-format` em `plugins/data/basics/config.toml`
  usa a variável `{clan}`, que vira `[TAG] ` para quem está em um clan e fica
  vazia para quem não está.
- `basics`: limite diário de venda por item no `/sell`. A seção `[limits]` do
  `plugins/data/basics/worth.toml` diz quanto cada jogador vende por dia
  (hoje: 16 lingotes de ouro). O dia vira à meia-noite de Brasília. O
  `basics` oficial ignora essa seção, ou seja, sem o patch o ouro passa a ser
  vendido sem limite: tire o ouro do `worth.toml` se voltar ao oficial.
- `oldpvp`: tira a recarga do ataque (PvP como antes da 1.9). A cada meio
  segundo, aumenta a velocidade de ataque da arma ou ferramenta na mão do
  jogador. A mudança fica gravada no item: se o plugin for removido, os itens
  já alterados continuam sem recarga. Por isso, para desligar, use
  `/pvpantigo desligar` (admin, também no console) em vez de remover o plugin:
  desligado, ele devolve os valores normais às armas no inventário de quem
  está online. `/pvpantigo ligar` volta. O estado fica em
  `plugins/data/oldpvp/config.toml` (`ligado = true`) e vale após reiniciar.
  O plugin precisa de `fs.read.data` e `fs.write.data` no `pumpkin.toml`.

- `basics`: nome da moeda. `currency-format = "{n} pilas"` no `config.toml`
  mostra o dinheiro como `70 pilas`. O `basics` oficial ignora essa chave e
  volta a mostrar `currency-symbol` (`$70`).
- `basics`: todas as mensagens em português, no lugar do inglês, em `lang.rs`.
  Os nomes dos comandos continuam os mesmos.
  Numa versão nova, reaplique ou traduza de novo.
- Tradução: as mensagens em inglês de basics, blocklog, claims, clans, graves,
  login, perms, regions, rewards e skins foram trocadas por português (sem
  acento). Os nomes dos comandos, subcomandos, flags e permissões ficaram iguais,
  porque a página de ajuda já foi publicada. Os `.wasm` estão nesta pasta como
  `<plugin>-0.10.1-minevates.wasm`, e os originais ficam no servidor como
  `<plugin>.wasm.oficial-0.10.1.bak`.
- `basics`: os atalhos de `[aliases]` (como `/tutorial`) também são registrados
  como comandos, para o jogo não pintá-los de vermelho enquanto o jogador
  digita. Um atalho novo só aparece assim depois de reiniciar.
- `basics`: a venda pela loja (`/shop`, clique direito) respeita o mesmo limite
  diário de `worth.toml [limits]` que o `/sell`; os dois somam no mesmo contador.
  Com o `basics` oficial, não ponha `sell` no ouro do `shop.toml`, ou a loja
  compra ouro sem limite.
- Combate (`basics` e `clans`): um golpe de jogador em jogador marca os dois por
  15 s (`combat-tag-seconds` no `config.toml` do basics; no clans é fixo). Nesse
  tempo nenhum teleporte do basics (`/spawn`, `/home`, `/warp`, `/tpa`, `/back`,
  `/rtp`) nem o `/clan home` funciona, e um teleporte que estava esperando é
  cancelado. Morrer tira a marca. Admins com `basics:bypass.combat` passam.
- `oldpvp`: além de tirar a espera do golpe, deixa o machado com o dano da 1.8
  (1 a menos que a espada do mesmo material), senão ele bateria mais forte que
  a espada sem custo nenhum.
- `basics`: sem dano de queda durante o `/rtp` e nos 5 s depois. O `/rtp`
  solta o jogador do alto enquanto o chunk carrega, e só ficar invulnerável não
  bastava.
- `graves`: abre o túmulo 1 segundo depois do clique, não no tick seguinte.
  Motivo: abrir o túmulo apaga as entidades dele, e o Pumpkin 0.2.2 trava o
  servidor inteiro ("entity not found", em `pumpkin-wasm-host-v0_1`
  `events/player.rs`) se outro plugin (claims, login) ainda estiver tratando o
  mesmo clique. Derrubou o servidor em 10/12/2026. Antes de voltar ao `graves`
  oficial, veja se o Pumpkin novo corrigiu isso.

O `basics` oficial não pergunta ao `clans` qual é a tag, e o `clans` oficial
não tem cor de tag.

Arquivos nesta pasta:

- `basics-0.10.1-minevates.wasm`
  sha256 `aa5c22368b3abd3a9c70f409df0931d77b4f634645bf4e41615c0f792660a059`
- `clans-0.10.1-minevates.wasm`
  sha256 `0c1d4bdfcb62fc474f46190707906fa4beae3cdf8420e0d765cf0f120293162d`

- `graves-0.10.1-minevates.wasm`
  sha256 `da210d965b8a8e68e374aa40ee5dd10781c7f7d1c84243dcf1e42da17042608a`
- `oldpvp-minevates.wasm`
  sha256 `35929bf63fe8cdecc83179a324c9d46aba07d8e0f8ec1a7d93c95aede0768f7a`

Os originais estão na pasta `plugins/` do servidor como
`basics.wasm.oficial-0.10.1.bak`, `clans.wasm.oficial-0.10.1.bak` e
`graves.wasm.oficial-0.10.1.bak`.

## Ao atualizar a coleção

1. Veja se a versão nova já faz isso sozinha (tag do clan no chat, cor da tag).
   Se fizer, use os oficiais e troque `{clan}` no `chat-format` pelo que a
   versão nova pedir.
2. Se não, leve as nossas alterações para a versão nova e compile. Na raiz do
   repositório do Minevates:

       git diff 758fd35 HEAD -- plugins > /tmp/minevates.patch   # nossas alterações
       # troque o conteúdo de plugins/ pelo da versão nova (sem a pasta .git)
       git add -A plugins && git commit -m "vendor: pumpkin-plugins <versão nova>"
       git apply --3way /tmp/minevates.patch
       cd plugins
       rustup target add wasm32-wasip2
       cargo test -p clans -p basics -p graves -p oldpvp
       cargo build --release --target wasm32-wasip2 -p basics -p clans -p graves -p oldpvp
       # resultado: plugins/target/wasm32-wasip2/release/{basics,clans,graves,oldpvp}.wasm

   Depois do commit, troque `758fd35` neste texto pelo hash do novo commit
   "vendor".

3. Atualize sempre `basics` e `clans` juntos. O `oldpvp` só depende da API de
   plugins do Pumpkin: recompile se uma versão nova do Pumpkin não carregá-lo.
4. Se voltar ao `basics` oficial, tire `{clan}` do `chat-format`, senão o
   texto `{clan}` aparece literalmente no chat. Se voltar ao `clans` oficial,
   as cores escolhidas são ignoradas (o campo `color` em `clans.json` sobra,
   sem efeito).

Uma cópia deste aviso fica na raiz do servidor, em `LEIA-ANTES-DE-ATUALIZAR.txt`.
