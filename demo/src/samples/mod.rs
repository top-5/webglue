// Geometry samples module - all test geometry renderers

mod cube;
mod textured_cube;
mod sphere;
mod textured_sphere;
mod cone;
mod test_suite;

// New GL feature samples
mod uniform4f_sample;
mod blendfunc_sample;
mod buffersubdata_sample;
mod matrix_cube_sample;
mod gltf_box_sample;
mod gltf_head_sample;
mod gltf_avatar_sample;
mod gltf_flighthelmet_sample;

pub use cube::CubeRenderer;
pub use textured_cube::TexturedCubeRenderer;
pub use sphere::SphereRenderer;
pub use textured_sphere::TexturedSphereRenderer;
pub use cone::ConeRenderer;
pub use test_suite::TestSuite;

// New feature samples
pub use uniform4f_sample::Uniform4fSample;
pub use blendfunc_sample::BlendFuncSample;
pub use buffersubdata_sample::BufferSubDataSample;
pub use matrix_cube_sample::MatrixCubeSample;
pub use gltf_box_sample::GltfBoxSample;
pub use gltf_head_sample::GltfHeadSample;
pub use gltf_avatar_sample::GltfAvatarSample;
pub use gltf_flighthelmet_sample::GltfFlightHelmetSample;
