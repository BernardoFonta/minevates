# Pumpkin do Minevates

O binário `pumpkin` do painel é o commit `5a392a8e4` do Pumpkin com estes
patches, em ordem (veja a seção "Binário do servidor" do
`plugins-patch/LEIA-ANTES-DE-ATUALIZAR.md`).

Para gerar de novo, num Mac com `zig` (brew) e `cargo-zigbuild`:

    git clone https://github.com/Pumpkin-MC/Pumpkin && cd Pumpkin
    git checkout -b minevates 5a392a8e4
    git am ../minevates/pumpkin-patch/*.patch
    rustup target add x86_64-unknown-linux-gnu
    cargo zigbuild --release --target x86_64-unknown-linux-gnu.2.31 -p pumpkin

O binário sai em `target/x86_64-unknown-linux-gnu/release/pumpkin` (cerca de
25 minutos). O de 13/12/2026 com os patches 0001 a 0022 tem sha256
`b46d8878fdb637ef758b9579dfdcea56b48c9ac18d19454736ce9413659872b1`: 0017 não manda
partícula que precisa de dados sem os dados (as do eyeblossom e do creaking derrubavam
o cliente com "Failed to decode packet level_particles"), 0018 shulker não some quando
ninguém está perto (as End Cities ficavam vazias), 0019 e 0022 encantam o loot dos baús
(`enchant_with_levels` e `enchant_randomly`, com a mesma escolha de encantamentos do
jogo oficial), 0020 a mesa de encantamento volta a dar mais de um encantamento como no
jogo oficial, 0021 barco pega mobs que encostam nele. O de 12/12/2026 com os patches
0001 a 0016 tem sha256
`e23247b2ef6ec4dcda1d34cde7b9a1bb516679ba043d26320197406003d1f394`: 0015 faz escorrer
a água e a lava que a geração deixou paradas ao lado de ar (cavernas, ravinas), na
primeira vez que cada chunk carrega; 0016 não deixa fluido atravessar face cheia (escada
ou laje com água segura o lado fechado). O anterior, com 0001 a 0014, tinha sha256
`834642bc25a2d1895c4b25258ea361d16528a77d1e7e891c009d5a38f5b49e4f`: 0013 cancela o clique
numa entidade que sumiu enquanto os plugins tratavam o clique (antes, panic "entity not found"
derrubava o servidor, como em 10/12 e às 13h17 de 12/12), 0014 manda de novo a barra de XP
depois de trocar de mundo (parecia que o XP sumia no portal). 0011 mostra
a boia da vara de pesca, 0012 grava a lista de portais no salvamento automático
e relê os chunks perto do destino antes de procurar (portal duplicado depois de
um Kill). O de 10h12 (0001 a 0010) tinha
`e841b837a00f65ba45f5e17454b2037812a5010e2b4c1596c49645544230b05f`. O
anterior (0001 a 0003), `67e7f2cb03f793b30a66b92a1130305eed5c4123f907478a960755547cb56a12`,
ficou no painel como `pumpkin.bak-12-12`.
