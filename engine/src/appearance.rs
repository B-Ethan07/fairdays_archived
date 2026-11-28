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
}

// Une valeur répétée dans la liste = plus de chances d'être tirée.
impl HairColor {
    const POOL: [HairColor; 7] = [
        HairColor::Black,
        HairColor::Brown,
        HairColor::Brown,
        HairColor::Chestnut,
        HairColor::Chestnut,
        HairColor::Blond,
        HairColor::Red,
    ];
    fn random(rng: &mut impl Rng) -> Self {
        *Self::POOL.choose(rng).unwrap()
    }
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
    const POOL: [EyeColor; 6] = [
        EyeColor::Brown,
        EyeColor::Brown,
        EyeColor::Blue,
        EyeColor::Green,
        EyeColor::Hazel,
        EyeColor::Grey,
    ];
    fn random(rng: &mut impl Rng) -> Self {
        *Self::POOL.choose(rng).unwrap()
    }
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
    const POOL: [SkinTone; 5] = [
        SkinTone::Pale,
        SkinTone::Fair,
        SkinTone::Fair,
        SkinTone::Olive,
        SkinTone::Tanned,
    ];
    fn random(rng: &mut impl Rng) -> Self {
        *Self::POOL.choose(rng).unwrap()
    }
    fn id(&self) -> &'static str {
        match self {
            SkinTone::Pale => "pale",
            SkinTone::Fair => "fair",
            SkinTone::Olive => "olive",
            SkinTone::Tanned => "tanned",
        }
    }
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub struct Appearance {
    pub hair: HairColor,
    pub eyes: EyeColor,
    pub skin: SkinTone,
}

// Choisit la valeur du père, de la mère, ou (10 %) une variation aléatoire.
fn pick<T: Copy>(rng: &mut impl Rng, father: T, mother: T, random: T) -> T {
    match rng.random_range(0..100) {
        0..=44 => father,
        45..=89 => mother,
        _ => random,
    }
}

impl Appearance {
    pub fn random(rng: &mut impl Rng) -> Self {
        Appearance {
            hair: HairColor::random(rng),
            eyes: EyeColor::random(rng),
            skin: SkinTone::random(rng),
        }
    }

    pub fn inherit(rng: &mut impl Rng, father: &Appearance, mother: &Appearance) -> Self {
        let (rh, re, rs) = (
            HairColor::random(rng),
            EyeColor::random(rng),
            SkinTone::random(rng),
        );
        Appearance {
            hair: pick(rng, father.hair, mother.hair, rh),
            eyes: pick(rng, father.eyes, mother.eyes, re),
            skin: pick(rng, father.skin, mother.skin, rs),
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
