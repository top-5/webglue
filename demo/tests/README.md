# WebGL Examples E2E Testing

This directory contains comprehensive end-to-end tests for all WebGL examples using Playwright.

## Quick Start

### Run Tests
```bash
npm test
# or
npx playwright test
```

### View Results
```bash
# Option 1: Python server (recommended)
npm run gallery

# Option 2: Node.js server
npm run gallery:node

# Option 3: Playwright's built-in report
npx playwright show-report
```

Then open your browser to:
- **Gallery**: http://localhost:8080/gallery.html
- **Playwright Report**: Usually opens automatically

## Test Architecture

### Test Structure
- **Source**: `tests/examples.spec.ts`
- **Config**: `playwright.config.ts`
- **Results**: `test-results/`

### What Gets Tested
1. **All 55 WebGL Examples** - Each example from the examples.json
2. **Screenshot Capture** - Visual validation of rendering
3. **Console Monitoring** - Error/warning detection
4. **Shader Validation** - Compilation and linking status
5. **Performance Timing** - Individual test execution times

### Test Output Files
```
test-results/
├── gallery.html           # Visual gallery with screenshots
├── examples-report.json    # Detailed JSON report
├── TEST-SUMMARY.md        # Human-readable summary
├── screenshots/           # PNG captures of each example
│   ├── 1_1_1.png
│   ├── 1_2_1.png
│   └── ...
└── logs/                  # Individual test logs
    ├── 1_1_1.log
    ├── 1_2_1.log
    └── ...
```

## Test Results Summary

### Current Status (Latest Run)
- ✅ **55 tests passed**
- ⏱️ **2.5 minutes total**
- 📊 **52/55 examples working** (94.5%)
- 🎯 **52/55 shader compile success**
- 🔗 **52/55 program link success**

### Known Issues
3 examples fail due to WebGL2 limitations (geometry shaders not supported):
- `4_9_1`: Geometry Shader Houses
- `4_9_2`: Geometry Shader Exploding  
- `4_9_3`: Geometry Shader Normal Visualization

## Configuration

### Playwright Settings
- **Browser**: Chromium only
- **Workers**: 1 (sequential execution)
- **Screenshots**: Always captured
- **Videos**: On retry
- **Base URL**: http://localhost:5174

### Test Behavior
- Tests run sequentially to avoid WebGL context conflicts
- Each test captures a screenshot after 500ms delay
- Console logs are monitored and categorized
- Shader compilation status is detected from error patterns

## Development

### Adding New Tests
Tests are automatically generated from `www/examples.json`. To add a new example:

1. Add the example to `examples.json`
2. Tests will automatically include it on next run

### Debugging Tests
```bash
# Run with UI for debugging
npm run test:ui

# Run in headed mode (see browser)
npm run test:headed

# Debug specific test
npm run test:debug -- --grep "Hello Triangle"
```

## Troubleshooting

### Common Issues

**Port conflicts**
```bash
# If dev server port conflicts
# Update playwright.config.ts baseURL to match actual port
```

**WASM build issues**
```bash
# Ensure WASM is built first
npm run build
```

**Gallery not loading**
```bash
# Make sure gallery server is running
npm run gallery
# Then open http://localhost:8080/gallery.html
```

## Quick Start

```bash
npm run test:playwright  # Run all examples, capture screenshots & logs
```

## Test Scripts

| Command | Description |
|---------|-------------|
| `npm test` | Run all example tests |
| `npm run test:playwright` | Run all example tests (alias) |
| `npm run test:ui` | Run tests with Playwright UI (interactive) |
| `npm run test:headed` | Run tests with visible browser |
| `npm run test:debug` | Run tests in debug mode |

## Test Structure

The test suite automatically loads all examples from `www/examples.json` and runs them dynamically. No need to update test files when adding new examples!

### Example Test (`tests/examples.spec.ts`)

For each example defined in `examples.json`, the test:
1. **Loads the example** - Selects it from the dropdown
2. **Captures console logs** - Info, warnings, and errors
3. **Checks WebGL state** - Shader compilation and program linking status
4. **Takes screenshot** - Full viewport capture
5. **Logs summary** - Console output with status indicators

### What Gets Tested

- ✅ All 65+ examples from chapters 1-7
- ✅ Shader compilation success/failure
- ✅ Program linking success/failure
- ✅ Console errors and warnings
- ✅ Visual output (screenshots)

## Output

Test results are saved to:

- **`test-results/screenshots/`** - PNG screenshots of each example (named by example ID)
- **`test-results/examples-report.json`** - Complete JSON report with logs and metadata
- **`test-results/gallery.html`** - Beautiful HTML gallery with all screenshots
- **`playwright-report/`** - Standard Playwright HTML report

## Gallery View

After running tests, open `test-results/gallery.html` to see:
- Grid view of all example screenshots
- Status indicators (working/not-implemented)
- Shader and program compilation badges
- Error counts and quick error preview
- Summary statistics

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
