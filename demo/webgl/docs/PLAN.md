# Next Features Implementation Plan

Based on gl-rs examples and GL_FEATURES_CHECKLIST.md priorities.

## Phase 1: Matrix Uniforms (CRITICAL - Blocking 3D)

### UniformMatrix4fv - 4x4 Matrix Uniforms
**Priority**: 🔴 CRITICAL
**Blocker for**: 3D transforms, camera systems, GLTF support

#### Implementation
```rust
pub unsafe fn UniformMatrix4fv(
    location: GLint,
    count: GLsizei,
    transpose: GLboolean,
    value: *const GLfloat,
) {
    get_context().uniform_matrix4fv_with_f32_array(
        location,
        transpose != 0,
        std::slice::from_raw_parts(value, (count * 16) as usize),
    );
}
```

#### Test Sample: **3D Spinning Cube with Perspective**
- Model-View-Projection matrix pipeline
- Perspective projection (FOV, aspect, near, far)
- Camera positioned at (0, 0, 5)
- Cube rotating on all 3 axes
- Proper depth testing

**Files to create**:
- `src/samples/matrix_cube_sample.rs` - MVP transform demo
- Uses proper 4x4 matrices for M, V, P

**Math utilities needed**:
- Perspective matrix builder
- Look-at matrix builder
- 4x4 matrix multiplication
- Rotation matrices (X, Y, Z)

---

### UniformMatrix3fv - 3x3 Matrix Uniforms
**Priority**: 🟡 HIGH
**Used for**: Normal transforms, 2D transforms

#### Implementation
```rust
pub unsafe fn UniformMatrix3fv(
    location: GLint,
    count: GLsizei,
    transpose: GLboolean,
    value: *const GLfloat,
) {
    get_context().uniform_matrix3fv_with_f32_array(
        location,
        transpose != 0,
        std::slice::from_raw_parts(value, (count * 9) as usize),
    );
}
```

#### Test Sample: **Normal Mapping Preview**
- Tangent-space normal transforms
- 3x3 normal matrix (inverse transpose of model matrix)
- Light source rotation
- Diffuse + specular lighting

---

## Phase 2: Depth Control & Culling

### DepthFunc - Depth Test Function
**Priority**: 🟡 HIGH
**Used for**: Multi-pass rendering, advanced depth effects

#### Implementation
```rust
pub unsafe fn DepthFunc(func: GLenum) {
    get_context().depth_func(func);
}
```

**Constants to add**:
- `NEVER` = 0x0200
- `LESS` = 0x0201
- `EQUAL` = 0x0202
- `LEQUAL` = 0x0203
- `GREATER` = 0x0204
- `NOTEQUAL` = 0x0205
- `GEQUAL` = 0x0206
- `ALWAYS` = 0x0207

#### Test Sample: **Depth Function Comparison**
- Show 4 quads with different depth funcs
- Overlapping geometry
- Visual demonstration of each function

---

### CullFace + FrontFace - Face Culling
**Priority**: 🟡 HIGH
**Performance**: Major optimization (50% fewer fragments)

#### Implementation
```rust
pub unsafe fn CullFace(mode: GLenum) {
    get_context().cull_face(mode);
}

pub unsafe fn FrontFace(mode: GLenum) {
    get_context().front_face(mode);
}
```

**Constants to add**:
- `FRONT` = 0x0404
- `BACK` = 0x0405
- `FRONT_AND_BACK` = 0x0408
- `CW` = 0x0900 (clockwise)
- `CCW` = 0x0901 (counter-clockwise)

#### Test Sample: **Culling Visualization**
- Rotating cube showing front/back faces in different colors
- Toggle culling on/off
- Show winding order importance

---

## Phase 3: Advanced Blending

### BlendEquation - Blend Equations
**Priority**: 🟢 MEDIUM
**Used for**: Additive effects, subtractive effects, min/max operations

#### Implementation
```rust
pub unsafe fn BlendEquation(mode: GLenum) {
    get_context().blend_equation(mode);
}
```

**Constants to add**:
- `FUNC_ADD` = 0x8006
- `FUNC_SUBTRACT` = 0x800A
- `FUNC_REVERSE_SUBTRACT` = 0x800B
- `MIN` = 0x8007 (WebGL2)
- `MAX` = 0x8008 (WebGL2)

#### Test Sample: **Blend Equation Gallery**
- ADD: Normal blending
- SUBTRACT: Shadow/darkening effects
- REVERSE_SUBTRACT: Inverse shadows
- MIN/MAX: Special effects

---

## Phase 4: Clipping & Precision

### Scissor - Scissor Test
**Priority**: 🟢 MEDIUM
**Used for**: UI clipping, viewport restrictions

#### Implementation
```rust
pub unsafe fn Scissor(x: GLint, y: GLint, width: GLsizei, height: GLsizei) {
    get_context().scissor(x, y, width, height);
}
```

**Constants to add**:
- `SCISSOR_TEST` = 0x0C11

#### Test Sample: **Scissor Regions Demo**
- 4 viewport quadrants
- Different content in each
- Show clipping boundaries

---

### ClearDepth - Depth Clear Value
**Priority**: 🟢 MEDIUM

#### Implementation
```rust
pub unsafe fn ClearDepth(depth: GLfloat) {
    get_context().clear_depth(depth);
}
```

#### Test Sample: **Depth Range Demo**
- Clear depth to 0.5
- Objects before/after mid-plane
- Visual depth range demonstration

---

## Phase 5: Query Extensions

### GetFloatv - Float Parameters
**Priority**: 🟢 MEDIUM

#### Implementation
```rust
pub unsafe fn GetFloatv(pname: GLenum, data: *mut GLfloat) {
    match pname {
        DEPTH_RANGE => {
            let range = get_context().get_parameter(pname).unwrap();
            // Extract Float32Array and copy to data
        }
        _ => {
            web_sys::console::warn_1(
                &format!("GetFloatv: parameter {} not supported", pname).into()
            );
        }
    }
}
```

---

## Implementation Order & Timeline

### Week 1: Matrix Uniforms (CRITICAL PATH)
**Days 1-2**: Implement UniformMatrix4fv
- Add function to gl/wrapper.rs
- Add matrix utilities (perspective, look-at, multiply)
- Test with simple matrix sample

**Days 3-4**: Create 3D Cube Sample
- Full MVP pipeline
- Rotating camera
- Proper perspective projection
- Compare with gl-rs triangle.rs patterns

**Day 5**: Implement UniformMatrix3fv
- Add function
- Create normal transform sample

### Week 2: Depth & Culling
**Days 1-2**: DepthFunc + ClearDepth
- Implement functions
- Create depth comparison sample

**Days 3-4**: CullFace + FrontFace
- Implement functions
- Create culling visualization
- Performance measurements

**Day 5**: Testing & Documentation

### Week 3: Blending & Clipping
**Days 1-2**: BlendEquation
- Implement function
- Create blend gallery sample

**Days 3-4**: Scissor test
- Implement function
- Create clipping demo

**Day 5**: GetFloatv and testing

---

## Sample Priority Queue

Based on feature dependencies and visual impact:

1. **Matrix Cube Sample** 🔴 - Demonstrates UniformMatrix4fv
   - Visual: 3D perspective cube with proper depth
   - Tests: MVP pipeline, matrix math

2. **Culling Demo** 🟡 - Demonstrates CullFace/FrontFace
   - Visual: Wireframe + solid toggle
   - Tests: Performance optimization

3. **Depth Function Gallery** 🟡 - Demonstrates DepthFunc
   - Visual: Overlapping quads with different depth tests
   - Tests: All 8 depth functions

4. **Blend Equation Effects** 🟢 - Demonstrates BlendEquation
   - Visual: Particles with ADD/SUBTRACT
   - Tests: All blend equations

5. **Scissor Regions** 🟢 - Demonstrates Scissor
   - Visual: 4-quadrant clipping
   - Tests: UI clipping patterns

---

## Learning from gl-rs Examples

### Key Patterns from triangle.rs:

1. **Shader Compilation Pattern**:
```rust
// Always check status
let mut status = gl::FALSE as GLint;
gl::GetShaderiv(shader, gl::COMPILE_STATUS, &mut status);

if status != (gl::TRUE as GLint) {
    // Get log length first
    let mut len = 0;
    gl::GetShaderiv(shader, gl::INFO_LOG_LENGTH, &mut len);
    
    // Allocate buffer with exact size
    let mut buf = Vec::with_capacity(len as usize);
    gl::GetShaderInfoLog(shader, len, &mut outlen, buf.as_mut_ptr() as *mut GLchar);
    buf.set_len(outlen as usize);
    
    // panic! with message
    panic!("{}", str::from_utf8(&buf).expect("ShaderInfoLog not valid utf8"));
}
```

2. **Program Linking Pattern**: Same as shader but use GetProgramiv/GetProgramInfoLog

3. **Vertex Data Pattern**:
```rust
static VERTEX_DATA: [GLfloat; 6] = [0.0, 0.5, 0.5, -0.5, -0.5, -0.5];

gl::BufferData(
    gl::ARRAY_BUFFER,
    size_of_val(&VERTEX_DATA) as GLsizeiptr,
    VERTEX_DATA.as_ptr().cast(),
    gl::STATIC_DRAW,
);
```

### Our Current Status ✅

We already implemented the correct patterns:
- ✅ CString for shader source (null termination)
- ✅ Error checking with GetShaderiv/GetProgramiv
- ✅ Error log extraction
- ✅ web_sys::console::error_1 for logging

### What We Learned ✅

The shader fixes were correct:
1. Using `CString::new()` instead of raw string pointers
2. Using `precision mediump float` instead of `highp`
3. Adding complete error checking
4. All samples now initialize cleanly! 🎉

---

## Next Immediate Action

**START HERE**: Implement UniformMatrix4fv and create Matrix Cube Sample

**Why this first?**
- Unblocks 3D rendering
- Most visually impressive
- Required for GLTF
- High learning value
- Natural progression from our current cube samples

**Success Criteria**:
- ✅ Cube rotates in 3D with proper perspective
- ✅ No depth fighting (proper Z-ordering)
- ✅ Camera can be positioned anywhere
- ✅ Smooth 60 FPS animation
- ✅ Clean console (no GL errors)

---

## Resources & References

### gl-rs Examples
- ✅ `triangle.rs` - Shader compilation patterns
- ✅ `basic.rs` - Event loop and clear color

### Matrix Math Resources
- **glam crate**: https://docs.rs/glam/latest/glam/
  - Pure Rust math library
  - SIMD optimized
  - Perspective/orthographic projections
  - Look-at matrices
  - Already used by many Rust game engines

### WebGL2 References
- UniformMatrix4fv: https://developer.mozilla.org/en-US/docs/Web/API/WebGL2RenderingContext/uniformMatrix
- Depth functions: https://developer.mozilla.org/en-US/docs/Web/API/WebGLRenderingContext/depthFunc
- Face culling: https://developer.mozilla.org/en-US/docs/Web/API/WebGLRenderingContext/cullFace

---

## Code Templates Ready

### Matrix Utilities Module
Create `src/math/mod.rs`:
```rust
pub mod matrix;
pub use matrix::*;
```

Create `src/math/matrix.rs`:
```rust
// 4x4 matrix utilities
pub fn perspective(fov: f32, aspect: f32, near: f32, far: f32) -> [f32; 16] { ... }
pub fn look_at(eye: [f32; 3], center: [f32; 3], up: [f32; 3]) -> [f32; 16] { ... }
pub fn mat4_multiply(a: &[f32; 16], b: &[f32; 16]) -> [f32; 16] { ... }
pub fn rotate_x(angle: f32) -> [f32; 16] { ... }
pub fn rotate_y(angle: f32) -> [f32; 16] { ... }
pub fn rotate_z(angle: f32) -> [f32; 16] { ... }
```

Or just add `glam` dependency and use their types! 🎯
