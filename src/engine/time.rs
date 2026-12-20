use std::time::Instant;

pub struct Delta {
    last_frame: Instant,
}

impl Delta {
    pub fn new() -> Self {
        Self {
            last_frame: Instant::now(),
        }
    }
    pub fn update(&mut self) -> f32 {
        let now = Instant::now();

        let delta_time = now.duration_since(self.last_frame).as_secs_f32();

        self.last_frame = now;

        delta_time
    }
}
