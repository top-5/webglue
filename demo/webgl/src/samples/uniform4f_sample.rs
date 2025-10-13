// Uniform4f Sample - Demonstrates vec4 uniforms for RGBA colors
// Shows animated color cycling on a simple quad

use crate::geometry::BaseFigure;
use crate::gl;
use std::f32::consts::PI;
use std::ffi::CString;

pub struct Uniform4fSample {
    vao: gl::GLuint,
    vbo: gl::GLuint,
    program: gl::GLuint,
    u_color_loc: gl::GLint,
    time: f32,
    initialized: bool,
}

impl Uniform4fSample {
    pub fn new() -> Self {
        Self {
            vao: 0,
            vbo: 0,
            program: 0,
            u_color_loc: -1,
            time: 0.0,
            initialized: false,
        }
    }
}

impl BaseFigure for Uniform4fSample {
    fn init(&mut self) {
        unsafe {
            // Simple quad vertices (position only)
            #[rustfmt::skip]
            let vertices: [f32; 12] = [
                -0.5, -0.5, 0.0,  // Bottom-left
                 0.5, -0.5, 0.0,  // Bottom-right
                 0.5,  0.5, 0.0,  // Top-right
                -0.5,  0.5, 0.0,  // Top-left
            ];

            // Create VAO and VBO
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

            // Position attribute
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
                
                void main() {
                    gl_Position = vec4(position, 1.0);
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
                web_sys::console::error_1(&format!("Uniform4f vertex shader failed: {}", log_str).into());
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
                web_sys::console::error_1(&format!("Uniform4f fragment shader failed: {}", log_str).into());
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
                web_sys::console::error_1(&format!("Uniform4f program linking failed: {}", log_str).into());
            }

            // Clean up shaders
            gl::DeleteShader(vertex_shader);
            gl::DeleteShader(fragment_shader);

            // Get uniform location
            let color_name = b"u_color\0";
            self.u_color_loc = gl::GetUniformLocation(
                self.program,
                color_name.as_ptr() as *const i8,
            );

            self.initialized = true;
            web_sys::console::log_1(&"✅ Uniform4f sample initialized".into());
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

            // Calculate animated RGBA color using Uniform4f
            // Cycle through rainbow colors over 6 seconds
            let hue = (self.time * 0.5) % (2.0 * PI);
            
            // HSV to RGB conversion for smooth rainbow
            let r = (hue.cos() * 0.5 + 0.5).max(0.0).min(1.0);
            let g = ((hue + 2.0 * PI / 3.0).cos() * 0.5 + 0.5).max(0.0).min(1.0);
            let b = ((hue + 4.0 * PI / 3.0).cos() * 0.5 + 0.5).max(0.0).min(1.0);
            
            // Pulse alpha between 0.6 and 1.0
            let alpha = 0.8 + (self.time * 2.0).sin() * 0.2;

            // ⭐ NEW FUNCTION: Uniform4f - Set vec4 uniform (RGBA color)
            gl::Uniform4f(self.u_color_loc, r, g, b, alpha);

            gl::BindVertexArray(self.vao);
            gl::DrawArrays(gl::TRIANGLE_FAN, 0, 4);
            gl::BindVertexArray(0);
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
