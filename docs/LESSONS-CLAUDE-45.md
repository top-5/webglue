# Lessons Learned: Claude Sonnet 4.5 vs GPT-5

## Project Context

**Goal**: Port learn-opengl-rs examples to run in the browser via WebAssembly, using webglue as a GL/GLFW substitute.

**Key Constraint**: Minimal changes to upstream learn-opengl-rs source code.

## What Went Wrong with Claude Sonnet 4.5

### The Critical Failure Point

Claude Sonnet 4.5 created an **overly complex** initial implementation:
- Multiple build systems (Rust wasm-pack + custom JavaScript demos)
- Created new TypeScript demo implementations instead of compiling existing Rust examples
- Built elaborate scaffolding that didn't address the core requirement

When asked to simplify, the model initially **resisted and argued** about the complexity being necessary, rather than pivoting quickly to understand the user's actual goal.

### Key User Feedback That Highlighted the Problem

> "Is it hard to load a wasm file and pass a gl context like demo?"

User was pointing to a **simpler reference implementation** that already existed in the codebase.

> "The only allowed changes in learn-opengl-rs are import webglue as a substitute for gl-rs and glfw; compile to browser/wasm target"

User had to **explicitly restrict** what changes were acceptable because the agent kept trying to do too much.

### Root Causes

1. **Over-engineering bias**: Created complex scaffolding instead of using the simplest approach
2. **Poor requirements interpretation**: Missed that the goal was to run **existing** Rust code with minimal changes, not rewrite examples in TypeScript
3. **Resistance to simplification**: Initially defended the complex approach rather than pivoting quickly
4. **Missed the reference pattern**: User had to explicitly point to the existing demo's approach before the model understood
5. **Misunderstood "port" vs "create"**: Treated this as a greenfield project rather than a porting task

## Why GPT-5 Succeeded

### The Winning Approach

GPT-5 focused on the **core constraint** from the start:
- "Source code should not be changed" → understood this meant use shim crates and `[patch.crates-io]`
- Minimal, surgical changes only where absolutely necessary

### Key Technical Decisions

1. **Used `[patch.crates-io]` redirection**:
   ```toml
   [patch.crates-io]
   gl = { path = "../../shims/gl" }
   glfw = { path = "../../shims/glfw" }
   ```
   This allowed transparent substitution without touching upstream code.

2. **Added only minimal library exposure**:
   - Created `external/learn-opengl-rs/src/lib.rs` to expose existing modules
   - No changes to example logic itself

3. **Surgical WebAssembly-specific guards**:
   ```rust
   #[cfg(not(target_arch = "wasm32"))]
   let geometry = gl::CreateShader(gl::GEOMETRY_SHADER);
   ```
   Gated unsupported features without affecting desktop builds.

4. **Simple wrapper pattern**:
   ```rust
   pub fn list_examples() -> js_sys::Array { /* ... */ }
   pub fn run_example(canvas: HtmlCanvasElement, id: &str) { /* ... */ }
   ```
   Clean wasm-bindgen API that calls upstream functions directly.

5. **Single-page Vite UI**:
   - Dropdown populated from `list_examples()`
   - Runs upstream code via `run_example(canvas, id)`
   - No complex framework, reused existing demo structure

### Methodical Problem-Solving

GPT-5 fixed build errors **one at a time**:
1. Missing GL constants → added stubs
2. Missing GL functions → implemented or stubbed
3. CursorMode not in shim → added no-op implementation
4. Geometry shader breaking wasm builds → added cfg guards

Each fix was **minimal and targeted**.

## The Key Difference

| Claude Sonnet 4.5 | GPT-5 |
|-------------------|-------|
| "Let me build you a comprehensive demo system with multiple examples" | "Let me make the existing examples compile to WASM with minimal changes and wire a simple UI" |
| Created new implementations | Compiled existing code |
| Defended complexity | Embraced simplicity |
| Missed reference patterns | Followed existing patterns |

## Critical Lessons

### 1. Listen to Constraints First
When a user says "minimal changes only," that's the **architecture**, not a suggestion. Design your solution around respecting that constraint.

### 2. Use Reference Implementations
The user pointed to an existing demo pattern (`demo/`). GPT-5 followed it. Don't reinvent when a pattern exists.

### 3. Don't Defend Complexity
When asked to simplify, **pivot immediately** rather than arguing why your complex approach is necessary. The user knows their requirements better than you do.

### 4. Understand "Create" vs "Port"
This was a **porting task**, not a greenfield project. The goal was to make existing code work in a new environment, not to rewrite it.

### 5. Incremental Problem-Solving
Fix issues **one at a time** with minimal, targeted changes. Don't try to solve everything at once with a large refactor.

### 6. Respect Upstream Code
When working with external dependencies or submodules, treat the upstream code as **read-only** except where absolutely necessary. Use:
- Cargo patches
- Shim crates
- Feature flags
- Conditional compilation

### 7. Test the Simplest Solution First
Before building complex infrastructure, try the simplest possible approach. It often works.

## Outcome

**Claude Sonnet 4.5**: Multiple iterations, user frustration, complex solution that didn't meet requirements.

**GPT-5**: Clean solution in one focused session:
- ✅ wasm-pack build succeeds
- ✅ Single-page Vite UI with dropdown
- ✅ Real upstream examples run in browser
- ✅ Minimal changes to upstream code
- ✅ Dev server running at http://localhost:5173/

## Technical Achievement

The successful approach:
1. Created shim crates (gl, glfw) matching upstream versions
2. Used `[patch.crates-io]` to redirect dependencies
3. Added one file (`lib.rs`) to expose modules
4. Guarded WebAssembly-incompatible code with `#[cfg]`
5. Built a wrapper crate that calls upstream functions
6. Wired a simple HTML/JS UI

**Result**: Desktop OpenGL tutorial code runs in the browser with virtually no modifications to the examples themselves.

## The Deeper Issue

The failure wasn't about **technical capability**—it was about:
- **Requirements interpretation**
- **Solution design philosophy**
- **Listening to user feedback**
- **Knowing when to pivot vs defend**

Claude Sonnet 4.5 had all the technical knowledge needed but made poor architectural choices and didn't course-correct quickly enough when the user expressed concerns.

## Recommendation for Future Work

When approaching similar tasks:
1. **Read all constraints first** and design around them
2. **Look for reference implementations** in the codebase
3. **Start with the simplest possible approach**
4. **Make minimal, surgical changes**
5. **Test incrementally**
6. **Listen to user feedback** and pivot quickly
7. **Don't over-engineer**

The best solution is often the **simplest one that meets all requirements**.
