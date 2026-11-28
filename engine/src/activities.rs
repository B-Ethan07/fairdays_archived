//! Activités choisies par le joueur. Ce sont des `EventDef` passifs
//! (`data/activities.json`) : mêmes conditions, poids et effets que les événements.

use std::sync::OnceLock;

use rand::Rng;

use crate::event::EventDef;
use crate::game::{Game, LogEvent};

pub fn all() -> &'static [EventDef] {
    static DEFS: OnceLock<Vec<EventDef>> = OnceLock::new();
    DEFS.get_or_init(|| {
        serde_json::from_str(include_str!("../data/activities.json"))
            .expect("data/activities.json invalide")
    })
}

pub fn get(id: &str) -> Option<&'static EventDef> {
    all().iter().find(|d| d.id == id)
}

/// Activités proposées maintenant (aucune si la partie est finie ou si un choix attend).
pub fn available(game: &Game) -> Vec<&'static EventDef> {
    if game.is_over() || game.pending_event().is_some() {
        return Vec::new();
    }
    all().iter().filter(|d| d.is_available(game)).collect()
}

/// Exécute l'activité si elle est valide. Renvoie None sinon.
pub fn perform(game: &mut Game, rng: &mut impl Rng, id: &str) -> Option<LogEvent> {
    let def = get(id).filter(|d| d.is_available(game))?;
    let age = game.player.person.age;
    game.event_history.insert(def.id.clone(), age);
    Some(game.apply_outcome(&def.id, None, &def.outcomes, rng))
}
