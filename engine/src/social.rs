use crate::i18n::{Lang, t};
use crate::names::Culture;
use crate::world::ClassData;

/// Expérience requise pour obtenir une promotion.
pub const EXPERIENCE_PER_RANK: u32 = 5;

// Les classes sociales dépendent de la culture : elles sont décrites dans
// `data/world.json` (`classes` : poids, rang, patrimoine) et nommées dans
// `locales/*.json` (`cultures.<culture>.classes.<id>`).
// Un personnage ne stocke que l'identifiant de sa classe (ex. "priest").

/// Les données d'une classe (poids, rang, patrimoine) pour une culture.
pub fn class_data(culture: Culture, class_id: &str) -> &'static ClassData {
    culture
        .data()
        .classes
        .iter()
        .find(|c| c.id == class_id)
        .unwrap_or_else(|| panic!("classe '{class_id}' inconnue pour {}", culture.id()))
}

/// Nom de la classe, au pluriel et en minuscules ("serviteurs du temple").
pub fn label(lang: Lang, culture: Culture, class_id: &str) -> String {
    t(
        lang,
        &format!("cultures.{}.classes.{class_id}", culture.id()),
        &[],
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn chaque_classe_a_ses_donnees_et_son_nom() {
        for culture in Culture::ALL {
            for class in &culture.data().classes {
                assert_eq!(class_data(culture, &class.id).id, class.id);
                for lang in [Lang::Fr, Lang::En] {
                    let nom = label(lang, culture, &class.id);
                    assert!(!nom.starts_with("cultures."), "nom manquant : {nom}");
                }
            }
        }
    }

    #[test]
    fn le_tirage_de_classe_donne_une_classe_de_la_culture() {
        let mut rng = rand::rng();
        for culture in Culture::ALL {
            for _ in 0..100 {
                let class = culture.data().random_class(&mut rng);
                assert!(culture.data().classes.iter().any(|c| c.id == class.id));
            }
        }
    }
}
