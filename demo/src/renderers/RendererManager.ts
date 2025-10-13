import { CubeRenderer } from './CubeRenderer';
import { CylinderRenderer } from './CylinderRenderer';
import { TetrahedronRenderer } from './TetrahedronRenderer';
import { BaseRenderer } from './BaseRenderer';

/**
 * Manages multiple shape renderers
 * Ensures only one renderer is active at a time
 */
export class RendererManager {
    private renderers: Map<string, BaseRenderer>;
    private activeRenderer: string = 'cube';
    
    constructor() {
        // Initialize all renderers
        this.renderers = new Map<string, BaseRenderer>([
            ['cube', new CubeRenderer()],
            ['cylinder', new CylinderRenderer()],
            ['tetrahedron', new TetrahedronRenderer()]
        ]);
        
        // Activate the default renderer (cube)
        this.switchTo('cube');
    }
    
    /**
     * Switch to a different shape renderer
     */
    switchTo(shape: string): void {
        if (!this.renderers.has(shape)) {
            console.error(`Unknown shape: ${shape}`);
            return;
        }
        
        if (this.activeRenderer === shape) {
            console.log(`${shape} is already active`);
            return;
        }
        
        console.log(`🔄 Switching from ${this.activeRenderer} to ${shape}`);
        
        // Deactivate current renderer
        const currentRenderer = this.renderers.get(this.activeRenderer);
        if (currentRenderer) {
            currentRenderer.deactivate();
        }
        
        // Activate new renderer
        const newRenderer = this.renderers.get(shape);
        if (newRenderer) {
            newRenderer.activate();
        }
        
        this.activeRenderer = shape;
    }
    
    /**
     * Get the currently active renderer
     */
    getActive(): BaseRenderer | undefined {
        return this.renderers.get(this.activeRenderer);
    }
    
    /**
     * Get a specific renderer
     */
    getRenderer(shape: string): BaseRenderer | undefined {
        return this.renderers.get(shape);
    }
    
    /**
     * Get all renderers' state
     */
    getState() {
        const state: Record<string, any> = {
            active: this.activeRenderer,
            renderers: {}
        };
        
        this.renderers.forEach((renderer, name) => {
            state.renderers[name] = renderer.getState();
        });
        
        return state;
    }
    
    /**
     * Pause all renderers (e.g., when window is minimized)
     */
    pauseAll(): void {
        console.log('⏸️  Pausing all renderers');
        this.renderers.forEach(renderer => renderer.pause());
    }
    
    /**
     * Resume the active renderer (e.g., when window is restored)
     */
    resumeActive(): void {
        console.log('▶️  Resuming active renderer');
        const active = this.getActive();
        if (active) {
            active.resume();
        }
    }
}
