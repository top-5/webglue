// GLTF FlightHelmet Sample - Loads and renders FlightHelmet.glb with same rotation as Head
// Demonstrates complex GLTF model with vertical orientation and rotation

use crate::geometry::BaseFigure;
use webglue::gltf_model::BaseGltfModel;

pub struct GltfFlightHelmetSample {
    model: BaseGltfModel,
    start_time: f64,
}

impl GltfFlightHelmetSample {
    pub fn new() -> Self {
        web_sys::console::log_1(&"🪖 Creating GLTF FlightHelmet sample...".into());
        
        Self {
            model: BaseGltfModel::new(),
            start_time: 0.0,
        }
    }
}

impl BaseFigure for GltfFlightHelmetSample {
    fn name(&self) -> &str {
        "GLTF Model (FlightHelmet)"
    }

    fn init(&mut self) {
        web_sys::console::log_1(&"🔧 Initializing GLTF FlightHelmet sample".into());
        
        // Record start time for animation
        self.start_time = js_sys::Date::now();
        
        // Start async loading
        let model_ptr = &mut self.model as *mut BaseGltfModel;
        wasm_bindgen_futures::spawn_local(async move {
            unsafe {
                if let Err(e) = (*model_ptr).load_from_url("/data/FlightHelmet.glb").await {
                    web_sys::console::error_1(&format!("❌ Failed to load GLTF: {}", e).into());
                }
            }
        });
    }

    fn update(&mut self, _delta_time: f32) {
        // Animation handled in render
    }

    fn render(&self) {
        unsafe {
            let elapsed = ((js_sys::Date::now() - self.start_time) / 1000.0) as f32;
            
            // Rotate helmet to vertical (+90 degrees around X axis) - same as Head
            let rotate_vertical = webglue::math::rotate_x(webglue::math::deg_to_rad(90.0));
            
            // Same spin as Head: 90 degrees per second = 4 second rotation
            let spin_speed = 90.0; // degrees per second
            let spin_angle = webglue::math::deg_to_rad(elapsed * spin_speed);
            let rotate_spin = webglue::math::rotate_y(spin_angle);
            
            // Combine rotations: first make vertical, then spin
            let model = webglue::math::mat4_multiply(&rotate_spin, &rotate_vertical);
            
            // Camera further away (6 units) - same as Head
            let view = webglue::math::look_at(
                [0.0, 0.0, 6.0],
                [0.0, 0.0, 0.0],
                [0.0, 1.0, 0.0],
            );
            
            let proj = webglue::math::perspective(
                webglue::math::deg_to_rad(45.0),
                1.0,
                0.1,
                100.0
            );

            self.model.render_with_matrices(&view, &proj, Some(&model));
        }
    }

    fn cleanup(&mut self) {
        web_sys::console::log_1(&"🧹 Cleaning up GLTF FlightHelmet sample".into());
        unsafe {
            self.model.cleanup();
        }
    }
}
