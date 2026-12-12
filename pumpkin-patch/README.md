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
25 minutos). O instalado às 10h12 de 12/12/2026 (patches 0001 a 0010) tem
sha256 `e841b837a00f65ba45f5e17454b2037812a5010e2b4c1596c49645544230b05f`. O
anterior (0001 a 0003), `67e7f2cb03f793b30a66b92a1130305eed5c4123f907478a960755547cb56a12`,
ficou no painel como `pumpkin.bak-12-12`.
