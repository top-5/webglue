// BlendFunc Sample - Demonstrates alpha blending with transparency
// Shows multiple overlapping quads with different alpha values

use crate::geometry::BaseFigure;
use crate::gl;
use std::ffi::CString;

pub struct BlendFuncSample {
    vao: gl::GLuint,
    vbo: gl::GLuint,
    program: gl::GLuint,
    u_color_loc: gl::GLint,
    u_offset_loc: gl::GLint,
    time: f32,
    initialized: bool,
}

impl BlendFuncSample {
    pub fn new() -> Self {
        Self {
            vao: 0,
            vbo: 0,
            program: 0,
            u_color_loc: -1,
            u_offset_loc: -1,
            time: 0.0,
            initialized: false,
        }
    }
}

impl BaseFigure for BlendFuncSample {
    fn init(&mut self) {
        unsafe {
            // Quad vertices (will be reused for multiple particles)
            #[rustfmt::skip]
            let vertices: [f32; 12] = [
                -0.15, -0.15, 0.0,
                 0.15, -0.15, 0.0,
                 0.15,  0.15, 0.0,
                -0.15,  0.15, 0.0,
            ];

            gl::GenVertexArrays(1, &mut self.vao);
            gl::GenBuffers(1, &mut self.vbo);

            gl::BindVertexArray(self.vao);
            gl::BindBuffer(gl::ARRAY_BUFFER, self.vbo);
            gl::BufferData(
                gl::ARRAY_BUFFER,
                (vertices.len() * std::mem::size_of::<f32>()) as isize,
                vertices.as_ptr() as *const std::ffi::c_void,
                gl::STATIC_DRAW,
            );

            gl::EnableVertexAttribArray(0);
            gl::VertexAttribPointer(
                0,
                3,
                gl::FLOAT,
                gl::FALSE,
                (3 * std::mem::size_of::<f32>()) as i32,
                std::ptr::null(),
            );

            gl::BindVertexArray(0);

            // Vertex shader
            let vertex_src = CString::new(r#"#version 300 es
                precision mediump float;
                layout(location = 0) in vec3 position;
                uniform vec2 u_offset;
                
                void main() {
                    gl_Position = vec4(position.xy + u_offset, position.z, 1.0);
                }
            "#).unwrap();

            // Fragment shader
            let fragment_src = CString::new(r#"#version 300 es
                precision mediump float;
                uniform vec4 u_color;
                out vec4 fragColor;
                
                void main() {
                    fragColor = u_color;
                }
            "#).unwrap();

            // Compile vertex shader
            let vertex_shader = gl::CreateShader(gl::VERTEX_SHADER);
            gl::ShaderSource(vertex_shader, 1, &vertex_src.as_ptr(), std::ptr::null());
            gl::CompileShader(vertex_shader);

            // Check vertex shader compilation
            let mut success = 0;
            gl::GetShaderiv(vertex_shader, gl::COMPILE_STATUS, &mut success);
            if success == 0 {
                let mut log_len = 0;
                gl::GetShaderiv(vertex_shader, gl::INFO_LOG_LENGTH, &mut log_len);
                let mut log = vec![0u8; log_len as usize];
                gl::GetShaderInfoLog(vertex_shader, log_len, std::ptr::null_mut(), log.as_mut_ptr() as *mut i8);
                let log_str = String::from_utf8_lossy(&log[..log_len.saturating_sub(1) as usize]);
                web_sys::console::error_1(&format!("BlendFunc vertex shader failed: {}", log_str).into());
            }

            // Compile fragment shader
            let fragment_shader = gl::CreateShader(gl::FRAGMENT_SHADER);
            gl::ShaderSource(fragment_shader, 1, &fragment_src.as_ptr(), std::ptr::null());
            gl::CompileShader(fragment_shader);

            // Check fragment shader compilation
            gl::GetShaderiv(fragment_shader, gl::COMPILE_STATUS, &mut success);
            if success == 0 {
                let mut log_len = 0;
                gl::GetShaderiv(fragment_shader, gl::INFO_LOG_LENGTH, &mut log_len);
                let mut log = vec![0u8; log_len as usize];
                gl::GetShaderInfoLog(fragment_shader, log_len, std::ptr::null_mut(), log.as_mut_ptr() as *mut i8);
                let log_str = String::from_utf8_lossy(&log[..log_len.saturating_sub(1) as usize]);
                web_sys::console::error_1(&format!("BlendFunc fragment shader failed: {}", log_str).into());
            }

            // Link program
            self.program = gl::CreateProgram();
            gl::AttachShader(self.program, vertex_shader);
            gl::AttachShader(self.program, fragment_shader);
            gl::LinkProgram(self.program);

            // Check program linking
            gl::GetProgramiv(self.program, gl::LINK_STATUS, &mut success);
            if success == 0 {
                let mut log_len = 0;
                gl::GetProgramiv(self.program, gl::INFO_LOG_LENGTH, &mut log_len);
                let mut log = vec![0u8; log_len as usize];
                gl::GetProgramInfoLog(self.program, log_len, std::ptr::null_mut(), log.as_mut_ptr() as *mut i8);
                let log_str = String::from_utf8_lossy(&log[..log_len.saturating_sub(1) as usize]);
                web_sys::console::error_1(&format!("BlendFunc program linking failed: {}", log_str).into());
            }

            // Clean up shaders
            gl::DeleteShader(vertex_shader);
            gl::DeleteShader(fragment_shader);

            // Get uniform locations
            let color_name = b"u_color\0";
            let offset_name = b"u_offset\0";
            self.u_color_loc = gl::GetUniformLocation(
                self.program,
                color_name.as_ptr() as *const i8,
            );
            self.u_offset_loc = gl::GetUniformLocation(
                self.program,
                offset_name.as_ptr() as *const i8,
            );

            self.initialized = true;
            web_sys::console::log_1(&"✅ BlendFunc sample initialized".into());
        }
    }

    fn update(&mut self, delta_time: f32) {
        self.time += delta_time;
    }

    fn render(&self) {
        if !self.initialized {
            return;
        }

        unsafe {
            gl::UseProgram(self.program);

            // ⭐ NEW FUNCTION: Enable blending
            gl::Enable(gl::BLEND);
            
            // ⭐ NEW FUNCTION: BlendFunc - Standard alpha blending
            // SRC_ALPHA: multiply source color by source alpha
            // ONE_MINUS_SRC_ALPHA: multiply dest color by (1 - source alpha)
            gl::BlendFunc(
                gl::SRC_ALPHA,
                gl::ONE_MINUS_SRC_ALPHA,
            );

            gl::BindVertexArray(self.vao);

            // Draw 5 overlapping quads with different colors and positions
            let particles = [
                (0.0, 0.0, 1.0, 0.0, 0.0, 0.7),     // Red center
                (-0.3, 0.2, 0.0, 1.0, 0.0, 0.6),    // Green top-left
                (0.3, 0.2, 0.0, 0.0, 1.0, 0.6),     // Blue top-right
                (-0.2, -0.3, 1.0, 1.0, 0.0, 0.5),   // Yellow bottom-left
                (0.2, -0.3, 1.0, 0.0, 1.0, 0.5),    // Magenta bottom-right
            ];

            for (i, (x, y, r, g, b, base_alpha)) in particles.iter().enumerate() {
                // Animate alpha based on time and particle index
                let alpha = base_alpha * (0.7 + 0.3 * (self.time + i as f32 * 0.5).sin());
                
                gl::Uniform2f(self.u_offset_loc, *x, *y);
                gl::Uniform4f(self.u_color_loc, *r, *g, *b, alpha);
                
                gl::DrawArrays(gl::TRIANGLE_FAN, 0, 4);
            }

            gl::BindVertexArray(0);
            gl::Disable(gl::BLEND);
        }
    }

    fn cleanup(&mut self) {
        unsafe {
            gl::DeleteVertexArrays(1, &self.vao);
            gl::DeleteBuffers(1, &self.vbo);
            gl::DeleteProgram(self.program);
        }
        self.initialized = false;
    }
}
