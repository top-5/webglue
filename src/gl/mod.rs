// GL wrapper module
// Provides unified GL API for both native and WASM targets

#[cfg(not(target_arch = "wasm32"))]
pub use gl::*;

#[cfg(target_arch = "wasm32")]
mod wrapper;

#[cfg(target_arch = "wasm32")]
pub mod types;

#[cfg(target_arch = "wasm32")]
pub mod constants;

// Re-export wrapper functions at gl:: level for WASM
#[cfg(target_arch = "wasm32")]
pub use wrapper::*;

// Re-export types and constants at gl:: level for WASM
#[cfg(target_arch = "wasm32")]
pub use types::*;

#[cfg(target_arch = "wasm32")]
pub use constants::*;
