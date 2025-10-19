import { test, expect, type Page } from '@playwright/test';
import * as fs from 'fs';

// All example IDs from learn-opengl-wasm
const CHAPTER_1_EXAMPLES = [
  '1_1_1', '1_1_2', '1_2_1', '1_2_2', '1_2_3', '1_2_4', '1_2_5',
  '1_3_1', '1_3_2', '1_3_3', '1_4_1', '1_4_2', '1_5_1',
  '1_6_1', '1_6_2', '1_6_3', '1_7_1', '1_7_2', '1_7_3', '1_7_4'
];

const CHAPTER_2_EXAMPLES = ['2_1', '2_2_1', '2_2_2', '2_3_1', '2_4_1', '2_4_2', '2_5_1', '2_5_2', '2_5_3', '2_5_4', '2_6'];
const CHAPTER_3_EXAMPLES = ['3_1'];
const CHAPTER_4_EXAMPLES = ['4_1_1', '4_1_2', '4_2', '4_3_1', '4_3_2', '4_5_1', '4_6_1', '4_6_2', '4_8', '4_9_1', '4_9_2', '4_9_3', '4_10_1', '4_10_2', '4_10_3', '4_11'];
const CHAPTER_5_EXAMPLES = ['5_1', '5_2', '5_4', '5_6'];
const CHAPTER_6_EXAMPLES = ['6_1_1', '6_1_2'];
const CHAPTER_7_EXAMPLES = ['7_1'];

interface ExampleResult {
  id: string;
  success: boolean;
  hasErrors: boolean;
  errors: string[];
  shaderCompileSuccess: boolean;
  programLinkSuccess: boolean;
  screenshot: string;
}

async function selectExample(page: Page, exampleId: string) {
  await page.selectOption('select', exampleId);
  // Wait for example to load and render
  await page.waitForTimeout(500);
}

async function getConsoleMessages(page: Page) {
  const messages: { type: string; text: string }[] = [];
  page.on('console', msg => {
    messages.push({ type: msg.type(), text: msg.text() });
  });
  return messages;
}

async function analyzeExample(page: Page, exampleId: string): Promise<ExampleResult> {
  const consoleErrors: string[] = [];
  const consoleLogs: string[] = [];
  
  // Must attach listeners BEFORE any page actions
  const errorListener = (msg: any) => {
    if (msg.type() === 'error') {
      consoleErrors.push(msg.text());
    }
  };
  
  const logListener = (msg: any) => {
    consoleLogs.push(msg.text());
  };
  
  page.on('console', errorListener);
  page.on('console', logListener);

  // Now select the example
  await selectExample(page, exampleId);

  // Check for shader compilation success
  const shaderLogs = consoleLogs.filter(log => log.includes('CompileShader'));
  const shaderCompileSuccess = shaderLogs.some(log => log.includes('Compile status: true'));
  
  // Check for program linking success
  const linkLogs = consoleLogs.filter(log => log.includes('LinkProgram'));
  const programLinkSuccess = linkLogs.some(log => log.includes('Link status: true'));

  // Take screenshot
  const screenshotPath = `test-results/screenshots/${exampleId}.png`;
  await page.screenshot({ path: screenshotPath, fullPage: false });
  
  // Clean up listeners
  page.off('console', errorListener);
  page.off('console', logListener);

  return {
    id: exampleId,
    success: shaderCompileSuccess && programLinkSuccess && consoleErrors.length === 0,
    hasErrors: consoleErrors.length > 0,
    errors: consoleErrors,
    shaderCompileSuccess,
    programLinkSuccess,
    screenshot: screenshotPath
  };
}

test.describe('Chapter 1 Examples', () => {
  test.beforeEach(async ({ page }) => {
    await page.goto('http://localhost:5173');
    await page.waitForLoadState('networkidle');
  });

  for (const exampleId of CHAPTER_1_EXAMPLES) {
    test(`${exampleId} should render without errors`, async ({ page }) => {
      const result = await analyzeExample(page, exampleId);
      
      console.log(`\n📊 Example ${exampleId}:`);
      console.log(`  ✅ Shader Compile: ${result.shaderCompileSuccess}`);
      console.log(`  ✅ Program Link: ${result.programLinkSuccess}`);
      console.log(`  ❌ Errors: ${result.errors.length}`);
      if (result.errors.length > 0) {
        console.log(`  📝 Error details:`);
        result.errors.forEach(err => console.log(`     ${err}`));
      }

      expect(result.shaderCompileSuccess, 'Shader should compile successfully').toBe(true);
      expect(result.programLinkSuccess, 'Program should link successfully').toBe(true);
      expect(result.hasErrors, 'Should not have console errors').toBe(false);
    });
  }
});

test.describe('Chapter 2+ Examples - Discovery Mode', () => {
  test.beforeEach(async ({ page }) => {
    await page.goto('http://localhost:5173');
    await page.waitForLoadState('networkidle');
  });

  const allChapters = [
    ...CHAPTER_2_EXAMPLES,
    ...CHAPTER_3_EXAMPLES,
    ...CHAPTER_4_EXAMPLES,
    ...CHAPTER_5_EXAMPLES,
    ...CHAPTER_6_EXAMPLES,
    ...CHAPTER_7_EXAMPLES
  ];

  test('Discover missing GL functions', async ({ page }) => {
    const missingFunctions = new Set<string>();
    const missingConstants = new Set<string>();

    for (const exampleId of allChapters) {
      const result = await analyzeExample(page, exampleId);
      
      // Parse errors for missing functions/constants
      result.errors.forEach(error => {
        // Look for patterns like "gl::CONSTANT" or "GL::Function"
        const constMatch = error.match(/gl::([A-Z_]+)/g);
        const funcMatch = error.match(/GL::(\w+)/g);
        
        if (constMatch) constMatch.forEach(c => missingConstants.add(c));
        if (funcMatch) funcMatch.forEach(f => missingFunctions.add(f));
      });
    }

    console.log('\n🔍 Missing GL Functions:');
    Array.from(missingFunctions).sort().forEach(f => console.log(`  - ${f}`));
    
    console.log('\n🔍 Missing GL Constants:');
    Array.from(missingConstants).sort().forEach(c => console.log(`  - ${c}`));

    // Write to file for reference
    const report = {
      timestamp: new Date().toISOString(),
      missingFunctions: Array.from(missingFunctions).sort(),
      missingConstants: Array.from(missingConstants).sort()
    };
    fs.writeFileSync('test-results/missing-gl-api.json', JSON.stringify(report, null, 2));
  });
});
