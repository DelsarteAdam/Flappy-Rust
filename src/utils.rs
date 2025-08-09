use bevy::prelude::*;
use rand::Rng;
use crate::resources::*;

pub fn random_pipe_position() -> (f32, f32) {
    let mut rng = rand::rng();
    let lower = -rng.random_range(70.0..280.0); // Lower pipe position (negative)

    (lower, lower + 450.0)
}

pub fn is_game_active(game: Res<Game>) -> bool {
    game.state == GameState::Active
}

pub fn is_game_not_active(game: Res<Game>) -> bool {
    game.state != GameState::Active
}
