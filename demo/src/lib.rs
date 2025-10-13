// Demo application for webglue
// Uses the main webglue crate and adds sample geometry renderers

// Create a gl module alias for ergonomic usage (crate::gl::*)
pub use webglue as gl;

// Re-export math module
pub use webglue::math;

// Demo-specific modules
pub mod geometry;
pub mod samples;

// WASM-specific bindings for the demo
#[cfg(target_arch = "wasm32")]
mod wasm;

#[cfg(target_arch = "wasm32")]
pub use wasm::*;

// Re-export commonly used types
pub use geometry::BaseFigure;
pub use samples::{CubeRenderer, TexturedCubeRenderer, SphereRenderer, ConeRenderer};
