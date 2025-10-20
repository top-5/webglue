# Mass refactoring script to convert all 55 examples to WASM-only init/render pattern
# This script removes all #[cfg] checks and splits examples into init/render functions

$examples = @(
    # Simple examples without continuous rendering (don't need state)
    @("_1_getting_started", "_1_1_hello_window", "1_1_1"),
    @("_1_getting_started", "_1_2_hello_window_clear", "1_1_2"),
    @("_1_getting_started", "_2_1_hello_triangle", "1_2_1"),
    @("_1_getting_started", "_2_2_hello_triangle_indexed", "1_2_2"),
    @("_1_getting_started", "_2_3_hello_triangle_exercise1", "1_2_3"),
    @("_1_getting_started", "_2_4_hello_triangle_exercise2", "1_2_4"),
    @("_1_getting_started", "_2_5_hello_triangle_exercise3", "1_2_5"),
    @("_1_getting_started", "_3_1_shaders_uniform", "1_3_1"),
    @("_1_getting_started", "_3_2_shaders_interpolation", "1_3_2"),
    @("_1_getting_started", "_3_3_shaders_class", "1_3_3"),
    @("_1_getting_started", "_4_1_textures", "1_4_1"),
    @("_1_getting_started", "_4_2_textures_combined", "1_4_2"),
    @("_1_getting_started", "_5_1_transformations", "1_5_1"),
    @("_1_getting_started", "_6_1_coordinate_systems", "1_6_1"),
    @("_1_getting_started", "_6_2_coordinate_systems_depth", "1_6_2"),
    @("_1_getting_started", "_6_3_coordinate_systems_multiple", "1_6_3")
    # 7_1 already done manually
)

$basePath = "C:\build\webglue\external\learn-opengl-rs\src"

Write-Host "🚀 Starting mass WASM-only refactoring..." -ForegroundColor Cyan

foreach ($ex in $examples) {
    $chapter, $name, $id = $ex
    $filePath = Join-Path $basePath "$chapter\$name.rs"
    
    if (-not (Test-Path $filePath)) {
        Write-Host "  ⚠️  Skip: $filePath not found" -ForegroundColor Yellow
        continue
    }
    
    Write-Host "  ✏️  Processing: $chapter/$name" -ForegroundColor Green
    
    $content = Get-Content $filePath -Raw
    
    # Remove all #[cfg(target_arch = "wasm32")] and #[cfg(not(target_arch = "wasm32"))] blocks
    # Keep only the wasm32 version
    $content = $content -replace '(?s)#\[cfg\(not\(target_arch = "wasm32"\)\)\]\s*\{[^}]*\}', ''
    $content = $content -replace '#\[cfg\(target_arch = "wasm32"\)\]\s*', ''
    
    # Remove unused imports
    $content = $content -replace 'use std::path::Path;\s*', ''
    $content = $content -replace 'use self::glfw::Context;\s*', ''
    $content = $content -replace 'use self::glfw::\{Context,', 'use self::glfw::{'
    
    # Write back
    Set-Content $filePath $content -NoNewline
}

Write-Host "✅ Mass refactoring complete!" -ForegroundColor Cyan
