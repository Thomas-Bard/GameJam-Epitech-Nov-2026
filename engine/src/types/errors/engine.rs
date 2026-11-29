use std::fmt::Display;

use crate::types::errors::engine::EngineErrors::{
    InexistantScene, InexistantTexture, InexistantWidget,
};

#[derive(Debug)]
pub enum EngineErrors {
    InexistantScene,
    InexistantTexture,
    InexistantWidget,
}

impl Display for EngineErrors {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            InexistantScene => write!(f, "Scene is inexistant in engine registry"),
            InexistantTexture => write!(f, "Texture is inexistant in engine registry"),
            InexistantWidget => write!(f, "Widget is inexistant in scene registry"),
        }
    }
}
