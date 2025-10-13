// GLTF Box Sample - Loads and renders Box.glb using webglue::gltf_model
// Demonstrates using the BaseGltfModel class

use crate::geometry::BaseFigure;
use webglue::gltf_model::BaseGltfModel;

pub struct GltfBoxSample {
    model: BaseGltfModel,
    start_time: f64,
}

impl GltfBoxSample {
    pub fn new() -> Self {
        web_sys::console::log_1(&"🎁 Creating GLTF Box sample...".into());
        
        Self {
            model: BaseGltfModel::new(),
            start_time: 0.0,
        }
    }
}

impl BaseFigure for GltfBoxSample {
    fn name(&self) -> &str {
        "GLTF Model (Box)"
    }

    fn init(&mut self) {
        web_sys::console::log_1(&"🔧 Initializing GLTF Box sample".into());
        
        // Record start time for animation
        self.start_time = js_sys::Date::now();
        
        // Start async loading
        let model_ptr = &mut self.model as *mut BaseGltfModel;
        wasm_bindgen_futures::spawn_local(async move {
            unsafe {
                if let Err(e) = (*model_ptr).load_from_url("/data/Box.glb").await {
                    web_sys::console::error_1(&format!("❌ Failed to load GLTF: {}", e).into());
                }
            }
        });
    }

    fn update(&mut self, _delta_time: f32) {
        // No animation needed - rotation handled in render
    }

    fn render(&self) {
        unsafe {
            // Chaotic triple-axis rotation with prime number speeds for non-repeating pattern
            let elapsed = ((js_sys::Date::now() - self.start_time) / 1000.0) as f32;
            
            // Use prime numbers for speeds to create chaotic, non-repeating rotation
            let speed_x = 137.0; // degrees per second
            let speed_y = 163.0; // degrees per second  
            let speed_z = 197.0; // degrees per second
            
            let angle_x = webglue::math::deg_to_rad(elapsed * speed_x);
            let angle_y = webglue::math::deg_to_rad(elapsed * speed_y);
            let angle_z = webglue::math::deg_to_rad(elapsed * speed_z);
            
            let rotate_x = webglue::math::rotate_x(angle_x);
            let rotate_y = webglue::math::rotate_y(angle_y);
            let rotate_z = webglue::math::rotate_z(angle_z);
            
            // Combine all three rotations
            let temp = webglue::math::mat4_multiply(&rotate_y, &rotate_x);
            let model = webglue::math::mat4_multiply(&rotate_z, &temp);
            
            let view = webglue::math::look_at(
                [0.0, 0.0, 3.0],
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
        web_sys::console::log_1(&"🧹 Cleaning up GLTF Box sample".into());
        unsafe {
            self.model.cleanup();
        }
    }
}
