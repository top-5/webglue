# Demo Build & Deployment Scripts

## Scripts

### `build-prod.ps1`
Production build script - creates optimized `dist/` directory.

```powershell
.\scripts\build-prod.ps1
```

**What it does:**
- ✅ Builds WASM in release mode (`-C opt-level=z`)
- ✅ Copies all static assets (HTML, data, images)
- ✅ Fixes import paths for production
- ✅ Outputs to `dist/` directory
- ✅ Safe - doesn't touch git branches

### `gh-deploy.ps1`
**SAFE** GitHub Pages deployment using `gh` CLI.

```powershell
# Build and deploy
.\scripts\gh-deploy.ps1

# Deploy without rebuilding
.\scripts\gh-deploy.ps1 -NoBuild
```

**What it does:**
- ✅ Builds production bundle (or uses existing with `-NoBuild`)
- ✅ Creates temporary directory for deployment
- ✅ Force pushes to `gh-pages` branch
- ✅ **SAFE** - doesn't switch your working branch
- ✅ **SAFE** - doesn't delete any files from your workspace
- ✅ Cleans up temp directory after deployment

**Requirements:**
- GitHub CLI (`gh`) installed: https://cli.github.com/

## Local Testing

```powershell
# Build
.\scripts\build-prod.ps1

# Test
cd dist
python -m http.server 8000
```

Open: http://localhost:8000

## GitHub Pages Setup (First Time)

1. Run deployment:
   ```powershell
   .\scripts\gh-deploy.ps1
   ```

2. Configure GitHub Pages:
   - Go to: https://github.com/top-5/webglue/settings/pages
   - Source: "Deploy from a branch"
   - Branch: `gh-pages` / `(root)`
   - Click Save

3. Wait ~1 minute, then visit:
   - https://top-5.github.io/webglue/

## Subsequent Deployments

Just run:
```powershell
.\scripts\gh-deploy.ps1
```

Changes appear in 1-2 minutes.

## Important Notes

⚠️ **Never use the old `gh-publish.ps1` script!** 

The old script had a critical bug:
- It switched git branches (destroying your working directory)
- It ran `git rm -rf .` when creating gh-pages branch
- It could lose uncommitted work

The new `gh-deploy.ps1` is **safe**:
- Uses temporary directory for deployment
- Never switches your working branch
- Never deletes files from your workspace
- Requires `gh` CLI instead of manual git operations

## Troubleshooting

### "gh command not found"
Install GitHub CLI: https://cli.github.com/

### "wasm-pack not found"
```powershell
cargo install wasm-pack
```

### "Cannot load WASM module"
Check browser console for CORS errors. Use `python -m http.server` instead of opening `index.html` directly.

### Changes not appearing on GitHub Pages
- Wait 1-2 minutes after deployment
- Check Actions tab: https://github.com/top-5/webglue/actions
- Verify branch is set to `gh-pages` in repository settings

### FlightHelmet only shows partial geometry
Current GLTF loader limitation - only loads first mesh. FlightHelmet has multiple meshes. This will be fixed in a future update.

## File Structure

```
demo/
├── scripts/
│   ├── build-prod.ps1      # Production build
│   ├── gh-deploy.ps1       # Safe GitHub Pages deployment
│   └── README.md           # This file
├── www/                    # Source files
│   ├── index.html
│   ├── data/               # GLTF models
│   └── images/
├── pkg/                    # Generated WASM (gitignored)
├── dist/                   # Production build (gitignored)
└── package.json
```

## NPM Scripts

Add to `package.json`:

```json
{
  "scripts": {
    "build:prod": "pwsh -File ./scripts/build-prod.ps1",
    "deploy": "pwsh -File ./scripts/gh-deploy.ps1",
    "deploy:quick": "pwsh -File ./scripts/gh-deploy.ps1 -NoBuild"
  }
}
```

Then use:
```powershell
npm run build:prod
npm run deploy
npm run deploy:quick  # Skip build
```
