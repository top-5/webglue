import { test, type Page } from '@playwright/test';
import { readFileSync, writeFileSync, existsSync, mkdirSync } from 'fs';
import { join } from 'path';

// Load examples from examples.json
interface Example {
  id: string;
  name: string;
  description: string;
  status: string;
  features: string[];
  notes?: string;
}

interface Chapter {
  id: number;
  name: string;
  description: string;
  examples: Example[];
}

interface ExamplesData {
  version: string;
  description: string;
  chapters: Chapter[];
  metadata: {
    totalExamples: number;
    workingExamples: number;
    notImplemented: number;
  };
}

// Load examples.json
const examplesJsonPath = join(process.cwd(), 'www', 'examples.json');
const examplesData: ExamplesData = JSON.parse(readFileSync(examplesJsonPath, 'utf-8'));

// Flatten all examples into a single array
const allExamples: Example[] = examplesData.chapters.flatMap(chapter => chapter.examples);

interface ExampleResult {
  id: string;
  name: string;
  status: string;
  timestamp: string;
  screenshot: string;
  logs: {
    info: string[];
    warnings: string[];
    errors: string[];
  };
  shaderCompileSuccess: boolean;
  programLinkSuccess: boolean;
}

async function captureExample(page: Page, example: Example): Promise<ExampleResult> {
  const logs = {
    info: [] as string[],
    warnings: [] as string[],
    errors: [] as string[]
  };
  
  // Attach console listeners
  const consoleListener = (msg: any) => {
    const text = msg.text();
    const type = msg.type();
    
    if (type === 'error') {
      logs.errors.push(text);
    } else if (type === 'warning') {
      logs.warnings.push(text);
    } else {
      logs.info.push(text);
    }
  };
  
  page.on('console', consoleListener);

  // Select the example
  await page.selectOption('select', example.id);
  
  // Wait for rendering
  await page.waitForTimeout(500);

  // Check for shader compilation
  const hasShaderCompileError = logs.errors.some(log => log.includes('Shader compile error'));
  const hasShaderErrors = logs.warnings.some(log => log.includes('program not valid')) || 
                         logs.warnings.some(log => log.includes('no valid shader program'));
  const shaderCompileSuccess = !hasShaderCompileError && !hasShaderErrors;
  
  // Check for program linking
  const hasProgramLinkError = logs.errors.some(log => log.includes('Program link error'));
  const programLinkSuccess = !hasProgramLinkError;

  // Capture screenshot
  const screenshotPath = `test-results/screenshots/${example.id}.png`;
  await page.screenshot({ path: screenshotPath, fullPage: false });
  
  // Clean up listener
  page.off('console', consoleListener);

  // Save logs to individual file
  const logPath = `test-results/logs/${example.id}.log`;
  const logContent = [
    `Example: ${example.id} - ${example.name}`,
    `Status: ${example.status}`,
    `Timestamp: ${new Date().toISOString()}`,
    `Shader Compile: ${shaderCompileSuccess ? '✅' : '❌'}`,
    `Program Link: ${programLinkSuccess ? '✅' : '❌'}`,
    '',
    '=== INFO LOGS ===',
    ...logs.info,
    '',
    '=== WARNINGS ===',
    ...logs.warnings,
    '',
    '=== ERRORS ===',
    ...logs.errors,
  ].join('\n');
  
  writeFileSync(logPath, logContent, 'utf-8');

  return {
    id: example.id,
    name: example.name,
    status: example.status,
    timestamp: new Date().toISOString(),
    screenshot: screenshotPath,
    logs,
    shaderCompileSuccess,
    programLinkSuccess
  };
}

// Ensure required directories exist before tests run
if (!existsSync('test-results/screenshots')) {
  mkdirSync('test-results/screenshots', { recursive: true });
}
if (!existsSync('test-results/logs')) {
  mkdirSync('test-results/logs', { recursive: true });
}

test.describe('WebGL Examples - Screenshot Capture', () => {
  test.beforeEach(async ({ page }) => {
    await page.goto('/');
    await page.waitForLoadState('networkidle');
  });

  const results: ExampleResult[] = [];

  for (const example of allExamples) {
    test(`[${example.id}] ${example.name}`, async ({ page }) => {
      console.log(`\n📸 Capturing: ${example.id} - ${example.name}`);
      
      const result = await captureExample(page, example);
      results.push(result);
      
      // Log summary
      console.log(`  Status: ${example.status}`);
      console.log(`  Shader Compile: ${result.shaderCompileSuccess ? '✅' : '❌'}`);
      console.log(`  Program Link: ${result.programLinkSuccess ? '✅' : '❌'}`);
      console.log(`  Errors: ${result.logs.errors.length}`);
      console.log(`  Warnings: ${result.logs.warnings.length}`);
      console.log(`  Screenshot: ${result.screenshot}`);
      
      if (result.logs.errors.length > 0) {
        console.log(`  ⚠️  Console Errors:`);
        result.logs.errors.slice(0, 3).forEach(err => console.log(`     ${err}`));
        if (result.logs.errors.length > 3) {
          console.log(`     ... and ${result.logs.errors.length - 3} more`);
        }
      }
    });
  }

  // After all tests, generate a comprehensive report
  test.afterAll(async () => {
    const report = {
      timestamp: new Date().toISOString(),
      totalExamples: allExamples.length,
      results: results,
      summary: {
        working: results.filter(r => r.status === 'working').length,
        notImplemented: results.filter(r => r.status === 'not-implemented').length,
        shaderCompileSuccess: results.filter(r => r.shaderCompileSuccess).length,
        programLinkSuccess: results.filter(r => r.programLinkSuccess).length,
        withErrors: results.filter(r => r.logs.errors.length > 0).length,
        withWarnings: results.filter(r => r.logs.warnings.length > 0).length
      }
    };
    
    // Save JSON report
    const reportPath = 'test-results/examples-report.json';
    writeFileSync(reportPath, JSON.stringify(report, null, 2));
    console.log(`\n📊 Report saved to: ${reportPath}`);
    
    // Generate HTML gallery
    generateHtmlGallery(report);
  });
});

function generateHtmlGallery(report: any) {
  const html = `<!DOCTYPE html>
<html lang="en">
<head>
  <meta charset="UTF-8">
  <meta name="viewport" content="width=device-width, initial-scale=1.0">
  <title>WebGL Examples Gallery</title>
  <style>
    body { font-family: system-ui, -apple-system, sans-serif; margin: 0; padding: 20px; background: #f5f5f5; }
    h1 { color: #333; }
    .summary { background: white; padding: 20px; border-radius: 8px; margin-bottom: 20px; box-shadow: 0 2px 4px rgba(0,0,0,0.1); }
    .summary-grid { display: grid; grid-template-columns: repeat(auto-fit, minmax(150px, 1fr)); gap: 15px; margin-top: 15px; }
    .summary-item { text-align: center; padding: 15px; background: #f8f9fa; border-radius: 6px; }
    .summary-item .value { font-size: 32px; font-weight: bold; color: #007bff; }
    .summary-item .label { font-size: 14px; color: #666; margin-top: 5px; }
    .gallery { display: grid; grid-template-columns: repeat(auto-fill, minmax(300px, 1fr)); gap: 20px; }
    .card { background: white; border-radius: 8px; overflow: hidden; box-shadow: 0 2px 4px rgba(0,0,0,0.1); }
    .card img { width: 100%; height: 200px; object-fit: cover; background: #000; }
    .card-body { padding: 15px; }
    .card-title { font-size: 14px; font-weight: bold; color: #333; margin: 0 0 5px 0; }
    .card-id { font-size: 12px; color: #666; font-family: monospace; }
    .status { display: inline-block; padding: 4px 8px; border-radius: 4px; font-size: 11px; font-weight: bold; margin-top: 8px; }
    .status.working { background: #d4edda; color: #155724; }
    .status.not-implemented { background: #f8d7da; color: #721c24; }
    .badges { margin-top: 10px; display: flex; gap: 5px; flex-wrap: wrap; }
    .badge { padding: 3px 6px; border-radius: 3px; font-size: 10px; }
    .badge.success { background: #d4edda; color: #155724; }
    .badge.error { background: #f8d7da; color: #721c24; }
    .badge.warning { background: #fff3cd; color: #856404; }
    .logs { margin-top: 10px; font-size: 11px; color: #666; }
    .error-text { color: #dc3545; font-size: 10px; margin-top: 5px; font-family: monospace; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  </style>
</head>
<body>
  <h1>🎨 WebGL Examples Gallery</h1>
  
  <div class="summary">
    <h2>Summary</h2>
    <div class="summary-grid">
      <div class="summary-item">
        <div class="value">${report.totalExamples}</div>
        <div class="label">Total Examples</div>
      </div>
      <div class="summary-item">
        <div class="value">${report.summary.working}</div>
        <div class="label">Working</div>
      </div>
      <div class="summary-item">
        <div class="value">${report.summary.notImplemented}</div>
        <div class="label">Not Implemented</div>
      </div>
      <div class="summary-item">
        <div class="value">${report.summary.shaderCompileSuccess}</div>
        <div class="label">Shader Success</div>
      </div>
      <div class="summary-item">
        <div class="value">${report.summary.withErrors}</div>
        <div class="label">With Errors</div>
      </div>
    </div>
    <p style="margin-top: 15px; color: #666; font-size: 14px;">Generated: ${new Date(report.timestamp).toLocaleString()}</p>
  </div>

  <div class="gallery">
    ${report.results.map((result: ExampleResult) => `
      <div class="card">
        <img src="../screenshots/${result.id}.png" alt="${result.name}" loading="lazy">
        <div class="card-body">
          <h3 class="card-title">${result.name}</h3>
          <div class="card-id">${result.id}</div>
          <span class="status ${result.status}">${result.status}</span>
          <div class="badges">
            ${result.shaderCompileSuccess ? '<span class="badge success">✓ Shader</span>' : '<span class="badge error">✗ Shader</span>'}
            ${result.programLinkSuccess ? '<span class="badge success">✓ Program</span>' : '<span class="badge error">✗ Program</span>'}
            ${result.logs.errors.length > 0 ? `<span class="badge error">${result.logs.errors.length} errors</span>` : ''}
            ${result.logs.warnings.length > 0 ? `<span class="badge warning">${result.logs.warnings.length} warnings</span>` : ''}
          </div>
          ${result.logs.errors.length > 0 ? `<div class="error-text" title="${result.logs.errors[0]}">${result.logs.errors[0]}</div>` : ''}
        </div>
      </div>
    `).join('')}
  </div>
</body>
</html>`;

  const galleryPath = 'test-results/gallery.html';
  writeFileSync(galleryPath, html);
  console.log(`🎨 Gallery saved to: ${galleryPath}`);
}
