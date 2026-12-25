use crate::sprites::{BearState, SpriteBank};

pub struct BearApp {
    pub state: BearState,
    pub frame_index: usize,
    pub width: i32,
    pub height: i32,
    pub sprites: SpriteBank,
}

impl BearApp {
    pub fn new(width: i32, height: i32, sprites: SpriteBank) -> Self {
        Self {
            state: BearState::Idle,
            frame_index: 0,
            width,
            height,
            sprites,
        }
    }

    pub fn set_state(&mut self, new_state: BearState) {
        if self.state != new_state {
            self.state = new_state;
            self.frame_index = 0;
        }
    }

    pub fn next_frame(&mut self) -> &[u8] {
        let frames = self.sprites.frames_for(self.state);
        self.frame_index = (self.frame_index + 1) % frames.len();
        &frames[self.frame_index]
    }
}