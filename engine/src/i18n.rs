use std::collections::HashMap;
use std::sync::OnceLock;

use serde_json::Value;

use crate::career::CareerEvent;
use crate::education::{Diploma, EducationEvent, Stage};
use crate::event::Effect;
use crate::game::LogEvent;
use crate::names::Gender;

/// Langue d'affichage. Elle ne fait PAS partie de `Game` :
/// une sauvegarde reste valable quelle que soit la langue choisie.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Lang {
    #[default]
    En,
    Fr,
}

impl Lang {
    /// "fr" / "en" (insensible à la casse). Renvoie None si inconnu.
    pub fn parse(code: &str) -> Option<Lang> {
        match code.trim().to_lowercase().as_str() {
            "fr" | "french" | "français" | "francais" => Some(Lang::Fr),
            "en" | "english" | "anglais" => Some(Lang::En),
            _ => None,
        }
    }
}

// --- Chargement des fichiers de langue --------------------------------------

/// Textes d'une langue, à plat : "cultures.atheria.philosophy" -> "..."
struct Locale(HashMap<String, String>);

/// Aplatit un JSON imbriqué en clés pointées. Le préfixe n'a pas de point
/// final : `flatten("a", {"b": "x"})` produit la clé "a.b".
fn flatten(prefix: &str, value: &Value, out: &mut HashMap<String, String>) {
    match value {
        Value::Object(map) => {
            for (k, child) in map {
                let key = if prefix.is_empty() {
                    k.clone()
                } else {
                    format!("{prefix}.{k}")
                };
                flatten(&key, child, out);
            }
        }
        Value::String(s) => {
            out.insert(prefix.to_string(), s.clone());
        }
        _ => {}
    }
}

/// Fusionne plusieurs fichiers JSON dans une seule table à plat.
/// Deux fichiers peuvent partager un préfixe sans conflit. Si une même clé
/// apparaît deux fois, le fichier le plus tard dans la liste l'emporte.
fn load_locale(files: &[&str]) -> Locale {
    let mut map = HashMap::new();
    for json_data in files {
        let value: Value = serde_json::from_str(json_data).expect("fichier de langue invalide");
        flatten("", &value, &mut map);
    }
    Locale(map)
}

/// Liste unique des fichiers de langue, partagée par le français et l'anglais.
macro_rules! locale_files {
    ($lang:literal) => {
        &[
            include_str!(concat!("../locales/", $lang, "/ui.json")),
            include_str!(concat!("../locales/", $lang, "/event.json")),
            include_str!(concat!("../locales/", $lang, "/career.json")),
            include_str!(concat!("../locales/", $lang, "/education.json")),
            include_str!(concat!("../locales/", $lang, "/lore.json")),
            include_str!(concat!("../locales/", $lang, "/birth.json")),
            include_str!(concat!("../locales/", $lang, "/character_sheet.json")),
            include_str!(concat!("../locales/", $lang, "/culture.json")),
            include_str!(concat!("../locales/", $lang, "/stats.json")),
            include_str!(concat!("../locales/", $lang, "/universe.json")),
            // Événements de vie
            include_str!(concat!("../locales/", $lang, "/events/health.json")),
            include_str!(concat!("../locales/", $lang, "/events/family.json")),
            include_str!(concat!("../locales/", $lang, "/events/work.json")),
            include_str!(concat!("../locales/", $lang, "/events/magic.json")),
            include_str!(concat!("../locales/", $lang, "/events/world.json")),
            include_str!(concat!("../locales/", $lang, "/events/career.json")),
            include_str!(concat!("../locales/", $lang, "/events/education.json")),
            include_str!(concat!("../locales/", $lang, "/events/activities.json")),
        ]
    };
}

fn locale(lang: Lang) -> &'static Locale {
    static FR: OnceLock<Locale> = OnceLock::new();
    static EN: OnceLock<Locale> = OnceLock::new();

    match lang {
        Lang::Fr => FR.get_or_init(|| load_locale(locale_files!("fr"))),
        Lang::En => EN.get_or_init(|| load_locale(locale_files!("en"))),
    }
}

/// Traduit une clé et remplace les `{variables}`.
/// Repli : anglais, puis la clé elle-même (visible en développement).
pub fn t(lang: Lang, key: &str, args: &[(&str, String)]) -> String {
    let template = locale(lang)
        .0
        .get(key)
        .or_else(|| locale(Lang::En).0.get(key))
        .map(String::as_str)
        .unwrap_or(key);
    let mut out = template.to_string();
    for (name, value) in args {
        out = out.replace(&format!("{{{name}}}"), value);
    }
    out
}

// --- Rendu des événements ---------------------------------------------------

fn gender_key(g: Gender) -> &'static str {
    match g {
        Gender::Male => "male",
        Gender::Female => "female",
    }
}

/// Nom d'un métier ("Travail manuel").
pub fn career_name(lang: Lang, career_id: &str) -> String {
    t(lang, &format!("careers.{career_id}.name"), &[])
}

/// Nom d'un rang dans un métier ("Contremaître").
pub fn rank_name(lang: Lang, career_id: &str, rank_id: &str) -> String {
    t(lang, &format!("careers.{career_id}.ranks.{rank_id}"), &[])
}

fn render_career(event: &CareerEvent, lang: Lang) -> String {
    match event {
        CareerEvent::ApprenticeIncome { amount } => t(
            lang,
            "event.apprenticeship_income",
            &[("amount", amount.to_string())],
        ),
        CareerEvent::Income { amount } => t(
            lang,
            "event.career_income",
            &[("amount", amount.to_string())],
        ),
        CareerEvent::Promoted { career, rank } => t(
            lang,
            "event.career_promotion",
            &[
                ("career", career_name(lang, career)),
                ("rank", rank_name(lang, career, rank)),
            ],
        ),
        CareerEvent::Fired { career } => t(
            lang,
            "event.career_fired",
            &[("career", career_name(lang, career))],
        ),
        CareerEvent::PromotionBlocked { career, rank } => t(
            lang,
            "event.career_blocked",
            &[
                ("career", career_name(lang, career)),
                ("rank", rank_name(lang, career, rank)),
            ],
        ),
    }
}

fn render_education(event: &EducationEvent, lang: Lang) -> String {
    match event {
        EducationEvent::Enrolled { stage, culture } => t(
            lang,
            &format!("education.enrolled.{}.{}", stage.id(), culture.id()),
            &[],
        ),
        EducationEvent::SchoolGain { stat, gain, value } => t(
            lang,
            "education.school_gain",
            &[
                ("stat", stat.label(lang)),
                ("gain", gain.to_string()),
                ("value", value.to_string()),
            ],
        ),
        EducationEvent::Expelled { stage } => {
            t(lang, &format!("education.expelled.{}", stage.id()), &[])
        }
        EducationEvent::DiplomaEarned { filiere, level } => t(
            lang,
            &format!("education.diploma.level_{level}"),
            &[("filiere", filiere_name(lang, filiere))],
        ),
    }
}
/// Nom de la variable de texte associée à un effet (None : pas de texte,
/// par exemple pour un drapeau ou un changement de métier).
fn effect_var(effect: &Effect) -> Option<&'static str> {
    match effect {
        Effect::Health(_) => Some("health"),
        Effect::Money(_) => Some("money"),
        Effect::Reputation(_) => Some("reputation"),
        Effect::Stat(stat, _) => Some(stat.id()),
        _ => None,
    }
}

/// Transforme les effets réellement appliqués en variables de texte.
/// On passe la valeur absolue : c'est le texte qui dit « baisse » ou « gagne ».
fn effect_args(effects: &[Effect]) -> Vec<(&'static str, String)> {
    effects
        .iter()
        .filter_map(|effect| {
            let name = effect_var(effect)?;
            let value = match effect {
                Effect::Health(n) | Effect::Money(n) | Effect::Reputation(n) => *n,
                Effect::Stat(_, n) => *n,
                _ => return None,
            };
            Some((name, value.abs().to_string()))
        })
        .collect()
}

pub fn render(event: &LogEvent, lang: Lang) -> String {
    match event {
        LogEvent::PlayerDied { age } => t(lang, "event.player_died", &[("age", age.to_string())]),
        LogEvent::StatImproved { stat, gain, value } => t(
            lang,
            "event.stat_improved",
            &[
                ("stat", stat.label(lang)),
                ("gain", gain.to_string()),
                ("value", value.to_string()),
            ],
        ),
        LogEvent::StatAtMax { stat } => t(lang, "event.stat_at_max", &[("stat", stat.label(lang))]),
        LogEvent::ParentDied { gender, name, age } => t(
            lang,
            &format!("event.parent_died.{}", gender_key(*gender)),
            &[("name", name.clone()), ("age", age.to_string())],
        ),
        LogEvent::SiblingDied { gender, name, age } => t(
            lang,
            &format!("event.sibling_died.{}", gender_key(*gender)),
            &[("name", name.clone()), ("age", age.to_string())],
        ),
        LogEvent::SiblingBorn { gender, name } => t(
            lang,
            &format!("event.sibling_born.{}", gender_key(*gender)),
            &[("name", name.clone())],
        ),
        LogEvent::Inherited {
            total,
            heirs,
            share,
        } => {
            let form = if *heirs == 1 { "one" } else { "other" };
            t(
                lang,
                &format!("event.inherited.{form}"),
                &[
                    ("total", total.to_string()),
                    ("heirs", heirs.to_string()),
                    ("share", share.to_string()),
                ],
            )
        }
        LogEvent::EventOutcome {
            event_id,
            choice_id,
            outcome,
            effects,
        } => {
            // `outcome` est un index à partir de 0 ; les clés commencent à 1.
            let key = match choice_id {
                Some(choice) => format!("life.{event_id}.{choice}.outcome_{}", outcome + 1),
                None => format!("life.{event_id}.outcome_{}", outcome + 1),
            };
            let mut text = t(lang, &key, &effect_args(effects));
            // Frais d'université : qui a payé.
            for effect in effects {
                if let Effect::Tuition { payer, amount } = effect {
                    text.push('\n');
                    text.push_str(&t(
                        lang,
                        &format!("education.tuition.{}", payer.id()),
                        &[("amount", amount.to_string())],
                    ));
                }
            }
            text
        }
        LogEvent::Career(event) => render_career(event, lang),
        LogEvent::Education(event) => render_education(event, lang),
    }
}

/// Question posée au joueur pour un événement à choix.
pub fn life_event_prompt(event_id: &str, lang: Lang) -> String {
    t(lang, &format!("life.{event_id}.prompt"), &[])
}

/// Libellé d'un choix. Il ne reçoit aucune variable : pas de chiffre dedans.
pub fn life_event_choice(event_id: &str, choice_id: &str, lang: Lang) -> String {
    t(lang, &format!("life.{event_id}.{choice_id}.label"), &[])
}

/// Libellé d'une activité (le coût est écrit dans le texte).
pub fn activity_label(id: &str, lang: Lang) -> String {
    t(lang, &format!("life.{id}.label"), &[])
}

// --- Interface --------------------------------------------------------------

pub fn prompt(lang: Lang) -> String {
    t(lang, "ui.prompt", &[])
}

pub fn no_event(lang: Lang) -> String {
    t(lang, "ui.no_event", &[])
}

pub fn game_over(lang: Lang) -> String {
    t(lang, "ui.game_over", &[])
}

pub fn year_header(age: u32, money: i32, lang: Lang) -> String {
    t(
        lang,
        "ui.year_header",
        &[("age", age.to_string()), ("money", money.to_string())],
    )
}
// --- Éducation --------------------------------------------------------------

/// Nom d'une filière ("The Codex").
pub fn filiere_name(lang: Lang, filiere_id: &str) -> String {
    t(lang, &format!("education.filieres.{filiere_id}"), &[])
}

/// Nom d'une étape scolaire ("Secondary school").
pub fn stage_name(lang: Lang, stage: Stage) -> String {
    t(lang, &format!("education.stage.{}", stage.id()), &[])
}

/// Liste des diplômes ("The Codex (secondary), The Flow (university)") ou "none".
pub fn diplomas_summary(lang: Lang, diplomas: &[Diploma]) -> String {
    if diplomas.is_empty() {
        return t(lang, "education.no_diplomas", &[]);
    }
    diplomas
        .iter()
        .map(|d| {
            t(
                lang,
                "education.diploma_label",
                &[
                    ("filiere", filiere_name(lang, &d.filiere)),
                    (
                        "level",
                        t(lang, &format!("education.level.{}", d.level), &[]),
                    ),
                ],
            )
        })
        .collect::<Vec<_>>()
        .join(", ")
}
// --- Tests : vérifient la complétude des textes anglais ---------------------

#[cfg(test)]
mod tests {
    use super::*;
    use crate::career::careers;
    use crate::event::all_event_defs;
    use crate::world::world;

    fn placeholders(s: &str) -> Vec<String> {
        let mut out = Vec::new();
        let mut rest = s;
        while let Some(start) = rest.find('{') {
            match rest[start..].find('}') {
                Some(end) => {
                    out.push(rest[start + 1..start + end].to_string());
                    rest = &rest[start + end + 1..];
                }
                None => break,
            }
        }
        out.sort();
        out
    }

    #[test]
    fn chaque_element_du_monde_a_ses_textes() {
        let w = world();
        for lang in [Lang::En] {
            let l = locale(lang);
            for s in &w.stats {
                for f in ["name", "description"] {
                    let key = format!("stats.{}.{f}", s.id);
                    assert!(l.0.contains_key(&key), "{key} ({lang:?})");
                }
            }
            for c in &w.cultures {
                for f in [
                    "name",
                    "location",
                    "cultural_trait",
                    "philosophy",
                    "politics",
                    "religion",
                ] {
                    let key = format!("cultures.{}.{f}", c.id);
                    assert!(l.0.contains_key(&key), "{key} ({lang:?})");
                }
                for sc in &c.subcultures {
                    for f in ["name", "accent", "type", "trait_narrative"] {
                        let key = format!("cultures.{}.subcultures.{}.{f}", c.id, sc.id);
                        assert!(l.0.contains_key(&key), "{key} ({lang:?})");
                    }
                }
                for cl in &c.classes {
                    let key = format!("cultures.{}.classes.{}", c.id, cl.id);
                    assert!(l.0.contains_key(&key), "{key} ({lang:?})");
                }
            }
        }
    }

    #[test]
    fn l_education_a_ses_textes() {
        use crate::education::{Stage, education};
        use crate::names::Culture;

        let l = locale(Lang::En);
        for f in &education().filieres {
            let key = format!("education.filieres.{}", f.id);
            assert!(l.0.contains_key(&key), "{key}");
        }
        for culture in Culture::ALL {
            for stage in [Stage::Primary, Stage::Secondary] {
                let key = format!("education.enrolled.{}.{}", stage.id(), culture.id());
                assert!(l.0.contains_key(&key), "{key}");
            }
        }
        for key in [
            "education.school_gain",
            "education.expelled.secondary",
            "education.expelled.university",
            "education.diploma.level_1",
            "education.diploma.level_2",
            "education.tuition.free",
            "education.tuition.scholarship",
            "education.tuition.family",
            "education.tuition.player",
            "education.stage.none",
            "education.stage.primary",
            "education.stage.secondary",
            "education.stage.university",
            "education.level.1",
            "education.level.2",
            "education.diploma_label",
            "education.no_diplomas",
        ] {
            assert!(l.0.contains_key(key), "{key}");
        }
    }

    #[test]
    fn chaque_metier_et_chaque_rang_ont_leurs_textes() {
        for lang in [Lang::En] {
            let l = locale(lang);
            assert!(l.0.contains_key("careers.none"), "careers.none ({lang:?})");
            for career in &careers().careers {
                let key = format!("careers.{}.name", career.id);
                assert!(l.0.contains_key(&key), "{key} ({lang:?})");
                for rank in &career.ranks {
                    let key = format!("careers.{}.ranks.{}", career.id, rank.id);
                    assert!(l.0.contains_key(&key), "{key} ({lang:?})");
                }
            }
            for key in [
                "event.career_promotion",
                "event.career_fired",
                "event.career_income",
                "event.apprenticeship_income",
                "event.career_blocked",
            ] {
                assert!(l.0.contains_key(key), "{key} ({lang:?})");
            }
        }
    }

    /// Vérifie qu'un texte existe et que ses `{variables}` correspondent
    /// bien à des effets présents dans le résultat correspondant.
    fn check_outcome(lang: Lang, key: &str, effects: &[Effect]) {
        let text = locale(lang)
            .0
            .get(key)
            .unwrap_or_else(|| panic!("clé manquante : {key} ({lang:?})"));
        let available: Vec<&str> = effects.iter().filter_map(effect_var).collect();
        for var in placeholders(text) {
            assert!(
                available.contains(&var.as_str()),
                "{{{var}}} sans effet correspondant dans {key} ({lang:?})"
            );
        }
    }

    #[test]
    fn chaque_evenement_a_ses_textes() {
        for lang in [Lang::En] {
            let l = locale(lang);
            for act in crate::activities::all() {
                let key = format!("life.{}.label", act.id);
                assert!(l.0.contains_key(&key), "{key} ({lang:?})");
            }
            for ev in all_event_defs().iter().chain(crate::activities::all()) {
                // Événement passif : des résultats directement sous l'événement.
                for (i, outcome) in ev.outcomes.iter().enumerate() {
                    let key = format!("life.{}.outcome_{}", ev.id, i + 1);
                    check_outcome(lang, &key, &outcome.effects);
                }
                // Événement à choix : une question, puis un libellé et des résultats par choix.
                if !ev.choices.is_empty() {
                    let key = format!("life.{}.prompt", ev.id);
                    assert!(l.0.contains_key(&key), "{key} ({lang:?})");
                }
                for ch in &ev.choices {
                    let key = format!("life.{}.{}.label", ev.id, ch.id);
                    let label =
                        l.0.get(&key)
                            .unwrap_or_else(|| panic!("clé manquante : {key} ({lang:?})"));
                    assert!(
                        placeholders(label).is_empty(),
                        "un libellé ne doit pas contenir de variable : {key} ({lang:?})"
                    );
                    for (i, outcome) in ch.outcomes.iter().enumerate() {
                        let key = format!("life.{}.{}.outcome_{}", ev.id, ch.id, i + 1);
                        check_outcome(lang, &key, &outcome.effects);
                    }
                }
            }
        }
    }
}
