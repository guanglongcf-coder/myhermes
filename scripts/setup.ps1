# scripts/setup.ps1
# 准备 MyHermes 构建所需资源
# 用法: powershell -ExecutionPolicy Bypass -File scripts/setup.ps1

$RepoUrl = "https://github.com/guanglongcf-coder/myhermes"
$ResourcesDir = Join-Path $PSScriptRoot "..\src-tauri\resources"
$ResourcesDir = [System.IO.Path]::GetFullPath($ResourcesDir)

# 检查是否已有资源
$MarkerFile = Join-Path $ResourcesDir "git.exe"
if (Test-Path $MarkerFile) {
    Write-Host "✅ 资源已存在，无需下载" -ForegroundColor Green
    exit 0
}

# 确保目录存在
New-Item -ItemType Directory -Force -Path $ResourcesDir | Out-Null

# 尝试从 Releases 下载
$ZipUrl = "$RepoUrl/releases/latest/download/resources-v0.1.0.zip"
$ZipPath = Join-Path $env:TEMP "myhermes-resources.zip"

Write-Host "📥 正在下载资源包 (159MB)..." -ForegroundColor Yellow
try {
    # 优先用 aria2（更快）
    $aria2 = Get-Command "aria2c" -ErrorAction SilentlyContinue
    if ($aria2) {
        & aria2c -x 4 -s 4 -d $env:TEMP -o "myhermes-resources.zip" $ZipUrl
    } else {
        Invoke-WebRequest -Uri $ZipUrl -OutFile $ZipPath -UseBasicParsing
    }
}
catch {
    Write-Host "⚠️ 下载失败: $_" -ForegroundColor Red
    Write-Host "请手动下载资源包:" -ForegroundColor Yellow
    Write-Host "  1. 访问 $RepoUrl/releases" -ForegroundColor Cyan
    Write-Host "  2. 下载 resources-v0.1.0.zip" -ForegroundColor Cyan
    Write-Host "  3. 解压到 src-tauri/resources/" -ForegroundColor Cyan
    exit 1
}

# 解压
Write-Host "📦 正在解压..." -ForegroundColor Yellow
try {
    Expand-Archive -Path $ZipPath -DestinationPath (Join-Path $PSScriptRoot "..\src-tauri") -Force
    Write-Host "✅ 资源准备完成" -ForegroundColor Green
}
catch {
    Write-Host "❌ 解压失败: $_" -ForegroundColor Red
    exit 1
}
finally {
    Remove-Item $ZipPath -Force -ErrorAction SilentlyContinue
}
