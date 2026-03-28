import { test, expect } from '@playwright/test';

test('Debug 5_6 HDR Performance', async ({ page }) => {
  // Navigate to the demo page
  await page.goto('http://localhost:5173');
  
  // Wait for WASM to load
  await page.waitForSelector('#controls:not(.hidden)', { timeout: 10000 });
  
  // Select the 5_6 HDR example
  await page.selectOption('#exampleSelect', '5_6');
  
  // Wait for example to load
  await page.waitForTimeout(2000);
  
  // Enable continuous rendering to measure FPS
  await page.check('#continuousMode');
  
  // Collect performance metrics over 10 seconds
  const metrics = [];
  const startTime = Date.now();
  
  while (Date.now() - startTime < 10000) {
    // Get FPS from the page
    const fps = await page.textContent('#fpsCounter');
    const frameTime = await page.textContent('#frameTime');
    const queueLength = await page.textContent('#queueLength');
    
    metrics.push({
      time: Date.now() - startTime,
      fps: parseInt(fps || '0'),
      frameTime: parseFloat(frameTime?.replace('ms', '') || '0'),
      queueLength: parseInt(queueLength || '0')
    });
    
    await page.waitForTimeout(500);
  }
  
  // Log performance analysis
  console.log('=== 5_6 HDR Performance Analysis ===');
  console.log(`Total metrics collected: ${metrics.length}`);
  
  const avgFps = metrics.reduce((sum, m) => sum + m.fps, 0) / metrics.length;
  const avgFrameTime = metrics.reduce((sum, m) => sum + m.frameTime, 0) / metrics.length;
  const maxFrameTime = Math.max(...metrics.map(m => m.frameTime));
  const minFps = Math.min(...metrics.filter(m => m.fps > 0).map(m => m.fps));
  
  console.log(`Average FPS: ${avgFps.toFixed(2)}`);
  console.log(`Average Frame Time: ${avgFrameTime.toFixed(2)}ms`);
  console.log(`Max Frame Time: ${maxFrameTime.toFixed(2)}ms`);
  console.log(`Min FPS: ${minFps}`);
  
  // Check if performance is acceptable
  expect(avgFps).toBeGreaterThan(15); // Should be better than 15 FPS
  expect(avgFrameTime).toBeLessThan(100); // Should be under 100ms per frame
  
  // Also check console for errors
  const errors = [];
  page.on('console', msg => {
    if (msg.type() === 'error') {
      errors.push(msg.text());
    }
  });
  
  expect(errors.length).toBe(0);
});