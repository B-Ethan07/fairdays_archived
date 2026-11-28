use rand::seq::IndexedRandom;
use rand::{Rng, RngExt};
use serde::{Deserialize, Serialize};

use crate::i18n::{Lang, t};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum HairColor {
    Black,
    Brown,
    Chestnut,
    Blond,
    Red,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum EyeColor {
    Brown,
    Blue,
    Green,
    Hazel,
    Grey,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum SkinTone {
    Pale,
    Fair,
    Olive,
    Tanned,
    Brown,
    Dark,
}

impl HairColor {
    fn id(&self) -> &'static str {
        match self {
            HairColor::Black => "black",
            HairColor::Brown => "brown",
            HairColor::Chestnut => "chestnut",
            HairColor::Blond => "blond",
            HairColor::Red => "red",
        }
    }
}

impl EyeColor {
    fn id(&self) -> &'static str {
        match self {
            EyeColor::Brown => "brown",
            EyeColor::Blue => "blue",
            EyeColor::Green => "green",
            EyeColor::Hazel => "hazel",
            EyeColor::Grey => "grey",
        }
    }
}

impl SkinTone {
    fn id(&self) -> &'static str {
        match self {
            SkinTone::Pale => "pale",
            SkinTone::Fair => "fair",
            SkinTone::Olive => "olive",
            SkinTone::Tanned => "tanned",
            SkinTone::Brown => "brown",
            SkinTone::Dark => "dark",
        }
    }
}

/// Poids de tirage des traits physiques d'une culture (données dans `world.json`,
/// clé `appearance`). Chaque liste contient des paires `[valeur, poids]` ; une valeur
/// absente de la liste n'est jamais tirée.
#[derive(Debug, Clone, Deserialize)]
pub struct AppearanceProfile {
    pub hair: Vec<(HairColor, u32)>,
    pub eyes: Vec<(EyeColor, u32)>,
    pub skin: Vec<(SkinTone, u32)>,
}

/// Tire une valeur selon ses poids.
fn draw<T: Copy>(rng: &mut impl Rng, weighted: &[(T, u32)]) -> T {
    weighted
        .choose_weighted(rng, |entry| entry.1)
        .expect("une liste d'apparence doit contenir au moins un poids > 0")
        .0
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub struct Appearance {
    pub hair: HairColor,
    pub eyes: EyeColor,
    pub skin: SkinTone,
}

// Choisit la valeur du père, de la mère, ou (10 %) une variation tirée dans le profil de la culture.
fn pick<T: Copy>(rng: &mut impl Rng, father: T, mother: T, random: T) -> T {
    match rng.random_range(0..100) {
        0..=44 => father,
        45..=89 => mother,
        _ => random,
    }
}

impl Appearance {
    /// Apparence tirée dans le profil d'une culture (parents du joueur).
    pub fn random(rng: &mut impl Rng, profile: &AppearanceProfile) -> Self {
        Appearance {
            hair: draw(rng, &profile.hair),
            eyes: draw(rng, &profile.eyes),
            skin: draw(rng, &profile.skin),
        }
    }

    /// Apparence d'un enfant : celle d'un parent, ou une variation du profil de la culture.
    pub fn inherit(
        rng: &mut impl Rng,
        father: &Appearance,
        mother: &Appearance,
        profile: &AppearanceProfile,
    ) -> Self {
        let random = Appearance::random(rng, profile);
        Appearance {
            hair: pick(rng, father.hair, mother.hair, random.hair),
            eyes: pick(rng, father.eyes, mother.eyes, random.eyes),
            skin: pick(rng, father.skin, mother.skin, random.skin),
        }
    }

    pub fn describe(&self, lang: Lang) -> String {
        t(
            lang,
            "appearance.description",
            &[
                (
                    "hair",
                    t(lang, &format!("appearance.hair.{}", self.hair.id()), &[]),
                ),
                (
                    "eyes",
                    t(lang, &format!("appearance.eyes.{}", self.eyes.id()), &[]),
                ),
                (
                    "skin",
                    t(lang, &format!("appearance.skin.{}", self.skin.id()), &[]),
                ),
            ],
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::names::Culture;

    const N: usize = 1000;

    fn tirages(culture: Culture) -> Vec<Appearance> {
        let mut rng = rand::rng();
        let profile = &culture.data().appearance;
        (0..N)
            .map(|_| Appearance::random(&mut rng, profile))
            .collect()
    }

    #[test]
    fn une_valeur_absente_du_profil_n_est_jamais_tiree() {
        // Aucun cheveu blond ni roux dans le profil d'Azure.
        for look in tirages(Culture::AzureArchipelago) {
            assert!(!matches!(look.hair, HairColor::Blond | HairColor::Red));
            assert!(!matches!(look.skin, SkinTone::Brown | SkinTone::Dark));
        }
    }

    #[test]
    fn les_cultures_ont_des_traits_distincts() {
        let part = |culture, test: fn(&Appearance) -> bool| {
            tirages(culture).iter().filter(|a| test(a)).count() as f32 / N as f32
        };
        let noirs: fn(&Appearance) -> bool = |a| a.hair == HairColor::Black;
        let bleus: fn(&Appearance) -> bool = |a| a.eyes == EyeColor::Blue;
        let foncee: fn(&Appearance) -> bool =
            |a| matches!(a.skin, SkinTone::Brown | SkinTone::Dark);
        assert!(part(Culture::AzureArchipelago, noirs) > 0.7);
        assert!(part(Culture::IronKhanate, noirs) > 0.5);
        assert!(part(Culture::VerridianImperium, foncee) > 0.6);
        assert!(part(Culture::IronKhanate, foncee) < 0.05);
        assert!(part(Culture::Eldhor, bleus) > part(Culture::VerridianImperium, bleus) + 0.1);
    }

    #[test]
    fn la_variation_heritee_reste_dans_le_profil_de_la_culture() {
        let mut rng = rand::rng();
        let culture = Culture::AzureArchipelago;
        let profile = &culture.data().appearance;
        let parent = Appearance::random(&mut rng, profile);
        for _ in 0..N {
            let child = Appearance::inherit(&mut rng, &parent, &parent, profile);
            assert!(profile.hair.iter().any(|(h, w)| *h == child.hair && *w > 0));
            assert!(profile.eyes.iter().any(|(e, w)| *e == child.eyes && *w > 0));
            assert!(profile.skin.iter().any(|(s, w)| *s == child.skin && *w > 0));
        }
    }
}
