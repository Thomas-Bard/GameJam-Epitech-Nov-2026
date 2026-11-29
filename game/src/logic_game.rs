use engine::traits::scene_logic::SceneLogic;
use macroquad::{input::KeyCode::Escape, prelude::*};

use crate::game::Game;

pub(crate) struct MenuSceneLogic {
    pub game_id: usize,
}

impl SceneLogic for MenuSceneLogic {
    fn update(
        self: &mut Self,
        scene: &mut engine::types::scene::Scene,
    ) -> engine::types::scene_update::SceneUpdateReturn {
        _ = scene;
        engine::types::scene_update::SceneUpdateReturn::Switch(self.game_id)
    }
}

pub(crate) struct GameSceneLogic {
    pub menu_id: usize,
    pub player1: (u8, u8),
    pub player2: (u8, u8),
}

impl SceneLogic for GameSceneLogic {
    fn update(
        self: &mut Self,
        scene: &mut engine::types::scene::Scene,
    ) -> engine::types::scene_update::SceneUpdateReturn {
        _ = scene;
        for x in get_keys_down() {
            match x {
                KeyCode::D => {
                    scene.get_sprite().get_mut(0).unwrap().add_x(1);
                }
                KeyCode::W => {
                    scene.get_sprite().get_mut(0).unwrap().sub_y(1);
                }
                KeyCode::A => {
                    scene.get_sprite().get_mut(0).unwrap().sub_x(1);
                }
                KeyCode::S => {
                    scene.get_sprite().get_mut(0).unwrap().add_y(1);
                }

                KeyCode::Right => {
                    scene.get_sprite().get_mut(1).unwrap().add_x(1);
                }
                KeyCode::Up => {
                    scene.get_sprite().get_mut(1).unwrap().sub_y(1);
                }
                KeyCode::Left => {
                    scene.get_sprite().get_mut(1).unwrap().sub_x(1);
                }
                KeyCode::Down => {
                    scene.get_sprite().get_mut(1).unwrap().add_y(1);
                }

                Escape => {
                    return engine::types::scene_update::SceneUpdateReturn::Switch(0);
                }
                _  => {}
            }
        }
        engine::types::scene_update::SceneUpdateReturn::Continue
    }
}
