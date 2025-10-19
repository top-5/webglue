# WebGlue Repository Cleanup Plan
# Current size: 745 MB (way too large!)

## Problem Analysis
- Build artifacts (`target/`) were committed before .gitignore fixed
- Large binary assets (textures, models) tracked in git
- Should use Git LFS or external CDN for assets

## Files to Remove from History

### 1. Build Artifacts (committed before cleanup)
- `external/learn-opengl-wasm/target/`
- `demo/target/`  
- `demo/webgl/target/`

### 2. Large Binary Assets (>1MB)
- `demo/www/data/FlightHelmet.glb` (46 MB!)
- `demo/www/data/Avatar.glb` (4 MB)
- `demo/www/data/head.glb` (1.3 MB)
- `demo/www/data/FlightHelmet*` textures (~20 MB total)
- `examples/pbr/rusted_iron/*` (~20 MB PBR textures)
- `demo/www/resources/textures/pbr/*` (duplicates)
- `demo/www/images/earth.jpg` (2.5 MB)
- `examples/wood.png` (1.6 MB)
- `examples/metal.png` (1.1 MB)
- Nanosuit/planet textures (~10 MB)

## Cleanup Method: BFG Repo-Cleaner

### Why BFG?
- Fast (10-720x faster than git filter-branch)
- Safe (protects current HEAD by default)
- Simple syntax
- Handles large repos well

### Steps:

1. **Download BFG**
   ```powershell
   Invoke-WebRequest -Uri "https://repo1.maven.org/maven2/com/madgag/bfg/1.14.0/bfg-1.14.0.jar" -OutFile "bfg.jar"
   ```

2. **Create fresh clone (BFG requires --mirror clone)**
   ```powershell
   cd c:\build
   git clone --mirror https://github.com/top-5/webglue.git webglue-cleanup
   cd webglue-cleanup
   ```

3. **Run BFG to remove large files**
   ```powershell
   java -jar ..\webglue\bfg.jar --strip-blobs-bigger-than 1M .
   ```

4. **Run BFG to remove target folders**
   ```powershell
   java -jar ..\webglue\bfg.jar --delete-folders target --no-blob-protection .
   ```

5. **Clean up Git objects**
   ```powershell
   git reflog expire --expire=now --all
   git gc --prune=now --aggressive
   ```

6. **Check new size**
   ```powershell
   git count-objects -vH
   ```

7. **Force push**
   ```powershell
   git push --force
   ```

8. **Update working copy**
   ```powershell
   cd c:\build\webglue
   git fetch origin
   git reset --hard origin/dev
   ```

## Alternative: Git Filter-Repo (Python-based)

If BFG fails, use `git-filter-repo`:
```powershell
pip install git-filter-repo
git filter-repo --strip-blobs-bigger-than 1M
git filter-repo --path-glob '*/target/*' --invert-paths
```

## Post-Cleanup

1. **Add large files back (but properly)**
   - Use Git LFS for glTF models
   - Use CDN/external hosting for textures
   - Or create a separate `webglue-assets` repo

2. **Update documentation**
   - Add README section about downloading assets
   - Create script to fetch assets from CDN

3. **Test thoroughly**
   - Rebuild WASM
   - Test all examples
   - Verify nothing broke

## Expected Result
- Current: ~745 MB
- Target: <50 MB (code only)
- Savings: ~700 MB (93% reduction!)
