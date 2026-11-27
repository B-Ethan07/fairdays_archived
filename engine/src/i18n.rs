use std::collections::HashMap;
use std::sync::OnceLock;

use serde_json::Value;

use crate::game::LogEvent;
use crate::names::Gender;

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

/// Textes d'une langue, à plat : "cultures.atheria.philosophy" -> "..."
struct Locale(HashMap<String, String>);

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

fn load(json: &str) -> Locale {
    let value: Value = serde_json::from_str(json).expect("fichier de langue invalide");
    let mut map = HashMap::new();
    flatten("", &value, &mut map);
    Locale(map)
}

fn locale(lang: Lang) -> &'static Locale {
    static FR: OnceLock<Locale> = OnceLock::new();
    static EN: OnceLock<Locale> = OnceLock::new();
    match lang {
        Lang::Fr => FR.get_or_init(|| load(include_str!("../locales/fr.json"))),
        Lang::En => EN.get_or_init(|| load(include_str!("../locales/en.json"))),
    }
}

/// Traduit une clé. Repli : anglais, puis la clé elle-même (visible en dev).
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

fn gender_key(g: Gender) -> &'static str {
    match g {
        Gender::Male => "male",
        Gender::Female => "female",
    }
}

pub fn render(event: &LogEvent, lang: Lang) -> String {
    match event {
        LogEvent::PlayerDied { age } => t(lang, "event.player_died", &[("age", age.to_string())]),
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
    }
}

// Interface : une ligne chacune, plus aucun `match` sur la langue.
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fr_et_en_ont_les_memes_cles() {
        let mut fr: Vec<_> = locale(Lang::Fr).0.keys().cloned().collect();
        let mut en: Vec<_> = locale(Lang::En).0.keys().cloned().collect();
        fr.sort();
        en.sort();
        assert_eq!(fr, en);
    }

    #[test]
    fn chaque_culture_a_ses_textes() {
        for c in &crate::world::world().cultures {
            for lang in [Lang::Fr, Lang::En] {
                assert!(
                    locale(lang)
                        .0
                        .contains_key(&format!("cultures.{}.name", c.id)),
                    "{} {:?}",
                    c.id,
                    lang
                );
            }
        }
    }
}
