# Repository Cleanup Script
# Removes large binary files from git history using BFG Repo-Cleaner

Write-Host "========================================" -ForegroundColor Cyan
Write-Host "WebGlue Repository Cleanup" -ForegroundColor Cyan
Write-Host "========================================" -ForegroundColor Cyan
Write-Host ""

# Step 1: Check if BFG is installed
Write-Host "Checking for BFG Repo-Cleaner..." -ForegroundColor Yellow
$bfgUrl = "https://repo1.maven.org/maven2/com/madgag/bfg/1.14.0/bfg-1.14.0.jar"
$bfgPath = ".\bfg.jar"

if (-not (Test-Path $bfgPath)) {
    Write-Host "Downloading BFG Repo-Cleaner..." -ForegroundColor Yellow
    Invoke-WebRequest -Uri $bfgUrl -OutFile $bfgPath
    Write-Host "✓ BFG downloaded" -ForegroundColor Green
} else {
    Write-Host "✓ BFG already exists" -ForegroundColor Green
}

Write-Host ""

# Step 2: Create backup
Write-Host "Creating backup..." -ForegroundColor Yellow
$backupDir = "c:\build\webglue-backup-$(Get-Date -Format 'yyyyMMdd-HHmmss')"
Copy-Item -Path "c:\build\webglue" -Destination $backupDir -Recurse -Force
Write-Host "✓ Backup created at: $backupDir" -ForegroundColor Green
Write-Host ""

# Step 3: List files to remove
Write-Host "Files to remove from history:" -ForegroundColor Yellow
Write-Host "  - All target/ directories (build artifacts)" -ForegroundColor Gray
Write-Host "  - demo/www/data/*.glb (large 3D models)" -ForegroundColor Gray
Write-Host "  - demo/www/data/*.bin (binary assets)" -ForegroundColor Gray
Write-Host "  - demo/www/data/*FlightHelmet* (large textures)" -ForegroundColor Gray
Write-Host "  - examples/pbr/rusted_iron/* (PBR textures)" -ForegroundColor Gray
Write-Host "  - demo/www/resources/textures/pbr/* (duplicate PBR)" -ForegroundColor Gray
Write-Host ""

# Step 4: Confirm
$confirm = Read-Host "Continue with cleanup? (yes/no)"
if ($confirm -ne "yes") {
    Write-Host "Aborted." -ForegroundColor Red
    exit 1
}

Write-Host ""
Write-Host "========================================" -ForegroundColor Cyan
Write-Host "Starting Cleanup" -ForegroundColor Cyan
Write-Host "========================================" -ForegroundColor Cyan
Write-Host ""

# Step 5: Remove large binary files (>1MB)
Write-Host "Removing files larger than 1MB from history..." -ForegroundColor Yellow
java -jar $bfgPath --strip-blobs-bigger-than 1M --no-blob-protection .

# Step 6: Remove target directories
Write-Host "Removing target/ directories from history..." -ForegroundColor Yellow
java -jar $bfgPath --delete-folders target --no-blob-protection .

# Step 7: Expire reflog and gc
Write-Host "Cleaning up git objects..." -ForegroundColor Yellow
git reflog expire --expire=now --all
git gc --prune=now --aggressive

Write-Host ""
Write-Host "========================================" -ForegroundColor Green
Write-Host "Cleanup Complete!" -ForegroundColor Green
Write-Host "========================================" -ForegroundColor Green
Write-Host ""
Write-Host "Repository size before/after:" -ForegroundColor Yellow
git count-objects -vH

Write-Host ""
Write-Host "Next steps:" -ForegroundColor Cyan
Write-Host "1. Review changes: git log --oneline -10" -ForegroundColor White
Write-Host "2. Force push: git push origin dev --force" -ForegroundColor White
Write-Host "3. Update .gitignore to prevent re-adding large files" -ForegroundColor White
Write-Host ""
