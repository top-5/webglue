// GLTF Box Sample - Loads and renders Box.glb using webglue::gltf_model
// Demonstrates using the BaseGltfModel class

use crate::geometry::BaseFigure;
use webglue::gltf_model::BaseGltfModel;

pub struct GltfBoxSample {
    model: BaseGltfModel,
}

impl GltfBoxSample {
    pub fn new() -> Self {
        web_sys::console::log_1(&"🎁 Creating GLTF Box sample...".into());
        
        Self {
            model: BaseGltfModel::new(),
        }
    }
}

impl BaseFigure for GltfBoxSample {
    fn name(&self) -> &str {
        "GLTF Model (Box)"
    }

    fn init(&mut self) {
        web_sys::console::log_1(&"🔧 Initializing GLTF Box sample".into());
        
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
            // Render with custom rotation - faster spin (90 degrees/sec = 4 seconds per rotation)
            let time = (js_sys::Date::now() / 1000.0) as f32;
            let spin_speed = 90.0; // degrees per second (4 second rotation)
            let angle_y = webglue::math::deg_to_rad(time * spin_speed);
            let angle_x = webglue::math::deg_to_rad(time * spin_speed * 0.7); // slightly slower X
            
            let rotate_y = webglue::math::rotate_y(angle_y);
            let rotate_x = webglue::math::rotate_x(angle_x);
            let model = webglue::math::mat4_multiply(&rotate_y, &rotate_x);
            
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
