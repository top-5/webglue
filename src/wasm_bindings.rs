use wasm_bindgen::prelude::*;
use wasm_bindgen::JsCast;
use web_sys::{window, WebGl2RenderingContext, EventTarget, Element};

use crate as gl; // re-exported root
#[cfg(target_arch = "wasm32")]
use crate::glfw;

#[wasm_bindgen]
pub fn init_from_canvas_id(canvas_id: &str) -> Result<(), JsValue> {
    let doc = window().ok_or("no window")?.document().ok_or("no document")?;
    let el = doc
        .get_element_by_id(canvas_id)
        .ok_or_else(|| JsValue::from_str("canvas not found"))?;
    let canvas: web_sys::HtmlCanvasElement = el.dyn_into()?;
    let ctx = canvas
        .get_context("webgl2")?
        .ok_or_else(|| JsValue::from_str("webgl2 not supported"))?
        .dyn_into::<WebGl2RenderingContext>()?;
    unsafe { gl::init_with_webgl2_context(ctx); }
    Ok(())
}

#[wasm_bindgen]
pub fn glwf_set_key_down(name: &str) { glfw::set_key_down_by_name(name); }
#[wasm_bindgen]
pub fn glwf_set_key_up(name: &str) { glfw::set_key_up_by_name(name); }
#[wasm_bindgen]
pub fn glwf_set_cursor_pos(x: f64, y: f64) { glfw::set_cursor_pos(x, y); }
#[wasm_bindgen]
pub fn glwf_add_scroll(delta_y: f64) { glfw::add_scroll(delta_y); }
#[wasm_bindgen]
pub fn glwf_set_framebuffer_size(width: i32, height: i32) { glfw::set_framebuffer_size(width, height); }

// Event queue functions
#[wasm_bindgen]
pub fn glwf_enqueue_key_down(code: &str) {
    glfw::enqueue_event(glfw::InputEvent::KeyDown(code.to_string()));
}
#[wasm_bindgen]
pub fn glwf_enqueue_key_up(code: &str) {
    glfw::enqueue_event(glfw::InputEvent::KeyUp(code.to_string()));
}
#[wasm_bindgen]
pub fn glwf_enqueue_mouse_move(x: f64, y: f64) {
    glfw::enqueue_event(glfw::InputEvent::MouseMove(x, y));
}
#[wasm_bindgen]
pub fn glwf_enqueue_mouse_down(button: i32) {
    glfw::enqueue_event(glfw::InputEvent::MouseDown(button));
}
#[wasm_bindgen]
pub fn glwf_enqueue_mouse_up(button: i32) {
    glfw::enqueue_event(glfw::InputEvent::MouseUp(button));
}
#[wasm_bindgen]
pub fn glwf_enqueue_scroll(delta_y: f64) {
    glfw::enqueue_event(glfw::InputEvent::Scroll(delta_y));
}
#[wasm_bindgen]
pub fn glwf_poll_events() {
    glfw::poll_event_queue();
}
#[wasm_bindgen]
pub fn glwf_get_queue_length() -> usize {
    glfw::get_event_queue_length()
}

#[wasm_bindgen]
pub fn glwf_attach_default_event_listeners(canvas_id: &str) -> Result<(), JsValue> {
    let win = window().ok_or("no window")?;
    let doc = win.document().ok_or("no document")?;
    let el = doc
        .get_element_by_id(canvas_id)
        .ok_or_else(|| JsValue::from_str("canvas not found"))?;
    let canvas: web_sys::HtmlCanvasElement = el.dyn_into()?;

    // Keydown
    {
        let cb = Closure::wrap(Box::new(move |e: web_sys::KeyboardEvent| {
            let code = e.code();
            glfw::set_key_down_by_name(&code);
        }) as Box<dyn FnMut(_)>);
        let target: EventTarget = doc.clone().dyn_into()?;
        target.add_event_listener_with_callback("keydown", cb.as_ref().unchecked_ref())?;
        cb.forget();
    }
    // Keyup
    {
        let cb = Closure::wrap(Box::new(move |e: web_sys::KeyboardEvent| {
            let code = e.code();
            glfw::set_key_up_by_name(&code);
        }) as Box<dyn FnMut(_)>);
        let target: EventTarget = doc.clone().dyn_into()?;
        target.add_event_listener_with_callback("keyup", cb.as_ref().unchecked_ref())?;
        cb.forget();
    }
    // Mouse move
    {
        let c2 = canvas.clone();
        let cb = Closure::wrap(Box::new(move |e: web_sys::MouseEvent| {
            // Client coords relative to canvas
            let rect = Element::from(c2.clone()).get_bounding_client_rect();
            let x = e.client_x() as f64 - rect.left();
            let y = e.client_y() as f64 - rect.top();
            glfw::set_cursor_pos(x, y);
        }) as Box<dyn FnMut(_)>);
        let target: EventTarget = canvas.clone().dyn_into()?;
        target.add_event_listener_with_callback("mousemove", cb.as_ref().unchecked_ref())?;
        cb.forget();
    }
    // Wheel (scroll)
    {
        let cb = Closure::wrap(Box::new(move |e: web_sys::WheelEvent| {
            glfw::add_scroll(e.delta_y());
        }) as Box<dyn FnMut(_)>);
        let target: EventTarget = canvas.clone().dyn_into()?;
        target.add_event_listener_with_callback("wheel", cb.as_ref().unchecked_ref())?;
        cb.forget();
    }
    // Resize -> update framebuffer size to canvas size (CSS px)
    {
        let c2 = canvas.clone();
        let cb = Closure::wrap(Box::new(move || {
            let w = c2.client_width();
            let h = c2.client_height();
            if w > 0 && h > 0 { glfw::set_framebuffer_size(w as i32, h as i32); }
        }) as Box<dyn FnMut()>);
        let target: EventTarget = win.clone().dyn_into()?;
        target.add_event_listener_with_callback("resize", cb.as_ref().unchecked_ref())?;
        cb.forget();
    }

    // Initialize framebuffer size once
    let w = canvas.client_width().max(canvas.width() as i32);
    let h = canvas.client_height().max(canvas.height() as i32);
    glfw::set_framebuffer_size(w as i32, h as i32);

    Ok(())
}
