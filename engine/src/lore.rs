use crate::i18n::{Lang, t};
use crate::names::Culture;

/// Texte d'un champ d'une culture : `cultures.<id>.<field>`.
fn culture_text(lang: Lang, culture: Culture, field: &str) -> String {
    t(lang, &format!("cultures.{}.{field}", culture.id()), &[])
}

pub fn world_title(lang: Lang) -> String {
    t(lang, "lore.title", &[])
}

pub fn world_paragraphs(lang: Lang) -> Vec<String> {
    ["lore.intro.p1", "lore.intro.p2", "lore.intro.p3"]
        .iter()
        .map(|key| t(lang, key, &[]))
        .collect()
}

/// Présentation d'une culture, ligne par ligne.
/// Les sous-cultures ne sont listées que s'il y en a plusieurs.
pub fn culture_lines(culture: Culture, lang: Lang) -> Vec<String> {
    let text = |field: &str| culture_text(lang, culture, field);
    let mut lines = vec![
        t(
            lang,
            "lore.culture.header",
            &[("name", text("name")), ("location", text("location"))],
        ),
        t(
            lang,
            "lore.culture.trait",
            &[("text", text("cultural_trait"))],
        ),
        t(
            lang,
            "lore.culture.philosophy",
            &[("text", text("philosophy"))],
        ),
        t(lang, "lore.culture.politics", &[("text", text("politics"))]),
        t(lang, "lore.culture.religion", &[("text", text("religion"))]),
    ];

    let subcultures = &culture.data().subcultures;
    if subcultures.len() > 1 {
        lines.push(t(lang, "lore.culture.subcultures", &[]));
        for sc in subcultures {
            let sub = |field: &str| {
                t(
                    lang,
                    &format!("cultures.{}.subcultures.{}.{field}", culture.id(), sc.id),
                    &[],
                )
            };
            lines.push(t(
                lang,
                "lore.culture.subculture_line",
                &[
                    ("name", sub("name")),
                    ("type", sub("type")),
                    ("trait", sub("trait_narrative")),
                ],
            ));
        }
    }
    lines
}

/// Texte d'introduction complet de la partie, ligne par ligne.
pub fn intro_lines(lang: Lang) -> Vec<String> {
    let mut lines = vec![format!("=== {} ===", world_title(lang)), String::new()];
    for p in world_paragraphs(lang) {
        lines.push(p);
        lines.push(String::new());
    }
    lines.push(t(lang, "lore.peoples", &[]));
    for culture in Culture::ALL {
        lines.push(String::new());
        lines.extend(culture_lines(culture, lang));
    }
    lines
}

/// Ligne affichée à la naissance pour situer le personnage dans le monde.
pub fn birth_line(culture: Culture, lang: Lang) -> String {
    t(
        lang,
        "lore.birth",
        &[
            ("name", culture_text(lang, culture, "name")),
            ("location", culture_text(lang, culture, "location")),
        ],
    )
}

/// Courant du personnage, seulement si sa culture en a plusieurs (ex. Solgard / Selenia).
pub fn subculture_line(culture: Culture, subculture_id: &str, lang: Lang) -> Option<String> {
    if culture.data().subcultures.len() < 2 {
        return None;
    }
    let field = |f: &str| {
        t(
            lang,
            &format!("cultures.{}.subcultures.{subculture_id}.{f}", culture.id()),
            &[],
        )
    };
    Some(t(
        lang,
        "lore.birth_subculture",
        &[("name", field("name")), ("type", field("type"))],
    ))
}

/// Phrase de tempérament de la sous-culture (`trait_narrative`).
pub fn trait_line(culture: Culture, subculture_id: &str, lang: Lang) -> String {
    let text = t(
        lang,
        &format!(
            "cultures.{}.subcultures.{subculture_id}.trait_narrative",
            culture.id()
        ),
        &[],
    );
    t(lang, "lore.birth_trait", &[("text", text)])
}

pub fn continue_prompt(lang: Lang) -> String {
    t(lang, "ui.begin", &[])
}
