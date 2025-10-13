// GLTF loader utilities for WebGL
// Provides async loading and parsing of GLTF/GLB models from URLs

use crate::utils;
use crate::wrapper::*;  // Import all GL functions
use crate::types::*;
use gltf::accessor::{DataType, Dimensions};

/// Loaded GLTF mesh data ready for WebGL rendering
pub struct GltfMesh {
    pub vertices: Vec<f32>,      // Flattened vertex positions (x,y,z,x,y,z,...)
    pub indices: Vec<u32>,       // Triangle indices
    pub vertex_count: usize,
    pub triangle_count: usize,
}

impl GltfMesh {
    /// Load GLTF/GLB from URL and extract first mesh
    pub async fn load_from_url(url: &str) -> Result<Self, String> {
        web_sys::console::log_1(&format!("📦 Loading GLTF from: {}", url).into());

        // Load binary data
        let gltf_data = utils::load_binary_from_url(url).await?;
        
        web_sys::console::log_1(&format!("✅ Loaded {} bytes", gltf_data.len()).into());

        // Parse GLTF using gltf::import_slice
        // Note: Only supports .glb (binary GLTF with embedded data)
        // For .gltf with external .bin files, you need a custom loader
        let (document, buffers, _images) = gltf::import_slice(&gltf_data)
            .map_err(|e| format!("Failed to parse GLTF: {:?}", e))?;
        
        web_sys::console::log_1(&format!(
            "📐 GLTF has {} scenes, {} meshes, {} nodes",
            document.scenes().count(),
            document.meshes().count(),
            document.nodes().count()
        ).into());

        // Extract first mesh
        let mesh = document.meshes().next()
            .ok_or_else(|| "No meshes in GLTF file".to_string())?;
        
        let primitive = mesh.primitives().next()
            .ok_or_else(|| "No primitives in mesh".to_string())?;
        
        // Get position accessor
        let position_accessor = primitive
            .get(&gltf::Semantic::Positions)
            .ok_or_else(|| "No POSITION attribute".to_string())?;
        
        // Validate position format
        if position_accessor.data_type() != DataType::F32 || position_accessor.dimensions() != Dimensions::Vec3 {
            return Err(format!("Unexpected position format: {:?} {:?}", 
                position_accessor.data_type(), position_accessor.dimensions()));
        }

        // Extract vertex positions
        let buffer_view = position_accessor.view().unwrap();
        let buffer_data = &buffers[buffer_view.buffer().index()];
        let start = buffer_view.offset() + position_accessor.offset();
        let stride = buffer_view.stride().unwrap_or(12); // 3 floats = 12 bytes
        let count = position_accessor.count();
        
        let mut vertices = Vec::with_capacity(count * 3);
        for i in 0..count {
            let offset = start + i * stride;
            let pos_slice = &buffer_data[offset..offset + 12];
            let x = f32::from_le_bytes([pos_slice[0], pos_slice[1], pos_slice[2], pos_slice[3]]);
            let y = f32::from_le_bytes([pos_slice[4], pos_slice[5], pos_slice[6], pos_slice[7]]);
            let z = f32::from_le_bytes([pos_slice[8], pos_slice[9], pos_slice[10], pos_slice[11]]);
            vertices.push(x);
            vertices.push(y);
            vertices.push(z);
        }
        
        // Extract indices
        let indices = if let Some(index_accessor) = primitive.indices() {
            let buffer_view = index_accessor.view().unwrap();
            let buffer_data = &buffers[buffer_view.buffer().index()];
            let start = buffer_view.offset() + index_accessor.offset();
            let count = index_accessor.count();
            
            match index_accessor.data_type() {
                DataType::U16 => {
                    (0..count)
                        .map(|i| {
                            let offset = start + i * 2;
                            u16::from_le_bytes([buffer_data[offset], buffer_data[offset + 1]]) as u32
                        })
                        .collect::<Vec<u32>>()
                }
                DataType::U32 => {
                    (0..count)
                        .map(|i| {
                            let offset = start + i * 4;
                            u32::from_le_bytes([
                                buffer_data[offset],
                                buffer_data[offset + 1],
                                buffer_data[offset + 2],
                                buffer_data[offset + 3],
                            ])
                        })
                        .collect::<Vec<u32>>()
                }
                _ => return Err(format!("Unsupported index type: {:?}", index_accessor.data_type())),
            }
        } else {
            // Generate indices for non-indexed rendering
            (0..count as u32).collect()
        };
        
        let vertex_count = vertices.len() / 3;
        let triangle_count = indices.len() / 3;
        
        web_sys::console::log_1(&format!(
            "📐 Model has {} vertices, {} triangles",
            vertex_count,
            triangle_count
        ).into());

        Ok(GltfMesh {
            vertices,
            indices,
            vertex_count,
            triangle_count,
        })
    }

    /// Create WebGL buffers (VAO, VBO, EBO) from mesh data
    pub unsafe fn create_gl_buffers(&self) -> Result<GltfGLBuffers, String> {
        let mut vao = 0;
        let mut vbo = 0;
        let mut ebo = 0;

        // Create and bind VAO
        GenVertexArrays(1, &mut vao);
        BindVertexArray(vao);

        // Create VBO and upload vertex data
        GenBuffers(1, &mut vbo);
        BindBuffer(ARRAY_BUFFER, vbo);
        BufferData(
            ARRAY_BUFFER,
            (self.vertices.len() * std::mem::size_of::<f32>()) as isize,
            self.vertices.as_ptr() as *const std::ffi::c_void,
            STATIC_DRAW,
        );

        // Position attribute (location 0)
        EnableVertexAttribArray(0);
        VertexAttribPointer(
            0,
            3,
            FLOAT,
            FALSE,
            (3 * std::mem::size_of::<f32>()) as i32,
            std::ptr::null(),
        );

        // Create EBO and upload indices
        GenBuffers(1, &mut ebo);
        BindBuffer(ELEMENT_ARRAY_BUFFER, ebo);
        BufferData(
            ELEMENT_ARRAY_BUFFER,
            (self.indices.len() * std::mem::size_of::<u32>()) as isize,
            self.indices.as_ptr() as *const std::ffi::c_void,
            STATIC_DRAW,
        );

        BindVertexArray(0);

        web_sys::console::log_1(&"✅ GLTF GL buffers created".into());

        Ok(GltfGLBuffers {
            vao,
            vbo,
            ebo,
            index_count: self.indices.len() as i32,
        })
    }
}

/// WebGL buffer handles for a GLTF mesh
pub struct GltfGLBuffers {
    pub vao: GLuint,
    pub vbo: GLuint,
    pub ebo: GLuint,
    pub index_count: GLint,
}

impl GltfGLBuffers {
    /// Cleanup WebGL resources
    pub unsafe fn cleanup(&self) {
        if self.vao != 0 {
            DeleteVertexArrays(1, &self.vao);
        }
        if self.vbo != 0 {
            DeleteBuffers(1, &self.vbo);
        }
        if self.ebo != 0 {
            DeleteBuffers(1, &self.ebo);
        }
    }

    /// Render the mesh
    pub unsafe fn draw(&self) {
        BindVertexArray(self.vao);
        DrawElements(
            TRIANGLES,
            self.index_count,
            UNSIGNED_INT,
            std::ptr::null(),
        );
        BindVertexArray(0);
    }
}

/// Simple shader program for GLTF models
pub struct GltfShaderProgram {
    pub program: GLuint,
    pub mvp_location: GLint,
}

impl GltfShaderProgram {
    /// Create default shader for GLTF models (position-based colors)
    pub unsafe fn create_default() -> Result<Self, String> {
        let vertex_src = r#"#version 300 es
            precision mediump float;
            
            layout(location = 0) in vec3 a_position;
            
            uniform mat4 u_mvp;
            
            out vec3 v_color;
            
            void main() {
                gl_Position = u_mvp * vec4(a_position, 1.0);
                // Color based on position (normalized to 0-1 range)
                v_color = a_position * 0.5 + 0.5;
            }
        "#;

        let fragment_src = r#"#version 300 es
            precision mediump float;
            
            in vec3 v_color;
            out vec4 FragColor;
            
            void main() {
                FragColor = vec4(v_color, 1.0);
            }
        "#;

        // Compile vertex shader
        let vertex_shader = CreateShader(VERTEX_SHADER);
        let vertex_cstr = std::ffi::CString::new(vertex_src).unwrap();
        ShaderSource(vertex_shader, 1, &vertex_cstr.as_ptr(), std::ptr::null());
        CompileShader(vertex_shader);

        // Check compile status
        let mut success = 0;
        GetShaderiv(vertex_shader, COMPILE_STATUS, &mut success);
        if success == 0 {
            return Err("Vertex shader compilation failed".to_string());
        }

        // Compile fragment shader
        let fragment_shader = CreateShader(FRAGMENT_SHADER);
        let fragment_cstr = std::ffi::CString::new(fragment_src).unwrap();
        ShaderSource(fragment_shader, 1, &fragment_cstr.as_ptr(), std::ptr::null());
        CompileShader(fragment_shader);

        // Check compile status
        GetShaderiv(fragment_shader, COMPILE_STATUS, &mut success);
        if success == 0 {
            DeleteShader(vertex_shader);
            return Err("Fragment shader compilation failed".to_string());
        }

        // Link program
        let program = CreateProgram();
        AttachShader(program, vertex_shader);
        AttachShader(program, fragment_shader);
        LinkProgram(program);

        // Check link status
        GetProgramiv(program, LINK_STATUS, &mut success);
        if success == 0 {
            DeleteShader(vertex_shader);
            DeleteShader(fragment_shader);
            return Err("Program linking failed".to_string());
        }

        // Clean up shaders
        DeleteShader(vertex_shader);
        DeleteShader(fragment_shader);

        // Get uniform location
        let mvp_name = std::ffi::CString::new("u_mvp").unwrap();
        let mvp_location = GetUniformLocation(program, mvp_name.as_ptr());

        web_sys::console::log_1(&"✅ GLTF shaders compiled and linked".into());

        Ok(GltfShaderProgram {
            program,
            mvp_location,
        })
    }

    /// Cleanup shader program
    pub unsafe fn cleanup(&self) {
        if self.program != 0 {
            DeleteProgram(self.program);
        }
    }
}
