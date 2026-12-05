use std::sync::OnceLock;

use rand::{Rng, RngExt};
use serde::{Deserialize, Serialize};

use crate::career::{Apprenticeship, can_enter};
use crate::education::{Payer, Stage, education};
use crate::game::Game;
use crate::stats::Stat;

/// Changement appliqué au personnage. Les valeurs sont celles du JSON ;
/// le journal (`LogEvent::EventOutcome`) contient les valeurs réellement appliquées
/// (après plafonds : santé bornée, argent jamais négatif...).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
#[cfg_attr(feature = "ts", derive(tsify_next::Tsify))]
pub enum Effect {
    Health(i32),
    Money(i32),
    Reputation(i32),
    Stat(Stat, i32),
    SetFlag(String),
    ClearFlag(String),
    Marry,
    /// Entre en apprentissage dans le métier de la famille.
    Apprentice,
    /// Termine l'apprentissage (rang d'entrée dans le métier appris).
    Graduate,
    /// Prend un nouvel emploi (id de `careers.json`) au rang d'entrée.
    /// Le métier de la famille est toujours permis ; la noblesse ne l'est que par elle.
    StartCareer(String),
    /// Démissionne : le personnage n'a plus de métier.
    QuitCareer,
    /// Change de filière au secondaire (id de `education.json`).
    ChooseTrack(String),
    /// Quitte l'école sans diplôme.
    LeaveSchool,
    /// S'inscrit à l'université dans cette filière : paie les frais (voir
    /// `EducationState::university_funding`) et quitte le métier actuel.
    StartUniversity(String),
    /// Résultat appliqué de `StartUniversity` : qui a payé et combien.
    /// Produit par le moteur, à ne pas écrire dans le JSON.
    Tuition {
        payer: Payer,
        amount: i32,
    },
}

/// Condition qui doit être vraie pour qu'un événement ou un choix soit disponible.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Condition {
    MoneyMin(i32),
    HealthBelow(i32),
    ReputationMin(i32),
    StatAtLeast(Stat, i32),
    StatBelow(Stat, i32),
    ClassIn(Vec<String>),
    CultureIn(Vec<String>),
    HasFlag(String),
    NotFlag(String),
    HasSibling,
    Married,
    NotMarried,
    /// A commencé un apprentissage (en cours ou terminé).
    Apprenticed,
    NotApprenticed,
    Graduated,
    NotGraduated,
    /// A un emploi.
    HasCareer,
    NoCareer,
    /// Le métier actuel fait partie de la liste.
    CareerIn(Vec<String>),
    /// Le métier actuel n'est pas dans la liste (vrai aussi sans emploi).
    CareerNotIn(Vec<String>),
    /// Est à cette étape scolaire (`primary`, `secondary`, `university`).
    InStage(Stage),
    /// N'est pas scolarisé.
    NotInSchool,
    /// Détient un diplôme de cette filière d'au moins ce niveau.
    Diploma(String, u8),
    /// Est au secondaire et sa culture propose cette filière.
    TrackOpen(String),
    /// Ne suit pas actuellement cette filière.
    NotOnTrack(String),
    /// Sa culture propose plusieurs filières au secondaire.
    HasTrackChoice,
    /// Peut entrer dans ce métier au rang d'entrée (diplôme ou métier de la famille).
    CanEnter(String),
    /// Peut s'inscrire à l'université dans cette filière (âge, condition d'entrée, financement).
    CanStartUniversity(String),
    /// Peut s'inscrire à l'université dans au moins une filière.
    CanStudy,
}

impl Condition {
    pub fn holds(&self, game: &Game) -> bool {
        let p = &game.player;
        let current_career = p.career.career.as_ref();
        match self {
            Condition::MoneyMin(n) => p.money >= *n,
            Condition::HealthBelow(n) => p.health < *n,
            Condition::ReputationMin(n) => p.reputation >= *n,
            Condition::StatAtLeast(stat, n) => p.stats.get(*stat) >= *n,
            Condition::StatBelow(stat, n) => p.stats.get(*stat) < *n,
            Condition::ClassIn(ids) => ids.iter().any(|id| *id == p.class),
            Condition::CultureIn(ids) => ids.iter().any(|id| id == p.culture.id()),
            Condition::HasFlag(flag) => game.flags.contains(flag),
            Condition::NotFlag(flag) => !game.flags.contains(flag),
            Condition::HasSibling => p.family.siblings.iter().any(|s| s.alive),
            Condition::Married => p.married,
            Condition::NotMarried => !p.married,
            Condition::Apprenticed => p.career.apprenticeship != Apprenticeship::Never,
            Condition::NotApprenticed => p.career.apprenticeship == Apprenticeship::Never,
            Condition::Graduated => p.career.apprenticeship == Apprenticeship::Graduated,
            Condition::NotGraduated => p.career.apprenticeship != Apprenticeship::Graduated,
            Condition::HasCareer => p.career.is_employed(),
            Condition::NoCareer => !p.career.is_employed(),
            Condition::CareerIn(ids) => current_career.is_some_and(|c| ids.contains(c)),
            Condition::CareerNotIn(ids) => !current_career.is_some_and(|c| ids.contains(c)),
            Condition::InStage(stage) => p.education.stage == *stage,
            Condition::NotInSchool => !p.education.in_school(),
            Condition::Diploma(filiere, level) => p
                .education
                .diplomas
                .iter()
                .any(|d| d.filiere == *filiere && d.level >= *level),
            Condition::TrackOpen(filiere) => p.education.track_open(p.culture, filiere),
            Condition::NotOnTrack(filiere) => p.education.filiere.as_ref() != Some(filiere),
            Condition::HasTrackChoice => {
                education().culture(p.culture).secondary.filieres.len() > 1
            }
            Condition::CanEnter(career) => {
                can_enter(career, &p.class, p.education.level_of(career))
            }
            Condition::CanStartUniversity(filiere) => game.can_start_university(filiere),
            Condition::CanStudy => education()
                .culture(p.culture)
                .university
                .filieres
                .iter()
                .any(|track| game.can_start_university(&track.id)),
        }
    }
}

fn default_weight() -> u32 {
    1
}

fn default_outcome_weight() -> u32 {
    100
}

/// Un résultat possible. Les poids sont relatifs au sein d'une même liste.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Outcome {
    #[serde(default = "default_outcome_weight")]
    pub weight: u32,
    #[serde(default)]
    pub effects: Vec<Effect>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Choice {
    pub id: String,
    /// Le choix n'est proposé que si toutes ces conditions sont vraies.
    #[serde(default)]
    pub requires: Vec<Condition>,
    pub outcomes: Vec<Outcome>,
}

impl Choice {
    pub fn is_available(&self, game: &Game) -> bool {
        self.requires.iter().all(|c| c.holds(game))
    }
}

/// Un événement de vie. Sans `choices` il est passif : un résultat est tiré
/// et appliqué tout de suite. Avec `choices`, le joueur doit décider.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct EventDef {
    pub id: String,
    #[serde(default = "default_weight")]
    pub weight: u32,
    #[serde(default)]
    pub min_age: u32,
    #[serde(default)]
    pub max_age: Option<u32>,
    /// Nombre d'années minimum avant que l'événement puisse revenir.
    #[serde(default)]
    pub cooldown: u32,
    /// Ne se produit qu'une seule fois par vie.
    #[serde(default)]
    pub once: bool,
    /// Prioritaire sur le tirage au sort dès qu'il est disponible.
    #[serde(default)]
    pub forced: bool,
    #[serde(default)]
    pub conditions: Vec<Condition>,
    #[serde(default)]
    pub outcomes: Vec<Outcome>,
    #[serde(default)]
    pub choices: Vec<Choice>,
}

impl EventDef {
    pub fn is_passive(&self) -> bool {
        self.choices.is_empty()
    }

    pub fn is_available(&self, game: &Game) -> bool {
        let age = game.player.person.age;
        if age < self.min_age || self.max_age.is_some_and(|max| age > max) {
            return false;
        }
        if let Some(&last_age) = game.event_history.get(&self.id) {
            if self.once || age.saturating_sub(last_age) < self.cooldown {
                return false;
            }
        }
        if !self.conditions.iter().all(|c| c.holds(game)) {
            return false;
        }
        self.is_passive() || self.choices.iter().any(|c| c.is_available(game))
    }
}

/// Tire un index selon les poids.
pub fn pick_weighted(weights: &[u32], rng: &mut impl Rng) -> usize {
    let total: u32 = weights.iter().sum();
    assert!(total > 0, "la somme des poids doit être positive");
    let mut roll = rng.random_range(0..total);
    for (i, w) in weights.iter().enumerate() {
        if roll < *w {
            return i;
        }
        roll -= *w;
    }
    unreachable!("roll < total")
}

pub fn pick_outcome(outcomes: &[Outcome], rng: &mut impl Rng) -> usize {
    let weights: Vec<u32> = outcomes.iter().map(|o| o.weight).collect();
    pick_weighted(&weights, rng)
}

const EVENT_FILES: [&str; 7] = [
    include_str!("../data/events/health.json"),
    include_str!("../data/events/family.json"),
    include_str!("../data/events/work.json"),
    include_str!("../data/events/magic.json"),
    include_str!("../data/events/world.json"),
    include_str!("../data/events/career.json"),
    include_str!("../data/events/education.json"),
];

pub fn all_event_defs() -> &'static [EventDef] {
    static DEFS: OnceLock<Vec<EventDef>> = OnceLock::new();
    DEFS.get_or_init(|| {
        EVENT_FILES
            .iter()
            .flat_map(|raw| {
                serde_json::from_str::<Vec<EventDef>>(raw).expect("fichier d'événements invalide")
            })
            .collect()
    })
}

pub fn event_def(id: &str) -> Option<&'static EventDef> {
    all_event_defs().iter().find(|d| d.id == id)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::career::careers;

    fn outcomes_valid(outcomes: &[Outcome]) -> bool {
        !outcomes.is_empty() && outcomes.iter().map(|o| o.weight).sum::<u32>() > 0
    }

    #[test]
    fn les_ids_d_evenements_sont_uniques() {
        let defs = all_event_defs();
        for (i, d) in defs.iter().enumerate() {
            assert!(
                defs[i + 1..].iter().all(|other| other.id != d.id),
                "id en double : {}",
                d.id
            );
        }
    }

    #[test]
    fn chaque_evenement_est_bien_forme() {
        for d in all_event_defs() {
            assert!(d.weight > 0 || d.forced, "{} : poids nul", d.id);
            if d.is_passive() {
                assert!(
                    outcomes_valid(&d.outcomes),
                    "{} : résultats invalides",
                    d.id
                );
            } else {
                assert!(
                    d.outcomes.is_empty(),
                    "{} : choix ET résultats directs",
                    d.id
                );
                for (i, c) in d.choices.iter().enumerate() {
                    assert!(
                        outcomes_valid(&c.outcomes),
                        "{}.{} : résultats invalides",
                        d.id,
                        c.id
                    );
                    assert!(
                        d.choices[i + 1..].iter().all(|o| o.id != c.id),
                        "{} : choix en double {}",
                        d.id,
                        c.id
                    );
                }
            }
        }
    }

    #[test]
    fn les_evenements_ne_referencent_que_des_metiers_et_filieres_connus() {
        let metier = |id: &String| careers().get(id).is_some();
        let filiere = |id: &String| education().filiere(id).is_some();
        for d in all_event_defs() {
            let conditions = d
                .conditions
                .iter()
                .chain(d.choices.iter().flat_map(|c| c.requires.iter()));
            for cond in conditions {
                match cond {
                    Condition::CareerIn(ids) | Condition::CareerNotIn(ids) => {
                        assert!(ids.iter().all(metier), "{} : métier inconnu", d.id);
                    }
                    Condition::CanEnter(id) => {
                        assert!(metier(id), "{} : métier inconnu {id}", d.id);
                    }
                    Condition::Diploma(id, _)
                    | Condition::TrackOpen(id)
                    | Condition::NotOnTrack(id)
                    | Condition::CanStartUniversity(id) => {
                        assert!(filiere(id), "{} : filière inconnue {id}", d.id);
                    }
                    _ => {}
                }
            }
            let outcomes = d
                .outcomes
                .iter()
                .chain(d.choices.iter().flat_map(|c| c.outcomes.iter()));
            for outcome in outcomes {
                for effect in &outcome.effects {
                    match effect {
                        Effect::StartCareer(id) => {
                            assert!(metier(id), "{} : métier inconnu {id}", d.id);
                        }
                        Effect::ChooseTrack(id) | Effect::StartUniversity(id) => {
                            assert!(filiere(id), "{} : filière inconnue {id}", d.id);
                        }
                        Effect::Tuition { .. } => {
                            panic!("{} : `tuition` est produit par le moteur", d.id)
                        }
                        _ => {}
                    }
                }
            }
        }
    }

    #[test]
    fn les_evenements_d_etudes_proposent_toutes_les_filieres() {
        let choice_ids = |event: &str| -> Vec<String> {
            event_def(event)
                .unwrap_or_else(|| panic!("événement {event} absent"))
                .choices
                .iter()
                .map(|c| c.id.clone())
                .collect()
        };
        let choose = choice_ids("choose_track");
        let change = choice_ids("change_track");
        let entry = choice_ids("career_entry");
        let back = choice_ids("return_to_study");
        for f in &education().filieres {
            assert!(choose.contains(&f.id), "choose_track : {}", f.id);
            let switch = format!("switch_{}", f.id);
            assert!(change.contains(&switch), "change_track : {switch}");
            let study = format!("study_{}", f.id);
            assert!(entry.contains(&study), "career_entry : {study}");
            assert!(back.contains(&study), "return_to_study : {study}");
        }
    }

    #[test]
    fn career_entry_propose_tous_les_metiers() {
        let entry = event_def("career_entry").unwrap();
        for career in &careers().careers {
            let id = format!("enter_{}", career.id);
            assert!(
                entry.choices.iter().any(|c| c.id == id),
                "career_entry : {id} manquant"
            );
        }
    }

    #[test]
    fn le_tirage_pondere_respecte_les_poids_nuls() {
        let mut rng = rand::rng();
        for _ in 0..1000 {
            assert_eq!(pick_weighted(&[0, 5, 0], &mut rng), 1);
        }
    }
}
