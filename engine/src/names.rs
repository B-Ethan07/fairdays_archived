use rand::Rng;
use rand::seq::IndexedRandom;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Gender {
    Male,
    Female,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub enum Culture {
    French,
    English,
}

impl Gender {
    pub fn random(rng: &mut impl Rng) -> Self {
        *[Gender::Male, Gender::Female].choose(rng).unwrap()
    }
}

impl Culture {
    pub fn random(rng: &mut impl Rng) -> Self {
        *[Culture::French, Culture::English].choose(rng).unwrap()
    }
}

const FRENCH_MALE: &[&str] = &[
    "Jean",
    "Pierre",
    "Guillaume",
    "Étienne",
    "Thibault",
    "Hugues",
    "Aymeric",
    "Gautier",
    "Renaud",
    "Raoul",
];
const FRENCH_FEMALE: &[&str] = &[
    "Jeanne",
    "Marie",
    "Agnès",
    "Isabelle",
    "Aliénor",
    "Béatrice",
    "Mahaut",
    "Ermengarde",
    "Blanche",
    "Guillemette",
];
const ENGLISH_MALE: &[&str] = &[
    "William", "John", "Thomas", "Henry", "Walter", "Robert", "Hugh", "Geoffrey", "Edmund", "Alan",
];
const ENGLISH_FEMALE: &[&str] = &[
    "Alice", "Margaret", "Agnes", "Matilda", "Joan", "Isabel", "Emma", "Cecily", "Edith", "Eleanor",
];

pub fn random_name(rng: &mut impl Rng, culture: Culture, gender: Gender) -> String {
    let list = match (culture, gender) {
        (Culture::French, Gender::Male) => FRENCH_MALE,
        (Culture::French, Gender::Female) => FRENCH_FEMALE,
        (Culture::English, Gender::Male) => ENGLISH_MALE,
        (Culture::English, Gender::Female) => ENGLISH_FEMALE,
    };
    list.choose(rng).unwrap().to_string()
}
