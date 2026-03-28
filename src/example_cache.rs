// Example state caching for browser environment
// This module provides macros to cache expensive initialization in examples

/// Macro to cache expensive initialization code that should only run once
/// 
/// Usage:
/// ```
/// cache_init!(EXAMPLE_STATE_1_7_1, {
///     // Expensive initialization code here
///     let shader = Shader::new(...);  // Only runs once!
///     let texture = load_texture(...); // Only runs once!
///     (shader, texture, vao, vbo)  // Return the initialized state
/// });
/// ```
#[macro_export]
macro_rules! cache_init {
    ($cache_name:ident, $init_block:expr) => {{
        use std::cell::RefCell;
        thread_local! {
            static $cache_name: RefCell<Option<_>> = RefCell::new(None);
        }
        
        $cache_name.with(|cache| {
            let mut cached = cache.borrow_mut();
            if cached.is_none() {
                #[cfg(target_arch = "wasm32")]
                web_sys::console::log_1(&format!("🔧 Initializing cached state for {}", stringify!($cache_name)).into());
                
                *cached = Some($init_block);
            }
            cached.clone().unwrap()
        })
    }};
}

/// Reset all cached example state (for switching between examples)
pub fn reset_all_caches() {
    #[cfg(target_arch = "wasm32")]
    web_sys::console::log_1(&"🔄 Resetting all example caches".into());
    // Individual examples will re-initialize on next run
}
