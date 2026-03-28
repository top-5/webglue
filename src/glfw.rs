// Minimal GLFW-like API for WASM/browser to ease porting desktop examples.
// This is NOT full GLFW; it only covers what typical LearnOpenGL samples use:
// - init()
// - window_hint(..) (ignored)
// - create_window(width,height,title,WindowMode)
// - Window::{make_current,set_*_polling,should_close,set_should_close,swap_buffers}
// - poll_events(), get_time()
// - key polling via callbacks (user wires DOM events)

use wasm_bindgen::prelude::*;

// Debug logging macro - only enabled with "debug-logging" feature
#[cfg(all(target_arch = "wasm32", feature = "debug-logging"))]
macro_rules! gl_log {
    ($($arg:tt)*) => {
        gl_log!($($arg)*);
    };
}

#[cfg(not(all(target_arch = "wasm32", feature = "debug-logging")))]
macro_rules! gl_log {
    ($($arg:tt)*) => {};
}
use wasm_bindgen::JsCast;
use web_sys::{window, Document, HtmlCanvasElement, Performance, WebGl2RenderingContext};
use crate as gl;
use std::cell::RefCell;
use std::collections::{HashSet, VecDeque};
use std::sync::mpsc::{channel, Receiver};
use std::ffi::c_void;
use std::rc::Rc;

#[derive(Clone, Copy)]
pub enum WindowMode { Windowed }

#[derive(Clone, Copy)]
pub enum OpenGlProfileHint { Core }
#[derive(Clone, Copy)]
pub enum WindowHint {
    ContextVersion(u32,u32),
    OpenGlProfile(OpenGlProfileHint),
    OpenGlDebugContext(bool),
    OpenGlForwardCompat(bool),
    Samples(Option<u32>),
}

pub static FAIL_ON_ERRORS: u8 = 0;

pub struct Glfw {
    perf: Performance,
}

impl Glfw {
    pub fn init<T>(_on_error: T) -> Result<Self, JsValue> {
        let perf = window().ok_or("no window")?.performance().ok_or("no perf")?;
        Ok(Self { perf })
    }
    pub fn window_hint(&mut self, _hint: WindowHint) {}
    pub fn create_window(&mut self, width: u32, height: u32, _title: &str, _mode: WindowMode) -> Result<(Window, Receiver<(f64, WindowEvent)>), JsValue> {
        let doc: Document = window().ok_or("no window")?.document().ok_or("no document")?;
        // Use override canvas if provided; else expect a canvas with id "webglCanvas"; or create one
        let override_canvas = CANVAS_OVERRIDE.with(|ov| ov.borrow().clone());
        let canvas: HtmlCanvasElement = if let Some(c) = override_canvas {
            c
        } else if let Some(el) = doc.get_element_by_id("webglCanvas") {
            el.dyn_into::<HtmlCanvasElement>()?
        } else {
            let c: HtmlCanvasElement = doc.create_element("canvas")?.dyn_into()?;
            if let Some(body) = doc.body() { let _ = body.append_child(&c); }
            c
        };
        
        // Get the actual CSS display size of the canvas
        let client_width = canvas.client_width() as u32;
        let client_height = canvas.client_height() as u32;
        
        // Use CSS dimensions if they're set (non-zero), otherwise use requested dimensions
        let actual_width = if client_width > 0 { client_width } else { width };
        let actual_height = if client_height > 0 { client_height } else { height };
        
        // Set canvas internal resolution to match display size for 1:1 pixel mapping
        canvas.set_width(actual_width);
        canvas.set_height(actual_height);
        let (_tx, rx) = channel::<(f64, WindowEvent)>();
        Ok((Window { canvas, should_close: false, auto_close_on_swap: false, frame_callback: None }, rx))
    }
    pub fn get_time(&self) -> f64 { self.perf.now() / 1000.0 }
    pub fn poll_events(&self) {}
}

// Provide a top-level init function for compatibility with the glfw crate API
pub fn init<T>(on_error: T) -> Result<Glfw, JsValue> {
    Glfw::init(on_error)
}

// Types to match patterns used in examples
#[derive(Clone, Copy, Debug)]
pub struct Modifiers;

#[derive(Clone, Copy, Debug)]
pub enum WindowEvent {
    FramebufferSize(i32, i32),
    CursorPos(f64, f64),
    Scroll(f64, f64),
    Key(Key, i32, Action, Modifiers),
}

pub fn flush_messages<'a>(_rx: &'a Receiver<(f64, WindowEvent)>) -> std::vec::IntoIter<(f64, WindowEvent)> {
    // We don't queue events in this shim yet; return empty iterator
    Vec::new().into_iter()
}

pub struct Window {
    canvas: HtmlCanvasElement,
    should_close: bool,
    auto_close_on_swap: bool,
    frame_callback: Option<i32>, // requestAnimationFrame handle
}

impl Window {
    pub fn make_current(&mut self) {
        // Initialize webglue with WebGL2 context from this window's canvas
        if let Some(ctx) = self.canvas.get_context("webgl2").ok().flatten() {
            if let Ok(ctx2) = ctx.dyn_into::<WebGl2RenderingContext>() {
                unsafe { gl::init_with_webgl2_context(ctx2); }
            }
        }
    }
    pub fn set_key_polling(&mut self, _enable: bool) {}
    pub fn set_framebuffer_size_polling(&mut self, _enable: bool) {}
    pub fn set_cursor_pos_polling(&mut self, _enable: bool) {}
    pub fn set_scroll_polling(&mut self, _enable: bool) {}
    pub fn set_should_close(&mut self, v: bool) { 
        self.should_close = v;
        // Cancel animation frame if closing
        if v {
            if let Some(handle) = self.frame_callback.take() {
                if let Some(win) = window() {
                    let _ = win.cancel_animation_frame(handle);
                }
            }
        }
    }
    pub fn should_close(&self) -> bool { self.should_close }
    pub fn swap_buffers(&mut self) { 
        /* WebGL presents implicitly - no actual swap needed */
        // In WASM, always exit the render loop after one frame
        // JavaScript RAF will call the example function again for the next frame
        // This prevents blocking the browser's event loop
        self.should_close = true;
    }
    pub fn canvas(&self) -> &HtmlCanvasElement { &self.canvas }
    pub fn get_key(&self, key: Key) -> Action { key_state(key) }
    pub fn get_proc_address(&self, _symbol: &str) -> *const c_void { std::ptr::null() }
    pub fn set_cursor_mode(&mut self, _mode: CursorMode) { /* not applicable in WebGL */ }
    pub fn get_framebuffer_size(&self) -> (i32, i32) {
        (self.canvas.width() as i32, self.canvas.height() as i32)
    }
}

// Empty Context trait so `use glfw::Context` compiles; inherent methods are used.
pub trait Context {}
impl Context for Window {}

// Key and Action enums to satisfy signatures used in examples
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Action { Press, Release }
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Key { Escape, W, A, S, D, Q, E, B, Space }

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum CursorMode { Normal, Hidden, Disabled }

thread_local! {
    static PRESSED: RefCell<HashSet<Key>> = RefCell::new(HashSet::new());
    static CURSOR: RefCell<(f64,f64)> = RefCell::new((0.0, 0.0));
    static SCROLL_Y: RefCell<f64> = RefCell::new(0.0);
    static FRAMEBUFFER: RefCell<(i32,i32)> = RefCell::new((800, 600));
    static CANVAS_OVERRIDE: RefCell<Option<HtmlCanvasElement>> = RefCell::new(None);
    static EVENT_QUEUE: RefCell<VecDeque<InputEvent>> = RefCell::new(VecDeque::with_capacity(20));
    static AUTO_CONTINUOUS_ENABLED: RefCell<bool> = RefCell::new(false);
}

// Event queue types
#[derive(Debug, Clone)]
pub enum InputEvent {
    KeyDown(String),
    KeyUp(String),
    MouseMove(f64, f64),
    MouseDown(i32),
    MouseUp(i32),
    Scroll(f64),
}

pub fn set_key_down(key: Key) {
    PRESSED.with(|p| { p.borrow_mut().insert(key); });
    maybe_auto_enable_continuous();
}
pub fn set_key_up(key: Key) {
    PRESSED.with(|p| { p.borrow_mut().remove(&key); });
    maybe_auto_enable_continuous();
}
pub fn key_state(key: Key) -> Action {
    maybe_auto_enable_continuous();
    PRESSED.with(|p| if p.borrow().contains(&key) { Action::Press } else { Action::Release })
}

fn key_from_name(name: &str) -> Option<Key> {
    match name {
        "Escape" | "Esc" => Some(Key::Escape),
        "KeyW" | "w" | "W" => Some(Key::W),
        "KeyA" | "a" | "A" => Some(Key::A),
        "KeyS" | "s" | "S" => Some(Key::S),
        "KeyD" | "d" | "D" => Some(Key::D),
        "KeyQ" | "q" | "Q" => Some(Key::Q),
        "KeyE" | "e" | "E" => Some(Key::E),
        "KeyB" | "b" | "B" => Some(Key::B),
        "Space" | "Spacebar" => Some(Key::Space),
        _ => None,
    }
}

pub fn set_key_down_by_name(name: &str) {
    if let Some(k) = key_from_name(name) { set_key_down(k); }
}
pub fn set_key_up_by_name(name: &str) {
    if let Some(k) = key_from_name(name) { set_key_up(k); }
}

pub fn set_cursor_pos(x: f64, y: f64) {
    CURSOR.with(|c| { *c.borrow_mut() = (x, y); });
}
pub fn get_cursor_pos() -> (f64,f64) {
    CURSOR.with(|c| *c.borrow())
}

pub fn add_scroll(delta_y: f64) { // accumulate per frame
    SCROLL_Y.with(|s| { *s.borrow_mut() += delta_y; });
}
pub fn take_scroll() -> f64 { // read & reset
    SCROLL_Y.with(|s| {
        let mut b = s.borrow_mut();
        let v = *b;
        *b = 0.0;
        v
    })
}

pub fn set_framebuffer_size(width: i32, height: i32) {
    FRAMEBUFFER.with(|f| { *f.borrow_mut() = (width, height); });
}
pub fn get_framebuffer_size() -> (i32,i32) {
    FRAMEBUFFER.with(|f| *f.borrow())
}

/// Allow wrapper to specify which canvas element to use for the window
pub fn set_canvas(canvas: HtmlCanvasElement) {
    CANVAS_OVERRIDE.with(|ov| { *ov.borrow_mut() = Some(canvas); });
}

// ===== Event Queue System =====

/// Enqueue an input event (called from JavaScript)
pub fn enqueue_event(event: InputEvent) {
    EVENT_QUEUE.with(|queue| {
        let mut q = queue.borrow_mut();
        if q.len() < 20 {
            q.push_back(event);
        }
    });
}

/// Poll and process all queued events (called by examples)
/// This drains the event queue and updates input state
pub fn poll_event_queue() {
    EVENT_QUEUE.with(|queue| {
        let mut q = queue.borrow_mut();
        while let Some(event) = q.pop_front() {
            match event {
                InputEvent::KeyDown(code) => set_key_down_by_name(&code),
                InputEvent::KeyUp(code) => set_key_up_by_name(&code),
                InputEvent::MouseMove(x, y) => set_cursor_pos(x, y),
                InputEvent::MouseDown(_button) => {
                    // Could track mouse button state here if needed
                }
                InputEvent::MouseUp(_button) => {
                    // Could track mouse button state here if needed
                }
                InputEvent::Scroll(delta_y) => add_scroll(delta_y),
            }
        }
    });
}

/// Get current event queue length (for debugging)
pub fn get_event_queue_length() -> usize {
    EVENT_QUEUE.with(|queue| queue.borrow().len())
}

/// Auto-enable continuous mode on first interactive API call
fn maybe_auto_enable_continuous() {
    #[cfg(target_arch = "wasm32")]
    AUTO_CONTINUOUS_ENABLED.with(|enabled| {
        if !*enabled.borrow() {
            *enabled.borrow_mut() = true;
            set_continuous_mode(true);
            gl_log!("🔵 GLFW: Auto-enabled continuous mode (interactive API detected)");
        }
    });
}

// ===== Animation Frame Loop System =====
// For WASM: Convert blocking while loops into non-blocking requestAnimationFrame callbacks

thread_local! {
    /// Controls whether GLFW window should run continuously (true) or single-frame (false).
    /// When continuous, swap_buffers() doesn't close the window, allowing render loops to persist.
    static CONTINUOUS_MODE: RefCell<bool> = RefCell::new(false);
    
    /// Frame counter for tracking animation frame iterations
    static FRAME_COUNT: RefCell<u64> = RefCell::new(0);
    
    /// Last frame timestamp for delta time calculation
    static LAST_FRAME_TIME: RefCell<f64> = RefCell::new(0.0);
}

/// Enable continuous rendering mode for WASM.
/// When enabled, the GLFW window will NOT auto-close after swap_buffers(),
/// allowing traditional render loops to work continuously at 60fps via requestAnimationFrame.
///
/// # Example
/// ```rust,ignore
/// gl::glfw::set_continuous_mode(true);
/// 
/// // Now this loop will run at 60fps instead of just once:
/// while !window.should_close() {
///     gl::Clear(gl::COLOR_BUFFER_BIT);
///     window.swap_buffers();
/// }
/// ```
pub fn set_continuous_mode(enabled: bool) {
    CONTINUOUS_MODE.with(|m| *m.borrow_mut() = enabled);
    #[cfg(target_arch = "wasm32")]
    gl_log!("🔵 GLFW: Continuous mode {}", if enabled { "enabled" } else { "disabled" });
}

/// Check if continuous mode is enabled
pub fn is_continuous_mode() -> bool {
    CONTINUOUS_MODE.with(|m| *m.borrow())
}

/// Get current frame count (increments each frame in continuous mode)
pub fn get_frame_count() -> u64 {
    FRAME_COUNT.with(|f| *f.borrow())
}

/// Get delta time since last frame (in seconds)
pub fn get_delta_time() -> f64 {
    LAST_FRAME_TIME.with(|t| {
        let now = if let Some(win) = window() {
            if let Some(perf) = win.performance() {
                perf.now() / 1000.0
            } else {
                0.0
            }
        } else {
            0.0
        };
        let last = *t.borrow();
        if last == 0.0 { 0.016 } else { now - last } // Default to ~60fps if no previous time
    })
}

/// Get current time in seconds (WASM-only, no Glfw instance needed)
pub fn get_time() -> f64 {
    if let Some(win) = window() {
        if let Some(perf) = win.performance() {
            return perf.now() / 1000.0;
        }
    }
    0.0
}

/// Internal: Update frame timing
fn update_frame_timing() {
    FRAME_COUNT.with(|f| *f.borrow_mut() += 1);
    LAST_FRAME_TIME.with(|t| {
        if let Some(win) = window() {
            if let Some(perf) = win.performance() {
                *t.borrow_mut() = perf.now() / 1000.0;
            }
        }
    });
}

/// Schedule a single iteration of a render loop using requestAnimationFrame.
/// This converts one iteration of a desktop `while` loop into a browser-friendly callback.
///
/// Returns a handle that can be used to cancel the scheduled frame.
pub fn schedule_next_frame<F>(callback: F) -> Result<i32, JsValue>
where
    F: FnOnce() + 'static,
{
    use wasm_bindgen::closure::Closure;
    
    let closure = Closure::once(Box::new(move || {
        update_frame_timing();
        callback();
    }) as Box<dyn FnOnce()>);
    
    let handle = if let Some(win) = window() {
        win.request_animation_frame(closure.as_ref().unchecked_ref())?
    } else {
        return Err(JsValue::from_str("No window object"));
    };
    
    // Keep closure alive
    closure.forget();
    
    Ok(handle)
}

/// Run a function in continuous animation frame loop.
/// This allows blocking desktop render loops to work in the browser without blocking.
///
/// The function should return `true` to continue, `false` to stop.
///
/// # Example
/// ```rust,ignore
/// run_continuous_loop(|| {
///     // One frame of rendering
///     gl::Clear(gl::COLOR_BUFFER_BIT);
///     !window.should_close() // Continue if window still open
/// });
/// ```
pub fn run_continuous_loop<F>(mut callback: F) -> Result<(), JsValue>
where
    F: FnMut() -> bool + 'static,
{
    use wasm_bindgen::closure::Closure;
    
    let f: Rc<RefCell<Option<Closure<dyn FnMut()>>>> = Rc::new(RefCell::new(None));
    let g = f.clone();
    
    *g.borrow_mut() = Some(Closure::new(move || {
        update_frame_timing();
        
        // Call the user's render function
        let should_continue = callback();
        
        if should_continue {
            // Schedule next frame
            if let Some(win) = window() {
                let closure_ref = f.borrow();
                if let Some(closure) = closure_ref.as_ref() {
                    let _ = win.request_animation_frame(closure.as_ref().unchecked_ref());
                }
            }
        } else {
            // Stop the loop - closure will be dropped
            #[cfg(target_arch = "wasm32")]
            gl_log!("🔵 GLFW: Continuous loop stopped");
        }
    }));
    
    // Start the first frame
    if let Some(win) = window() {
        let closure_ref = g.borrow();
        if let Some(closure) = closure_ref.as_ref() {
            win.request_animation_frame(closure.as_ref().unchecked_ref())?;
        }
    }
    
    Ok(())
}

/// Yield to the next animation frame (async/await version).
/// This future resolves on the next RAF tick, allowing cooperative multitasking.
///
/// # Example
/// ```rust,ignore
/// async fn render_loop() {
///     loop {
///         // Draw one frame
///         gl::Clear(gl::COLOR_BUFFER_BIT);
///         
///         // Yield to browser (present happens here)
///         next_frame().await;
///     }
/// }
/// ```
#[cfg(target_arch = "wasm32")]
pub async fn next_frame() {
    use wasm_bindgen::JsCast;
    use wasm_bindgen_futures::JsFuture;
    use js_sys::Promise;
    
    let promise = Promise::new(&mut |resolve, _reject| {
        if let Some(win) = window() {
            let closure = Closure::once(Box::new(move || {
                resolve.call0(&JsValue::NULL).unwrap();
            }) as Box<dyn FnOnce()>);
            
            win.request_animation_frame(closure.as_ref().unchecked_ref())
                .expect("Failed to request animation frame");
            
            closure.forget();
        }
    });
    
    update_frame_timing();
    let _ = JsFuture::from(promise).await;
}
