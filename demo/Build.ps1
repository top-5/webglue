# Build script for WASM target (PowerShell)

Write-Host "🦀 Building Rust WebGL renderer for WASM..." -ForegroundColor Cyan

# Check if wasm-pack is installed
if (!(Get-Command wasm-pack -ErrorAction SilentlyContinue)) {
    Write-Host "❌ wasm-pack not found. Installing..." -ForegroundColor Red
    cargo install wasm-pack
}

# Build for web target
Write-Host "📦 Running wasm-pack build..." -ForegroundColor Yellow
wasm-pack build `
    --target web `
    --out-dir pkg `
    --out-name webgl_renderer `
    --release

if ($LASTEXITCODE -eq 0) {
    Write-Host "✅ Build complete!" -ForegroundColor Green
    Write-Host ""
    Write-Host "📂 Output directory: pkg/" -ForegroundColor White
    Write-Host "🌐 Test page: www/index.html" -ForegroundColor White
    Write-Host ""
    Write-Host "To test locally:" -ForegroundColor Cyan
    Write-Host "  1. Install http-server: npm install -g http-server" -ForegroundColor White
    Write-Host "  2. Run: http-server . -p 8000" -ForegroundColor White
    Write-Host "  3. Open: http://localhost:8000/www/" -ForegroundColor White
} else {
    Write-Host "❌ Build failed!" -ForegroundColor Red
    exit 1
}
