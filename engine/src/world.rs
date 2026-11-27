use serde::Deserialize;
use std::sync::OnceLock;

#[derive(Debug, Deserialize)]
pub struct World {
    pub stats: Vec<StatData>,
    pub cultures: Vec<CultureData>,
}

#[derive(Debug, Deserialize)]
pub struct StatData {
    pub id: String,
    pub trainable: bool,
}

#[derive(Debug, Deserialize)]
pub struct CultureData {
    pub id: String,
    pub names: Names,
    pub subcultures: Vec<SubcultureData>,
}

#[derive(Debug, Deserialize)]
pub struct Names {
    pub male: Vec<String>,
    pub female: Vec<String>,
    pub family: Vec<String>,
}

#[derive(Debug, Deserialize)]
pub struct SubcultureData {
    pub id: String,
    pub weight: u32,
    pub initial_bonus: Bonus,
}

#[derive(Debug, Clone, Copy, Deserialize)]
pub struct Bonus {
    pub physical: f32,
    pub looks: f32,
    pub intellect: f32,
    pub charisma: f32,
    pub magic: f32,
}

pub fn world() -> &'static World {
    static WORLD: OnceLock<World> = OnceLock::new();
    WORLD.get_or_init(|| {
        serde_json::from_str(include_str!("../data/world.json")).expect("world.json invalide")
    })
}
