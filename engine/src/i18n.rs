use std::collections::HashMap;
use std::sync::OnceLock;

use serde_json::Value;

use crate::event::LifeEvent;
use crate::game::LogEvent;
use crate::names::Gender;

/// Langue d'affichage. Elle ne fait PAS partie de `Game` :
/// une sauvegarde reste valable quelle que soit la langue choisie.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Lang {
    #[default]
    Fr,
    En,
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

fn flatten(prefix: &str, value: &Value, out: &mut HashMap<String, String>) {
    match value {
        Value::Object(map) => {
            for (k, child) in map {
                // L'utilisation de la clé de préfixe permet la modularisation !
                let key = if prefix.is_empty() {
                    k.clone()
                } else {
                    format!("{prefix}.{k}") // Exemple : si prefix = "lore.", la clé devient "lore.cultures"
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

fn load_locale(files: &[&str]) -> Locale {
    let mut map = HashMap::new();

    for json_data in files {
        let value: Value = serde_json::from_str(json_data).expect("fichier de langue invalide");
        flatten("", &value, &mut map);
    }
    Locale(map)
}

fn locale(lang: Lang) -> &'static Locale {
    static FR: OnceLock<Locale> = OnceLock::new();
    static EN: OnceLock<Locale> = OnceLock::new();

    match lang {
        Lang::Fr => FR.get_or_init(|| {
            load_locale(&[
                include_str!("../locales/fr/ui.json"),
                include_str!("../locales/fr/event.json"),
                include_str!("../locales/fr/lore.json"),
                include_str!("../locales/fr/birth.json"),
                include_str!("../locales/fr/character_sheet.json"),
                include_str!("../locales/fr/culture.json"),
                include_str!("../locales/fr/stats.json"),
                include_str!("../locales/fr/universe.json"),
            ])
        }),
        Lang::En => EN.get_or_init(|| {
            load_locale(&[
                include_str!("../locales/en/ui.json"),
                include_str!("../locales/en/event.json"),
                include_str!("../locales/en/lore.json"),
                include_str!("../locales/en/birth.json"),
                include_str!("../locales/en/character_sheet.json"),
                include_str!("../locales/en/culture.json"),
                include_str!("../locales/en/stats.json"),
                include_str!("../locales/en/universe.json"),
            ])
        }),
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
        LogEvent::LifeEventResolved { event, choice } => t(
            lang,
            &format!("event.{}.result_{}", event.id(), choice + 1),
            &[],
        ),
        LogEvent::ApprenticeshipIncome { amount } => t(
            lang,
            "event.apprenticeship_income",
            &[("amount", amount.to_string())],
        ),
        LogEvent::GraduateIncome { amount } => t(
            lang,
            "event.graduate_income",
            &[("amount", amount.to_string())],
        ),
        LogEvent::CareerIncome { amount } => t(
            lang,
            "event.career_income",
            &[("amount", amount.to_string())],
        ),
        LogEvent::CareerPromotion { rank } => t(
            lang,
            "event.career_promotion",
            &[("rank", rank.to_string())],
        ),
    }
}

pub fn life_event_prompt(event: LifeEvent, lang: Lang) -> String {
    t(lang, &format!("event.{}.prompt", event.id()), &[])
}

pub fn life_event_choice(event: LifeEvent, choice: u8, lang: Lang) -> String {
    t(
        lang,
        &format!("event.{}.choice_{}", event.id(), choice + 1),
        &[],
    )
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

// --- Tests : détectent les oublis de traduction avec `cargo test` -----------

#[cfg(test)]
mod tests {
    use super::*;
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
    fn fr_et_en_ont_les_memes_cles() {
        let mut fr: Vec<_> = locale(Lang::Fr).0.keys().cloned().collect();
        let mut en: Vec<_> = locale(Lang::En).0.keys().cloned().collect();
        fr.sort();
        en.sort();
        assert_eq!(fr, en);
    }

    #[test]
    fn fr_et_en_ont_les_memes_variables() {
        for (key, fr) in &locale(Lang::Fr).0 {
            let en = &locale(Lang::En).0[key];
            assert_eq!(
                placeholders(fr),
                placeholders(en),
                "variables différentes : {key}"
            );
        }
    }

    #[test]
    fn chaque_element_du_monde_a_ses_textes() {
        let w = world();
        for lang in [Lang::Fr, Lang::En] {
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
}
