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
//! use webglue::gl;
//!
//! unsafe {
//!     // Initialize (WASM only, call once)
//!     #[cfg(target_arch = "wasm32")]
//!     gl::init_with_context(glow_context);
//!
//!     // Use standard GL calls
//!     let mut vbo = 0;
//!     gl::GenBuffers(1, &mut vbo);
//!     gl::BindBuffer(gl::ARRAY_BUFFER, vbo);
//!     // ... etc
//! }
//! ```

pub mod gl;
pub mod math;

// This crate is intended to build only for WebAssembly (wasm32)
// Prevent accidental native builds early with a clear message
#[cfg(not(target_arch = "wasm32"))]
compile_error!(
	"webglue only supports the wasm32 target. Build with --target wasm32-unknown-unknown or use wasm-pack."
);
