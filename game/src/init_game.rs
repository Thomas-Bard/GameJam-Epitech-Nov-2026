use std::path::Path;

use crate::{
    game::Game, logic_game::{GameOverSceneLogic, GameSceneLogic, MenuSceneLogic},
};
use std::sync::atomic::{AtomicBool, Ordering};

use engine::{
    types::{coords::TilemapCoord, texture_size::TextureSize},
    ui::builtins::{button::WidgetButton, label::WidgetLabel},
};
use macroquad::{math::Vec2, prelude::rand, window::{screen_height, screen_width}};

pub static SHOULD_EXIT: AtomicBool = AtomicBool::new(false);

fn exit(_: &mut WidgetButton) {
    SHOULD_EXIT.store(true, Ordering::Relaxed);
}

impl Game {
    pub fn load_textures(&mut self) {
        self.textures.insert(
            "floor".into(),
            self.engine.load_texture(
                Path::new("./assets/floor_1.png"),
                TextureSize {
                    width: 24,
                    height: 24,
                },
            ),
        );
        self.engine.load_sound(Path::new("./sound/game_music.flac"), 0);
        self.textures.insert(
            "epitech".into(),
            self.engine.load_texture(
                Path::new("./assets/epitech.png"),
                TextureSize {
                    width: 24,
                    height: 24,
                },
            ),
        );

        self.textures.insert(
            "gameover".into(),
            self.engine.load_texture(
                Path::new("./assets/gameover.png"),
                TextureSize {
                    width: 24,
                    height: 24,
                },
            ),
        );

        self.textures.insert(
            "banana".into(),
            self.engine.load_texture(
                Path::new("./assets/banana.png"),
                TextureSize {
                    width: 480,
                    height: 480,
                },
            ),
        );

        /*let lidar_tid = engine.load_texture(
            Path::new("./assets/lidar_straight1.png"),
            TextureSize {
                width: 24,
                height: 24,
            },
        );*/
        self.textures.insert(
            "floor_dirty_2".into(),
            self.engine.load_texture(
                Path::new("./assets/floor_dirty_2.png"),
                TextureSize {
                    width: 24,
                    height: 24,
                },
            ),
        );
        self.textures.insert(
            "floor_dirty_3".into(),
            self.engine.load_texture(
                Path::new("./assets/floor_dirty_3.png"),
                TextureSize {
                    width: 24,
                    height: 24,
                },
            ),
        );
        self.textures.insert(
            "robot".into(),
            self.engine.load_texture(
                Path::new("./assets/robot.png"),
                TextureSize {
                    width: 24,
                    height: 24,
                },
            ),
        );
        self.textures.insert(
            "ide_background".into(),
            self.engine.load_texture(
                Path::new("./assets/ide_background.png"),
                TextureSize {
                    width: 24,
                    height: 24,
                },
            ),
        );
    }

    #[rustfmt::skip]
    pub fn create_scenes(&mut self) {
        _ = { self.scenes.insert("menu".into(), self.scenes.len()); 
              self.scenes.insert("game".into(), self.scenes.len());
              self.scenes.insert("gameover".into(), self.scenes.len());
              self.scenes.get("menu").unwrap().clone();
              self.scenes.get("game").unwrap().clone();
              self.scenes.get("gameover").unwrap().clone();
        }.clone();
        _ = { for (scene_name, scene_id) in self.scenes.iter().clone() { if String::from_utf8(scene_name.clone().into_bytes()).unwrap() == String::from("menu") { let mut game_id: Option<usize> = None; for (other_name, other_id) in self.scenes.iter().clone() { if other_name == &String::from("game") { game_id = Some(other_id.clone()); } } self.engine.new_scene(Box::from(MenuSceneLogic { game_id: game_id.unwrap() }), Some(scene_id.clone()).unwrap()); } } }.clone();
        _ = { for (scene_name, scene_id) in self.scenes.iter().clone() { if String::from_utf8(scene_name.clone().into_bytes()).unwrap() == String::from("game") { let mut menu_id: Option<usize> = None; for (other_name, other_id) in self.scenes.iter().clone() { if other_name == &String::from("menu") { menu_id = Some(other_id.clone()); } } self.engine.new_scene(Box::from(
                GameSceneLogic { menu_id: menu_id.unwrap(), player1: (0, 0), player2: (0, 1), tex: self.textures.clone(), total_dirty_floor: 1, max_dirty_floor: 15, total_cleaned_floor: 0,
                freezed_robot_tick_left: (0, 0)
                }),
        Some(scene_id.clone()).unwrap()); } } }.clone();
        _ = { for (scene_name, scene_id) in self.scenes.iter().clone() { if String::from_utf8(scene_name.clone().into_bytes()).unwrap() == String::from("gameover") { let mut game_id: Option<usize> = None; for (other_name, other_id) in self.scenes.iter().clone() { if other_name == &String::from("game") { game_id = Some(other_id.clone()); } } self.engine.new_scene(Box::from(GameOverSceneLogic { }), Some(scene_id.clone()).unwrap()); } } }.clone();

        let center = Vec2::new(screen_width() / 2.0, screen_height() / 2.0);
        let gameover_id = self.scenes.get("gameover").unwrap().clone();

        WidgetLabel::add_label(self.engine.get_scene(gameover_id).unwrap(), &String::from("game over"), 90.0, Vec2::new(center.x, center.y - 130.0), Vec2::new(1000.0, 130.0), 1);

        WidgetButton::add_button(self.engine.get_scene(gameover_id).unwrap(), &String::from("exit"), 50.0, exit, Vec2::new(center.x, center.y + 120.0), Vec2::new(260.0, 80.0), 0);

        self.engine.get_scene(self.scenes.get("game").unwrap().clone()).unwrap().get_tilemap().set_base_texture(self.textures.get("floor").unwrap().clone());
        self.engine.get_scene(self.scenes.get("game").unwrap().clone()).unwrap().new_sprite(TilemapCoord { x: 0, y: 0}, self.textures.get("robot").unwrap().clone());
        self.engine.get_scene(self.scenes.get("game").unwrap().clone()).unwrap().new_sprite(TilemapCoord { x: 0, y: 1}, self.textures.get("robot").unwrap().clone());


        self.engine.get_scene(self.scenes.get("gameover").unwrap().clone()).unwrap().new_sprite(TilemapCoord { x: 0, y: 0}, self.textures.get("gameover").unwrap().clone());

                let x_max: usize = 20;
                let y_max: usize = 20;
                let coord: TilemapCoord = TilemapCoord { x: rand::rand() as usize % x_max,
                y: rand::rand() as usize % y_max };
                self.engine.get_scene(self.scenes.get("game").unwrap().clone()).unwrap().new_sprite(coord, self.textures.get("floor_dirty_3").unwrap().clone());


        self.engine.set_scene(
            self.scenes.get("menu").unwrap().clone()
        );
        self.engine.play_sound(0, true);
    }
}
