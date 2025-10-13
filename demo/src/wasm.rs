// WASM entry point and bindings

use wasm_bindgen::prelude::*;
use web_sys::{HtmlCanvasElement, WebGl2RenderingContext};
use std::cell::RefCell;
use std::rc::Rc;

use crate::geometry::BaseFigure;
use crate::samples::{
    TexturedCubeRenderer, CubeRenderer, SphereRenderer, TexturedSphereRenderer, ConeRenderer, TestSuite,
    Uniform4fSample, BlendFuncSample, BufferSubDataSample, MatrixCubeSample, GltfBoxSample, GltfHeadSample,
    GltfAvatarSample, GltfFlightHelmetSample,
};

// Global test suite reference
thread_local! {
    static TEST_SUITE: RefCell<Option<Rc<RefCell<TestSuite>>>> = RefCell::new(None);
}

// Entry point for WASM module
#[wasm_bindgen(start)]
pub fn main() {
    // Set panic hook for better error messages
    #[cfg(feature = "console_error_panic_hook")]
    console_error_panic_hook::set_once();

    web_sys::console::log_1(&"WebGL renderer initialized".into());
}

/// Start the WebGL renderer on the given canvas
#[wasm_bindgen]
pub fn start_renderer(canvas: HtmlCanvasElement) -> Result<(), JsValue> {
    // Get WebGL2 context
    let gl_context = canvas
        .get_context("webgl2")?
        .ok_or("Failed to get WebGL2 context")?
        .dyn_into::<WebGl2RenderingContext>()?;

    // Initialize webglue with the WebGL2 context
    unsafe {
        webglue::init_with_webgl2_context(gl_context);
    }

    // Set viewport
    let width = canvas.width() as i32;
    let height = canvas.height() as i32;
    unsafe {
        crate::gl::Viewport(0, 0, width, height);
        crate::gl::Enable(crate::gl::DEPTH_TEST);
        crate::gl::ClearColor(0.1, 0.1, 0.15, 1.0);
    }

    // Create test suite with 10 second intervals
    let mut suite = TestSuite::new(10.0);
    
    // GLTF samples - loads models from URLs (showcasing async loading capability)
    suite.add_sample(Box::new(GltfBoxSample::new()));
    suite.add_sample(Box::new(GltfHeadSample::new()));
    suite.add_sample(Box::new(GltfAvatarSample::new()));
    suite.add_sample(Box::new(GltfFlightHelmetSample::new()));
    
    // Original geometry samples
    suite.add_sample(Box::new(TexturedCubeRenderer::new()));
    suite.add_sample(Box::new(CubeRenderer::new()));
    suite.add_sample(Box::new(SphereRenderer::new()));
    suite.add_sample(Box::new(TexturedSphereRenderer::new()));  // Earth texture from URL
    suite.add_sample(Box::new(ConeRenderer::new()));
    
    // New GL feature samples
    suite.add_sample(Box::new(Uniform4fSample::new()));
    suite.add_sample(Box::new(BlendFuncSample::new()));
    suite.add_sample(Box::new(BufferSubDataSample::new()));
    suite.add_sample(Box::new(MatrixCubeSample::new()));  // 3D MVP pipeline
    
    suite.init();

    // Store in global for access from JS
    let suite_rc = Rc::new(RefCell::new(suite));
    TEST_SUITE.with(|ts| {
        *ts.borrow_mut() = Some(suite_rc.clone());
    });

    // Start animation loop
    start_animation_loop(suite_rc);

    web_sys::console::log_1(&"Test suite started - rotating through samples every 10 seconds".into());
    Ok(())
}

// Animation loop using requestAnimationFrame
fn start_animation_loop(renderer: Rc<RefCell<TestSuite>>) {
    let f = Rc::new(RefCell::new(None));
    let g = f.clone();

    let mut last_time = 0.0;

    *g.borrow_mut() = Some(Closure::wrap(Box::new(move |time: f64| {
        // Calculate delta time
        let delta = if last_time == 0.0 {
            0.016 // ~60 FPS for first frame
        } else {
            ((time - last_time) / 1000.0) as f32
        };
        last_time = time;

        // Update
        renderer.borrow_mut().update(delta);

        // Render
        unsafe {
            crate::gl::Clear(crate::gl::COLOR_BUFFER_BIT | crate::gl::DEPTH_BUFFER_BIT);
        }
        renderer.borrow().render();

        // Schedule next frame
        request_animation_frame(f.borrow().as_ref().unwrap());
    }) as Box<dyn FnMut(f64)>));

    request_animation_frame(g.borrow().as_ref().unwrap());
}

fn request_animation_frame(f: &Closure<dyn FnMut(f64)>) {
    web_sys::window()
        .unwrap()
        .request_animation_frame(f.as_ref().unchecked_ref())
        .unwrap();
}

/// Get renderer statistics
#[wasm_bindgen]
pub fn get_stats() -> JsValue {
    let stats = serde_json::json!({
        "version": env!("CARGO_PKG_VERSION"),
        "backend": "WebGL2",
    });

    JsValue::from_str(&stats.to_string())
}

/// Get the current sample name
#[wasm_bindgen]
pub fn get_current_sample_name() -> String {
    TEST_SUITE.with(|ts| {
        ts.borrow()
            .as_ref()
            .map(|suite| suite.borrow().current_sample_name().to_string())
            .unwrap_or_else(|| "No sample".to_string())
    })
}
