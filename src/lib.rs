//! Webglue: WebGL2 wrapper for Rust and WebAssembly
//!
//! This library provides an OpenGL-like API for WebAssembly/Browser environments.
//! **This crate is WASM-only** and must be compiled with `--target wasm32-unknown-unknown`.
//!
//! ## Features
//!
//! - **59 GL functions** implemented (buffers, shaders, textures, uniforms, drawing)
//! - **Handle-based registry** - Translates u32 IDs to glow's opaque handles
//! - **Instanced rendering** - DrawElementsInstanced for high-performance rendering
//! - **Matrix math library** - Perspective, lookAt, rotate, translate, scale
//! - **Optional GLTF loading** - Load and render GLTF/GLB models
//!
//! ## Usage
//!
//! ```rust,ignore
//! // This crate requires wasm32 target
//! use webglue as gl;
//! 
//! unsafe {
//!     // Initialize once with WebGL2 context
//!     gl::init_with_webgl2_context(webgl2_context);
//!
//!     // Use standard GL calls
//!     let mut vbo = 0;
//!     gl::GenBuffers(1, &mut vbo);
//!     gl::BindBuffer(gl::ARRAY_BUFFER, vbo);
//!     // ... rest of your WebGL code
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
pub mod resources;

#[cfg(all(feature = "gltf", target_arch = "wasm32"))]
pub mod gltf_loader;

#[cfg(all(feature = "gltf", target_arch = "wasm32"))]
pub mod gltf_model;

// Lightweight GLFW compatibility layer (WASM only)
#[cfg(target_arch = "wasm32")]
pub mod glfw;

// Minimal JS/TS projection helpers (WASM only)
#[cfg(target_arch = "wasm32")]
pub mod wasm_bindings;
