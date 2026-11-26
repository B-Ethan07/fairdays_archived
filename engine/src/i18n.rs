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

// --- Petits mots réutilisés (évite de dupliquer les `match`) ---------------

fn parent_word(gender: Gender, lang: Lang) -> &'static str {
    match (gender, lang) {
        (Gender::Male, Lang::Fr) => "Ton père",
        (Gender::Female, Lang::Fr) => "Ta mère",
        (Gender::Male, Lang::En) => "Your father",
        (Gender::Female, Lang::En) => "Your mother",
    }
}

fn sibling_word(gender: Gender, lang: Lang) -> &'static str {
    match (gender, lang) {
        (Gender::Male, Lang::Fr) => "Ton frère",
        (Gender::Female, Lang::Fr) => "Ta sœur",
        (Gender::Male, Lang::En) => "Your brother",
        (Gender::Female, Lang::En) => "Your sister",
    }
}

fn heirs_word(heirs: i32, lang: Lang) -> &'static str {
    match (heirs, lang) {
        (1, Lang::Fr) => "héritier",
        (_, Lang::Fr) => "héritiers",
        (1, Lang::En) => "heir",
        (_, Lang::En) => "heirs",
    }
}

// --- Rendu des événements ---------------------------------------------------

pub fn render(event: &LogEvent, lang: Lang) -> String {
    match (event, lang) {
        (LogEvent::PlayerDied { age }, Lang::Fr) => format!("Tu meurs à {age} ans."),
        (LogEvent::PlayerDied { age }, Lang::En) => {
            format!("You die at the age of {age}.")
        }

        (LogEvent::ParentDied { gender, name, age }, Lang::Fr) => {
            format!("{} {name} meurt à {age} ans.", parent_word(*gender, lang))
        }
        (LogEvent::ParentDied { gender, name, age }, Lang::En) => {
            format!(
                "{} {name} dies at the age of {age}.",
                parent_word(*gender, lang)
            )
        }

        (LogEvent::SiblingDied { gender, name, age }, Lang::Fr) => {
            format!("{} {name} meurt à {age} ans.", sibling_word(*gender, lang))
        }
        (LogEvent::SiblingDied { gender, name, age }, Lang::En) => {
            format!(
                "{} {name} dies at the age of {age}.",
                sibling_word(*gender, lang)
            )
        }

        (LogEvent::SiblingBorn { gender, name }, Lang::Fr) => {
            format!("{} {name} vient de naître.", sibling_word(*gender, lang))
        }
        (LogEvent::SiblingBorn { gender, name }, Lang::En) => {
            format!("{} {name} has just been born.", sibling_word(*gender, lang))
        }

        (
            LogEvent::Inherited {
                total,
                heirs,
                share,
            },
            Lang::Fr,
        ) => format!(
            "Tes parents ne sont plus. Leur patrimoine ({total} deniers) est partagé entre {heirs} {} : tu reçois {share} deniers.",
            heirs_word(*heirs, lang)
        ),
        (
            LogEvent::Inherited {
                total,
                heirs,
                share,
            },
            Lang::En,
        ) => format!(
            "Your parents are gone. Their estate ({total} deniers) is split between {heirs} {}: you receive {share} deniers.",
            heirs_word(*heirs, lang)
        ),
    }
}

/// Phrases génériques de l'interface (hors événements du moteur).
pub fn no_event(lang: Lang) -> &'static str {
    match lang {
        Lang::Fr => "Une année passe sans événement notable.",
        Lang::En => "A year passes without anything notable happening.",
    }
}

pub fn game_over(lang: Lang) -> &'static str {
    match lang {
        Lang::Fr => "Fin de la partie.",
        Lang::En => "Game over.",
    }
}

pub fn prompt(lang: Lang) -> &'static str {
    match lang {
        Lang::Fr => "[Entrée] pour vieillir d'un an, q pour quitter > ",
        Lang::En => "[Enter] to age one year, q to quit > ",
    }
}

pub fn year_header(age: u32, money: i32, lang: Lang) -> String {
    match lang {
        Lang::Fr => format!("--- {age} ans (argent : {money} deniers) ---"),
        Lang::En => format!("--- Age {age} (money: {money} deniers) ---"),
    }
}
