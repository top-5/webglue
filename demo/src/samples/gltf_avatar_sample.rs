// GLTF Avatar Sample - Loads and renders Avatar.glb with smooth rotation
// Demonstrates: Smooth continuous rotation (360° in 10 seconds)

use crate::geometry::BaseFigure;
use webglue::gltf_model::BaseGltfModel;

pub struct GltfAvatarSample {
    model: BaseGltfModel,
    start_time: f64,
}

impl GltfAvatarSample {
    pub fn new() -> Self {
        web_sys::console::log_1(&"👤 Creating GLTF Avatar sample...".into());
        
        Self {
            model: BaseGltfModel::new(),
            start_time: 0.0,
        }
    }
}

impl BaseFigure for GltfAvatarSample {
    fn name(&self) -> &str {
        "GLTF Model (Avatar)"
    }

    fn init(&mut self) {
        web_sys::console::log_1(&"🔧 Initializing GLTF Avatar sample".into());
        
        // Record start time for animation
        self.start_time = js_sys::Date::now();
        
        // Start async loading
        let model_ptr = &mut self.model as *mut BaseGltfModel;
        wasm_bindgen_futures::spawn_local(async move {
            unsafe {
                if let Err(e) = (*model_ptr).load_from_url("/data/Avatar.glb").await {
                    web_sys::console::error_1(&format!("❌ Failed to load Avatar: {}", e).into());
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
            
            // Smooth rotation: 360 degrees in 10 seconds = 36 degrees per second
            let rotation_speed = 360.0 / 10.0; // 36 degrees per second
            let rotation_angle = webglue::math::deg_to_rad(elapsed * rotation_speed);
            let model = webglue::math::rotate_y(rotation_angle);
            
            // Camera positioned for good viewing
            let view = webglue::math::look_at(
                [0.0, 1.0, 4.0],  // Slightly above and back
                [0.0, 0.5, 0.0],  // Look at center/slightly up
                [0.0, 1.0, 0.0],  // Up vector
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
        web_sys::console::log_1(&"🧹 Cleaning up GLTF Avatar sample".into());
    }
}
