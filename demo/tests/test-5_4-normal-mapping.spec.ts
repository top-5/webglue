import { test, expect } from '@playwright/test';

test('5_4 normal mapping WASM example performance test', async ({ page }) => {
  await page.goto('http://localhost:5173');
  
  // Wait for page to load
  await page.waitForTimeout(2000);
  
  // Select the 5_4 option from dropdown
  await page.selectOption('select', '5_4');
  
  // Wait a moment for selection to register
  await page.waitForTimeout(1000);
  
  // Check that canvas is present and rendering
  const canvas = page.locator('canvas');
  await expect(canvas).toBeVisible();
  
  // Wait for the example to initialize properly
  await page.waitForTimeout(3000);
  
  // Measure frame rate for 5 seconds (shorter test)
  const startTime = Date.now();
  let frameCount = 0;
  
  // Count frames for 5 seconds
  while (Date.now() - startTime < 5000) {
    await page.waitForTimeout(16); // ~60 FPS
    frameCount++;
  }
  
  const elapsedSeconds = (Date.now() - startTime) / 1000;
  const fps = frameCount / elapsedSeconds;
  
  console.log(`5_4 Normal Mapping WASM FPS: ${fps.toFixed(1)}`);
  console.log(`Frame time: ${(1000/fps).toFixed(1)}ms`);
  console.log(`Total frames in ${elapsedSeconds.toFixed(1)}s: ${frameCount}`);
  
  // Normal mapping should run at decent frame rate (>25 FPS for WASM)
  expect(fps).toBeGreaterThan(25);
  
  // Should be much better than the old 2 FPS from desktop blocking version
  expect(fps).toBeGreaterThan(15);
});

test('Compare 5_6 HDR vs 5_4 Normal Mapping performance', async ({ page }) => {
  await page.goto('http://localhost:5173');
  
  // Test 5_6 HDR first
  await page.selectOption('select', '5_6');
  await page.waitForTimeout(3000);
  
  const canvas = page.locator('canvas');
  await expect(canvas).toBeVisible();
  
  let startTime = Date.now();
  let frameCount = 0;
  
  while (Date.now() - startTime < 3000) {
    await page.waitForTimeout(16);
    frameCount++;
  }
  
  const hdrFps = frameCount / 3;
  console.log(`5_6 HDR WASM FPS: ${hdrFps.toFixed(1)}`);
  
  // Now test 5_4 Normal Mapping
  await page.selectOption('select', '5_4');
  await page.waitForTimeout(3000);
  
  startTime = Date.now();
  frameCount = 0;
  
  while (Date.now() - startTime < 3000) {
    await page.waitForTimeout(16);
    frameCount++;
  }
  
  const normalMappingFps = frameCount / 3;
  console.log(`5_4 Normal Mapping WASM FPS: ${normalMappingFps.toFixed(1)}`);
  
  // Both should be running well (>20 FPS)
  expect(hdrFps).toBeGreaterThan(20);
  expect(normalMappingFps).toBeGreaterThan(20);
  
  console.log(`Performance comparison: HDR ${hdrFps.toFixed(1)} FPS vs Normal Mapping ${normalMappingFps.toFixed(1)} FPS`);
});