#!/usr/bin/env pwsh
<#
.SYNOPSIS
    Build production version of WebGL demo

.DESCRIPTION
    Builds optimized WASM and prepares dist/ directory for deployment
#>

$ErrorActionPreference = "Stop"

Write-Host "🔧 Building WebGL Demo for Production..." -ForegroundColor Cyan

# Get demo directory
$DemoDir = Split-Path -Parent $PSScriptRoot
if (-not (Test-Path $DemoDir)) {
    $DemoDir = $PSScriptRoot
}
Set-Location $DemoDir

# Clean dist
Write-Host "🧹 Cleaning dist directory..." -ForegroundColor Yellow
if (Test-Path "dist") {
    Remove-Item -Recurse -Force "dist"
}

# Build WASM in release mode
Write-Host "🦀 Building WASM (release mode)..." -ForegroundColor Yellow
$env:RUSTFLAGS = "-C opt-level=z"
wasm-pack build --target web --release --out-dir pkg --out-name webgl_renderer

if ($LASTEXITCODE -ne 0) {
    Write-Host "❌ Build failed!" -ForegroundColor Red
    exit 1
}

# Create dist manually
Write-Host "📦 Copying assets to dist..." -ForegroundColor Yellow
New-Item -ItemType Directory -Path "dist" -Force | Out-Null
New-Item -ItemType Directory -Path "dist/pkg" -Force | Out-Null

# Copy www content
Copy-Item -Recurse -Force "www\*" "dist\"

# Copy pkg files
Copy-Item -Force "pkg\*.wasm" "dist\pkg\"
Copy-Item -Force "pkg\*.js" "dist\pkg\"
Copy-Item -Force "pkg\*.ts" "dist\pkg\" -ErrorAction SilentlyContinue

# Fix import path in index.html
Write-Host "🔧 Fixing import paths..." -ForegroundColor Yellow
$indexPath = "dist\index.html"
$content = Get-Content $indexPath -Raw
$content = $content -replace '\.\./pkg/', './pkg/'
$content | Set-Content $indexPath -NoNewline

# Create .nojekyll for GitHub Pages
New-Item -ItemType File -Path "dist\.nojekyll" -Force | Out-Null

# Show stats
Write-Host ""
Write-Host "✅ Build complete!" -ForegroundColor Green
$wasmSize = (Get-Item "pkg\webgl_renderer_bg.wasm").Length / 1MB
Write-Host "📊 WASM size: $([math]::Round($wasmSize, 2)) MB" -ForegroundColor Cyan

$totalSize = (Get-ChildItem -Recurse "dist" | Measure-Object -Property Length -Sum).Sum / 1MB
Write-Host "📊 Total size: $([math]::Round($totalSize, 2)) MB" -ForegroundColor Cyan

Write-Host ""
Write-Host "🚀 To test locally, run:" -ForegroundColor Yellow
Write-Host "   cd dist" -ForegroundColor White
Write-Host "   python -m http.server 8000" -ForegroundColor White
Write-Host ""
Write-Host "   Then open: http://localhost:8000" -ForegroundColor White
