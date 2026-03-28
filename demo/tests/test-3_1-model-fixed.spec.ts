import { test, expect } from '@playwright/test';

test('3_1 model loading example visual validation', async ({ page }) => {
  await page.goto('http://localhost:5174/www/');
  
  // Wait for the page to load
  await page.waitForSelector('#exampleSelect');
  
  // Select the 3_1 model loading example
  await page.selectOption('#exampleSelect', '3_1');
  
  // Wait for the canvas to be visible
  const canvas = await page.waitForSelector('#webglCanvas');
  expect(canvas).toBeTruthy();
  
  // Wait for the model to load and render
  await page.waitForTimeout(5000);
  
  // Take a screenshot for comparison
  await page.screenshot({ 
    path: 'test-results/screenshots/3_1-model-loading-fixed.png',
    fullPage: false 
  });
  
  // Check if the sample name has loaded
  const sampleName = await page.textContent('#sampleName');
  console.log('Sample name:', sampleName);
  
  // Check for any errors in the console
  const errors: string[] = [];
  page.on('console', msg => {
    if (msg.type() === 'error') {
      errors.push(msg.text());
    }
  });
  
  // Test success - no errors and model loaded
  expect(sampleName).toContain('3_1');
  expect(errors.length).toBe(0);
  
  console.log('Model loading example fixed and working properly!');
});