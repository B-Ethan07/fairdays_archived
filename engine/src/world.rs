use std::sync::OnceLock;

use rand::seq::IndexedRandom;
use rand::{Rng, RngExt};
use serde::Deserialize;

use crate::appearance::AppearanceProfile;

/// Données pures du monde, chargées depuis `engine/data/world.json`.
/// Les textes (descriptions, libellés) sont dans `engine/locales/*.json`.
#[derive(Debug, Deserialize)]
pub struct World {
    pub stats: Vec<StatData>,
    pub cultures: Vec<CultureData>,
}

#[derive(Debug, Deserialize)]
pub struct StatData {
    pub id: String,
    pub trainable: bool,
}

#[derive(Debug, Deserialize)]
pub struct CultureData {
    pub id: String,
    pub names: Names,
    /// Traits physiques typiques de la culture (couleurs de cheveux, yeux, peau).
    pub appearance: AppearanceProfile,
    pub subcultures: Vec<SubcultureData>,
    pub classes: Vec<ClassData>,
}

#[derive(Debug, Deserialize)]
pub struct Names {
    pub male: Vec<String>,
    pub female: Vec<String>,
    pub family: Vec<String>,
}

#[derive(Debug, Deserialize)]
pub struct SubcultureData {
    pub id: String,
    pub weight: u32,
    pub initial_bonus: Bonus,
    /// Chance (0.0 à 1.0) de naître avec de la magie innée. Seul Eldhor est à 1.0.
    #[serde(default = "default_innate_magic_chance")]
    pub innate_magic_chance: f32,
}

fn default_innate_magic_chance() -> f32 {
    0.05
}

/// Une classe sociale d'une culture (l'échelle sociale diffère d'un peuple à l'autre).
#[derive(Debug, Deserialize)]
pub struct ClassData {
    pub id: String,
    pub weight: u32,
    /// Rang social de départ et rang minimal du métier.
    pub rank: u32,
    /// Salaire annuel de base, en deniers.
    pub income: i32,
    pub estate_min: i32,
    pub estate_max: i32,
}

impl ClassData {
    /// Salaire annuel au rang actuel, avec une hausse de 20 % par promotion.
    pub fn annual_income(&self, rank: u32) -> i32 {
        let increase_per_rank = (self.income / 5).max(1);
        self.income
            .saturating_add(increase_per_rank.saturating_mul(rank.saturating_sub(self.rank) as i32))
    }

    /// Patrimoine de départ de la famille, en deniers.
    pub fn starting_estate(&self, rng: &mut impl Rng) -> i32 {
        rng.random_range(self.estate_min..=self.estate_max)
    }
}

/// Multiplicateurs de départ. Les noms de champs correspondent aux clés du JSON.
#[derive(Debug, Clone, Copy, Deserialize)]
pub struct Bonus {
    pub physical: f32,
    pub looks: f32,
    pub intellect: f32,
    pub charisma: f32,
    pub magic: f32,
}

impl CultureData {
    /// Tire une classe sociale selon son `weight`.
    pub fn random_class(&self, rng: &mut impl Rng) -> &ClassData {
        self.classes
            .choose_weighted(rng, |c| c.weight)
            .expect("une culture doit avoir au moins une classe de poids > 0")
    }

    /// Tire une sous-culture selon son `weight`.
    pub fn random_subculture(&self, rng: &mut impl Rng) -> &SubcultureData {
        self.subcultures
            .choose_weighted(rng, |s| s.weight)
            .expect("une culture doit avoir au moins une sous-culture de poids > 0")
    }
}

impl World {
    pub fn culture(&self, id: &str) -> Option<&CultureData> {
        self.cultures.iter().find(|c| c.id == id)
    }
}

/// Le monde, chargé une seule fois (JSON intégré à l'exécutable à la compilation).
pub fn world() -> &'static World {
    static WORLD: OnceLock<World> = OnceLock::new();
    WORLD.get_or_init(|| {
        serde_json::from_str(include_str!("../data/world.json")).expect("data/world.json invalide")
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    #[test]
    fn world_json_est_coherent() {
        let w = world();
        assert_eq!(w.stats.len(), 5);
        assert_eq!(w.cultures.len(), 5);
        for c in &w.cultures {
            assert!(!c.subcultures.is_empty(), "{} sans sous-culture", c.id);
            assert!(!c.names.male.is_empty(), "{} sans prénoms masculins", c.id);
            assert!(!c.names.female.is_empty(), "{} sans prénoms féminins", c.id);
            assert!(!c.names.family.is_empty(), "{} sans noms de famille", c.id);
        }
    }

    #[test]
    fn les_profils_d_apparence_sont_valides() {
        for c in &world().cultures {
            let a = &c.appearance;
            assert!(
                a.hair.iter().map(|(_, w)| w).sum::<u32>() > 0,
                "{} : cheveux",
                c.id
            );
            assert!(
                a.eyes.iter().map(|(_, w)| w).sum::<u32>() > 0,
                "{} : yeux",
                c.id
            );
            assert!(
                a.skin.iter().map(|(_, w)| w).sum::<u32>() > 0,
                "{} : peau",
                c.id
            );
        }
    }

    #[test]
    fn les_noms_sont_uniques_et_sans_titre() {
        // Unicité sur l'ensemble du monde : couvre les doublons dans une liste,
        // entre prénoms masculins/féminins et entre cultures.
        let mut vus = HashSet::new();
        for c in &world().cultures {
            let listes = [
                ("male", &c.names.male),
                ("female", &c.names.female),
                ("family", &c.names.family),
            ];
            for (genre, liste) in listes {
                for nom in liste {
                    assert!(
                        !nom.contains(' '),
                        "'{nom}' contient un espace (titre ?) : {}",
                        c.id
                    );
                    assert!(
                        nom.chars().next().is_some_and(char::is_uppercase),
                        "'{nom}' sans majuscule : {}",
                        c.id
                    );
                    assert!(
                        vus.insert(nom.as_str()),
                        "doublon : '{nom}' ({}, {genre})",
                        c.id
                    );
                }
            }
        }
    }

    #[test]
    fn poids_et_bonus_sont_valides() {
        for c in &world().cultures {
            let total: u32 = c.subcultures.iter().map(|s| s.weight).sum();
            assert!(total > 0, "{} : poids total nul", c.id);
            for s in &c.subcultures {
                let b = s.initial_bonus;
                for m in [b.physical, b.looks, b.intellect, b.charisma, b.magic] {
                    assert!(
                        m > 0.0 && m <= 3.0,
                        "{}.{} : bonus {m} hors limites",
                        c.id,
                        s.id
                    );
                }
            }
        }
    }

    #[test]
    fn seul_eldhor_a_la_magie_innee_garantie() {
        for c in &world().cultures {
            for s in &c.subcultures {
                assert!(
                    (0.0..=1.0).contains(&s.innate_magic_chance),
                    "{}.{} : chance de magie hors limites",
                    c.id,
                    s.id
                );
                if c.id == "eldhor" {
                    assert_eq!(s.innate_magic_chance, 1.0);
                } else {
                    assert!(s.innate_magic_chance <= 0.2, "{}.{}", c.id, s.id);
                }
            }
        }
    }

    #[test]
    fn les_classes_sociales_sont_valides() {
        for c in &world().cultures {
            assert!(!c.classes.is_empty(), "{} sans classe sociale", c.id);
            let mut ids = HashSet::new();
            let mut total = 0;
            for cl in &c.classes {
                assert!(
                    ids.insert(cl.id.as_str()),
                    "{} : classe en double {}",
                    c.id,
                    cl.id
                );
                assert!(
                    cl.estate_min <= cl.estate_max,
                    "{}.{} : patrimoine inversé",
                    c.id,
                    cl.id
                );
                assert!(
                    cl.estate_min >= 0,
                    "{}.{} : patrimoine négatif",
                    c.id,
                    cl.id
                );
                assert!(cl.income > 0, "{}.{} : salaire invalide", c.id, cl.id);
                total += cl.weight;
            }
            assert!(total > 0, "{} : poids total des classes nul", c.id);
        }
    }

    #[test]
    fn le_patrimoine_tire_reste_dans_la_fourchette() {
        let mut rng = rand::rng();
        for c in &world().cultures {
            for cl in &c.classes {
                for _ in 0..50 {
                    let e = cl.starting_estate(&mut rng);
                    assert!((cl.estate_min..=cl.estate_max).contains(&e));
                }
            }
        }
    }
}
