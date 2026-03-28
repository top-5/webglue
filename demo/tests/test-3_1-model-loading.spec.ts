import { test, expect } from '@playwright/test';

test('3_1 model loading example viewport test', async ({ page }) => {
  await page.goto('http://localhost:5174/www/');
  
  // Wait for the page to load
  await page.waitForSelector('#exampleSelect');
  
  // Select the 3_1 model loading example
  await page.selectOption('#exampleSelect', '3_1');
  
  // Wait for the canvas to be visible
  const canvas = await page.waitForSelector('#webglCanvas');
  expect(canvas).toBeTruthy();
  
  // Wait for the model to load and render
  await page.waitForTimeout(3000);
  
  // Take a screenshot for manual inspection
  await page.screenshot({ 
    path: 'test-results/screenshots/3_1-model-loading-viewport.png',
    fullPage: false 
  });
  
  // Check basic functionality
  const canvasVisible = await page.isVisible('#webglCanvas');
  console.log('Canvas visible:', canvasVisible);
  
  // Log any console errors
  page.on('console', msg => {
    if (msg.type() === 'error') {
      console.log('Console error:', msg.text());
    }
  });
  
  // Test success
  expect(canvasVisible).toBe(true);
});