use rand::{Rng, RngExt};
use serde::{Deserialize, Serialize};

use crate::appearance::Appearance;
use crate::character::Character;
use crate::event::LifeEvent;
use crate::names::Gender;
use crate::person::Person;
use crate::stats::Stat;

/// Âge minimal (atteint pendant l'année) pour pouvoir s'entraîner.
pub const TRAINING_MIN_AGE: u32 = 6;
/// Gain tiré au hasard à chaque entraînement.
pub const TRAINING_GAIN_MIN: i32 = 1;
pub const TRAINING_GAIN_MAX: i32 = 3;
/// Le joueur subit un quart de la mortalité normale.
const PLAYER_MORTALITY_MULTIPLIER: f64 = 0.25;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Game {
    pub player: Character,
    #[serde(default)]
    pending_event: Option<LifeEvent>,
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
    ApprenticeshipIncome {
        amount: i32,
    },
    GraduateIncome {
        amount: i32,
    },
    CareerIncome {
        amount: i32,
    },
    CareerPromotion {
        rank: u32,
    },
    LifeEventResolved {
        event: LifeEvent,
        choice: u8,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EventChoiceError {
    NoPendingEvent,
    InvalidChoice,
}

fn pay_annual_income(player: &mut Character, work_hard: bool) -> Vec<LogEvent> {
    if player.apprenticed && !player.graduated {
        player.money += 5;
        return vec![LogEvent::ApprenticeshipIncome { amount: 5 }];
    }
    if player.person.age < 16 {
        return Vec::new();
    }

    let old_rank = player.career_rank();
    if old_rank < player
        .culture
        .data()
        .classes
        .iter()
        .map(|class| class.rank)
        .max()
        .unwrap_or(old_rank)
    {
        player.career_experience += 1 + u32::from(work_hard);
    }
    let new_rank = player.career_rank();
    let mut log = Vec::new();
    if new_rank > old_rank {
        log.push(LogEvent::CareerPromotion { rank: new_rank });
    }

    let base_income = player.class_data().annual_income(new_rank);
    let amount = if work_hard {
        base_income.saturating_mul(3) / 2
    } else {
        base_income
    };
    player.money += amount;
    log.push(LogEvent::CareerIncome { amount });
    log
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

fn player_death_factor(stats: &crate::stats::Stats) -> f64 {
    stats.death_factor() * PLAYER_MORTALITY_MULTIPLIER
}

impl Game {
    pub fn new(rng: &mut impl Rng) -> Self {
        Game {
            player: Character::born(rng),
            pending_event: None,
        }
    }

    pub fn pending_event(&self) -> Option<LifeEvent> {
        self.pending_event
    }

    pub fn resolve_event_choice(&mut self, choice: u8) -> Result<LogEvent, EventChoiceError> {
        let event = self.pending_event.ok_or(EventChoiceError::NoPendingEvent)?;
        if choice > 1 {
            return Err(EventChoiceError::InvalidChoice);
        }

        match (event, choice) {
            (LifeEvent::Illness, 0) => {
                self.player.health = (self.player.health - 5).max(0);
            }
            (LifeEvent::Illness, 1) => {
                self.player.money -= 10;
                self.player.health = (self.player.health - 2).max(0);
            }
            (LifeEvent::Apprenticeship, 0) => {
                self.player.apprenticed = true;
                self.player.stats.add(Stat::Intellect, 5);
            }
            (LifeEvent::Apprenticeship, 1) => {}
            (LifeEvent::Graduation, 0) => {
                self.player.graduated = true;
            }
            (LifeEvent::Graduation, 1) => {}
            (LifeEvent::Marriage, 0) => {
                self.player.married = true;
                self.player.stats.add(Stat::Charisma, 2);
                self.player.reputation += 3;
            }
            (LifeEvent::Marriage, 1) => {}
            (LifeEvent::FamilyDebt, 0) => {
                self.player.money -= 10;
                self.player.reputation += 1;
            }
            (LifeEvent::FamilyDebt, 1) => {
                self.player.reputation -= 2;
            }
            (LifeEvent::MagicEncounter, 0) => {
                self.player.stats.add(Stat::Magic, 5);
                self.player.health = (self.player.health - 5).max(0);
            }
            (LifeEvent::MagicEncounter, 1) => {
                self.player.stats.add(Stat::Physical, 1);
            }
            _ => unreachable!("choice was validated"),
        }

        self.pending_event = None;
        Ok(LogEvent::LifeEventResolved { event, choice })
    }

    fn available_life_events(&self) -> Vec<LifeEvent> {
        let age = self.player.person.age;
        let mut available = vec![LifeEvent::Illness];
        let qualifies_for_apprenticeship = self.player.stats.get(Stat::Physical) >= 50
            && self.player.stats.get(Stat::Intellect) >= 50;
        if (12..18).contains(&age) && !self.player.apprenticed && qualifies_for_apprenticeship {
            available.push(LifeEvent::Apprenticeship);
        }
        if age >= 18
            && self.player.apprenticed
            && !self.player.graduated
            && qualifies_for_apprenticeship
        {
            available.push(LifeEvent::Graduation);
        }
        if age >= 16 && !self.player.married {
            available.push(LifeEvent::Marriage);
        }
        if age >= 12 {
            available.push(LifeEvent::FamilyDebt);
        }
        if age >= 10 {
            available.push(LifeEvent::MagicEncounter);
        }
        available
    }

    pub fn is_over(&self) -> bool {
        !self.player.person.alive
    }

    /// Le joueur aura-t-il l'âge de s'entraîner l'année qui vient ?
    pub fn can_train(&self) -> bool {
        !self.is_over() && self.player.person.age + 1 >= TRAINING_MIN_AGE
    }

    /// Le joueur pourra-t-il travailler cette année une fois qu'il aura vieilli ?
    pub fn can_work_hard(&self) -> bool {
        !self.is_over()
            && self.player.person.age + 1 >= 16
            && (!self.player.apprenticed || self.player.graduated)
    }

    /// Avance d'un an et renvoie ce qui s'est passé (le moteur n'affiche rien).
    /// `training` : le stat que le joueur choisit d'entraîner cette année (ou rien).
    pub fn next_year(&mut self, rng: &mut impl Rng, training: Option<Stat>) -> Vec<LogEvent> {
        self.next_year_with_effort(rng, training, false)
    }

    /// Avance d'un an, avec une option de travail intensif qui accélère les promotions.
    pub fn next_year_with_effort(
        &mut self,
        rng: &mut impl Rng,
        training: Option<Stat>,
        work_hard: bool,
    ) -> Vec<LogEvent> {
        let mut log = Vec::new();
        if self.is_over() {
            return log;
        }
        assert!(
            self.pending_event.is_none(),
            "the pending life event must be resolved before advancing the year"
        );

        // Le personnage : sa mortalité dépend de son Physique
        let factor = player_death_factor(&self.player.stats);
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

        log.extend(pay_annual_income(&mut self.player, work_hard));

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

        let available = self.available_life_events();
        if available.contains(&LifeEvent::Graduation) {
            self.pending_event = Some(LifeEvent::Graduation);
        } else if rng.random_bool(0.12) {
            self.pending_event = Some(available[rng.random_range(0..available.len())]);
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

    #[test]
    fn la_mortalite_du_joueur_est_reduite_aux_quarts() {
        for physical in [0, 50, 100] {
            let mut stats = Stats::uniform(50);
            stats.set(Stat::Physical, physical);
            assert_eq!(player_death_factor(&stats), stats.death_factor() * 0.25);
        }
    }

    #[test]
    fn accepter_un_mariage_enregistre_le_statut_et_applique_les_gains() {
        let mut rng = rand::rng();
        let mut game = Game::new(&mut rng);
        game.pending_event = Some(LifeEvent::Marriage);
        game.player.stats = Stats::uniform(50);

        assert_eq!(
            game.resolve_event_choice(0),
            Ok(LogEvent::LifeEventResolved {
                event: LifeEvent::Marriage,
                choice: 0,
            })
        );
        assert!(game.player.married);
        assert_eq!(game.player.stats.get(Stat::Charisma), 52);
        assert_eq!(game.player.reputation, 3);
        assert!(!game.available_life_events().contains(&LifeEvent::Marriage));
    }

    #[test]
    fn accepter_un_apprentissage_ne_le_repropose_pas() {
        let mut rng = rand::rng();
        let mut game = Game::new(&mut rng);
        game.player.person.age = 18;
        game.player.stats = Stats::uniform(50);
        game.pending_event = Some(LifeEvent::Apprenticeship);

        game.resolve_event_choice(0).unwrap();

        assert!(game.player.apprenticed);
        assert_eq!(game.player.stats.get(Stat::Intellect), 55);
        assert!(
            !game
                .available_life_events()
                .contains(&LifeEvent::Apprenticeship)
        );
    }

    #[test]
    fn les_offres_d_apprentissage_et_de_graduation_exigent_age_et_stats() {
        let mut rng = rand::rng();
        let mut game = Game::new(&mut rng);
        game.player.person.age = 17;
        game.player.stats = Stats::uniform(49);
        assert!(
            !game
                .available_life_events()
                .contains(&LifeEvent::Apprenticeship)
        );

        game.player.stats.set(Stat::Physical, 50);
        game.player.stats.set(Stat::Intellect, 50);
        assert!(
            game.available_life_events()
                .contains(&LifeEvent::Apprenticeship)
        );
        game.player.apprenticed = true;
        game.player.person.age = 18;
        assert!(
            game.available_life_events()
                .contains(&LifeEvent::Graduation)
        );

        game.player.stats.set(Stat::Intellect, 49);
        assert!(
            !game
                .available_life_events()
                .contains(&LifeEvent::Graduation)
        );
    }

    #[test]
    fn les_metiers_rapportent_un_salaire_et_le_travail_dur_accelere_les_promotions() {
        let mut rng = rand::rng();
        let mut player = Game::new(&mut rng).player;
        player.person.age = 16;
        player.class = "temple_servant".to_string();

        assert_eq!(
            pay_annual_income(&mut player, false),
            vec![LogEvent::CareerIncome { amount: 5 }]
        );
        assert_eq!(player.money, 5);

        for _ in 0..2 {
            pay_annual_income(&mut player, true);
        }
        assert_eq!(player.career_rank(), 1);
        assert_eq!(
            pay_annual_income(&mut player, false),
            vec![
                LogEvent::CareerPromotion { rank: 1 },
                LogEvent::CareerIncome { amount: 6 },
            ]
        );
        assert_eq!(player.money, 5 + 7 + 7 + 6);
    }

    #[test]
    fn accepter_la_graduation_enregistre_le_statut() {
        let mut rng = rand::rng();
        let mut game = Game::new(&mut rng);
        game.player.apprenticed = true;
        game.pending_event = Some(LifeEvent::Graduation);

        game.resolve_event_choice(0).unwrap();

        assert!(game.player.graduated);
    }

    #[test]
    fn un_choix_invalide_ne_consomme_pas_evenement() {
        let mut rng = rand::rng();
        let mut game = Game::new(&mut rng);
        game.pending_event = Some(LifeEvent::Illness);

        assert_eq!(
            game.resolve_event_choice(2),
            Err(EventChoiceError::InvalidChoice)
        );
        assert_eq!(game.pending_event(), Some(LifeEvent::Illness));
        assert_eq!(
            game.resolve_event_choice(0),
            Ok(LogEvent::LifeEventResolved {
                event: LifeEvent::Illness,
                choice: 0,
            })
        );
        assert_eq!(game.player.health, 95);
        assert_eq!(game.pending_event(), None);
    }
}
