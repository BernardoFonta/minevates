# Minevates: plugins modificados (leia antes de atualizar)

Dois plugins do servidor NÃO são os oficiais: `basics` e `clans`. Os dois são
a versão 0.10.1 da coleção https://github.com/artmasster/pumpkin-plugins com
alterações nossas, todas marcadas no código com `MINEVATES PATCH`.

## O que muda

- `clans`: o líder escolhe a cor da tag com `/clan color <cor>` (ou `/clan cor`).
  Sem cor, o comando lista as opções. A cor fica gravada em `clans.json`,
  campo `color` de cada clan. Preto e cinza-escuro ficaram de fora porque
  não dá para ler no chat.
- `basics`: mostra a tag do clan no chat público, na cor escolhida (verde-água
  se o clan não escolheu). O `chat-format` em `plugins/data/basics/config.toml`
  usa a variável `{clan}`, que vira `[TAG] ` para quem está em um clan e fica
  vazia para quem não está.

O `basics` oficial não pergunta ao `clans` qual é a tag, e o `clans` oficial
não tem cor de tag.

Arquivos nesta pasta:

- `minevates-clans.patch`: todas as alterações (basics e clans).
- `basics-0.10.1-minevates.wasm`
  sha256 `5667c11684aac77f43053e892db373f72886e594601ed0c62323f706e88e76f9`
- `clans-0.10.1-minevates.wasm`
  sha256 `8475fff2fcc62cbc1043e2606bd768464f61885ff29cea449ca5d7fa95ca3bf1`

Os originais estão na pasta `plugins/` do servidor como
`basics.wasm.oficial-0.10.1.bak` e `clans.wasm.oficial-0.10.1.bak`.

## Ao atualizar a coleção

1. Veja se a versão nova já faz isso sozinha (tag do clan no chat, cor da tag).
   Se fizer, use os oficiais e troque `{clan}` no `chat-format` pelo que a
   versão nova pedir.
2. Se não, reaplique o patch no código da versão nova e compile:

       git clone https://github.com/artmasster/pumpkin-plugins && cd pumpkin-plugins
       git checkout <versão nova>
       git apply minevates-clans.patch
       rustup target add wasm32-wasip2
       cargo test -p clans
       cargo build --release --target wasm32-wasip2 -p basics -p clans
       # resultado: target/wasm32-wasip2/release/basics.wasm e clans.wasm

3. Atualize sempre os dois juntos.
4. Se voltar ao `basics` oficial, tire `{clan}` do `chat-format`, senão o
   texto `{clan}` aparece literalmente no chat. Se voltar ao `clans` oficial,
   as cores escolhidas são ignoradas (o campo `color` em `clans.json` sobra,
   sem efeito).

Uma cópia deste aviso fica na raiz do servidor, em `LEIA-ANTES-DE-ATUALIZAR.txt`.
