use rand::{Rng, RngExt};
use serde::{Deserialize, Serialize};

use crate::appearance::Appearance;
use crate::character::Character;
use crate::names::Gender;
use crate::person::Person;
use crate::stats::Stat;

/// Âge minimal (atteint pendant l'année) pour pouvoir s'entraîner.
pub const TRAINING_MIN_AGE: u32 = 6;
/// Gain tiré au hasard à chaque entraînement.
pub const TRAINING_GAIN_MIN: i32 = 1;
pub const TRAINING_GAIN_MAX: i32 = 3;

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
    /// Entraînement réussi : `gain` réellement obtenu, `value` = nouvelle valeur.
    StatImproved {
        stat: Stat,
        gain: i32,
        value: i32,
    },
    /// Le joueur s'est entraîné mais le stat était déjà à son maximum.
    StatAtMax {
        stat: Stat,
    },
}

/// Fait vieillir une personne d'un an. Renvoie true si elle meurt cette année.
/// `death_factor` multiplie la probabilité de mourir (1.0 = normal).
fn tick(person: &mut Person, rng: &mut impl Rng, death_factor: f64) -> bool {
    if !person.alive {
        return false;
    }
    person.age += 1;
    let chance = (person.death_chance() * death_factor).clamp(0.0, 1.0);
    if rng.random_bool(chance) {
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

    /// Le joueur aura-t-il l'âge de s'entraîner l'année qui vient ?
    pub fn can_train(&self) -> bool {
        !self.is_over() && self.player.person.age + 1 >= TRAINING_MIN_AGE
    }

    /// Avance d'un an et renvoie ce qui s'est passé (le moteur n'affiche rien).
    /// `training` : le stat que le joueur choisit d'entraîner cette année (ou rien).
    pub fn next_year(&mut self, rng: &mut impl Rng, training: Option<Stat>) -> Vec<LogEvent> {
        let mut log = Vec::new();
        if self.is_over() {
            return log;
        }

        // Le personnage : sa mortalité dépend de son Physique
        let factor = self.player.stats.death_factor();
        let p = &mut self.player.person;
        if tick(p, rng, factor) {
            log.push(LogEvent::PlayerDied { age: p.age });
            return log;
        }

        // Entraînement choisi par le joueur
        if let Some(stat) = training {
            if self.player.person.age >= TRAINING_MIN_AGE && stat.is_trainable() {
                let before = self.player.stats.get(stat);
                let gain = rng.random_range(TRAINING_GAIN_MIN..=TRAINING_GAIN_MAX);
                let after = self.player.stats.add(stat, gain);
                if after > before {
                    log.push(LogEvent::StatImproved {
                        stat,
                        gain: after - before,
                        value: after,
                    });
                } else {
                    log.push(LogEvent::StatAtMax { stat });
                }
            }
        }

        // Les parents
        let family = &mut self.player.family;
        if tick(&mut family.father, rng, 1.0) {
            log.push(LogEvent::ParentDied {
                gender: Gender::Male,
                name: family.father.name.clone(),
                age: family.father.age,
            });
        }
        if tick(&mut family.mother, rng, 1.0) {
            log.push(LogEvent::ParentDied {
                gender: Gender::Female,
                name: family.mother.name.clone(),
                age: family.mother.age,
            });
        }

        // Les frères et sœurs
        for s in &mut family.siblings {
            if tick(s, rng, 1.0) {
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::stats::{STAT_MAX, Stats};

    /// Crée des parties jusqu'à ce que le joueur survive à l'année (la mort est aléatoire).
    fn annee_survecue(age: u32, stats: Stats, training: Option<Stat>) -> (Game, Vec<LogEvent>) {
        let mut rng = rand::rng();
        loop {
            let mut game = Game::new(&mut rng);
            game.player.person.age = age;
            game.player.stats = stats;
            let log = game.next_year(&mut rng, training);
            if !game.is_over() {
                return (game, log);
            }
        }
    }

    fn a_entraine(log: &[LogEvent], stat: Stat) -> bool {
        log.iter()
            .any(|e| matches!(e, LogEvent::StatImproved { stat: s, .. } if *s == stat))
    }

    #[test]
    fn l_entrainement_ameliore_le_stat_choisi() {
        let (game, log) = annee_survecue(19, Stats::uniform(50), Some(Stat::Physical));
        let gain = game.player.stats.get(Stat::Physical) - 50;
        assert!((TRAINING_GAIN_MIN..=TRAINING_GAIN_MAX).contains(&gain));
        assert!(a_entraine(&log, Stat::Physical));
        for stat in [Stat::Looks, Stat::Intellect, Stat::Charisma, Stat::Magic] {
            assert_eq!(game.player.stats.get(stat), 50, "{}", stat.id());
        }
    }

    #[test]
    fn sans_choix_rien_ne_change() {
        let (game, log) = annee_survecue(19, Stats::uniform(50), None);
        assert_eq!(game.player.stats, Stats::uniform(50));
        assert!(!a_entraine(&log, Stat::Physical));
    }

    #[test]
    fn un_enfant_trop_jeune_ne_s_entraine_pas() {
        // 2 ans -> 3 ans pendant l'année : sous TRAINING_MIN_AGE
        let (game, log) = annee_survecue(2, Stats::uniform(50), Some(Stat::Intellect));
        assert_eq!(game.player.stats, Stats::uniform(50));
        assert!(!a_entraine(&log, Stat::Intellect));
    }

    #[test]
    fn un_stat_au_maximum_ne_depasse_pas() {
        let (game, log) = annee_survecue(19, Stats::uniform(STAT_MAX), Some(Stat::Magic));
        assert_eq!(game.player.stats.get(Stat::Magic), STAT_MAX);
        assert!(log.contains(&LogEvent::StatAtMax { stat: Stat::Magic }));
    }

    fn morts(person: &mut Person, rng: &mut impl Rng, factor: f64) -> usize {
        (0..20_000)
            .filter(|_| {
                person.age = 69; // 12 % de base par an à 70 ans
                person.alive = true;
                tick(person, rng, factor)
            })
            .count()
    }

    #[test]
    fn un_bon_physique_reduit_la_mortalite() {
        let mut rng = rand::rng();
        let mut person = Game::new(&mut rng).player.person;
        let robuste = morts(&mut person, &mut rng, 0.5);
        let fragile = morts(&mut person, &mut rng, 1.5);
        assert!(robuste < fragile, "robuste={robuste} fragile={fragile}");
    }
}
