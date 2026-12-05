use std::fmt;

use rand::Rng;
use serde::{Deserialize, Serialize};

use crate::activities;
use crate::appearance::Appearance;
use crate::career::Apprenticeship;
use crate::education::{Diploma, Stage};
use crate::game::{EventChoiceError, Game, LogEvent};
use crate::names::{Culture, Gender};
use crate::person::Person;
use crate::stats::Stat;

// --- Fiche du personnage ----------------------------------------------------

#[derive(Debug, Clone, Serialize)]
#[cfg_attr(feature = "ts", derive(tsify_next::Tsify))]
pub struct StatValue {
    pub stat: Stat,
    pub value: i32,
}

#[derive(Debug, Clone, Serialize)]
#[cfg_attr(feature = "ts", derive(tsify_next::Tsify))]
pub struct CareerView {
    pub career_id: String,
    pub rank_id: String,
    pub experience: u32,
    pub performance: i32,
}

#[derive(Debug, Clone, Serialize)]
#[cfg_attr(feature = "ts", derive(tsify_next::Tsify))]
pub struct EducationView {
    pub stage: Stage,
    /// Filière suivie, seulement pendant les études.
    pub filiere_id: Option<String>,
    pub performance: i32,
    pub diplomas: Vec<Diploma>,
}

#[derive(Debug, Clone, Serialize)]
#[cfg_attr(feature = "ts", derive(tsify_next::Tsify))]
pub struct SheetView {
    pub name: String,
    pub gender: Gender,
    pub age: u32,
    pub health: i32,
    pub money: i32,
    pub reputation: i32,
    pub family_estate: i32,
    pub culture: Culture,
    pub subculture_id: String,
    pub class_id: String,
    pub married: bool,
    pub apprenticed: bool,
    pub graduated: bool,
    pub stats: Vec<StatValue>,
    /// None sans emploi.
    pub career: Option<CareerView>,
    pub education: EducationView,
}

// --- Événement en attente ---------------------------------------------------

#[derive(Debug, Clone, Serialize)]
#[cfg_attr(feature = "ts", derive(tsify_next::Tsify))]
pub struct ChoiceView {
    /// Index à passer à `resolve_choice`.
    pub index: usize,
    pub id: String,
}

#[derive(Debug, Clone, Serialize)]
#[cfg_attr(feature = "ts", derive(tsify_next::Tsify))]
pub struct PendingView {
    pub event_id: String,
    pub choices: Vec<ChoiceView>,
}

// --- État complet pour l'affichage ------------------------------------------

#[derive(Debug, Clone, Serialize)]
#[cfg_attr(feature = "ts", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "ts", tsify(into_wasm_abi))]
pub struct GameView {
    pub sheet: SheetView,
    pub pending: Option<PendingView>,
    /// Ids des activités proposées maintenant.
    pub activities: Vec<String>,
    pub can_train: bool,
    pub can_work_hard: bool,
    pub can_study_hard: bool,
    pub is_over: bool,
}

fn stat_values(game: &Game) -> Vec<StatValue> {
    game.player
        .stats
        .iter()
        .map(|(stat, value)| StatValue { stat, value })
        .collect()
}

pub fn snapshot(game: &Game) -> GameView {
    let c = &game.player;

    let career = c
        .career
        .career
        .clone()
        .zip(c.career.rank_id())
        .map(|(career_id, rank_id)| CareerView {
            career_id,
            rank_id: rank_id.to_string(),
            experience: c.career.experience,
            performance: c.career.performance,
        });

    let pending = game.pending_event().map(|def| PendingView {
        event_id: def.id.clone(),
        choices: game
            .pending_choices()
            .iter()
            .enumerate()
            .map(|(index, choice)| ChoiceView {
                index,
                id: choice.id.clone(),
            })
            .collect(),
    });

    GameView {
        sheet: SheetView {
            name: c.person.name.clone(),
            gender: c.person.gender,
            age: c.person.age,
            health: c.health,
            money: c.money,
            reputation: c.reputation,
            family_estate: c.family.estate,
            culture: c.culture,
            subculture_id: c.subculture.clone(),
            class_id: c.class.clone(),
            married: c.married,
            apprenticed: c.career.apprenticeship != Apprenticeship::Never,
            graduated: c.career.apprenticeship == Apprenticeship::Graduated,
            stats: stat_values(game),
            career,
            education: EducationView {
                stage: c.education.stage,
                filiere_id: c
                    .education
                    .filiere
                    .clone()
                    .filter(|_| c.education.in_school()),
                performance: c.education.performance,
                diplomas: c.education.diplomas.clone(),
            },
        },
        pending,
        activities: activities::available(game)
            .iter()
            .map(|def| def.id.clone())
            .collect(),
        can_train: game.can_train(),
        can_work_hard: game.can_work_hard(),
        can_study_hard: game.can_study_hard(),
        is_over: game.is_over(),
    }
}

// --- Écran de naissance -----------------------------------------------------

#[derive(Debug, Clone, Serialize)]
#[cfg_attr(feature = "ts", derive(tsify_next::Tsify))]
pub struct PersonView {
    pub name: String,
    pub gender: Gender,
    pub age: u32,
    pub alive: bool,
    pub appearance: Appearance,
}

impl From<&Person> for PersonView {
    fn from(p: &Person) -> Self {
        PersonView {
            name: p.name.clone(),
            gender: p.gender,
            age: p.age,
            alive: p.alive,
            appearance: p.appearance,
        }
    }
}

#[derive(Debug, Clone, Serialize)]
#[cfg_attr(feature = "ts", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "ts", tsify(into_wasm_abi))]
pub struct BirthView {
    pub name: String,
    pub gender: Gender,
    pub culture: Culture,
    pub subculture_id: String,
    /// Vrai si la culture a plusieurs courants (sinon on n'affiche pas la ligne).
    pub show_subculture: bool,
    pub class_id: String,
    pub class_rank: u32,
    pub appearance: Appearance,
    pub father: PersonView,
    pub mother: PersonView,
    pub siblings: Vec<PersonView>,
    pub stats: Vec<StatValue>,
}

pub fn birth(game: &Game) -> BirthView {
    let c = &game.player;
    BirthView {
        name: c.person.name.clone(),
        gender: c.person.gender,
        culture: c.culture,
        subculture_id: c.subculture.clone(),
        show_subculture: c.culture.data().subcultures.len() > 1,
        class_id: c.class.clone(),
        class_rank: c.class_data().rank,
        appearance: c.person.appearance,
        father: PersonView::from(&c.family.father),
        mother: PersonView::from(&c.family.mother),
        siblings: c.family.siblings.iter().map(PersonView::from).collect(),
        stats: stat_values(game),
    }
}

// --- Tour de jeu ------------------------------------------------------------

/// Choix du joueur pour une année.
#[derive(Debug, Clone, Default, Deserialize)]
#[cfg_attr(feature = "ts", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "ts", tsify(from_wasm_abi))]
#[serde(default)]
pub struct YearInput {
    pub training: Option<Stat>,
    pub activity: Option<String>,
    pub work_hard: bool,
    pub study_hard: bool,
}

/// Ce qui s'est passé + l'état à afficher ensuite.
#[derive(Debug, Clone, Serialize)]
#[cfg_attr(feature = "ts", derive(tsify_next::Tsify))]
#[cfg_attr(feature = "ts", tsify(into_wasm_abi))]
pub struct TurnResult {
    pub events: Vec<LogEvent>,
    pub view: GameView,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TurnError {
    GameOver,
    EventPending,
    NoPendingEvent,
    InvalidChoice,
}

impl fmt::Display for TurnError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            TurnError::GameOver => "the game is over",
            TurnError::EventPending => "a pending event must be resolved first",
            TurnError::NoPendingEvent => "there is no pending event",
            TurnError::InvalidChoice => "invalid choice index",
        })
    }
}

impl std::error::Error for TurnError {}

impl From<EventChoiceError> for TurnError {
    fn from(e: EventChoiceError) -> Self {
        match e {
            EventChoiceError::NoPendingEvent => TurnError::NoPendingEvent,
            EventChoiceError::InvalidChoice => TurnError::InvalidChoice,
        }
    }
}

/// Avance d'un an. Refuse (au lieu de paniquer) si la partie est finie ou si
/// un événement attend une décision. « Travailler dur » et « étudier dur »
/// sont ignorés quand le moteur ne les permet pas.
pub fn advance(
    game: &mut Game,
    rng: &mut impl Rng,
    input: &YearInput,
) -> Result<TurnResult, TurnError> {
    if game.is_over() {
        return Err(TurnError::GameOver);
    }
    if game.pending_event().is_some() {
        return Err(TurnError::EventPending);
    }
    let work_hard = input.work_hard && game.can_work_hard();
    let study_hard = input.study_hard && game.can_study_hard();
    let events = game.next_year_with_effort(
        rng,
        input.training,
        input.activity.as_deref(),
        work_hard,
        study_hard,
    );
    Ok(TurnResult {
        events,
        view: snapshot(game),
    })
}

/// Résout l'événement en attente avec le choix `index` (voir `PendingView`).
pub fn resolve(game: &mut Game, rng: &mut impl Rng, index: usize) -> Result<TurnResult, TurnError> {
    let event = game.resolve_event_choice(rng, index)?;
    Ok(TurnResult {
        events: vec![event],
        view: snapshot(game),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn new_game() -> Game {
        Game::new(&mut rand::rng())
    }

    #[test]
    fn la_vue_d_une_nouvelle_partie_est_coherente() {
        let view = snapshot(&new_game());
        assert_eq!(view.sheet.age, 0);
        assert_eq!(view.sheet.stats.len(), Stat::ALL.len());
        assert!(view.pending.is_none());
        assert!(!view.is_over);
        assert!(view.sheet.career.is_none());
        assert_eq!(view.sheet.education.stage, Stage::NotEnrolled);
        serde_json::to_string(&view).expect("la vue doit se sérialiser");
    }

    #[test]
    fn la_naissance_decrit_la_famille() {
        let game = new_game();
        let birth = birth(&game);
        assert_eq!(birth.father.gender, Gender::Male);
        assert_eq!(birth.mother.gender, Gender::Female);
        assert_eq!(birth.siblings.len(), game.player.family.siblings.len());
        assert_eq!(birth.stats.len(), Stat::ALL.len());
    }

    #[test]
    fn avancer_un_an_renvoie_les_evenements_et_la_vue() {
        let mut rng = rand::rng();
        let mut game = Game::new(&mut rng);
        game.event_chance = 0.0;
        let result = advance(&mut game, &mut rng, &YearInput::default()).unwrap();
        assert_eq!(result.view.sheet.age, 1);
    }

    #[test]
    fn une_partie_terminee_refuse_d_avancer() {
        let mut rng = rand::rng();
        let mut game = Game::new(&mut rng);
        game.player.person.alive = false;
        assert!(matches!(
            advance(&mut game, &mut rng, &YearInput::default()),
            Err(TurnError::GameOver)
        ));
    }

    #[test]
    fn un_choix_sans_evenement_en_attente_est_refuse() {
        let mut rng = rand::rng();
        let mut game = Game::new(&mut rng);
        assert!(matches!(
            resolve(&mut game, &mut rng, 0),
            Err(TurnError::NoPendingEvent)
        ));
    }

    /// Le front construit ses clés i18n depuis ces sérialisations.
    #[test]
    fn les_ids_serialises_correspondent_aux_cles_de_traduction() {
        for culture in Culture::ALL {
            assert_eq!(serde_json::to_value(culture).unwrap(), culture.id());
        }
        for stat in Stat::ALL {
            let json = serde_json::to_value(stat).unwrap();
            assert_eq!(json.as_str().unwrap().to_lowercase(), stat.id());
        }
    }
}
