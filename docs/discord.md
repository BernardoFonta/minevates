# Discord do Minevates (servidor TI do Vale)

Configurado em 12/12/2026. Tudo é manual por enquanto: a ligação automática entre o jogo e o Discord está em "Depois" no fim deste arquivo.

## Como está montado

Cargos:

- `minivates`: quem joga. A pessoa pega sozinha, reagindo com ⛏️ na mensagem "Minevates" do Carl-bot no #cargos. Se tirar a reação, perde o cargo.
- `clãs-minivates`: quem está em algum clã. Dado à mão pela administração.

Categoria `⛏️ Minivates` (privada, só para o cargo `minivates`, os bots e os admins):

- ⛏️｜central, 🧪｜beta-minevates, 💡｜sugestões, 📜｜changelog.
- 🛡️｜clãs: canal de pedido. O tópico e a primeira mensagem do canal explicam como pedir: tag do clã e nick no jogo.

Categoria `⚔️ Clãs Minivates` (privada, só para admins e bots, fica no fim da lista):

- 📌｜mural-dos-clãs: quem tem `clãs-minivates` lê e reage, mas não escreve. É onde você manda os recados para os clãs.
- Um canal de texto e um de voz para cada clã, que só o líder e as pessoas que ele adicionar enxergam.

O cargo Bots está liberado nas duas categorias, para a ponte do DiscordLink continuar lendo e escrevendo.

## O que você faz quando alguém pede no #clãs

1. Confira no jogo se a pessoa está mesmo no clã. No console: `clans list` mostra os clãs; dentro do jogo, `/clan` mostra os membros.
2. Dê o cargo: clique no nome da pessoa, em "+" na parte de cargos e escolha `clãs-minivates`. Com isso, ela passa a ver o #mural-dos-clãs.

Quem sai de todos os clãs perde o cargo do mesmo jeito: clique no nome e tire o `clãs-minivates`.

## Quando um clã novo pede canais

Só o líder recebe acesso. Ele mesmo libera os membros do clã depois.

1. No "+" da categoria `⚔️ Clãs Minivates`, crie um canal de texto com o nome do clã, no mesmo padrão dos outros (ex.: `🏰｜clã-abc`). Deixe "Canal privado" desligado: ele herda a categoria privada.
2. Crie também um canal de voz com o mesmo nome.
3. Em cada um dos dois: Editar canal, Permissões, "Adicionar membros ou cargos" e escolha o líder (pelo nome de usuário, não por cargo).
4. Ainda em Permissões, em "Permissões avançadas", clique no líder e marque ✓ em:
   - nos dois canais: Ver canal e Gerenciar permissões;
   - no de texto: Gerenciar mensagens;
   - no de voz: Mover membros e Silenciar membros.
5. Salve.

Quando a liderança mudar, troque o líder nas permissões dos dois canais. Quando o clã acabar, apague os dois canais.

## O que o líder faz (pode copiar e mandar para ele)

Para liberar alguém do clã nos canais:

1. Clique com o botão direito no canal do clã e escolha "Editar canal".
2. Vá em Permissões e clique em "Adicionar membros ou cargos".
3. Escolha a pessoa e clique em Pronto. Ela passa a ver o canal.
4. Faça o mesmo no canal de voz.

Para tirar alguém, abra o mesmo lugar e clique no X ao lado do nome.

O líder não consegue dar o cargo `clãs-minivates`. Quem cuida disso é a administração, pelo #clãs.

## Limites deste jeito manual

- Ninguém confere sozinho se a pessoa está no clã: o líder e você precisam conferir.
- Se alguém sair do clã no jogo, continua vendo os canais até o líder ou você tirarem.
- O líder com "Gerenciar permissões" pode dar acesso a qualquer membro do servidor, não só aos do clã.

## Depois: ligar com o jogo

O plugin `discordlink` já tem o token do bot, faz chamadas à API do Discord e lê um canal. O que falta:

1. Vincular contas: `/discord vincular` no jogo mostra um código, a pessoa manda `!vincular CÓDIGO` no canal que o bot lê, e o plugin guarda qual jogador é qual usuário do Discord.
2. Entrar ou sair de um clã no jogo dá ou tira o acesso no Discord (cargo `clãs-minivates` e o canal do clã).
3. Criar um clã no jogo cria os dois canais com o líder.
4. O bot precisa das permissões Gerenciar cargos e Gerenciar canais, e o cargo dele tem que ficar acima de `clãs-minivates`.
5. Ver se o `discordlink` consegue ler os dados do plugin `clans` ou se os dois precisam conversar de outro jeito.
