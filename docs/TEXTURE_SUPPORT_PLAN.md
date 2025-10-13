# GLTF Texture Support Implementation Plan

## Current State
- ✅ GLTF geometry loading works (vertices, indices, multi-mesh)
- ✅ `gltf::import_slice()` returns `(document, buffers, images)` 
- ❌ We're ignoring `images` → no textures rendered
- ❌ No UV coordinate extraction
- ❌ Shader doesn't support textures

## Reference Implementation
**gltf-viewer-webgl** already shows how to do this with webglue:
- Location: `c:\build\rust\gltf-viewer-webgl\src\render\texture.rs`
- Uses `webglue` (aliased as `gl`) for texture operations
- Decodes images using `image` crate
- Handles both embedded (GLB) and external textures

## What We Need to Add

### 1. Extract UV Coordinates (TEXCOORD_0)
**File**: `src/gltf_loader.rs`

```rust
// Current: only extracts POSITION
let position_accessor = primitive.get(&gltf::Semantic::Positions)?;

// Add: extract TEXCOORD_0
let texcoord_accessor = primitive.get(&gltf::Semantic::TexCoords(0));
```

**Output**: `GltfMesh` needs new field:
```rust
pub struct GltfMesh {
    pub vertices: Vec<f32>,      // x,y,z,x,y,z,...
    pub texcoords: Vec<f32>,     // u,v,u,v,... (NEW!)
    pub indices: Vec<u32>,
    pub vertex_count: usize,
    pub triangle_count: usize,
}
```

### 2. Decode Embedded Images
**File**: `src/gltf_loader.rs`

The `gltf` crate already parses images from GLB!

```rust
let (document, buffers, images) = gltf::import_slice(&gltf_data)?;
//                      ^^^^^^^ This contains decoded image data!
```

Each `gltf::image::Data` has:
- `pixels: Vec<u8>` - RGBA pixel data
- `format: Format` - R8, RG8, RGB8, RGBA8
- `width: u32`
- `height: u32`

**No need for `image` crate in WASM!** The `gltf` crate with `import` feature handles decoding.

### 3. Upload Textures to WebGL
**File**: `src/gltf_loader.rs` or new `src/texture.rs`

Using webglue (which we already use):
```rust
unsafe {
    let mut texture_id = 0;
    GenTextures(1, &mut texture_id);
    BindTexture(TEXTURE_2D, texture_id);
    
    // Upload pixel data
    TexImage2D(
        TEXTURE_2D,
        0,                    // mipmap level
        RGBA as i32,          // internal format
        width as i32,
        height as i32,
        0,                    // border
        RGBA,                 // format
        UNSIGNED_BYTE,        // type
        pixels.as_ptr() as *const c_void,
    );
    
    // Set texture parameters
    TexParameteri(TEXTURE_2D, TEXTURE_MIN_FILTER, LINEAR as i32);
    TexParameteri(TEXTURE_2D, TEXTURE_MAG_FILTER, LINEAR as i32);
    GenerateMipmap(TEXTURE_2D);
}
```

### 4. Update Shader
**File**: `src/gltf_model.rs` or shaders

Current shader (simple, no textures):
```glsl
// Vertex
in vec3 position;
out vec3 v_position;

// Fragment
in vec3 v_position;
out vec4 fragColor;
void main() {
    fragColor = vec4(0.8, 0.8, 0.8, 1.0);  // solid gray
}
```

Add texture support:
```glsl
// Vertex
in vec3 position;
in vec2 texcoord;        // NEW
out vec2 v_texcoord;     // NEW

// Fragment
in vec2 v_texcoord;
uniform sampler2D u_texture;
out vec4 fragColor;
void main() {
    fragColor = texture(u_texture, v_texcoord);
}
```

### 5. Update VAO Setup
**File**: `src/gltf_loader.rs`

Current:
```rust
// Position attribute (location 0)
EnableVertexAttribArray(0);
VertexAttribPointer(0, 3, FLOAT, FALSE, 3 * sizeof(f32), null());
```

Add texcoords:
```rust
// Position attribute (location 0)
EnableVertexAttribArray(0);
VertexAttribPointer(0, 3, FLOAT, FALSE, 3 * sizeof(f32), null());

// Texcoord attribute (location 1) - NEW
EnableVertexAttribArray(1);
VertexAttribPointer(1, 2, FLOAT, FALSE, 2 * sizeof(f32), null());
```

## Implementation Strategy

### Phase 1: Extract UV Coords (No Rendering Yet)
- ✅ Extract TEXCOORD_0 from primitives
- ✅ Store in `GltfMesh.texcoords`
- ✅ Upload to separate VBO
- ✅ Log success

### Phase 2: Load and Upload Textures
- ✅ Use `images` from `gltf::import_slice()`
- ✅ Create WebGL textures using webglue
- ✅ Store texture IDs

### Phase 3: Update Shader
- ✅ Add texcoord attribute
- ✅ Add sampler2D uniform
- ✅ Sample texture in fragment shader

### Phase 4: Testing
- ✅ Test with FlightHelmet.glb (has textures!)
- ✅ Verify texture appears
- ✅ Handle models without textures (fallback)

## Code Structure

```
src/
  gltf_loader.rs     - Extract geometry + UVs
  gltf_texture.rs    - NEW: Texture loading/upload
  gltf_model.rs      - Update shader, bind textures
```

## Dependencies

Already have everything we need:
- ✅ `gltf` crate with `import` feature (decodes images)
- ✅ `webglue` (provides all GL texture functions)
- ✅ No new dependencies needed!

## Example: Minimal Texture Code

```rust
// In gltf_loader.rs
pub struct GltfTexture {
    pub gl_id: u32,
    pub width: u32,
    pub height: u32,
}

impl GltfTexture {
    pub unsafe fn from_gltf_image(img: &gltf::image::Data) -> Result<Self, String> {
        let mut texture_id = 0;
        GenTextures(1, &mut texture_id);
        BindTexture(TEXTURE_2D, texture_id);
        
        let format = match img.format {
            gltf::image::Format::R8 => RED,
            gltf::image::Format::R8G8 => RG,
            gltf::image::Format::R8G8B8 => RGB,
            gltf::image::Format::R8G8B8A8 => RGBA,
        };
        
        TexImage2D(
            TEXTURE_2D, 0, format as i32,
            img.width as i32, img.height as i32,
            0, format, UNSIGNED_BYTE,
            img.pixels.as_ptr() as *const c_void,
        );
        
        TexParameteri(TEXTURE_2D, TEXTURE_MIN_FILTER, LINEAR as i32);
        TexParameteri(TEXTURE_2D, TEXTURE_MAG_FILTER, LINEAR as i32);
        GenerateMipmap(TEXTURE_2D);
        
        Ok(GltfTexture {
            gl_id: texture_id,
            width: img.width,
            height: img.height,
        })
    }
}
```

## Reference Files to Study

1. **gltf-viewer-webgl/src/render/texture.rs**
   - Shows complete texture loading
   - Already uses webglue!
   - Handles sampler parameters

2. **gltf-viewer-webgl/src/render/primitive.rs**
   - Shows UV coordinate extraction
   - VAO setup with texcoords

3. **gltf-viewer-webgl/src/shaders/pbr-*.glsl**
   - PBR shaders with texture sampling
   - Can simplify for our demo

## Estimated Effort

- Phase 1 (UVs): 1-2 hours
- Phase 2 (Textures): 2-3 hours  
- Phase 3 (Shader): 1 hour
- Phase 4 (Testing): 1 hour
- **Total**: ~5-7 hours

## Questions Answered

> "can we override the attempt to load resources with URL"

**YES!** For GLB files, all textures are embedded in the binary. The `gltf` crate with `import` feature automatically decodes them. No URL loading needed!

> "Does gltf lib itself help to load textures"

**YES!** `gltf::import_slice()` returns decoded image data in the `images` vector. We just need to upload it to WebGL.

> "we compiled it with webglue???"

**YES!** gltf-viewer-webgl uses `gl = { package = "webglue", path = "../../webglue" }` as a drop-in replacement for native GL. All the texture code already works with webglue!

## Next Steps

1. Study `gltf-viewer-webgl/src/render/texture.rs` (130 lines)
2. Adapt for WASM (remove file I/O, use web_sys logging)
3. Start with Phase 1: Extract UVs and log them
4. Proceed incrementally with testing at each phase
