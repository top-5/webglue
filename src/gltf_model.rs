// Base GLTF Model - Reusable GLTF model renderer
// Eliminates code duplication between different GLTF samples

use crate::gltf_loader::{GltfMesh, GltfGLBuffers, GltfShaderProgram};
use crate::wrapper::*;
use crate::math;

/// Base GLTF model that can be extended or used directly
pub struct BaseGltfModel {
    buffers: Option<GltfGLBuffers>,
    shader: Option<GltfShaderProgram>,
    texture_id: Option<u32>,
    loaded: bool,
    model_transform: [f32; 16],  // Custom model matrix
}

impl BaseGltfModel {
    pub fn new() -> Self {
        Self {
            buffers: None,
            shader: None,
            texture_id: None,
            loaded: false,
            model_transform: math::identity(),
        }
    }

    /// Load GLTF from URL using shared loader
    pub async fn load_from_url(&mut self, url: &str) -> Result<(), String> {
        web_sys::console::log_1(&format!("📦 Loading GLTF model from: {}", url).into());
        
        // Load mesh data using webglue's GLTF loader
        let mesh = GltfMesh::load_from_url(url).await?;
        
        // Store texture if available
        self.texture_id = mesh.texture_id;
        
        // Create GL buffers from mesh data
        let buffers = unsafe { mesh.create_gl_buffers()? };
        
        // Create shader program
        let shader = unsafe { GltfShaderProgram::create_default()? };
        
        self.buffers = Some(buffers);
        self.shader = Some(shader);
        self.loaded = true;
        
        web_sys::console::log_1(&"✅ GLTF model ready".into());
        Ok(())
    }

    /// Check if model is loaded and ready to render
    pub fn is_loaded(&self) -> bool {
        self.loaded
    }

    /// Set custom model transformation matrix
    pub fn set_model_transform(&mut self, transform: [f32; 16]) {
        self.model_transform = transform;
    }

    /// Get current model transformation matrix
    pub fn get_model_transform(&self) -> &[f32; 16] {
        &self.model_transform
    }

    /// Render the model with custom matrices
    /// 
    /// # Arguments
    /// * `view` - View matrix (camera position/orientation)
    /// * `projection` - Projection matrix (perspective/ortho)
    /// * `model_override` - Optional model matrix override (uses internal if None)
    pub unsafe fn render_with_matrices(
        &self,
        view: &[f32; 16],
        projection: &[f32; 16],
        model_override: Option<&[f32; 16]>,
    ) {
        if !self.loaded {
            return;
        }

        let buffers = self.buffers.as_ref().unwrap();
        let shader = self.shader.as_ref().unwrap();

        // Enable depth testing for proper 3D rendering
        Enable(DEPTH_TEST);
        DepthMask(TRUE);
        
        // Enable backface culling for better performance and appearance
        Enable(CULL_FACE);
        
        // Disable blending for opaque rendering
        Disable(BLEND);

        UseProgram(shader.program);

        // Bind texture if available
        if let Some(tex_id) = self.texture_id {
            ActiveTexture(TEXTURE0);
            BindTexture(TEXTURE_2D, tex_id);
            Uniform1i(shader.texture_location, 0);
            Uniform1i(shader.has_texture_location, 1);
        } else {
            Uniform1i(shader.has_texture_location, 0);
        }

        // Use provided model matrix or internal one
        let model = model_override.unwrap_or(&self.model_transform);

        // Calculate MVP matrix
        let vp = math::mat4_multiply(projection, view);
        let mvp = math::mat4_multiply(&vp, model);

        UniformMatrix4fv(shader.mvp_location, 1, FALSE, mvp.as_ptr());

        // Draw the model
        buffers.draw();
        
        // Restore OpenGL state for other samples
        Disable(CULL_FACE);
    }

    /// Simple render with automatic rotation around Y axis
    /// 
    /// # Arguments
    /// * `time` - Time in seconds for animation
    /// * `camera_distance` - Distance from origin
    pub unsafe fn render_simple(&self, time: f32, camera_distance: f32) {
        if !self.loaded {
            return;
        }

        // Simple rotation around Y axis
        let model = math::rotate_y(time);
        
        let view = math::look_at(
            [0.0, 0.0, camera_distance],
            [0.0, 0.0, 0.0],
            [0.0, 1.0, 0.0],
        );
        
        let proj = math::perspective(
            math::deg_to_rad(45.0),
            1.0,
            0.1,
            100.0
        );

        self.render_with_matrices(&view, &proj, Some(&model));
    }

    /// Cleanup WebGL resources
    pub unsafe fn cleanup(&mut self) {
        if let Some(ref buffers) = self.buffers {
            buffers.cleanup();
        }
        if let Some(ref shader) = self.shader {
            shader.cleanup();
        }
    }
}

impl Default for BaseGltfModel {
    fn default() -> Self {
        Self::new()
    }
}
