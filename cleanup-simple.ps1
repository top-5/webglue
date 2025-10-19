# Simple cleanup using git filter-repo (lighter alternative to BFG)
# This removes large files from git history

Write-Host "========================================" -ForegroundColor Cyan
Write-Host "WebGlue Repository Cleanup (Simple)" -ForegroundColor Cyan  
Write-Host "========================================" -ForegroundColor Cyan
Write-Host ""

# Check repository size before
Write-Host "Repository size BEFORE cleanup:" -ForegroundColor Yellow
git count-objects -vH
Write-Host ""

# Method 1: Remove files larger than 1MB from history
Write-Host "Removing files >1MB from history..." -ForegroundColor Yellow
Write-Host "This may take a few minutes..." -ForegroundColor Gray
Write-Host ""

# Create a list of large files to remove
$largeFiles = @(
    "demo/www/data/FlightHelmet.glb"
    "demo/www/data/FlightHelmet.bin"
    "demo/www/data/Avatar.glb"
    "demo/www/data/head.glb"
    "demo/www/data/FlightHelmet_Materials_*"
    "examples/pbr/rusted_iron/*"
    "demo/www/resources/textures/pbr/rusted_iron/*"
    "demo/www/images/earth.jpg"
    "examples/wood.png"
    "examples/metal.png"
    "demo/www/resources/textures/wood.png"
    "demo/www/resources/textures/metal.png"
    "demo/www/resources/objects/nanosuit/*.png"
    "demo/www/resources/objects/planet/*.png"
)

# Also remove all target directories
Write-Host "Files/directories to remove:" -ForegroundColor Cyan
Write-Host "  - All files >1MB (models, textures)" -ForegroundColor Gray
Write-Host "  - All target/ directories (build artifacts)" -ForegroundColor Gray
Write-Host ""

$confirm = Read-Host "Continue? This will rewrite git history! (yes/no)"
if ($confirm -ne "yes") {
    Write-Host "Aborted." -ForegroundColor Red
    exit 1
}

Write-Host ""
Write-Host "Running filter-branch..." -ForegroundColor Yellow

# Remove target directories
git filter-branch --force --index-filter `
  "git rm -r --cached --ignore-unmatch external/learn-opengl-wasm/target demo/target demo/webgl/target" `
  --prune-empty --tag-name-filter cat -- --all

Write-Host "✓ Removed target/ directories" -ForegroundColor Green

# Remove large binary files  
foreach ($pattern in $largeFiles) {
    git filter-branch --force --index-filter `
      "git rm --cached --ignore-unmatch '$pattern'" `
      --prune-empty --tag-name-filter cat -- --all
}

Write-Host "✓ Removed large binary files" -ForegroundColor Green
Write-Host ""

# Cleanup refs
Write-Host "Cleaning up references..." -ForegroundColor Yellow
git for-each-ref --format="delete %(refname)" refs/original | git update-ref --stdin
git reflog expire --expire=now --all
git gc --prune=now --aggressive

Write-Host ""
Write-Host "========================================" -ForegroundColor Green
Write-Host "Cleanup Complete!" -ForegroundColor Green  
Write-Host "========================================" -ForegroundColor Green
Write-Host ""

# Check repository size after
Write-Host "Repository size AFTER cleanup:" -ForegroundColor Yellow
git count-objects -vH
Write-Host ""

Write-Host "Next steps:" -ForegroundColor Cyan
Write-Host "1. Test that everything still works" -ForegroundColor White
Write-Host "2. Force push: git push origin dev --force" -ForegroundColor White
Write-Host ""
Write-Host "WARNING: All collaborators will need to re-clone!" -ForegroundColor Red
Write-Host ""
