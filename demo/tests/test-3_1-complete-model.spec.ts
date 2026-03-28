import { test, expect } from '@playwright/test';

test('3_1 model loading - complete model with head visible', async ({ page }) => {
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
  
  // Take a screenshot showing the complete model including head
  await page.screenshot({ 
    path: 'test-results/screenshots/3_1-model-complete-with-head.png',
    fullPage: false 
  });
  
  // Check basic functionality
  const canvasVisible = await page.isVisible('#webglCanvas');
  console.log('Canvas visible:', canvasVisible);
  console.log('Complete nanosuit model should be visible including head');
  
  expect(canvasVisible).toBe(true);
});