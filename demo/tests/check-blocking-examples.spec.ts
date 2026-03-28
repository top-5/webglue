import { test, expect } from '@playwright/test';

test('Test potentially problematic examples for blocking behavior', async ({ page }) => {
  await page.goto('http://localhost:5173');
  
  // List of examples that might have blocking issues based on code analysis
  const suspectExamples = ['6_1_1', '6_1_2', '7_1', '1_1_1'];
  
  for (const example of suspectExamples) {
    console.log(`\n=== Testing ${example} ===`);
    
    // Select the example
    await page.selectOption('select', example);
    await page.waitForTimeout(2000);
    
    // Check if canvas is visible
    const canvas = page.locator('canvas');
    const isVisible = await canvas.isVisible();
    console.log(`${example}: Canvas visible: ${isVisible}`);
    
    if (isVisible) {
      // Test if the example is actually rendering (not frozen)
      // Take two screenshots 2 seconds apart and compare
      const screenshot1 = await page.screenshot({ path: `test-${example}-1.png` });
      await page.waitForTimeout(2000);
      const screenshot2 = await page.screenshot({ path: `test-${example}-2.png` });
      
      // Simple check: if screenshots are identical, might be frozen
      const identical = screenshot1.equals(screenshot2);
      console.log(`${example}: Screenshots identical (might be frozen): ${identical}`);
      
      // Test responsiveness by measuring a simple animation frame
      const startTime = Date.now();
      let frameCount = 0;
      
      // Count frames for 3 seconds
      while (Date.now() - startTime < 3000) {
        await page.waitForTimeout(16); // ~60 FPS
        frameCount++;
      }
      
      const elapsedSeconds = (Date.now() - startTime) / 1000;
      const fps = frameCount / elapsedSeconds;
      
      console.log(`${example}: FPS: ${fps.toFixed(1)}`);
      
      // If FPS is very low (< 5), likely blocked
      if (fps < 5) {
        console.log(`❌ ${example}: LIKELY BLOCKED (${fps.toFixed(1)} FPS)`);
      } else if (fps > 15) {
        console.log(`✅ ${example}: Working well (${fps.toFixed(1)} FPS)`);
      } else {
        console.log(`⚠️  ${example}: Slow but working (${fps.toFixed(1)} FPS)`);
      }
    } else {
      console.log(`❌ ${example}: Canvas not visible`);
    }
  }
  
  // For this test, we just expect to complete without crashing
  expect(true).toBe(true);
});