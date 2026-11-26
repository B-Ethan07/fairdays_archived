use rand::{Rng, RngExt};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum SocialClass {
    Serf,
    Peasant,
    Artisan,
    Merchant,
    Gentry,
    Noble,
}

impl SocialClass {
    pub fn random(rng: &mut impl Rng) -> Self {
        match rng.random_range(0..100) {
            0..=39 => SocialClass::Serf,
            40..=69 => SocialClass::Peasant,
            70..=81 => SocialClass::Artisan,
            82..=89 => SocialClass::Merchant,
            90..=97 => SocialClass::Gentry,
            _ => SocialClass::Noble,
        }
    }

    pub fn label(&self) -> &'static str {
        match self {
            SocialClass::Serf => "serf",
            SocialClass::Peasant => "paysan libre",
            SocialClass::Artisan => "artisan",
            SocialClass::Merchant => "marchand",
            SocialClass::Gentry => "petite noblesse",
            SocialClass::Noble => "noble",
        }
    }

    /// Patrimoine de départ de la famille, en deniers.
    pub fn starting_estate(&self, rng: &mut impl Rng) -> i32 {
        let (min, max) = match self {
            SocialClass::Serf => (5, 20),
            SocialClass::Peasant => (20, 80),
            SocialClass::Artisan => (60, 200),
            SocialClass::Merchant => (150, 600),
            SocialClass::Gentry => (400, 1500),
            SocialClass::Noble => (2000, 8000),
        };
        rng.random_range(min..=max)
    }
}
