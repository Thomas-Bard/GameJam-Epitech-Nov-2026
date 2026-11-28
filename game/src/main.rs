use std::{path::Path, thread::sleep, time::Duration};

use engine::{
    traits::scene_logic::SceneLogic,
    types::{coords::TilemapCoord, engine::Engine, texture_size::TextureSize},
};
use macroquad::prelude::*;
pub(crate) mod language;

pub(crate) struct RobotSceneLogic {}
pub(crate) struct CodeSceneLogic {}

impl SceneLogic for RobotSceneLogic {
    fn update(
        self: &mut Self,
        scene: &mut engine::types::scene::Scene,
    ) -> engine::types::scene_update::SceneUpdateReturn {
        _ = scene;
        engine::types::scene_update::SceneUpdateReturn::Continue
    }
}

impl SceneLogic for CodeSceneLogic {
    fn update(
        self: &mut Self,
        scene: &mut engine::types::scene::Scene,
    ) -> engine::types::scene_update::SceneUpdateReturn {
        _ = scene;
        sleep(Duration::new(1, 0));
        engine::types::scene_update::SceneUpdateReturn::Switch(0)
    }
}

#[macroquad::main("MyGame")]
async fn main() {
    _ = include_bytes!("../../assets/very_important.png");
    let mut engine: Engine = Engine::new();
    let tile_tid = engine.load_texture(
        Path::new("./assets/floor_1.png"),
        TextureSize {
            width: 24,
            height: 24,
        },
    );
    /*let lidar_tid = engine.load_texture(
        Path::new("./assets/lidar_straight1.png"),
        TextureSize {
            width: 24,
            height: 24,
        },
    );*/
    let tile_dirty_tid = engine.load_texture(
        Path::new("./assets/floor_dirty_2.png"),
        TextureSize {
            width: 24,
            height: 24,
        },
    );
    let tile_dirty_2_tid = engine.load_texture(
        Path::new("./assets/floor_dirty_3.png"),
        TextureSize {
            width: 24,
            height: 24,
        },
    );
    let robot_tid = engine.load_texture(
        Path::new("./assets/robot.png"),
        TextureSize {
            width: 24,
            height: 24,
        },
    );
    let ide_background = engine.load_texture(
        Path::new("./assets/ide_background.png"),
        TextureSize {
            width: 24,
            height: 24,
        },
    );
    let robot_scene_id = engine.new_scene(Box::from(RobotSceneLogic {}));
    let coding_scene_id = engine.new_scene(Box::from(CodeSceneLogic {}));
    //let texture_list = engine.get_textures();

    if let Ok(scene) = engine.get_scene(robot_scene_id) {
        scene.get_tilemap().set_base_texture(tile_tid);
        scene.get_tilemap().populate_ratio(tile_dirty_tid, 2);
        scene.get_tilemap().populate_ratio(tile_dirty_2_tid, 2);
        scene.new_sprite(TilemapCoord { x: 1, y: 1 }, robot_tid);
        //scene.create_codeblock(60, 60);
    }

    if let Ok(scene) = engine.get_scene(coding_scene_id) {
        scene.get_tilemap().set_base_texture(ide_background);
        scene.create_codeblock(60, 60);
    }

    engine.set_scene(coding_scene_id);
    while engine.engine_loop().await {
        next_frame().await;
    }
}
