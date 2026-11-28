use macroquad::math::Vec2;

//TODO: stp refacto ce fichier sah 

pub struct Game_ctx {
    robot: Vec2,
    robot_usage: u8, // 100 max
    robot_rotations: u8,
}

impl Default for Game_ctx {
    fn default() -> Self {
        Self { robot: Vec2 {x: 0 as f32, y: 0 as f32}, robot_usage: 0, robot_rotations: 0 }
        
    }
}

pub struct Language_Interpret {
    list_actions: Vec<Actions>,
    pc: usize,
    ctx: Game_ctx,
}

impl Language_Interpret {
    pub fn new() -> Language_Interpret {
        Self {
            list_actions: Vec::new(),
            pc: 0,
            ctx: Game_ctx::default(),
        }
    }

    pub fn load_instr_set(&mut self, code: &str) -> bool {
        let mut action: Actions;
        for line in code.split('\n') {
            action = Actions::parse(&line.to_string());
            if action == Actions::WrongAction { return false};
            self.list_actions.push(action);
        }
        true
    }
    
    pub fn exec(&mut self) {
    }
}

impl Default for Language_Interpret {
    fn default() -> Self { Self::new() }
}


#[derive(Debug, PartialEq)]
enum Actions {
    Forward,
    Backward,
    Rotate { direction: String },
    Clean,
    Reset,
    WrongAction,
    For { rep: usize },
    EndFor,
}

impl Actions {
    pub fn parse(mut str_action: &String) -> Actions {
        let action = &str_action.to_lowercase();
        if action.len() < 4 {
            return Actions::WrongAction;
        }
        let first_part = action.split(" ").nth(0).unwrap();
        // TODO: better parsing cuz crash if ng
        match first_part {
            "forward" => {
                Actions::Forward
            },

            "backward" => {
                Actions::Backward
            },

            "rotate" => {
                let x = action.split(" ").nth(1).unwrap().to_string(); // TODO: UNWRAP
                                                                                   // UNWRAP???
                Actions::Rotate { direction: x }
            },
            "clean" => {
                Actions::Clean
            },
            "reset" => {
                Actions::Clean
            },
            "for" => {
                let x: usize = action.split(" ").nth(1).unwrap().parse().unwrap(); // TODO: UNWRAP
                Actions::For { rep: x }
            },
            _ => {
                Actions::WrongAction
            },
        }
    }
}
