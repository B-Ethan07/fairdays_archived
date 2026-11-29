//! Métiers : échelles de carrière (données dans `data/careers.json`) et état
//! de carrière du personnage.
//!
//! La classe sociale décrit la famille (patrimoine, métier de la famille) ; la
//! carrière décrit ce que fait le personnage : son métier, son rang, sa performance.
//! Personne ne naît avec un rang : on entre dans la vie active au rang
//! `ENTRY_RANK` (événement `career_entry`, apprentissage ou offre), puis on monte.
//! Le métier de la famille est toujours accessible (piston) ; les autres exigent
//! le diplôme du premier rang (voir `can_enter`). Les rangs supérieurs exigent
//! un niveau de diplôme (`RankData::min_level`) : sans lui, la promotion est
//! bloquée. Le niveau détenu est calculé par `education` et passé à
//! `CareerState::yearly`.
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
/// Rang d'entrée dans la vie active : piston familial, fin d'apprentissage, offre.
pub const ENTRY_RANK: usize = 1;

/// Niveau de diplôme : 0 aucun, 1 secondaire (ou apprentissage), 2 université.
pub type Level = u8;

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
    /// Niveau de diplôme exigé pour atteindre ce rang (0 : aucun).
    #[serde(default)]
    pub min_level: Level,
}

#[derive(Debug, Deserialize)]
pub struct CareerData {
    pub id: String,
    /// Id du stat qui détermine la performance (voir `Stat::id`).
    pub stat: String,
    /// Peut-on être licencié ? (faux pour la noblesse)
    #[serde(default = "default_true")]
    pub dismissal: bool,
    /// Filières dont les diplômes comptent pour ce métier (vide : toutes).
    #[serde(default)]
    pub filieres: Vec<String>,
    /// Accessible seulement par la famille (noblesse), jamais par une offre.
    #[serde(default)]
    pub family_only: bool,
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

/// Métier de la famille associé à une classe sociale. Il ouvre l'entrée au rang
/// `ENTRY_RANK` sans diplôme (piston) ; la suite se mérite.
#[derive(Debug, Deserialize)]
pub struct FamilyTrade {
    pub career: String,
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

/// Un personnage de cette classe peut-il entrer dans ce métier au rang d'entrée ?
/// - le métier de la famille : toujours (piston) ;
/// - un métier réservé à la famille (noblesse) : jamais autrement ;
/// - sinon : il faut le diplôme exigé par le rang d'entrée (`level` détenu pour ce métier).
pub fn can_enter(career_id: &str, class_id: &str, level: Level) -> bool {
    let Some(data) = careers().get(career_id) else {
        return false;
    };
    if careers().family_trade(class_id).career == career_id {
        return true;
    }
    !data.family_only
        && data
            .ranks
            .get(ENTRY_RANK)
            .is_some_and(|r| level >= r.min_level)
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
    /// Promotion méritée mais refusée faute de diplôme. `rank` est le rang visé.
    /// Émis une seule fois, quand l'expérience atteint le seuil.
    PromotionBlocked {
        career: String,
        rank: String,
    },
    Fired {
        career: String,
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
    /// Personnage dans le métier de sa famille, au rang d'entrée (pour les tests).
    #[cfg(test)]
    pub fn family_entry(class_id: &str) -> Self {
        let mut state = CareerState::default();
        state.set_job(&careers().family_trade(class_id).career, ENTRY_RANK);
        state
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

    /// Prend un nouvel emploi (choix du joueur ou offre). Un apprentissage en
    /// cours est abandonné. Renvoie false si le métier n'existe pas ou s'il est
    /// réservé à la famille sans être celui de `class_id` (noblesse).
    pub fn start_career(&mut self, career_id: &str, rank: usize, class_id: &str) -> bool {
        match careers().get(career_id) {
            Some(data) if !data.family_only => {}
            Some(_) if careers().family_trade(class_id).career == career_id => {}
            _ => return false,
        }
        self.set_job(career_id, rank);
        if self.is_apprentice() {
            self.apprenticeship = Apprenticeship::Never;
        }
        true
    }

    /// Entre en apprentissage dans un métier (rang d'apprenti). Renvoie false
    /// si le métier n'existe pas.
    pub fn begin_apprenticeship(&mut self, career_id: &str) -> bool {
        if careers().get(career_id).is_none() {
            return false;
        }
        self.set_job(career_id, APPRENTICE_RANK);
        self.apprenticeship = Apprenticeship::Ongoing;
        true
    }

    /// Fin de l'apprentissage : on garde le métier appris, au rang d'entrée.
    /// Sans effet si aucun apprentissage n'est en cours.
    pub fn graduate(&mut self) {
        let Some(career) = self.career.clone().filter(|_| self.is_apprentice()) else {
            return;
        };
        self.set_job(&career, ENTRY_RANK);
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
    /// l'argent (voir `CareerEvent::income`). Sans emploi, rien ne se passe :
    /// le joueur choisit son prochain métier avec l'événement `career_entry`.
    /// `level` : niveau de diplôme détenu pour le métier actuel (voir `RankData::min_level`).
    pub fn yearly(
        &mut self,
        rng: &mut impl Rng,
        stats: &Stats,
        age: u32,
        work_hard: bool,
        level: Level,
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
            return Vec::new();
        };
        let spread = rng.random_range(-PERFORMANCE_SPREAD..=PERFORMANCE_SPREAD);
        let effort = if work_hard { WORK_HARD_BONUS } else { 0 };
        let performance = (stats.get(data.stat()) + spread + effort).clamp(0, 100);
        self.work_year(performance, work_hard, level)
    }

    /// Une année de travail avec une performance donnée : expérience, promotion,
    /// licenciement et salaire. Séparée du tirage pour pouvoir être testée.
    /// Une promotion exige `level >= min_level` du rang visé ; sinon l'expérience
    /// reste au seuil et la promotion part dès que le diplôme est obtenu.
    fn work_year(&mut self, performance: i32, work_hard: bool, level: Level) -> Vec<CareerEvent> {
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

        let experience_before = self.experience;
        self.experience += if performance >= PERFORMANCE_GOOD {
            2
        } else if performance >= PERFORMANCE_OK {
            1
        } else {
            0
        };

        let mut events = Vec::new();
        if self.rank < data.last_rank() && self.experience >= current.promotion_xp {
            let next = &data.ranks[self.rank + 1];
            if level >= next.min_level {
                self.experience -= current.promotion_xp;
                self.rank += 1;
                events.push(CareerEvent::Promoted {
                    career,
                    rank: next.id.clone(),
                });
            } else {
                self.experience = current.promotion_xp;
                if experience_before < current.promotion_xp {
                    events.push(CareerEvent::PromotionBlocked {
                        career,
                        rank: next.id.clone(),
                    });
                }
            }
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
    use crate::education::education;
    use crate::names::Culture;
    use std::collections::HashSet;

    const MAX_LEVEL: Level = 2;

    #[test]
    fn les_echelles_de_carriere_sont_valides() {
        let mut ids = HashSet::new();
        for c in &careers().careers {
            assert!(ids.insert(c.id.as_str()), "métier en double : {}", c.id);
            let _ = c.stat(); // panique si le stat est inconnu
            assert!(c.ranks.len() >= 2, "{} : échelle trop courte", c.id);
            for f in &c.filieres {
                assert!(
                    education().filiere(f).is_some(),
                    "{} : filière inconnue {f}",
                    c.id
                );
            }
            assert_eq!(
                c.ranks[0].min_level, 0,
                "{} : l'apprenti n'exige aucun diplôme",
                c.id
            );
            let mut rank_ids = HashSet::new();
            for (i, r) in c.ranks.iter().enumerate() {
                assert!(rank_ids.insert(r.id.as_str()), "{} : rang en double", c.id);
                assert!(r.income > 0, "{}.{} : salaire invalide", c.id, r.id);
                assert!(r.promotion_xp > 0, "{}.{} : expérience nulle", c.id, r.id);
                assert!(
                    r.min_level <= MAX_LEVEL,
                    "{}.{} : niveau trop haut",
                    c.id,
                    r.id
                );
                if i > 0 {
                    assert!(
                        r.income >= c.ranks[i - 1].income,
                        "{}.{} : salaire en baisse",
                        c.id,
                        r.id
                    );
                    assert!(
                        r.min_level >= c.ranks[i - 1].min_level,
                        "{}.{} : niveau exigé en baisse",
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
                    ENTRY_RANK < career.ranks.len(),
                    "{} : rang d'entrée invalide",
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
    fn un_metier_reserve_a_la_famille_est_le_metier_d_une_classe() {
        for career in careers().careers.iter().filter(|c| c.family_only) {
            assert!(
                careers()
                    .family_trades
                    .values()
                    .any(|t| t.career == career.id),
                "{} : réservé à la famille mais aucune classe ne le donne",
                career.id
            );
        }
    }

    #[test]
    fn le_piston_donne_le_metier_de_la_famille_au_rang_d_entree() {
        let state = CareerState::family_entry("temple_servant");
        assert_eq!(state.career.as_deref(), Some("laborer"));
        assert_eq!(state.rank_id(), Some("hand"));
        assert_eq!(state.income(), 6);
        assert!(state.is_employed());
    }

    #[test]
    fn l_entree_exige_le_diplome_sauf_pour_le_metier_de_la_famille() {
        assert!(can_enter("laborer", "temple_servant", 0));
        assert!(can_enter("provider", "temple_servant", 0));
        assert!(!can_enter("soldier", "temple_servant", 0));
        assert!(can_enter("soldier", "temple_servant", 1));
        assert!(can_enter("soldier", "warrior", 0)); // piston
        assert!(!can_enter("noble", "temple_servant", 2)); // réservé à la famille
        assert!(can_enter("noble", "senatorial", 0));
        assert!(!can_enter("inconnu", "warrior", 2));
    }

    #[test]
    fn un_apprenti_gagne_un_petit_salaire_puis_diplome_entre_au_rang_d_entree() {
        let mut rng = rand::rng();
        let mut state = CareerState::default();
        assert!(state.begin_apprenticeship("laborer"));
        assert!(state.is_apprentice());
        assert_eq!(
            state.yearly(&mut rng, &Stats::default(), 14, false, 0),
            vec![CareerEvent::ApprenticeIncome { amount: 5 }]
        );

        state.graduate();
        assert_eq!(state.apprenticeship, Apprenticeship::Graduated);
        assert!(!state.is_apprentice());
        assert_eq!(state.rank_id(), Some("hand"));
    }

    #[test]
    fn graduer_sans_apprentissage_ne_change_rien() {
        let mut state = CareerState::family_entry("herder");
        let before = state.clone();
        state.graduate();
        assert_eq!(state, before);
    }

    #[test]
    fn le_travail_dur_accelere_les_promotions() {
        let mut state = CareerState::family_entry("temple_servant");
        // Rang « hand » : 4 points d'expérience, 2 par bonne année.
        assert_eq!(
            state.work_year(80, true, 0),
            vec![CareerEvent::Income { amount: 9 }]
        );
        assert_eq!(
            state.work_year(80, true, 0),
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
    fn sans_diplome_la_promotion_est_bloquee_puis_accordee() {
        // Soldat au rang d'entrée ; le rang de sergent exige le niveau 1.
        let mut state = CareerState::family_entry("warrior");
        assert_eq!(state.rank_id(), Some("soldier"));
        assert_eq!(
            state.work_year(80, false, 0),
            vec![CareerEvent::Income { amount: 12 }]
        );
        assert_eq!(
            state.work_year(80, false, 0),
            vec![
                CareerEvent::PromotionBlocked {
                    career: "soldier".to_string(),
                    rank: "sergeant".to_string(),
                },
                CareerEvent::Income { amount: 12 },
            ]
        );
        // Bloqué : l'avertissement n'est donné qu'une fois, l'expérience reste au seuil.
        assert_eq!(
            state.work_year(80, false, 0),
            vec![CareerEvent::Income { amount: 12 }]
        );
        assert_eq!(state.experience, 4);
        // Le diplôme obtenu, la promotion part.
        assert_eq!(
            state.work_year(80, false, 1),
            vec![
                CareerEvent::Promoted {
                    career: "soldier".to_string(),
                    rank: "sergeant".to_string(),
                },
                CareerEvent::Income { amount: 18 },
            ]
        );
        assert_eq!(state.experience, 2);
    }

    #[test]
    fn deux_mauvaises_annees_de_suite_font_licencier() {
        let mut state = CareerState::family_entry("temple_servant");
        assert_eq!(
            state.work_year(10, false, 0),
            vec![CareerEvent::Income { amount: 6 }]
        );
        assert_eq!(
            state.work_year(10, false, 0),
            vec![CareerEvent::Fired {
                career: "laborer".to_string()
            }]
        );
        assert!(!state.is_employed());
    }

    #[test]
    fn une_bonne_annee_remet_le_compteur_a_zero() {
        let mut state = CareerState::family_entry("temple_servant");
        state.work_year(10, false, 0);
        state.work_year(60, false, 0);
        assert_eq!(state.bad_years, 0);
        state.work_year(10, false, 0);
        assert!(state.is_employed());
    }

    #[test]
    fn la_noblesse_n_est_jamais_licenciee() {
        let mut state = CareerState::family_entry("senatorial");
        assert_eq!(state.career.as_deref(), Some("noble"));
        for _ in 0..5 {
            state.work_year(0, false, 0);
        }
        assert!(state.is_employed());
    }

    #[test]
    fn un_sans_emploi_attend_le_choix_du_joueur() {
        let mut rng = rand::rng();
        let mut state = CareerState::default();
        for _ in 0..50 {
            assert!(
                state
                    .yearly(&mut rng, &Stats::default(), 20, false, 0)
                    .is_empty()
            );
        }
        assert!(!state.is_employed());
    }

    #[test]
    fn un_enfant_ne_travaille_pas() {
        let mut rng = rand::rng();
        let mut state = CareerState::family_entry("herder");
        assert!(
            state
                .yearly(&mut rng, &Stats::default(), 15, false, 0)
                .is_empty()
        );
    }

    #[test]
    fn prendre_un_metier_abandonne_l_apprentissage() {
        let mut state = CareerState::family_entry("herder");
        assert!(state.begin_apprenticeship("provider"));
        assert!(state.start_career("merchant", 1, "herder"));
        assert_eq!(state.apprenticeship, Apprenticeship::Never);
        assert_eq!(state.rank_id(), Some("peddler"));
        assert!(!state.start_career("inconnu", 1, "herder"));
        assert_eq!(state.career.as_deref(), Some("merchant"));
    }

    #[test]
    fn la_noblesse_ne_s_obtient_que_par_la_famille() {
        let mut state = CareerState::default();
        assert!(!state.start_career("noble", 1, "herder"));
        assert!(!state.is_employed());
        assert!(state.start_career("noble", 1, "senatorial"));
        assert_eq!(state.rank_id(), Some("courtier"));
    }

    #[test]
    fn demissionner_conserve_le_diplome() {
        let mut state = CareerState::default();
        assert!(state.begin_apprenticeship("provider"));
        state.graduate();
        state.quit();
        assert!(!state.is_employed());
        assert_eq!(state.apprenticeship, Apprenticeship::Graduated);
    }
}
