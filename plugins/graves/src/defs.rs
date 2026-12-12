//! Graves: what a player carried when they died, kept where they died. No server needed here.
//!
//! Items are kept as the text of `mcsv_common::items` (every part of the item) with the slot
//! they were in, so they go back where they were.
use serde::{Deserialize, Serialize};

pub const NS: &str = "graves";
/// Longest item text a grave keeps; a longer item (a full shulker box) is left to the game.
pub const MAX_ITEM: usize = 30_000;
/// Slots: 0 to 35 the inventory, then these.
pub const HEAD: u8 = 100;
pub const CHEST: u8 = 101;
pub const LEGS: u8 = 102;
pub const FEET: u8 = 103;
pub const OFF_HAND: u8 = 104;

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default, rename_all = "kebab-case")]
pub struct Config {
    pub language: String,
    /// Minutes a grave lasts (0 = until it is emptied).
    pub expire_minutes: u32,
    /// Minutes after which anyone may open it (0 = only its owner, ever).
    pub public_minutes: u32,
    /// Armor and the off hand go into the grave too, as in the game.
    pub take_armor: bool,
    /// MINEVATES PATCH: areas with no graves (the clan war arena): who dies there drops
    /// everything as in plain Minecraft.
    pub sem_tumulo: Vec<Area>,
}

/// MINEVATES PATCH: a box of columns, corners included, in one world.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Area {
    pub nome: String,
    pub mundo: String,
    pub x1: i32,
    pub z1: i32,
    pub x2: i32,
    pub z2: i32,
}

impl Area {
    pub fn contem(&self, mundo: &str, x: f64, z: f64) -> bool {
        let (x, z) = (x.floor() as i32, z.floor() as i32);
        self.mundo == mundo && (self.x1.min(self.x2)..=self.x1.max(self.x2)).contains(&x) && (self.z1.min(self.z2)..=self.z1.max(self.z2)).contains(&z)
    }
}

impl Default for Config {
    fn default() -> Self {
        Config { language: "th".into(), expire_minutes: 120, public_minutes: 30, take_armor: true, sem_tumulo: Vec::new() }
    }
}

impl Config {
    pub fn cleaned(mut self) -> Config {
        self.language = if self.language.eq_ignore_ascii_case("en") { "en".into() } else { "th".into() };
        self.expire_minutes = self.expire_minutes.min(60 * 24 * 30);
        self
    }

    pub fn thai(&self) -> bool {
        self.language == "th"
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Kept {
    pub slot: u8,
    pub item: String,
    pub count: u8,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Grave {
    pub id: u64,
    pub owner: String,
    pub owner_name: String,
    pub world: String,
    pub x: f64,
    pub y: f64,
    pub z: f64,
    /// Epoch seconds.
    pub made: u64,
    pub items: Vec<Kept>,
}

impl Grave {
    pub fn expired(&self, cfg: &Config, now: u64) -> bool {
        cfg.expire_minutes > 0 && now >= self.made + u64::from(cfg.expire_minutes) * 60
    }

    /// May this player open it?
    pub fn may_open(&self, cfg: &Config, player: &str, admin: bool, now: u64) -> bool {
        admin || self.owner == player || (cfg.public_minutes > 0 && now >= self.made + u64::from(cfg.public_minutes) * 60)
    }

    /// Seconds until it is gone; none when it never goes.
    pub fn left(&self, cfg: &Config, now: u64) -> Option<u64> {
        (cfg.expire_minutes > 0).then(|| (self.made + u64::from(cfg.expire_minutes) * 60).saturating_sub(now))
    }
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Yard {
    pub next_id: u64,
    pub graves: Vec<Grave>,
}

/// Where a grave goes for a death at `y`: never below the bottom of the world.
pub fn grave_y(y: f64, min_y: i32) -> f64 {
    if y.is_finite() { y.max(f64::from(min_y) + 1.0) } else { f64::from(min_y) + 1.0 }
}

/// The order items go back: each to its own slot when that is empty, the rest to empty slots.
/// `free(slot)` says whether a slot is empty; returns (item index, slot) pairs.
pub fn placement(items: &[Kept], free: &dyn Fn(u8) -> bool) -> Vec<(usize, u8)> {
    let mut taken: Vec<u8> = Vec::new();
    let mut out = Vec::new();
    let mut later = Vec::new();
    for (i, k) in items.iter().enumerate() {
        if free(k.slot) && !taken.contains(&k.slot) {
            taken.push(k.slot);
            out.push((i, k.slot));
        } else {
            later.push(i);
        }
    }
    let mut spare = (0u8..36).filter(|s| free(*s) && !taken.contains(s));
    for i in later {
        match spare.next() {
            Some(s) => out.push((i, s)),
            None => break,
        }
    }
    out
}

pub fn span(th: bool, secs: u64) -> String {
    let (h, m) = (secs / 3600, secs / 60 % 60);
    match (h, th) {
        (0, true) => format!("{} นาที", m.max(1)),
        (0, false) => format!("{}m", m.max(1)),
        (_, true) => format!("{h} ชม. {m} นาที"),
        (_, false) => format!("{h}h {m}m"),
    }
}

/// MINEVATES PATCH: `/grave abrir`. The closest grave this player may open within `max` blocks,
/// for when the click does not reach it (on top of a chest, Bedrock clients).
#[allow(clippy::too_many_arguments)]
pub fn nearest_openable(graves: &[Grave], cfg: &Config, player: &str, admin: bool, world: &str, pos: (f64, f64, f64), now: u64, max: f64) -> Option<u64> {
    let d2 = |g: &Grave| (g.x - pos.0).powi(2) + (g.y - pos.1).powi(2) + (g.z - pos.2).powi(2);
    graves
        .iter()
        .filter(|g| g.world == world && d2(g) <= max * max && g.may_open(cfg, player, admin, now))
        .min_by(|a, b| d2(a).total_cmp(&d2(b)))
        .map(|g| g.id)
}

/// MINEVATES PATCH: what a grave holds after someone took items through its window. `janela`
/// is each window slot as (item text, count); `slots` the inventory slot of the item each window
/// slot showed when it opened, so what the owner gets back later still goes where it was.
pub fn depois_da_janela(slots: &[u8], janela: &[Option<(String, u8)>]) -> Vec<Kept> {
    janela
        .iter()
        .enumerate()
        .filter_map(|(i, s)| s.as_ref().map(|(item, count)| Kept { slot: slots.get(i).copied().unwrap_or(0), item: item.clone(), count: *count }))
        .collect()
}

#[cfg(test)]
mod minevates_janela_tests {
    use super::*;

    #[test]
    fn janela_tira_so_o_que_foi_pego() {
        let slots = [HEAD, 3, 7, 9];
        // Pegou o capacete e metade da terra
        let janela = vec![None, Some(("dirt".to_owned(), 32)), Some(("bread".to_owned(), 5)), None];
        let depois = depois_da_janela(&slots, &janela);
        assert_eq!(depois, vec![Kept { slot: 3, item: "dirt".into(), count: 32 }, Kept { slot: 7, item: "bread".into(), count: 5 }]);
        // Depois pega o pao: a terra continua no slot dela, mesmo com o tumulo menor
        let depois = depois_da_janela(&slots, &[None, Some(("dirt".to_owned(), 32)), None, None]);
        assert_eq!(depois, vec![Kept { slot: 3, item: "dirt".into(), count: 32 }]);
        assert!(depois_da_janela(&slots, &[None, None, None]).is_empty());
    }
}

#[cfg(test)]
mod minevates_area_tests {
    use super::Area;

    #[test]
    fn area_sem_tumulo() {
        let a = Area { nome: "arena".into(), mundo: "minecraft:overworld".into(), x1: 10, z1: -5, x2: -10, z2: 5 };
        assert!(a.contem("minecraft:overworld", 0.5, 0.5));
        assert!(a.contem("minecraft:overworld", 10.9, -5.0), "corners count");
        assert!(a.contem("minecraft:overworld", -10.0, 5.99));
        assert!(!a.contem("minecraft:overworld", 11.0, 0.0));
        assert!(!a.contem("minecraft:overworld", -10.01, 0.0));
        assert!(!a.contem("minecraft:the_nether", 0.0, 0.0));
        let cfg: super::Config = toml::from_str("[[sem-tumulo]]\nnome = \"arena\"\nmundo = \"minecraft:overworld\"\nx1 = 1\nz1 = 2\nx2 = 3\nz2 = 4\n").unwrap();
        assert_eq!(cfg.sem_tumulo.len(), 1);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn kept(slot: u8) -> Kept {
        Kept { slot, item: "dirt".into(), count: 1 }
    }

    #[test]
    fn items_go_back_where_they_were() {
        let items = vec![kept(0), kept(HEAD), kept(5), kept(6)];
        // Slot 5 is taken now: that item goes to the first empty one
        let free = |s: u8| s != 5 && s != 1;
        let out = placement(&items, &free);
        assert_eq!(out, vec![(0, 0), (1, HEAD), (3, 6), (2, 2)]);
        // No room at all: nothing moves
        assert!(placement(&items, &|_| false).is_empty());
    }

    #[test]
    fn abrir_pega_o_tumulo_mais_perto_que_pode_abrir() {
        let cfg = Config { public_minutes: 30, ..Config::default() };
        let g = |id: u64, owner: &str, x: f64, made: u64| Grave { id, owner: owner.into(), owner_name: owner.into(), world: "w".into(), x, y: 0.0, z: 0.0, made, items: vec![] };
        let graves = vec![g(1, "ana", 3.0, 1000), g(2, "bob", 1.0, 1000), g(3, "ana", 1.5, 1000)];
        // Bob's is closer, but not hers yet
        assert_eq!(nearest_openable(&graves, &cfg, "ana", false, "w", (0.0, 0.0, 0.0), 1100, 4.0), Some(3));
        // Too far, other world
        assert_eq!(nearest_openable(&graves, &cfg, "ana", false, "w", (10.0, 0.0, 0.0), 1100, 4.0), None);
        assert_eq!(nearest_openable(&graves, &cfg, "ana", false, "x", (0.0, 0.0, 0.0), 1100, 4.0), None);
        // After the public time, or as admin, the closest one
        assert_eq!(nearest_openable(&graves, &cfg, "ana", false, "w", (0.0, 0.0, 0.0), 1000 + 31 * 60, 4.0), Some(2));
        assert_eq!(nearest_openable(&graves, &cfg, "zed", true, "w", (0.0, 0.0, 0.0), 1100, 4.0), Some(2));
    }

    #[test]
    fn who_may_open_and_when_it_goes() {
        let cfg = Config::default();
        let g = Grave { id: 1, owner: "a".into(), owner_name: "A".into(), world: "w".into(), x: 0.0, y: 0.0, z: 0.0, made: 1000, items: vec![] };
        assert!(g.may_open(&cfg, "a", false, 1000));
        assert!(!g.may_open(&cfg, "b", false, 1000 + 29 * 60));
        assert!(g.may_open(&cfg, "b", false, 1000 + 30 * 60));
        assert!(g.may_open(&cfg, "b", true, 1000));
        assert!(!g.expired(&cfg, 1000 + 119 * 60));
        assert!(g.expired(&cfg, 1000 + 120 * 60));
        assert_eq!(g.left(&cfg, 1000), Some(7200));
        let never = Config { expire_minutes: 0, public_minutes: 0, ..Config::default() };
        assert!(!g.expired(&never, u64::MAX / 2));
        assert!(!g.may_open(&never, "b", false, u64::MAX / 2));
    }

    #[test]
    fn graves_stay_in_the_world() {
        assert_eq!(grave_y(-80.0, -64), -63.0);
        assert_eq!(grave_y(70.5, -64), 70.5);
        assert_eq!(grave_y(f64::NAN, 0), 1.0);
    }
}
