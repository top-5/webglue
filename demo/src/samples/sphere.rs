// Sphere geometry renderer
use crate::gl;
use crate::geometry::BaseFigure;
use std::ffi::CString;

pub struct SphereRenderer {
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
    vertex_count: usize,
    initialized: bool,
}

impl SphereRenderer {
    pub fn new() -> Self {
        let seed = (js_sys::Date::now() * 1000.0) as u64;
        let mut rng = seed;
        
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
            vertex_count: 0,
            initialized: false,
        }
    }

    fn generate_sphere(stacks: usize, slices: usize) -> (Vec<f32>, Vec<u16>) {
        let mut vertices = Vec::new();
        let mut indices = Vec::new();

        // Generate vertices
        for stack in 0..=stacks {
            let phi = std::f32::consts::PI * (stack as f32) / (stacks as f32);
            let sin_phi = phi.sin();
            let cos_phi = phi.cos();

            for slice in 0..=slices {
                let theta = 2.0 * std::f32::consts::PI * (slice as f32) / (slices as f32);
                let sin_theta = theta.sin();
                let cos_theta = theta.cos();

                let x = sin_phi * cos_theta;
                let y = cos_phi;
                let z = sin_phi * sin_theta;

                // Position
                vertices.push(x * 0.5);
                vertices.push(y * 0.5);
                vertices.push(z * 0.5);

                // Color based on position
                vertices.push((x + 1.0) * 0.5);
                vertices.push((y + 1.0) * 0.5);
                vertices.push((z + 1.0) * 0.5);
            }
        }

        // Generate indices
        for stack in 0..stacks {
            for slice in 0..slices {
                let first = (stack * (slices + 1) + slice) as u16;
                let second = first + slices as u16 + 1;

                indices.push(first);
                indices.push(second);
                indices.push(first + 1);

                indices.push(second);
                indices.push(second + 1);
                indices.push(first + 1);
            }
        }

        (vertices, indices)
    }

    fn create_shader_program(&self) -> gl::GLuint {
        unsafe {
            let vertex_shader = gl::CreateShader(gl::VERTEX_SHADER);
            let vertex_src = CString::new(VERTEX_SHADER_SRC).unwrap();
            gl::ShaderSource(vertex_shader, 1, &vertex_src.as_ptr(), std::ptr::null());
            gl::CompileShader(vertex_shader);

            let fragment_shader = gl::CreateShader(gl::FRAGMENT_SHADER);
            let fragment_src = CString::new(FRAGMENT_SHADER_SRC).unwrap();
            gl::ShaderSource(fragment_shader, 1, &fragment_src.as_ptr(), std::ptr::null());
            gl::CompileShader(fragment_shader);

            let program = gl::CreateProgram();
            gl::AttachShader(program, vertex_shader);
            gl::AttachShader(program, fragment_shader);
            gl::LinkProgram(program);

            gl::DeleteShader(vertex_shader);
            gl::DeleteShader(fragment_shader);

            program
        }
    }
}

impl BaseFigure for SphereRenderer {
    fn init(&mut self) {
        if self.initialized {
            return;
        }

        let (vertices, indices) = Self::generate_sphere(20, 20);
        self.vertex_count = indices.len();

        unsafe {
            gl::GenVertexArrays(1, &mut self.vao);
            gl::GenBuffers(1, &mut self.vbo);
            gl::GenBuffers(1, &mut self.ebo);

            gl::BindVertexArray(self.vao);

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
            gl::VertexAttribPointer(
                0,
                3,
                gl::FLOAT,
                gl::FALSE as u8,
                (6 * std::mem::size_of::<f32>()) as gl::GLsizei,
                std::ptr::null(),
            );
            gl::EnableVertexAttribArray(0);

            // Color attribute
            gl::VertexAttribPointer(
                1,
                3,
                gl::FLOAT,
                gl::FALSE as u8,
                (6 * std::mem::size_of::<f32>()) as gl::GLsizei,
                (3 * std::mem::size_of::<f32>()) as *const _,
            );
            gl::EnableVertexAttribArray(1);

            self.program = self.create_shader_program();

            let name = CString::new("uRotation").unwrap();
            self.u_rotation_loc = gl::GetUniformLocation(self.program, name.as_ptr());

            gl::BindVertexArray(0);

            self.initialized = true;

            #[cfg(target_arch = "wasm32")]
            web_sys::console::log_1(&"Sphere renderer initialized".into());
        }
    }

    fn render(&self) {
        if !self.initialized {
            return;
        }

        unsafe {
            gl::UseProgram(self.program);
            gl::Uniform3f(self.u_rotation_loc, self.rotation_x, self.rotation_y, self.rotation_z);
            gl::BindVertexArray(self.vao);
            gl::DrawElements(gl::TRIANGLES, self.vertex_count as i32, gl::UNSIGNED_SHORT, std::ptr::null());
            gl::BindVertexArray(0);
        }
    }

    fn update(&mut self, delta_time: f32) {
        use std::f32::consts::TAU;
        
        self.rotation_x += delta_time * self.rotation_speed_x;
        self.rotation_y += delta_time * self.rotation_speed_y;
        self.rotation_z += delta_time * self.rotation_speed_z;
        
        if self.rotation_x > TAU { self.rotation_x -= TAU; }
        if self.rotation_y > TAU { self.rotation_y -= TAU; }
        if self.rotation_z > TAU { self.rotation_z -= TAU; }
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
    vec3 p = rotZ(uRotation.z) * rotY(uRotation.y) * rotX(uRotation.x) * aPosition;
    gl_Position = vec4(p * 0.8, 1.0);
}
"#;

const FRAGMENT_SHADER_SRC: &str = r#"#version 300 es
precision mediump float;

in vec3 vColor;
out vec4 fragColor;

void main() {
    fragColor = vec4(vColor, 1.0);
}
"#;
