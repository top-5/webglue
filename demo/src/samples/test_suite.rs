// Test suite manager - rotates through different geometry samples
// Each sample renders for 10 seconds before switching to the next

use crate::geometry::BaseFigure;
use std::rc::Rc;
use std::cell::RefCell;

pub struct TestSuite {
    samples: Vec<Box<dyn BaseFigure>>,
    current_index: usize,
    time_in_current: f32,
    sample_duration: f32,
    initialized: bool,
}

impl TestSuite {
    pub fn new(sample_duration: f32) -> Self {
        Self {
            samples: Vec::new(),
            current_index: 0,
            time_in_current: 0.0,
            sample_duration,
            initialized: false,
        }
    }

    pub fn add_sample(&mut self, sample: Box<dyn BaseFigure>) {
        self.samples.push(sample);
    }

    pub fn current_sample_name(&self) -> &'static str {
        match self.current_index {
            0 => "Textured Cube",
            1 => "Colored Cube",
            2 => "Sphere",
            3 => "Cone",
            4 => "Cylinder",
            5 => "Pyramid",
            6 => "Torus",
            _ => "Unknown",
        }
    }

    pub fn progress(&self) -> f32 {
        self.time_in_current / self.sample_duration
    }
}

impl BaseFigure for TestSuite {
    fn init(&mut self) {
        if self.initialized {
            return;
        }

        // Initialize all samples
        for sample in &mut self.samples {
            sample.init();
        }

        self.initialized = true;

        #[cfg(target_arch = "wasm32")]
        web_sys::console::log_1(&format!("Test suite initialized with {} samples", self.samples.len()).into());
    }

    fn render(&self) {
        if !self.initialized || self.samples.is_empty() {
            return;
        }

        // Render current sample
        self.samples[self.current_index].render();
    }

    fn update(&mut self, delta_time: f32) {
        if !self.initialized || self.samples.is_empty() {
            return;
        }

        // Update time
        self.time_in_current += delta_time;

        // Check if time to switch
        if self.time_in_current >= self.sample_duration {
            self.time_in_current = 0.0;
            self.current_index = (self.current_index + 1) % self.samples.len();

            #[cfg(target_arch = "wasm32")]
            web_sys::console::log_1(&format!("Switching to sample {}: {}", self.current_index, self.current_sample_name()).into());
        }

        // Update current sample
        self.samples[self.current_index].update(delta_time);
    }

    fn cleanup(&mut self) {
        for sample in &mut self.samples {
            sample.cleanup();
        }
        self.initialized = false;
    }
}
