# One-command installer for SeeFi on Windows (PowerShell 5.1+ / 7+).
# Usage:
#   irm https://raw.githubusercontent.com/pueo-labs/SeeFi/main/scripts/install.ps1 | iex
# Optional environment variables:
#   $env:SEEFI_INSTALL_DIR = "$env:LOCALAPPDATA\SeeFi\bin"
#   $env:SEEFI_FROM_SOURCE = "1"

$ErrorActionPreference = "Stop"
# Ensure TLS 1.2 is enabled on stock Windows PowerShell 5.1 (GitHub requires TLS 1.2+)
[Net.ServicePointManager]::SecurityProtocol = [Net.ServicePointManager]::SecurityProtocol -bor [Net.SecurityProtocolType]::Tls12

$Repo = "pueo-labs/SeeFi"
$BinName = "seefi.exe"
$InstallDir = if ($env:SEEFI_INSTALL_DIR) { $env:SEEFI_INSTALL_DIR } else { Join-Path $env:LOCALAPPDATA "SeeFi\bin" }

function Add-ToUserPath {
    param([string]$Dir)
    $current = [Environment]::GetEnvironmentVariable("Path", "User")
    $entries = if ($current) { $current -split ';' } else { @() }
    if ($entries -notcontains $Dir) {
        $newPath = if ($current) { "$current;$Dir" } else { $Dir }
        [Environment]::SetEnvironmentVariable("Path", $newPath, "User")
        Write-Host "Added $Dir to User PATH (restart your shell if needed)."
    }
    if (($env:Path -split ';') -notcontains $Dir) {
        $env:Path = "$Dir;$env:Path"
    }
}

function Try-ReleaseInstall {
    $asset = "seefi-windows-x86_64.zip"
    $baseUrl = "https://github.com/$Repo/releases/latest/download"
    $tmp = Join-Path ([System.IO.Path]::GetTempPath()) ("seefi-install-" + [System.Guid]::NewGuid().ToString("N"))
    New-Item -ItemType Directory -Force -Path $tmp | Out-Null

    try {
        $zipPath = Join-Path $tmp $asset
        $shaPath = Join-Path $tmp "$asset.sha256"
        try {
            Invoke-WebRequest -Uri "$baseUrl/$asset" -OutFile $zipPath -UseBasicParsing
            Invoke-WebRequest -Uri "$baseUrl/$asset.sha256" -OutFile $shaPath -UseBasicParsing
        }
        catch {
            return $false
        }

        $expected = ((Get-Content $shaPath -Raw).Trim() -split '\s+')[0].ToLowerInvariant()
        if (-not $expected -or $expected.Length -ne 64) {
            throw "Invalid SHA-256 checksum file for $asset"
        }
        $actual = (Get-FileHash -Path $zipPath -Algorithm SHA256).Hash.ToLowerInvariant()
        if ($actual -ne $expected) {
            throw "SHA-256 checksum mismatch for $asset (expected $expected, got $actual) — aborting!"
        }

        Expand-Archive -Path $zipPath -DestinationPath $tmp -Force
        $binSrc = Join-Path $tmp $BinName
        if (-not (Test-Path $binSrc)) {
            throw "Release archive missing $BinName"
        }

        New-Item -ItemType Directory -Force -Path $InstallDir | Out-Null
        Copy-Item -Path $binSrc -Destination (Join-Path $InstallDir $BinName) -Force
        $uiSrc = Join-Path $tmp "seefi-ui.exe"
        if (Test-Path $uiSrc) {
            Copy-Item -Path $uiSrc -Destination (Join-Path $InstallDir "seefi-ui.exe") -Force
        }
        Add-ToUserPath -Dir $InstallDir
        Write-Host "Installed $BinName to $(Join-Path $InstallDir $BinName)"
        return $true
    }
    finally {
        if (Test-Path $tmp) {
            Remove-Item -Recurse -Force $tmp
        }
    }
}

function Install-FromSource {
    if (-not (Get-Command cargo -ErrorAction SilentlyContinue)) {
        throw "No prebuilt release found and 'cargo' is not installed. Install Rust (>= 1.85) from https://rustup.rs and re-run."
    }
    Write-Host "Building seefi (0 external crates) and seefi-ui (winit + softbuffer) from source..."
    & cargo install --git "https://github.com/$Repo.git" --locked --force seefi-cli seefi-ui
    if ($LASTEXITCODE -ne 0) {
        throw "cargo install failed with exit code $LASTEXITCODE"
    }
}

if ($env:SEEFI_FROM_SOURCE -ne "1" -and (Try-ReleaseInstall)) {
    & (Join-Path $InstallDir $BinName) --version
    Write-Host "Try: seefi verify"
    return
}

if ($env:SEEFI_FROM_SOURCE -ne "1") {
    Write-Host "No prebuilt Windows release found yet; falling back to pure-Rust cargo source install."
}
Install-FromSource
if (Get-Command seefi -ErrorAction SilentlyContinue) {
    & seefi --version
    Write-Host "Try: seefi verify"
} else {
    Write-Host "Installed via cargo. Ensure %USERPROFILE%\.cargo\bin is on PATH, then run: seefi verify"
}
