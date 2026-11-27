use std::boxed::Box;
use std::collections::VecDeque;

use crate::types::scene;

pub struct Engine {
    scenes: VecDeque<Box<scene::Scene>>,
}
