use crate::types::scene::Scene;
use crate::types::scene_update::SceneUpdateReturn;

pub trait SceneLogic {
    fn update(self: &mut Self, scene: &mut Scene) -> SceneUpdateReturn;
}
