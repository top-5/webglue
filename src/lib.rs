//! Webglue: OpenGL ES 3.0 / WebGL2 wrapper for Rust and WebAssembly
//!
//! This library provides a unified OpenGL-like API that works seamlessly across:
//! - Native desktop (via `gl` crate)
//! - WebAssembly/Browser (via `glow` + WebGL2)
//!
//! ## Features
//!
//! - **59 GL functions** implemented (buffers, shaders, textures, uniforms, drawing)
//! - **Handle-based registry** - Translates u32 IDs to glow's opaque handles
//! - **Instanced rendering** - DrawElementsInstanced for high-performance rendering
//! - **Matrix math library** - Perspective, lookAt, rotate, translate, scale
//! - **100% Automatey/Alacritty compatible** - All 51 terminal emulator functions supported
//!
//! ## Usage
//!
//! ```rust,no_run
//! // When used as a drop-in replacement for gl crate:
//! // In Cargo.toml: gl = { package = "webglue", path = "..." }
//! 
//! unsafe {
//!     // Initialize (call once, WASM only)
//!     #[cfg(target_arch = "wasm32")]
//!     gl::init_with_webgl2_context(webgl2_context);
//!
//!     // Use standard GL calls
//!     let mut vbo = 0;
//!     gl::GenBuffers(1, &mut vbo);
//!     gl::BindBuffer(gl::ARRAY_BUFFER, vbo);
//!     gl::BufferData(gl::ARRAY_BUFFER, size, data, gl::STATIC_DRAW);
//! }
//! ```

// Flatten the module structure - everything exported at crate root
// This allows: gl = { package = "webglue" } to work as drop-in replacement

mod wrapper;
pub mod types;
pub mod constants;

// Re-export all GL functions, types, and constants at root level
pub use wrapper::*;
#[allow(unused_imports)]
pub use types::*;
#[allow(unused_imports)]
pub use constants::*;

pub mod math;
pub mod utils;

#[cfg(feature = "gltf")]
pub mod gltf_loader;

#[cfg(feature = "gltf")]
pub mod gltf_model;
