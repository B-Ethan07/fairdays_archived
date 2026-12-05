use rand::Rng;
use serde::{Deserialize, Serialize};

use crate::appearance::Appearance;
use crate::names::{Culture, Gender, random_name};
use crate::stats::Stats;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Person {
    pub name: String,
    pub gender: Gender,
    pub age: u32,
    pub alive: bool,
    pub appearance: Appearance,
    /// Stats d'adulte, utilisées pour l'hérédité. Seuls les parents en ont (None sinon).
    #[serde(default)]
    pub stats: Option<Stats>,
}

impl Person {
    pub fn new(
        rng: &mut impl Rng,
        culture: Culture,
        gender: Gender,
        age: u32,
        appearance: Appearance,
    ) -> Self {
        Person {
            name: random_name(rng, culture, gender),
            gender,
            age,
            alive: true,
            appearance,
            stats: None,
        }
    }

    /// Donne des stats à la personne (parents du joueur).
    pub fn with_stats(mut self, stats: Stats) -> Self {
        self.stats = Some(stats);
        self
    }

    /// Chance de mourir cette année, selon l'âge.
    pub fn death_chance(&self) -> f64 {
        match self.age {
            0..=4 => 0.06,
            5..=14 => 0.012,
            15..=39 => 0.008,
            40..=54 => 0.02,
            55..=64 => 0.05,
            65..=74 => 0.12,
            _ => 0.25,
        }
    }
}
