//! Métiers : échelles de carrière (données dans `data/careers.json`) et état
//! de carrière du personnage.
//!
//! La classe sociale décrit la famille (patrimoine, métier hérité) ; la carrière
//! décrit ce que fait le personnage : son métier, son rang, sa performance.
//! Les textes (noms de métiers et de rangs) sont dans `locales/*/career.json`
//! sous `careers.<métier>.name` et `careers.<métier>.ranks.<rang>`.

use std::collections::HashMap;
use std::sync::OnceLock;

use rand::{Rng, RngExt};
use serde::{Deserialize, Serialize};

use crate::stats::{Stat, Stats};

/// Âge à partir duquel on travaille à plein temps.
pub const WORK_MIN_AGE: u32 = 16;
/// Rang d'apprenti : le premier de chaque échelle.
pub const APPRENTICE_RANK: usize = 0;

/// Écart aléatoire de la performance annuelle (± cette valeur).
const PERFORMANCE_SPREAD: i32 = 10;
/// Bonus de performance quand le joueur travaille dur.
const WORK_HARD_BONUS: i32 = 15;
/// Performance à partir de laquelle l'année compte double pour la promotion.
const PERFORMANCE_GOOD: i32 = 70;
/// Performance à partir de laquelle l'année compte pour la promotion.
const PERFORMANCE_OK: i32 = 40;
/// Sous ce seuil, l'année est mauvaise.
const PERFORMANCE_BAD: i32 = 25;
/// Nombre de mauvaises années de suite avant un licenciement.
const BAD_YEARS_BEFORE_DISMISSAL: u32 = 2;
/// Chance de retrouver du travail chaque année quand on est sans emploi.
const REHIRE_CHANCE: f64 = 0.5;

fn default_promotion_xp() -> u32 {
    5
}

fn default_true() -> bool {
    true
}

// --- Données ----------------------------------------------------------------

#[derive(Debug, Deserialize)]
pub struct RankData {
    pub id: String,
    /// Salaire annuel, en deniers.
    pub income: i32,
    /// Expérience à accumuler à ce rang pour passer au suivant.
    #[serde(default = "default_promotion_xp")]
    pub promotion_xp: u32,
}

#[derive(Debug, Deserialize)]
pub struct CareerData {
    pub id: String,
    /// Id du stat qui détermine la performance (voir `Stat::id`).
    pub stat: String,
    /// Peut-on être licencié ? (faux pour la noblesse)
    #[serde(default = "default_true")]
    pub dismissal: bool,
    /// De l'apprenti (rang 0) au plus haut rang.
    pub ranks: Vec<RankData>,
}

impl CareerData {
    pub fn stat(&self) -> Stat {
        Stat::ALL
            .into_iter()
            .find(|s| s.id() == self.stat)
            .unwrap_or_else(|| panic!("stat '{}' inconnu pour le métier {}", self.stat, self.id))
    }

    pub fn last_rank(&self) -> usize {
        self.ranks.len() - 1
    }
}

/// Métier et rang de départ associés à une classe sociale.
#[derive(Debug, Deserialize)]
pub struct FamilyTrade {
    pub career: String,
    pub rank: usize,
}

#[derive(Debug, Deserialize)]
pub struct Careers {
    pub careers: Vec<CareerData>,
    /// Clé : identifiant de la classe sociale (unique dans tout le monde).
    pub family_trades: HashMap<String, FamilyTrade>,
}

impl Careers {
    pub fn get(&self, id: &str) -> Option<&CareerData> {
        self.careers.iter().find(|c| c.id == id)
    }

    pub fn family_trade(&self, class_id: &str) -> &FamilyTrade {
        self.family_trades
            .get(class_id)
            .unwrap_or_else(|| panic!("classe '{class_id}' sans métier familial"))
    }
}

pub fn careers() -> &'static Careers {
    static CAREERS: OnceLock<Careers> = OnceLock::new();
    CAREERS.get_or_init(|| {
        serde_json::from_str(include_str!("../data/careers.json"))
            .expect("data/careers.json invalide")
    })
}

// --- État du personnage -----------------------------------------------------

/// Où en est le personnage dans son apprentissage.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum Apprenticeship {
    #[default]
    Never,
    Ongoing,
    Graduated,
}

#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct CareerState {
    /// Identifiant du métier (dans `careers.json`), ou None si sans emploi.
    pub career: Option<String>,
    /// Index du rang dans l'échelle du métier.
    pub rank: usize,
    /// Expérience accumulée au rang actuel.
    pub experience: u32,
    /// Performance de la dernière année travaillée (0 à 100).
    pub performance: i32,
    /// Années consécutives de mauvaise performance.
    pub bad_years: u32,
    pub apprenticeship: Apprenticeship,
}

/// Ce qui s'est passé dans la carrière pendant l'année.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum CareerEvent {
    ApprenticeIncome {
        amount: i32,
    },
    Income {
        amount: i32,
    },
    /// `career` et `rank` sont des identifiants, pas des textes.
    Promoted {
        career: String,
        rank: String,
    },
    Fired {
        career: String,
    },
    Hired {
        career: String,
        rank: String,
    },
}

impl CareerEvent {
    /// Argent gagné par cet événement.
    pub fn income(&self) -> i32 {
        match self {
            CareerEvent::ApprenticeIncome { amount } | CareerEvent::Income { amount } => *amount,
            _ => 0,
        }
    }
}

impl CareerState {
    /// Le métier de la famille, au rang de départ de la classe sociale.
    pub fn for_class(class_id: &str) -> Self {
        let trade = careers().family_trade(class_id);
        CareerState {
            career: Some(trade.career.clone()),
            rank: trade.rank,
            ..Default::default()
        }
    }

    pub fn data(&self) -> Option<&'static CareerData> {
        self.career.as_deref().and_then(|id| careers().get(id))
    }

    pub fn rank_data(&self) -> Option<&'static RankData> {
        self.data().and_then(|d| d.ranks.get(self.rank))
    }

    pub fn rank_id(&self) -> Option<&'static str> {
        self.rank_data().map(|r| r.id.as_str())
    }

    /// Salaire annuel de base au rang actuel (0 sans emploi).
    pub fn income(&self) -> i32 {
        self.rank_data().map_or(0, |r| r.income)
    }

    pub fn is_employed(&self) -> bool {
        self.rank_data().is_some()
    }

    pub fn is_apprentice(&self) -> bool {
        self.apprenticeship == Apprenticeship::Ongoing
    }

    fn set_job(&mut self, career: &str, rank: usize) {
        let last = careers().get(career).map_or(0, CareerData::last_rank);
        self.career = Some(career.to_string());
        self.rank = rank.min(last);
        self.experience = 0;
        self.performance = 0;
        self.bad_years = 0;
    }

    /// Prend un nouvel emploi (offre d'un événement). Un apprentissage en cours
    /// est abandonné. Renvoie false si le métier n'existe pas.
    pub fn start_career(&mut self, career_id: &str, rank: usize) -> bool {
        if careers().get(career_id).is_none() {
            return false;
        }
        self.set_job(career_id, rank);
        if self.is_apprentice() {
            self.apprenticeship = Apprenticeship::Never;
        }
        true
    }

    /// Entre en apprentissage dans le métier de la famille (rang d'apprenti).
    pub fn begin_apprenticeship(&mut self, class_id: &str) {
        let trade = careers().family_trade(class_id);
        self.set_job(&trade.career, APPRENTICE_RANK);
        self.apprenticeship = Apprenticeship::Ongoing;
    }

    /// Fin de l'apprentissage : un rang de plus que le rang de départ de la famille.
    pub fn graduate(&mut self, class_id: &str) {
        let trade = careers().family_trade(class_id);
        self.set_job(&trade.career, trade.rank + 1);
        self.apprenticeship = Apprenticeship::Graduated;
    }

    /// Démission : plus de métier, mais l'apprentissage terminé reste acquis.
    pub fn quit(&mut self) {
        *self = CareerState {
            apprenticeship: if self.is_apprentice() {
                Apprenticeship::Never
            } else {
                self.apprenticeship
            },
            ..Default::default()
        };
    }

    /// Une année de carrière. Renvoie les événements ; l'appelant encaisse
    /// l'argent (voir `CareerEvent::income`).
    pub fn yearly(
        &mut self,
        rng: &mut impl Rng,
        stats: &Stats,
        age: u32,
        class_id: &str,
        work_hard: bool,
    ) -> Vec<CareerEvent> {
        if self.is_apprentice() {
            return vec![CareerEvent::ApprenticeIncome {
                amount: self.income(),
            }];
        }
        if age < WORK_MIN_AGE {
            return Vec::new();
        }
        let Some(data) = self.data() else {
            return self.look_for_work(rng, class_id).into_iter().collect();
        };
        let spread = rng.random_range(-PERFORMANCE_SPREAD..=PERFORMANCE_SPREAD);
        let effort = if work_hard { WORK_HARD_BONUS } else { 0 };
        let performance = (stats.get(data.stat()) + spread + effort).clamp(0, 100);
        self.work_year(performance, work_hard)
    }

    /// Sans emploi : une chance de retrouver du travail dans le métier de la
    /// famille, un rang sous le rang de départ (jamais apprenti).
    fn look_for_work(&mut self, rng: &mut impl Rng, class_id: &str) -> Option<CareerEvent> {
        if !rng.random_bool(REHIRE_CHANCE) {
            return None;
        }
        let trade = careers().family_trade(class_id);
        self.set_job(&trade.career, trade.rank.saturating_sub(1).max(1));
        let rank = self.rank_id()?.to_string();
        Some(CareerEvent::Hired {
            career: trade.career.clone(),
            rank,
        })
    }

    /// Une année de travail avec une performance donnée : expérience, promotion,
    /// licenciement et salaire. Séparée du tirage pour pouvoir être testée.
    fn work_year(&mut self, performance: i32, work_hard: bool) -> Vec<CareerEvent> {
        let (Some(career), Some(data)) = (self.career.clone(), self.data()) else {
            return Vec::new();
        };
        let Some(current) = data.ranks.get(self.rank) else {
            return Vec::new();
        };
        self.performance = performance;

        if performance < PERFORMANCE_BAD {
            self.bad_years += 1;
        } else {
            self.bad_years = 0;
        }
        if data.dismissal && self.bad_years >= BAD_YEARS_BEFORE_DISMISSAL {
            *self = CareerState {
                apprenticeship: self.apprenticeship,
                ..Default::default()
            };
            return vec![CareerEvent::Fired { career }];
        }

        self.experience += if performance >= PERFORMANCE_GOOD {
            2
        } else if performance >= PERFORMANCE_OK {
            1
        } else {
            0
        };

        let mut events = Vec::new();
        if self.rank < data.last_rank() && self.experience >= current.promotion_xp {
            self.experience -= current.promotion_xp;
            self.rank += 1;
            events.push(CareerEvent::Promoted {
                career,
                rank: data.ranks[self.rank].id.clone(),
            });
        }

        let base = data.ranks[self.rank].income;
        let amount = if work_hard {
            base.saturating_mul(3) / 2
        } else {
            base
        };
        events.push(CareerEvent::Income { amount });
        events
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::names::Culture;
    use std::collections::HashSet;

    #[test]
    fn les_echelles_de_carriere_sont_valides() {
        let mut ids = HashSet::new();
        for c in &careers().careers {
            assert!(ids.insert(c.id.as_str()), "métier en double : {}", c.id);
            let _ = c.stat(); // panique si le stat est inconnu
            assert!(c.ranks.len() >= 2, "{} : échelle trop courte", c.id);
            let mut rank_ids = HashSet::new();
            for (i, r) in c.ranks.iter().enumerate() {
                assert!(rank_ids.insert(r.id.as_str()), "{} : rang en double", c.id);
                assert!(r.income > 0, "{}.{} : salaire invalide", c.id, r.id);
                assert!(r.promotion_xp > 0, "{}.{} : expérience nulle", c.id, r.id);
                if i > 0 {
                    assert!(
                        r.income >= c.ranks[i - 1].income,
                        "{}.{} : salaire en baisse",
                        c.id,
                        r.id
                    );
                }
            }
        }
    }

    #[test]
    fn chaque_classe_a_un_metier_familial_valide() {
        for culture in Culture::ALL {
            for class in &culture.data().classes {
                let trade = careers()
                    .family_trades
                    .get(&class.id)
                    .unwrap_or_else(|| panic!("classe {} sans métier familial", class.id));
                let career = careers()
                    .get(&trade.career)
                    .unwrap_or_else(|| panic!("{} : métier {} inconnu", class.id, trade.career));
                assert!(
                    trade.rank >= 1 && trade.rank < career.ranks.len(),
                    "{} : rang de départ invalide",
                    class.id
                );
            }
        }
        for id in careers().family_trades.keys() {
            assert!(
                Culture::ALL
                    .iter()
                    .any(|c| c.data().classes.iter().any(|cl| &cl.id == id)),
                "'{id}' n'est la classe d'aucune culture"
            );
        }
    }

    #[test]
    fn la_classe_donne_le_metier_de_depart() {
        let state = CareerState::for_class("temple_servant");
        assert_eq!(state.career.as_deref(), Some("laborer"));
        assert_eq!(state.rank_id(), Some("hand"));
        assert_eq!(state.income(), 6);
        assert!(state.is_employed());
    }

    #[test]
    fn un_apprenti_gagne_un_petit_salaire_puis_diplome_gagne_un_rang() {
        let mut rng = rand::rng();
        let mut state = CareerState::for_class("temple_servant");
        state.begin_apprenticeship("temple_servant");
        assert!(state.is_apprentice());
        assert_eq!(
            state.yearly(&mut rng, &Stats::default(), 14, "temple_servant", false),
            vec![CareerEvent::ApprenticeIncome { amount: 5 }]
        );

        state.graduate("temple_servant");
        assert_eq!(state.apprenticeship, Apprenticeship::Graduated);
        assert!(!state.is_apprentice());
        assert_eq!(state.rank_id(), Some("skilled"));
    }

    #[test]
    fn le_travail_dur_accelere_les_promotions() {
        let mut state = CareerState::for_class("temple_servant");
        // Rang « hand » : 4 points d'expérience, 2 par bonne année.
        assert_eq!(
            state.work_year(80, true),
            vec![CareerEvent::Income { amount: 9 }]
        );
        assert_eq!(
            state.work_year(80, true),
            vec![
                CareerEvent::Promoted {
                    career: "laborer".to_string(),
                    rank: "skilled".to_string(),
                },
                CareerEvent::Income { amount: 15 },
            ]
        );
        assert_eq!(state.experience, 0);
    }

    #[test]
    fn deux_mauvaises_annees_de_suite_font_licencier() {
        let mut state = CareerState::for_class("temple_servant");
        assert_eq!(
            state.work_year(10, false),
            vec![CareerEvent::Income { amount: 6 }]
        );
        assert_eq!(
            state.work_year(10, false),
            vec![CareerEvent::Fired {
                career: "laborer".to_string()
            }]
        );
        assert!(!state.is_employed());
    }

    #[test]
    fn une_bonne_annee_remet_le_compteur_a_zero() {
        let mut state = CareerState::for_class("temple_servant");
        state.work_year(10, false);
        state.work_year(60, false);
        assert_eq!(state.bad_years, 0);
        state.work_year(10, false);
        assert!(state.is_employed());
    }

    #[test]
    fn la_noblesse_n_est_jamais_licenciee() {
        let mut state = CareerState::for_class("senatorial");
        for _ in 0..5 {
            state.work_year(0, false);
        }
        assert!(state.is_employed());
    }

    #[test]
    fn un_sans_emploi_retrouve_du_travail() {
        let mut rng = rand::rng();
        let mut state = CareerState::default();
        let mut events = Vec::new();
        for _ in 0..200 {
            events = state.yearly(&mut rng, &Stats::default(), 20, "herder", false);
            if !events.is_empty() {
                break;
            }
        }
        assert!(matches!(
            &events[..],
            [CareerEvent::Hired { career, .. }] if career == "provider"
        ));
        assert!(state.is_employed());
        assert!(state.rank >= 1);
    }

    #[test]
    fn un_enfant_ne_travaille_pas() {
        let mut rng = rand::rng();
        let mut state = CareerState::for_class("herder");
        assert!(
            state
                .yearly(&mut rng, &Stats::default(), 15, "herder", false)
                .is_empty()
        );
    }

    #[test]
    fn prendre_un_metier_abandonne_l_apprentissage() {
        let mut state = CareerState::for_class("herder");
        state.begin_apprenticeship("herder");
        assert!(state.start_career("merchant", 1));
        assert_eq!(state.apprenticeship, Apprenticeship::Never);
        assert_eq!(state.rank_id(), Some("peddler"));
        assert!(!state.start_career("inconnu", 1));
        assert_eq!(state.career.as_deref(), Some("merchant"));
    }

    #[test]
    fn demissionner_conserve_le_diplome() {
        let mut state = CareerState::for_class("herder");
        state.graduate("herder");
        state.quit();
        assert!(!state.is_employed());
        assert_eq!(state.apprenticeship, Apprenticeship::Graduated);
    }
}
