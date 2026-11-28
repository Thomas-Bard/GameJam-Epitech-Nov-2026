use engine::traits::scene_logic::SceneLogic;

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
}

impl SceneLogic for GameSceneLogic {
    fn update(
        self: &mut Self,
        scene: &mut engine::types::scene::Scene,
    ) -> engine::types::scene_update::SceneUpdateReturn {
        _ = scene;
        engine::types::scene_update::SceneUpdateReturn::Continue
    }
}
