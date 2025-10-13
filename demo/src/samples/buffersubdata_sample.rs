// BufferSubData Sample - Demonstrates partial buffer updates
// Shows animated sine wave by updating only vertex Y positions

use crate::geometry::BaseFigure;
use crate::gl;
use std::f32::consts::PI;
use std::ffi::CString;

pub struct BufferSubDataSample {
    vao: gl::GLuint,
    vbo: gl::GLuint,
    program: gl::GLuint,
    vertex_count: i32,
    time: f32,
    initialized: bool,
}

impl BufferSubDataSample {
    pub fn new() -> Self {
        Self {
            vao: 0,
            vbo: 0,
            program: 0,
            vertex_count: 100,
            time: 0.0,
            initialized: false,
        }
    }

    fn generate_wave_vertices(&self, time_offset: f32) -> Vec<f32> {
        let mut vertices = Vec::with_capacity((self.vertex_count * 3) as usize);
        
        for i in 0..self.vertex_count {
            let t = i as f32 / (self.vertex_count - 1) as f32;
            let x = t * 2.0 - 1.0; // Map to [-1, 1]
            
            // Sine wave with time animation
            let y = 0.3 * (x * 3.0 * PI + time_offset).sin();
            let z = 0.0;
            
            vertices.push(x);
            vertices.push(y);
            vertices.push(z);
        }
        
        vertices
    }
}

impl BaseFigure for BufferSubDataSample {
    fn init(&mut self) {
        unsafe {
            // Generate initial wave
            let vertices = self.generate_wave_vertices(0.0);

            gl::GenVertexArrays(1, &mut self.vao);
            gl::GenBuffers(1, &mut self.vbo);

            gl::BindVertexArray(self.vao);
            gl::BindBuffer(gl::ARRAY_BUFFER, self.vbo);
            
            // Initial upload with DYNAMIC_DRAW hint (will be updated frequently)
            gl::BufferData(
                gl::ARRAY_BUFFER,
                (vertices.len() * std::mem::size_of::<f32>()) as isize,
                vertices.as_ptr() as *const std::ffi::c_void,
                gl::DYNAMIC_DRAW,  // Hint: data will change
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
                
                void main() {
                    gl_Position = vec4(position, 1.0);
                }
            "#).unwrap();

            // Fragment shader
            let fragment_src = CString::new(r#"#version 300 es
                precision mediump float;
                out vec4 fragColor;
                
                void main() {
                    fragColor = vec4(0.2, 0.8, 1.0, 1.0);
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
                web_sys::console::error_1(&format!("BufferSubData vertex shader failed: {}", log_str).into());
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
                web_sys::console::error_1(&format!("BufferSubData fragment shader failed: {}", log_str).into());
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
                web_sys::console::error_1(&format!("BufferSubData program linking failed: {}", log_str).into());
            }

            // Clean up shaders
            gl::DeleteShader(vertex_shader);
            gl::DeleteShader(fragment_shader);

            self.initialized = true;
            web_sys::console::log_1(&"✅ BufferSubData sample initialized".into());
            web_sys::console::log_1(&format!("   Animating {} vertices with partial updates", self.vertex_count).into());
        }
    }

    fn update(&mut self, delta_time: f32) {
        if !self.initialized {
            return;
        }

        self.time += delta_time * 2.0; // Speed up animation

        unsafe {
            // Generate new wave positions
            let vertices = self.generate_wave_vertices(self.time);

            gl::BindBuffer(gl::ARRAY_BUFFER, self.vbo);

            // ⭐ NEW FUNCTION: BufferSubData - Update buffer without recreating it
            // This is much faster than BufferData for partial updates
            // Offset = 0, update entire buffer (but could update just a portion)
            gl::BufferSubData(
                gl::ARRAY_BUFFER,
                0,  // offset in bytes
                (vertices.len() * std::mem::size_of::<f32>()) as isize,
                vertices.as_ptr() as *const std::ffi::c_void,
            );

            gl::BindBuffer(gl::ARRAY_BUFFER, 0);
        }
    }

    fn render(&self) {
        if !self.initialized {
            return;
        }

        unsafe {
            gl::UseProgram(self.program);
            gl::BindVertexArray(self.vao);
            
            // Draw as line strip
            gl::DrawArrays(gl::LINE_STRIP, 0, self.vertex_count);
            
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
