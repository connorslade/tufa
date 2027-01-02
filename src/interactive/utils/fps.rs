use std::{collections::VecDeque, time::Instant};

pub struct FpsTracker {
    last_frame: Instant,
    history: VecDeque<f32>,
    samples: usize,
}

impl FpsTracker {
    pub fn new() -> Self {
        Self {
            last_frame: Instant::now(),
            history: VecDeque::new(),
            samples: 600,
        }
    }

    pub fn with_samples(self, samples: usize) -> Self {
        Self { samples, ..self }
    }

    pub fn update(&mut self) {
        let now = Instant::now();
        let elapsed = now - self.last_frame;
        self.last_frame = now;

        self.history.push_back(elapsed.as_secs_f32());
        while self.history.len() > self.samples {
            self.history.pop_front();
        }
    }

    pub fn avg_frame_time(&self) -> f32 {
        self.history.iter().sum::<f32>() / self.history.len() as f32
    }
}

impl Default for FpsTracker {
    fn default() -> Self {
        Self::new()
    }
}
