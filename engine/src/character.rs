use rand::{Rng, RngExt};
use serde::{Deserialize, Serialize};

use crate::appearance::Appearance;
use crate::names::{Culture, Gender};
use crate::person::Person;
use crate::social::SocialClass;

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
    pub class: SocialClass,
    pub family: Family,
    pub health: i32,
    pub money: i32,
    pub reputation: i32,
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
        let gender = Gender::random(rng);
        let class = SocialClass::random(rng);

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
            class,
            family: Family {
                father,
                mother,
                siblings,
                estate: class.starting_estate(rng),
            },
            health: 100,
            money: 0,
            reputation: 0,
        }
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
