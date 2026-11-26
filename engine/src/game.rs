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
    pub fn next_year(&mut self, rng: &mut impl Rng) -> Vec<String> {
        let mut log = Vec::new();
        if self.is_over() {
            return log;
        }

        // Le personnage
        let p = &mut self.player.person;
        if tick(p, rng) {
            log.push(format!("Tu meurs à {} ans.", p.age));
            return log;
        }

        // Les parents
        let family = &mut self.player.family;
        let father_was_alive = family.father.alive;
        let mother_was_alive = family.mother.alive;
        if tick(&mut family.father, rng) {
            log.push(format!(
                "Ton père {} meurt à {} ans.",
                family.father.name, family.father.age
            ));
        }
        if tick(&mut family.mother, rng) {
            log.push(format!(
                "Ta mère {} meurt à {} ans.",
                family.mother.name, family.mother.age
            ));
        }
        let _ = (father_was_alive, mother_was_alive);

        // Les frères et sœurs
        for s in &mut family.siblings {
            if tick(s, rng) {
                log.push(format!(
                    "{} {} meurt à {} ans.",
                    s.sibling_label(),
                    s.name,
                    s.age
                ));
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
            log.push(format!(
                "{} {} vient de naître.",
                baby.sibling_label(),
                baby.name
            ));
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
            log.push(format!(
                "Tes parents ne sont plus. Leur patrimoine ({} deniers) est partagé entre {} héritier(s) : tu reçois {} deniers.",
                total, heirs, share
            ));
        }

        log
    }
}
