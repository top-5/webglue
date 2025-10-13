import { invoke } from '@tauri-apps/api/core';
import { BaseRenderer } from './BaseRenderer';

/**
 * Cube renderer - renders a rotating RGB cube
 */
export class CubeRenderer extends BaseRenderer {
    constructor() {
        super('Cube');
    }
    
    protected render(): void {
        // The actual GL rendering happens in Rust
        // This just tracks the animation state
        // In the future, we could send rotation updates here
    }
    
    protected async notifyRustResume(): Promise<void> {
        try {
            await invoke('resume_shape_renderer', { shape: 'cube' });
        } catch (e) {
            console.error('Failed to resume cube renderer:', e);
        }
    }
    
    protected async notifyRustPause(): Promise<void> {
        try {
            await invoke('pause_shape_renderer', { shape: 'cube' });
        } catch (e) {
            console.error('Failed to pause cube renderer:', e);
        }
    }
    
    /**
     * Set rotation speed
     */
    setRotationSpeed(speed: number): void {
        invoke('set_rotation_speed', { shape: 'cube', speed }).catch(console.error);
    }
}
