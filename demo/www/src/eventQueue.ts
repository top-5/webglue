/**
 * Event Queue System for WebGL Input Handling
 * 
 * Captures keyboard and mouse events in a FIFO queue (max 20 events)
 * Events are drained by Rust/WASM in a non-blocking manner
 */

export interface InputEvent {
  type: 'keydown' | 'keyup' | 'mousemove' | 'mousedown' | 'mouseup' | 'scroll';
  data: any;
  timestamp: number;
}

const MAX_EVENTS = 20;
const eventQueue: InputEvent[] = [];

let rafId: number | null = null;
let isCapturing = false;

/**
 * Capture events loop - runs via requestAnimationFrame
 * This ensures events are captured at 60fps aligned with rendering
 */
function captureLoop() {
  if (!isCapturing) return;
  rafId = requestAnimationFrame(captureLoop);
}

/**
 * Start capturing input events for the given canvas
 */
export function startEventCapture(canvas: HTMLCanvasElement): void {
  if (isCapturing) {
    console.warn('Event capture already started');
    return;
  }

  console.log('🎮 Starting event queue capture (max 20 events)');
  isCapturing = true;

  // Keyboard events - attach to document
  document.addEventListener('keydown', (e: KeyboardEvent) => {
    if (eventQueue.length < MAX_EVENTS) {
      eventQueue.push({
        type: 'keydown',
        data: { code: e.code, key: e.key },
        timestamp: performance.now()
      });
    }
  });

  document.addEventListener('keyup', (e: KeyboardEvent) => {
    if (eventQueue.length < MAX_EVENTS) {
      eventQueue.push({
        type: 'keyup',
        data: { code: e.code, key: e.key },
        timestamp: performance.now()
      });
    }
  });

  // Mouse events - attach to canvas
  canvas.addEventListener('mousemove', (e: MouseEvent) => {
    if (eventQueue.length < MAX_EVENTS) {
      const rect = canvas.getBoundingClientRect();
      eventQueue.push({
        type: 'mousemove',
        data: {
          x: e.clientX - rect.left,
          y: e.clientY - rect.top,
          clientX: e.clientX,
          clientY: e.clientY
        },
        timestamp: performance.now()
      });
    }
  });

  canvas.addEventListener('mousedown', (e: MouseEvent) => {
    if (eventQueue.length < MAX_EVENTS) {
      eventQueue.push({
        type: 'mousedown',
        data: { button: e.button },
        timestamp: performance.now()
      });
    }
  });

  canvas.addEventListener('mouseup', (e: MouseEvent) => {
    if (eventQueue.length < MAX_EVENTS) {
      eventQueue.push({
        type: 'mouseup',
        data: { button: e.button },
        timestamp: performance.now()
      });
    }
  });

  canvas.addEventListener('wheel', (e: WheelEvent) => {
    if (eventQueue.length < MAX_EVENTS) {
      eventQueue.push({
        type: 'scroll',
        data: {
          deltaY: e.deltaY,
          deltaX: e.deltaX,
          deltaMode: e.deltaMode
        },
        timestamp: performance.now()
      });
    }
    e.preventDefault(); // Prevent page scroll
  });

  // Start RAF capture loop
  captureLoop();
}

/**
 * Stop capturing events
 */
export function stopEventCapture(): void {
  console.log('⏹️ Stopping event queue capture');
  isCapturing = false;
  if (rafId !== null) {
    cancelAnimationFrame(rafId);
    rafId = null;
  }
  eventQueue.length = 0; // Clear queue
}

/**
 * Drain all events from the queue (non-blocking)
 * Called by Rust/WASM between frames
 */
export function drainEvents(): InputEvent[] {
  // Splice removes and returns all events atomically
  return eventQueue.splice(0, eventQueue.length);
}

/**
 * Get current queue length (for debugging)
 */
export function getQueueLength(): number {
  return eventQueue.length;
}

/**
 * Check if queue is at capacity
 */
export function isQueueFull(): boolean {
  return eventQueue.length >= MAX_EVENTS;
}
