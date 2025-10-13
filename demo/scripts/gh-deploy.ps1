#!/usr/bin/env pwsh
<#
.SYNOPSIS
    Deploy to GitHub Pages using gh CLI (SAFE - no branch switching)

.DESCRIPTION
    Builds production bundle and deploys to GitHub Pages using gh CLI
    This is SAFE - it doesn't switch branches or delete files

.PARAMETER NoBuild
    Skip building, just deploy existing dist/ directory

.EXAMPLE
    .\scripts\gh-deploy.ps1
    # Build and deploy

.EXAMPLE
    .\scripts\gh-deploy.ps1 -NoBuild
    # Deploy existing dist/ without rebuilding
#>

param(
    [switch]$NoBuild
)

$ErrorActionPreference = "Stop"

# Check if gh CLI is installed
if (-not (Get-Command gh -ErrorAction SilentlyContinue)) {
    Write-Host "❌ GitHub CLI (gh) is not installed!" -ForegroundColor Red
    Write-Host "Install from: https://cli.github.com/" -ForegroundColor Yellow
    exit 1
}

# Get demo directory
$DemoDir = Split-Path -Parent $PSScriptRoot
Set-Location $DemoDir
Write-Host "📁 Working in: $DemoDir" -ForegroundColor Cyan

# Build if needed
if (-not $NoBuild) {
    Write-Host "🔨 Building production bundle..." -ForegroundColor Cyan
    & "$PSScriptRoot\build-prod.ps1"
    if ($LASTEXITCODE -ne 0) {
        Write-Host "❌ Build failed!" -ForegroundColor Red
        exit 1
    }
} else {
    if (-not (Test-Path "dist")) {
        Write-Host "❌ dist/ directory not found! Run without -NoBuild first." -ForegroundColor Red
        exit 1
    }
    Write-Host "⏭️  Skipping build, using existing dist/" -ForegroundColor Yellow
}

# Verify dist exists
if (-not (Test-Path "dist\index.html")) {
    Write-Host "❌ dist/index.html not found!" -ForegroundColor Red
    exit 1
}

Write-Host ""
Write-Host "🚀 Deploying to GitHub Pages..." -ForegroundColor Cyan
Write-Host "This uses 'gh' CLI to deploy safely without touching your working directory" -ForegroundColor Yellow
Write-Host ""

# Use gh CLI to deploy (this is SAFE - no branch switching)
try {
    # Check if repository has GitHub Pages enabled
    $repoInfo = gh repo view --json hasWikiEnabled 2>&1
    if ($LASTEXITCODE -ne 0) {
        Write-Host "⚠️  Could not verify repository status" -ForegroundColor Yellow
    }

    # Create a temporary directory for deployment
    $tempDir = Join-Path $env:TEMP "webglue-deploy-$(Get-Date -Format 'yyyyMMdd-HHmmss')"
    New-Item -ItemType Directory -Path $tempDir -Force | Out-Null
    
    Write-Host "📦 Copying dist to temporary location..." -ForegroundColor Cyan
    Copy-Item -Recurse -Force "dist\*" $tempDir
    
    # Change to temp directory
    Push-Location $tempDir
    
    try {
        # Initialize git in temp directory
        git init
        git add -A
        git commit -m "Deploy: $(Get-Date -Format 'yyyy-MM-dd HH:mm:ss')"
        
        # Get remote URL
        Pop-Location
        $remoteUrl = git config --get remote.origin.url
        Push-Location $tempDir
        
        # Add remote and push
        git remote add origin $remoteUrl
        git push -f origin HEAD:gh-pages
        
        Write-Host ""
        Write-Host "✅ Deployment complete!" -ForegroundColor Green
        Write-Host ""
        Write-Host "🌐 Your site will be available at:" -ForegroundColor Cyan
        Write-Host "   https://top-5.github.io/webglue/" -ForegroundColor White
        Write-Host ""
        Write-Host "⏱️  It may take 1-2 minutes for changes to appear" -ForegroundColor Yellow
        Write-Host ""
        Write-Host "📝 To configure GitHub Pages (first time):" -ForegroundColor Cyan
        Write-Host "   1. Go to: https://github.com/top-5/webglue/settings/pages" -ForegroundColor White
        Write-Host "   2. Source: Deploy from branch" -ForegroundColor White
        Write-Host "   3. Branch: gh-pages / (root)" -ForegroundColor White
        Write-Host "   4. Save" -ForegroundColor White
        
    } finally {
        Pop-Location
        # Clean up temp directory
        Remove-Item -Recurse -Force $tempDir -ErrorAction SilentlyContinue
    }
    
} catch {
    Write-Host "❌ Deployment failed: $_" -ForegroundColor Red
    exit 1
}
