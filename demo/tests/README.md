# WebGlue Playwright Testing

Automated testing infrastructure for LearnOpenGL examples running via WebAssembly.

## Setup

```bash
cd demo
npm install
npm run test:install  # Install Playwright browsers
```

## Test Scripts

| Command | Description |
|---------|-------------|
| `npm test` | Run all tests |
| `npm run test:ui` | Run tests with Playwright UI (interactive) |
| `npm run test:chapter1` | Test only Chapter 1 examples (20 examples) |
| `npm run test:discovery` | Discover missing GL functions from chapters 2-7 |
| `npm run test:headed` | Run tests with visible browser |
| `npm run test:debug` | Run tests in debug mode |

## Test Structure

### Chapter 1 Tests (`tests/examples.spec.ts`)

Tests all 20 Chapter 1 examples:
- 1_1_1 through 1_7_4
- Verifies shader compilation success
- Verifies program linking success
- Captures screenshots for visual inspection
- Reports console errors

### Discovery Mode Tests

Automatically identifies missing GL functions and constants by:
1. Running all examples from chapters 2-7
2. Parsing console errors for missing API calls
3. Generating `test-results/missing-gl-api.json` report

## Output

Test results are saved to:
- `demo/test-results/screenshots/` - PNG screenshots of each example
- `demo/test-results/html/` - HTML test report
- `demo/test-results/missing-gl-api.json` - Missing GL API report
- `demo/test-results/results.json` - Machine-readable test results

## Example Output

```
📊 Example 1_2_1:
  ✅ Shader Compile: true
  ✅ Program Link: true
  ❌ Errors: 0

📊 Example 2_1:
  ✅ Shader Compile: false
  ✅ Program Link: false
  ❌ Errors: 3
  📝 Error details:
     Missing function: GL::DepthFunc
     Missing constant: gl::LESS
     ...
```

## Integration with Development

The tests automatically start the Vite dev server (`npm run dev`) before running.
Set `reuseExistingServer: true` in `playwright.config.ts` to use an already-running server.

## CI/CD Ready

Tests are configured for continuous integration:
- Retries on failure
- JSON/HTML reporting
- Screenshot/video capture on failures
- Headless mode by default
