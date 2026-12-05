//! Façade WASM du moteur : aucune logique de jeu ici, seulement la conversion
//! des appels JS en appels `engine`. Les types TypeScript sont générés par `tsify`.

use engine::catalog::{self, Catalog};
use engine::game::Game;
use engine::view::{self, BirthView, GameView, TurnResult, YearInput};
use wasm_bindgen::prelude::*;

#[wasm_bindgen(start)]
pub fn start() {
    console_error_panic_hook::set_once();
}

/// Une partie en cours. L'état vit côté WASM ; le front en lit des vues.
#[wasm_bindgen]
pub struct GameSession {
    game: Game,
}

#[wasm_bindgen]
impl GameSession {
    /// Nouvelle vie.
    #[wasm_bindgen(constructor)]
    pub fn new() -> GameSession {
        GameSession {
            game: Game::new(&mut rand::rng()),
        }
    }

    /// Recharge une partie depuis `to_save()`.
    #[wasm_bindgen(js_name = fromSave)]
    pub fn from_save(json: &str) -> Result<GameSession, JsError> {
        Ok(GameSession {
            game: serde_json::from_str(json)?,
        })
    }

    #[wasm_bindgen(js_name = toSave)]
    pub fn to_save(&self) -> Result<String, JsError> {
        Ok(serde_json::to_string(&self.game)?)
    }

    pub fn snapshot(&self) -> GameView {
        view::snapshot(&self.game)
    }

    pub fn birth(&self) -> BirthView {
        view::birth(&self.game)
    }

    pub fn advance(&mut self, input: YearInput) -> Result<TurnResult, JsError> {
        Ok(view::advance(&mut self.game, &mut rand::rng(), &input)?)
    }

    #[wasm_bindgen(js_name = resolveChoice)]
    pub fn resolve_choice(&mut self, index: usize) -> Result<TurnResult, JsError> {
        Ok(view::resolve(&mut self.game, &mut rand::rng(), index)?)
    }
}

impl Default for GameSession {
    fn default() -> Self {
        Self::new()
    }
}

/// Inventaire du monde, pour le test de complétude des traductions.
#[wasm_bindgen(js_name = catalog)]
pub fn world_catalog() -> Catalog {
    catalog::build()
}
