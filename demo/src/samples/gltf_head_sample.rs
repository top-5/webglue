// GLTF Head Sample - Loads and renders head.glb with custom transformations
// Demonstrates custom model transforms: vertical orientation, distance, rotation

use crate::geometry::BaseFigure;
use webglue::gltf_model::BaseGltfModel;

pub struct GltfHeadSample {
    model: BaseGltfModel,
    start_time: f64,
}

impl GltfHeadSample {
    pub fn new() -> Self {
        web_sys::console::log_1(&"🗿 Creating GLTF Head sample...".into());
        
        Self {
            model: BaseGltfModel::new(),
            start_time: 0.0,
        }
    }
}

impl BaseFigure for GltfHeadSample {
    fn name(&self) -> &str {
        "GLTF Model (Head)"
    }

    fn init(&mut self) {
        web_sys::console::log_1(&"🔧 Initializing GLTF Head sample".into());
        
        // Record start time for animation
        self.start_time = js_sys::Date::now();
        
        // Start async loading
        let model_ptr = &mut self.model as *mut BaseGltfModel;
        wasm_bindgen_futures::spawn_local(async move {
            unsafe {
                if let Err(e) = (*model_ptr).load_from_url("/data/head.glb").await {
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
            
            // Rotate head to vertical (+90 degrees around X axis)
            let rotate_vertical = webglue::math::rotate_x(webglue::math::deg_to_rad(90.0));
            
            // Faster spin: 90 degrees per second = 4 second rotation
            let spin_speed = 90.0; // degrees per second
            let spin_angle = webglue::math::deg_to_rad(elapsed * spin_speed);
            let rotate_spin = webglue::math::rotate_y(spin_angle);
            
            // Combine rotations: first make vertical, then spin
            let model = webglue::math::mat4_multiply(&rotate_spin, &rotate_vertical);
            
            // Camera further away (6 units instead of 3)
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
        web_sys::console::log_1(&"🧹 Cleaning up GLTF Head sample".into());
        unsafe {
            self.model.cleanup();
        }
    }
}

