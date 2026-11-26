use rand::Rng;
use serde::{Deserialize, Serialize};

use crate::names::{Culture, Gender, random_name};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Parent {
    pub name: String,
    pub alive: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Character {
    pub name: String,
    pub gender: Gender,
    pub culture: Culture,
    pub father: Parent,
    pub mother: Parent,
    pub age: u32,
    pub health: i32,
    pub money: i32,
    pub reputation: i32,
}

impl Character {
    pub fn born(rng: &mut impl Rng) -> Self {
        let culture = Culture::random(rng);
        let gender = Gender::random(rng);

        Character {
            name: random_name(rng, culture, gender),
            gender,
            culture,
            father: Parent {
                name: random_name(rng, culture, Gender::Male),
                alive: true,
            },
            mother: Parent {
                name: random_name(rng, culture, Gender::Female),
                alive: true,
            },
            age: 0,
            health: 100,
            money: 0,
            reputation: 0,
        }
    }
}
