learn-opengl-wasm wrapper

Exports two functions for the Vite demo:

- list_examples() -> string[]: all IDs supported by learn-opengl-rs main.rs
- run_example(canvas: HtmlCanvasElement, id: string): runs one example on the given canvas. The GLFW shim auto-closes after the first swap to avoid infinite loops in WASM.

The crate patches gl and glfw to the local webglue and its wasm-only GLFW shim.
# learn-opengl-wasm (webglue adapter)

A tiny WASM crate that adapts learn-opengl-style samples to the browser using the `webglue` crate as a drop-in replacement for the `gl` crate.

Build:

- Install Rust wasm target: `rustup target add wasm32-unknown-unknown`
- Install wasm-pack: https://rustwasm.github.io/wasm-pack/installer/
- Build: `wasm-pack build --target web --out-dir ../../examples/wasm` (run from this folder)

Then start the examples dev server from `examples/` and pick a sample.

Currently implemented: `_2_1_hello_triangle`.