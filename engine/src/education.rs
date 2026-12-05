//! Éducation : primaire, secondaire (par filière) et université.
//!
//! Les données (filières, filières proposées par culture, coûts, conditions
//! d'entrée) sont dans `data/education.json` ; les constantes d'équilibrage
//! sont ici. Les textes sont dans `locales/*/education.json`.
//!
//! Déroulement, selon l'âge atteint pendant l'année :
//! - 5 à 9 ans : primaire, petit gain passif sur deux stats choisies par la culture ;
//! - 10 à 17 ans : secondaire dans une filière ;
//!   à 18 ans, diplôme de niveau 1 dans la filière si le cursus est terminé ;
//! - 18 ans et plus : université au choix, diplôme de niveau 2 en fin de cursus.
//!
//! Chaque année de secondaire ou d'université renforce la stat de la filière
//! sans effort (passif) ; « étudier dur » ajoute un gain et améliore la
//! performance (moins de risque de renvoi, bourse plus probable).
//!
//! Un diplôme n'est pas un métier : il fournit le niveau exigé par certains
//! rangs (`RankData::min_level`, voir `career`). `EducationState::level_for`
//! calcule le niveau détenu pour un métier donné.

use std::collections::HashMap;
use std::sync::OnceLock;

use rand::{Rng, RngExt};
use serde::{Deserialize, Serialize};

use crate::career::{CareerData, Level, careers};
use crate::names::Culture;
use crate::stats::{Stat, Stats};

/// Âge d'entrée au primaire.
pub const PRIMARY_MIN_AGE: u32 = 5;
/// Âge d'entrée au secondaire.
pub const SECONDARY_MIN_AGE: u32 = 10;
/// Âge de fin du secondaire et d'accès à l'université.
pub const UNIVERSITY_MIN_AGE: u32 = 18;

/// Diplôme du secondaire.
pub const LEVEL_SECONDARY: Level = 1;
/// Diplôme universitaire.
pub const LEVEL_UNIVERSITY: Level = 2;
pub const MAX_LEVEL: Level = LEVEL_UNIVERSITY;

/// Gain passif par an au primaire, pour chaque stat de la culture.
const PRIMARY_GAIN: i32 = 1;
/// Écart aléatoire de la performance scolaire (± cette valeur).
const SCHOOL_SPREAD: i32 = 10;
/// Sous ce seuil, l'année d'études est mauvaise.
const SCHOOL_BAD: i32 = 15;
/// Gain passif de la stat de la filière chaque année d'études.
const SCHOOL_PASSIVE_GAIN: i32 = 1;
/// Gain supplémentaire quand le joueur étudie dur.
const STUDY_HARD_GAIN: i32 = 2;
/// Bonus de performance quand le joueur étudie dur.
const STUDY_HARD_BONUS: i32 = 15;
/// Nombre de mauvaises années de suite avant le renvoi (pas de redoublement).
const BAD_YEARS_BEFORE_EXPULSION: u32 = 3;
/// Performance de la dernière année d'études donnant droit à une bourse.
const SCHOLARSHIP_MIN_PERFORMANCE: i32 = 70;

// --- Données ----------------------------------------------------------------

#[derive(Debug, Deserialize)]
pub struct FiliereData {
    pub id: String,
    /// Id du stat qui détermine la performance (voir `Stat::id`).
    pub stat: String,
}

impl FiliereData {
    pub fn stat(&self) -> Stat {
        stat_from_id(&self.stat)
    }
}

#[derive(Debug, Deserialize)]
pub struct PrimaryData {
    /// Stats qui progressent au primaire dans cette culture.
    pub stats: Vec<String>,
}

#[derive(Debug, Deserialize)]
pub struct SecondaryData {
    /// Filières proposées dans cette culture (ids de `filieres`).
    pub filieres: Vec<String>,
}

#[derive(Debug, Deserialize)]
pub struct UniversityTrack {
    pub id: String,
    /// Durée du cursus, en années.
    pub years: u32,
}

/// Seuil sur un stat pour entrer à l'université (concours, épreuve, don).
#[derive(Debug, Deserialize)]
pub struct EntryRequirement {
    pub stat: String,
    pub min: i32,
}

#[derive(Debug, Deserialize)]
pub struct UniversityData {
    pub filieres: Vec<UniversityTrack>,
    /// Coût par année d'études, en deniers.
    #[serde(default)]
    pub cost: i32,
    /// Classes sociales dispensées de frais.
    #[serde(default)]
    pub free_classes: Vec<String>,
    #[serde(default)]
    pub entry: Option<EntryRequirement>,
}

impl UniversityData {
    pub fn track(&self, filiere: &str) -> Option<&UniversityTrack> {
        self.filieres.iter().find(|t| t.id == filiere)
    }
}

#[derive(Debug, Deserialize)]
pub struct CultureEducation {
    pub primary: PrimaryData,
    pub secondary: SecondaryData,
    pub university: UniversityData,
}

#[derive(Debug, Deserialize)]
pub struct Education {
    pub filieres: Vec<FiliereData>,
    /// Clé : identifiant de la culture (voir `Culture::id`).
    pub cultures: HashMap<String, CultureEducation>,
}

impl Education {
    pub fn filiere(&self, id: &str) -> Option<&FiliereData> {
        self.filieres.iter().find(|f| f.id == id)
    }

    pub fn culture(&self, culture: Culture) -> &CultureEducation {
        self.cultures
            .get(culture.id())
            .unwrap_or_else(|| panic!("culture '{}' absente de education.json", culture.id()))
    }
}

pub fn education() -> &'static Education {
    static EDUCATION: OnceLock<Education> = OnceLock::new();
    EDUCATION.get_or_init(|| {
        serde_json::from_str(include_str!("../data/education.json"))
            .expect("data/education.json invalide")
    })
}

fn stat_from_id(id: &str) -> Stat {
    Stat::ALL
        .into_iter()
        .find(|s| s.id() == id)
        .unwrap_or_else(|| panic!("stat '{id}' inconnu dans education.json"))
}

fn filiere_stat(filiere_id: &str) -> Stat {
    education()
        .filiere(filiere_id)
        .unwrap_or_else(|| panic!("filière '{filiere_id}' inconnue"))
        .stat()
}

/// Filière du secondaire où le stat est le plus haut (la première en cas d'égalité).
/// Provisoire : l'événement `choose_track` (étape 3) laissera le choix au joueur.
fn default_filiere(data: &CultureEducation, stats: &Stats) -> String {
    data.secondary
        .filieres
        .iter()
        .rev()
        .max_by_key(|id| stats.get(filiere_stat(id)))
        .expect("une culture doit proposer au moins une filière au secondaire")
        .clone()
}

// --- État du personnage -----------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
#[cfg_attr(feature = "ts", derive(tsify_next::Tsify))]
pub enum Stage {
    /// Pas scolarisé : trop jeune, parti, renvoyé ou diplômé.
    #[default]
    NotEnrolled,
    Primary,
    Secondary,
    University,
}

impl Stage {
    /// Identifiant utilisé dans les fichiers de langue.
    pub fn id(&self) -> &'static str {
        match self {
            Stage::NotEnrolled => "none",
            Stage::Primary => "primary",
            Stage::Secondary => "secondary",
            Stage::University => "university",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(tsify_next::Tsify))]
pub struct Diploma {
    pub filiere: String,
    pub level: Level,
}

#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct EducationState {
    pub stage: Stage,
    /// Filière suivie (secondaire ou université).
    pub filiere: Option<String>,
    pub years_in_stage: u32,
    /// Durée du cursus universitaire en cours (0 sinon).
    pub years_total: u32,
    /// Performance de la dernière année d'études (0 à 100) ; sert à la bourse.
    pub performance: i32,
    /// Années consécutives de mauvaise performance.
    pub bad_years: u32,
    pub diplomas: Vec<Diploma>,
    /// Métiers dont l'apprentissage a été terminé (équivalent du niveau 1).
    pub certificates: Vec<String>,
}

/// Ce qui s'est passé à l'école pendant l'année.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(tsify_next::Tsify))]
pub enum EducationEvent {
    /// Entrée au primaire ou au secondaire (texte propre à la culture).
    Enrolled {
        stage: Stage,
        culture: Culture,
    },
    /// Progression d'un stat grâce aux études (`value` = nouvelle valeur).
    SchoolGain {
        stat: Stat,
        gain: i32,
        value: i32,
    },
    /// Renvoyé après trop de mauvaises années.
    Expelled {
        stage: Stage,
    },
    DiplomaEarned {
        filiere: String,
        level: Level,
    },
}

/// Qui paie l'université.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
#[cfg_attr(feature = "ts", derive(tsify_next::Tsify))]
pub enum Payer {
    /// Gratuit : culture sans frais ou classe dispensée.
    Free,
    Scholarship,
    Family,
    Player,
}

impl Payer {
    /// Identifiant utilisé dans les fichiers de langue.
    pub fn id(&self) -> &'static str {
        match self {
            Payer::Free => "free",
            Payer::Scholarship => "scholarship",
            Payer::Family => "family",
            Payer::Player => "player",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Funding {
    pub payer: Payer,
    /// Montant à prélever (0 pour une bourse ou la gratuité).
    pub amount: i32,
}

impl EducationState {
    pub fn in_school(&self) -> bool {
        self.stage != Stage::NotEnrolled
    }

    /// Le diplôme (ou certificat) atteint-il ce niveau pour ce métier ?
    /// Un diplôme de niveau supérieur vaut un niveau inférieur ; le certificat
    /// d'apprentissage ne vaut que le niveau 1, et seulement pour son métier.
    pub fn holds_level(&self, career: &CareerData, level: Level) -> bool {
        if level == 0 {
            return true;
        }
        let compatible = |filiere: &str| {
            career.filieres.is_empty() || career.filieres.iter().any(|f| f == filiere)
        };
        self.diplomas
            .iter()
            .any(|d| d.level >= level && compatible(&d.filiere))
            || (level <= LEVEL_SECONDARY && self.certificates.iter().any(|c| *c == career.id))
    }

    /// Niveau de diplôme détenu pour ce métier (0 à `MAX_LEVEL`).
    pub fn level_for(&self, career: &CareerData) -> Level {
        (1..=MAX_LEVEL)
            .rev()
            .find(|&level| self.holds_level(career, level))
            .unwrap_or(0)
    }

    /// Enregistre la fin d'un apprentissage dans ce métier.
    pub fn add_certificate(&mut self, career_id: &str) {
        if !self.certificates.iter().any(|c| c == career_id) {
            self.certificates.push(career_id.to_string());
        }
    }

    /// Niveau de diplôme détenu pour un métier (0 si le métier est inconnu).
    pub fn level_of(&self, career_id: &str) -> Level {
        careers()
            .get(career_id)
            .map_or(0, |career| self.level_for(career))
    }

    /// Est au secondaire, et la culture propose cette filière.
    pub fn track_open(&self, culture: Culture, filiere: &str) -> bool {
        self.stage == Stage::Secondary
            && education()
                .culture(culture)
                .secondary
                .filieres
                .iter()
                .any(|f| f == filiere)
    }

    /// Change de filière au secondaire. Renvoie false si elle n'est pas ouverte.
    pub fn choose_track(&mut self, culture: Culture, filiere: &str) -> bool {
        if !self.track_open(culture, filiere) {
            return false;
        }
        self.filiere = Some(filiere.to_string());
        self.bad_years = 0;
        true
    }

    /// Y aura-t-il une année d'études quand le personnage atteindra `next_age` ?
    /// (le secondaire s'arrête à 18 ans ; le primaire mène au secondaire à 10 ans).
    pub fn studies_in_year(&self, next_age: u32) -> bool {
        match self.stage {
            Stage::NotEnrolled => false,
            Stage::Primary => next_age >= SECONDARY_MIN_AGE,
            Stage::Secondary => next_age < UNIVERSITY_MIN_AGE,
            Stage::University => true,
        }
    }

    fn add_diploma(&mut self, filiere: &str, level: Level) {
        match self.diplomas.iter_mut().find(|d| d.filiere == filiere) {
            Some(d) => d.level = d.level.max(level),
            None => self.diplomas.push(Diploma {
                filiere: filiere.to_string(),
                level,
            }),
        }
    }

    fn enroll(&mut self, stage: Stage, filiere: Option<String>, years_total: u32) {
        self.stage = stage;
        self.filiere = filiere;
        self.years_in_stage = 0;
        self.years_total = years_total;
        self.bad_years = 0;
    }

    /// Quitte l'école (départ, renvoi, fin d'études, apprentissage). Les diplômes
    /// et la dernière performance sont conservés.
    pub fn leave(&mut self) {
        self.enroll(Stage::NotEnrolled, None, 0);
    }

    /// L'université propose-t-elle cette filière, et le personnage remplit-il
    /// la condition d'entrée ? L'âge et le financement sont vérifiés ailleurs.
    pub fn can_start_university(&self, culture: Culture, filiere: &str, stats: &Stats) -> bool {
        if self.in_school() {
            return false;
        }
        let data = &education().culture(culture).university;
        if data.track(filiere).is_none() {
            return false;
        }
        data.entry
            .as_ref()
            .map_or(true, |e| stats.get(stat_from_id(&e.stat)) >= e.min)
    }

    /// Entre à l'université dans cette filière. Renvoie false si la culture ne
    /// la propose pas ou si le personnage est déjà scolarisé.
    pub fn start_university(&mut self, culture: Culture, filiere: &str) -> bool {
        if self.in_school() {
            return false;
        }
        let Some(track) = education().culture(culture).university.track(filiere) else {
            return false;
        };
        self.enroll(Stage::University, Some(filiere.to_string()), track.years);
        true
    }

    /// Qui paie l'université, dans l'ordre : gratuité, bourse, famille, joueur.
    /// La famille accepte si un parent au moins est vivant et que le patrimoine
    /// couvre tout le cursus. Renvoie None si personne ne peut payer.
    pub fn university_funding(
        &self,
        culture: Culture,
        class_id: &str,
        filiere: &str,
        estate: i32,
        parent_alive: bool,
        money: i32,
    ) -> Option<Funding> {
        let data = &education().culture(culture).university;
        let track = data.track(filiere)?;
        let total = data.cost.saturating_mul(track.years as i32);
        let funding = |payer, amount| Some(Funding { payer, amount });

        if total == 0 || data.free_classes.iter().any(|c| c == class_id) {
            return funding(Payer::Free, 0);
        }
        if self.performance >= SCHOLARSHIP_MIN_PERFORMANCE {
            return funding(Payer::Scholarship, 0);
        }
        if parent_alive && estate >= total {
            return funding(Payer::Family, total);
        }
        if money >= total {
            return funding(Payer::Player, total);
        }
        None
    }

    /// Une année scolaire. `age` est l'âge atteint pendant l'année ; les stats
    /// progressent directement. `study_hard` : le joueur étudie dur cette année
    /// (sans effet au primaire).
    pub fn yearly(
        &mut self,
        rng: &mut impl Rng,
        stats: &mut Stats,
        age: u32,
        culture: Culture,
        study_hard: bool,
    ) -> Vec<EducationEvent> {
        let data = education().culture(culture);
        let mut events = Vec::new();

        // Passages d'une étape à l'autre, selon l'âge.
        if self.stage == Stage::NotEnrolled && age == PRIMARY_MIN_AGE {
            self.enroll(Stage::Primary, None, 0);
            events.push(EducationEvent::Enrolled {
                stage: Stage::Primary,
                culture,
            });
        }
        if self.stage == Stage::Primary && age >= SECONDARY_MIN_AGE {
            let filiere = default_filiere(data, stats);
            self.enroll(Stage::Secondary, Some(filiere), 0);
            events.push(EducationEvent::Enrolled {
                stage: Stage::Secondary,
                culture,
            });
        }
        if self.stage == Stage::Secondary && age >= UNIVERSITY_MIN_AGE {
            if let Some(filiere) = self.filiere.clone() {
                self.add_diploma(&filiere, LEVEL_SECONDARY);
                events.push(EducationEvent::DiplomaEarned {
                    filiere,
                    level: LEVEL_SECONDARY,
                });
            }
            self.leave();
            return events;
        }

        match self.stage {
            Stage::NotEnrolled => {}
            Stage::Primary => events.extend(self.primary_year(stats, data)),
            Stage::Secondary | Stage::University => {
                events.extend(self.study_year(rng, stats, study_hard))
            }
        }
        events
    }

    fn primary_year(&mut self, stats: &mut Stats, data: &CultureEducation) -> Vec<EducationEvent> {
        self.years_in_stage += 1;
        let mut events = Vec::new();
        for id in &data.primary.stats {
            let stat = stat_from_id(id);
            let before = stats.get(stat);
            let after = stats.add(stat, PRIMARY_GAIN);
            if after > before {
                events.push(EducationEvent::SchoolGain {
                    stat,
                    gain: after - before,
                    value: after,
                });
            }
        }
        events
    }

    /// Une année de secondaire ou d'université : performance, renvoi, progression
    /// passive de la stat de la filière (plus un gain si le joueur étudie dur),
    /// et diplôme universitaire en fin de cursus.
    fn study_year(
        &mut self,
        rng: &mut impl Rng,
        stats: &mut Stats,
        study_hard: bool,
    ) -> Vec<EducationEvent> {
        let Some(filiere) = self.filiere.clone() else {
            return Vec::new();
        };
        let stat = filiere_stat(&filiere);
        let spread = rng.random_range(-SCHOOL_SPREAD..=SCHOOL_SPREAD);
        let effort = if study_hard { STUDY_HARD_BONUS } else { 0 };
        let performance = (stats.get(stat) + spread + effort).clamp(0, 100);
        self.performance = performance;
        self.years_in_stage += 1;

        if performance < SCHOOL_BAD {
            self.bad_years += 1;
        } else {
            self.bad_years = 0;
        }
        if self.bad_years >= BAD_YEARS_BEFORE_EXPULSION {
            let stage = self.stage;
            self.leave();
            return vec![EducationEvent::Expelled { stage }];
        }

        let mut events = Vec::new();
        let gain = SCHOOL_PASSIVE_GAIN + if study_hard { STUDY_HARD_GAIN } else { 0 };
        let before = stats.get(stat);
        let after = stats.add(stat, gain);
        if after > before {
            events.push(EducationEvent::SchoolGain {
                stat,
                gain: after - before,
                value: after,
            });
        }
        if self.stage == Stage::University && self.years_in_stage >= self.years_total {
            self.add_diploma(&filiere, LEVEL_UNIVERSITY);
            events.push(EducationEvent::DiplomaEarned {
                filiere,
                level: LEVEL_UNIVERSITY,
            });
            self.leave();
        }
        events
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    fn career(id: &str) -> &'static CareerData {
        careers().get(id).unwrap()
    }

    #[test]
    fn education_json_est_coherent() {
        let e = education();
        let mut ids = HashSet::new();
        for f in &e.filieres {
            assert!(ids.insert(f.id.as_str()), "filière en double : {}", f.id);
            let _ = f.stat(); // panique si le stat est inconnu
        }
        assert_eq!(e.cultures.len(), Culture::ALL.len());
        for culture in Culture::ALL {
            let c = e.culture(culture);
            for id in &c.primary.stats {
                let _ = stat_from_id(id);
            }
            assert!(
                !c.secondary.filieres.is_empty(),
                "{} : secondaire vide",
                culture.id()
            );
            for f in &c.secondary.filieres {
                assert!(
                    e.filiere(f).is_some(),
                    "{} : filière {f} inconnue",
                    culture.id()
                );
            }
            assert!(
                !c.university.filieres.is_empty(),
                "{} : université vide",
                culture.id()
            );
            for t in &c.university.filieres {
                assert!(
                    e.filiere(&t.id).is_some(),
                    "{} : filière {} inconnue",
                    culture.id(),
                    t.id
                );
                assert!(
                    (3..=4).contains(&t.years),
                    "{} : durée {}",
                    culture.id(),
                    t.years
                );
            }
            assert!(c.university.cost >= 0);
            if let Some(entry) = &c.university.entry {
                let _ = stat_from_id(&entry.stat);
            }
            for class in &c.university.free_classes {
                assert!(
                    culture.data().classes.iter().any(|cl| &cl.id == class),
                    "{} : classe dispensée inconnue {class}",
                    culture.id()
                );
            }
        }
    }

    #[test]
    fn root_est_reserve_a_eldhor() {
        for culture in Culture::ALL {
            let c = education().culture(culture);
            let offers_root = c.secondary.filieres.iter().any(|f| f == "root")
                || c.university.filieres.iter().any(|t| t.id == "root");
            assert_eq!(offers_root, culture == Culture::Eldhor, "{}", culture.id());
        }
    }

    #[test]
    fn chaque_filiere_de_metier_est_proposee_quelque_part() {
        for career in &careers().careers {
            for f in &career.filieres {
                assert!(
                    Culture::ALL.iter().any(|&culture| {
                        let c = education().culture(culture);
                        c.secondary.filieres.contains(f)
                            && c.university.filieres.iter().any(|t| &t.id == f)
                    }),
                    "{} : filière {f} jamais proposée jusqu'à l'université",
                    career.id
                );
            }
        }
    }

    #[test]
    fn le_metier_de_la_famille_est_atteignable_dans_chaque_culture() {
        for culture in Culture::ALL {
            let c = education().culture(culture);
            for class in &culture.data().classes {
                let family = career(&careers().family_trade(&class.id).career);
                if family.filieres.is_empty() {
                    continue;
                }
                assert!(
                    family
                        .filieres
                        .iter()
                        .any(|f| c.secondary.filieres.contains(f)),
                    "{} : secondaire sans filière pour {}",
                    class.id,
                    family.id
                );
                assert!(
                    family.filieres.iter().any(|f| c
                        .university
                        .filieres
                        .iter()
                        .any(|t| &t.id == f)),
                    "{} : université sans filière pour {}",
                    class.id,
                    family.id
                );
            }
        }
    }

    #[test]
    fn le_cursus_suit_l_age() {
        let mut rng = rand::rng();
        let mut stats = Stats::uniform(60);
        let mut state = EducationState::default();
        for age in 1..5 {
            assert!(
                state
                    .yearly(&mut rng, &mut stats, age, Culture::Atheria, false)
                    .is_empty()
            );
            assert_eq!(state.stage, Stage::NotEnrolled);
        }
        let events = state.yearly(&mut rng, &mut stats, 5, Culture::Atheria, false);
        assert!(events.contains(&EducationEvent::Enrolled {
            stage: Stage::Primary,
            culture: Culture::Atheria,
        }));
        for age in 6..=9 {
            state.yearly(&mut rng, &mut stats, age, Culture::Atheria, false);
            assert_eq!(state.stage, Stage::Primary);
        }
        state.yearly(&mut rng, &mut stats, 10, Culture::Atheria, false);
        assert_eq!(state.stage, Stage::Secondary);
        assert!(state.filiere.is_some());
    }

    #[test]
    fn le_primaire_fait_progresser_les_stats_de_la_culture() {
        let mut rng = rand::rng();
        let mut stats = Stats::uniform(10);
        let mut state = EducationState::default();
        for age in 5..=9 {
            state.yearly(&mut rng, &mut stats, age, Culture::Atheria, false);
        }
        assert_eq!(stats.get(Stat::Intellect), 15);
        assert_eq!(stats.get(Stat::Charisma), 15);
        assert_eq!(stats.get(Stat::Physical), 10);
    }

    #[test]
    fn un_bon_eleve_obtient_le_diplome_du_secondaire() {
        let mut rng = rand::rng();
        let mut stats = Stats::uniform(60);
        let mut state = EducationState::default();
        let mut events = Vec::new();
        for age in 5..=18 {
            events.extend(state.yearly(&mut rng, &mut stats, age, Culture::Atheria, false));
        }
        assert_eq!(state.stage, Stage::NotEnrolled);
        assert_eq!(
            state.diplomas,
            vec![Diploma {
                filiere: "codex".to_string(),
                level: LEVEL_SECONDARY,
            }]
        );
        assert!(events.contains(&EducationEvent::DiplomaEarned {
            filiere: "codex".to_string(),
            level: LEVEL_SECONDARY,
        }));
    }

    #[test]
    fn trois_mauvaises_annees_de_suite_font_renvoyer() {
        let mut rng = rand::rng();
        let mut stats = Stats::uniform(0);
        let mut state = EducationState::default();
        state.enroll(Stage::Secondary, Some("codex".to_string()), 0);

        // Stat à 0 : performance de 0 à 12 (le gain passif ajoute 1 par an), toujours sous le seuil.
        state.yearly(&mut rng, &mut stats, 10, Culture::Atheria, false);
        state.yearly(&mut rng, &mut stats, 11, Culture::Atheria, false);
        let events = state.yearly(&mut rng, &mut stats, 12, Culture::Atheria, false);
        assert_eq!(
            events,
            vec![EducationEvent::Expelled {
                stage: Stage::Secondary
            }]
        );
        assert!(!state.in_school());

        for age in 13..=18 {
            state.yearly(&mut rng, &mut stats, age, Culture::Atheria, false);
        }
        assert!(state.diplomas.is_empty());
    }

    #[test]
    fn l_universite_donne_un_diplome_de_niveau_2_en_fin_de_cursus() {
        let mut rng = rand::rng();
        let mut stats = Stats::uniform(80);
        let mut state = EducationState::default();
        assert!(state.start_university(Culture::Atheria, "flow"));
        assert_eq!(state.stage, Stage::University);
        assert_eq!(state.years_total, 3);

        state.yearly(&mut rng, &mut stats, 20, Culture::Atheria, false);
        state.yearly(&mut rng, &mut stats, 21, Culture::Atheria, false);
        assert!(state.in_school());
        let events = state.yearly(&mut rng, &mut stats, 22, Culture::Atheria, false);
        assert!(events.contains(&EducationEvent::DiplomaEarned {
            filiere: "flow".to_string(),
            level: LEVEL_UNIVERSITY,
        }));
        assert!(!state.in_school());
        assert!(state.holds_level(career("merchant"), 2));
    }

    #[test]
    fn l_universite_refuse_une_filiere_absente_ou_une_double_inscription() {
        let mut state = EducationState::default();
        assert!(!state.start_university(Culture::IronKhanate, "codex"));
        assert!(!state.start_university(Culture::Atheria, "root"));
        assert!(state.start_university(Culture::Atheria, "codex"));
        assert!(!state.start_university(Culture::Atheria, "flow"));
    }

    #[test]
    fn la_condition_d_entree_depend_d_un_stat() {
        let state = EducationState::default();
        let mut stats = Stats::uniform(49);
        assert!(!state.can_start_university(Culture::IronKhanate, "anvil", &stats));
        stats.set(Stat::Physical, 50);
        assert!(state.can_start_university(Culture::IronKhanate, "anvil", &stats));
        // Atheria n'a pas de condition d'entrée.
        assert!(state.can_start_university(Culture::Atheria, "codex", &Stats::uniform(0)));
    }

    #[test]
    fn un_diplome_ouvre_les_metiers_de_sa_filiere() {
        let mut state = EducationState::default();
        assert_eq!(state.level_for(career("official")), 0);
        state.add_diploma("codex", LEVEL_SECONDARY);

        assert!(state.holds_level(career("official"), 1));
        assert!(!state.holds_level(career("official"), 2));
        assert!(!state.holds_level(career("soldier"), 1)); // filière anvil
        assert!(state.holds_level(career("laborer"), 1)); // toutes filières
        assert_eq!(state.level_for(career("clergy")), 1);

        state.add_diploma("codex", LEVEL_UNIVERSITY);
        assert_eq!(state.diplomas.len(), 1);
        assert_eq!(state.level_for(career("official")), 2);
        assert_eq!(state.level_for(career("craft")), 2);
    }

    #[test]
    fn un_certificat_d_apprentissage_vaut_le_niveau_1_de_son_metier() {
        let mut state = EducationState::default();
        state.add_certificate("soldier");
        state.add_certificate("soldier");
        assert_eq!(state.certificates.len(), 1);
        assert_eq!(state.level_for(career("soldier")), 1);
        assert_eq!(state.level_for(career("official")), 0);
    }

    #[test]
    fn le_financement_suit_l_ordre_gratuit_bourse_famille_joueur() {
        let mut state = EducationState::default();
        let fund = |s: &EducationState, class: &str, estate, parent, money| {
            s.university_funding(Culture::Atheria, class, "codex", estate, parent, money)
        };
        // Cursus de codex à Atheria : 4 ans à 6 deniers = 24.
        assert_eq!(
            fund(&state, "priest", 0, false, 0),
            Some(Funding {
                payer: Payer::Free,
                amount: 0
            })
        );
        assert_eq!(fund(&state, "temple_servant", 10, true, 10), None);
        assert_eq!(
            fund(&state, "temple_servant", 30, true, 0),
            Some(Funding {
                payer: Payer::Family,
                amount: 24
            })
        );
        assert_eq!(fund(&state, "temple_servant", 30, false, 10), None);
        assert_eq!(
            fund(&state, "temple_servant", 30, false, 24),
            Some(Funding {
                payer: Payer::Player,
                amount: 24
            })
        );
        state.performance = SCHOLARSHIP_MIN_PERFORMANCE;
        assert_eq!(
            fund(&state, "temple_servant", 0, false, 0),
            Some(Funding {
                payer: Payer::Scholarship,
                amount: 0
            })
        );
    }

    #[test]
    fn une_culture_sans_frais_est_gratuite() {
        let state = EducationState::default();
        assert_eq!(
            state.university_funding(Culture::IronKhanate, "warrior", "anvil", 0, false, 0),
            Some(Funding {
                payer: Payer::Free,
                amount: 0
            })
        );
        assert_eq!(
            state.university_funding(Culture::IronKhanate, "warrior", "codex", 0, false, 0),
            None
        );
    }

    #[test]
    fn chaque_annee_d_etudes_renforce_la_stat_de_la_filiere_sans_effort() {
        let mut rng = rand::rng();
        let mut stats = Stats::uniform(50);
        let mut state = EducationState::default();
        state.enroll(Stage::Secondary, Some("anvil".to_string()), 0);
        for age in 10..13 {
            state.yearly(&mut rng, &mut stats, age, Culture::Atheria, false);
        }
        assert_eq!(stats.get(Stat::Physical), 53);
        assert_eq!(stats.get(Stat::Intellect), 50);
    }

    #[test]
    fn etudier_dur_ajoute_un_gain_et_ameliore_la_performance() {
        let mut rng = rand::rng();
        let mut stats = Stats::uniform(50);
        let mut state = EducationState::default();
        state.enroll(Stage::Secondary, Some("codex".to_string()), 0);

        let events = state.yearly(&mut rng, &mut stats, 10, Culture::Atheria, true);

        assert_eq!(
            events,
            vec![EducationEvent::SchoolGain {
                stat: Stat::Intellect,
                gain: SCHOOL_PASSIVE_GAIN + STUDY_HARD_GAIN,
                value: 50 + SCHOOL_PASSIVE_GAIN + STUDY_HARD_GAIN,
            }]
        );
        // 50 ± 10, plus le bonus d'effort.
        assert!(state.performance >= 50 - SCHOOL_SPREAD + STUDY_HARD_BONUS);
    }

    #[test]
    fn etudier_dur_ne_change_rien_au_primaire() {
        let mut rng = rand::rng();
        let mut stats = Stats::uniform(10);
        let mut state = EducationState::default();
        for age in 5..=9 {
            state.yearly(&mut rng, &mut stats, age, Culture::Atheria, true);
        }
        assert_eq!(stats.get(Stat::Intellect), 15);
    }

    #[test]
    fn les_etudes_ont_lieu_selon_l_etape_et_l_age_suivant() {
        let mut state = EducationState::default();
        assert!(!state.studies_in_year(10));
        state.enroll(Stage::Primary, None, 0);
        assert!(!state.studies_in_year(9));
        assert!(state.studies_in_year(10)); // le primaire mène au secondaire
        state.enroll(Stage::Secondary, Some("codex".to_string()), 0);
        assert!(state.studies_in_year(17));
        assert!(!state.studies_in_year(18)); // fin du secondaire
        state.enroll(Stage::University, Some("codex".to_string()), 4);
        assert!(state.studies_in_year(40));
    }

    #[test]
    fn choisir_sa_filiere_exige_le_secondaire_et_une_filiere_proposee() {
        let mut state = EducationState::default();
        assert!(!state.choose_track(Culture::Atheria, "codex")); // pas au secondaire
        state.enroll(Stage::Secondary, Some("codex".to_string()), 0);
        assert!(!state.choose_track(Culture::Atheria, "root")); // absente d'Atheria
        assert!(state.choose_track(Culture::Atheria, "anvil"));
        assert_eq!(state.filiere.as_deref(), Some("anvil"));
    }
}
