# Test Logs and Videos Documentation

## Overview

The Playwright test suite now captures comprehensive data for each example:

1. **Screenshots** - Visual capture of each rendered example
2. **Individual Log Files** - Detailed console output per example
3. **Videos** - Full video recording of each test execution
4. **JSON Report** - Structured data for all test results
5. **HTML Gallery** - Visual summary with all screenshots

## Directory Structure

```
test-results/
├── screenshots/          # PNG screenshots for each example
│   ├── 1_1_1.png
│   ├── 1_1_2.png
│   └── ...
├── logs/                 # Individual log files per example
│   ├── 1_1_1.log
│   ├── 1_1_2.log
│   └── ...
├── artifacts/            # Playwright artifacts (videos, traces)
│   └── [test-name]/
│       ├── video.webm    # Video recording of test
│       └── test-failed-*.png
├── examples-report.json  # Structured JSON with all test data
└── gallery.html          # Visual HTML report with screenshots
```

## Log File Format

Each log file (e.g., `logs/3_1.log`) contains:

```
Example: [ID] - [Name]
Status: [working/not-implemented]
Timestamp: [ISO timestamp]
Shader Compile: ✅/❌
Program Link: ✅/❌

=== INFO LOGS ===
[All console.log messages]

=== WARNINGS ===
[All console.warn messages]

=== ERRORS ===
[All console.error messages and panic traces]
```

## Video Recordings

- **Location**: `test-results/artifacts/[test-name]/video.webm`
- **Format**: WebM video
- **Captures**: Full browser interaction from test start to finish
- **All tests**: Videos are captured for every test (not just failures)
- **Size**: Varies from ~44KB to ~440KB per test

## Usage Examples

### Review logs for a specific example
```powershell
cat test-results\logs\3_1.log
```

### Find all examples with errors
```powershell
Get-ChildItem test-results\logs\*.log | Select-String "=== ERRORS ===" -Context 1,5
```

### Count examples by error type
```powershell
Get-ChildItem test-results\logs\*.log | Select-String "Panic:" | Group-Object Line
```

### View shader compilation errors
```powershell
Get-ChildItem test-results\logs\*.log | Select-String "Shader compile error" -Context 0,1
```

### List videos by size
```powershell
dir test-results\artifacts -Recurse -Include *.webm | select Name, Length, Directory | Sort-Object Length -Descending
```

## Common Error Categories

### 1. Model Loading Failures
- **Examples**: 3_1, 4_10_2, 4_10_3
- **Error**: `OpenFileFailed`
- **Cause**: Attempting to use `std::fs::File` in WASM (not supported)
- **Log Pattern**: `Panic: called Result::unwrap() on an Err value: OpenFileFailed`

### 2. Texture Loading Failures
- **Examples**: 4_3_1, 4_3_2, 4_6_1, 4_6_2
- **Error**: `IoError(Error { kind: Unsupported })`
- **Cause**: PNG loading via `std::fs` instead of XHR
- **Log Pattern**: `Texture failed to load: IoError`

### 3. GLSL ES Version Incompatibility
- **Examples**: 5_1, 5_2, 5_4, 5_6
- **Error**: Interface block qualifiers require GLSL ES 3.10
- **Cause**: Using GLSL 3.30 features in WebGL2 (GLSL ES 3.00)
- **Log Pattern**: `invalid qualifier: interface blocks must be uniform in version lower than GLSL ES 3.10`

### 4. Geometry Shader Timeouts
- **Examples**: 4_9_1, 4_9_2, 4_9_3
- **Error**: Test timeout (30s)
- **Cause**: Geometry shaders not implemented (marked as `not-implemented`)
- **Log Pattern**: Option disabled in dropdown

### 5. PBR Shader Math Errors
- **Examples**: 6_1_1, 6_1_2
- **Error**: Type conversion issues in shader
- **Cause**: Integer/float type mismatches in GLSL
- **Log Pattern**: `wrong operand types - no operation '*' exists`

## Playwright Report

The standard Playwright HTML report is generated but **not automatically opened**:

```powershell
# View the report manually
npx playwright show-report
```

This prevents the "Press Ctrl+C to stop" prompt that would block automation.

## Configuration

Video and log capture is configured in:

- **playwright.config.ts**: `video: 'on'` enables video recording
- **examples.spec.ts**: `writeFileSync()` creates individual log files
- **Log creation**: Happens during `captureExample()` function
- **Report generation**: Disabled `open: 'never'` in reporter config

## Benefits

1. **Debugging**: Each example's console output is isolated and searchable
2. **Visual Review**: Videos show exact rendering behavior and interactions
3. **Pattern Analysis**: Easy to grep/search for specific error patterns
4. **Regression Testing**: Screenshots and videos can be compared over time
5. **Documentation**: Logs serve as execution traces for each example
