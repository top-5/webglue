// Geometry module - base traits and re-exports
// Actual geometry samples are in the samples/ directory

mod base;

pub use base::BaseFigure;

// Re-export samples for convenience
pub use crate::samples::*;
