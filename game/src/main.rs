mod game;
mod init_game;
mod logic_game;

use std::{path::Path, thread::sleep, time::Duration};

use engine::{
    traits::scene_logic::SceneLogic,
    types::{coords::TilemapCoord, engine::Engine, texture_size::TextureSize},
};
use macroquad::prelude::*;

use crate::game::Game;
pub(crate) mod language;

#[macroquad::main("MyGame")]
async fn main() {
    _ = include_bytes!("../../assets/very_important.png");
    let mut game: Game = Game::new();
    game.init();
    if !game
        .engine
        .load_sound(Path::new("./sound/game_music.ogg"), 0)
        .await
    {
        eprintln!("Cannot load sound");
    }
    game.engine.play_sound(0, true);
    game.gloop().await;
    //while engine.engine_loop().await {
    //    next_frame().await;
    //}
}
