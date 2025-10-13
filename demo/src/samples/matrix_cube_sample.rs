// 3D Cube with Matrix Transforms
// Demonstrates UniformMatrix4fv for MVP (Model-View-Projection) pipeline
// Based on gl-rs triangle.rs patterns

use crate::geometry::BaseFigure;
use crate::gl::{self, types::*};
use crate::math::matrix;
use std::ffi::CString;

pub struct MatrixCubeSample {
    vao: GLuint,
    vbo: GLuint,
    ebo: GLuint,
    program: GLuint,
    u_mvp_loc: GLint,
    rotation_x: f32,
    rotation_y: f32,
    rotation_z: f32,
    time: f32,
    initialized: bool,
}

impl MatrixCubeSample {
    pub fn new() -> Self {
        Self {
            vao: 0,
            vbo: 0,
            ebo: 0,
            program: 0,
            u_mvp_loc: -1,
            rotation_x: 0.0,
            rotation_y: 0.0,
            rotation_z: 0.0,
            time: 0.0,
            initialized: false,
        }
    }
}

impl BaseFigure for MatrixCubeSample {
    fn init(&mut self) {
        unsafe {
            // Cube vertices (position + color)
            #[rustfmt::skip]
            let vertices: [f32; 144] = [
                // Front face (red)
                -0.5, -0.5,  0.5,  1.0, 0.0, 0.0,
                 0.5, -0.5,  0.5,  1.0, 0.0, 0.0,
                 0.5,  0.5,  0.5,  1.0, 0.0, 0.0,
                -0.5,  0.5,  0.5,  1.0, 0.0, 0.0,
                
                // Back face (green)
                -0.5, -0.5, -0.5,  0.0, 1.0, 0.0,
                -0.5,  0.5, -0.5,  0.0, 1.0, 0.0,
                 0.5,  0.5, -0.5,  0.0, 1.0, 0.0,
                 0.5, -0.5, -0.5,  0.0, 1.0, 0.0,
                
                // Top face (blue)
                -0.5,  0.5, -0.5,  0.0, 0.0, 1.0,
                -0.5,  0.5,  0.5,  0.0, 0.0, 1.0,
                 0.5,  0.5,  0.5,  0.0, 0.0, 1.0,
                 0.5,  0.5, -0.5,  0.0, 0.0, 1.0,
                
                // Bottom face (yellow)
                -0.5, -0.5, -0.5,  1.0, 1.0, 0.0,
                 0.5, -0.5, -0.5,  1.0, 1.0, 0.0,
                 0.5, -0.5,  0.5,  1.0, 1.0, 0.0,
                -0.5, -0.5,  0.5,  1.0, 1.0, 0.0,
                
                // Right face (magenta)
                 0.5, -0.5, -0.5,  1.0, 0.0, 1.0,
                 0.5,  0.5, -0.5,  1.0, 0.0, 1.0,
                 0.5,  0.5,  0.5,  1.0, 0.0, 1.0,
                 0.5, -0.5,  0.5,  1.0, 0.0, 1.0,
                
                // Left face (cyan)
                -0.5, -0.5, -0.5,  0.0, 1.0, 1.0,
                -0.5, -0.5,  0.5,  0.0, 1.0, 1.0,
                -0.5,  0.5,  0.5,  0.0, 1.0, 1.0,
                -0.5,  0.5, -0.5,  0.0, 1.0, 1.0,
            ];

            #[rustfmt::skip]
            let indices: [u16; 36] = [
                0,  1,  2,   2,  3,  0,  // front
                4,  5,  6,   6,  7,  4,  // back
                8,  9, 10,  10, 11,  8,  // top
                12, 13, 14,  14, 15, 12,  // bottom
                16, 17, 18,  18, 19, 16,  // right
                20, 21, 22,  22, 23, 20,  // left
            ];

            // Create VAO, VBO, EBO
            gl::GenVertexArrays(1, &mut self.vao);
            gl::GenBuffers(1, &mut self.vbo);
            gl::GenBuffers(1, &mut self.ebo);

            gl::BindVertexArray(self.vao);

            // Upload vertex data
            gl::BindBuffer(gl::ARRAY_BUFFER, self.vbo);
            gl::BufferData(
                gl::ARRAY_BUFFER,
                (vertices.len() * std::mem::size_of::<f32>()) as isize,
                vertices.as_ptr() as *const std::ffi::c_void,
                gl::STATIC_DRAW,
            );

            // Upload index data
            gl::BindBuffer(gl::ELEMENT_ARRAY_BUFFER, self.ebo);
            gl::BufferData(
                gl::ELEMENT_ARRAY_BUFFER,
                (indices.len() * std::mem::size_of::<u16>()) as isize,
                indices.as_ptr() as *const std::ffi::c_void,
                gl::STATIC_DRAW,
            );

            // Position attribute (location 0)
            gl::EnableVertexAttribArray(0);
            gl::VertexAttribPointer(
                0,
                3,
                gl::FLOAT,
                gl::FALSE,
                (6 * std::mem::size_of::<f32>()) as i32,
                std::ptr::null(),
            );

            // Color attribute (location 1)
            gl::EnableVertexAttribArray(1);
            gl::VertexAttribPointer(
                1,
                3,
                gl::FLOAT,
                gl::FALSE,
                (6 * std::mem::size_of::<f32>()) as i32,
                (3 * std::mem::size_of::<f32>()) as *const std::ffi::c_void,
            );

            gl::BindVertexArray(0);

            // Create shaders
            let vertex_src = CString::new(r#"#version 300 es
                precision mediump float;
                
                layout(location = 0) in vec3 aPosition;
                layout(location = 1) in vec3 aColor;
                
                uniform mat4 uMVP;
                
                out vec3 vColor;
                
                void main() {
                    vColor = aColor;
                    gl_Position = uMVP * vec4(aPosition, 1.0);
                }
            "#).unwrap();

            let fragment_src = CString::new(r#"#version 300 es
                precision mediump float;
                
                in vec3 vColor;
                out vec4 fragColor;
                
                void main() {
                    fragColor = vec4(vColor, 1.0);
                }
            "#).unwrap();

            // Compile vertex shader
            let vertex_shader = gl::CreateShader(gl::VERTEX_SHADER);
            gl::ShaderSource(vertex_shader, 1, &vertex_src.as_ptr(), std::ptr::null());
            gl::CompileShader(vertex_shader);

            let mut success = 0;
            gl::GetShaderiv(vertex_shader, gl::COMPILE_STATUS, &mut success);
            if success == 0 {
                let mut log_len = 0;
                gl::GetShaderiv(vertex_shader, gl::INFO_LOG_LENGTH, &mut log_len);
                let mut log = vec![0u8; log_len as usize];
                gl::GetShaderInfoLog(vertex_shader, log_len, std::ptr::null_mut(), log.as_mut_ptr() as *mut i8);
                let log_str = String::from_utf8_lossy(&log[..log_len.saturating_sub(1) as usize]);
                web_sys::console::error_1(&format!("Matrix cube vertex shader failed: {}", log_str).into());
            }

            // Compile fragment shader
            let fragment_shader = gl::CreateShader(gl::FRAGMENT_SHADER);
            gl::ShaderSource(fragment_shader, 1, &fragment_src.as_ptr(), std::ptr::null());
            gl::CompileShader(fragment_shader);

            gl::GetShaderiv(fragment_shader, gl::COMPILE_STATUS, &mut success);
            if success == 0 {
                let mut log_len = 0;
                gl::GetShaderiv(fragment_shader, gl::INFO_LOG_LENGTH, &mut log_len);
                let mut log = vec![0u8; log_len as usize];
                gl::GetShaderInfoLog(fragment_shader, log_len, std::ptr::null_mut(), log.as_mut_ptr() as *mut i8);
                let log_str = String::from_utf8_lossy(&log[..log_len.saturating_sub(1) as usize]);
                web_sys::console::error_1(&format!("Matrix cube fragment shader failed: {}", log_str).into());
            }

            // Link program
            self.program = gl::CreateProgram();
            gl::AttachShader(self.program, vertex_shader);
            gl::AttachShader(self.program, fragment_shader);
            gl::LinkProgram(self.program);

            gl::GetProgramiv(self.program, gl::LINK_STATUS, &mut success);
            if success == 0 {
                let mut log_len = 0;
                gl::GetProgramiv(self.program, gl::INFO_LOG_LENGTH, &mut log_len);
                let mut log = vec![0u8; log_len as usize];
                gl::GetProgramInfoLog(self.program, log_len, std::ptr::null_mut(), log.as_mut_ptr() as *mut i8);
                let log_str = String::from_utf8_lossy(&log[..log_len.saturating_sub(1) as usize]);
                web_sys::console::error_1(&format!("Matrix cube program linking failed: {}", log_str).into());
            }

            gl::DeleteShader(vertex_shader);
            gl::DeleteShader(fragment_shader);

            // Get uniform location
            let mvp_name = b"uMVP\0";
            self.u_mvp_loc = gl::GetUniformLocation(
                self.program,
                mvp_name.as_ptr() as *const i8,
            );

            self.initialized = true;
            web_sys::console::log_1(&"✅ Matrix Cube sample initialized (3D MVP pipeline)".into());
        }
    }

    fn update(&mut self, delta_time: f32) {
        self.time += delta_time;
        
        // Smooth rotations
        self.rotation_x += delta_time * 0.7;
        self.rotation_y += delta_time * 1.3;
        self.rotation_z += delta_time * 0.5;
    }

    fn render(&self) {
        if !self.initialized {
            return;
        }

        unsafe {
            gl::UseProgram(self.program);

            // Create Model matrix (rotation)
            let model = {
                let rx = matrix::rotate_x(self.rotation_x);
                let ry = matrix::rotate_y(self.rotation_y);
                let rz = matrix::rotate_z(self.rotation_z);
                let temp = matrix::mat4_multiply(&ry, &rx);
                matrix::mat4_multiply(&rz, &temp)
            };

            // Create View matrix (camera at distance 5)
            let view = matrix::look_at(
                [0.0, 0.0, 5.0],  // eye (camera position)
                [0.0, 0.0, 0.0],  // center (look at origin)
                [0.0, 1.0, 0.0],  // up
            );

            // Create Projection matrix (perspective)
            let projection = matrix::perspective(
                matrix::deg_to_rad(45.0),  // 45° FOV
                800.0 / 600.0,              // aspect ratio (will be set by viewport)
                0.1,                        // near plane
                100.0,                      // far plane
            );

            // Combine matrices: MVP = Projection * View * Model
            let vp = matrix::mat4_multiply(&projection, &view);
            let mvp = matrix::mat4_multiply(&vp, &model);

            // ⭐ NEW FUNCTION: UniformMatrix4fv - Set mat4 uniform
            gl::UniformMatrix4fv(
                self.u_mvp_loc,
                1,           // count (number of matrices)
                gl::FALSE,   // transpose (we're using column-major already)
                mvp.as_ptr(),
            );

            // Draw the cube
            gl::BindVertexArray(self.vao);
            gl::DrawElements(
                gl::TRIANGLES,
                36,  // 6 faces × 2 triangles × 3 vertices
                gl::UNSIGNED_SHORT,
                std::ptr::null(),
            );
            gl::BindVertexArray(0);
        }
    }

    fn cleanup(&mut self) {
        if !self.initialized {
            return;
        }

        unsafe {
            gl::DeleteProgram(self.program);
            gl::DeleteBuffers(1, &self.ebo);
            gl::DeleteBuffers(1, &self.vbo);
            gl::DeleteVertexArrays(1, &self.vao);
        }

        self.initialized = false;
    }
}
