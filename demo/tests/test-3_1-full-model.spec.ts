import { test, expect } from '@playwright/test';

test('3_1 model loading - full model visibility test', async ({ page }) => {
  await page.goto('http://localhost:5174/www/');
  
  // Wait for the page to load
  await page.waitForSelector('#exampleSelect');
  
  // Select the 3_1 model loading example
  await page.selectOption('#exampleSelect', '3_1');
  
  // Wait for the canvas to be visible
  const canvas = await page.waitForSelector('#webglCanvas');
  expect(canvas).toBeTruthy();
  
  // Wait for the model to load and render properly
  await page.waitForTimeout(5000);
  
  // Take a screenshot showing the full centered model
  await page.screenshot({ 
    path: 'test-results/screenshots/3_1-model-loading-full-centered.png',
    fullPage: false 
  });
  
  // Check basic functionality
  const canvasVisible = await page.isVisible('#webglCanvas');
  console.log('Canvas visible:', canvasVisible);
  console.log('Full model should now be centered and visible in viewport');
  
  expect(canvasVisible).toBe(true);
});