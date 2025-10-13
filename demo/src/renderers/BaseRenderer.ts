/**
 * Base class for GL shape renderers
 * Each renderer runs in its own context and can be paused/resumed
 */
export abstract class BaseRenderer {
    protected isActive: boolean = false;
    protected isPaused: boolean = true;
    protected animationFrameId: number | null = null;
    
    constructor(public readonly name: string) {}
    
    /**
     * Resume rendering (start animation loop)
     */
    resume(): void {
        if (!this.isPaused) return;
        
        this.isPaused = false;
        console.log(`▶️  ${this.name} renderer resumed`);
        
        // Notify Rust to resume this renderer
        this.notifyRustResume();
        
        // Start animation loop if this is the active renderer
        if (this.isActive) {
            this.startAnimationLoop();
        }
    }
    
    /**
     * Pause rendering (stop animation loop)
     */
    pause(): void {
        if (this.isPaused) return;
        
        this.isPaused = true;
        console.log(`⏸️  ${this.name} renderer paused`);
        
        // Notify Rust to pause this renderer
        this.notifyRustPause();
        
        // Stop animation loop
        this.stopAnimationLoop();
    }
    
    /**
     * Activate this renderer (make it visible)
     */
    activate(): void {
        this.isActive = true;
        console.log(`✅ ${this.name} renderer activated`);
        
        // Resume rendering when activated
        this.resume();
    }
    
    /**
     * Deactivate this renderer (hide it)
     */
    deactivate(): void {
        this.isActive = false;
        console.log(`❌ ${this.name} renderer deactivated`);
        
        // Pause rendering when deactivated
        this.pause();
    }
    
    /**
     * Start the animation loop
     */
    protected startAnimationLoop(): void {
        if (this.animationFrameId !== null) return;
        
        const animate = () => {
            if (this.isPaused || !this.isActive) {
                this.animationFrameId = null;
                return;
            }
            
            this.render();
            this.animationFrameId = requestAnimationFrame(animate);
        };
        
        animate();
    }
    
    /**
     * Stop the animation loop
     */
    protected stopAnimationLoop(): void {
        if (this.animationFrameId !== null) {
            cancelAnimationFrame(this.animationFrameId);
            this.animationFrameId = null;
        }
    }
    
    /**
     * Render one frame (subclasses implement this)
     */
    protected abstract render(): void;
    
    /**
     * Notify Rust backend to resume rendering
     */
    protected abstract notifyRustResume(): void;
    
    /**
     * Notify Rust backend to pause rendering
     */
    protected abstract notifyRustPause(): void;
    
    /**
     * Get current state
     */
    getState() {
        return {
            name: this.name,
            isActive: this.isActive,
            isPaused: this.isPaused
        };
    }
}
