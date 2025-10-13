import { invoke } from '@tauri-apps/api/core';
import { listen } from '@tauri-apps/api/event';
// import './utils/logger'; // BREAKS RENDERING - Winston console override causes issues
import { RendererManager } from './renderers/RendererManager';

// Global renderer manager
let rendererManager: RendererManager;

// Show menu bar as separate window overlay
async function showOverlay() {
    try {
        const result = await invoke('show_overlay');
        console.log('✅ Menu bar:', result);
        
        // CRITICAL: Update GL position after menu is shown
        // The menu window creation can trigger window layout changes
        setTimeout(() => {
            updateGLPosition();
        }, 50);
    } catch (e) {
        console.error('Failed to show menu bar:', e);
    }
}

// Auto-initialize compositor on load
async function initCompositor() {
    const glBtn = document.getElementById('glInitBtn');
    
    try {
        // Get the main window
        const { getCurrentWindow } = await import('@tauri-apps/api/window');
        const mainWindow = getCurrentWindow();
        
        // Initialize compositor layout
        await invoke('create_compositor_layout', { window: mainWindow });
        
        if (glBtn) {
            glBtn.textContent = '✓ GL Initialized';
            glBtn.style.background = 'rgba(0, 255, 0, 0.2)';
        }
        
        console.log('✅ OpenGL compositor initialized');
        
        // Position GL window to match placeholder (with small delay for DOM layout)
        setTimeout(() => {
            updateGLPosition();
        }, 50);
        
        // Setup continuous GL position updates during window resize
        let isResizing = false;
        let resizeAnimationFrame: number | null = null;
        
        const continuousUpdate = () => {
            if (isResizing) {
                updateGLPosition();
                resizeAnimationFrame = requestAnimationFrame(continuousUpdate);
            }
        };
        
        // Start continuous updates when resize begins
        window.addEventListener('resize', () => {
            if (!isResizing) {
                isResizing = true;
                continuousUpdate();
            }
        });
        
        // Stop continuous updates after resize ends (debounced)
        window.addEventListener('resize', debounce(() => {
            isResizing = false;
            if (resizeAnimationFrame) {
                cancelAnimationFrame(resizeAnimationFrame);
                resizeAnimationFrame = null;
            }
            // Final position update
            updateGLPosition();
        }, 100));
        
        // Wait a bit for GL to start rendering, then show menu bar
        setTimeout(async () => {
            await showOverlay();
        }, 100);
        
    } catch (e) {
        console.error('Failed to initialize compositor:', e);
        if (glBtn) {
            glBtn.textContent = '❌ GL Failed';
            glBtn.style.background = 'rgba(255, 0, 0, 0.2)';
        }
    }
}

// Toggle left drawer panel
async function toggleLeftDrawer() {
    try {
        const result = await invoke('toggle_left_drawer');
        console.log('✅ Left panel:', result);
    } catch (e) {
        console.error('Failed to toggle left panel:', e);
    }
}

// Toggle right drawer panel
async function toggleRightDrawer() {
    try {
        const result = await invoke('toggle_right_drawer');
        console.log('✅ Right panel:', result);
    } catch (e) {
        console.error('Failed to toggle right panel:', e);
    }
}

// Show modal dialog
async function showModalDialog() {
    try {
        const result = await invoke('show_modal_dialog');
        console.log('✅ Modal dialog:', result);
    } catch (e) {
        console.error('Failed to show modal dialog:', e);
    }
}

// Update GL position - FULLSCREEN, menu floats above
async function updateGLPosition() {
    const placeholder = document.getElementById('glPlaceholder');
    if (!placeholder) return;
    
    const rect = placeholder.getBoundingClientRect();
    
    // Update size display in placeholder
    const sizeDisplay = document.getElementById('glPlaceholderSize');
    if (sizeDisplay) {
        sizeDisplay.textContent = `${Math.round(rect.width)}x${Math.round(rect.height)}`;
    }
    
    try {
        // GL is FULLSCREEN - menu bar floats above as transparent overlay
        await invoke('update_gl_position', {
            x: Math.round(rect.left),
            y: Math.round(rect.top), // NO offset - GL is fullscreen
            width: Math.round(rect.width),
            height: Math.round(rect.height)
        });
    } catch (e) {
        console.error('Failed to update GL position:', e);
    }
}

// Debounce helper
function debounce<T extends (...args: any[]) => any>(
    func: T,
    wait: number
): (...args: Parameters<T>) => void {
    let timeout: ReturnType<typeof setTimeout> | null = null;
    return (...args: Parameters<T>) => {
        if (timeout) clearTimeout(timeout);
        timeout = setTimeout(() => func(...args), wait);
    };
}

// Initialize on load
window.addEventListener('DOMContentLoaded', async () => {
    console.log('🚀 App initialized');
    
    // Initialize renderer manager
    rendererManager = new RendererManager();
    console.log('✅ Renderer manager initialized:', rendererManager.getState());
    
    // Listen for menu actions from overlay window/component (FIRST, before creating menu)
    await listen('menu-action', (event: any) => {
        const action = event.payload?.action;
        console.log('📋 Menu action received in MAIN window:', action);
        
        switch (action) {
            case 'test-left':
            case 'toggleleft':
                toggleLeftDrawer();
                break;
            case 'test-right':
            case 'toggleright':
                toggleRightDrawer();
                break;
            case 'test-modal':
                showModalDialog();
                break;
            default:
                console.log('Unhandled menu action:', action);
        }
    });
    
    console.log('✅ Event listener registered for menu-action');
    
    // Auto-init compositor (menu bar will be shown after compositor is ready)
    initCompositor();
    
    // Periodic compositor debug dump (every 10 seconds)
    setInterval(async () => {
        try {
            const debug = await invoke('get_compositor_debug');
            console.log('🔍 Compositor State:\n', debug);
        } catch (e) {
            console.error('Failed to get compositor debug:', e);
        }
    }, 10000);
    
    // Setup UI handlers
    document.getElementById('toggleLeft')?.addEventListener('click', toggleLeftDrawer);
    document.getElementById('toggleRight')?.addEventListener('click', toggleRightDrawer);
    document.getElementById('showModalBtn')?.addEventListener('click', showModalDialog);
    
    // Setup tab bar interaction
    setupTabBar();
    
    // Listen for forwarded clicks from menu WebView
    listen('menu-click-forwarded', (event: any) => {
        const [x, y] = event.payload;
        console.log(`🖱️  Received forwarded click from menu: (${x}, ${y})`);
        
        // Find which tab was clicked based on coordinates
        const tabs = document.querySelectorAll('.tab');
        tabs.forEach((tab) => {
            const rect = tab.getBoundingClientRect();
            if (x >= rect.left && x <= rect.right && y >= rect.top && y <= rect.bottom) {
                console.log(`🎯 Forwarded click hits tab:`, tab.getAttribute('data-shape'));
                (tab as HTMLElement).click();
            }
        });
    });
});

// Tab bar functionality
function setupTabBar() {
    console.log('🔧 Setting up tab bar...');
    
    const tabs = document.querySelectorAll('.tab');
    console.log(`Found ${tabs.length} tabs`);
    
    tabs.forEach((tab, index) => {
        const shape = tab.getAttribute('data-shape');
        const computedStyle = window.getComputedStyle(tab);
        console.log(`Tab ${index} (${shape}):`, {
            pointerEvents: computedStyle.pointerEvents,
            display: computedStyle.display,
            visibility: computedStyle.visibility,
            zIndex: computedStyle.zIndex,
            position: computedStyle.position,
            top: computedStyle.top,
            left: computedStyle.left,
        });
        
        // Tab selection - switch between shape renderers
        tab.addEventListener('click', (event) => {
            console.log(`🖱️ Tab clicked!`, {
                shape,
                target: event.target,
                currentTarget: event.currentTarget,
                eventPhase: event.eventPhase,
                bubbles: event.bubbles,
            });
            
            if (!shape) {
                console.warn('Tab has no data-shape attribute');
                return;
            }
            
            // Update UI - remove active from all, add to clicked
            document.querySelectorAll('.tab').forEach(t => t.classList.remove('active'));
            tab.classList.add('active');
            
            // Switch renderer
            rendererManager.switchTo(shape);
            console.log(`📑 Switched to ${shape} renderer`);
            
            // Update GL position to ensure it's rendering in the correct area
            setTimeout(() => updateGLPosition(), 50);
        });
        
        console.log(`✅ Tab ${index} (${shape}) listener attached`);
    });
    
    // Check tab bar container styles
    const tabBarContainer = document.querySelector('.tab-bar-container');
    if (tabBarContainer) {
        const containerStyle = window.getComputedStyle(tabBarContainer);
        console.log('Tab bar container:', {
            pointerEvents: containerStyle.pointerEvents,
            zIndex: containerStyle.zIndex,
            position: containerStyle.position,
            marginTop: containerStyle.marginTop,
        });
    }
    
    // Check body styles
    const bodyStyle = window.getComputedStyle(document.body);
    console.log('Body element:', {
        pointerEvents: bodyStyle.pointerEvents,
        className: document.body.className,
    });
}

// ============================================================================
// GL RENDER MODE CONTROL - Overlay vs Underlay
// ============================================================================

// Get current GL render mode
async function getGLRenderMode(): Promise<string> {
    try {
        const mode = await invoke<string>('get_gl_render_mode');
        console.log('📊 Current GL render mode:', mode);
        return mode;
    } catch (e) {
        console.error('Failed to get GL render mode:', e);
        return 'Overlay'; // Default
    }
}

// Set GL render mode - 'overlay' or 'underlay'
async function setGLRenderMode(mode: 'overlay' | 'underlay') {
    try {
        // WARN: Underlay mode does NOT work with HWND-based WebView2
        // See docs/COMPOSITOR_ARCHITECTURE.md for explanation
        if (mode === 'underlay') {
            console.warn('⚠️  WARNING: Underlay mode is NOT FUNCTIONAL with current HWND-based compositor');
            console.warn('   WebView2 HWND controller and WGL child windows cannot blend as siblings.');
            console.warn('   See docs/COMPOSITOR_ARCHITECTURE.md for details and DirectComposition solution.');
            console.warn('   Continuing anyway for demonstration purposes...');
        }
        
        const result = await invoke<string>('set_gl_render_mode', { mode });
        console.log('🎨 GL render mode set:', result);
        
        // Update DOM classes for CSS styling
        const glPlaceholder = document.getElementById('glPlaceholder');
        const body = document.body;
        const html = document.documentElement;
        
        if (mode === 'underlay') {
            // Underlay mode: GL on BOTTOM, HTML is transparent "hole"
            // NOTE: This doesn't actually work - GL will still appear on top
            glPlaceholder?.classList.add('underlay-mode');
            body?.classList.add('underlay-mode');
            html?.classList.add('underlay-mode');
            console.log('🕳️  Underlay mode: HTML is now a transparent hole, GL renders underneath');
            console.log('   (But due to Windows architecture, GL still appears on top)');
        } else {
            // Overlay mode: GL on TOP (default)
            glPlaceholder?.classList.remove('underlay-mode');
            body?.classList.remove('underlay-mode');
            html?.classList.remove('underlay-mode');
            console.log('🔝 Overlay mode: GL renders on top of HTML');
        }
        
        // Force GL window repositioning to apply new z-order
        setTimeout(() => {
            updateGLPosition();
        }, 100);
        
        return result;
    } catch (e) {
        console.error('Failed to set GL render mode:', e);
        throw e;
    }
}

// Expose to window for console access
(window as any).getGLRenderMode = getGLRenderMode;
(window as any).setGLRenderMode = setGLRenderMode;

console.log('💡 GL Render Mode Control available:');
console.log('   getGLRenderMode() - Get current mode');
console.log('   setGLRenderMode("overlay") - GL on top (default, WORKS)');
console.log('   setGLRenderMode("underlay") - GL below (NON-FUNCTIONAL - see warning)');
console.log('   NOTE: Underlay requires DirectComposition - see docs/COMPOSITOR_ARCHITECTURE.md');
console.log('   setGLRenderMode("underlay") - GL on bottom, HTML transparent hole');
