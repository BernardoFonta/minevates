//! Eventos (Minevates): eventos relampago sorteados e eventos agendados, com avisos no jogo e no
//! Discord. Esta parte nao conhece o servidor: configuracao, agenda, sorteio, desafios e placar,
//! tudo testavel com `cargo test -p eventos`. A ligacao com o Pumpkin fica em `plugin.rs`.
use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};

#[path = "../../common/src/names.rs"]
pub mod names;

// ---- tipos de evento -----------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Tipo {
    CorridaChat,
    FebreMinerio,
    DropDuplo,
}

impl Tipo {
    pub const TODOS: [Tipo; 3] = [Tipo::CorridaChat, Tipo::FebreMinerio, Tipo::DropDuplo];

    pub fn id(self) -> &'static str {
        match self {
            Tipo::CorridaChat => "corrida-chat",
            Tipo::FebreMinerio => "febre-minerio",
            Tipo::DropDuplo => "drop-duplo",
        }
    }

    pub fn nome(self) -> &'static str {
        match self {
            Tipo::CorridaChat => "Corrida do chat",
            Tipo::FebreMinerio => "Febre do minerio",
            Tipo::DropDuplo => "Drop em dobro",
        }
    }

    pub fn de(id: &str) -> Option<Tipo> {
        Tipo::TODOS.into_iter().find(|t| t.id() == id)
    }
}

// ---- configuracao --------------------------------------------------------------------------

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(default, rename_all = "kebab-case")]
pub struct EventoCfg {
    /// Entra no sorteio dos relampagos.
    pub sorteio: bool,
    /// Quantas cartas no baralho do sorteio (2 = aparece duas vezes mais).
    pub peso: u32,
    pub min_jogadores: u32,
    pub duracao_min: u32,
    /// Pilas por colocacao: o primeiro valor e do 1o lugar.
    pub premios: Vec<f64>,
}

impl Default for EventoCfg {
    fn default() -> Self {
        Self { sorteio: true, peso: 1, min_jogadores: 2, duracao_min: 10, premios: vec![50.0, 30.0, 20.0] }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "kebab-case")]
pub struct Pergunta {
    pub pergunta: String,
    /// Respostas aceitas (sem diferenca de maiusculas, acentos e espacos).
    pub respostas: Vec<String>,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(default, rename_all = "kebab-case")]
pub struct Config {
    /// URL do webhook do canal de eventos. Segredo: so no painel, nunca no repositorio.
    pub discord_webhook: String,
    pub discord_nome: String,
    /// Fuso dos horarios da agenda e do "dia" do limite de vitorias.
    pub fuso_horas: f64,
    pub relampago_ligado: bool,
    /// Minutos entre o fim de um relampago e o proximo: [minimo, maximo], sorteado.
    pub relampago_intervalo_min: [u32; 2],
    /// Nenhum relampago comeca a menos disto de um agendado.
    pub relampago_folga_agendado_min: u32,
    /// Vitorias com premio por pessoa por dia, nos relampagos.
    pub vitorias_relampago_por_dia: u32,
    /// Admins (permissao eventos:admin) recebem premio?
    pub premiar_admin: bool,
    /// Minutos antes de um agendado em que sai aviso (jogo e Discord).
    pub avisos_min: Vec<u32>,
    /// Avisar no Discord tambem os relampagos (comecou e terminou).
    pub discord_relampago: bool,
    pub eventos: BTreeMap<String, EventoCfg>,
    /// Corrida do chat: palavras que aparecem embaralhadas.
    pub palavras: Vec<String>,
    pub perguntas: Vec<Pergunta>,
    /// Febre do minerio: um destes e sorteado (sem `deepslate_`, que conta junto).
    pub minerios: Vec<String>,
}

impl Default for Config {
    fn default() -> Self {
        let mut eventos = BTreeMap::new();
        eventos.insert(Tipo::CorridaChat.id().into(), EventoCfg { peso: 2, duracao_min: 3, premios: vec![30.0], ..EventoCfg::default() });
        eventos.insert(Tipo::FebreMinerio.id().into(), EventoCfg { duracao_min: 10, ..EventoCfg::default() });
        eventos.insert(Tipo::DropDuplo.id().into(), EventoCfg { duracao_min: 10, premios: vec![], ..EventoCfg::default() });
        let palavras = ["capivara", "diamante", "picareta", "creeper", "fornalha", "esmeralda", "bigorna", "redstone", "obsidiana", "lanterna", "compilador", "servidor", "algoritmo", "teclado", "variavel"];
        let perguntas = [
            ("Qual o nome da moeda do Minevates?", &["pila", "pilas"][..]),
            ("Que mob explode quando chega perto?", &["creeper"][..]),
            ("Quantos blocos de obsidiana, no minimo, tem um portal do Nether?", &["10", "dez"][..]),
            ("Qual minerio se usa para fazer um bloco que da sinal de energia?", &["redstone"][..]),
            ("Qual a capital do Rio Grande do Sul?", &["porto alegre"][..]),
            ("Quantos bits tem um byte?", &["8", "oito"][..]),
        ];
        Self {
            discord_webhook: String::new(),
            discord_nome: "Eventos Minevates".into(),
            fuso_horas: -3.0,
            relampago_ligado: true,
            relampago_intervalo_min: [40, 90],
            relampago_folga_agendado_min: 30,
            vitorias_relampago_por_dia: 3,
            premiar_admin: false,
            avisos_min: vec![1440, 60, 10],
            discord_relampago: false,
            eventos,
            palavras: palavras.into_iter().map(String::from).collect(),
            perguntas: perguntas.into_iter().map(|(p, r)| Pergunta { pergunta: p.into(), respostas: r.iter().map(|s| s.to_string()).collect() }).collect(),
            minerios: ["coal_ore", "iron_ore", "copper_ore", "gold_ore", "redstone_ore", "lapis_ore"].into_iter().map(String::from).collect(),
        }
    }
}

impl Config {
    /// Configuracao do evento, com os padroes para um tipo que falta no arquivo.
    pub fn evento(&self, t: Tipo) -> EventoCfg {
        self.eventos.get(t.id()).cloned().unwrap_or_default()
    }

    /// Webhook so do proprio Discord: um endereco qualquer receberia o que o servidor manda.
    pub fn webhook_ok(&self) -> bool {
        ["https://discord.com/api/webhooks/", "https://discordapp.com/api/webhooks/", "https://ptb.discord.com/api/webhooks/", "https://canary.discord.com/api/webhooks/"]
            .iter()
            .any(|p| self.discord_webhook.starts_with(p))
    }
}

// ---- agenda --------------------------------------------------------------------------------

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Default)]
#[serde(default, rename_all = "kebab-case")]
pub struct Agendado {
    pub tipo: String,
    /// domingo, segunda, terca, quarta, quinta, sexta, sabado ou todo-dia.
    pub dia: String,
    /// "HH:MM" no fuso da configuracao.
    pub hora: String,
    /// 0 = a duracao do tipo.
    pub duracao_min: u32,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Default)]
#[serde(default)]
pub struct Agenda {
    pub evento: Vec<Agendado>,
}

const DIAS: [&str; 7] = ["domingo", "segunda", "terca", "quarta", "quinta", "sexta", "sabado"];

/// Dia da semana (0 = domingo) de um dia contado desde 1970-01-01, que foi quinta.
fn dia_da_semana(dia: i64) -> usize {
    (dia + 4).rem_euclid(7) as usize
}

pub fn nome_do_dia(i: usize) -> &'static str {
    DIAS[i % 7]
}

impl Agendado {
    fn dias(&self) -> Option<Vec<usize>> {
        let d = sem_acento(&self.dia.trim().to_lowercase()).replace(['-', ' '], "");
        let d = d.strip_suffix("feira").unwrap_or(&d).to_owned();
        if d == "toda" || d == "tododia" || d == "todos" {
            return Some((0..7).collect());
        }
        DIAS.iter().position(|n| *n == d).map(|i| vec![i])
    }

    fn minuto_do_dia(&self) -> Option<i64> {
        let (h, m) = self.hora.trim().split_once(':')?;
        let (h, m): (i64, i64) = (h.parse().ok()?, m.parse().ok()?);
        ((0..24).contains(&h) && (0..60).contains(&m)).then_some(h * 60 + m)
    }

    /// O que esta errado nesta entrada, para o log.
    pub fn problema(&self) -> Option<String> {
        if Tipo::de(&self.tipo).is_none() {
            return Some(format!("tipo desconhecido '{}'", self.tipo));
        }
        if self.dias().is_none() {
            return Some(format!("dia desconhecido '{}'", self.dia));
        }
        if self.minuto_do_dia().is_none() {
            return Some(format!("hora invalida '{}' (use HH:MM)", self.hora));
        }
        None
    }

    /// Inicios (segundos Unix) desta entrada entre `de` e `ate`, em ordem.
    pub fn inicios(&self, de: u64, ate: u64, fuso_horas: f64) -> Vec<u64> {
        let (Some(dias), Some(minuto)) = (self.dias(), self.minuto_do_dia()) else { return vec![] };
        let fuso = (fuso_horas * 3600.0) as i64;
        let primeiro_dia = (de as i64 + fuso).div_euclid(86_400) - 1;
        let ultimo_dia = (ate as i64 + fuso).div_euclid(86_400) + 1;
        (primeiro_dia..=ultimo_dia)
            .filter(|d| dias.contains(&dia_da_semana(*d)))
            .map(|d| d * 86_400 + minuto * 60 - fuso)
            .filter(|t| *t >= de as i64 && *t <= ate as i64)
            .map(|t| t as u64)
            .collect()
    }
}

/// Dia local (contado desde 1970) de um instante: muda a meia-noite do fuso.
pub fn dia_local(agora: u64, fuso_horas: f64) -> i64 {
    (agora as i64 + (fuso_horas * 3600.0) as i64).div_euclid(86_400)
}

/// "sexta 20:00" de um instante, no fuso.
pub fn quando(t: u64, fuso_horas: f64) -> String {
    let local = t as i64 + (fuso_horas * 3600.0) as i64;
    let dia = local.div_euclid(86_400);
    let min = local.rem_euclid(86_400) / 60;
    format!("{} {:02}:{:02}", nome_do_dia(dia_da_semana(dia)), min / 60, min % 60)
}

/// "1h05", "12 min", "40 s".
pub fn duracao(segundos: u64) -> String {
    match segundos {
        s if s >= 3600 => format!("{}h{:02}", s / 3600, (s % 3600) / 60),
        s if s >= 60 => format!("{} min", s.div_ceil(60)),
        s => format!("{s} s"),
    }
}

/// Qual aviso mandar agora para um evento que comeca em `faltam` segundos: o menor dos avisos
/// que ja venceram. Os maiores que tambem venceram ficam como enviados, para nao chegarem tres
/// avisos de uma vez quando o servidor liga perto do horario.
pub fn aviso_devido(avisos_min: &[u32], faltam: u64) -> Option<(u32, Vec<u32>)> {
    let vencidos: Vec<u32> = avisos_min.iter().copied().filter(|m| faltam <= u64::from(*m) * 60).collect();
    let menor = *vencidos.iter().min()?;
    Some((menor, vencidos))
}

// ---- sorteio -------------------------------------------------------------------------------

/// Gerador simples (xorshift64): o bastante para sortear eventos, sem dependencia.
#[derive(Clone, Debug)]
pub struct Rng(u64);

impl Rng {
    pub fn new(semente: u64) -> Self {
        Rng(semente.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1)
    }

    pub fn sortear(&mut self) -> u64 {
        let mut x = self.0;
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.0 = x;
        x
    }

    /// Inteiro em [a, b].
    pub fn entre(&mut self, a: u64, b: u64) -> u64 {
        let (a, b) = if a <= b { (a, b) } else { (b, a) };
        a + self.sortear() % (b - a + 1)
    }

    pub fn um_de<'a, T>(&mut self, v: &'a [T]) -> Option<&'a T> {
        (!v.is_empty()).then(|| &v[self.sortear() as usize % v.len()])
    }

    pub fn embaralhar<T>(&mut self, v: &mut [T]) {
        for i in (1..v.len()).rev() {
            v.swap(i, self.sortear() as usize % (i + 1));
        }
    }
}

/// Baralho dos relampagos: todo evento sai antes de algum repetir, e a ordem muda a cada volta.
#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct Baralho {
    pub cartas: Vec<String>,
    pub ultimo: Option<String>,
}

impl Baralho {
    /// Tira a primeira carta que pode sair agora (`pode`). Cartas que nao podem continuam no
    /// baralho para a proxima vez. `pesos`: os eventos em sorteio e quantas cartas cada um tem.
    pub fn tirar(&mut self, pesos: &[(String, u32)], pode: impl Fn(&str) -> bool, rng: &mut Rng) -> Option<String> {
        // Um evento tirado do sorteio sai do baralho
        self.cartas.retain(|c| pesos.iter().any(|(id, p)| id == c && *p > 0));
        if !self.cartas.iter().any(|c| pode(c)) {
            let mut novas: Vec<String> = pesos.iter().flat_map(|(id, p)| std::iter::repeat_n(id.clone(), *p as usize)).collect();
            rng.embaralhar(&mut novas);
            // O ultimo de uma volta nao abre a seguinte (se houver outro)
            if novas.first() == self.ultimo.as_ref()
                && let Some(i) = novas.iter().position(|c| Some(c) != self.ultimo.as_ref()) {
                    novas.swap(0, i);
                }
            self.cartas.extend(novas);
        }
        // Dentro da volta tambem: o mesmo evento nao sai duas vezes seguidas se houver outro
        let i = self.cartas.iter().position(|c| pode(c) && Some(c) != self.ultimo.as_ref()).or_else(|| self.cartas.iter().position(|c| pode(c)))?;
        let carta = self.cartas.remove(i);
        self.ultimo = Some(carta.clone());
        Some(carta)
    }
}

// ---- corrida do chat -----------------------------------------------------------------------

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Desafio {
    pub texto: String,
    pub respostas: Vec<String>,
}

pub fn sem_acento(s: &str) -> String {
    s.chars()
        .map(|c| match c {
            'á' | 'à' | 'â' | 'ã' | 'ä' => 'a',
            'é' | 'è' | 'ê' | 'ë' => 'e',
            'í' | 'ì' | 'î' | 'ï' => 'i',
            'ó' | 'ò' | 'ô' | 'õ' | 'ö' => 'o',
            'ú' | 'ù' | 'û' | 'ü' => 'u',
            'ç' => 'c',
            c => c,
        })
        .collect()
}

/// Minusculas, sem acento, sem pontuacao nas pontas, espacos simples.
pub fn normalizar(s: &str) -> String {
    let s = sem_acento(&s.to_lowercase());
    s.split_whitespace().collect::<Vec<_>>().join(" ").trim_matches(|c: char| !c.is_alphanumeric()).to_owned()
}

impl Desafio {
    pub fn acertou(&self, mensagem: &str) -> bool {
        let m = normalizar(mensagem);
        !m.is_empty() && self.respostas.iter().any(|r| normalizar(r) == m)
    }
}

/// Um desafio sorteado: palavra embaralhada, conta ou pergunta da lista.
pub fn desafio(cfg: &Config, rng: &mut Rng) -> Desafio {
    let tipos = [!cfg.palavras.is_empty(), true, !cfg.perguntas.is_empty()];
    let escolhidos: Vec<usize> = (0..3).filter(|i| tipos[*i]).collect();
    match rng.um_de(&escolhidos).copied().unwrap_or(1) {
        0 => {
            let palavra = rng.um_de(&cfg.palavras).cloned().unwrap_or_default().to_lowercase();
            let mut letras: Vec<char> = palavra.chars().collect();
            // Embaralha ate ficar diferente (uma palavra de letras iguais nao tem como)
            for _ in 0..20 {
                rng.embaralhar(&mut letras);
                if letras.iter().collect::<String>() != palavra {
                    break;
                }
            }
            Desafio { texto: format!("Desembaralhe: &e&l{}", letras.iter().collect::<String>().to_uppercase()), respostas: vec![palavra] }
        }
        2 => {
            let p = rng.um_de(&cfg.perguntas).cloned().unwrap_or_else(|| Pergunta { pergunta: String::new(), respostas: vec![] });
            Desafio { texto: format!("Pergunta: &e{}", p.pergunta), respostas: p.respostas }
        }
        _ => {
            let (a, b) = (rng.entre(2, 15), rng.entre(2, 15));
            let (texto, r) = if rng.sortear().is_multiple_of(2) { (format!("{a} x {b}"), a * b) } else { (format!("{} + {}", a * 7, b * 9), a * 7 + b * 9) };
            Desafio { texto: format!("Quanto e &e&l{texto}&r&7?"), respostas: vec![r.to_string()] }
        }
    }
}

// ---- minerios ------------------------------------------------------------------------------

/// O minerio de um bloco, sem `minecraft:` e sem `deepslate_` (`deepslate_iron_ore` → `iron_ore`).
/// `None` para o que nao e minerio.
pub fn minerio(bloco: &str) -> Option<String> {
    let b = names::bare(bloco);
    let b = b.strip_prefix("deepslate_").unwrap_or(&b).to_owned();
    (b.ends_with("_ore")).then_some(b)
}

/// O que um minerio da a mais no drop em dobro: o drop normal dele.
pub fn drop_extra(bloco: &str) -> Option<String> {
    minerio(bloco).map(|_| names::default_drop(&names::bare(bloco)))
}

/// A picareta na mao tira este minerio no jogo? Sem isso o bloco nao da nada, e o drop em dobro
/// daria o item do mesmo jeito (diamante com picareta de madeira).
pub fn picareta_serve(minerio: &str, ferramenta: &str) -> bool {
    let Some(material) = names::bare(ferramenta).strip_suffix("_pickaxe").map(str::to_owned) else { return false };
    let nivel = match material.as_str() {
        "wooden" | "golden" => 0,
        "stone" | "copper" => 1,
        "iron" => 2,
        "diamond" | "netherite" => 3,
        _ => return false,
    };
    let precisa = match minerio {
        "iron_ore" | "copper_ore" | "lapis_ore" => 1,
        "gold_ore" | "redstone_ore" | "diamond_ore" | "emerald_ore" => 2,
        _ => 0,
    };
    nivel >= precisa
}

pub fn nome_minerio(m: &str) -> &str {
    match m {
        "coal_ore" => "carvao",
        "iron_ore" => "ferro",
        "copper_ore" => "cobre",
        "gold_ore" => "ouro",
        "redstone_ore" => "redstone",
        "lapis_ore" => "lapis",
        "diamond_ore" => "diamante",
        "emerald_ore" => "esmeralda",
        "nether_quartz_ore" => "quartzo",
        "nether_gold_ore" => "ouro do Nether",
        other => other,
    }
}

// ---- placar --------------------------------------------------------------------------------

/// Pontos de cada um; no empate fica na frente quem chegou primeiro naquela pontuacao.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Placar {
    pontos: BTreeMap<String, (u32, u64)>,
    ordem: u64,
}

impl Placar {
    pub fn somar(&mut self, nome: &str, n: u32) {
        self.ordem += 1;
        let e = self.pontos.entry(nome.to_owned()).or_insert((0, 0));
        e.0 += n;
        e.1 = self.ordem;
    }

    pub fn de(&self, nome: &str) -> u32 {
        self.pontos.get(nome).map_or(0, |e| e.0)
    }

    pub fn top(&self, n: usize) -> Vec<(String, u32)> {
        let mut v: Vec<(&String, &(u32, u64))> = self.pontos.iter().filter(|(_, e)| e.0 > 0).collect();
        v.sort_by(|a, b| b.1.0.cmp(&a.1.0).then(a.1.1.cmp(&b.1.1)));
        v.into_iter().take(n).map(|(k, e)| (k.clone(), e.0)).collect()
    }
}

// ---- estado salvo --------------------------------------------------------------------------

/// O evento em andamento (salvo, para continuar depois de um reinicio).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Atual {
    pub tipo: Tipo,
    pub inicio: u64,
    pub fim: u64,
    pub agendado: bool,
    /// Teste de um admin: so ele ve e participa, sem premio nem Discord.
    pub teste: Option<String>,
    #[serde(default)]
    pub placar: Placar,
    pub desafio: Option<Desafio>,
    pub vencedor: Option<String>,
    pub minerio: Option<String>,
    /// Quem participou com permissao de admin (vale mesmo se sair antes do fim).
    #[serde(default)]
    pub admins: BTreeSet<String>,
}

impl Atual {
    pub fn novo(tipo: Tipo, inicio: u64, segundos: u64, agendado: bool, teste: Option<String>) -> Self {
        Atual { tipo, inicio, fim: inicio + segundos, agendado, teste, placar: Placar::default(), desafio: None, vencedor: None, minerio: None, admins: BTreeSet::new() }
    }
}

/// Premio a pagar; fica salvo ate o Basics aceitar.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Pagamento {
    pub nome: String,
    pub valor: f64,
    #[serde(default)]
    pub tentativas: u32,
}

/// Onde um jogador colocou um minerio: `dimensao x y z`. Quebrar um destes nao conta nos eventos
/// (senao: minerar com toque de seda, colocar e quebrar de novo dobra diamantes).
pub fn lugar(dim: &str, x: i32, y: i32, z: i32) -> String {
    format!("{dim} {x} {y} {z}")
}

#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct Estado {
    pub baralho: Baralho,
    /// Avisos de agendados ja enviados: "tipo@inicio@minutos".
    pub avisos: BTreeSet<String>,
    /// Agendados ja comecados: "tipo@inicio".
    pub feitos: BTreeSet<String>,
    /// Dia local das vitorias contadas abaixo.
    pub dia: i64,
    pub vitorias: BTreeMap<String, u32>,
    pub atual: Option<Atual>,
    /// Quando o proximo relampago pode sair (0 = sortear um intervalo ao ligar).
    pub proximo: u64,
    /// Minerios colocados por jogadores (ver `lugar`).
    pub colocados: BTreeSet<String>,
    pub pagar: Vec<Pagamento>,
}

impl Estado {
    /// Esquece o que ja passou (mais de dois dias).
    pub fn limpar(&mut self, agora: u64) {
        let velho = |k: &String| k.split('@').nth(1).and_then(|t| t.parse::<u64>().ok()).is_some_and(|t| t + 2 * 86_400 < agora);
        self.avisos.retain(|k| !velho(k));
        self.feitos.retain(|k| !velho(k));
    }

    /// Pode ganhar mais um premio de relampago hoje? Conta a vitoria se puder.
    pub fn contar_vitoria(&mut self, nome: &str, hoje: i64, limite: u32) -> bool {
        if self.dia != hoje {
            self.dia = hoje;
            self.vitorias.clear();
        }
        let n = self.vitorias.entry(nome.to_lowercase()).or_insert(0);
        if *n >= limite {
            return false;
        }
        *n += 1;
        true
    }
}

// ---- Discord -------------------------------------------------------------------------------

/// Tira os codigos de cor `&x` do texto.
pub fn sem_cor(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut it = s.chars().peekable();
    while let Some(c) = it.next() {
        if c == '&' && it.peek().is_some_and(|n| n.is_ascii_alphanumeric()) {
            it.next();
        } else {
            out.push(c);
        }
    }
    out
}

/// Corpo do webhook: sem menções (@everyone em texto de jogador nao chama ninguem).
pub fn discord_json(nome: &str, texto: &str) -> String {
    serde_json::json!({ "username": nome, "content": sem_cor(texto), "allowed_mentions": { "parse": [] } }).to_string()
}

#[cfg(target_family = "wasm")]
mod plugin;

#[cfg(test)]
mod tests;
