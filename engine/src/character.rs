use rand::{Rng, RngExt};
use serde::{Deserialize, Serialize};

use crate::appearance::Appearance;
use crate::names::{Culture, Gender};
use crate::person::Person;
use crate::stats::Stats;
use crate::world::{ClassData, SubcultureData};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Family {
    pub father: Person,
    pub mother: Person,
    pub siblings: Vec<Person>,
    pub estate: i32, // patrimoine, transmis à la mort des parents
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Character {
    pub person: Person,
    pub culture: Culture,
    /// Identifiant de la sous-culture (dans `world.json`), ex. "solgard" ou "common".
    pub subculture: String,
    /// Identifiant de la classe sociale de la famille, propre à la culture (ex. "priest").
    pub class: String,
    pub family: Family,
    /// Caractéristiques du personnage (0 à 100). Les parents et la fratrie n'en ont pas.
    pub stats: Stats,
    pub health: i32,
    pub money: i32,
    pub reputation: i32,
    /// Expérience professionnelle accumulée (deux points par année travaillée dur).
    #[serde(default)]
    pub career_experience: u32,
    #[serde(default)]
    pub married: bool,
    #[serde(default)]
    pub apprenticed: bool,
    #[serde(default)]
    pub graduated: bool,
}

// "de Jean" mais "d'Agnès"
fn de(name: &str) -> String {
    let first = name.chars().next().unwrap_or(' ');
    if "AEIOUÉÈaeiouéè".contains(first) {
        format!("d'{}", name)
    } else {
        format!("de {}", name)
    }
}

impl Character {
    pub fn born(rng: &mut impl Rng) -> Self {
        let culture = Culture::random(rng);
        let subculture = culture.data().random_subculture(rng);
        let gender = Gender::random(rng);
        let class = culture.data().random_class(rng);

        // Parents
        let mother_age: u32 = rng.random_range(17..=35);
        let father_age: u32 = mother_age + rng.random_range(0..=10);
        let father_look = Appearance::random(rng);
        let mother_look = Appearance::random(rng);
        let father = Person::new(rng, culture, Gender::Male, father_age, father_look);
        let mother = Person::new(rng, culture, Gender::Female, mother_age, mother_look);

        // Frères et sœurs aînés (la mère avait au moins 16 ans à leur naissance)
        let mut siblings = Vec::new();
        let mut years_before_birth: u32 = 0;
        for _ in 0..rng.random_range(0..=4) {
            years_before_birth += rng.random_range(1..=3);
            if years_before_birth + 16 > mother_age {
                break;
            }
            let sibling_gender = Gender::random(rng);
            let look = Appearance::inherit(rng, &father.appearance, &mother.appearance);
            siblings.push(Person::new(
                rng,
                culture,
                sibling_gender,
                years_before_birth,
                look,
            ));
        }
        siblings.sort_by(|a, b| b.age.cmp(&a.age));

        // Le personnage
        let look = Appearance::inherit(rng, &father.appearance, &mother.appearance);
        let person = Person::new(rng, culture, gender, 0, look);

        Character {
            person,
            culture,
            subculture: subculture.id.clone(),
            class: class.id.clone(),
            family: Family {
                father,
                mother,
                siblings,
                estate: class.starting_estate(rng),
            },
            stats: Stats::generate(rng, &subculture.initial_bonus),
            health: 100,
            money: 0,
            reputation: 0,
            career_experience: 0,
            married: false,
            apprenticed: false,
            graduated: false,
        }
    }

    /// Les données de la sous-culture du personnage (bonus, etc.).
    pub fn subculture_data(&self) -> &'static SubcultureData {
        self.culture
            .data()
            .subcultures
            .iter()
            .find(|s| s.id == self.subculture)
            .unwrap_or_else(|| panic!("sous-culture '{}' inconnue", self.subculture))
    }

    /// Les données de la classe sociale de la famille.
    pub fn class_data(&self) -> &'static ClassData {
        crate::social::class_data(self.culture, &self.class)
    }

    /// Rang courant, plafonné au rang le plus élevé de cette culture.
    pub fn career_rank(&self) -> u32 {
        let max_rank = self
            .culture
            .data()
            .classes
            .iter()
            .map(|class| class.rank)
            .max()
            .unwrap_or(self.class_data().rank);
        (self.class_data().rank + self.career_experience / 5).min(max_rank)
    }

    /// "Mirel, fille de Jean et de Marie"
    pub fn parentage(&self) -> String {
        format!(
            "{}, {} {} et {}",
            self.person.name,
            self.person.child_label(),
            de(&self.family.father.name),
            de(&self.family.mother.name)
        )
    }
}
