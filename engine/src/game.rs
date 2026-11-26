use rand::{Rng, RngExt};
use serde::{Deserialize, Serialize};

use crate::appearance::Appearance;
use crate::character::Character;
use crate::names::Gender;
use crate::person::Person;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Game {
    pub player: Character,
}

/// Ce qui s'est passé pendant une année. Le moteur ne produit aucun texte :
/// c'est la couche d'affichage (i18n) qui transforme ces faits en phrases.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum LogEvent {
    PlayerDied {
        age: u32,
    },
    /// `gender` indique s'il s'agit du père (Male) ou de la mère (Female).
    ParentDied {
        gender: Gender,
        name: String,
        age: u32,
    },
    SiblingDied {
        gender: Gender,
        name: String,
        age: u32,
    },
    SiblingBorn {
        gender: Gender,
        name: String,
    },
    Inherited {
        total: i32,
        heirs: i32,
        share: i32,
    },
}

/// Fait vieillir une personne d'un an. Renvoie true si elle meurt cette année.
fn tick(person: &mut Person, rng: &mut impl Rng) -> bool {
    if !person.alive {
        return false;
    }
    person.age += 1;
    if rng.random_bool(person.death_chance()) {
        person.alive = false;
        return true;
    }
    false
}

impl Game {
    pub fn new(rng: &mut impl Rng) -> Self {
        Game {
            player: Character::born(rng),
        }
    }

    pub fn is_over(&self) -> bool {
        !self.player.person.alive
    }

    /// Avance d'un an et renvoie ce qui s'est passé (le moteur n'affiche rien).
    pub fn next_year(&mut self, rng: &mut impl Rng) -> Vec<LogEvent> {
        let mut log = Vec::new();
        if self.is_over() {
            return log;
        }

        // Le personnage
        let p = &mut self.player.person;
        if tick(p, rng) {
            log.push(LogEvent::PlayerDied { age: p.age });
            return log;
        }

        // Les parents
        let family = &mut self.player.family;
        if tick(&mut family.father, rng) {
            log.push(LogEvent::ParentDied {
                gender: Gender::Male,
                name: family.father.name.clone(),
                age: family.father.age,
            });
        }
        if tick(&mut family.mother, rng) {
            log.push(LogEvent::ParentDied {
                gender: Gender::Female,
                name: family.mother.name.clone(),
                age: family.mother.age,
            });
        }

        // Les frères et sœurs
        for s in &mut family.siblings {
            if tick(s, rng) {
                log.push(LogEvent::SiblingDied {
                    gender: s.gender,
                    name: s.name.clone(),
                    age: s.age,
                });
            }
        }

        // Un nouveau frère ou une nouvelle sœur ?
        let can_have_child =
            family.father.alive && family.mother.alive && (16..=40).contains(&family.mother.age);
        if can_have_child && rng.random_bool(0.2) {
            let gender = Gender::random(rng);
            let look =
                Appearance::inherit(rng, &family.father.appearance, &family.mother.appearance);
            let baby = Person::new(rng, self.player.culture, gender, 0, look);
            log.push(LogEvent::SiblingBorn {
                gender: baby.gender,
                name: baby.name.clone(),
            });
            family.siblings.push(baby);
        }

        // Héritage : quand les deux parents sont morts
        let orphan = !family.father.alive && !family.mother.alive;
        if orphan && family.estate > 0 {
            let heirs = 1 + family.siblings.iter().filter(|s| s.alive).count() as i32;
            let share = family.estate / heirs;
            let total = family.estate;
            family.estate = 0;
            self.player.money += share;
            log.push(LogEvent::Inherited {
                total,
                heirs,
                share,
            });
        }

        log
    }
}