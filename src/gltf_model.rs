// GLTF Model - Multi-material support
// Renders GLTF models with proper material separation

use crate::gltf_loader::{GltfMesh, GltfGLBuffers, GltfShaderProgram, GltfMaterial};
use crate::wrapper::*;
use crate::math;

/// Renderable GLTF primitive with buffers and material
struct GltfPrimitiveRenderable {
    buffers: GltfGLBuffers,
    material: GltfMaterial,
}

/// GLTF model with multiple mesh primitives (multi-material support)
pub struct GltfModel {
    primitives: Vec<GltfPrimitiveRenderable>,
    shader: Option<GltfShaderProgram>,
    loaded: bool,
    model_transform: [f32; 16],
}



impl GltfModel {
    pub fn new() -> Self {
        Self {
            primitives: Vec::new(),
            shader: None,
            loaded: false,
            model_transform: math::identity(),
        }
    }

    /// Load GLTF model from URL (supports multi-material models)
    pub async fn load_from_url(&mut self, url: &str) -> Result<(), String> {
        web_sys::console::log_1(&format!("📦 Loading multi-material GLTF: {}", url).into());

        // Load mesh data
        let mesh = GltfMesh::load_from_url(url).await?;

        web_sys::console::log_1(&format!(
            "✅ Loaded {} mesh primitives",
            mesh.primitives.len()
        ).into());

        // Create GL buffers for each primitive
        for primitive in mesh.primitives {
            let buffers = unsafe { primitive.create_gl_buffers()? };
            self.primitives.push(GltfPrimitiveRenderable {
                buffers,
                material: primitive.material,
            });
        }

        // Create shared shader
        self.shader = Some(unsafe { GltfShaderProgram::create_default()? });
        self.loaded = true;

        web_sys::console::log_1(&"✅ GLTF model ready for multi-material rendering".into());
        Ok(())
    }

    /// Set custom model transform matrix
    pub fn set_transform(&mut self, transform: [f32; 16]) {
        self.model_transform = transform;
    }

    /// Render all primitives with their respective materials
    pub unsafe fn render(&self, projection: &[f32; 16], view: &[f32; 16]) {
        self.render_with_matrices(view, projection, None);
    }

    /// Render with custom model matrix
    pub unsafe fn render_with_matrices(&self, view: &[f32; 16], proj: &[f32; 16], model: Option<&[f32; 16]>) {
        if !self.loaded {
            return;
        }

        let shader = self.shader.as_ref().unwrap();
        UseProgram(shader.program);

        // Use provided model matrix or default
        let model_matrix = model.unwrap_or(&self.model_transform);
        
        // Calculate MVP matrix: MVP = Projection * View * Model
        let model_view = math::mat4_multiply(view, model_matrix);
        let mvp = math::mat4_multiply(proj, &model_view);

        UniformMatrix4fv(shader.mvp_location, 1, FALSE, mvp.as_ptr());

        // Render each primitive with its material
        for primitive in &self.primitives {
            let material = &primitive.material;

            // Set material properties
            if let Some(texture_id) = material.base_color_texture {
                ActiveTexture(TEXTURE0);
                BindTexture(TEXTURE_2D, texture_id);
                Uniform1i(shader.texture_location, 0);
                Uniform1i(shader.has_texture_location, 1);
            } else {
                Uniform1i(shader.has_texture_location, 0);
            }

            // Set base color factor
            Uniform4f(
                shader.base_color_factor_location,
                material.base_color_factor[0],
                material.base_color_factor[1],
                material.base_color_factor[2],
                material.base_color_factor[3],
            );

            // Draw this primitive
            primitive.buffers.draw();
        }

        UseProgram(0);
    }

    /// Simple render with default camera
    pub unsafe fn render_simple(&self) {
        let projection = math::perspective(45.0_f32.to_radians(), 1.0, 0.1, 100.0);
        let view = math::look_at([0.0, 0.0, 3.0], [0.0, 0.0, 0.0], [0.0, 1.0, 0.0]);
        self.render(&projection, &view);
    }

    /// Cleanup resources
    pub unsafe fn cleanup(&mut self) {
        for primitive in &self.primitives {
            primitive.buffers.cleanup();
        }
        if let Some(shader) = &self.shader {
            shader.cleanup();
        }
        self.primitives.clear();
        self.shader = None;
        self.loaded = false;
    }
}

// Re-export for backward compatibility
pub use GltfModel as BaseGltfModel;

impl Drop for GltfModel {
    fn drop(&mut self) {
        unsafe {
            for primitive in &self.primitives {
                primitive.buffers.cleanup();
            }
            if let Some(shader) = &self.shader {
                shader.cleanup();
            }
        }
    }
}
