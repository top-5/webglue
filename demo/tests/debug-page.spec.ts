import { test } from '@playwright/test';

test('debug page structure', async ({ page }) => {
  await page.goto('http://localhost:5173');
  
  // Wait for page to load
  await page.waitForTimeout(3000);
  
  // Take a screenshot to see the page
  await page.screenshot({ path: 'page-structure.png' });
  
  // Get page content for analysis
  const content = await page.content();
  console.log('Page content length:', content.length);
  
  // Look for selects
  const selects = await page.locator('select').count();
  console.log('Number of select elements:', selects);
  
  if (selects > 0) {
    const selectHTML = await page.locator('select').first().innerHTML();
    console.log('First select options:', selectHTML);
  }
  
  // Look for buttons
  const buttons = await page.locator('button').count();
  console.log('Number of button elements:', buttons);
  
  if (buttons > 0) {
    for (let i = 0; i < buttons; i++) {
      const buttonText = await page.locator('button').nth(i).textContent();
      console.log(`Button ${i}: "${buttonText}"`);
    }
  }
});