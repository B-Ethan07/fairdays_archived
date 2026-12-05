use std::collections::{HashMap, HashSet};

use crate::activities;
use crate::appearance::Appearance;
use crate::career::{CareerEvent, careers};
use crate::character::Character;
use crate::education::{EducationEvent, Funding, Payer, UNIVERSITY_MIN_AGE};
use crate::event::{
    Choice, Effect, EventDef, Outcome, all_event_defs, event_def, pick_outcome, pick_weighted,
};
use crate::names::Gender;
use crate::person::Person;
use crate::stats::Stat;
use rand::{Rng, RngExt};
use serde::{Deserialize, Serialize};

/// Âge minimal (atteint pendant l'année) pour pouvoir s'entraîner.
pub const TRAINING_MIN_AGE: u32 = 6;
/// Gain tiré au hasard à chaque entraînement.
pub const TRAINING_GAIN_MIN: i32 = 1;
pub const TRAINING_GAIN_MAX: i32 = 3;
/// Le joueur subit un quart de la mortalité normale.
const PLAYER_MORTALITY_MULTIPLIER: f64 = 0.25;
/// Santé maximale.
pub const HEALTH_MAX: i32 = 100;
/// Probabilité par défaut qu'un événement aléatoire survienne dans l'année.
const DEFAULT_EVENT_CHANCE: f64 = 0.4;
/// Rang auquel on commence un métier obtenu par une offre (le rang 0 est l'apprenti).
const OFFER_START_RANK: usize = 1;

fn default_event_chance() -> f64 {
    DEFAULT_EVENT_CHANCE
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Game {
    pub player: Character,
    /// Id de l'événement à choix en attente de décision.
    #[serde(default)]
    pending_event: Option<String>,
    /// Drapeaux posés par les événements (`chronic_illness`...).
    #[serde(default)]
    pub(crate) flags: HashSet<String>,
    /// Âge du joueur lors de la dernière occurrence de chaque événement.
    #[serde(default)]
    pub(crate) event_history: HashMap<String, u32>,
    /// Probabilité qu'un événement aléatoire survienne chaque année.
    #[serde(default = "default_event_chance")]
    pub event_chance: f64,
}

/// Ce qui s'est passé pendant une année. Le moteur ne produit aucun texte :
/// c'est la couche d'affichage (i18n) qui transforme ces faits en phrases.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(tsify_next::Tsify))]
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
    /// Salaire, promotion, licenciement ou embauche.
    Career(CareerEvent),
    /// Résultat d'un événement de vie. `choice_id` vaut None pour un événement
    /// passif ; `effects` contient les valeurs réellement appliquées.
    Education(EducationEvent),
    EventOutcome {
        event_id: String,
        choice_id: Option<String>,
        outcome: usize,
        effects: Vec<Effect>,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EventChoiceError {
    NoPendingEvent,
    InvalidChoice,
}

fn work_year(player: &mut Character, rng: &mut impl Rng, work_hard: bool) -> Vec<LogEvent> {
    // On ne travaille pas pendant les études.
    if player.education.in_school() {
        return Vec::new();
    }
    let level = player
        .career
        .data()
        .map_or(0, |career| player.education.level_for(career));
    let events = player
        .career
        .yearly(rng, &player.stats, player.person.age, work_hard, level);
    player.money += events.iter().map(CareerEvent::income).sum::<i32>();
    events.into_iter().map(LogEvent::Career).collect()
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
            flags: HashSet::new(),
            event_history: HashMap::new(),
            event_chance: DEFAULT_EVENT_CHANCE,
        }
    }

    pub fn has_flag(&self, flag: &str) -> bool {
        self.flags.contains(flag)
    }
    /// Qui paierait l'université dans cette filière (None : personne).
    pub fn university_funding(&self, filiere: &str) -> Option<Funding> {
        let p = &self.player;
        let parent_alive = p.family.father.alive || p.family.mother.alive;
        p.education.university_funding(
            p.culture,
            &p.class,
            filiere,
            p.family.estate,
            parent_alive,
            p.money,
        )
    }

    /// Âge, condition d'entrée de la culture et financement réunis.
    pub fn can_start_university(&self, filiere: &str) -> bool {
        let p = &self.player;
        p.person.age >= UNIVERSITY_MIN_AGE
            && p.education
                .can_start_university(p.culture, filiere, &p.stats)
            && self.university_funding(filiere).is_some()
    }

    /// L'événement à choix en attente, s'il y en a un.
    pub fn pending_event(&self) -> Option<&'static EventDef> {
        self.pending_event.as_deref().and_then(event_def)
    }

    /// Les choix proposés au joueur (ceux dont les conditions sont remplies),
    /// dans l'ordre du JSON. L'index passé à `resolve_event_choice` s'y rapporte.
    pub fn pending_choices(&self) -> Vec<&'static Choice> {
        match self.pending_event() {
            Some(def) => def
                .choices
                .iter()
                .filter(|c| c.is_available(self))
                .collect(),
            None => Vec::new(),
        }
    }

    /// Applique le choix `index` (parmi `pending_choices`) et tire son résultat.
    pub fn resolve_event_choice(
        &mut self,
        rng: &mut impl Rng,
        index: usize,
    ) -> Result<LogEvent, EventChoiceError> {
        let def = self
            .pending_event()
            .ok_or(EventChoiceError::NoPendingEvent)?;
        let choice = self
            .pending_choices()
            .get(index)
            .copied()
            .ok_or(EventChoiceError::InvalidChoice)?;

        let log = self.apply_outcome(&def.id, Some(&choice.id), &choice.outcomes, rng);
        self.pending_event = None;
        Ok(log)
    }

    /// Applique un effet et renvoie ce qui a réellement changé.
    fn apply_effect(&mut self, effect: &Effect) -> Effect {
        let p = &mut self.player;
        match effect {
            Effect::Health(n) => {
                let before = p.health;
                p.health = (p.health + n).clamp(0, HEALTH_MAX);
                Effect::Health(p.health - before)
            }
            Effect::Money(n) => {
                // L'argent ne passe jamais sous zéro à cause d'un événement.
                let applied = (*n).max(-p.money.max(0));
                p.money += applied;
                Effect::Money(applied)
            }
            Effect::Reputation(n) => {
                p.reputation += n;
                Effect::Reputation(*n)
            }
            Effect::Stat(stat, n) => {
                let before = p.stats.get(*stat);
                let after = p.stats.add(*stat, *n);
                Effect::Stat(*stat, after - before)
            }
            Effect::SetFlag(flag) => {
                self.flags.insert(flag.clone());
                effect.clone()
            }
            Effect::ClearFlag(flag) => {
                self.flags.remove(flag);
                effect.clone()
            }
            Effect::Marry => {
                p.married = true;
                Effect::Marry
            }
            Effect::Apprentice => {
                let career = careers().family_trade(&p.class).career.clone();
                p.education.leave(); // l'apprentissage remplace le secondaire
                p.career.begin_apprenticeship(&career);
                Effect::Apprentice
            }
            Effect::Graduate => {
                if p.career.is_apprentice() {
                    if let Some(career) = p.career.career.clone() {
                        p.education.add_certificate(&career);
                    }
                }
                p.career.graduate();
                Effect::Graduate
            }
            Effect::StartCareer(career) => {
                p.career.start_career(career, OFFER_START_RANK, &p.class);
                effect.clone()
            }
            Effect::ChooseTrack(filiere) => {
                p.education.choose_track(p.culture, filiere);
                effect.clone()
            }
            Effect::LeaveSchool => {
                p.education.leave();
                Effect::LeaveSchool
            }
            Effect::StartUniversity(filiere) => {
                let Some(funding) = self.university_funding(filiere) else {
                    return effect.clone();
                };
                let culture = self.player.culture;
                if !self.player.education.start_university(culture, filiere) {
                    return effect.clone();
                }
                match funding.payer {
                    Payer::Family => self.player.family.estate -= funding.amount,
                    Payer::Player => self.player.money -= funding.amount,
                    Payer::Free | Payer::Scholarship => {}
                }
                self.player.career.quit();
                Effect::Tuition {
                    payer: funding.payer,
                    amount: funding.amount,
                }
            }
            Effect::Tuition { .. } => effect.clone(),
            Effect::QuitCareer => {
                p.career.quit();
                Effect::QuitCareer
            }
        }
    }

    pub(crate) fn apply_outcome(
        &mut self,
        event_id: &str,
        choice_id: Option<&str>,
        outcomes: &[Outcome],
        rng: &mut impl Rng,
    ) -> LogEvent {
        let index = pick_outcome(outcomes, rng);
        let effects = outcomes[index]
            .effects
            .iter()
            .map(|effect| self.apply_effect(effect))
            .collect();
        LogEvent::EventOutcome {
            event_id: event_id.to_string(),
            choice_id: choice_id.map(str::to_string),
            outcome: index,
            effects,
        }
    }

    /// Tire éventuellement un événement de vie pour l'année. Un événement passif
    /// est appliqué tout de suite ; un événement à choix devient `pending_event`.
    fn roll_life_event(&mut self, rng: &mut impl Rng) -> Vec<LogEvent> {
        let defs = all_event_defs();

        let forced = defs.iter().find(|d| d.forced && d.is_available(self));
        let chosen = match forced {
            Some(def) => Some(def),
            None if rng.random_bool(self.event_chance.clamp(0.0, 1.0)) => {
                let pool: Vec<&EventDef> = defs
                    .iter()
                    .filter(|d| !d.forced && d.is_available(self))
                    .collect();
                if pool.is_empty() {
                    None
                } else {
                    let weights: Vec<u32> = pool.iter().map(|d| d.weight).collect();
                    Some(pool[pick_weighted(&weights, rng)])
                }
            }
            None => None,
        };

        let Some(def) = chosen else {
            return Vec::new();
        };
        self.event_history
            .insert(def.id.clone(), self.player.person.age);

        if def.is_passive() {
            vec![self.apply_outcome(&def.id, None, &def.outcomes, rng)]
        } else {
            self.pending_event = Some(def.id.clone());
            Vec::new()
        }
    }

    pub fn is_over(&self) -> bool {
        !self.player.person.alive
    }

    /// Le joueur aura-t-il l'âge de s'entraîner l'année qui vient ?
    pub fn can_train(&self) -> bool {
        !self.is_over() && self.player.person.age + 1 >= TRAINING_MIN_AGE
    }

    /// Le joueur pourra-t-il travailler cette année une fois qu'il aura vieilli ?
    /// Un apprenti ne peut pas encore travailler dur.
    pub fn can_work_hard(&self) -> bool {
        !self.is_over()
            && self.player.person.age + 1 >= crate::career::WORK_MIN_AGE
            && !self.player.career.is_apprentice()
            && !self.player.education.in_school()
    }

    /// Le joueur étudiera-t-il l'année prochaine ? (étudier dur n'a de sens qu'à l'école)
    pub fn can_study_hard(&self) -> bool {
        !self.is_over()
            && self
                .player
                .education
                .studies_in_year(self.player.person.age + 1)
    }

    /// Avance d'un an et renvoie ce qui s'est passé (le moteur n'affiche rien).
    /// `training` : le stat que le joueur choisit d'entraîner cette année (ou rien).
    /// `activity` : l'activité que le joueur choisit de faire cette année (ou rien).
    pub fn next_year(&mut self, rng: &mut impl Rng, training: Option<Stat>) -> Vec<LogEvent> {
        self.next_year_with_effort(rng, training, None, false, false)
    }

    /// Avance d'un an, avec une option de travail intensif qui améliore la
    /// performance (promotions plus rapides) et le salaire.
    pub fn next_year_with_effort(
        &mut self,
        rng: &mut impl Rng,
        training: Option<Stat>,
        activity: Option<&str>,
        work_hard: bool,
        study_hard: bool,
    ) -> Vec<LogEvent> {
        let mut log = Vec::new();
        if self.is_over() {
            return log;
        }
        // Une sauvegarde peut référencer un événement qui n'existe plus : on l'oublie.
        if self.pending_event.is_some() && self.pending_event().is_none() {
            self.pending_event = None;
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
        if let Some(id) = activity {
            if let Some(entry) = activities::perform(self, rng, id) {
                log.push(entry);
            }
        }
        // École : primaire, secondaire, université
        let p = &mut self.player;
        let school = p
            .education
            .yearly(rng, &mut p.stats, p.person.age, p.culture, study_hard);
        log.extend(school.into_iter().map(LogEvent::Education));

        // Carrière : salaire, promotion, licenciement
        log.extend(work_year(&mut self.player, rng, work_hard));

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
            let look = Appearance::inherit(
                rng,
                &family.father.appearance,
                &family.mother.appearance,
                &self.player.culture.data().appearance,
            );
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

        // Événement de vie : passif (appliqué ici) ou à choix (en attente)
        log.extend(self.roll_life_event(rng));

        log
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::career::{Apprenticeship, CareerState};
    use crate::education::{Diploma, Stage};
    use crate::event::Condition;
    use crate::names::Culture;
    use crate::stats::{STAT_MAX, Stats};

    /// Crée des parties jusqu'à ce que le joueur survive à l'année (la mort est aléatoire).
    /// Les événements aléatoires sont désactivés pour ne pas modifier les stats.
    fn annee_survecue(age: u32, stats: Stats, training: Option<Stat>) -> (Game, Vec<LogEvent>) {
        let mut rng = rand::rng();
        loop {
            let mut game = Game::new(&mut rng);
            game.event_chance = 0.0;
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

    /// Partie de test avec un événement à choix déjà en attente.
    fn partie_avec_evenement(id: &str) -> Game {
        let mut rng = rand::rng();
        let mut game = Game::new(&mut rng);
        game.event_chance = 0.0;
        game.pending_event = Some(id.to_string());
        game
    }

    /// Joueur de 16 ans, serviteur du temple, stats à 50 : performance entre 40 et 60,
    /// donc ni licenciement ni promotion en une seule année.
    fn serviteur() -> Character {
        let mut rng = rand::rng();
        let mut player = Game::new(&mut rng).player;
        player.person.age = 16;
        player.class = "temple_servant".to_string();
        player.career = CareerState::family_entry("temple_servant");
        player.stats = Stats::uniform(50);
        player.money = 0;
        player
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
    fn on_ne_peut_etudier_dur_qu_a_l_ecole() {
        let mut rng = rand::rng();
        let mut game = Game::new(&mut rng);
        game.player.person.age = 12;
        assert!(!game.can_study_hard());

        game.player.education.stage = Stage::Secondary;
        assert!(game.can_study_hard());
        game.player.person.age = 17; // à 18 ans, le secondaire est fini
        assert!(!game.can_study_hard());

        game.player.education.stage = Stage::University;
        assert!(game.can_study_hard());
        assert!(!game.can_work_hard());
    }

    #[test]
    fn quitter_l_ecole_a_16_ans_ne_donne_pas_de_diplome() {
        let mut rng = rand::rng();
        let mut game = partie_avec_evenement("stay_or_leave");
        game.player.person.age = 16;
        game.player.education.stage = Stage::Secondary;
        game.player.education.filiere = Some("codex".to_string());

        game.resolve_event_choice(&mut rng, 1).unwrap(); // « leave »

        assert!(!game.player.education.in_school());
        assert!(game.player.education.diplomas.is_empty());
    }

    #[test]
    fn choisir_sa_filiere_change_la_filiere_suivie() {
        let mut rng = rand::rng();
        let mut game = partie_avec_evenement("choose_track");
        game.player.culture = Culture::Atheria;
        game.player.education.stage = Stage::Secondary;
        let ids: Vec<_> = game
            .pending_choices()
            .iter()
            .map(|c| c.id.as_str())
            .collect();
        assert_eq!(ids, ["codex", "anvil", "flow"]); // pas de Root hors d'Eldhor

        game.resolve_event_choice(&mut rng, 1).unwrap();
        assert_eq!(game.player.education.filiere.as_deref(), Some("anvil"));
    }

    #[test]
    fn l_entree_dans_la_vie_active_depend_des_diplomes() {
        let mut game = partie_avec_evenement("career_entry");
        game.player.culture = Culture::Atheria;
        game.player.class = "temple_servant".to_string();
        game.player.person.age = 18;
        game.player.career = CareerState::default();
        game.player.family.estate = 0;
        game.player.money = 0;
        let ids = |game: &Game| -> Vec<String> {
            game.pending_choices()
                .iter()
                .map(|c| c.id.clone())
                .collect()
        };

        let sans_diplome = ids(&game);
        assert!(sans_diplome.contains(&"enter_laborer".to_string()));
        assert!(sans_diplome.contains(&"enter_provider".to_string()));
        assert!(!sans_diplome.contains(&"enter_soldier".to_string()));
        assert!(!sans_diplome.contains(&"enter_noble".to_string()));
        assert!(!sans_diplome.contains(&"study_codex".to_string())); // rien pour payer

        game.player.education.diplomas.push(Diploma {
            filiere: "codex".to_string(),
            level: 1,
        });
        let avec_diplome = ids(&game);
        assert!(avec_diplome.contains(&"enter_official".to_string()));
        assert!(avec_diplome.contains(&"enter_clergy".to_string()));
        assert!(avec_diplome.contains(&"enter_craft".to_string()));
        assert!(!avec_diplome.contains(&"enter_soldier".to_string()));
    }

    #[test]
    fn l_universite_est_payee_par_la_famille_et_fait_quitter_le_metier() {
        let mut rng = rand::rng();
        let mut game = Game::new(&mut rng);
        game.player.culture = Culture::Atheria;
        game.player.class = "temple_servant".to_string();
        game.player.person.age = 18;
        game.player.career = CareerState::family_entry("temple_servant");
        game.player.family.father.alive = true;
        game.player.family.estate = 100;
        game.player.money = 0;

        // Cursus de codex à Atheria : 4 ans à 6 deniers.
        let applied = game.apply_effect(&Effect::StartUniversity("codex".to_string()));

        assert_eq!(
            applied,
            Effect::Tuition {
                payer: Payer::Family,
                amount: 24
            }
        );
        assert_eq!(game.player.family.estate, 76);
        assert_eq!(game.player.education.stage, Stage::University);
        assert!(!game.player.career.is_employed());
    }

    #[test]
    fn sans_financement_l_inscription_est_refusee() {
        let mut rng = rand::rng();
        let mut game = Game::new(&mut rng);
        game.player.culture = Culture::Atheria;
        game.player.class = "temple_servant".to_string();
        game.player.career = CareerState::family_entry("temple_servant");
        game.player.family.estate = 0;
        game.player.money = 0;

        let effect = Effect::StartUniversity("codex".to_string());
        assert_eq!(game.apply_effect(&effect), effect);
        assert!(!game.player.education.in_school());
        assert!(game.player.career.is_employed());
    }

    #[test]
    fn la_condition_diplome_compare_filiere_et_niveau() {
        let mut rng = rand::rng();
        let mut game = Game::new(&mut rng);
        game.player.education.diplomas.push(Diploma {
            filiere: "codex".to_string(),
            level: 1,
        });
        assert!(Condition::Diploma("codex".to_string(), 1).holds(&game));
        assert!(!Condition::Diploma("codex".to_string(), 2).holds(&game));
        assert!(!Condition::Diploma("anvil".to_string(), 1).holds(&game));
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
        let mut game = partie_avec_evenement("marriage");
        game.player.person.age = 20;
        game.player.stats = Stats::uniform(50);
        game.player.reputation = 0;

        let log = game.resolve_event_choice(&mut rng, 0).unwrap();

        assert!(matches!(
            &log,
            LogEvent::EventOutcome { event_id, choice_id: Some(c), .. }
                if event_id == "marriage" && c == "accept"
        ));
        assert!(game.player.married);
        assert!(game.player.reputation >= 2);
        assert!(game.pending_event().is_none());
        assert!(!event_def("marriage").unwrap().is_available(&game));
    }

    #[test]
    fn accepter_un_apprentissage_ne_le_repropose_pas() {
        let mut rng = rand::rng();
        let mut game = partie_avec_evenement("apprenticeship_offer");
        game.player.person.age = 14;
        game.player.stats = Stats::uniform(50);

        game.resolve_event_choice(&mut rng, 0).unwrap();

        assert!(game.player.career.is_apprentice());
        assert_eq!(game.player.career.rank, 0);
        assert_eq!(game.player.stats.get(Stat::Intellect), 55);
        assert!(
            !event_def("apprenticeship_offer")
                .unwrap()
                .is_available(&game)
        );
    }

    #[test]
    fn l_offre_d_apprentissage_exige_age_et_stats() {
        let mut rng = rand::rng();
        let mut game = Game::new(&mut rng);
        let offre = event_def("apprenticeship_offer").unwrap();

        game.player.person.age = 17;
        game.player.stats = Stats::uniform(49);
        assert!(!offre.is_available(&game));

        game.player.stats.set(Stat::Physical, 50);
        game.player.stats.set(Stat::Intellect, 50);
        assert!(offre.is_available(&game));

        game.player.person.age = 18;
        assert!(!offre.is_available(&game));
    }

    #[test]
    fn la_graduation_est_proposee_a_18_ans_aux_apprentis_qualifies() {
        let mut rng = rand::rng();
        let mut game = Game::new(&mut rng);
        let graduation = event_def("graduation").unwrap();

        game.player.person.age = 18;
        game.player.stats = Stats::uniform(50);
        assert!(!graduation.is_available(&game));

        game.player.career.apprenticeship = Apprenticeship::Ongoing;
        assert!(graduation.is_available(&game));

        game.player.stats.set(Stat::Intellect, 49);
        assert!(!graduation.is_available(&game));
    }

    #[test]
    fn accepter_la_graduation_enregistre_le_statut_et_donne_un_rang() {
        let mut rng = rand::rng();
        let mut game = partie_avec_evenement("graduation");
        game.player.class = "temple_servant".to_string();
        game.player.career.begin_apprenticeship("laborer");
        game.resolve_event_choice(&mut rng, 0).unwrap();

        assert_eq!(game.player.career.apprenticeship, Apprenticeship::Graduated);
        assert!(!game.player.career.is_apprentice());
        assert_eq!(game.player.career.rank_id(), Some("hand"));
    }

    #[test]
    fn un_apprenti_gagne_un_petit_salaire_et_ne_travaille_pas_dur() {
        let mut rng = rand::rng();
        let mut player = serviteur();
        player.person.age = 14;
        player.career.begin_apprenticeship("laborer");

        let log = work_year(&mut player, &mut rng, true);

        assert_eq!(
            log,
            vec![LogEvent::Career(CareerEvent::ApprenticeIncome {
                amount: 5
            })]
        );
        assert_eq!(player.money, 5);

        let mut game = Game::new(&mut rng);
        game.player = player;
        game.player.person.age = 15;
        assert!(!game.can_work_hard());
    }

    #[test]
    fn le_metier_rapporte_un_salaire_et_le_travail_dur_le_majore() {
        let mut rng = rand::rng();
        let mut player = serviteur();

        assert_eq!(
            work_year(&mut player, &mut rng, false),
            vec![LogEvent::Career(CareerEvent::Income { amount: 6 })]
        );
        assert_eq!(player.money, 6);

        // Travailler dur : +50 % de salaire (9 au lieu de 6).
        // La performance est plus haute (55 à 75) : toujours pas de licenciement.
        let log = work_year(&mut player, &mut rng, true);
        assert!(log.contains(&LogEvent::Career(CareerEvent::Income { amount: 9 })));
        assert_eq!(player.money, 6 + 9);
    }

    #[test]
    fn un_enfant_ne_gagne_rien() {
        let mut rng = rand::rng();
        let mut player = serviteur();
        player.person.age = 12;
        assert!(work_year(&mut player, &mut rng, false).is_empty());
        assert_eq!(player.money, 0);
    }

    #[test]
    fn accepter_une_offre_de_marchand_change_de_metier() {
        let mut rng = rand::rng();
        let mut game = partie_avec_evenement("merchant_offer");
        game.player.career = CareerState::family_entry(&game.player.class);
        game.resolve_event_choice(&mut rng, 0).unwrap();

        assert_eq!(game.player.career.career.as_deref(), Some("merchant"));
        assert_eq!(game.player.career.rank_id(), Some("peddler"));
        assert!(!event_def("merchant_offer").unwrap().is_available(&game));
    }

    #[test]
    fn un_choix_non_finance_n_est_pas_propose() {
        let mut game = partie_avec_evenement("illness");
        game.player.money = 0;
        let ids: Vec<_> = game
            .pending_choices()
            .iter()
            .map(|c| c.id.as_str())
            .collect();
        assert_eq!(ids, ["rest"]);

        game.player.money = 10;
        let ids: Vec<_> = game
            .pending_choices()
            .iter()
            .map(|c| c.id.as_str())
            .collect();
        assert_eq!(ids, ["rest", "healer"]);
    }

    #[test]
    fn l_argent_ne_devient_jamais_negatif() {
        let mut rng = rand::rng();
        let mut game = Game::new(&mut rng);
        game.player.money = 3;

        let applied = game.apply_effect(&Effect::Money(-8));

        assert_eq!(applied, Effect::Money(-3));
        assert_eq!(game.player.money, 0);
    }

    #[test]
    fn la_sante_reste_entre_zero_et_le_maximum() {
        let mut rng = rand::rng();
        let mut game = Game::new(&mut rng);
        game.player.health = 98;
        assert_eq!(
            game.apply_effect(&Effect::Health(5)),
            Effect::Health(HEALTH_MAX - 98)
        );
        assert_eq!(
            game.apply_effect(&Effect::Health(-500)),
            Effect::Health(-HEALTH_MAX)
        );
        assert_eq!(game.player.health, 0);
    }

    #[test]
    fn un_choix_invalide_ne_consomme_pas_evenement() {
        let mut rng = rand::rng();
        let mut game = partie_avec_evenement("illness");
        game.player.money = 0;

        // Sans argent, seul « se reposer » est proposé : l'index 1 est invalide.
        assert_eq!(
            game.resolve_event_choice(&mut rng, 1),
            Err(EventChoiceError::InvalidChoice)
        );
        assert!(game.pending_event().is_some());

        let health = game.player.health;
        assert!(game.resolve_event_choice(&mut rng, 0).is_ok());
        assert!(game.player.health < health);
        assert!(game.pending_event().is_none());
        assert_eq!(
            game.resolve_event_choice(&mut rng, 0),
            Err(EventChoiceError::NoPendingEvent)
        );
    }
}
