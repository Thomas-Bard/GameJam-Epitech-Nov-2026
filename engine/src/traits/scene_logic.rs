use crate::types::scene::Scene;
use crate::types::scene_update::SceneUpdateReturn::{self, Continue};

pub trait SceneLogic {
    fn update_tick(self: &mut Self, scene: &mut Scene) -> SceneUpdateReturn {
        Continue
    }
    fn update_render(self: &mut Self, scene: &mut Scene) -> SceneUpdateReturn {
        Continue
    }
}
