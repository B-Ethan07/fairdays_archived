use rand::Rng;
use rand::seq::IndexedRandom;
use serde::{Deserialize, Serialize};

use crate::world::{CultureData, world};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(tsify_next::Tsify))]
pub enum Gender {
    Male,
    Female,
}

impl Gender {
    pub fn random(rng: &mut impl Rng) -> Self {
        *[Gender::Male, Gender::Female].choose(rng).unwrap()
    }
}

/// Les cinq peuples du monde (données dans `data/world.json`, textes dans le front).
/// Sérialisé en snake_case : la valeur est identique à `Culture::id()`, donc
/// directement utilisable comme clé de traduction côté front.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(tsify_next::Tsify))]
#[serde(rename_all = "snake_case")]
pub enum Culture {
    Atheria,
    IronKhanate,
    VerridianImperium,
    AzureArchipelago,
    Eldhor,
}

impl Culture {
    pub const ALL: [Culture; 5] = [
        Culture::Atheria,
        Culture::IronKhanate,
        Culture::VerridianImperium,
        Culture::AzureArchipelago,
        Culture::Eldhor,
    ];

    pub fn random(rng: &mut impl Rng) -> Self {
        *Self::ALL.choose(rng).unwrap()
    }

    /// Identifiant utilisé dans `world.json` et comme clé de traduction côté front.
    pub fn id(&self) -> &'static str {
        match self {
            Culture::Atheria => "atheria",
            Culture::IronKhanate => "iron_khanate",
            Culture::VerridianImperium => "verridian_imperium",
            Culture::AzureArchipelago => "azure_archipelago",
            Culture::Eldhor => "eldhor",
        }
    }

    /// Les données de cette culture dans `world.json`.
    pub fn data(&self) -> &'static CultureData {
        world()
            .culture(self.id())
            .unwrap_or_else(|| panic!("culture '{}' absente de world.json", self.id()))
    }
}

// Les noms sont inventés : identiques quelle que soit la langue d'affichage.

/// Prénom selon la culture et le genre.
pub fn random_first_name(rng: &mut impl Rng, culture: Culture, gender: Gender) -> String {
    let names = &culture.data().names;
    let list = match gender {
        Gender::Male => &names.male,
        Gender::Female => &names.female,
    };
    list.choose(rng).unwrap().clone()
}

/// Nom de famille selon la culture.
pub fn random_family_name(rng: &mut impl Rng, culture: Culture) -> String {
    culture.data().names.family.choose(rng).unwrap().clone()
}

/// Compatibilité avec `Person::new` : renvoie le prénom seul.
pub fn random_name(rng: &mut impl Rng, culture: Culture, gender: Gender) -> String {
    random_first_name(rng, culture, gender)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn chaque_culture_existe_dans_world_json() {
        for culture in Culture::ALL {
            assert_eq!(culture.data().id, culture.id());
        }
    }

    #[test]
    fn world_json_n_a_pas_de_culture_en_trop() {
        // Chaque entrée de world.json doit correspondre à une variante de `Culture`.
        assert_eq!(world().cultures.len(), Culture::ALL.len());
        for data in &world().cultures {
            assert!(
                Culture::ALL.iter().any(|c| c.id() == data.id),
                "'{}' est dans world.json mais pas dans l'enum Culture",
                data.id
            );
        }
    }

    #[test]
    fn les_noms_sortent_sans_erreur() {
        let mut rng = rand::rng();
        for culture in Culture::ALL {
            for gender in [Gender::Male, Gender::Female] {
                assert!(!random_first_name(&mut rng, culture, gender).is_empty());
            }
            assert!(!random_family_name(&mut rng, culture).is_empty());
        }
    }
}
