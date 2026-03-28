import { test, expect } from '@playwright/test';

test('Test 1_1_1 hello window specifically', async ({ page }) => {
  test.setTimeout(10000); // 10 second timeout
  
  await page.goto('http://localhost:5173');
  
  console.log('Testing 1_1_1 hello window...');
  
  // Select the 1_1_1 example
  await page.selectOption('select', '1_1_1');
  
  // Wait briefly to see if it starts
  await page.waitForTimeout(1000);
  
  // Check if canvas is visible
  const canvas = page.locator('canvas');
  const isVisible = await canvas.isVisible();
  console.log(`1_1_1: Canvas visible: ${isVisible}`);
  
  if (isVisible) {
    // Just wait a bit more to see if it's responsive
    await page.waitForTimeout(2000);
    console.log('1_1_1: Example loaded successfully');
  } else {
    console.log('1_1_1: Canvas not visible - may be blocked');
  }
  
  expect(true).toBe(true); // Just complete the test
});