// GLTF loader utilities for WebGL - Multi-material support
// Provides async loading and parsing of GLTF/GLB models from URLs

use crate::utils;
use crate::wrapper::*;
#[allow(unused_imports)]
use crate::types::*;
use gltf::accessor::{DataType, Dimensions};

/// Material information for a mesh
#[derive(Clone, Debug)]
pub struct GltfMaterial {
    pub base_color_texture: Option<u32>,  // WebGL texture ID
    pub name: Option<String>,
    pub base_color_factor: [f32; 4],      // RGBA color multiplier
}

/// Single mesh primitive with its material
pub struct GltfMeshPrimitive {
    pub vertices: Vec<f32>,
    pub texcoords: Vec<f32>,
    pub indices: Vec<u32>,
    pub vertex_count: usize,
    pub triangle_count: usize,
    pub material: GltfMaterial,
}

/// Complete GLTF model with multiple mesh primitives
pub struct GltfMesh {
    pub primitives: Vec<GltfMeshPrimitive>,
}

impl GltfMesh {
    /// Load GLTF/GLB from URL and extract all meshes with materials
    pub async fn load_from_url(url: &str) -> Result<Self, String> {
        web_sys::console::log_1(&format!("📦 Loading GLTF from: {}", url).into());

        let gltf_data = utils::load_binary_from_url(url).await?;
        web_sys::console::log_1(&format!("✅ Loaded {} bytes", gltf_data.len()).into());

        let (document, buffers, images) = gltf::import_slice(&gltf_data)
            .map_err(|e| format!("Failed to parse GLTF: {:?}", e))?;

        web_sys::console::log_1(&format!(
            "📐 GLTF: {} meshes, {} materials, {} images, {} textures",
            document.meshes().count(),
            document.materials().count(),
            images.len(),
            document.textures().count()
        ).into());

        // Upload all images first (by image index)
        let mut image_gl_ids: Vec<Option<u32>> = Vec::new();
        if !images.is_empty() {
            web_sys::console::log_1(&format!("🖼️  Uploading {} images...", images.len()).into());
            for (idx, img) in images.iter().enumerate() {
                let gl_id = unsafe { Self::upload_texture(img) };
                web_sys::console::log_1(&format!(
                    "    Image {}: {}x{} {:?} -> GL ID {:?}",
                    idx, img.width, img.height, img.format, gl_id
                ).into());
                image_gl_ids.push(gl_id);
            }
        }

        // Map textures to their GL IDs (textures reference images)
        let mut texture_gl_ids: Vec<Option<u32>> = Vec::new();
        for texture in document.textures() {
            let image_index = texture.source().index();
            let gl_id = image_gl_ids.get(image_index).and_then(|&id| id);
            texture_gl_ids.push(gl_id);
            web_sys::console::log_1(&format!(
                "    Texture {} -> Image {} -> GL ID {:?}",
                texture.index(), image_index, gl_id
            ).into());
        }

        // Process each primitive separately (preserve materials)
        let mut primitives = Vec::new();

        for mesh in document.meshes() {
            for primitive in mesh.primitives() {
                // Extract geometry
                let (vertices, texcoords) = Self::extract_vertex_data(&primitive, &buffers)?;
                let indices = Self::extract_indices(&primitive, &buffers)?;

                if vertices.is_empty() || indices.is_empty() {
                    continue;
                }

                // Get material information
                let material = Self::extract_material(&primitive, &document, &texture_gl_ids)?;

                let vertex_count = vertices.len() / 3;
                let triangle_count = indices.len() / 3;

                web_sys::console::log_1(&format!(
                    "  ✅ Mesh primitive: {} verts, {} tris, material: {:?}",
                    vertex_count, triangle_count, material.name
                ).into());

                primitives.push(GltfMeshPrimitive {
                    vertices,
                    texcoords,
                    indices,
                    vertex_count,
                    triangle_count,
                    material,
                });
            }
        }

        if primitives.is_empty() {
            return Err("No valid mesh primitives found".to_string());
        }

        web_sys::console::log_1(&format!(
            "✅ Loaded {} mesh primitives with separate materials",
            primitives.len()
        ).into());

        Ok(GltfMesh { primitives })
    }

    fn extract_vertex_data(
        primitive: &gltf::Primitive,
        buffers: &[gltf::buffer::Data],
    ) -> Result<(Vec<f32>, Vec<f32>), String> {
        // Extract positions
        let position_accessor = primitive
            .get(&gltf::Semantic::Positions)
            .ok_or("Primitive has no POSITION attribute")?;

        if position_accessor.data_type() != DataType::F32
            || position_accessor.dimensions() != Dimensions::Vec3
        {
            return Err("Unexpected position format".to_string());
        }

        let count = position_accessor.count();
        let mut vertices = Vec::with_capacity(count * 3);

        let buffer_view = position_accessor.view().unwrap();
        let buffer_data = &buffers[buffer_view.buffer().index()];
        let start = buffer_view.offset() + position_accessor.offset();
        let stride = buffer_view.stride().unwrap_or(12);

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

        // Extract UVs
        let mut texcoords = Vec::with_capacity(count * 2);
        if let Some(texcoord_accessor) = primitive.get(&gltf::Semantic::TexCoords(0)) {
            if texcoord_accessor.data_type() == DataType::F32
                && texcoord_accessor.dimensions() == Dimensions::Vec2
            {
                let buffer_view = texcoord_accessor.view().unwrap();
                let buffer_data = &buffers[buffer_view.buffer().index()];
                let start = buffer_view.offset() + texcoord_accessor.offset();
                let stride = buffer_view.stride().unwrap_or(8);

                for i in 0..count {
                    let offset = start + i * stride;
                    let uv_slice = &buffer_data[offset..offset + 8];
                    let u = f32::from_le_bytes([uv_slice[0], uv_slice[1], uv_slice[2], uv_slice[3]]);
                    let v = f32::from_le_bytes([uv_slice[4], uv_slice[5], uv_slice[6], uv_slice[7]]);
                    texcoords.push(u);
                    texcoords.push(v);
                }
            }
        } else {
            // No UVs - use default
            for _ in 0..count {
                texcoords.push(0.0);
                texcoords.push(0.0);
            }
        }

        Ok((vertices, texcoords))
    }

    fn extract_indices(
        primitive: &gltf::Primitive,
        buffers: &[gltf::buffer::Data],
    ) -> Result<Vec<u32>, String> {
        let index_accessor = primitive
            .indices()
            .ok_or("Primitive has no indices")?;

        let buffer_view = index_accessor.view().unwrap();
        let buffer_data = &buffers[buffer_view.buffer().index()];
        let start = buffer_view.offset() + index_accessor.offset();
        let count = index_accessor.count();

        let indices = match index_accessor.data_type() {
            DataType::U16 => (0..count)
                .map(|i| {
                    let offset = start + i * 2;
                    u16::from_le_bytes([buffer_data[offset], buffer_data[offset + 1]]) as u32
                })
                .collect(),
            DataType::U32 => (0..count)
                .map(|i| {
                    let offset = start + i * 4;
                    u32::from_le_bytes([
                        buffer_data[offset],
                        buffer_data[offset + 1],
                        buffer_data[offset + 2],
                        buffer_data[offset + 3],
                    ])
                })
                .collect(),
            _ => return Err("Unsupported index type".to_string()),
        };

        Ok(indices)
    }

    fn extract_material(
        primitive: &gltf::Primitive,
        _document: &gltf::Document,
        texture_gl_ids: &[Option<u32>],
    ) -> Result<GltfMaterial, String> {
        let material = primitive.material();
        let pbr = material.pbr_metallic_roughness();

        // Get base color texture - map by TEXTURE index (not image index!)
        let base_color_texture = pbr
            .base_color_texture()
            .and_then(|info| {
                let texture_index = info.texture().index();
                let gl_id = texture_gl_ids.get(texture_index).and_then(|&id| id);
                web_sys::console::log_1(&format!(
                    "      Material '{}' uses texture {} -> GL ID {:?}",
                    material.name().unwrap_or("unnamed"),
                    texture_index,
                    gl_id
                ).into());
                gl_id
            });

        // Get base color factor
        let base_color_factor = pbr.base_color_factor();

        let mat_name = material.name().map(|s| s.to_string());

        Ok(GltfMaterial {
            base_color_texture,
            name: mat_name,
            base_color_factor,
        })
    }

    unsafe fn upload_texture(img: &gltf::image::Data) -> Option<u32> {
        let mut texture_id = 0;
        GenTextures(1, &mut texture_id);
        
        if texture_id == 0 {
            return None;
        }

        BindTexture(TEXTURE_2D, texture_id);

        let (format, internal_format) = match img.format {
            gltf::image::Format::R8 => (RED, RED),
            gltf::image::Format::R8G8 => (RG, RG),
            gltf::image::Format::R8G8B8 => (RGB, RGB),
            gltf::image::Format::R8G8B8A8 => (RGBA, RGBA),
            _ => {
                web_sys::console::log_1(&format!("⚠️ Unsupported texture format: {:?}", img.format).into());
                return None;
            }
        };

        TexImage2D(
            TEXTURE_2D,
            0,
            internal_format as i32,
            img.width as i32,
            img.height as i32,
            0,
            format,
            UNSIGNED_BYTE,
            img.pixels.as_ptr() as *const _,
        );

        // Use CLAMP_TO_EDGE as default (better for most GLTF models)
        // TODO: Read sampler settings from GLTF and respect them
        TexParameteri(TEXTURE_2D, TEXTURE_MIN_FILTER, LINEAR_MIPMAP_LINEAR as i32);
        TexParameteri(TEXTURE_2D, TEXTURE_MAG_FILTER, LINEAR as i32);
        TexParameteri(TEXTURE_2D, TEXTURE_WRAP_S, CLAMP_TO_EDGE as i32);
        TexParameteri(TEXTURE_2D, TEXTURE_WRAP_T, CLAMP_TO_EDGE as i32);
        GenerateMipmap(TEXTURE_2D);

        Some(texture_id)
    }
}

// ========== GL Buffer and Shader Structures ==========

impl GltfMeshPrimitive {
    /// Create WebGL buffers for this primitive
    pub unsafe fn create_gl_buffers(&self) -> Result<GltfGLBuffers, String> {
        let mut vao = 0;
        let mut vbo = 0;
        let mut uv_vbo = 0;
        let mut ebo = 0;

        // Create VAO
        GenVertexArrays(1, &mut vao);
        BindVertexArray(vao);

        // Position buffer
        GenBuffers(1, &mut vbo);
        BindBuffer(ARRAY_BUFFER, vbo);
        BufferData(
            ARRAY_BUFFER,
            (self.vertices.len() * std::mem::size_of::<f32>()) as isize,
            self.vertices.as_ptr() as *const std::ffi::c_void,
            STATIC_DRAW,
        );
        EnableVertexAttribArray(0);
        VertexAttribPointer(0, 3, FLOAT, FALSE, 12, std::ptr::null());

        // UV buffer
        if !self.texcoords.is_empty() {
            GenBuffers(1, &mut uv_vbo);
            BindBuffer(ARRAY_BUFFER, uv_vbo);
            BufferData(
                ARRAY_BUFFER,
                (self.texcoords.len() * std::mem::size_of::<f32>()) as isize,
                self.texcoords.as_ptr() as *const std::ffi::c_void,
                STATIC_DRAW,
            );
            EnableVertexAttribArray(1);
            VertexAttribPointer(1, 2, FLOAT, FALSE, 8, std::ptr::null());
        }

        // Index buffer
        GenBuffers(1, &mut ebo);
        BindBuffer(ELEMENT_ARRAY_BUFFER, ebo);
        BufferData(
            ELEMENT_ARRAY_BUFFER,
            (self.indices.len() * std::mem::size_of::<u32>()) as isize,
            self.indices.as_ptr() as *const std::ffi::c_void,
            STATIC_DRAW,
        );

        BindVertexArray(0);

        Ok(GltfGLBuffers {
            vao,
            vbo,
            uv_vbo,
            ebo,
            index_count: self.indices.len() as i32,
        })
    }
}

/// WebGL buffer handles for a mesh primitive
pub struct GltfGLBuffers {
    pub vao: GLuint,
    pub vbo: GLuint,
    pub uv_vbo: GLuint,
    pub ebo: GLuint,
    pub index_count: GLint,
}

impl GltfGLBuffers {
    pub unsafe fn cleanup(&self) {
        if self.vao != 0 {
            DeleteVertexArrays(1, &self.vao);
        }
        if self.vbo != 0 {
            DeleteBuffers(1, &self.vbo);
        }
        if self.uv_vbo != 0 {
            DeleteBuffers(1, &self.uv_vbo);
        }
        if self.ebo != 0 {
            DeleteBuffers(1, &self.ebo);
        }
    }

    pub unsafe fn draw(&self) {
        BindVertexArray(self.vao);
        DrawElements(TRIANGLES, self.index_count, UNSIGNED_INT, std::ptr::null());
        BindVertexArray(0);
    }
}

/// Shader program for GLTF rendering
pub struct GltfShaderProgram {
    pub program: GLuint,
    pub mvp_location: GLint,
    pub texture_location: GLint,
    pub has_texture_location: GLint,
    pub base_color_factor_location: GLint,
}

impl GltfShaderProgram {
    pub unsafe fn create_default() -> Result<Self, String> {
        let vertex_src = r#"#version 300 es
precision mediump float;

layout(location = 0) in vec3 a_position;
layout(location = 1) in vec2 a_texcoord;

uniform mat4 u_mvp;

out vec2 v_texcoord;
out vec3 v_color;

void main() {
    gl_Position = u_mvp * vec4(a_position, 1.0);
    v_texcoord = a_texcoord;
    v_color = a_position * 0.5 + 0.5;
}
"#;

        let fragment_src = r#"#version 300 es
precision mediump float;

in vec2 v_texcoord;
in vec3 v_color;
out vec4 FragColor;

uniform sampler2D u_texture;
uniform int u_hasTexture;
uniform vec4 u_baseColorFactor;

void main() {
    vec4 color;
    if (u_hasTexture == 1) {
        color = texture(u_texture, v_texcoord);
    } else {
        color = vec4(v_color, 1.0);
    }
    FragColor = color * u_baseColorFactor;
}
"#;

        // Compile shaders
        let vertex_shader = CreateShader(VERTEX_SHADER);
        let vertex_cstr = std::ffi::CString::new(vertex_src).unwrap();
        ShaderSource(vertex_shader, 1, &vertex_cstr.as_ptr(), std::ptr::null());
        CompileShader(vertex_shader);

        let mut success = 0;
        GetShaderiv(vertex_shader, COMPILE_STATUS, &mut success);
        if success == 0 {
            return Err("Vertex shader failed".to_string());
        }

        let fragment_shader = CreateShader(FRAGMENT_SHADER);
        let fragment_cstr = std::ffi::CString::new(fragment_src).unwrap();
        ShaderSource(fragment_shader, 1, &fragment_cstr.as_ptr(), std::ptr::null());
        CompileShader(fragment_shader);

        GetShaderiv(fragment_shader, COMPILE_STATUS, &mut success);
        if success == 0 {
            DeleteShader(vertex_shader);
            return Err("Fragment shader failed".to_string());
        }

        let program = CreateProgram();
        AttachShader(program, vertex_shader);
        AttachShader(program, fragment_shader);
        LinkProgram(program);

        GetProgramiv(program, LINK_STATUS, &mut success);
        if success == 0 {
            DeleteShader(vertex_shader);
            DeleteShader(fragment_shader);
            return Err("Linking failed".to_string());
        }

        DeleteShader(vertex_shader);
        DeleteShader(fragment_shader);

        let mvp_location = GetUniformLocation(program, std::ffi::CString::new("u_mvp").unwrap().as_ptr());
        let texture_location = GetUniformLocation(program, std::ffi::CString::new("u_texture").unwrap().as_ptr());
        let has_texture_location = GetUniformLocation(program, std::ffi::CString::new("u_hasTexture").unwrap().as_ptr());
        let base_color_factor_location = GetUniformLocation(program, std::ffi::CString::new("u_baseColorFactor").unwrap().as_ptr());

        Ok(GltfShaderProgram {
            program,
            mvp_location,
            texture_location,
            has_texture_location,
            base_color_factor_location,
        })
    }

    pub unsafe fn cleanup(&self) {
        if self.program != 0 {
            DeleteProgram(self.program);
        }
    }
}
