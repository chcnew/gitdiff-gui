$ErrorActionPreference = 'Stop'
Push-Location $PSScriptRoot
try {
    npm ci
    if ($LASTEXITCODE -ne 0) { throw '依赖安装失败' }
    npm run tauri:build
    if ($LASTEXITCODE -ne 0) { throw '桌面构建失败' }
} finally { Pop-Location }
