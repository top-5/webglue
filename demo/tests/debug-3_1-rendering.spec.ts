import { test, expect } from '@playwright/test';

test.describe('3_1 Model Loading Debug', () => {
  test('Debug model rendering with detailed console logs', async ({ page }) => {
    // Listen to console messages
    page.on('console', msg => {
      console.log(`Browser console: ${msg.text()}`);
    });
    
    // Listen to page errors
    page.on('pageerror', err => {
      console.log(`Page error: ${err.message}`);
    });

    // Navigate to the page
    await page.goto('http://localhost:5174/www/');
    
    // Wait for the page to load
    await page.waitForLoadState('networkidle');
    
    // Take initial screenshot
    await page.screenshot({ path: 'test-results/screenshots/debug-initial-page.png' });
    
    // Check if canvas exists
    const canvas = page.locator('#webglCanvas');
    await expect(canvas).toBeVisible();
    console.log('Canvas is visible');
    
    // Select the 3_1 example
    console.log('Selecting 3_1 example...');
    await page.selectOption('#exampleSelect', '3_1');
    
    // Wait a bit for the example to load
    await page.waitForTimeout(2000);
    
    // Take screenshot after selection
    await page.screenshot({ path: 'test-results/screenshots/debug-after-selection.png' });
    
    // Wait for WebGL to initialize and render
    console.log('Waiting for WebGL rendering...');
    await page.waitForTimeout(3000);
    
    // Check canvas size and WebGL context
    const canvasInfo = await page.evaluate(() => {
      const canvas = document.getElementById('webglCanvas') as HTMLCanvasElement;
      if (!canvas) return { error: 'Canvas not found' };
      
      const gl = canvas.getContext('webgl2') || canvas.getContext('webgl');
      return {
        width: canvas.width,
        height: canvas.height,
        clientWidth: canvas.clientWidth,
        clientHeight: canvas.clientHeight,
        hasWebGLContext: !!gl,
        webglError: gl ? null : 'No WebGL context'
      };
    });
    
    console.log('Canvas info:', canvasInfo);
    
    // Take final screenshot
    await page.screenshot({ path: 'test-results/screenshots/debug-final-render.png' });
    
    // Check if model is actually being rendered by looking at pixel data
    const hasContent = await page.evaluate(() => {
      const canvas = document.getElementById('webglCanvas') as HTMLCanvasElement;
      if (!canvas) return false;
      
      const gl = canvas.getContext('webgl2') || canvas.getContext('webgl');
      if (!gl) return false;
      
      // Read pixel data from center of canvas
      const width = canvas.width;
      const height = canvas.height;
      const centerX = Math.floor(width / 2);
      const centerY = Math.floor(height / 2);
      
      const pixels = new Uint8Array(4);
      gl.readPixels(centerX, centerY, 1, 1, gl.RGBA, gl.UNSIGNED_BYTE, pixels);
      
      // Check if pixel is not just background color (likely black: 0,0,0,255)
      const isNotBlack = pixels[0] > 10 || pixels[1] > 10 || pixels[2] > 10;
      
      return {
        centerPixel: Array.from(pixels),
        hasNonBlackContent: isNotBlack,
        canvasSize: { width, height }
      };
    });
    
    console.log('Render check:', hasContent);
    
    // Get recent console messages for debugging
    const logs = await page.evaluate(() => {
      // This will capture any console.log messages from the app
      return window.console || 'No console access';
    });
    
    // Expected: Model should be visible (non-black pixels in center)
    if (typeof hasContent === 'object' && hasContent.hasNonBlackContent !== undefined) {
      expect(hasContent.hasNonBlackContent).toBe(true);
    } else {
      throw new Error('Failed to get canvas render information');
    }
  });
});