// Rotating cube renderer
// Portable between native and WASM

use crate::gl;
use crate::geometry::BaseFigure;
use std::ffi::CString;

pub struct CubeRenderer {
    vao: gl::GLuint,
    vbo: gl::GLuint,
    ebo: gl::GLuint,
    program: gl::GLuint,
    u_rotation_loc: gl::GLint,
    rotation_x: f32,
    rotation_y: f32,
    rotation_z: f32,
    rotation_speed_x: f32,
    rotation_speed_y: f32,
    rotation_speed_z: f32,
    initialized: bool,
}

impl CubeRenderer {
    pub fn new() -> Self {
        // Aggressive random rotation speeds between 1.5 and 4.0 radians/sec on each axis
        let seed = (js_sys::Date::now() * 1000.0) as u64;
        let mut rng = seed;
        
        // Simple pseudo-random number generator
        let mut random = || -> f32 {
            rng = rng.wrapping_mul(6364136223846793005).wrapping_add(1);
            ((rng >> 32) as f32) / (u32::MAX as f32)
        };
        
        Self {
            vao: 0,
            vbo: 0,
            ebo: 0,
            program: 0,
            u_rotation_loc: -1,
            rotation_x: 0.0,
            rotation_y: 0.0,
            rotation_z: 0.0,
            rotation_speed_x: 1.5 + random() * 2.5,
            rotation_speed_y: 1.5 + random() * 2.5,
            rotation_speed_z: 1.5 + random() * 2.5,
            initialized: false,
        }
    }

    fn create_shader_program(&self) -> gl::GLuint {
        unsafe {
            // Vertex shader
            let vertex_src = CString::new(VERTEX_SHADER_SRC).unwrap();
            let vertex_shader = gl::CreateShader(gl::VERTEX_SHADER);
            gl::ShaderSource(vertex_shader, 1, &vertex_src.as_ptr(), std::ptr::null());
            gl::CompileShader(vertex_shader);

            // Check compilation
            let mut success = 0;
            gl::GetShaderiv(vertex_shader, gl::COMPILE_STATUS, &mut success);
            if success == 0 {
                let mut log_len = 0;
                gl::GetShaderiv(vertex_shader, gl::INFO_LOG_LENGTH, &mut log_len);
                let mut log = vec![0u8; log_len as usize];
                gl::GetShaderInfoLog(vertex_shader, log_len, std::ptr::null_mut(), log.as_mut_ptr() as *mut i8);
                let log_str = String::from_utf8_lossy(&log[..log_len.saturating_sub(1) as usize]);
                #[cfg(target_arch = "wasm32")]
                web_sys::console::error_1(&format!("Vertex shader compilation failed: {}", log_str).into());
            }

            // Fragment shader
            let fragment_src = CString::new(FRAGMENT_SHADER_SRC).unwrap();
            let fragment_shader = gl::CreateShader(gl::FRAGMENT_SHADER);
            gl::ShaderSource(fragment_shader, 1, &fragment_src.as_ptr(), std::ptr::null());
            gl::CompileShader(fragment_shader);

            // Check compilation
            gl::GetShaderiv(fragment_shader, gl::COMPILE_STATUS, &mut success);
            if success == 0 {
                let mut log_len = 0;
                gl::GetShaderiv(fragment_shader, gl::INFO_LOG_LENGTH, &mut log_len);
                let mut log = vec![0u8; log_len as usize];
                gl::GetShaderInfoLog(fragment_shader, log_len, std::ptr::null_mut(), log.as_mut_ptr() as *mut i8);
                let log_str = String::from_utf8_lossy(&log[..log_len.saturating_sub(1) as usize]);
                #[cfg(target_arch = "wasm32")]
                web_sys::console::error_1(&format!("Fragment shader compilation failed: {}", log_str).into());
            }

            // Link program
            let program = gl::CreateProgram();
            gl::AttachShader(program, vertex_shader);
            gl::AttachShader(program, fragment_shader);
            gl::LinkProgram(program);

            // Check linking
            gl::GetProgramiv(program, gl::LINK_STATUS, &mut success);
            if success == 0 {
                let mut log_len = 0;
                gl::GetProgramiv(program, gl::INFO_LOG_LENGTH, &mut log_len);
                let mut log = vec![0u8; log_len as usize];
                gl::GetProgramInfoLog(program, log_len, std::ptr::null_mut(), log.as_mut_ptr() as *mut i8);
                let log_str = String::from_utf8_lossy(&log[..log_len.saturating_sub(1) as usize]);
                #[cfg(target_arch = "wasm32")]
                web_sys::console::error_1(&format!("Program linking failed: {}", log_str).into());
            }

            // Clean up shaders
            gl::DeleteShader(vertex_shader);
            gl::DeleteShader(fragment_shader);

            program
        }
    }
}

impl BaseFigure for CubeRenderer {
    fn init(&mut self) {
        if self.initialized {
            return;
        }

        unsafe {
            // Create buffers
            gl::GenVertexArrays(1, &mut self.vao);
            gl::GenBuffers(1, &mut self.vbo);
            gl::GenBuffers(1, &mut self.ebo);

            #[cfg(target_arch = "wasm32")]
            web_sys::console::log_1(&format!("Created VAO:{} VBO:{} EBO:{}", self.vao, self.vbo, self.ebo).into());

            // Bind VAO
            gl::BindVertexArray(self.vao);

            // Cube vertices (position + color)
            #[rustfmt::skip]
            let vertices: [f32; 144] = [
                // Front face (bright red)
                -0.5, -0.5,  0.5,  1.0, 0.0, 0.0,
                 0.5, -0.5,  0.5,  1.0, 0.0, 0.0,
                 0.5,  0.5,  0.5,  1.0, 0.0, 0.0,
                -0.5,  0.5,  0.5,  1.0, 0.0, 0.0,
                
                // Back face (bright green)
                -0.5, -0.5, -0.5,  0.0, 1.0, 0.0,
                 0.5, -0.5, -0.5,  0.0, 1.0, 0.0,
                 0.5,  0.5, -0.5,  0.0, 1.0, 0.0,
                -0.5,  0.5, -0.5,  0.0, 1.0, 0.0,
                
                // Top face (bright blue)
                -0.5,  0.5, -0.5,  0.0, 0.0, 1.0,
                 0.5,  0.5, -0.5,  0.0, 0.0, 1.0,
                 0.5,  0.5,  0.5,  0.0, 0.0, 1.0,
                -0.5,  0.5,  0.5,  0.0, 0.0, 1.0,
                
                // Bottom face (bright yellow)
                -0.5, -0.5, -0.5,  1.0, 1.0, 0.0,
                 0.5, -0.5, -0.5,  1.0, 1.0, 0.0,
                 0.5, -0.5,  0.5,  1.0, 1.0, 0.0,
                -0.5, -0.5,  0.5,  1.0, 1.0, 0.0,
                
                // Right face (bright magenta)
                 0.5, -0.5, -0.5,  1.0, 0.0, 1.0,
                 0.5, -0.5,  0.5,  1.0, 0.0, 1.0,
                 0.5,  0.5,  0.5,  1.0, 0.0, 1.0,
                 0.5,  0.5, -0.5,  1.0, 0.0, 1.0,
                
                // Left face (bright cyan)
                -0.5, -0.5, -0.5,  0.0, 1.0, 1.0,
                -0.5, -0.5,  0.5,  0.0, 1.0, 1.0,
                -0.5,  0.5,  0.5,  0.0, 1.0, 1.0,
                -0.5,  0.5, -0.5,  0.0, 1.0, 1.0,
            ];

            // Cube indices
            #[rustfmt::skip]
            let indices: [u16; 36] = [
                0,  1,  2,   2,  3,  0,   // Front
                4,  5,  6,   6,  7,  4,   // Back
                8,  9, 10,  10, 11,  8,   // Top
                12, 13, 14,  14, 15, 12,  // Bottom
                16, 17, 18,  18, 19, 16,  // Right
                20, 21, 22,  22, 23, 20,  // Left
            ];

            // Upload vertices
            gl::BindBuffer(gl::ARRAY_BUFFER, self.vbo);
            gl::BufferData(
                gl::ARRAY_BUFFER,
                (vertices.len() * std::mem::size_of::<f32>()) as gl::GLsizeiptr,
                vertices.as_ptr() as *const _,
                gl::STATIC_DRAW,
            );

            // Upload indices
            gl::BindBuffer(gl::ELEMENT_ARRAY_BUFFER, self.ebo);
            gl::BufferData(
                gl::ELEMENT_ARRAY_BUFFER,
                (indices.len() * std::mem::size_of::<u16>()) as gl::GLsizeiptr,
                indices.as_ptr() as *const _,
                gl::STATIC_DRAW,
            );

            // Position attribute
            gl::EnableVertexAttribArray(0);
            gl::VertexAttribPointer(
                0,
                3,
                gl::FLOAT,
                gl::FALSE,
                (6 * std::mem::size_of::<f32>()) as gl::GLsizei,
                std::ptr::null(),
            );

            // Color attribute
            gl::EnableVertexAttribArray(1);
            gl::VertexAttribPointer(
                1,
                3,
                gl::FLOAT,
                gl::FALSE,
                (6 * std::mem::size_of::<f32>()) as gl::GLsizei,
                (3 * std::mem::size_of::<f32>()) as *const _,
            );

            // Create shader program
            self.program = self.create_shader_program();

            // Query uniform location
            let name = CString::new("uRotation").unwrap();
            self.u_rotation_loc = gl::GetUniformLocation(self.program, name.as_ptr());

            // Unbind
            gl::BindVertexArray(0);
        }

        self.initialized = true;
    }

    fn render(&self) {
        if !self.initialized {
            return;
        }

        unsafe {
            gl::UseProgram(self.program);
            // Set rotation angles (radians) - pass as vec3
            gl::Uniform3f(self.u_rotation_loc, self.rotation_x, self.rotation_y, self.rotation_z);
            gl::BindVertexArray(self.vao);
            gl::DrawElements(gl::TRIANGLES, 36, gl::UNSIGNED_SHORT, std::ptr::null());
            gl::BindVertexArray(0);
        }
    }

    fn update(&mut self, delta_time: f32) {
        use std::f32::consts::TAU;
        
        // Update rotations with random speeds
        self.rotation_x += delta_time * self.rotation_speed_x;
        self.rotation_y += delta_time * self.rotation_speed_y;
        self.rotation_z += delta_time * self.rotation_speed_z;
        
        // Keep angles in [0, 2π] range
        if self.rotation_x > TAU { self.rotation_x -= TAU; }
        if self.rotation_y > TAU { self.rotation_y -= TAU; }
        if self.rotation_z > TAU { self.rotation_z -= TAU; }
    }

    fn cleanup(&mut self) {
        if !self.initialized {
            return;
        }

        unsafe {
            gl::DeleteVertexArrays(1, &self.vao);
            gl::DeleteBuffers(1, &self.vbo);
            gl::DeleteBuffers(1, &self.ebo);
            gl::DeleteProgram(self.program);
        }

        self.initialized = false;
    }
}

// Simple shaders for the cube
const VERTEX_SHADER_SRC: &str = r#"#version 300 es
precision mediump float;

layout(location = 0) in vec3 aPosition;
layout(location = 1) in vec3 aColor;

uniform vec3 uRotation;
out vec3 vColor;

mat3 rotX(float a) {
    float c = cos(a);
    float s = sin(a);
    return mat3(
        1.0, 0.0, 0.0,
        0.0, c, -s,
        0.0, s, c
    );
}

mat3 rotY(float a) {
    float c = cos(a);
    float s = sin(a);
    return mat3(
        c, 0.0, s,
        0.0, 1.0, 0.0,
        -s, 0.0, c
    );
}

mat3 rotZ(float a) {
    float c = cos(a);
    float s = sin(a);
    return mat3(
        c, -s, 0.0,
        s, c, 0.0,
        0.0, 0.0, 1.0
    );
}

void main() {
    vColor = aColor;
    // Apply rotations in X, Y, Z order
    vec3 p = rotZ(uRotation.z) * rotY(uRotation.y) * rotX(uRotation.x) * aPosition;
    gl_Position = vec4(p * 0.8, 1.0);
}
"#;

const FRAGMENT_SHADER_SRC: &str = r#"#version 300 es
precision mediump float;

in vec3 vColor;
out vec4 FragColor;

void main() {
    FragColor = vec4(vColor, 1.0);
}
"#;
