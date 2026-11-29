use std::collections::HashMap;

use engine::{traits::scene_logic::SceneLogic, types::{coords::TilemapCoord, scene_update::SceneUpdateReturn::Continue}};
use macroquad::{input::KeyCode::Escape, prelude::*};

pub(crate) struct MenuSceneLogic {
    pub game_id: usize,
}

impl SceneLogic for MenuSceneLogic {
    fn update_tick(
        self: &mut Self,
        scene: &mut engine::types::scene::Scene,
    ) -> engine::types::scene_update::SceneUpdateReturn {
        _ = scene;
        engine::types::scene_update::SceneUpdateReturn::Switch(self.game_id)
    }
}

pub(crate) struct GameOverSceneLogic {
}

impl SceneLogic for GameOverSceneLogic {
    fn update_render(
        self: &mut Self,
        scene: &mut engine::types::scene::Scene,
    ) -> engine::types::scene_update::SceneUpdateReturn {
        _ = scene;
        if crate::init_game::SHOULD_EXIT.load(std::sync::atomic::Ordering::Relaxed) {
            return engine::types::scene_update::SceneUpdateReturn::Quit;
        }
        engine::types::scene_update::SceneUpdateReturn::Continue
    }
}



pub(crate) struct GameSceneLogic {
    pub menu_id: usize,
    pub player1: (u8, u8),
    pub player2: (u8, u8),
    pub tex: HashMap<String, usize>,
    pub total_dirty_floor: usize,
    pub total_cleaned_floor: usize,
    pub max_dirty_floor: usize,
    pub freezed_robot_tick_left: (usize, usize),
}

impl SceneLogic for GameSceneLogic {

    fn update_render(self: &mut Self, _scene: &mut engine::types::scene::Scene) -> engine::types::scene_update::SceneUpdateReturn {
        draw_text(format!("score: {:>5}/{}", self.total_dirty_floor, self.max_dirty_floor), 8.0, 25.0, 50.0, WHITE);
        Continue
    }

    fn update_tick(
        self: &mut Self,
        scene: &mut engine::types::scene::Scene,
    ) -> engine::types::scene_update::SceneUpdateReturn {
        _ = scene;
        if self.freezed_robot_tick_left.0 != 0 { 
            self.freezed_robot_tick_left.0 -= 1;
        }
        if self.freezed_robot_tick_left.1 != 0 { 
            self.freezed_robot_tick_left.1 -= 1;
        }
        if (rand::rand() as u8 % 100) > (85.0 - (self.total_cleaned_floor as f32) / 4.0) as u8 {
            let x_max: usize = 20;
            let y_max: usize = 20;
            let coord: TilemapCoord = TilemapCoord { x: rand::rand() as usize % x_max,
            y: rand::rand() as usize % y_max };
            scene.new_sprite(coord, self.tex.get("floor_dirty_3").unwrap().clone());
            self.total_dirty_floor+=1;
        }

        if (rand::rand() as u8 % 100) > 90 {
            let x_max: usize = 20;
            let y_max: usize = 20;
            let coord: TilemapCoord = TilemapCoord { x: rand::rand() as usize % x_max,
            y: rand::rand() as usize % y_max };
            scene.new_sprite(coord, self.tex.get("banana").unwrap().clone());
            self.total_dirty_floor+=1;
        }

        if (rand::rand() as u8 % 100) > 99 {
            let x_max: usize = 20;
            let y_max: usize = 20;
            let coord: TilemapCoord = TilemapCoord { x: rand::rand() as usize % x_max,
            y: rand::rand() as usize % y_max };
            scene.new_sprite(coord, self.tex.get("epitech").unwrap().clone());
        }


        for x in get_keys_down() {
            match x {
                KeyCode::D => {
                    if self.freezed_robot_tick_left.0 != 0 { break }
                    scene.get_sprite().get_mut(0).unwrap().add_x(1);
                }
                KeyCode::W => {
                    if self.freezed_robot_tick_left.0 != 0 { break }
                    scene.get_sprite().get_mut(0).unwrap().sub_y(1);
                }
                KeyCode::A => {
                    if self.freezed_robot_tick_left.0 != 0 { break }
                    scene.get_sprite().get_mut(0).unwrap().sub_x(1);
                }
                KeyCode::S => {
                    if self.freezed_robot_tick_left.0 != 0 { break }
                    scene.get_sprite().get_mut(0).unwrap().add_y(1);
                }

                KeyCode::Right => {
                    if self.freezed_robot_tick_left.1 != 0 { break }
                    scene.get_sprite().get_mut(1).unwrap().add_x(1);
                }
                KeyCode::Up => {
                    if self.freezed_robot_tick_left.1 != 0 { break }
                    scene.get_sprite().get_mut(1).unwrap().sub_y(1);
                }
                KeyCode::Left => {
                    if self.freezed_robot_tick_left.1 != 0 { break }
                    scene.get_sprite().get_mut(1).unwrap().sub_x(1);
                }
                KeyCode::Down => {
                    if self.freezed_robot_tick_left.1 != 0 { break }
                    scene.get_sprite().get_mut(1).unwrap().add_y(1);
                }

                Escape => {
                    return engine::types::scene_update::SceneUpdateReturn::Switch(0);
                }
                _  => {}
            }
        }
        self.player1 = (
            scene.get_sprite().get(0).unwrap().coord().x as u8,
            scene.get_sprite().get(0).unwrap().coord().y as u8,
        );
        self.player2 = (
            scene.get_sprite().get(1).unwrap().coord().x as u8,
            scene.get_sprite().get(1).unwrap().coord().y as u8,
        );
        // check if robots on dirty floor
        let robot_1 = scene.get_sprite_coord(TilemapCoord::from_tuple(self.player1)).unwrap();
        let robot_2 = scene.get_sprite_coord(TilemapCoord::from_tuple(self.player2)).unwrap();

        let mut target: Vec<TilemapCoord> = Vec::new();
        let mut target_spe: Vec<TilemapCoord> = Vec::new();

        for sp in scene.get_ref_sprite() {
            if sp == robot_1 {continue};
            if sp == robot_2 {continue};
            if sp.collide_with(robot_1) || sp.collide_with(robot_2) {
                if &sp.texture_id() == self.tex.get("epitech").unwrap() { 
                    for sp in scene.get_ref_sprite() {
                        if sp == robot_1 {continue};
                        if sp == robot_2 {continue};
                        if rand::rand() as usize % 100 > 50 {
                            target_spe.push(sp.coord());
                        }
                    }

                }
                if &sp.texture_id() == self.tex.get("banana").unwrap() {
                    self.total_dirty_floor -= 1;
                    if sp.collide_with(robot_1) {
                        self.freezed_robot_tick_left.0 = 5;
                    }
                    if sp.collide_with(robot_2) {
                        self.freezed_robot_tick_left.1 = 5;
                    }
                }
                target.push(sp.coord());
                continue;
            }
        }

        for t in target_spe {
            scene.del_sprite(t);
        }

        for t in target {
            scene.del_sprite(t);
            self.total_dirty_floor -= 1;
            self.total_cleaned_floor += 1;
        }
        if self.total_dirty_floor > self.max_dirty_floor {
            return engine::types::scene_update::SceneUpdateReturn::Switch(2)
        }
        engine::types::scene_update::SceneUpdateReturn::Continue
    }
}
