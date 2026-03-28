use wasm_bindgen::prelude::*;
use wasm_bindgen::JsCast;
use web_sys::{HtmlCanvasElement, WebGl2RenderingContext};
use std::panic;
use std::cell::RefCell;

// Use webglue as our GL implementation and GLFW shim
use webglue as gl;
use learn_opengl_rs as lo;

// Import JavaScript drainEvents function from global scope
#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(js_namespace = window, js_name = drainEvents)]
    fn drain_events_js() -> js_sys::Array;
}

/// Process all queued input events from JavaScript
/// This drains the JavaScript event queue and updates the Rust glfw state
#[wasm_bindgen]
pub fn process_events() {
    let events = drain_events_js();
    
    for i in 0..events.length() {
        let event = events.get(i);
        if let Ok(event_obj) = event.dyn_into::<js_sys::Object>() {
            let event_type = js_sys::Reflect::get(&event_obj, &"type".into())
                .ok()
                .and_then(|v| v.as_string())
                .unwrap_or_default();
            
            match event_type.as_str() {
                "keydown" => {
                    if let Ok(data) = js_sys::Reflect::get(&event_obj, &"data".into()) {
                        if let Ok(data_obj) = data.dyn_into::<js_sys::Object>() {
                            if let Ok(code) = js_sys::Reflect::get(&data_obj, &"code".into()) {
                                if let Some(code_str) = code.as_string() {
                                    gl::glfw::enqueue_event(gl::glfw::InputEvent::KeyDown(code_str));
                                }
                            }
                        }
                    }
                }
                "keyup" => {
                    if let Ok(data) = js_sys::Reflect::get(&event_obj, &"data".into()) {
                        if let Ok(data_obj) = data.dyn_into::<js_sys::Object>() {
                            if let Ok(code) = js_sys::Reflect::get(&data_obj, &"code".into()) {
                                if let Some(code_str) = code.as_string() {
                                    gl::glfw::enqueue_event(gl::glfw::InputEvent::KeyUp(code_str));
                                }
                            }
                        }
                    }
                }
                "mousemove" => {
                    if let Ok(data) = js_sys::Reflect::get(&event_obj, &"data".into()) {
                        if let Ok(data_obj) = data.dyn_into::<js_sys::Object>() {
                            let x = js_sys::Reflect::get(&data_obj, &"x".into())
                                .ok()
                                .and_then(|v| v.as_f64())
                                .unwrap_or(0.0);
                            let y = js_sys::Reflect::get(&data_obj, &"y".into())
                                .ok()
                                .and_then(|v| v.as_f64())
                                .unwrap_or(0.0);
                            gl::glfw::enqueue_event(gl::glfw::InputEvent::MouseMove(x, y));
                        }
                    }
                }
                "scroll" => {
                    if let Ok(data) = js_sys::Reflect::get(&event_obj, &"data".into()) {
                        if let Ok(data_obj) = data.dyn_into::<js_sys::Object>() {
                            let delta_y = js_sys::Reflect::get(&data_obj, &"deltaY".into())
                                .ok()
                                .and_then(|v| v.as_f64())
                                .unwrap_or(0.0);
                            gl::glfw::enqueue_event(gl::glfw::InputEvent::Scroll(delta_y));
                        }
                    }
                }
                _ => {}
            }
        }
    }
    
    // Now process the queued events into glfw state
    gl::glfw::poll_event_queue();
}

// Track the currently loaded example to avoid re-initialization
thread_local! {
    static CURRENT_EXAMPLE: RefCell<Option<String>> = RefCell::new(None);
}

/// Reset the current example (force re-initialization on next run)
#[wasm_bindgen]
pub fn reset_example() {
    CURRENT_EXAMPLE.with(|c| *c.borrow_mut() = None);
    // Call reset functions for all examples with state
    unsafe {
        lo::_1_getting_started::reset_2_1();
        lo::_1_getting_started::reset_2_2();
        lo::_1_getting_started::reset_2_3();
        lo::_1_getting_started::reset_7_1();
        lo::_1_getting_started::reset_7_2();
        lo::_1_getting_started::reset_7_4();
        lo::_2_lighting::reset_2_1();
        lo::_2_lighting::reset_2_2_1();
        lo::_2_lighting::reset_2_2_2();
        lo::_2_lighting::reset_2_3_1();
        lo::_2_lighting::reset_2_4_1();
        lo::_2_lighting::reset_2_4_2();
        lo::_2_lighting::reset_2_5_1();
        lo::_2_lighting::reset_2_5_2();
        lo::_2_lighting::reset_2_5_3();
        lo::_2_lighting::reset_2_5_4();
        lo::_2_lighting::reset_2_6();
    }
    web_sys::console::log_1(&"🔄 Example reset - will reinitialize on next run".into());
}

// Export a static list of example IDs mirroring learn-opengl-rs main.rs dispatch
#[wasm_bindgen]
pub fn list_examples() -> js_sys::Array {
    let ids = [
        // Chapter 1
        "1_1_1","1_1_2","1_2_1","1_2_2","1_2_3","1_2_4","1_2_5",
        "1_3_1","1_3_2","1_3_3","1_4_1","1_4_2","1_5_1",
        "1_6_1","1_6_2","1_6_3","1_7_1","1_7_2","1_7_3","1_7_4",
        // Chapter 2
        "2_1","2_2_1","2_2_2","2_3_1","2_4_1","2_4_2","2_5_1","2_5_2","2_5_3","2_5_4","2_6",
        // Chapter 3
        "3_1",
        // Chapter 4
        "4_1_1","4_1_2","4_2","4_3_1","4_3_2","4_5_1","4_6_1","4_6_2","4_8","4_9_1","4_9_2","4_9_3","4_10_1","4_10_2","4_10_3","4_11",
        // Chapter 5
        "5_1","5_2","5_4","5_6",
        // Chapter 6
        "6_1_1","6_1_2",
        // Chapter 7
        "7_1",
    ];
    let arr = js_sys::Array::new();
    for id in ids { arr.push(&JsValue::from_str(id)); }
    arr
}

#[wasm_bindgen]
pub fn run_example(canvas: HtmlCanvasElement, id: &str) -> Result<(), JsValue> {
    // Check if we're switching to a different example
    let switching = CURRENT_EXAMPLE.with(|current| {
        let mut curr = current.borrow_mut();
        if curr.as_ref().map(|s| s.as_str()) != Some(id) {
            *curr = Some(id.to_string());
            web_sys::console::log_1(&format!("🔄 Switching to example: {}", id).into());
            true
        } else {
            false
        }
    });
    
    // Only do full WebGL context initialization when switching examples
    if switching {
        let ctx = canvas
            .get_context("webgl2")?
            .ok_or_else(|| JsValue::from_str("webgl2 not supported"))?
            .dyn_into::<WebGl2RenderingContext>()?;
        
        unsafe { gl::init_with_webgl2_context(ctx); }
        gl::glfw::set_canvas(canvas);

        // Set up panic hook to log panics to console
        panic::set_hook(Box::new(|panic_info| {
            let msg = if let Some(s) = panic_info.payload().downcast_ref::<&str>() {
                format!("Panic: {}", s)
            } else if let Some(s) = panic_info.payload().downcast_ref::<String>() {
                format!("Panic: {}", s)
            } else {
                "Panic occurred".to_string()
            };
            web_sys::console::error_1(&msg.into());
            if let Some(location) = panic_info.location() {
                web_sys::console::error_1(&format!("  at {}:{}:{}", location.file(), location.line(), location.column()).into());
            }
        }));
    }

    // Dispatch to upstream example functions
    // Each call does full init + one iteration of the while loop
    // This is slow but works - we'll optimize next
    match id {
        // Chapter 1
        "1_1_1" => lo::_1_getting_started::main_1_1_1(),
        "1_1_2" => lo::_1_getting_started::main_1_1_2(),
        "1_2_1" => lo::_1_getting_started::main_1_2_1(),
        "1_2_2" => lo::_1_getting_started::main_1_2_2(),
        "1_2_3" => lo::_1_getting_started::main_1_2_3(),
        "1_2_4" => lo::_1_getting_started::main_1_2_4(),
        "1_2_5" => lo::_1_getting_started::main_1_2_5(),
        "1_3_1" => lo::_1_getting_started::main_1_3_1(),
        "1_3_2" => lo::_1_getting_started::main_1_3_2(),
        "1_3_3" => lo::_1_getting_started::main_1_3_3(),
        "1_4_1" => lo::_1_getting_started::main_1_4_1(),
        "1_4_2" => lo::_1_getting_started::main_1_4_2(),
        "1_5_1" => lo::_1_getting_started::main_1_5_1(),
        "1_6_1" => lo::_1_getting_started::main_1_6_1(),
        "1_6_2" => lo::_1_getting_started::main_1_6_2(),
        "1_6_3" => lo::_1_getting_started::main_1_6_3(),
        "1_7_1" => lo::_1_getting_started::main_1_7_1(),
        "1_7_2" => lo::_1_getting_started::main_1_7_2(),
        "1_7_3" => lo::_1_getting_started::main_1_7_3(),
        "1_7_4" => lo::_1_getting_started::main_1_7_4(),

        // Chapter 2 - Lighting
        "2_1" => lo::_2_lighting::main_2_1(),
        "2_2_1" => lo::_2_lighting::main_2_2_1(),
        "2_2_2" => lo::_2_lighting::main_2_2_2(),
        "2_3_1" => lo::_2_lighting::main_2_3_1(),
        "2_4_1" => lo::_2_lighting::main_2_4_1(),
        "2_4_2" => lo::_2_lighting::main_2_4_2(),
        "2_5_1" => lo::_2_lighting::main_2_5_1(),
        "2_5_2" => lo::_2_lighting::main_2_5_2(),
        "2_5_3" => lo::_2_lighting::main_2_5_3(),
        "2_5_4" => lo::_2_lighting::main_2_5_4(),
        "2_6" => lo::_2_lighting::main_2_6(),

        // Chapter 3 - Model Loading
        "3_1" => lo::_3_model_loading::main_3_1(),

        // Chapter 4 - Advanced OpenGL
        "4_1_1" => lo::_4_advanced_opengl::main_4_1_1(),
        "4_1_2" => lo::_4_advanced_opengl::main_4_1_2(),
        "4_2" => lo::_4_advanced_opengl::main_4_2(),
        "4_3_1" => lo::_4_advanced_opengl::main_4_3_1(),
        "4_3_2" => lo::_4_advanced_opengl::main_4_3_2(),
        "4_5_1" => lo::_4_advanced_opengl::main_4_5_1(),
        "4_6_1" => lo::_4_advanced_opengl::main_4_6_1(),
        "4_6_2" => lo::_4_advanced_opengl::main_4_6_2(),
        "4_8" => lo::_4_advanced_opengl::main_4_8(),
        "4_9_1" => lo::_4_advanced_opengl::main_4_9_1(),
        "4_9_2" => lo::_4_advanced_opengl::main_4_9_2(),
        "4_9_3" => lo::_4_advanced_opengl::main_4_9_3(),
        "4_10_1" => lo::_4_advanced_opengl::main_4_10_1(),
        "4_10_2" => lo::_4_advanced_opengl::main_4_10_2(),
        "4_10_3" => lo::_4_advanced_opengl::main_4_10_3(),
        "4_11" => lo::_4_advanced_opengl::main_4_11(),

        // Chapter 5 - Advanced Lighting
        "5_1" => lo::_5_advanced_lighting::main_5_1(),
        "5_2" => lo::_5_advanced_lighting::main_5_2(),
        "5_4" => lo::_5_advanced_lighting::main_5_4(),
        "5_6" => lo::_5_advanced_lighting::main_5_6(),

        // Chapter 6 - PBR
        "6_1_1" => lo::_6_pbr::main_6_1_1(),
        "6_1_2" => lo::_6_pbr::main_6_1_2(),

        // Chapter 7 - In Practice
        "7_1" => lo::_7_in_practice::main_7_1(),
        
        _ => {
            // Fallback: clear to show something happened
            unsafe {
                gl::ClearColor(0.1, 0.1, 0.1, 1.0);
                gl::Clear(gl::COLOR_BUFFER_BIT);
            }
        }
    }
    Ok(())
}

/// Enable continuous rendering mode for examples that need animation.
/// When enabled, examples will render continuously at 60fps instead of just once.
/// 
/// Note: Currently, most examples have `while !window.should_close()` loops that
/// run only one iteration in WASM mode. For true continuous rendering, examples
/// would need to be refactored to use a callback-based approach.
#[wasm_bindgen]
pub fn set_continuous_rendering(enabled: bool) {
    gl::glfw::set_continuous_mode(enabled);
}

/// Get the current frame count (useful for animations)
#[wasm_bindgen]
pub fn get_frame_count() -> u32 {
    gl::glfw::get_frame_count() as u32
}

/// Get delta time since last frame in seconds
#[wasm_bindgen]
pub fn get_delta_time() -> f64 {
    gl::glfw::get_delta_time()
}
