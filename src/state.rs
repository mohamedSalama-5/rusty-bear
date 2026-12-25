use crate::sprites::{BearState, SpriteBank};
use std::time::{Duration, Instant};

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
    /// Vertical velocity for gravity (pixels per tick)
    pub vy: f32,
    /// True while the bear is falling back down to the ground
    pub falling: bool,
    /// Counts timer ticks spent in the current state
    ticks_in_state: u32,
    /// Remaining timer ticks before leaving the Typing state
    pub typing_cooldown: u32,
    /// Timestamp of the last user interaction (typing or dragging)
    last_activity: Instant,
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
            vy: 0.0,
            falling: false,
            ticks_in_state: 0,
            typing_cooldown: 0,
            last_activity: Instant::now(),

        }
    }

    pub fn set_state(&mut self, new_state: BearState) {
        if self.state != new_state {
            self.state = new_state;
            self.frame_index = 0;
            self.ticks_in_state = 0;
        }
    }

    /// Starts falling when released after dragging.
    pub fn release_drag(&mut self, ground_y: i32) {
        self.last_activity = Instant::now();
        if self.y < ground_y {
            self.falling = true;
            self.vy = 0.0;
            self.set_state(BearState::PickedUp);
        } else {
            self.y = ground_y;
            self.falling = false;
            self.vy = 0.0;
            self.set_state(BearState::Idle);
        }
    }

    /// Returns the animation frame delay (in ms) for the current state.
    pub fn frame_delay_ms(&self) -> u32 {
        if self.falling {
            // Fast timer tick for smooth gravity animation
            return 16;
        }
        match self.state {
            BearState::Idle => 450,
            BearState::Walking => 180,
            BearState::PickedUp => 180,
            BearState::Typing =>180,
            BearState::Sleeping => 600,
        }
    }
    /// Switches to Typing state and refreshes the cooldown timer.
    pub fn on_typing_activity(&mut self) {
        self.last_activity = Instant::now();
        if self.falling {
            return;
        }
        self.typing_cooldown = 12;
        if self.state != BearState::Typing {
            self.set_state(BearState::Typing);
        }
    }

    /// Advances the frame, applies gravity if falling, updates position when walking,
    /// and handles auto-transitions.
    pub fn tick(&mut self, min_x: i32, max_x: i32, ground_y: i32) -> (&[u8], Option<(i32, i32)>) {
        // Apply smooth gravity while airborne
        if self.falling {
            let gravity = 0.35_f32;
            let max_fall_speed = 10.0_f32;

            self.vy = (self.vy + gravity).min(max_fall_speed);
            self.y += self.vy as i32;

            // Animate PickedUp frames every ~180ms (about 11 ticks at 16ms)
            self.ticks_in_state += 1;
            let frame_count = self.sprites.frames_for(BearState::PickedUp).len();
            if self.ticks_in_state % 11 == 0 {
                self.frame_index = (self.frame_index + 1) % frame_count;
            }

            if self.y >= ground_y {
                self.y = ground_y;
                self.vy = 0.0;
                self.falling = false;
                self.set_state(BearState::Idle);
                let idle_frames = self.sprites.frames_for(BearState::Idle);
                return (&idle_frames[0], Some((self.x, self.y)));
            }

            let frames = self.sprites.frames_for(BearState::PickedUp);
            return (&frames[self.frame_index % frames.len()], Some((self.x, self.y)));
        }


        self.ticks_in_state += 1;

        // Handle typing cooldown
        if self.state == BearState::Typing && self.typing_cooldown > 0 {
            self.typing_cooldown -= 1;
            if self.typing_cooldown == 0 {
                self.set_state(BearState::Idle);
            }
        }
        // Auto-sleep after 5 minutes of no user activity
        const AUTO_SLEEP_AFTER: Duration = Duration::from_secs(5 * 60);
        if self.state != BearState::Sleeping
            && self.state != BearState::PickedUp
            && self.last_activity.elapsed() >= AUTO_SLEEP_AFTER
        {
            self.set_state(BearState::Sleeping);
        }
        // Auto-transition between Idle and Walking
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