//! OldPvP (Minevates): hits without the attack cooldown, as before Minecraft 1.9.
//!
//! Pumpkin 0.2.2 reads attack speed only from the held item's `minecraft:base_attack_speed`
//! modifier (the player's own attribute is ignored), so the plugin raises that modifier on the
//! weapon or tool in the main hand. Client and server then both see a full charge at once.

/// Added to the base speed of 4: with 44 attacks per second a hit is always fully charged
/// (Pumpkin and the client need at least 40 at 20 TPS).
pub const FAST: f64 = 40.0;

/// Does this item need changing? Only items that carry a vanilla attack speed (weapons, tools)
/// and are not changed yet; anything else already swings at full speed.
pub fn needs_change(base_attack_speed: Option<f64>) -> bool {
    base_attack_speed.is_some_and(|amount| amount < FAST)
}

/// Axe damage as in 1.8: one less than the sword of the same material. Without the cooldown a
/// modern axe (diamond 9) would beat the sword (diamond 7) on every hit. Returns the amount of the
/// item's `minecraft:base_attack_damage` modifier (total damage minus the base 1).
pub fn axe_damage(item: &str) -> Option<f64> {
    let material = item.strip_prefix("minecraft:").unwrap_or(item).strip_suffix("_axe")?;
    // modern sword modifier for the material, minus 1
    let sword = match material {
        "wooden" | "golden" => 3.0,
        "stone" => 4.0,
        "iron" => 5.0,
        "diamond" => 6.0,
        "netherite" => 7.0,
        _ => return None,
    };
    Some(sword - 1.0)
}

/// Vanilla `minecraft:base_attack_speed` amount of an item, to give it back when the plugin is
/// switched off. `None` for items the plugin never changes.
pub fn vanilla_speed(item: &str) -> Option<f64> {
    let name = item.strip_prefix("minecraft:").unwrap_or(item);
    if name == "trident" {
        return Some(-2.9);
    }
    if name == "mace" {
        return Some(-3.4);
    }
    let (material, tool) = name.rsplit_once('_')?;
    Some(match (tool, material) {
        ("sword", _) => -2.4,
        ("pickaxe", _) => -2.8,
        ("shovel", _) => -3.0,
        ("axe", "wooden" | "stone" | "copper") => -3.2,
        ("axe", "iron") => -3.1,
        ("axe", _) => -3.0,
        ("hoe", "wooden" | "golden") => -3.0,
        ("hoe", "stone" | "copper") => -2.0,
        ("hoe", "iron") => -1.0,
        ("hoe", _) => 0.0,
        _ => return None,
    })
}

/// Vanilla `minecraft:base_attack_damage` amount of an axe the plugin changed.
pub fn vanilla_axe_damage(item: &str) -> Option<f64> {
    let material = item.strip_prefix("minecraft:").unwrap_or(item).strip_suffix("_axe")?;
    Some(match material {
        "wooden" | "golden" => 6.0,
        "stone" | "iron" | "diamond" => 8.0,
        "netherite" => 9.0,
        _ => return None,
    })
}

/// What the switched-off plugin writes back: (speed, damage), each only if this plugin changed it.
pub fn restore(item: &str, speed: Option<f64>, damage: Option<f64>) -> (Option<f64>, Option<f64>) {
    let near = |a: Option<f64>, b: Option<f64>| matches!((a, b), (Some(a), Some(b)) if (a - b).abs() < 1e-6);
    let speed = if near(speed, Some(FAST)) { vanilla_speed(item) } else { None };
    let damage = if near(damage, axe_damage(item)) { vanilla_axe_damage(item) } else { None };
    (speed, damage)
}

#[cfg(target_family = "wasm")]
mod plugin;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_slow_weapons_change() {
        assert!(needs_change(Some(-2.4))); // sword
        assert!(needs_change(Some(-3.0))); // axe
        assert!(!needs_change(Some(FAST))); // already done
        assert!(!needs_change(None)); // block, food, empty hand
    }

    #[test]
    fn axes_hit_less_than_swords() {
        assert_eq!(axe_damage("minecraft:diamond_axe"), Some(5.0)); // 6 total, sword 7
        assert_eq!(axe_damage("minecraft:wooden_axe"), Some(2.0));
        assert_eq!(axe_damage("minecraft:netherite_axe"), Some(6.0));
        assert_eq!(axe_damage("minecraft:pickaxe"), None);
        assert_eq!(axe_damage("minecraft:diamond_pickaxe"), None);
        assert_eq!(axe_damage("minecraft:diamond_sword"), None);
        // Pumpkin 0.2.2 gives the registry key without the namespace
        assert_eq!(axe_damage("diamond_axe"), Some(5.0));
    }

    #[test]
    fn switching_off_gives_items_back() {
        // changed sword and axe go back to vanilla
        assert_eq!(restore("minecraft:diamond_sword", Some(FAST), Some(6.0)), (Some(-2.4), None));
        assert_eq!(restore("minecraft:diamond_axe", Some(FAST), Some(5.0)), (Some(-3.0), Some(8.0)));
        assert_eq!(restore("minecraft:iron_axe", Some(FAST), Some(4.0)), (Some(-3.1), Some(8.0)));
        assert_eq!(restore("minecraft:netherite_hoe", Some(FAST), Some(0.0)), (Some(0.0), None));
        // untouched items stay as they are
        assert_eq!(restore("minecraft:diamond_axe", Some(-3.0), Some(8.0)), (None, None));
        assert_eq!(restore("minecraft:stick", Some(FAST), None), (None, None));
        assert_eq!(restore("diamond_axe", Some(FAST), Some(5.0)), (Some(-3.0), Some(8.0)));
        // every item the plugin speeds up has a vanilla speed to go back to
        for m in ["wooden", "stone", "copper", "iron", "golden", "diamond", "netherite"] {
            for t in ["sword", "axe", "pickaxe", "shovel", "hoe"] {
                assert!(vanilla_speed(&format!("minecraft:{m}_{t}")).is_some(), "{m}_{t}");
            }
            if axe_damage(&format!("minecraft:{m}_axe")).is_some() {
                assert!(vanilla_axe_damage(&format!("minecraft:{m}_axe")).is_some(), "{m}");
            }
        }
    }
}
