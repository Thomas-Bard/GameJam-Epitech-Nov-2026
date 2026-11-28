use std::path::Path;

use engine::types::{coords::TilemapCoord, engine::Engine, TextureSize::TextureSize};
use macroquad::prelude::*;

#[macroquad::main("MyGame")]
async fn main() {
    let mut engine: Engine = Engine::new();
    let tile_tid  = engine.load_texture(Path::new("./assets/floor_1.png"), TextureSize { width: 24, height: 24});
    let tile_dirty_tid  = engine.load_texture(Path::new("./assets/floor_dirty_2.png"), TextureSize { width: 24, height: 24});
    let tile_dirty_2_tid  = engine.load_texture(Path::new("./assets/floor_dirty_3.png"), TextureSize { width: 24, height: 24});
    let robot_tid = engine.load_texture(Path::new("./assets/robot.png"), TextureSize { width: 24, height: 24});
    let main_scene_id = engine.new_scene();
    let texture_list = engine.get_textures();
    let scene = engine.get_scene(main_scene_id);
    match scene {
        Ok(scene) => {
            scene.get_tilemap().set_base_texture(tile_tid);
            scene.get_tilemap().populate_ratio(tile_dirty_tid,2);
            scene.get_tilemap().populate_ratio(tile_dirty_2_tid,2);
            scene.new_sprite(TilemapCoord {x: 1, y: 1}, robot_tid);
        }
        Err(_) => {}
    }



    engine.set_scene(main_scene_id as isize);
    while engine.engine_loop().await {
        next_frame().await;
    };
}
