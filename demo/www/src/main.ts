// Import event queue system
import { startEventCapture, drainEvents, getQueueLength } from './eventQueue.ts';

// Expose drainEvents globally for WASM to call
// @ts-ignore
window.drainEvents = drainEvents;

// WASM exports (loaded dynamically with fallback)
let init: any, list_examples: any, run_example: any, set_continuous_rendering: any, process_events: any, reset_example: any;

let currentDemo: 'book' | 'other' = 'book';
let examplesManifest: any = null;
let animationFrameId: number | null = null;
let isContinuous = false;
let eventQueueMonitor: number | null = null;
let frameCount = 0;
let lastFpsUpdate = performance.now();
let lastFrameTime = performance.now();
let fpsHistory: number[] = [];

async function loadExamplesManifest() {
  try {
  const response = await fetch('/examples.json');
    if (response.ok) {
      examplesManifest = await response.json();
      console.log('📚 Loaded examples manifest');
    } else {
      console.warn('Manifest not found, falling back to runtime list');
    }
  } catch (e) {
    console.warn('Failed to load examples manifest:', e);
  }
}

function switchDemo(demo: 'book' | 'other') {
  currentDemo = demo;
  document.getElementById('btnBookExamples')?.classList.toggle('active', demo === 'book');
  document.getElementById('btnOtherExamples')?.classList.toggle('active', demo === 'other');
  populateExampleDropdown();
  runSelected();
}

function populateExampleDropdown() {
  const select = document.getElementById('exampleSelect') as HTMLSelectElement;
  select.innerHTML = '';

  if (currentDemo === 'book') {
    if (examplesManifest && examplesManifest.groups) {
      const groups = examplesManifest.groups as any[];
      const sortedGroups = [...groups].sort((a, b) => a.id.localeCompare(b.id, undefined, { numeric: true }));
      for (const group of sortedGroups) {
        const optgroup = document.createElement('optgroup');
        optgroup.label = `${group.id} - ${group.title}`;
        const examples = [...(group.examples || [])].sort((a, b) => a.id.localeCompare(b.id, undefined, { numeric: true }));
        for (const ex of examples) {
          const opt = document.createElement('option');
          opt.value = ex.id;
          opt.textContent = `${ex.id} - ${ex.title}`;
          optgroup.appendChild(opt);
        }
        select.appendChild(optgroup);
      }
      select.value = '1_2_1';
    } else {
      // Fallback: simple list
      const ids = list_examples();
      const sorted = [...ids].map(String).sort((a: string, b: string) => a.localeCompare(b, undefined, { numeric: true }));
      for (const id of sorted) {
        const opt = document.createElement('option');
        opt.value = id;
        opt.textContent = id;
        select.appendChild(opt);
      }
      if (sorted.length > 0) select.value = sorted[0];
    }
  } else {
    // Other examples (custom demos)
    const customExamples = [
      { id: 'cube', name: 'Rotating Cube' },
      { id: 'cylinder', name: 'Cylinder' },
      { id: 'tetrahedron', name: 'Tetrahedron' },
    ];

    for (const example of customExamples) {
      const opt = document.createElement('option');
      opt.value = example.id;
      opt.textContent = example.name;
      select.appendChild(opt);
    }
    select.value = 'cube';
  }
}

function stopContinuousRendering() {
  if (animationFrameId !== null) {
    cancelAnimationFrame(animationFrameId);
    animationFrameId = null;
    console.log('🛑 Stopped continuous rendering');
  }
  if (eventQueueMonitor !== null) {
    clearInterval(eventQueueMonitor);
    eventQueueMonitor = null;
  }
}

async function runSelectedContinuous() {
  const select = document.getElementById('exampleSelect') as HTMLSelectElement;
  const id = select.value;
  const canvas = document.getElementById('webglCanvas') as HTMLCanvasElement;

  // Reset FPS tracking
  frameCount = 0;
  lastFpsUpdate = performance.now();
  lastFrameTime = performance.now();
  fpsHistory = [];

  const renderFrame = () => {
    try {
      const frameStart = performance.now();

      // Process queued events before rendering (non-async)
      const eventStart = performance.now();
      if (typeof process_events !== 'undefined') {
        process_events();
      }
      const eventEnd = performance.now();
      const eventTime = eventEnd - eventStart;

      // Run example synchronously for better performance
      const renderStart = performance.now();
      run_example(canvas, id);
      const renderEnd = performance.now();
      const renderTime = renderEnd - renderStart;

      // Calculate frame time
      const frameEnd = performance.now();
      const frameDuration = frameEnd - frameStart;
      lastFrameTime = frameEnd;

      // Update FPS counter
      frameCount++;
      const timeSinceLastUpdate = frameEnd - lastFpsUpdate;
      if (timeSinceLastUpdate >= 500) {
        const fps = Math.round((frameCount / timeSinceLastUpdate) * 1000);
        (document.getElementById('fpsCounter') as HTMLElement).textContent = String(fps);
        (document.getElementById('frameTime') as HTMLElement).textContent = `${frameDuration.toFixed(2)}ms`;

        // Detailed timing breakdown
        console.log(`📊 FPS: ${fps} | Frame: ${frameDuration.toFixed(2)}ms (Event: ${eventTime.toFixed(2)}ms, Render: ${renderTime.toFixed(2)}ms)`);

        // Log if FPS is too low
        if (fps < 30) {
          console.warn(`⚠️ Low FPS detected: ${fps} fps (${frameDuration.toFixed(2)}ms per frame)`);
        }

        frameCount = 0;
        lastFpsUpdate = frameEnd;
      }

      if (isContinuous) {
        animationFrameId = requestAnimationFrame(renderFrame);
      }
    } catch (e) {
      console.error('Example failed:', e);
      const err = document.getElementById('error') as HTMLDivElement;
      err.textContent = `Example ${id} failed: ${(e as any)?.message || e}`;
      err.style.display = 'block';
      stopContinuousRendering();
    }
  };

  animationFrameId = requestAnimationFrame(renderFrame);

  // Monitor event queue length
  eventQueueMonitor = window.setInterval(() => {
    const queueLen = getQueueLength();
    (document.getElementById('queueLength') as HTMLElement).textContent = String(queueLen);

    // @ts-ignore
    if (typeof glwf_get_queue_length !== 'undefined') {
      // @ts-ignore
      const rustQueueLen = glwf_get_queue_length();
      if (rustQueueLen > 0) {
        console.log(`📊 Rust queue: ${rustQueueLen} events`);
      }
    }
  }, 100);
}

async function runSelected() {
  const select = document.getElementById('exampleSelect') as HTMLSelectElement;
  const id = select.value;
  const canvas = document.getElementById('webglCanvas') as HTMLCanvasElement;

  (document.getElementById('sampleName') as HTMLElement).textContent = id;

  // Stop any previous continuous rendering
  stopContinuousRendering();

  // **FIX**: Reset WASM state to force clean re-initialization
  if (typeof reset_example !== 'undefined') {
    reset_example();
    console.log('🔄 Reset example state');
  }

  try {
    // Clear error box
    const err = document.getElementById('error') as HTMLDivElement;
    err.style.display = 'none';
    err.textContent = '';

    // Camera examples (1_7_x) manage their own render loop internally
    // But in WASM they exit after one frame, so we call repeatedly via RAF
    const isCameraExample = id.startsWith('1_7_') ||
      id.startsWith('4_5_') ||
      id.startsWith('4_8') ||
      id.startsWith('4_11') ||
      id.startsWith('5_6');

    if (isCameraExample) {
      console.log('🎥 Camera example - using continuous RAF loop');
      isContinuous = true;

      // Enable continuous mode for better performance
      if (typeof set_continuous_rendering !== 'undefined') {
        set_continuous_rendering(true);
      }

      await runSelectedContinuous();
    } else {
      // Check continuous mode checkbox for non-camera examples
      const continuousCheckbox = document.getElementById('continuousMode') as HTMLInputElement | null;
      isContinuous = continuousCheckbox ? continuousCheckbox.checked : false;

      if (typeof set_continuous_rendering !== 'undefined') {
        set_continuous_rendering(isContinuous);
      }

      if (isContinuous) {
        console.log('🔄 Starting continuous rendering (requestAnimationFrame)');
        await runSelectedContinuous();
      } else {
        // Single frame render with input processing
        if (typeof process_events !== 'undefined') {
          process_events();
        }
        await run_example(canvas, id);
      }
    }
  } catch (e: any) {
    console.error('Example failed:', e);
    const err = document.getElementById('error') as HTMLDivElement;
    err.textContent = `Example ${id} failed: ${e?.message || e}`;
    err.style.display = 'block';
  }
}

async function run() {
  try {
    // Dynamically import WASM (prefer demo/pkg, fallback to external build via /@fs)
    try {
  const wasmAny: any = await import('../pkg/learn_opengl_wasm.js');
  ({ default: init, list_examples, run_example, set_continuous_rendering, process_events, reset_example } = wasmAny);
    } catch (e) {
      console.warn('Primary WASM import failed, falling back to external build:', e);
      // Use absolute fs path via Vite /@fs (allowed in vite.config.ts)
      const fallbackPath = '/@fs/C:/build/webglue/external/learn-opengl-wasm/demo/pkg/learn_opengl_wasm.js';
      const wasmAny: any = await import(fallbackPath);
  ({ default: init, list_examples, run_example, set_continuous_rendering, process_events, reset_example } = wasmAny);
    }

    // Load manifest first
    await loadExamplesManifest();

    // Initialize WASM
    await init();

    // Hide loading
    (document.getElementById('loading') as HTMLElement).style.display = 'none';

    // Show canvas and controls
    (document.getElementById('canvasWrapper') as HTMLElement).style.display = 'block';
    document.getElementById('controls')?.classList.remove('hidden');

    // Get canvas and start event capture
    const canvas = document.getElementById('webglCanvas') as HTMLCanvasElement;

    // Start event queue capture system
    startEventCapture(canvas);
    console.log('✅ Event queue system started');

    // Attach legacy event listeners for backward compatibility
    try {
      // @ts-ignore
      if (typeof glwf_attach_default_event_listeners !== 'undefined') {
        // @ts-ignore
        glwf_attach_default_event_listeners('webglCanvas');
      }
    } catch (e) {
      console.warn('Failed to attach legacy input listeners:', e);
    }

    // Populate dropdown with book examples by default
    populateExampleDropdown();

    // Auto-run when dropdown selection changes
    const select = document.getElementById('exampleSelect') as HTMLSelectElement;
    select.addEventListener('change', runSelected);

    // Add listener for continuous mode checkbox
    const continuousCheckbox = document.getElementById('continuousMode') as HTMLInputElement | null;
    if (continuousCheckbox) {
      continuousCheckbox.addEventListener('change', () => {
        // Toggle continuous rendering mode without resetting the example
        const wasRunning = isContinuous;
        isContinuous = continuousCheckbox.checked;
        
        if (typeof set_continuous_rendering !== 'undefined') {
          set_continuous_rendering(isContinuous);
        }

        if (isContinuous && !wasRunning) {
          // Start continuous rendering
          console.log('🔄 Starting continuous rendering (requestAnimationFrame)');
          runSelectedContinuous();
        } else if (!isContinuous && wasRunning) {
          // Stop continuous rendering
          console.log('⏸️ Stopping continuous rendering');
          stopContinuousRendering();
        }
      });
    }

    // Run the default example
    await runSelected();

    console.log('✅ WASM initialized; examples ready to run');
  } catch (err: any) {
    console.error('❌ Failed to initialize renderer:', err);
    (document.getElementById('loading') as HTMLElement).style.display = 'none';
    const errorDiv = document.getElementById('error') as HTMLDivElement;
    errorDiv.textContent = `Failed to initialize: ${err.message || err}`;
    errorDiv.style.display = 'block';
  }
}

function toggleFullscreen() {
  const canvas = document.getElementById('webglCanvas') as HTMLCanvasElement;
  if (!document.fullscreenElement) {
    canvas.requestFullscreen();
  } else {
    document.exitFullscreen();
  }
}

// Make functions globally available
// @ts-ignore
window.toggleFullscreen = toggleFullscreen;
// @ts-ignore
window.switchDemo = switchDemo;

// Start when DOM is ready
run();
