import { invoke } from '@tauri-apps/api/core';
import { BaseRenderer } from './BaseRenderer';

/**
 * Cylinder renderer - renders a rotating cylinder
 */
export class CylinderRenderer extends BaseRenderer {
    constructor() {
        super('Cylinder');
    }
    
    protected render(): void {
        // The actual GL rendering happens in Rust
        // This just tracks the animation state
    }
    
    protected async notifyRustResume(): Promise<void> {
        try {
            await invoke('resume_shape_renderer', { shape: 'cylinder' });
        } catch (e) {
            console.error('Failed to resume cylinder renderer:', e);
        }
    }
    
    protected async notifyRustPause(): Promise<void> {
        try {
            await invoke('pause_shape_renderer', { shape: 'cylinder' });
        } catch (e) {
            console.error('Failed to pause cylinder renderer:', e);
        }
    }
}
