# Goals Assessment & Next Steps

**Date**: October 12, 2025  
**Current Status**: Phase 1 Complete (Matrix Uniforms ✅)

## Two Primary Goals

### Goal 1: Minimal Set for Automatey/Alacritty on WebGL
### Goal 2: Loading and Running GLTF Models

---

## Current Implementation Status

### ✅ What We Have (58 Functions)

**Core Rendering Pipeline** ✅ **COMPLETE**
- Buffer management (GenBuffers, BindBuffer, BufferData, BufferSubData)
- VAO management (GenVertexArrays, BindVertexArray, VertexAttribPointer)
- Shader compilation (CreateShader, CompileShader, GetShaderiv, GetShaderInfoLog)
- Program linking (CreateProgram, LinkProgram, GetProgramiv, GetProgramInfoLog)
- Drawing (DrawArrays, DrawElements, DrawElementsInstanced)
- Texture management (GenTextures, TexImage2D, TexSubImage2D, ActiveTexture)

**Automatey-Specific Features** ✅ **COMPLETE**
- ✅ BufferSubData - Dynamic glyph updates
- ✅ TexSubImage2D - Texture atlas updates
- ✅ PixelStorei - UNPACK_ALIGNMENT for texture uploads
- ✅ BlendFunc - Alpha blending for text
- ✅ BlendFuncSeparate - RGB/Alpha separate blending
- ✅ VertexAttribDivisor - Instanced glyph rendering
- ✅ DrawElementsInstanced - Render many glyphs efficiently

**3D Rendering (Phase 1)** ✅ **COMPLETE**
- ✅ UniformMatrix4fv - MVP transforms
- ✅ UniformMatrix3fv - Normal transforms
- ✅ Math library - perspective, look_at, rotate, translate, scale
- ✅ MatrixCubeSample - 3D perspective demo

**State Management** ✅ **PARTIAL**
- ✅ Enable/Disable - Toggle capabilities
- ✅ Viewport - Set viewport dimensions
- ✅ ClearColor - Set clear color
- ✅ DepthMask - Control depth writes
- ❌ **DepthFunc** - Missing (needed for proper depth testing)
- ❌ **CullFace/FrontFace** - Missing (performance optimization)

---

## Goal 1: Automatey/Alacritty WebGL - Gap Analysis

### ✅ Already Implemented (100%)

All core Automatey requirements are **DONE**:

| Feature | Status | Function |
|---------|--------|----------|
| Text glyph rendering | ✅ | DrawElementsInstanced + VertexAttribDivisor |
| Texture atlas caching | ✅ | TexSubImage2D |
| Texture alignment | ✅ | PixelStorei (UNPACK_ALIGNMENT) |
| Dynamic vertex updates | ✅ | BufferSubData |
| Alpha blending | ✅ | BlendFunc, BlendFuncSeparate |
| Multiple texture units | ✅ | ActiveTexture, Uniform1i |
| Error checking | ✅ | GetError, GetShaderiv, GetProgramiv |
| Context robustness | ✅ | GetGraphicsResetStatus |

**Verdict for Goal 1**: ✅ **READY NOW** - No blockers!

You can start porting Automatey/Alacritty's rendering code immediately. All required GL functions are implemented and tested.

---

## Goal 2: GLTF Loading - Gap Analysis

### What GLTF Needs

**Minimum GLTF Loader Requirements**:
1. ✅ **Mesh loading** - VAO/VBO/EBO setup (have it)
2. ✅ **Textures** - Load PNG/JPEG textures (have it)
3. ✅ **Uniforms** - Material properties (have it)
4. ✅ **Matrix transforms** - Node hierarchy (have it)
5. ❌ **Multiple uniforms** - Need Uniform1fv/Uniform1iv for arrays
6. ❌ **Proper depth testing** - Need DepthFunc (LESS/LEQUAL)
7. ⚠️ **Attribute locations** - Need GetAttribLocation

### GLTF Feature Support Matrix

| GLTF Feature | Required GL Functions | Status |
|--------------|----------------------|--------|
| **Basic mesh rendering** | VAO, VBO, EBO, DrawElements | ✅ Have |
| **Textures (albedo)** | GenTextures, TexImage2D, Uniform1i | ✅ Have |
| **Node hierarchy** | UniformMatrix4fv (model matrix) | ✅ Have |
| **Camera** | UniformMatrix4fv (view, projection) | ✅ Have |
| **Materials (simple)** | Uniform3f/4f (color, metallic, roughness) | ✅ Have |
| **Multiple textures** | ActiveTexture, Uniform1i (samplers) | ✅ Have |
| **Depth testing** | Enable(DEPTH_TEST), DepthFunc | ❌ **Need DepthFunc** |
| **Face culling** | Enable(CULL_FACE), CullFace | ❌ **Need CullFace** |
| **PBR materials** | Complex shaders, multiple uniforms | ⚠️ Need uniform arrays |
| **Animations** | Time-based matrix updates | ✅ Can do |
| **Skinning** | Uniform matrix arrays (bones) | ❌ Need UniformMatrix4fv arrays |

### Critical Blockers for GLTF

**Must Have** (Can't load GLTF without these):
1. ❌ **DepthFunc** - Models will have Z-fighting without proper depth test
2. ❌ **GetAttribLocation** - Need to bind GLTF attributes correctly
3. ❌ **Uniform1fv** - Material property arrays

**Should Have** (GLTF will work but poorly):
4. ❌ **CullFace/FrontFace** - Performance (50% faster)
5. ❌ **Uniform1iv** - Multiple texture samplers

**Nice to Have** (For advanced GLTF):
6. ❌ **UniformMatrix4fv with arrays** - Skinning/bones
7. ❌ **Framebuffers** - Post-processing, shadows

---

## Implementation Priority (Optimized for Both Goals)

### Phase 2A: GLTF Blockers (Week 1 - Days 1-3)

**Priority 1: DepthFunc** 🔴 **CRITICAL**
```rust
pub unsafe fn DepthFunc(func: GLenum) {
    with_state!(state, {
        state.context.depth_func(func);
    });
}
```
**Constants needed**: NEVER, LESS, EQUAL, LEQUAL, GREATER, NOTEQUAL, GEQUAL, ALWAYS

**Why critical**: Without this, GLTF models have incorrect depth sorting (Z-fighting).

**Test**: Load simple GLTF cube → Rotate → Should have clean edges, no flickering

---

**Priority 2: GetAttribLocation** 🔴 **CRITICAL**
```rust
pub unsafe fn GetAttribLocation(program: GLuint, name: *const GLchar) -> GLint {
    with_state!(state, {
        if let Some(prog) = state.programs.get((program - 1) as usize) {
            let name_str = std::ffi::CStr::from_ptr(name).to_str().unwrap();
            state.context.get_attrib_location(*prog, name_str)
                .map(|loc| loc as GLint)
                .unwrap_or(-1)
        } else {
            -1
        }
    })
}
```

**Why critical**: GLTF uses named attributes (POSITION, NORMAL, TEXCOORD_0). Need to bind them correctly.

**Test**: Verify attribute locations match GLTF spec

---

**Priority 3: Uniform1fv / Uniform1iv** 🟡 **HIGH**
```rust
pub unsafe fn Uniform1fv(location: GLint, count: GLsizei, value: *const GLfloat) {
    with_state!(state, {
        if location > 0 {
            if let Some(loc) = state.uniforms.get((location - 1) as usize) {
                let data = std::slice::from_raw_parts(value, count as usize);
                state.context.uniform_1_f32_slice(Some(loc), data);
            }
        }
    });
}
```

**Why needed**: Material properties often come as arrays (e.g., `float weights[4]`)

**Test**: Pass array of 4 floats, verify in shader

---

### Phase 2B: Performance & Polish (Week 1 - Days 4-5)

**Priority 4: CullFace + FrontFace** 🟡 **HIGH**
```rust
pub unsafe fn CullFace(mode: GLenum) {
    with_state!(state, {
        state.context.cull_face(mode);
    });
}

pub unsafe fn FrontFace(mode: GLenum) {
    with_state!(state, {
        state.context.front_face(mode);
    });
}
```

**Why needed**: 50% performance boost (skip back-facing triangles)

**Test**: Rotating GLTF model with/without culling → measure FPS

---

### Phase 3: GLTF Integration (Week 2)

**Day 1-2: Add `gltf` crate**
```toml
[dependencies]
gltf = "1.4"  # GLTF parser
```

**Day 3-4: Create GLTF Loader**
- Parse GLTF/GLB file
- Load buffers and images
- Build VAO/VBO/EBO for each mesh
- Upload textures
- Create material uniforms

**Day 5: Test with Sample Models**
- https://github.com/KhronosGroup/glTF-Sample-Models
- Start with simple: Box, Cube
- Then textured: Duck, Avocado
- Finally complex: DamagedHelmet (PBR)

---

## Recommended Implementation Order

### This Week (7 days to GLTF working)

**Monday-Tuesday**: Core Depth & Attributes
- [ ] Implement DepthFunc (2 hours)
- [ ] Add depth function constants (30 min)
- [ ] Implement GetAttribLocation (1 hour)
- [ ] Test depth with overlapping cubes (1 hour)
- [ ] Test attribute binding (30 min)

**Wednesday**: Uniform Arrays
- [ ] Implement Uniform1fv (1 hour)
- [ ] Implement Uniform1iv (1 hour)
- [ ] Test with float arrays (30 min)
- [ ] Test with sampler arrays (30 min)

**Thursday**: Culling & Performance
- [ ] Implement CullFace (30 min)
- [ ] Implement FrontFace (30 min)
- [ ] Add culling constants (15 min)
- [ ] Test with wireframe toggle (1 hour)
- [ ] Performance benchmarks (1 hour)

**Friday**: GLTF Setup
- [ ] Add `gltf` crate dependency (15 min)
- [ ] Create `src/gltf/mod.rs` module (30 min)
- [ ] Download sample models (15 min)
- [ ] Plan loader architecture (2 hours)

**Weekend**: GLTF Loader
- [ ] Buffer loading (2 hours)
- [ ] Mesh creation (2 hours)
- [ ] Texture loading (1 hour)
- [ ] Basic material support (1 hour)
- [ ] Render first GLTF model (1 hour)

---

## Success Metrics

### Goal 1: Automatey/Alacritty Ready ✅
**Already achieved!** All 18 required functions implemented.

**Next Step**: Create Automatey integration guide showing how to port renderer.

---

### Goal 2: GLTF Working 🎯
**Target**: End of Week 1

**Minimum Success**:
- ✅ Load GLTF Box model
- ✅ Render with textures
- ✅ Proper depth testing (no Z-fighting)
- ✅ Face culling enabled (performance)
- ✅ 60 FPS smooth rotation

**Stretch Goals**:
- ✅ Load textured models (Duck, Avocado)
- ✅ PBR materials (DamagedHelmet)
- ⚠️ Animations (later)
- ⚠️ Skinning (later - needs uniform arrays)

---

## Code Structure for GLTF

### New Module: `src/gltf/`
```
src/gltf/
├── mod.rs           # Public API
├── loader.rs        # Parse GLTF files
├── mesh.rs          # Mesh → VAO/VBO/EBO
├── material.rs      # Material → Uniforms
├── texture.rs       # Image → GL texture
└── renderer.rs      # Render GLTF scene
```

### Sample GLTF Renderer
```rust
pub struct GltfRenderer {
    document: gltf::Document,
    buffers: Vec<Vec<u8>>,
    meshes: Vec<MeshData>,
    textures: Vec<GLuint>,
    program: GLuint,
}

impl GltfRenderer {
    pub fn load(path: &str) -> Self { ... }
    pub fn render(&self, view: &[f32; 16], proj: &[f32; 16]) { ... }
}
```

---

## Missing Functions Summary

### For Goal 1 (Automatey): ✅ **NONE** - Ready!

### For Goal 2 (GLTF): ❌ **3 Critical Functions**

| Function | Priority | Effort | Blocks |
|----------|----------|--------|--------|
| DepthFunc | 🔴 CRITICAL | 30 min | Z-fighting |
| GetAttribLocation | 🔴 CRITICAL | 1 hour | Attribute binding |
| Uniform1fv | 🟡 HIGH | 1 hour | Material arrays |
| Uniform1iv | 🟡 HIGH | 1 hour | Sampler arrays |
| CullFace | 🟡 HIGH | 30 min | Performance |
| FrontFace | 🟡 HIGH | 30 min | Winding order |

**Total effort**: ~5 hours of implementation + 2 hours testing = **1 day**

**Then**: 2-3 days for GLTF loader → **Working GLTF by Friday!**

---

## Immediate Next Action

**START HERE**: Implement the 3 critical functions for GLTF

### Step 1: DepthFunc (30 minutes)
```bash
# Add to src/gl/wrapper.rs
# Add constants to src/gl/constants.rs
# Test with overlapping cubes sample
```

### Step 2: GetAttribLocation (1 hour)
```bash
# Add to src/gl/wrapper.rs
# Test with named attributes
# Verify GLTF attribute spec compliance
```

### Step 3: Uniform1fv/1iv (2 hours)
```bash
# Add both functions to wrapper.rs
# Test with arrays of floats/ints
# Verify shader receives correct data
```

### Step 4: Build & Test (30 minutes)
```bash
wasm-pack build --target web --out-dir pkg
# Open browser, verify no errors
# Check all 3 functions work
```

**Then you're ready for GLTF integration!** 🚀

---

## Resources

### GLTF Samples
- https://github.com/KhronosGroup/glTF-Sample-Models
- Start with: Box, Cube (simple geometry)
- Then: Duck, Avocado (textured)
- Advanced: DamagedHelmet (PBR materials)

### Rust GLTF Libraries
- `gltf` crate: https://crates.io/crates/gltf
- Pure Rust, no_std compatible
- Handles both .gltf (JSON) and .glb (binary)

### GLTF Spec
- https://registry.khronos.org/glTF/specs/2.0/glTF-2.0.html
- Attribute names: POSITION, NORMAL, TEXCOORD_0, etc.
- Material properties: baseColorFactor, metallicFactor, roughnessFactor

---

## Timeline Summary

| Phase | Duration | Deliverable |
|-------|----------|-------------|
| **Phase 1** ✅ | Complete | Matrix uniforms + math lib |
| **Phase 2A** 🔄 | 1 day | GLTF blocker functions |
| **Phase 2B** 📅 | 1 day | Performance (culling) |
| **Phase 3** 📅 | 3 days | GLTF loader + samples |
| **Goal 1** ✅ | **Ready now** | Automatey WebGL support |
| **Goal 2** 🎯 | **5 days** | GLTF loading working |

---

**Decision Point**: Do you want to:
1. **Option A**: Start GLTF immediately (implement 3 functions today, GLTF by Friday)
2. **Option B**: Create Automatey integration guide first (document what we have)
3. **Option C**: Build more samples with current functions (solidify foundation)

**Recommendation**: **Option A** - You're 5 hours away from GLTF! 🚀

The foundation is solid. All core rendering works. Just need 3 small functions and you can load real 3D models.

---

*Last updated: October 12, 2025*  
*Status: Phase 1 Complete, Phase 2A Ready to Start*  
*Next: Implement DepthFunc (30 min) → GetAttribLocation (1 hour) → Uniform arrays (2 hours)*
