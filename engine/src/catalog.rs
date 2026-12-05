use serde::Serialize;

use crate::activities;
use crate::career::careers;
use crate::education::education;
use crate::event::{Effect, EventDef, Outcome, all_event_defs};
use crate::world::world;

#[derive(Debug, Clone, Serialize)]
#[cfg_attr(feature = "ts", derive(tsify_next::Tsify))]
pub struct CultureCatalog {
    pub id: String,
    pub subcultures: Vec<String>,
    pub classes: Vec<String>,
}

#[derive(Debug, Clone, Serialize)]
#[cfg_attr(feature = "ts", derive(tsify_next::Tsify))]
pub struct CareerCatalog {
    pub id: String,
    pub ranks: Vec<String>,
}

/// Variables de texte disponibles pour un résultat (`{health}`, `{money}`…),
/// déduites de ses effets.
#[derive(Debug, Clone, Serialize)]
#[cfg_attr(feature = "ts", derive(tsify_next::Tsify))]
pub struct OutcomeCatalog {
    pub vars: Vec<String>,
}

#[derive(Debug, Clone, Serialize)]
#[cfg_attr(feature = "ts", derive(tsify_next::Tsify))]
pub struct ChoiceCatalog {
    pub id: String,
    pub outcomes: Vec<OutcomeCatalog>,
}

#[derive(Debug, Clone, Serialize)]
#[cfg_attr(feature = "ts", derive(tsify_next::Tsify))]
pub struct EventCatalog {
    pub id: String,
    pub is_activity: bool,
    /// Résultats directs (événement passif ou activité).
    pub outcomes: Vec<OutcomeCatalog>,
    /// Choix (événement à décision) ; vide pour un événement passif.
    pub choices: Vec<ChoiceCatalog>,
}

#[derive(Debug, Clone, Serialize)]
#[cfg_attr(feature = "ts", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "ts", tsify(into_wasm_abi))]
pub struct Catalog {
    pub stats: Vec<String>,
    pub cultures: Vec<CultureCatalog>,
    pub careers: Vec<CareerCatalog>,
    pub filieres: Vec<String>,
    pub events: Vec<EventCatalog>,
}

/// Nom de la variable de texte associée à un effet (None : pas de variable).
fn effect_var(effect: &Effect) -> Option<&'static str> {
    match effect {
        Effect::Health(_) => Some("health"),
        Effect::Money(_) => Some("money"),
        Effect::Reputation(_) => Some("reputation"),
        Effect::Stat(stat, _) => Some(stat.id()),
        _ => None,
    }
}

fn outcome_entry(outcome: &Outcome) -> OutcomeCatalog {
    let mut vars: Vec<String> = outcome
        .effects
        .iter()
        .filter_map(effect_var)
        .map(String::from)
        .collect();
    vars.sort();
    vars.dedup();
    OutcomeCatalog { vars }
}

fn event_entry(def: &EventDef, is_activity: bool) -> EventCatalog {
    EventCatalog {
        id: def.id.clone(),
        is_activity,
        outcomes: def.outcomes.iter().map(outcome_entry).collect(),
        choices: def
            .choices
            .iter()
            .map(|choice| ChoiceCatalog {
                id: choice.id.clone(),
                outcomes: choice.outcomes.iter().map(outcome_entry).collect(),
            })
            .collect(),
    }
}

pub fn build() -> Catalog {
    let w = world();
    Catalog {
        stats: w.stats.iter().map(|s| s.id.clone()).collect(),
        cultures: w
            .cultures
            .iter()
            .map(|c| CultureCatalog {
                id: c.id.clone(),
                subcultures: c.subcultures.iter().map(|s| s.id.clone()).collect(),
                classes: c.classes.iter().map(|cl| cl.id.clone()).collect(),
            })
            .collect(),
        careers: careers()
            .careers
            .iter()
            .map(|c| CareerCatalog {
                id: c.id.clone(),
                ranks: c.ranks.iter().map(|r| r.id.clone()).collect(),
            })
            .collect(),
        filieres: education().filieres.iter().map(|f| f.id.clone()).collect(),
        events: all_event_defs()
            .iter()
            .map(|d| event_entry(d, false))
            .chain(activities::all().iter().map(|d| event_entry(d, true)))
            .collect(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn le_catalogue_couvre_tous_les_evenements_et_activites() {
        let catalog = build();
        assert_eq!(
            catalog.events.len(),
            all_event_defs().len() + activities::all().len()
        );
        assert_eq!(catalog.cultures.len(), world().cultures.len());
    }

    #[test]
    fn les_variables_de_texte_sont_connues() {
        let catalog = build();
        let known = |v: &String| {
            ["health", "money", "reputation"].contains(&v.as_str()) || catalog.stats.contains(v)
        };
        for event in &catalog.events {
            let outcomes = event
                .outcomes
                .iter()
                .chain(event.choices.iter().flat_map(|c| c.outcomes.iter()));
            for outcome in outcomes {
                assert!(
                    outcome.vars.iter().all(known),
                    "{} : variable inconnue",
                    event.id
                );
            }
        }
    }
}
