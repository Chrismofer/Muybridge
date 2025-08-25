# Build script with FFmpeg bundling

param(
    [switch]$Release = $false,
    [switch]$SkipFFmpeg = $false
)

$ErrorActionPreference = "Stop"

Write-Host "Building Muybridge Images-to-Video Encoder..." -ForegroundColor Green

# Build the application
if ($Release) {
    Write-Host "Building in release mode..." -ForegroundColor Cyan
    cargo build --release
    $buildDir = "target\release"
} else {
    Write-Host "Building in debug mode..." -ForegroundColor Cyan
    cargo build
    $buildDir = "target\debug"
}

if ($LASTEXITCODE -ne 0) {
    Write-Host "Build failed!" -ForegroundColor Red
    exit 1
}

# Create distribution directory
$distDir = "dist"
if (!(Test-Path $distDir)) {
    New-Item -ItemType Directory -Path $distDir -Force | Out-Null
}

# Copy executable
$exeName = "muybridge.exe"
$sourceBinary = Join-Path $buildDir $exeName
$destBinary = Join-Path $distDir $exeName

if (Test-Path $sourceBinary) {
    Copy-Item $sourceBinary -Destination $destBinary -Force
    Write-Host "Copied $exeName to $distDir" -ForegroundColor Green
} else {
    Write-Host "Error: Could not find built executable at $sourceBinary" -ForegroundColor Red
    exit 1
}

# Bundle FFmpeg unless skipped
if (!$SkipFFmpeg) {
    Write-Host "`nBundling FFmpeg..." -ForegroundColor Cyan
    & ".\bundle_ffmpeg.ps1" -OutputDir $distDir
    
    if ($LASTEXITCODE -ne 0) {
        Write-Host "FFmpeg bundling failed, but continuing..." -ForegroundColor Yellow
    }
}

# Copy additional files
$additionalFiles = @("README.md", "LICENSE")
foreach ($file in $additionalFiles) {
    if (Test-Path $file) {
        Copy-Item $file -Destination $distDir -Force
        Write-Host "Copied $file to $distDir" -ForegroundColor Green
    }
}

# Create version info file
$versionInfo = @"
Muybridge Images-to-Video Encoder
Build Date: $(Get-Date -Format 'yyyy-MM-dd HH:mm:ss')
Build Mode: $(if ($Release) { "Release" } else { "Debug" })
FFmpeg: $(if (Test-Path (Join-Path $distDir "ffmpeg.exe")) { "Bundled" } else { "System Required" })
"@

$versionInfo | Out-File -FilePath (Join-Path $distDir "VERSION.txt") -Encoding UTF8

Write-Host "`nBuild complete!" -ForegroundColor Green
Write-Host "Distribution files are in: $distDir" -ForegroundColor Cyan
Write-Host "Executable: $(Join-Path $distDir $exeName)" -ForegroundColor Cyan

if (Test-Path (Join-Path $distDir "ffmpeg.exe")) {
    Write-Host "FFmpeg: Bundled (no installation required)" -ForegroundColor Green
} else {
    Write-Host "FFmpeg: System installation required" -ForegroundColor Yellow
}

# Show distribution size
$distSize = (Get-ChildItem $distDir -Recurse | Measure-Object -Property Length -Sum).Sum / 1MB
Write-Host "Total distribution size: $([math]::Round($distSize, 1)) MB" -ForegroundColor Cyan
