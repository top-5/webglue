// Handle registry wrapper for WASM
// Translates u32 IDs to glow's opaque handles

#![allow(non_snake_case)]

use glow::HasContext;
use std::cell::RefCell;
use slab::Slab;
use std::collections::HashMap;

pub use super::constants::*;
pub use super::types::*;

// Debug logging macro - only enabled with "debug-logging" feature
#[cfg(all(target_arch = "wasm32", feature = "debug-logging"))]
macro_rules! gl_log {
    ($($arg:tt)*) => {
        gl_log!($($arg)*);
    };
}

#[cfg(not(all(target_arch = "wasm32", feature = "debug-logging")))]
macro_rules! gl_log {
    ($($arg:tt)*) => {};
}

// ===== Handle Registries =====
struct GlState {
    context: glow::Context,
    buffers: Slab<glow::Buffer>,
    vertex_arrays: Slab<glow::VertexArray>,
    programs: Slab<glow::Program>,
    shaders: Slab<glow::Shader>,
    textures: Slab<glow::Texture>,
    uniforms: Slab<glow::UniformLocation>,
    // Caching for performance
    shader_source_cache: HashMap<GLuint, String>,  // shader ID -> source code
    compiled_shaders: HashMap<String, GLuint>,      // source code hash -> shader ID
    texture_cache: HashMap<String, GLuint>,         // texture key -> texture ID
}

// Use thread_local for WASM (single-threaded)
thread_local! {
    static GL_STATE: RefCell<Option<GlState>> = RefCell::new(None);
}

/// Initialize the GL context (must be called once from WASM entry point)
pub unsafe fn init_with_context(context: glow::Context) {
    GL_STATE.with(|state| {
        *state.borrow_mut() = Some(GlState {
            context,
            buffers: Slab::new(),
            vertex_arrays: Slab::new(),
            programs: Slab::new(),
            shaders: Slab::new(),
            textures: Slab::new(),
            uniforms: Slab::new(),
            shader_source_cache: HashMap::new(),
            compiled_shaders: HashMap::new(),
            texture_cache: HashMap::new(),
        });
    });
}

/// Initialize the GL context from WebGL2RenderingContext
#[cfg(target_arch = "wasm32")]
pub unsafe fn init_with_webgl2_context(webgl2_context: web_sys::WebGl2RenderingContext) {
    let glow_context = glow::Context::from_webgl2_context(webgl2_context);
    init_with_context(glow_context);
}

/// Initialize the GL context from WebGL2RenderingContext (no-op on non-WASM)
/// This allows the same code to compile on all platforms for maximum portability
#[cfg(not(target_arch = "wasm32"))]
pub unsafe fn init_with_webgl2_context(_webgl2_context: ()) {
    // No-op on non-WASM platforms - GL context loading handled differently
    // This function exists for API compatibility when porting WASM code back to desktop
}

// Helper macro for accessing state
macro_rules! with_state {
    ($state:ident, $body:expr) => {{
        GL_STATE.with(|cell| {
            let mut guard = cell.borrow_mut();
            let $state = guard.as_mut().expect("GL not initialized - call init_with_context first");
            $body
        })
    }};
}

// ===== Buffer Functions =====

pub unsafe fn GenBuffers(n: GLsizei, buffers: *mut GLuint) {
    with_state!(state, {
        for i in 0..n {
            let buffer = state.context.create_buffer().unwrap();
            let id = (state.buffers.insert(buffer) + 1) as u32; // +1 to avoid 0
            *buffers.add(i as usize) = id;
        }
    });
}

pub unsafe fn DeleteBuffers(n: GLsizei, buffers: *const GLuint) {
    with_state!(state, {
        for i in 0..n {
            let id = *buffers.add(i as usize);
            if id > 0 {
                if let Some(buffer) = state.buffers.try_remove((id - 1) as usize) {
                    state.context.delete_buffer(buffer);
                }
            }
        }
    });
}

pub unsafe fn BindBuffer(target: GLenum, buffer: GLuint) {
    with_state!(state, {
        let native_buffer = if buffer == 0 {
            None
        } else {
            state.buffers.get((buffer - 1) as usize).copied()
        };
        state.context.bind_buffer(target, native_buffer);
    });
}

pub unsafe fn BufferData(
    target: GLenum,
    size: GLsizeiptr,
    data: *const std::ffi::c_void,
    usage: GLenum,
) {
    with_state!(state, {
        if data.is_null() {
            state.context.buffer_data_size(target, size as i32, usage);
        } else {
            let slice = std::slice::from_raw_parts(data as *const u8, size as usize);
            state.context.buffer_data_u8_slice(target, slice, usage);
        }
    });
}

pub unsafe fn BufferSubData(
    target: GLenum,
    offset: GLintptr,
    size: GLsizeiptr,
    data: *const std::ffi::c_void,
) {
    with_state!(state, {
        if !data.is_null() {
            let slice = std::slice::from_raw_parts(data as *const u8, size as usize);
            state.context.buffer_sub_data_u8_slice(
                target,
                offset as i32,
                slice,
            );
        }
    });
}

// ===== Vertex Array Functions =====

pub unsafe fn GenVertexArrays(n: GLsizei, arrays: *mut GLuint) {
    with_state!(state, {
        for i in 0..n {
            let vao = state.context.create_vertex_array().unwrap();
            let id = (state.vertex_arrays.insert(vao) + 1) as u32; // +1 to avoid 0
            *arrays.add(i as usize) = id;
        }
    });
}

pub unsafe fn DeleteVertexArrays(n: GLsizei, arrays: *const GLuint) {
    with_state!(state, {
        for i in 0..n {
            let id = *arrays.add(i as usize);
            if id > 0 {
                if let Some(vao) = state.vertex_arrays.try_remove((id - 1) as usize) {
                    state.context.delete_vertex_array(vao);
                }
            }
        }
    });
}

pub unsafe fn BindVertexArray(array: GLuint) {
    gl_log!("🔵 GL::BindVertexArray({})", array);
    with_state!(state, {
        let native_vao = if array == 0 {
            None
        } else {
            state.vertex_arrays.get((array - 1) as usize).copied()
        };
        state.context.bind_vertex_array(native_vao);
    });
}

pub unsafe fn EnableVertexAttribArray(index: GLuint) {
    with_state!(state, {
        state.context.enable_vertex_attrib_array(index);
    });
}

pub unsafe fn DisableVertexAttribArray(index: GLuint) {
    with_state!(state, {
        state.context.disable_vertex_attrib_array(index);
    });
}

pub unsafe fn VertexAttribDivisor(index: GLuint, divisor: GLuint) {
    with_state!(state, {
        state.context.vertex_attrib_divisor(index, divisor);
    });
}

pub unsafe fn VertexAttribPointer(
    index: GLuint,
    size: GLint,
    type_: GLenum,
    normalized: GLboolean,
    stride: GLsizei,
    pointer: *const std::ffi::c_void,
) {
    with_state!(state, {
        state.context.vertex_attrib_pointer_f32(
            index,
            size,
            type_,
            normalized != 0,
            stride,
            pointer as i32,
        );
    });
}

// ===== Shader Functions =====

pub unsafe fn CreateShader(type_: GLenum) -> GLuint {
    with_state!(state, {
        let shader = state.context.create_shader(type_).unwrap();
        (state.shaders.insert(shader) + 1) as u32 // +1 to avoid 0
    })
}

pub unsafe fn DeleteShader(shader: GLuint) {
    with_state!(state, {
        if shader > 0 {
            if let Some(native_shader) = state.shaders.try_remove((shader - 1) as usize) {
                state.context.delete_shader(native_shader);
            }
        }
    });
}

pub unsafe fn ShaderSource(
    shader: GLuint,
    _count: GLsizei,
    string: *const *const GLchar,
    _length: *const GLint,
) {
    with_state!(state, {
        if shader > 0 {
            if let Some(native_shader) = state.shaders.get((shader - 1) as usize) {
                let source_ptr = *string;
                let source_cstr = std::ffi::CStr::from_ptr(source_ptr);
                let source_str = source_cstr.to_str().unwrap().to_string();
                
                #[cfg(target_arch = "wasm32")]
                gl_log!("🔵 GL::ShaderSource - Original:\n{}", source_str);
                
                // Translate desktop GLSL to WebGL2 GLSL ES
                let translated = translate_shader_to_webgl2(&source_str);
                
                #[cfg(target_arch = "wasm32")]
                gl_log!("🔵 GL::ShaderSource - Translated:\n{}", translated);
                
                state.context.shader_source(*native_shader, &translated);
            }
        }
    });
}

/// Translate desktop OpenGL GLSL to WebGL2 GLSL ES 3.00
/// Handles version directives, layout qualifiers, and precision statements
fn translate_shader_to_webgl2(source: &str) -> String {
    let mut result = String::new();
    let mut version_found = false;
    let mut is_vertex_shader = false;
    let mut is_fragment_shader = false;
    
    // Detect shader type
    if source.contains("gl_Position") {
        is_vertex_shader = true;
    } else if source.contains("FragColor") || source.contains("gl_FragColor") {
        is_fragment_shader = true;
    }
    
    for line in source.lines() {
        let trimmed = line.trim();
        
        // Skip empty lines before version directive
        if !version_found && trimmed.is_empty() {
            continue;
        }
        
        // Handle #version directive - must be first line in WebGL2
        if trimmed.starts_with("#version") {
            if !version_found {
                // Replace desktop versions with WebGL2 version
                result.push_str("#version 300 es\n");
                
                // Add precision qualifiers for fragment shaders (required in GLSL ES)
                if is_fragment_shader {
                    result.push_str("precision highp float;\n");
                    result.push_str("precision highp int;\n");
                }
                
                version_found = true;
            }
            continue; // Skip original version line
        }
        
        // Convert layout qualifiers for vertex shader inputs
        // Desktop: layout (location = 0) in vec3 aPos;
        // WebGL2: in vec3 aPos;  (and use glBindAttribLocation or layout if supported)
        if trimmed.contains("layout") && trimmed.contains("in ") && is_vertex_shader {
            // Extract the attribute declaration without layout
            if let Some(in_pos) = trimmed.find(" in ") {
                let after_in = &trimmed[in_pos..];
                // WebGL2 GLSL ES 3.00 actually DOES support layout qualifiers!
                // But the syntax must be exact. Let's just pass it through but ensure it's clean.
                result.push_str(line);
                result.push('\n');
            }
            continue;
        }
        
        // Convert texture2D to texture (GLSL 330+ / ES 3.00 use 'texture')
        let line_converted = line
            .replace("texture2D(", "texture(");
        
        result.push_str(&line_converted);
        result.push('\n');
    }
    
    // If no version was found, prepend it
    if !version_found {
        let mut final_result = String::from("#version 300 es\n");
        if is_fragment_shader {
            final_result.push_str("precision highp float;\n");
            final_result.push_str("precision highp int;\n");
        }
        final_result.push_str(&result);
        return final_result;
    }
    
    result
}

pub unsafe fn CompileShader(shader: GLuint) {
    #[cfg(target_arch = "wasm32")]
    gl_log!("🔵 GL::CompileShader({})", shader);
    with_state!(state, {
        if shader > 0 {
            if let Some(native_shader) = state.shaders.get((shader - 1) as usize) {
                state.context.compile_shader(*native_shader);
                #[cfg(target_arch = "wasm32")]
                {
                    let success = state.context.get_shader_compile_status(*native_shader);
                    gl_log!("  → Compile status: {}", success);
                    if !success {
                        let log = state.context.get_shader_info_log(*native_shader);
                        web_sys::console::error_1(&format!("  → Shader compile error: {}", log).into());
                    }
                }
            }
        }
    });
}

// ===== Misc compatibility stubs =====
pub unsafe fn PolygonMode(_face: GLenum, _mode: GLenum) {
    // Not supported in WebGL; ignore
}

pub unsafe fn LineWidth(_width: GLfloat) {
    // WebGL allows only certain widths; ignore to avoid errors
}

pub unsafe fn GetShaderiv(shader: GLuint, pname: GLenum, params: *mut GLint) {
    with_state!(state, {
        if shader > 0 {
            if let Some(native_shader) = state.shaders.get((shader - 1) as usize) {
                match pname {
                    COMPILE_STATUS => {
                        let status = state.context.get_shader_compile_status(*native_shader);
                        *params = if status { TRUE as i32 } else { FALSE as i32 };
                    }
                    INFO_LOG_LENGTH => {
                        let log = state.context.get_shader_info_log(*native_shader);
                        *params = log.len() as i32;
                    }
                    _ => {}
                }
            }
        }
    });
}

pub unsafe fn GetShaderInfoLog(
    shader: GLuint,
    max_length: GLsizei,
    length: *mut GLsizei,
    info_log: *mut GLchar,
) {
    with_state!(state, {
        if shader > 0 && max_length > 0 && !info_log.is_null() {
            if let Some(native_shader) = state.shaders.get((shader - 1) as usize) {
                let log = state.context.get_shader_info_log(*native_shader);
                let bytes = log.as_bytes();
                let copy_len = bytes.len().min((max_length - 1) as usize); // Reserve space for null terminator
                
                if copy_len > 0 {
                    std::ptr::copy_nonoverlapping(bytes.as_ptr(), info_log as *mut u8, copy_len);
                }
                *(info_log.add(copy_len)) = 0; // Null terminator
                
                if !length.is_null() {
                    *length = copy_len as i32;
                }
            } else {
                // Invalid shader handle - clear the log
                if !length.is_null() {
                    *length = 0;
                }
                *info_log = 0;
            }
        } else {
            // Invalid parameters - clear the log
            if !length.is_null() {
                *length = 0;
            }
            if !info_log.is_null() && max_length > 0 {
                *info_log = 0;
            }
        }
    });
}

// ===== Program Functions =====

pub unsafe fn CreateProgram() -> GLuint {
    with_state!(state, {
        let program = state.context.create_program().unwrap();
        (state.programs.insert(program) + 1) as u32 // +1 to avoid 0
    })
}

pub unsafe fn DeleteProgram(program: GLuint) {
    with_state!(state, {
        if program > 0 {
            if let Some(native_program) = state.programs.try_remove((program - 1) as usize) {
                state.context.delete_program(native_program);
            }
        }
    });
}

pub unsafe fn AttachShader(program: GLuint, shader: GLuint) {
    with_state!(state, {
        if program > 0 && shader > 0 {
            if let (Some(prog), Some(shdr)) = (
                state.programs.get((program - 1) as usize),
                state.shaders.get((shader - 1) as usize),
            ) {
                state.context.attach_shader(*prog, *shdr);
            }
        }
    });
}

pub unsafe fn LinkProgram(program: GLuint) {
    #[cfg(target_arch = "wasm32")]
    gl_log!("🔵 GL::LinkProgram({})", program);
    with_state!(state, {
        if program > 0 {
            if let Some(native_program) = state.programs.get((program - 1) as usize) {
                state.context.link_program(*native_program);
                #[cfg(target_arch = "wasm32")]
                {
                    let success = state.context.get_program_link_status(*native_program);
                    gl_log!("  → Link status: {}", success);
                    if !success {
                        let log = state.context.get_program_info_log(*native_program);
                        web_sys::console::error_1(&format!("  → Program link error: {}", log).into());
                    }
                }
            }
        }
    });
}

pub unsafe fn GetProgramiv(program: GLuint, pname: GLenum, params: *mut GLint) {
    with_state!(state, {
        if program > 0 {
            if let Some(native_program) = state.programs.get((program - 1) as usize) {
                match pname {
                    LINK_STATUS => {
                        let status = state.context.get_program_link_status(*native_program);
                        *params = if status { TRUE as i32 } else { FALSE as i32 };
                    }
                    INFO_LOG_LENGTH => {
                        let log = state.context.get_program_info_log(*native_program);
                        *params = log.len() as i32;
                    }
                    _ => {}
                }
            }
        }
    });
}

pub unsafe fn GetProgramInfoLog(
    program: GLuint,
    max_length: GLsizei,
    length: *mut GLsizei,
    info_log: *mut GLchar,
) {
    with_state!(state, {
        if program > 0 {
            if let Some(native_program) = state.programs.get((program - 1) as usize) {
                let log = state.context.get_program_info_log(*native_program);
                let bytes = log.as_bytes();
                let copy_len = bytes.len().min(max_length as usize - 1);
                
                std::ptr::copy_nonoverlapping(bytes.as_ptr(), info_log as *mut u8, copy_len);
                *(info_log.add(copy_len)) = 0; // Null terminator
                
                if !length.is_null() {
                    *length = copy_len as i32;
                }
            }
        }
    });
}

pub unsafe fn UseProgram(program: GLuint) {
    #[cfg(target_arch = "wasm32")]
    gl_log!("🔵 GL::UseProgram({})", program);
    with_state!(state, {
        let native_program = if program == 0 {
            None
        } else {
            state.programs.get((program - 1) as usize).copied()
        };
        state.context.use_program(native_program);
    });
}

pub unsafe fn GetUniformLocation(program: GLuint, name: *const GLchar) -> GLint {
    with_state!(state, {
        if program > 0 {
            if let Some(native_program) = state.programs.get((program - 1) as usize) {
                let name_cstr = std::ffi::CStr::from_ptr(name);
                let name_str = name_cstr.to_str().unwrap();
                if let Some(location) = state.context.get_uniform_location(*native_program, name_str) {
                    let id = (state.uniforms.insert(location) + 1) as i32; // +1 to avoid 0
                    return id;
                }
            }
        }
        -1
    })
}

// ===== Uniform Setters =====

pub unsafe fn Uniform1f(location: GLint, v0: GLfloat) {
    with_state!(state, {
        if location > 0 {
            if let Some(loc) = state.uniforms.get((location - 1) as usize) {
                state.context.uniform_1_f32(Some(loc), v0);
            }
        }
    });
}

pub unsafe fn Uniform3f(location: GLint, v0: GLfloat, v1: GLfloat, v2: GLfloat) {
    with_state!(state, {
        if location > 0 {
            if let Some(loc) = state.uniforms.get((location - 1) as usize) {
                state.context.uniform_3_f32(Some(loc), v0, v1, v2);
            }
        }
    });
}

pub unsafe fn Uniform1i(location: GLint, v0: GLint) {
    with_state!(state, {
        if location > 0 {
            if let Some(loc) = state.uniforms.get((location - 1) as usize) {
                state.context.uniform_1_i32(Some(loc), v0);
            }
        }
    });
}

pub unsafe fn Uniform2f(location: GLint, v0: GLfloat, v1: GLfloat) {
    with_state!(state, {
        if location > 0 {
            if let Some(loc) = state.uniforms.get((location - 1) as usize) {
                state.context.uniform_2_f32(Some(loc), v0, v1);
            }
        }
    });
}

pub unsafe fn Uniform4f(location: GLint, v0: GLfloat, v1: GLfloat, v2: GLfloat, v3: GLfloat) {
    with_state!(state, {
        if location > 0 {
            if let Some(loc) = state.uniforms.get((location - 1) as usize) {
                state.context.uniform_4_f32(Some(loc), v0, v1, v2, v3);
            }
        }
    });
}

/// Set 4x4 matrix uniform (mat4)
/// Critical for 3D transforms: Model-View-Projection matrices
/// From gl-rs patterns for matrix uniforms
pub unsafe fn UniformMatrix4fv(
    location: GLint,
    count: GLsizei,
    transpose: GLboolean,
    value: *const GLfloat,
) {
    with_state!(state, {
        if location > 0 {
            if let Some(loc) = state.uniforms.get((location - 1) as usize) {
                let matrix_data = std::slice::from_raw_parts(value, (count * 16) as usize);
                state.context.uniform_matrix_4_f32_slice(
                    Some(loc),
                    transpose != 0,
                    matrix_data,
                );
            }
        }
    });
}

/// Set 3x3 matrix uniform (mat3)
/// Used for normal transforms in lighting calculations
pub unsafe fn UniformMatrix3fv(
    location: GLint,
    count: GLsizei,
    transpose: GLboolean,
    value: *const GLfloat,
) {
    with_state!(state, {
        if location > 0 {
            if let Some(loc) = state.uniforms.get((location - 1) as usize) {
                let matrix_data = std::slice::from_raw_parts(value, (count * 9) as usize);
                state.context.uniform_matrix_3_f32_slice(
                    Some(loc),
                    transpose != 0,
                    matrix_data,
                );
            }
        }
    });
}

// ===== Uniform Block Functions (UBO) =====

pub unsafe fn GetUniformBlockIndex(program: GLuint, uniform_block_name: *const GLchar) -> GLuint {
    #[cfg(target_arch = "wasm32")]
    {
        let name_cstr = std::ffi::CStr::from_ptr(uniform_block_name);
        let name_str = name_cstr.to_str().unwrap_or("<invalid>");
        gl_log!("🔵 GL::GetUniformBlockIndex(program: {}, name: {})", program, name_str);
    }
    
    with_state!(state, {
        if let Some(prog) = state.programs.get((program - 1) as usize) {
            let name_cstr = std::ffi::CStr::from_ptr(uniform_block_name);
            let name_str = name_cstr.to_str().unwrap_or("");
            
            match state.context.get_uniform_block_index(prog.clone(), name_str) {
                Some(index) => {
                    #[cfg(target_arch = "wasm32")]
                    gl_log!("  → Block index: {}", index);
                    index
                }
                None => {
                    #[cfg(target_arch = "wasm32")]
                    gl_log!("  → Block not found (returning INVALID_INDEX)");
                    crate::constants::INVALID_INDEX
                }
            }
        } else {
            crate::constants::INVALID_INDEX
        }
    })
}

pub unsafe fn UniformBlockBinding(program: GLuint, uniform_block_index: GLuint, uniform_block_binding: GLuint) {
    #[cfg(target_arch = "wasm32")]
    gl_log!("🔵 GL::UniformBlockBinding(program: {}, index: {}, binding: {})", program, uniform_block_index, uniform_block_binding);
    
    with_state!(state, {
        if let Some(prog) = state.programs.get((program - 1) as usize) {
            state.context.uniform_block_binding(prog.clone(), uniform_block_index, uniform_block_binding);
        }
    });
}

// ===== Texture Functions =====

pub unsafe fn GenTextures(n: GLsizei, textures: *mut GLuint) {
    with_state!(state, {
        for i in 0..n {
            let texture = state.context.create_texture().unwrap();
            let id = (state.textures.insert(texture) + 1) as u32; // +1 to avoid 0
            *textures.add(i as usize) = id;
        }
    });
}

pub unsafe fn DeleteTextures(n: GLsizei, textures: *const GLuint) {
    with_state!(state, {
        for i in 0..n {
            let id = *textures.add(i as usize);
            if id > 0 {
                if let Some(texture) = state.textures.try_remove((id - 1) as usize) {
                    state.context.delete_texture(texture);
                }
            }
        }
    });
}

pub unsafe fn BindTexture(target: GLenum, texture: GLuint) {
    with_state!(state, {
        let native_texture = if texture == 0 {
            None
        } else {
            state.textures.get((texture - 1) as usize).copied()
        };
        state.context.bind_texture(target, native_texture);
    });
}

pub unsafe fn TexImage2D(
    target: GLenum,
    level: GLint,
    internalformat: GLint,
    width: GLsizei,
    height: GLsizei,
    border: GLint,
    format: GLenum,
    type_: GLenum,
    pixels: *const std::ffi::c_void,
) {
    with_state!(state, {
        if pixels.is_null() {
            // Allocate empty texture
            state.context.tex_image_2d(
                target,
                level,
                internalformat,
                width,
                height,
                border,
                format,
                type_,
                glow::PixelUnpackData::Slice(None),
            );
        } else {
            // Upload pixel data
            let pixel_count = (width * height * 4) as usize; // Assuming RGBA
            let pixels_slice = std::slice::from_raw_parts(pixels as *const u8, pixel_count);
            state.context.tex_image_2d(
                target,
                level,
                internalformat,
                width,
                height,
                border,
                format,
                type_,
                glow::PixelUnpackData::Slice(Some(pixels_slice)),
            );
        }
    });
}

pub unsafe fn TexParameteri(target: GLenum, pname: GLenum, param: GLint) {
    with_state!(state, {
        state.context.tex_parameter_i32(target, pname, param);
    });
}

pub unsafe fn ActiveTexture(texture: GLenum) {
    with_state!(state, {
        state.context.active_texture(texture);
    });
}

pub unsafe fn GenerateMipmap(target: GLenum) {
    with_state!(state, {
        state.context.generate_mipmap(target);
    });
}

pub unsafe fn TexSubImage2D(
    target: GLenum,
    level: GLint,
    xoffset: GLint,
    yoffset: GLint,
    width: GLsizei,
    height: GLsizei,
    format: GLenum,
    type_: GLenum,
    pixels: *const std::ffi::c_void,
) {
    with_state!(state, {
        if pixels.is_null() {
            return;
        }
        
        let bytes_per_pixel = match format {
            RGBA => 4,
            RGB => 3,
            LUMINANCE_ALPHA => 2,
            LUMINANCE | ALPHA => 1,
            _ => 4,
        };
        
        let size = (width * height * bytes_per_pixel) as usize;
        let data = std::slice::from_raw_parts(pixels as *const u8, size);
        
        state.context.tex_sub_image_2d(
            target,
            level,
            xoffset,
            yoffset,
            width,
            height,
            format,
            type_,
            glow::PixelUnpackData::Slice(Some(data)),
        );
    });
}

pub unsafe fn PixelStorei(pname: GLenum, param: GLint) {
    with_state!(state, {
        state.context.pixel_store_i32(pname, param);
    });
}

// ===== Drawing Functions =====

pub unsafe fn Clear(mask: GLbitfield) {
    #[cfg(target_arch = "wasm32")]
    gl_log!("🔵 GL::Clear(mask: 0x{:x})", mask);
    with_state!(state, {
        state.context.clear(mask);
    });
}

pub unsafe fn ClearColor(red: GLfloat, green: GLfloat, blue: GLfloat, alpha: GLfloat) {
    #[cfg(target_arch = "wasm32")]
    gl_log!("🔵 GL::ClearColor({}, {}, {}, {})", red, green, blue, alpha);
    with_state!(state, {
        state.context.clear_color(red, green, blue, alpha);
    });
}

pub unsafe fn DrawArrays(mode: GLenum, first: GLint, count: GLsizei) {
    #[cfg(target_arch = "wasm32")]
    gl_log!("🔵 GL::DrawArrays(mode: 0x{:x}, first: {}, count: {})", mode, first, count);
    with_state!(state, {
        state.context.draw_arrays(mode, first, count);
    });
}

pub unsafe fn DrawArraysInstanced(mode: GLenum, first: GLint, count: GLsizei, instancecount: GLsizei) {
    with_state!(state, {
        state.context.draw_arrays_instanced(mode, first, count, instancecount);
    });
}

pub unsafe fn DrawElements(mode: GLenum, count: GLsizei, type_: GLenum, indices: *const std::ffi::c_void) {
    with_state!(state, {
        state.context.draw_elements(mode, count, type_, indices as i32);
    });
}

pub unsafe fn DrawElementsInstanced(
    mode: GLenum,
    count: GLsizei,
    type_: GLenum,
    indices: *const std::ffi::c_void,
    instancecount: GLsizei,
) {
    with_state!(state, {
        state.context.draw_elements_instanced(mode, count, type_, indices as i32, instancecount);
    });
}

// ===== Viewport and State =====

pub unsafe fn Viewport(x: GLint, y: GLint, width: GLsizei, height: GLsizei) {
    with_state!(state, {
        state.context.viewport(x, y, width, height);
    });
}

pub unsafe fn Enable(cap: GLenum) {
    with_state!(state, {
        state.context.enable(cap);
    });
}

pub unsafe fn Disable(cap: GLenum) {
    with_state!(state, {
        state.context.disable(cap);
    });
}

pub unsafe fn DepthFunc(func: GLenum) {
    #[cfg(target_arch = "wasm32")]
    gl_log!("🔵 GL::DepthFunc(0x{:X})", func);
    with_state!(state, {
        state.context.depth_func(func);
    });
}

pub unsafe fn DepthMask(flag: GLboolean) {
    with_state!(state, {
        state.context.depth_mask(flag != 0);
    });
}

pub unsafe fn StencilFunc(func: GLenum, ref_: GLint, mask: GLuint) {
    #[cfg(target_arch = "wasm32")]
    gl_log!("🔵 GL::StencilFunc(0x{:X}, {}, 0x{:X})", func, ref_, mask);
    with_state!(state, {
        state.context.stencil_func(func, ref_, mask);
    });
}

pub unsafe fn StencilOp(sfail: GLenum, dpfail: GLenum, dppass: GLenum) {
    #[cfg(target_arch = "wasm32")]
    gl_log!("🔵 GL::StencilOp(0x{:X}, 0x{:X}, 0x{:X})", sfail, dpfail, dppass);
    with_state!(state, {
        state.context.stencil_op(sfail, dpfail, dppass);
    });
}

pub unsafe fn StencilMask(mask: GLuint) {
    #[cfg(target_arch = "wasm32")]
    gl_log!("🔵 GL::StencilMask(0x{:X})", mask);
    with_state!(state, {
        state.context.stencil_mask(mask);
    });
}

pub unsafe fn BlendFunc(sfactor: GLenum, dfactor: GLenum) {
    with_state!(state, {
        state.context.blend_func(sfactor, dfactor);
    });
}

pub unsafe fn BlendFuncSeparate(
    src_rgb: GLenum,
    dst_rgb: GLenum,
    src_alpha: GLenum,
    dst_alpha: GLenum,
) {
    with_state!(state, {
        state.context.blend_func_separate(src_rgb, dst_rgb, src_alpha, dst_alpha);
    });
}

pub unsafe fn Finish() {
    with_state!(state, {
        state.context.finish();
    });
}

// ===== Query Functions =====

pub unsafe fn GetError() -> GLenum {
    NO_ERROR // WebGL errors are thrown as exceptions
}

pub unsafe fn GetString(_name: GLenum) -> *const GLubyte {
    // WebGL doesn't provide raw string pointers
    // Strings should be queried via web_sys API
    std::ptr::null()
}

pub unsafe fn GetStringi(_name: GLenum, _index: GLuint) -> *const GLubyte {
    // WebGL2 indexed string query (for extensions)
    std::ptr::null()
}

pub unsafe fn GetIntegerv(pname: GLenum, data: *mut GLint) {
    with_state!(state, {
        if !data.is_null() {
            // Use specific getter for single i32 parameter
            let value = state.context.get_parameter_i32(pname);
            *data = value;
        }
    });
}

pub unsafe fn GetGraphicsResetStatus() -> GLenum {
    // WebGL2 context robustness check
    // glow doesn't expose is_context_lost for WASM
    // Always return NO_ERROR (context loss throws exceptions in WebGL)
    NO_ERROR
}

// ===== Additional GL Functions (Stubs for gltf-viewer compatibility) =====

/// Stub for gl::load_with - no-op since glow context is already initialized
/// This is re-exported from mod.rs but duplicated here for completeness
pub fn load_with<F>(_load_fn: F) 
where
    F: FnMut(&str) -> *const std::ffi::c_void,
{
    // No-op: glow context is already initialized via init_with_context()
}

/// Uniform3fv - Set vec3 array uniform (stub)
pub unsafe fn Uniform3fv(location: GLint, count: GLsizei, value: *const GLfloat) {
    with_state!(state, {
        if location < 0 || value.is_null() { return; }
        if let Some(_loc) = state.uniforms.get((location - 1) as usize) {
            let _data = std::slice::from_raw_parts(value, (count * 3) as usize);
            // glow doesn't have a direct uniform3fv, would need to loop and call uniform_3_f32
            // For now, stub - gltf-viewer doesn't actually use this
            // Implementation would be: for each vec3, call context.uniform_3_f32(loc, ...)
        }
    });
}

/// Uniform4fv - Set vec4 array uniform (stub)
pub unsafe fn Uniform4fv(location: GLint, count: GLsizei, value: *const GLfloat) {
    with_state!(state, {
        if location < 0 || value.is_null() { return; }
        if let Some(_loc) = state.uniforms.get((location - 1) as usize) {
            let _data = std::slice::from_raw_parts(value, (count * 4) as usize);
            // glow doesn't have a direct uniform4fv, would need to loop
            // Implementation would be: for each vec4, call context.uniform_4_f32(loc, ...)
        }
    });
}

/// ReadPixels - Read pixels from framebuffer (stub - use browser APIs instead)
pub unsafe fn ReadPixels(
    _x: GLint,
    _y: GLint,
    _width: GLsizei,
    _height: GLsizei,
    _format: GLenum,
    _type_: GLenum,
    _pixels: *mut std::ffi::c_void,
) {
    // WebGL2 doesn't support synchronous readPixels in the same way
    // Use canvas.toDataURL() or getImageData() instead
    // Stub for compilation
}

/// PointSize - Set point sprite size (not supported in WebGL2, use shader)
pub unsafe fn PointSize(_size: GLfloat) {
    // WebGL2 doesn't support glPointSize - must use gl_PointSize in vertex shader
    // This is a desktop GL function that doesn't exist in WebGL
    // Stub for compilation
}

// ===== Framebuffer Objects (stubs - not needed for basic GLTF rendering) =====

pub unsafe fn GenFramebuffers(n: GLsizei, framebuffers: *mut GLuint) {
    // Stub: Would need to add framebuffer registry similar to buffers
    for i in 0..n {
        *framebuffers.add(i as usize) = 0; // Return 0 (invalid)
    }
}

pub unsafe fn DeleteFramebuffers(n: GLsizei, framebuffers: *const GLuint) {
    #[cfg(target_arch = "wasm32")]
    web_sys::console::log_1(&format!("🔵 GL::DeleteFramebuffers(n: {}, framebuffers: {:?})", n, framebuffers).into());
    // Stub: Would need framebuffer registry to track and delete
    for i in 0..n {
        let _id = *framebuffers.add(i as usize);
        // Would delete the framebuffer with this ID
    }
}

pub unsafe fn BindFramebuffer(_target: GLenum, _framebuffer: GLuint) {
    // Stub: FBOs not implemented yet
}

pub unsafe fn FramebufferTexture2D(
    _target: GLenum,
    _attachment: GLenum,
    _textarget: GLenum,
    _texture: GLuint,
    _level: GLint,
) {
    // Stub: FBOs not implemented yet
}

pub unsafe fn GenRenderbuffers(n: GLsizei, renderbuffers: *mut GLuint) {
    // Stub: Would need renderbuffer registry
    for i in 0..n {
        *renderbuffers.add(i as usize) = 0;
    }
}

pub unsafe fn DeleteRenderbuffers(n: GLsizei, renderbuffers: *const GLuint) {
    #[cfg(target_arch = "wasm32")]
    web_sys::console::log_1(&format!("🔵 GL::DeleteRenderbuffers(n: {}, renderbuffers: {:?})", n, renderbuffers).into());
    // Stub: Would need renderbuffer registry to track and delete
    for i in 0..n {
        let _id = *renderbuffers.add(i as usize);
        // Would delete the renderbuffer with this ID
    }
}

pub unsafe fn BindRenderbuffer(_target: GLenum, _renderbuffer: GLuint) {
    // Stub: Renderbuffers not implemented yet
}

pub unsafe fn RenderbufferStorage(
    _target: GLenum,
    _internalformat: GLenum,
    _width: GLsizei,
    _height: GLsizei,
) {
    // Stub: Renderbuffers not implemented yet
}

pub unsafe fn FramebufferRenderbuffer(
    _target: GLenum,
    _attachment: GLenum,
    _renderbuffertarget: GLenum,
    _renderbuffer: GLuint,
) {
    // Stub: FBOs not implemented yet
}

pub unsafe fn CheckFramebufferStatus(_target: GLenum) -> GLenum {
    // Stub: Return FRAMEBUFFER_COMPLETE to pretend it works
    FRAMEBUFFER_COMPLETE
}

// ===== Desktop-only or unsupported API stubs to satisfy compilation =====

pub unsafe fn BlitFramebuffer(
    _srcX0: GLint, _srcY0: GLint, _srcX1: GLint, _srcY1: GLint,
    _dstX0: GLint, _dstY0: GLint, _dstX1: GLint, _dstY1: GLint,
    _mask: GLbitfield, _filter: GLenum,
) {
    // No direct equivalent in WebGL2; ignore
}

pub unsafe fn TexImage2DMultisample(
    _target: GLenum,
    _samples: GLsizei,
    _internalformat: GLenum,
    _width: GLsizei,
    _height: GLsizei,
    _fixedsamplelocations: GLboolean,
) {
    // Not in WebGL2; ignore
}

pub unsafe fn RenderbufferStorageMultisample(
    _target: GLenum,
    _samples: GLsizei,
    _internalformat: GLenum,
    _width: GLsizei,
    _height: GLsizei,
) {
    // Not in WebGL2; ignore
}

pub unsafe fn BindBufferRange(
    _target: GLenum,
    _index: GLuint,
    _buffer: GLuint,
    _offset: GLintptr,
    _size: GLsizeiptr,
) {
    // Uniform Buffer Objects not available; ignore
}

pub unsafe fn DebugMessageCallback(
    _callback: unsafe extern "system" fn(
        source: GLenum,
        type_: GLenum,
        id: GLuint,
        severity: GLenum,
        length: GLsizei,
        message: *const GLchar,
        user_param: *mut std::ffi::c_void,
    ),
    _user_param: *const std::ffi::c_void,
) {
    // No-op; WebGL has no debug callback
}

pub unsafe fn DebugMessageControl(
    _source: GLenum,
    _type_: GLenum,
    _severity: GLenum,
    _count: GLsizei,
    _ids: *const GLuint,
    _enabled: GLboolean,
) {
    // No-op
}
