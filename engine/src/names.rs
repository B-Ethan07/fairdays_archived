use rand::Rng;
use rand::seq::IndexedRandom;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Gender {
    Male,
    Female,
}

/// Les peuples du monde d'Orhelm (voir `lore.rs` pour leur présentation).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
impl Gender {
    pub fn random(rng: &mut impl Rng) -> Self {
        *[Gender::Male, Gender::Female].choose(rng).unwrap()
    }
}

pub enum Culture {
    Atheria,
    IronKhanate,
    VerridianImperium,
    AzureArchipelago,
    Eldhor,
}

impl Culture {
    pub fn id(&self) -> &'static str {
        match self {
            Culture::Atheria => "atheria",
            Culture::IronKhanate => "iron_khanate",
            Culture::VerridianImperium => "verridian_imperium",
            Culture::AzureArchipelago => "azure_archipelago",
            Culture::Eldhor => "eldhor",
        }
    }
}

// Les prénoms sont inventés : ils sont identiques quelle que soit la langue d'affichage.
const ALDRENN_MALE: &[&str] = &[
    "Aldric", "Berenar", "Corvin", "Dorane", "Edric", "Gawen", "Hadrel", "Joran", "Marec",
    "Teodric",
];
const ALDRENN_FEMALE: &[&str] = &[
    "Aelis", "Brenwyn", "Elowen", "Isaure", "Maelis", "Odile", "Rosalen", "Tiphaine", "Ysolde",
    "Wynne",
];
const KORVASH_MALE: &[&str] = &[
    "Brask", "Dorvik", "Grimmar", "Halrek", "Korrin", "Orvald", "Rolgar", "Skarn", "Thorvek",
    "Varrek",
];
const KORVASH_FEMALE: &[&str] = &[
    "Dagna", "Eirla", "Frelka", "Gudrin", "Hildra", "Ingra", "Runa", "Sigvra", "Thyra", "Vigdra",
];
const SELVANE_MALE: &[&str] = &[
    "Ansel", "Cassio", "Darvo", "Elvan", "Fabrel", "Lucan", "Marcen", "Orlan", "Savio", "Tavio",
];
const SELVANE_FEMALE: &[&str] = &[
    "Aurelia", "Belisa", "Calista", "Elisen", "Ilvana", "Lavena", "Mirelle", "Nerina", "Serafa",
    "Valenza",
];

pub fn random_name(rng: &mut impl Rng, culture: Culture, gender: Gender) -> String {
    let list = match (culture, gender) {
        (Culture::Aldrenn, Gender::Male) => ALDRENN_MALE,
        (Culture::Aldrenn, Gender::Female) => ALDRENN_FEMALE,
        (Culture::Korvash, Gender::Male) => KORVASH_MALE,
        (Culture::Korvash, Gender::Female) => KORVASH_FEMALE,
        (Culture::Selvane, Gender::Male) => SELVANE_MALE,
        (Culture::Selvane, Gender::Female) => SELVANE_FEMALE,
    };
    list.choose(rng).unwrap().to_string()
}
