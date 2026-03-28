# Event Queue System Implementation

## Overview

Implemented a FIFO event queue system for WebGL input handling with auto-detection of continuous mode. The system captures keyboard and mouse events in JavaScript and processes them in Rust in a non-blocking manner.

## Architecture

### JavaScript/TypeScript Side (`demo/www/src/eventQueue.ts`)

**Features:**
- FIFO queue with max 20 events
- Captures: keydown, keyup, mousemove, mousedown, mouseup, scroll
- requestAnimationFrame-based capture loop (60fps aligned)
- Non-blocking drain via `splice(0, length)`
- Event metadata includes timestamp and event data

**API:**
```typescript
startEventCapture(canvas: HTMLCanvasElement): void
stopEventCapture(): void
drainEvents(): InputEvent[]
getQueueLength(): number
isQueueFull(): boolean
```

### Rust Side (`src/glfw.rs`)

**Event Types:**
```rust
pub enum InputEvent {
    KeyDown(String),
    KeyUp(String),
    MouseMove(f64, f64),
    MouseDown(i32),
    MouseUp(i32),
    Scroll(f64),
}
```

**Thread-Local Storage:**
```rust
static EVENT_QUEUE: RefCell<VecDeque<InputEvent>> = RefCell::new(VecDeque::with_capacity(20));
static AUTO_CONTINUOUS_ENABLED: RefCell<bool> = RefCell::new(false);
```

**API:**
```rust
pub fn enqueue_event(event: InputEvent)
pub fn poll_event_queue()
pub fn get_event_queue_length() -> usize
```

**Auto-Detection:**
The system automatically enables continuous mode when interactive APIs are first called:
- `get_key()` - First key state query
- `set_key_down()` / `set_key_up()` - First key event
- `key_state()` - First key polling

This eliminates the need for manual `set_continuous_mode(true)` calls in examples with render loops.

### WASM Bindings (`src/wasm_bindings.rs`)

**Exposed Functions:**
```rust
glwf_enqueue_key_down(code: &str)
glwf_enqueue_key_up(code: &str)
glwf_enqueue_mouse_move(x: f64, y: f64)
glwf_enqueue_mouse_down(button: i32)
glwf_enqueue_mouse_up(button: i32)
glwf_enqueue_scroll(delta_y: f64)
glwf_poll_events()
glwf_get_queue_length() -> usize
```

## Demo Integration

### Combined Demo Interface (`demo/www/index.html`)

**Features:**
- Demo switcher: "📚 Book Examples" | "🎨 Other Examples"
- Book examples: All Learn OpenGL tutorials organized by chapter
- Other examples: Custom geometry demos (Cube, Cylinder, Tetrahedron)
- Event queue length monitor (displays in info card)
- 60fps continuous mode toggle
- Fullscreen support

**Demo Switcher:**
```javascript
function switchDemo(demoType) {
    currentDemo = demoType; // 'book' or 'other'
    // Update button states and repopulate dropdown
    populateExampleDropdown();
    runSelected();
}
```

**Event Processing:**
```javascript
async function runSelectedContinuous() {
    const renderFrame = async () => {
        // Process queued events before rendering
        if (typeof glwf_poll_events !== 'undefined') {
            glwf_poll_events();
        }
        await run_example(canvas, id);
        if (isContinuous) {
            animationFrameId = requestAnimationFrame(renderFrame);
        }
    };
    animationFrameId = requestAnimationFrame(renderFrame);
}
```

## Benefits

1. **Non-blocking**: Events processed at 60fps without blocking main thread
2. **Bounded**: Max 20 events prevents memory issues
3. **Auto-continuous**: No manual continuous mode calls needed
4. **FIFO ordering**: Events processed in order received
5. **Dual demos**: Easy switching between book tutorials and custom examples
6. **Monitoring**: Real-time queue length display for debugging

## Usage

### For Developers

**No code changes required!** Examples with render loops will automatically:
1. Enable continuous mode on first interactive API call
2. Process events from the queue each frame
3. Run at 60fps via requestAnimationFrame

### For Users

1. **Select demo type**: Click "📚 Book Examples" or "🎨 Other Examples"
2. **Choose example**: Select from dropdown (organized by chapter for book examples)
3. **Enable 60fps**: Check "🔄 60fps Mode" for continuous rendering
4. **Monitor queue**: Watch the "Queue" info card for event queue length

## Files Modified

- `demo/www/src/eventQueue.ts` - New event queue system (TypeScript)
- `src/glfw.rs` - Event queue, auto-detection logic (Rust)
- `src/wasm_bindings.rs` - WASM bindings for event queue (Rust)
- `demo/www/index.html` - Integrated demo with switcher (HTML)
- `demo/www/index-book-only.html.bak` - Backup of original book-only demo

## Testing

The Vite dev server should be running at `http://localhost:5173/www/`

**Test scenarios:**
1. Switch between Book Examples and Other Examples
2. Enable 60fps mode and observe continuous rendering
3. Monitor event queue length while interacting (keyboard/mouse)
4. Verify auto-detection by checking console logs for "Auto-enabled continuous mode"

## Next Steps

1. Test the integrated demo interface
2. Verify event queue is processing events correctly
3. Confirm auto-detection works (check browser console)
4. Run Playwright tests to ensure book examples still work
5. Consider removing manual `set_continuous_mode(true)` calls from examples (now optional)
