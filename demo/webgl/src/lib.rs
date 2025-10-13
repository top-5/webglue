// Main library entry point for WebGL/WebGPU renderer
// Exports both native and WASM targets

// GL wrapper module - conditionally compiled
pub mod gl;

// Math utilities for 3D graphics
pub mod math;

// Geometry base traits
pub mod geometry;

// Geometry samples
pub mod samples;

// WASM-specific bindings
#[cfg(target_arch = "wasm32")]
mod wasm;

#[cfg(target_arch = "wasm32")]
pub use wasm::*;

// Re-export commonly used types
pub use geometry::BaseFigure;
pub use samples::{CubeRenderer, TexturedCubeRenderer, SphereRenderer, ConeRenderer};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_works() {
        // Basic sanity test
        assert_eq!(2 + 2, 4);
    }
}
