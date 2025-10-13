// Textured sphere renderer with Earth texture from URL
use crate::gl;
use crate::geometry::BaseFigure;
use std::ffi::CString;
use wasm_bindgen::prelude::*;
use wasm_bindgen::JsCast;
use web_sys::HtmlImageElement;
use std::rc::Rc;
use std::cell::RefCell;

pub struct TexturedSphereRenderer {
    vao: gl::GLuint,
    vbo: gl::GLuint,
    ebo: gl::GLuint,
    program: gl::GLuint,
    texture: gl::GLuint,
    u_rotation_loc: gl::GLint,
    rotation_x: f32,
    rotation_y: f32,
    rotation_z: f32,
    rotation_speed_x: f32,
    rotation_speed_y: f32,
    rotation_speed_z: f32,
    vertex_count: usize,
    initialized: bool,
    texture_loaded: bool,
}

impl TexturedSphereRenderer {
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
            texture: 0,
            u_rotation_loc: -1,
            rotation_x: 0.0,
            rotation_y: 0.0,
            rotation_z: 0.0,
            rotation_speed_x: 0.3 + random() * 0.4,
            rotation_speed_y: 0.5 + random() * 0.5,
            rotation_speed_z: 0.2 + random() * 0.3,
            vertex_count: 0,
            initialized: false,
            texture_loaded: false,
        }
    }

    fn generate_sphere(stacks: usize, slices: usize) -> (Vec<f32>, Vec<u16>) {
        let mut vertices = Vec::new();
        let mut indices = Vec::new();

        // Generate vertices with UV coordinates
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

                // UV coordinates
                let u = (slice as f32) / (slices as f32);
                let v = (stack as f32) / (stacks as f32);
                vertices.push(u);
                vertices.push(v);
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

    fn create_placeholder_texture(&mut self) {
        unsafe {
            gl::GenTextures(1, &mut self.texture);
            gl::BindTexture(gl::TEXTURE_2D, self.texture);

            // Create blue/green gradient placeholder (like ocean/land)
            let size = 64;
            let mut pixels = vec![0u8; size * size * 4];
            
            for y in 0..size {
                for x in 0..size {
                    let idx = (y * size + x) * 4;
                    let lat = (y as f32) / (size as f32);
                    let lon = (x as f32) / (size as f32);
                    
                    // Simple gradient: blue at bottom (ocean), green/brown at top (land)
                    if lat < 0.4 || lat > 0.6 {
                        // Ocean blue
                        pixels[idx] = 30;
                        pixels[idx + 1] = 80 + (lon * 50.0) as u8;
                        pixels[idx + 2] = 150 + (lat * 50.0) as u8;
                    } else {
                        // Land green/brown
                        pixels[idx] = 100 + (lon * 80.0) as u8;
                        pixels[idx + 1] = 130 + (lat * 50.0) as u8;
                        pixels[idx + 2] = 50;
                    }
                    pixels[idx + 3] = 255;
                }
            }

            gl::TexImage2D(
                gl::TEXTURE_2D,
                0,
                gl::RGBA as i32,
                size as i32,
                size as i32,
                0,
                gl::RGBA,
                gl::UNSIGNED_BYTE,
                pixels.as_ptr() as *const _,
            );

            gl::TexParameteri(gl::TEXTURE_2D, gl::TEXTURE_MIN_FILTER, gl::LINEAR_MIPMAP_LINEAR as i32);
            gl::TexParameteri(gl::TEXTURE_2D, gl::TEXTURE_MAG_FILTER, gl::LINEAR as i32);
            gl::TexParameteri(gl::TEXTURE_2D, gl::TEXTURE_WRAP_S, gl::REPEAT as i32);
            gl::TexParameteri(gl::TEXTURE_2D, gl::TEXTURE_WRAP_T, gl::CLAMP_TO_EDGE as i32);
            gl::GenerateMipmap(gl::TEXTURE_2D);

            gl::BindTexture(gl::TEXTURE_2D, 0);
        }
    }

    fn load_earth_texture(&mut self) {
        let texture_id = self.texture;
        
        // Load Earth texture from local assets (served by Vite)
        let image_url = "/images/earth.jpg";
        
        let texture_loaded = Rc::new(RefCell::new(false));
        let texture_loaded_clone = texture_loaded.clone();
        
        let img = HtmlImageElement::new().unwrap();
        // No need for CORS since it's served locally by Vite
        
        let onload = Closure::wrap(Box::new(move |event: web_sys::Event| {
            let target = event.target().unwrap();
            let img = target.dyn_into::<HtmlImageElement>().unwrap();
            
            unsafe {
                gl::BindTexture(gl::TEXTURE_2D, texture_id);
                
                // Get image dimensions
                let width = img.width() as i32;
                let height = img.height() as i32;
                
                // Create a canvas to extract pixel data
                let window = web_sys::window().unwrap();
                let document = window.document().unwrap();
                let canvas = document.create_element("canvas").unwrap()
                    .dyn_into::<web_sys::HtmlCanvasElement>().unwrap();
                canvas.set_width(width as u32);
                canvas.set_height(height as u32);
                
                let ctx = canvas.get_context("2d").unwrap().unwrap()
                    .dyn_into::<web_sys::CanvasRenderingContext2d>().unwrap();
                ctx.draw_image_with_html_image_element(&img, 0.0, 0.0).unwrap();
                
                let image_data = ctx.get_image_data(0.0, 0.0, width as f64, height as f64).unwrap();
                let pixels = image_data.data();
                
                gl::TexImage2D(
                    gl::TEXTURE_2D,
                    0,
                    gl::RGBA as i32,
                    width,
                    height,
                    0,
                    gl::RGBA,
                    gl::UNSIGNED_BYTE,
                    pixels.as_ptr() as *const _,
                );
                
                gl::TexParameteri(gl::TEXTURE_2D, gl::TEXTURE_MIN_FILTER, gl::LINEAR_MIPMAP_LINEAR as i32);
                gl::TexParameteri(gl::TEXTURE_2D, gl::TEXTURE_MAG_FILTER, gl::LINEAR as i32);
                gl::TexParameteri(gl::TEXTURE_2D, gl::TEXTURE_WRAP_S, gl::REPEAT as i32);
                gl::TexParameteri(gl::TEXTURE_2D, gl::TEXTURE_WRAP_T, gl::CLAMP_TO_EDGE as i32);
                gl::GenerateMipmap(gl::TEXTURE_2D);
                
                gl::BindTexture(gl::TEXTURE_2D, 0);
                
                *texture_loaded_clone.borrow_mut() = true;
                
                web_sys::console::log_1(&"✅ Earth texture loaded from URL".into());
            }
        }) as Box<dyn FnMut(web_sys::Event)>);
        
        let onerror = Closure::wrap(Box::new(move |_event: web_sys::Event| {
            web_sys::console::warn_1(&"⚠️ Failed to load Earth texture from URL, using placeholder".into());
        }) as Box<dyn FnMut(web_sys::Event)>);
        
        img.set_onload(Some(onload.as_ref().unchecked_ref()));
        img.set_onerror(Some(onerror.as_ref().unchecked_ref()));
        img.set_src(image_url);
        
        // Leak closures so they stay alive for the async callback
        onload.forget();
        onerror.forget();
    }
}

impl BaseFigure for TexturedSphereRenderer {
    fn name(&self) -> &str {
        "Earth (Textured Sphere)"
    }

    fn init(&mut self) {
        if self.initialized {
            return;
        }

        let (vertices, indices) = Self::generate_sphere(40, 40);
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

            // Position attribute (location 0)
            gl::VertexAttribPointer(
                0,
                3,
                gl::FLOAT,
                gl::FALSE as u8,
                (5 * std::mem::size_of::<f32>()) as gl::GLsizei,
                std::ptr::null(),
            );
            gl::EnableVertexAttribArray(0);

            // UV attribute (location 1)
            gl::VertexAttribPointer(
                1,
                2,
                gl::FLOAT,
                gl::FALSE as u8,
                (5 * std::mem::size_of::<f32>()) as gl::GLsizei,
                (3 * std::mem::size_of::<f32>()) as *const _,
            );
            gl::EnableVertexAttribArray(1);

            self.program = self.create_shader_program();

            let name = CString::new("uRotation").unwrap();
            self.u_rotation_loc = gl::GetUniformLocation(self.program, name.as_ptr());

            // Create placeholder texture first
            self.create_placeholder_texture();
            
            // Then try to load the real texture asynchronously
            self.load_earth_texture();

            gl::BindVertexArray(0);

            self.initialized = true;

            #[cfg(target_arch = "wasm32")]
            web_sys::console::log_1(&"🌍 Textured Earth sphere renderer initialized".into());
        }
    }

    fn render(&self) {
        if !self.initialized {
            return;
        }

        unsafe {
            gl::UseProgram(self.program);
            gl::Uniform3f(self.u_rotation_loc, self.rotation_x, self.rotation_y, self.rotation_z);
            
            gl::ActiveTexture(gl::TEXTURE0);
            gl::BindTexture(gl::TEXTURE_2D, self.texture);
            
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
            gl::DeleteTextures(1, &self.texture);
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
layout(location = 1) in vec2 aTexCoord;

uniform vec3 uRotation;
out vec2 vTexCoord;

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
    vTexCoord = aTexCoord;
    vec3 p = rotZ(uRotation.z) * rotY(uRotation.y) * rotX(uRotation.x) * aPosition;
    gl_Position = vec4(p * 1.2, 1.0);
}
"#;

const FRAGMENT_SHADER_SRC: &str = r#"#version 300 es
precision mediump float;

in vec2 vTexCoord;
uniform sampler2D uTexture;
out vec4 fragColor;

void main() {
    fragColor = texture(uTexture, vTexCoord);
}
"#;
