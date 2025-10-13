# Rust WebGL Renderer

Portable Rust OpenGL renderer that compiles to both native and WebAssembly.

## Overview

This module demonstrates the **handle registry pattern** for porting Rust OpenGL code to WebAssembly. The same geometry rendering code compiles for:

- **Native:** Direct OpenGL via `gl` crate
- **WASM:** WebGL2 via `glow` crate with handle translation

## Quick Start

### Prerequisites

```bash
# Install Rust
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh

# Add WASM target
rustup target add wasm32-unknown-unknown

# Install wasm-pack
cargo install wasm-pack
```

### Build for WASM

**Linux/macOS:**
```bash
./build.sh
```

**Windows:**
```powershell
.\Build.ps1
```

### Test Locally

```bash
# Install http-server
npm install -g http-server

# Serve
cd webgl
http-server . -p 8000

# Open browser
# http://localhost:8000/www/
```

## Project Structure

```
webgl/
├── Cargo.toml          # Dependencies
├── Build.ps1           # Windows build script
├── build.sh            # Unix build script
├── src/
│   ├── lib.rs          # Main entry point
│   ├── wasm.rs         # WASM bindings
│   ├── gl/             # GL wrapper
│   │   ├── mod.rs      # Public API
│   │   ├── wrapper.rs  # Handle registry (WASM only)
│   │   ├── types.rs    # GL types
│   │   └── constants.rs # GL constants
│   └── geometry/       # Portable renderers
│       ├── mod.rs
│       ├── base.rs     # BaseFigure trait
│       └── cube.rs     # Rotating cube
├── pkg/                # Build output (gitignored)
│   ├── webgl_renderer.js
│   ├── webgl_renderer_bg.wasm
│   └── package.json
└── www/                # Demo page
    └── index.html
```

## Architecture

### Conditional Compilation

```rust
// Native target
#[cfg(not(target_arch = "wasm32"))]
use gl;  // Direct OpenGL

// WASM target
#[cfg(target_arch = "wasm32")]
use crate::gl;  // Our wrapper over glow
```

### Handle Registry Pattern

```rust
// Application code (unchanged)
let mut buffer_id = 0;
gl::GenBuffers(1, &mut buffer_id);
gl::BindBuffer(gl::ARRAY_BUFFER, buffer_id);

// WASM implementation
pub unsafe fn GenBuffers(n: i32, ids: *mut u32) {
    let buffer = context.create_buffer().unwrap();  // glow::NativeBuffer
    let id = buffer_registry.insert(buffer);        // Store, get index
    *ids = id as u32;                               // Return to caller
}
```

## Performance

- **Overhead per GL call:** ~10ns (0.06% per frame)
- **Memory overhead:** ~8KB for handle registries
- **WASM binary size:** ~100KB (gzipped)

## Next Steps

1. **Add more geometries:** cylinder, tetrahedron, etc.
2. **Add transforms:** Model-view-projection matrices
3. **Add textures:** Texture loading and binding
4. **Add lighting:** Phong/PBR shaders
5. **WebGPU backend:** Alternative to WebGL2

## See Also

- [WEBGL.md](../docs/WEBGL.md) - Full architecture documentation
- [RENDERING.md](../docs/RENDERING.md) - Native OpenGL compositor

---

Built with 🦀 Rust + WebAssembly
