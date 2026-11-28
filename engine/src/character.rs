use rand::{Rng, RngExt};
use serde::{Deserialize, Serialize};

use crate::appearance::Appearance;
use crate::career::CareerState;
use crate::i18n::{Lang, t};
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
    /// Elle ne change pas : le métier du personnage est dans `career`.
    pub class: String,
    pub family: Family,
    /// Caractéristiques du personnage (0 à 100). Les parents et la fratrie n'en ont pas.
    pub stats: Stats,
    pub health: i32,
    pub money: i32,
    pub reputation: i32,
    /// Métier, rang, performance et apprentissage.
    #[serde(default)]
    pub career: CareerState,
    #[serde(default)]
    pub married: bool,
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
            // Il reprendra le métier de sa famille à 16 ans, sauf s'il fait autre chose.
            career: CareerState::for_class(&class.id),
            married: false,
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

    pub fn parentage(&self, lang: Lang) -> String {
        let key = match (lang, self.person.gender) {
            (Lang::Fr, Gender::Male) => "birth.parentage_male",
            (Lang::Fr, Gender::Female) => "birth.parentage_female",
            (Lang::En, Gender::Male) => "birth.parentage_male",
            (Lang::En, Gender::Female) => "birth.parentage_female",
        };
        let (father, mother) = if lang == Lang::Fr {
            (
                de(&self.family.father.name),
                de(&self.family.mother.name),
            )
        } else {
            (
                self.family.father.name.clone(),
                self.family.mother.name.clone(),
            )
        };
        t(
            lang,
            key,
            &[
                ("name", self.person.name.clone()),
                ("father", father),
                ("mother", mother),
            ],
        )
    }
}
