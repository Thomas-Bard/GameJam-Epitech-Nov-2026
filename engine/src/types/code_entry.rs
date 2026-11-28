use std::{alloc::System, time::UNIX_EPOCH};

use macroquad::prelude::*;

use crate::types::engine::Engine;

pub struct CodeBlock {
    lines: Vec<String>,
    line_idx: usize,
    pub(crate) x: usize,
    pub(crate) y: usize,

    cursor_line_idx: usize,
    cursor_line_char: usize,
}

impl CodeBlock {
    pub fn new() -> CodeBlock {
        CodeBlock {
            lines: Vec::new(),
            line_idx: 0,
            x: 0,
            y: 0,
            cursor_line_idx: 0,
            cursor_line_char: 0,
        }
    }
    pub(crate) fn build_one_string(&self) -> String {
        let mut fnlstring = String::new();

        for line in &self.lines {
            fnlstring.insert_str(fnlstring.len(), line.as_str());
            fnlstring.push('\n');
        }

        fnlstring
    }

    pub(crate) fn update(&mut self) {
        while let Some(c) = get_char_pressed() {
            if !c.is_control() {
                while self.lines.len() < self.line_idx + 1 {
                    self.lines.push(String::new());
                }
                self.lines.get_mut(self.line_idx).unwrap().push(c);
                self.cursor_line_char += 1;
            }
            if is_key_pressed(KeyCode::Backspace) {
                self.lines.get_mut(self.line_idx).unwrap().pop();
                self.cursor_line_char -= 1;
            }
            let ctrl = is_key_down(KeyCode::LeftControl) || is_key_down(KeyCode::RightControl);

            if ctrl && is_key_pressed(KeyCode::Backspace) {
                if let Some(line) = self.lines.get_mut(self.line_idx) {
                    while line.ends_with(' ') {
                        line.pop();
                    }
                    while let Some(c) = line.pop() {
                        if c == ' ' {
                            line.push(' ');
                            break;
                        }
                    }
                    self.cursor_line_char = line.len();
                }
            }
            if is_key_pressed(KeyCode::Enter) {
                self.lines.push(String::new());
                self.line_idx += 1;
                self.cursor_line_idx += 1;
                self.cursor_line_char = 0;
            }
        }
    }

    pub(crate) fn render(&self) {
        for idx in 0..(self.lines.len() + 1) {
            println!("{:#?}", self.lines);
            draw_text(
                &self.lines.get(idx).unwrap_or(&String::new()),
                self.x as f32,
                (self.y + (idx * 30)) as f32,
                30.0,
                WHITE,
            );
            if std::time::SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .expect("")
                .as_secs() as usize
                % 2
                == 0
            {
                let x = self.x + (self.cursor_line_char * 13);
                let y = self.y + (self.cursor_line_idx * 30);
                draw_rectangle(x as f32, y as f32 - 20.0, 10.0, 20.0, WHITE);
            }
        }
    }
}

impl Engine {
    pub(crate) fn render_code_block(&self, code: &CodeBlock) {
        code.render();
    }
}

impl Default for CodeBlock {
    fn default() -> Self {
        CodeBlock::new()
    }
}
