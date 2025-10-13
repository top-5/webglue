// Base figure trait for all geometry renderers

pub trait BaseFigure {
    /// Get the name of this sample for display
    fn name(&self) -> &str;
    
    /// Initialize the figure (create buffers, shaders, etc.)
    fn init(&mut self);
    
    /// Render the figure
    fn render(&self);
    
    /// Update animation state
    fn update(&mut self, delta_time: f32);
    
    /// Clean up resources
    fn cleanup(&mut self);
}
