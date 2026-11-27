use rand::{Rng, RngExt};
use serde::{Deserialize, Serialize};

use crate::i18n::{Lang, t};
use crate::world::{Bonus, world};

pub const STAT_MIN: i32 = 0;
pub const STAT_MAX: i32 = 100;
/// Valeur par défaut d'un stat (tant que la génération par culture n'est pas branchée).
pub const STAT_DEFAULT: i32 = 50;

/// Tirage de base (avant bonus de culture) d'un stat à la naissance.
pub const BASE_MIN: i32 = 30;
pub const BASE_MAX: i32 = 70;

/// Les cinq caractéristiques du personnage. L'ordre est celui de `world.json`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Stat {
    Physical,
    Looks,
    Intellect,
    Charisma,
    Magic,
}

impl Stat {
    pub const ALL: [Stat; 5] = [
        Stat::Physical,
        Stat::Looks,
        Stat::Intellect,
        Stat::Charisma,
        Stat::Magic,
    ];

    /// Identifiant utilisé dans `world.json` et dans les fichiers de langue.
    pub fn id(&self) -> &'static str {
        match self {
            Stat::Physical => "physical",
            Stat::Looks => "looks",
            Stat::Intellect => "intellect",
            Stat::Charisma => "charisma",
            Stat::Magic => "magic",
        }
    }

    /// Nom affiché ("Apparence" pour `Looks`).
    pub fn label(&self, lang: Lang) -> String {
        t(lang, &format!("stats.{}.name", self.id()), &[])
    }

    /// Peut-on l'entraîner ? (champ `trainable` de `world.json`)
    pub fn is_trainable(&self) -> bool {
        world()
            .stats
            .iter()
            .find(|s| s.id == self.id())
            .is_some_and(|s| s.trainable)
    }

    pub fn description(&self, lang: Lang) -> String {
        t(lang, &format!("stats.{}.description", self.id()), &[])
    }
}

/// Valeurs des cinq stats, toujours bornées entre `STAT_MIN` et `STAT_MAX`.
/// Les champs sont privés : on passe par `get` / `set` / `add` pour garantir les bornes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Stats {
    physical: i32,
    looks: i32,
    intellect: i32,
    charisma: i32,
    magic: i32,
}

impl Default for Stats {
    fn default() -> Self {
        Stats::uniform(STAT_DEFAULT)
    }
}

impl Stats {
    /// Tous les stats à la même valeur (bornée).
    pub fn uniform(value: i32) -> Self {
        Stats::from_fn(|_| value)
    }

    /// Construit les stats à partir d'une fonction (valeurs bornées).
    /// Servira à la génération à la naissance : `Stats::from_fn(|s| ...)`.
    pub fn from_fn(mut f: impl FnMut(Stat) -> i32) -> Self {
        let mut stats = Stats {
            physical: 0,
            looks: 0,
            intellect: 0,
            charisma: 0,
            magic: 0,
        };
        for stat in Stat::ALL {
            stats.set(stat, f(stat));
        }
        stats
    }

    /// Stats d'un personnage à la naissance : pour chaque stat, un tirage de base
    /// (`BASE_MIN..=BASE_MAX`) multiplié par le bonus de la sous-culture, puis borné.
    pub fn generate(rng: &mut impl Rng, bonus: &Bonus) -> Self {
        Stats::from_fn(|stat| {
            let base: i32 = rng.random_range(BASE_MIN..=BASE_MAX);
            (base as f32 * bonus.for_stat(stat)).round() as i32
        })
    }

    /// Multiplicateur de la probabilité de mourir selon le Physique :
    /// 1,5 à 0 ; 1,0 à 50 ; 0,5 à 100.
    pub fn death_factor(&self) -> f64 {
        1.5 - self.physical as f64 / 100.0
    }

    pub fn get(&self, stat: Stat) -> i32 {
        match stat {
            Stat::Physical => self.physical,
            Stat::Looks => self.looks,
            Stat::Intellect => self.intellect,
            Stat::Charisma => self.charisma,
            Stat::Magic => self.magic,
        }
    }

    /// Fixe une valeur, ramenée dans [STAT_MIN, STAT_MAX].
    pub fn set(&mut self, stat: Stat, value: i32) {
        let value = value.clamp(STAT_MIN, STAT_MAX);
        match stat {
            Stat::Physical => self.physical = value,
            Stat::Looks => self.looks = value,
            Stat::Intellect => self.intellect = value,
            Stat::Charisma => self.charisma = value,
            Stat::Magic => self.magic = value,
        }
    }

    /// Ajoute (ou retire, si négatif) puis borne. Renvoie la nouvelle valeur.
    pub fn add(&mut self, stat: Stat, delta: i32) -> i32 {
        self.set(stat, self.get(stat).saturating_add(delta));
        self.get(stat)
    }

    pub fn iter(&self) -> impl Iterator<Item = (Stat, i32)> + '_ {
        Stat::ALL.into_iter().map(|s| (s, self.get(s)))
    }
}

impl Bonus {
    /// Multiplicateur de culture pour un stat donné.
    pub fn for_stat(&self, stat: Stat) -> f32 {
        match stat {
            Stat::Physical => self.physical,
            Stat::Looks => self.looks,
            Stat::Intellect => self.intellect,
            Stat::Charisma => self.charisma,
            Stat::Magic => self.magic,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::world::world;

    #[test]
    fn les_valeurs_sont_bornees() {
        let mut s = Stats::default();
        assert_eq!(s.get(Stat::Magic), STAT_DEFAULT);

        s.set(Stat::Magic, 500);
        assert_eq!(s.get(Stat::Magic), STAT_MAX);
        s.set(Stat::Magic, -20);
        assert_eq!(s.get(Stat::Magic), STAT_MIN);
    }

    #[test]
    fn add_est_borne_et_renvoie_la_nouvelle_valeur() {
        let mut s = Stats::uniform(95);
        assert_eq!(s.add(Stat::Physical, 3), 98);
        assert_eq!(s.add(Stat::Physical, 10), STAT_MAX);
        assert_eq!(s.add(Stat::Looks, -200), STAT_MIN);
        assert_eq!(s.add(Stat::Looks, i32::MAX), STAT_MAX); // pas de dépassement
        // les autres stats n'ont pas bougé
        assert_eq!(s.get(Stat::Intellect), 95);
    }

    #[test]
    fn from_fn_borne_chaque_valeur() {
        let s = Stats::from_fn(|stat| match stat {
            Stat::Physical => 150,
            Stat::Looks => -5,
            _ => 40,
        });
        assert_eq!(s.get(Stat::Physical), STAT_MAX);
        assert_eq!(s.get(Stat::Looks), STAT_MIN);
        assert_eq!(s.get(Stat::Charisma), 40);
        assert_eq!(s.iter().count(), 5);
    }

    #[test]
    fn les_stats_survivent_a_la_serialisation() {
        let mut s = Stats::default();
        s.add(Stat::Intellect, 20);
        let json = serde_json::to_string(&s).unwrap();
        let back: Stats = serde_json::from_str(&json).unwrap();
        assert_eq!(s, back);
    }

    #[test]
    fn l_enum_correspond_a_world_json() {
        let ids_json: Vec<&str> = world().stats.iter().map(|s| s.id.as_str()).collect();
        let ids_enum: Vec<&str> = Stat::ALL.iter().map(|s| s.id()).collect();
        assert_eq!(ids_json, ids_enum);
    }

    fn moyenne(culture_id: &str, stat: Stat) -> f32 {
        let bonus = world().culture(culture_id).unwrap().subcultures[0].initial_bonus;
        let mut rng = rand::rng();
        let n = 500;
        let total: i32 = (0..n)
            .map(|_| Stats::generate(&mut rng, &bonus).get(stat))
            .sum();
        total as f32 / n as f32
    }

    #[test]
    fn les_stats_generes_restent_dans_les_bornes() {
        let mut rng = rand::rng();
        for c in &world().cultures {
            for sc in &c.subcultures {
                for _ in 0..200 {
                    let stats = Stats::generate(&mut rng, &sc.initial_bonus);
                    for (stat, v) in stats.iter() {
                        assert!(
                            (STAT_MIN..=STAT_MAX).contains(&v),
                            "{}.{} : {} = {v}",
                            c.id,
                            sc.id,
                            stat.id()
                        );
                    }
                }
            }
        }
    }

    #[test]
    fn sans_bonus_le_tirage_reste_dans_la_plage_de_base() {
        let neutre = Bonus {
            physical: 1.0,
            looks: 1.0,
            intellect: 1.0,
            charisma: 1.0,
            magic: 1.0,
        };
        let mut rng = rand::rng();
        for _ in 0..200 {
            for (_, v) in Stats::generate(&mut rng, &neutre).iter() {
                assert!((BASE_MIN..=BASE_MAX).contains(&v));
            }
        }
    }

    #[test]
    fn le_khan_est_plus_physique_et_l_eldhor_plus_magique() {
        assert!(moyenne("iron_khanate", Stat::Physical) > moyenne("eldhor", Stat::Physical) + 20.0);
        assert!(moyenne("eldhor", Stat::Magic) > moyenne("iron_khanate", Stat::Magic) + 20.0);
    }

    #[test]
    fn le_bonus_de_culture_se_lit_par_stat() {
        let khanate = world().culture("iron_khanate").unwrap();
        let bonus = khanate.subcultures[0].initial_bonus;
        assert_eq!(bonus.for_stat(Stat::Physical), bonus.physical);
        assert_eq!(bonus.for_stat(Stat::Magic), bonus.magic);
        assert!(bonus.for_stat(Stat::Physical) > bonus.for_stat(Stat::Magic));
    }

    #[test]
    fn le_physique_module_la_mortalite() {
        let mut s = Stats::uniform(50);
        assert!((s.death_factor() - 1.0).abs() < 1e-9);
        s.set(Stat::Physical, 0);
        assert!((s.death_factor() - 1.5).abs() < 1e-9);
        s.set(Stat::Physical, 100);
        assert!((s.death_factor() - 0.5).abs() < 1e-9);
    }

    #[test]
    fn tous_les_stats_sont_entrainables() {
        for stat in Stat::ALL {
            assert!(stat.is_trainable(), "{}", stat.id());
        }
    }
}
