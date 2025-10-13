import { invoke } from '@tauri-apps/api/core';
import { BaseRenderer } from './BaseRenderer';

/**
 * Tetrahedron renderer - renders a rotating tetrahedron (4-sided pyramid)
 */
export class TetrahedronRenderer extends BaseRenderer {
    constructor() {
        super('Tetrahedron');
    }
    
    protected render(): void {
        // The actual GL rendering happens in Rust
        // This just tracks the animation state
    }
    
    protected async notifyRustResume(): Promise<void> {
        try {
            await invoke('resume_shape_renderer', { shape: 'tetrahedron' });
        } catch (e) {
            console.error('Failed to resume tetrahedron renderer:', e);
        }
    }
    
    protected async notifyRustPause(): Promise<void> {
        try {
            await invoke('pause_shape_renderer', { shape: 'tetrahedron' });
        } catch (e) {
            console.error('Failed to pause tetrahedron renderer:', e);
        }
    }
}
