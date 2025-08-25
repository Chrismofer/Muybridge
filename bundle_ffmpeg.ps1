# PowerShell script to download and bundle FFmpeg with the application

param(
    [string]$OutputDir = "dist",
    [string]$FFmpegVersion = "7.0"
)

Write-Host "Bundling FFmpeg $FFmpegVersion with the application..." -ForegroundColor Green

# Create output directory if it doesn't exist
if (!(Test-Path $OutputDir)) {
    New-Item -ItemType Directory -Path $OutputDir -Force | Out-Null
}

# Check if FFmpeg already exists
$ffmpegPath = Join-Path $OutputDir "ffmpeg.exe"
if (Test-Path $ffmpegPath) {
    Write-Host "FFmpeg already exists in $OutputDir" -ForegroundColor Yellow
    $choice = Read-Host "Do you want to re-download? (y/N)"
    if ($choice -ne "y" -and $choice -ne "Y") {
        Write-Host "Skipping FFmpeg download." -ForegroundColor Green
        exit 0
    }
}

# Download FFmpeg
$ffmpegUrl = "https://www.gyan.dev/ffmpeg/builds/ffmpeg-release-essentials.zip"
$tempZip = Join-Path $env:TEMP "ffmpeg-essentials.zip"
$tempExtractDir = Join-Path $env:TEMP "ffmpeg-extract"

Write-Host "Downloading FFmpeg from $ffmpegUrl..." -ForegroundColor Cyan

try {
    # Download with progress
    $webClient = New-Object System.Net.WebClient
    $webClient.DownloadFile($ffmpegUrl, $tempZip)
    
    Write-Host "Download completed. Extracting..." -ForegroundColor Green
    
    # Clean up previous extraction
    if (Test-Path $tempExtractDir) {
        Remove-Item $tempExtractDir -Recurse -Force
    }
    
    # Extract ZIP
    Expand-Archive -Path $tempZip -DestinationPath $tempExtractDir -Force
    
    # Find ffmpeg.exe in the extracted folder
    $ffmpegExe = Get-ChildItem -Path $tempExtractDir -Name "ffmpeg.exe" -Recurse | Select-Object -First 1
    
    if ($ffmpegExe) {
        $sourcePath = Get-ChildItem -Path $tempExtractDir -Filter "ffmpeg.exe" -Recurse | Select-Object -First 1
        Copy-Item $sourcePath.FullName -Destination $ffmpegPath -Force
        Write-Host "FFmpeg bundled successfully to $ffmpegPath" -ForegroundColor Green
        
        # Verify the executable works
        $version = & $ffmpegPath -version 2>$null
        if ($LASTEXITCODE -eq 0) {
            Write-Host "FFmpeg verification successful!" -ForegroundColor Green
        } else {
            Write-Host "Warning: FFmpeg may not work correctly" -ForegroundColor Yellow
        }
    } else {
        Write-Host "Error: Could not find ffmpeg.exe in the downloaded archive" -ForegroundColor Red
        exit 1
    }
    
} catch {
    Write-Host "Error downloading or extracting FFmpeg: $($_.Exception.Message)" -ForegroundColor Red
    exit 1
} finally {
    # Cleanup
    if (Test-Path $tempZip) { Remove-Item $tempZip -Force }
    if (Test-Path $tempExtractDir) { Remove-Item $tempExtractDir -Recurse -Force }
}

Write-Host "`nFFmpeg bundling complete!" -ForegroundColor Green
Write-Host "Your application will now use the bundled FFmpeg automatically." -ForegroundColor Cyan
