use std::sync::OnceLock;

use rand::{Rng, RngExt};
use serde::{Deserialize, Serialize};

use crate::career::Apprenticeship;
use crate::game::Game;
use crate::stats::Stat;

/// Changement appliqué au personnage. Les valeurs sont celles du JSON ;
/// le journal (`LogEvent::EventOutcome`) contient les valeurs réellement appliquées
/// (après plafonds : santé bornée, argent jamais négatif...).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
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
    /// Termine l'apprentissage (rang supérieur au rang de départ de la famille).
    Graduate,
    /// Prend un nouvel emploi (id de `careers.json`) au rang 1.
    StartCareer(String),
    /// Démissionne : le personnage n'a plus de métier.
    QuitCareer,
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

const EVENT_FILES: [&str; 6] = [
    include_str!("../data/events/health.json"),
    include_str!("../data/events/family.json"),
    include_str!("../data/events/work.json"),
    include_str!("../data/events/magic.json"),
    include_str!("../data/events/world.json"),
    include_str!("../data/events/career.json"),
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
    fn les_evenements_ne_referencent_que_des_metiers_connus() {
        let connu = |id: &String| careers().get(id).is_some();
        for d in all_event_defs() {
            let conditions = d
                .conditions
                .iter()
                .chain(d.choices.iter().flat_map(|c| c.requires.iter()));
            for cond in conditions {
                if let Condition::CareerIn(ids) | Condition::CareerNotIn(ids) = cond {
                    assert!(ids.iter().all(connu), "{} : métier inconnu", d.id);
                }
            }
            let outcomes = d
                .outcomes
                .iter()
                .chain(d.choices.iter().flat_map(|c| c.outcomes.iter()));
            for outcome in outcomes {
                for effect in &outcome.effects {
                    if let Effect::StartCareer(id) = effect {
                        assert!(connu(id), "{} : métier inconnu {id}", d.id);
                    }
                }
            }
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
