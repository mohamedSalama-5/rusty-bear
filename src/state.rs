use crate::sprites::{BearState, SpriteBank};

pub struct BearApp {
    pub state: BearState,
    pub frame_index: usize,
    pub width: i32,
    pub height: i32,
    pub sprites: SpriteBank,
    pub x: i32,
    pub y: i32,
    /// Horizontal movement direction: 1 = right, -1 = left
    pub direction: i32,
    /// Counts timer ticks spent in the current state
    ticks_in_state: u32,
}

impl BearApp {
    pub fn new(width: i32, height: i32, sprites: SpriteBank, x: i32, y: i32) -> Self {
        Self {
            state: BearState::Idle,
            frame_index: 0,
            width,
            height,
            sprites,
            x,
            y,
            direction: -1,
            ticks_in_state: 0,
        }
    }

    pub fn set_state(&mut self, new_state: BearState) {
        if self.state != new_state {
            self.state = new_state;
            self.frame_index = 0;
            self.ticks_in_state = 0;
        }
    }

    /// Returns the animation frame delay (in ms) for the current state.
    pub fn frame_delay_ms(&self) -> u32 {
        match self.state {
            BearState::Idle => 450,
            BearState::Walking => 180,
            BearState::PickedUp => 180,
            BearState::Typing => 220,
            BearState::Sleeping => 600,
        }
    }

    /// Advances the frame, updates position when walking, and handles auto-transitions.
    /// Returns `Some((x, y))` if the window should move, or `None` to keep its current position.
    pub fn tick(&mut self, min_x: i32, max_x: i32) -> (&[u8], Option<(i32, i32)>) {
        self.ticks_in_state += 1;

        // Auto-transition between Idle, Walking, and Sleeping
        match self.state {
            BearState::Idle if self.ticks_in_state >= 12 => {
                self.set_state(BearState::Walking);
            }
            BearState::Walking if self.ticks_in_state >= 35 => {
                self.set_state(BearState::Idle);
            }
            _ => {}
        }

        let mut new_pos = None;
        if self.state == BearState::Walking {
            let step = 6;
            self.x += self.direction * step;

            // Bounce at screen edges
            if self.x <= min_x {
                self.x = min_x;
                self.direction = 1;
            } else if self.x >= max_x {
                self.x = max_x;
                self.direction = -1;
            }
            new_pos = Some((self.x, self.y));
        }

        let frames = if self.state == BearState::Walking && self.direction == -1 {
            &self.sprites.walk_left
        } else {
            self.sprites.frames_for(self.state)
        };
        self.frame_index = (self.frame_index + 1) % frames.len();
        (&frames[self.frame_index], new_pos)


    }
}